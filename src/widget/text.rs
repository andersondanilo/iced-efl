use enkindle::{Class, Construction, Object, Size as EflSize};
use iced_core::layout::{self, Layout};
use iced_core::renderer::Style;
use iced_core::widget::{Tree, tree};
use iced_core::{Color, Element, Length, Pixels, Rectangle, Size, Widget, mouse};

use crate::Renderer;

/// A native text label.
pub struct Text<'a> {
    content: String,
    size: Pixels,
    color: Option<Color>,
    width: Length,
    height: Length,
    _lifetime: std::marker::PhantomData<&'a ()>,
}

/// A native text label with the given content.
pub fn text<'a>(content: impl ToString) -> Text<'a> {
    Text::new(content)
}

impl Text<'_> {
    pub fn new(content: impl ToString) -> Self {
        Self {
            content: content.to_string(),
            size: Pixels(14.0),
            color: None,
            width: Length::Shrink,
            height: Length::Shrink,
            _lifetime: std::marker::PhantomData,
        }
    }

    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into();
        self
    }

    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = Some(color.into());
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
    content: String,
    size: i32,
    // `None` until the colour is first applied: a textblock draws nothing without one.
    color: Option<Option<Color>>,
}

impl Drop for State {
    fn drop(&mut self) {
        // Dropping an enkindle handle does not delete the EFL object.
        if let Some(object) = &self.object {
            object.delete();
        }
    }
}

impl<Message, Theme> Widget<Message, Theme, Renderer> for Text<'_> {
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
            state.object = renderer
                .host()
                .create_child(Class::Textblock, Construction::new())
                .ok();
            if let Some(object) = &state.object {
                object.set_font_family("Sans");
            }
        }
        let Some(object) = &state.object else {
            return layout::Node::new(Size::ZERO);
        };

        let size = self.size.0.round() as i32;
        if state.size != size {
            object.set_font_size(size);
            state.size = size;
        }
        if state.color != Some(self.color) {
            let color = self.color.unwrap_or(Color::BLACK);
            object.set_text_color(
                (color.r * 255.0).round() as u8,
                (color.g * 255.0).round() as u8,
                (color.b * 255.0).round() as u8,
                (color.a * 255.0).round() as u8,
            );
            state.color = Some(self.color);
        }
        if state.content != self.content {
            object.set_text(&self.content);
            state.content.clone_from(&self.content);
        }

        let EflSize { w, h } = natural_size(object);
        layout::Node::new(limits.resolve(
            self.width,
            self.height,
            Size::new(w as f32, h as f32),
        ))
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

/// The size the text takes without wrapping.
fn natural_size(object: &Object) -> EflSize {
    let ptr = object.as_ptr();
    if ptr.is_null() {
        return EflSize::new(0, 0);
    }
    // SAFETY: the pointer belongs to a live textblock.
    let size = unsafe { enkindle_sys::evas::efl_canvas_textblock_size_native_get(ptr) };
    EflSize::new(size.w, size.h)
}

impl<'a, Message: 'a, Theme: 'a> From<Text<'a>> for Element<'a, Message, Theme, Renderer> {
    fn from(text: Text<'a>) -> Self {
        Element::new(text)
    }
}
