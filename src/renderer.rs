use std::rc::Rc;

use enkindle::{Class, Construction, Object, Position, Size};
use iced_core::image;
use iced_core::renderer::Quad;
use iced_core::{Background, Rectangle, Transformation, Vector};

/// The renderer: it draws iced's quads with canvas rectangles and hosts the native widgets.
pub struct Renderer {
    host: Object,
    request_update: Rc<dyn Fn()>,
    quads: Vec<Object>,
    quads_used: usize,
    translations: Vec<Vector>,
}

impl Renderer {
    pub(crate) fn new(host: Object, request_update: Rc<dyn Fn()>) -> Self {
        Self {
            host,
            request_update,
            quads: Vec::new(),
            quads_used: 0,
            translations: vec![Vector::ZERO],
        }
    }

    /// The object native widgets are created as children of.
    pub fn host(&self) -> &Object {
        &self.host
    }

    /// A callback for native widgets to ask for another pass of the user interface.
    pub fn request_update(&self) -> Rc<dyn Fn()> {
        Rc::clone(&self.request_update)
    }

    /// Puts a native object at the given layout bounds, on top of everything drawn so far.
    pub fn place(&mut self, object: &Object, bounds: Rectangle) {
        let bounds = bounds + self.translation();
        object.set_position(Position {
            x: bounds.x.round() as i32,
            y: bounds.y.round() as i32,
        });
        object.set_size(Size::new(
            bounds.width.round() as i32,
            bounds.height.round() as i32,
        ));
        object.set_visible(true);
        object.raise_to_top();
    }

    /// Hides the quads the last frame did not use.
    pub(crate) fn end_frame(&mut self) {
        for quad in &self.quads[self.quads_used..] {
            quad.set_visible(false);
        }
    }

    fn translation(&self) -> Vector {
        self.translations.last().copied().unwrap_or(Vector::ZERO)
    }

    fn next_quad(&mut self) -> Option<Object> {
        if self.quads_used == self.quads.len() {
            let quad = self
                .host
                .create_child(Class::Rectangle, Construction::new())
                .ok()?;
            self.quads.push(quad);
        }
        let quad = self.quads[self.quads_used].clone();
        self.quads_used += 1;
        Some(quad)
    }
}

impl iced_core::Renderer for Renderer {
    fn start_layer(&mut self, _bounds: Rectangle) {}

    fn end_layer(&mut self) {}

    fn start_transformation(&mut self, transformation: Transformation) {
        let translation = self.translation() + transformation.translation();
        self.translations.push(translation);
    }

    fn end_transformation(&mut self) {
        if self.translations.len() > 1 {
            self.translations.pop();
        }
    }

    fn fill_quad(&mut self, quad: Quad, background: impl Into<Background>) {
        // Only solid colours: a gradient has no canvas rectangle equivalent.
        let Background::Color(color) = background.into() else {
            return;
        };
        let Some(object) = self.next_quad() else {
            return;
        };
        // The EFL colour is premultiplied by its alpha.
        let channel = |value: f32| (value * color.a * 255.0).round() as u8;
        object.set_color(
            channel(color.r),
            channel(color.g),
            channel(color.b),
            (color.a * 255.0).round() as u8,
        );
        self.place(&object, quad.bounds);
    }

    fn reset(&mut self, _new_bounds: Rectangle) {
        self.quads_used = 0;
        self.translations.truncate(1);
    }

    fn allocate_image(
        &mut self,
        _handle: &image::Handle,
        callback: impl FnOnce(Result<image::Allocation, image::Error>) + Send + 'static,
    ) {
        callback(Err(image::Error::Unsupported));
    }
}
