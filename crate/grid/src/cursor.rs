use vello::{kurbo, peniko};

#[derive(Debug, Clone, Copy)]
pub struct Cursor {
    pub ty: CursorType,
    pub x: f64,
    pub y: f64,
    pub color: peniko::Color,
}

#[derive(Debug, Clone, Copy)]
pub enum CursorType {
    Bar(kurbo::Rect),
    Insert(f64),
}

impl Cursor {
    /// Create a new normal cursor.
    ///
    /// `x` and `y` describe the position of the cursor, and `color` and `width` describe its appearance.
    pub fn new_normal(x: f64, y: f64, color: peniko::Color, rect: kurbo::Rect) -> Self {
        Self {
            ty: CursorType::Bar(rect),
            x,
            y,
            color,
        }
    }

    pub fn render<R: super::renderer::Renderer>(
        &self, 
        renderer: &mut R, 
        transform: kurbo::Affine
    ) -> anyhow::Result<()> {
        let shape = match self.ty {
            CursorType::Bar(rect) => rect,
            CursorType::Insert(_) => {
                todo!()
            }
        };
        let transform = transform * kurbo::Affine::translate((self.x, self.y));
        renderer.fill(peniko::Fill::EvenOdd, transform, self.color, None, &shape)?;
        Ok(())
    }
}
