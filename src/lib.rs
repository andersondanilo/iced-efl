//! An iced renderer on the EFL, through the enkindle bindings.
//!
//! Layout widgets come from `iced_widget`; the leaf widgets are native EFL objects.
mod renderer;
mod shell;
pub mod widget;

pub use iced_core::Theme;
pub use renderer::Renderer;
pub use shell::{Settings, run};

/// An element of an iced EFL application.
pub type Element<'a, Message> = iced_core::Element<'a, Message, Theme, Renderer>;
