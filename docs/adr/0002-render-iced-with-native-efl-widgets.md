# 2. Render iced with native EFL widgets

Date: 2026-12-14

## Status

Accepted

## Context

We want to run iced applications on the Enlightenment Foundation Libraries (EFL) through the `enkindle` bindings. `enkindle` wraps the Unified EFL API (`Efl.Ui.*`, `Efl.Canvas.*`), not the legacy `elm_*` API.

An iced renderer normally receives draw primitives (quads, text, images) from the stock `iced_widget` widgets. The renderer never learns that a given quad is a button, so it can't map it to a native `Efl.Ui.Button`. We want native EFL widgets (theme, input handling, accessibility), while keeping the iced programming model of `update`, `view` and `Message`.

## Decision

We will build an `iced_efl` library crate that uses a hybrid approach:

- Layout widgets (`Column`, `Row`, `Container`) are reused unchanged from `iced_widget`. They only require `Renderer: iced_core::Renderer`, so iced's own layout engine positions everything.
- Leaf widgets (`text`, `button`, and later others) are our own `iced_core::Widget` implementations with the same builder API as `iced_widget`. Each one owns a native EFL object. It measures itself from EFL's minimum-size hints in `layout()` and moves and resizes the EFL object to its layout bounds in `draw()`. EFL callbacks, such as a button's `clicked`, are turned into iced messages in `Widget::update`.
- Our `Renderer` implements `iced_core::Renderer` only, drawing quads (for example container backgrounds) with pooled `Efl.Canvas.Rectangle` objects. It does not implement `text::Renderer`, because text is native.
- A shell drives `iced_runtime::UserInterface` from the EFL main loop, and EFL events trigger rebuilds.

The first proof of concept covers `text`, `button`, `column`, `row` and `container`. Further widgets will be added later.

## Consequences

- Applications keep the iced model and look like iced code. Only the widget imports change to `iced_efl::widget`.
- Widgets look and behave like native EFL widgets.
- Every leaf widget must be written by hand. Stock `iced_widget` leaf widgets, such as `text_input` or `checkbox`, can't be reused.
- Widgets that need `text::Renderer` can't be used with this renderer.
- EFL objects are not freed when their Rust handles are dropped, so each widget must call `delete()` explicitly when its state is dropped.
- Native objects are positioned absolutely, so we need to verify that the EFL window doesn't re-lay them out.
- `enkindle` requires EFL 1.30 or newer to build.
- `iced_widget` pulls in `iced_renderer` and `iced_graphics` unconditionally. We accept this, with no wgpu or tiny-skia features enabled.
