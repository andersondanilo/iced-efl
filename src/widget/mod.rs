//! The widgets of the EFL renderer.
//!
//! `column`, `row` and `container` are `iced_widget`'s own. `text` and `button` are native.
pub mod button;
pub mod text;

use iced_core::Theme;

pub use button::{Button, button};
pub use iced_widget::{column, row};
pub use text::{Text, text};

use crate::Renderer;

pub type Column<'a, Message> = iced_widget::Column<'a, Message, Theme, Renderer>;
pub type Row<'a, Message> = iced_widget::Row<'a, Message, Theme, Renderer>;
pub type Container<'a, Message> = iced_widget::Container<'a, Message, Theme, Renderer>;

/// A container around the given content.
pub fn container<'a, Message: 'a>(
    content: impl Into<crate::Element<'a, Message>>,
) -> Container<'a, Message> {
    iced_widget::container(content)
}
