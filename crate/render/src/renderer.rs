use anyhow::Result;
use crate::glyph::Glyph;

pub trait Renderer {
    // fn fill(
    //     &mut self,
    //     fill: peniko::Fill,
    //     transform: kurbo::Affine,
    //     color: peniko::Color,
    //     brush: Option<&peniko::Brush>,
    //     shape: &impl kurbo::Shape,
    // ) -> Result<()>;

    // fn stroke(
    //     &mut self,
    //     stroke: &kurbo::Stroke,
    //     transform: kurbo::Affine,
    //     color: peniko::Color,
    //     brush: Option<&peniko::Brush>,
    //     shape: &impl kurbo::Shape,
    // ) -> Result<()>;

    /// `glyphs` should be gruanteed to be `CharGlyph`
    fn draw_texts(&mut self, glyphs: impl Iterator<Item = Glyph>) -> Result<()>;
    fn draw_image(&mut self, image: Glyph) -> Result<()>;
}