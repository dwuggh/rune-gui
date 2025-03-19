
use render::{font::FontSystem, renderer::Renderer};

struct VelloRenderer {
    pub scene: vello::Scene,
    font_system: FontSystem,
}

impl Renderer for VelloRenderer {

    fn draw_texts(&mut self, glyphs: impl Iterator<Item = render::glyph::Glyph>) -> anyhow::Result<()> {
        todo!()
    }

    fn draw_image(&mut self, image: render::glyph::Glyph) -> anyhow::Result<()> {
        todo!()
    }
}