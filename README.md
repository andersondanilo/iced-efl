# iced-efl

An experimental [iced](https://iced.rs) renderer for the [Enlightenment Foundation Libraries (EFL)](https://www.enlightenment.org), built on the [`enkindle`](https://crates.io/crates/enkindle) Rust bindings.

Applications keep iced's `State` / `Message` / `update` / `view` model, but the leaf widgets (text, button) are real native EFL objects, so they get EFL's theme, input handling and accessibility.

> **Status: proof of concept (v0.1.0).** The API is unstable and only a handful of widgets exist.

## How it works

iced normally hands a renderer draw primitives (quads, text, images), so the renderer never learns that a quad is a button. `iced-efl` takes a hybrid approach instead (see [ADR 0002](docs/adr/0002-render-iced-with-native-efl-widgets.md)):

- **Layout widgets** (`column`, `row`, `container`) are reused unchanged from `iced_widget`. iced's own layout engine positions everything.
- **Leaf widgets** (`text`, `button`) are our own `iced_core::Widget` implementations with the same builder API as `iced_widget`. Each owns a native EFL object: an `Efl.Canvas.Textblock` for text, an `Efl.Ui.Button` for the button. It measures itself in `layout()` and moves the object to its layout bounds in `draw()`. EFL events such as a button's `clicked` become messages in `Widget::update`.
- **The renderer** (`src/renderer.rs`) implements `iced_core::Renderer` only. It draws solid-colour quads, such as container backgrounds, with a pool of `Efl.Canvas.Rectangle` objects. It does not implement `text::Renderer`, because text is native.
- **The shell** (`src/shell.rs`) creates the EFL window and drives `iced_runtime::UserInterface` from the EFL main loop: build, update, draw, and repeat until no messages remain. It runs again on window resize and on widget events.

```
view() -> iced layout -> native EFL objects on the window canvas
                              ^                    |
                              +---- messages ------+  (clicked -> update)
```

## Supported widgets

| Widget | Implementation | Notes |
| --- | --- | --- |
| `text` | native `Efl.Canvas.Textblock` | `size`, `color`, `width`, `height`; font family "Sans" |
| `button` | native `Efl.Ui.Button` | `on_press`, `on_press_maybe`, `width`, `height`; disabled when it has no message |
| `column`, `row`, `container` | `iced_widget` | unchanged |

Not supported yet: gradients, images (`allocate_image` returns `Unsupported`), clipping layers, the mouse cursor, and the other iced widgets (`text_input`, `checkbox`, and so on). Widgets that need `text::Renderer` cannot be used with this renderer. The theme is fixed to `Theme::Light`.

## Quick start

```rust
use iced_efl::widget::{button, column, container, row, text};
use iced_efl::{Element, Settings};

#[derive(Default)]
struct Counter {
    value: i32,
}

#[derive(Debug, Clone)]
enum Message {
    Increment,
    Decrement,
}

fn update(counter: &mut Counter, message: Message) {
    match message {
        Message::Increment => counter.value += 1,
        Message::Decrement => counter.value -= 1,
    }
}

fn view(counter: &Counter) -> Element<'_, Message> {
    container(
        column![
            text(counter.value).size(32),
            row![
                button("-").on_press(Message::Decrement),
                button("+").on_press(Message::Increment),
            ]
            .spacing(8),
        ]
        .spacing(12),
    )
    .padding(24)
    .into()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    iced_efl::run(
        Settings {
            title: String::from("Counter"),
            ..Settings::default()
        },
        Counter::default(),
        update,
        view,
    )
}
```

This is [`examples/counter.rs`](examples/counter.rs). Differences from stock iced:

- Widget imports come from `iced_efl::widget`.
- `run` takes plain function pointers (`update: fn(&mut State, Message)`, `view: fn(&State) -> Element`), not a builder.
- `Settings` has a `title` and a `size` (default 480×320).

## Requirements

- A recent stable Rust toolchain (the crate uses edition 2024).
- EFL **1.30 or newer**, required by `enkindle`, with its development files found through `pkg-config` or `ENKINDLE_PREFIX`.
- A display: X11, or Wayland with an EFL built with Wayland support (see [Running on Wayland](#running-on-wayland)).

## Building

With an installed EFL ≥ 1.30 on the `pkg-config` path:

```sh
cargo build --examples
cargo run --example counter
```

### Source-built EFL

A source build can report a development version (for example 1.29.99 for a 1.30 tree). In that case point the build at the install prefix and enable the development switch:

```sh
export ENKINDLE_PREFIX=$HOME/.local/efl-1.30 ENKINDLE_EFL_DEV=1
cargo run --example counter
```

`vendor/enkindle-build` is a patched copy of `enkindle-build`, wired in through `[patch.crates-io]` in `Cargo.toml`. It accepts a 1.29.99 EFL when `ENKINDLE_EFL_DEV=1` is set. Drop the patch once a real EFL ≥ 1.30 is installed.

`build.rs` emits the runtime search path (rpath), because a library crate cannot set it for the binaries and examples that link the EFL.

### Examples

| Example | What it does |
| --- | --- |
| `counter` | The counter above, a full iced application |
| `spike` | A raw EFL smoke test: creates a button and a textblock and prints their geometry and minimum-size hints |

Examples need a display.

## Running on Wayland

EFL picks X11 (XWayland) whenever `DISPLAY` is set, and X11 ignores the compositor's output scale. For a native Wayland window:

1. Build EFL with Wayland support. With meson: `meson configure build -Dwl=true` (with `opengl` set to `es-egl`), then rebuild and install. You need the `wayland`, `wayland-protocols`, `libxkbcommon` and `mesa` development packages.
2. Run with `ELM_DISPLAY=wl`:

   ```sh
   ELM_DISPLAY=wl cargo run --example counter
   ```

Problems seen when installing a source-built EFL into a user prefix:

- **`meson install` fails at the end** with a permission error on `/usr/lib/systemd/user/ethumb.service`. That step runs before `meson/meson_modules.sh`, which renames each module's `libX.so` to `module.so`. Without the rename, EFL cannot load its modules. The symptom is `_wayland_shm_new() ... safety check failed: m == NULL`. Configure with `-Dsystemd=false`, or point the systemd unit directory somewhere writable, and install again.
- **A distro EFL shadows the prefix.** If the prefix lacks a `libecore_wl2.so.1` symlink, the loader picks the system copy. Check with:

  ```sh
  ldd target/debug/examples/counter | grep wl2
  ```

  It must resolve inside your prefix, not `/usr/lib`.

## Known limitations

- **HiDPI on Wayland is not honoured.** EFL's `ecore_wl2` ignores the `wl_output` scale (the callback in `ecore_wl2_output.c` is empty) and has no fractional-scale or viewporter support. `Win::scale()` stays 1, so the UI looks small on a scaled output. Fixing this means either scaling bounds and font sizes inside `iced-efl`, or adding scale support to `ecore_wl2`.
- **Initial window size on Wayland.** `Win::set_size` before the window is shown is ignored, and the compositor picks the size. Some EFL builds also send `xdg_toplevel.set_max_size` as the frame size when no maximum is set, which clamps the window to a few dozen pixels. This is a bug in `ecore_evas_wayland_common.c`. If your window opens tiny and blank, that is the likely cause.
- **Native objects are not freed on drop.** Dropping an `enkindle` handle does not delete the EFL object, so each widget calls `delete()` from its state's `Drop`.
- **Absolute placement.** Native objects are positioned at their layout bounds, so nothing else may re-lay them out.

## Writing widgets

A leaf widget is an `iced_core::Widget<Message, Theme, Renderer>` that follows this pattern (see `src/widget/text.rs` and `src/widget/button.rs`):

1. Create the native object lazily in `layout()`, as a child of `renderer.host()`, and store it in the widget state.
2. Push the widget's properties onto the object, and measure it (`hint_size_combined_min` for a button, the textblock's native size for text).
3. In `draw()`, call `renderer.place(object, layout.bounds())`.
4. Delete the object in the state's `Drop`.
5. For events, set a flag from the EFL callback, call `renderer.request_update()`, and publish the message from `Widget::update`.

A textblock draws nothing until a font, size and colour are all set, so the text widget applies its colour on first layout even when none was given.

## Project layout

```
src/lib.rs             crate docs, Element alias, re-exports
src/renderer.rs        quad renderer and host for native objects
src/shell.rs           window and iced runtime loop (Settings, run)
src/widget/            text.rs, button.rs, mod.rs (re-exports the iced_widget layouts)
examples/              counter.rs, spike.rs
vendor/enkindle-build  patched build helper (see Building)
build.rs               runtime search path for the EFL libraries
docs/adr/              architecture decision records
```

## Contributing

- Commit messages and pull request titles follow [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/), for example `feat(widget): add button widget` ([ADR 0001](docs/adr/0001-use-conventional-commits-and-pr-titles.md)).
- Record architecture decisions as numbered ADRs in `docs/adr/`, in Nygard format, and add each one to the index in [`docs/adr/README.md`](docs/adr/README.md).
- [`AGENTS.md`](AGENTS.md) holds the build environment notes used by coding agents.

## License

Licensed under the [BSD 2-Clause License](LICENSE), the same license as [`enkindle`](https://crates.io/crates/enkindle), which this project builds on.
