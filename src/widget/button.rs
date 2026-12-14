use std::cell::Cell;
use std::rc::Rc;

use enkindle::{Class, Construction, EventDescription, Object};
use iced_core::layout::{self, Layout};
use iced_core::renderer::Style;
use iced_core::widget::{Tree, tree};
use iced_core::{Clipboard, Element, Event, Length, Rectangle, Shell, Size, Widget, mouse};

use crate::Renderer;

/// A native button.
pub struct Button<'a, Message> {
    label: String,
    on_press: Option<Message>,
    width: Length,
    height: Length,
    _lifetime: std::marker::PhantomData<&'a ()>,
}

/// A native button with the given label.
pub fn button<'a, Message>(label: impl ToString) -> Button<'a, Message> {
    Button::new(label)
}

impl<Message> Button<'_, Message> {
    pub fn new(label: impl ToString) -> Self {
        Self {
            label: label.to_string(),
            on_press: None,
            width: Length::Shrink,
            height: Length::Shrink,
            _lifetime: std::marker::PhantomData,
        }
    }

    /// The message produced when the button is clicked. Without one, the button is disabled.
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    pub fn on_press_maybe(mut self, message: Option<Message>) -> Self {
        self.on_press = message;
        self
    }

    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }
}

#[derive(Default)]
struct State {
    object: Option<Object>,
    label: String,
    clicked: Rc<Cell<bool>>,
}

impl Drop for State {
    fn drop(&mut self) {
        // Dropping an enkindle handle does not delete the EFL object.
        if let Some(object) = &self.object {
            object.delete();
        }
    }
}

impl<Message: Clone, Theme> Widget<Message, Theme, Renderer> for Button<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, self.height)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let state = tree.state.downcast_mut::<State>();

        if state.object.is_none() {
            let clicked = Rc::clone(&state.clicked);
            let request_update = renderer.request_update();
            state.object = renderer
                .host()
                .create_child(
                    Class::Button,
                    Construction::new()
                        .text(&self.label)
                        .on_event(EventDescription::clicked(), move |_| {
                            clicked.set(true);
                            request_update();
                        }),
                )
                .ok();
            state.label.clone_from(&self.label);
        }
        let Some(object) = &state.object else {
            return layout::Node::new(Size::ZERO);
        };

        if state.label != self.label {
            object.set_text(&self.label);
            state.label.clone_from(&self.label);
        }
        object.set_disabled(self.on_press.is_none());

        let min = object.hint_size_combined_min();
        // The theme's hints can be zero until the button is shown: estimate from the label.
        let intrinsic = if min.w > 0 && min.h > 0 {
            Size::new(min.w as f32, min.h as f32)
        } else {
            Size::new(self.label.chars().count() as f32 * 8.0 + 24.0, 30.0)
        };
        layout::Node::new(limits.resolve(self.width, self.height, intrinsic))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        _event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        if state.clicked.replace(false)
            && let Some(message) = &self.on_press
        {
            shell.publish(message.clone());
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        if let Some(object) = &tree.state.downcast_ref::<State>().object {
            renderer.place(object, layout.bounds());
        }
    }
}

impl<'a, Message: Clone + 'a, Theme: 'a> From<Button<'a, Message>>
    for Element<'a, Message, Theme, Renderer>
{
    fn from(button: Button<'a, Message>) -> Self {
        Element::new(button)
    }
}
