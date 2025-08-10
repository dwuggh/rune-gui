use crate::{kurbo, peniko};
use masonry::parley::Layout;

pub struct Svg<'a> {
    // TODO
    // pub tree: &'a usvg::Tree,
    pub hash: &'a [u8],
}

pub struct Img<'a> {
    pub img: peniko::Image,
    pub hash: &'a [u8],
}

pub trait Renderer {
    fn begin(&mut self, capture: bool);

    fn set_transform(&mut self, transform: kurbo::Affine);

    fn set_z_index(&mut self, z_index: i32);

    /// Clip to a [`Shape`].
    fn clip(&mut self, shape: &impl kurbo::Shape);

    fn clear_clip(&mut self);

    /// Stroke a [`Shape`].
    fn stroke<'b, 's>(
        &mut self,
        shape: &impl kurbo::Shape,
        brush: impl Into<peniko::BrushRef<'b>>,
        stroke: &'s kurbo::Stroke,
    );

    /// Fill a [`Shape`], using the [non-zero fill rule].
    ///
    /// [non-zero fill rule]: https://en.wikipedia.org/wiki/Nonzero-rule
    fn fill<'b>(
        &mut self,
        path: &impl kurbo::Shape,
        brush: impl Into<peniko::BrushRef<'b>>,
        blur_radius: f64,
    );

    /// Push a layer
    fn push_layer(
        &mut self,
        blend: impl Into<peniko::BlendMode>,
        alpha: f32,
        transform: kurbo::Affine,
        clip: &impl kurbo::Shape,
    );

    /// Pop a layer
    fn pop_layer(&mut self);

    /// Draw a [`Layout`].
    ///
    /// The `pos` parameter specifies the upper-left corner of the layout object
    /// (even for right-to-left text).
    fn draw_text(&mut self, layout: &Layout<peniko::Brush>, pos: impl Into<kurbo::Point>);

    // fn draw_svg<'b>(&mut self, svg: Svg<'b>, rect: kurbo::Rect, brush: Option<impl Into<peniko::BrushRef<'b>>>);

    fn draw_img(&mut self, img: Img<'_>, rect: kurbo::Rect);

    fn finish(&mut self) -> Option<peniko::Image>;

    fn debug_info(&self) -> String {
        "Unknown".into()
    }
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

    // fn draw_texts(&mut self, glyphs: impl Iterator<Item = Glyph>) -> Result<()>;
    // fn draw_image(&mut self, image: Glyph) -> Result<()>;
}
