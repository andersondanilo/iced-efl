use std::cell::RefCell;
use std::error::Error;
use std::rc::Rc;
use std::time::Instant;

use enkindle::loop_::{self, Timer};
use enkindle::widget::Win;
use enkindle::{Efl, EventDescription, Size, Subscription};
use iced_core::clipboard;
use iced_core::mouse::Cursor;
use iced_core::renderer::Style;
use iced_core::{Event, Theme, window};
use iced_runtime::user_interface::{Cache, UserInterface};

use crate::{Element, Renderer};

/// How the application window is created.
#[derive(Debug, Clone)]
pub struct Settings {
    pub title: String,
    pub size: (i32, i32),
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            title: String::from("iced"),
            size: (480, 320),
        }
    }
}

struct App<State, Message> {
    state: State,
    update: fn(&mut State, Message),
    view: for<'a> fn(&'a State) -> Element<'a, Message>,
    renderer: Renderer,
    cache: Option<Cache>,
    window: Win,
    size: iced_core::Size,
    timer: Option<Timer>,
    pending: bool,
    // Keeps the resize subscription alive.
    _resize: Option<Subscription>,
}

/// Runs an application until its last window is closed.
pub fn run<State: 'static, Message: Clone + 'static>(
    settings: Settings,
    state: State,
    update: fn(&mut State, Message),
    view: for<'a> fn(&'a State) -> Element<'a, Message>,
) -> Result<(), Box<dyn Error>> {
    // Declared first, so that it is dropped last.
    let efl = Efl::init()?;
    efl.quit_on_last_window_closed();

    let window = Win::builder()
        .title(&settings.title)
        .autodel(true)
        .build()?;
    window.set_size(Size::new(settings.size.0, settings.size.1));

    let app = Rc::new_cyclic(|weak: &std::rc::Weak<RefCell<App<State, Message>>>| {
        let weak = weak.clone();
        let request_update: Rc<dyn Fn()> = Rc::new(move || {
            if let Some(app) = weak.upgrade() {
                schedule(&app);
            }
        });
        RefCell::new(App {
            state,
            update,
            view,
            renderer: Renderer::new((*window).clone(), request_update),
            cache: None,
            window: window.clone(),
            size: iced_core::Size::new(settings.size.0 as f32, settings.size.1 as f32),
            timer: None,
            pending: false,
            _resize: None,
        })
    });

    let weak = Rc::downgrade(&app);
    // SAFETY: the symbol is the `size,changed` event of `Efl.Gfx.Entity`, which a window is.
    let resized = unsafe {
        EventDescription::from_symbol(enkindle_sys::efl::efl_gfx_entity_event_size_changed())
    };
    let subscription = window.on_event(resized, move |_| {
        let Some(app) = weak.upgrade() else { return };
        if let Ok(mut inner) = app.try_borrow_mut() {
            let size = inner.window.size();
            inner.size = iced_core::Size::new(size.w as f32, size.h as f32);
        }
        schedule(&app);
    });
    app.borrow_mut()._resize = subscription;

    window.set_visible(true);
    schedule(&app);
    loop_::run();

    drop(app);
    drop(efl);
    Ok(())
}

/// Asks for one pass of the user interface, on the next turn of the main loop.
fn schedule<State: 'static, Message: Clone + 'static>(app: &Rc<RefCell<App<State, Message>>>) {
    let Ok(mut inner) = app.try_borrow_mut() else {
        // The user interface is running, and it repeats until nothing is left to do.
        return;
    };
    if inner.pending {
        return;
    }
    let weak = Rc::downgrade(app);
    inner.timer = Timer::once(0.0, move |_| {
        if let Some(app) = weak.upgrade() {
            tick(&app);
        }
    })
    .ok();
    inner.pending = inner.timer.is_some();
}

/// Builds, updates and draws the user interface until the application settles.
fn tick<State, Message: Clone>(app: &Rc<RefCell<App<State, Message>>>) {
    let mut inner = app.borrow_mut();
    inner.pending = false;
    let App {
        state,
        update,
        view,
        renderer,
        cache,
        size,
        ..
    } = &mut *inner;

    loop {
        let mut messages = Vec::new();
        let mut interface = UserInterface::build(
            view(state),
            *size,
            cache.take().unwrap_or_default(),
            renderer,
        );
        interface.update(
            &[Event::Window(window::Event::RedrawRequested(Instant::now()))],
            Cursor::Unavailable,
            renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        interface.draw(renderer, &Theme::Light, &Style::default(), Cursor::Unavailable);
        renderer.end_frame();
        *cache = Some(interface.into_cache());

        if messages.is_empty() {
            break;
        }
        for message in messages {
            update(state, message);
        }
    }
}
