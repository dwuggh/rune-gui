use std::sync::{Arc, Weak};

use masonry::parley::Layout as ParleyLayout;
use masonry::{
    core::{BrushIndex, Widget},
    kurbo::Size,
    palette,
    parley::{FontContext, LayoutContext},
};
use render::taffy::Layout;
use render::{
    kurbo::Affine,
    peniko::{self, Brush},
    viewmodel::WindowContent,
};
pub struct EmacsWindow {
    content: Weak<WindowContent>,
    layout: Layout,
    text_layout: ParleyLayout<BrushIndex>,
    brushes: Vec<Brush>,
}

impl EmacsWindow {
    pub fn new(content: &Arc<WindowContent>, layout: Layout) -> Self {
        let content = Arc::downgrade(content);
        Self {
            content,
            layout,
            text_layout: ParleyLayout::new(),
            brushes: Vec::new(),
        }
    }

    fn content(&self) -> Option<Arc<WindowContent>> {
        self.content.upgrade()
    }

    fn layout_text(
        &mut self,
        font_cx: &mut FontContext,
        layout_cx: &mut LayoutContext<BrushIndex>,
    ) {
        let Some(content) = self.content() else {
            panic!();
            return;
        };
        let content = content.as_text_buffer().unwrap();
        let mut builder = layout_cx.ranged_builder(font_cx, &content.text, 1., true);
        for (range, face) in &content.spans {
            face.build_style(&mut builder, range.clone());
        }
        builder.build_into(&mut self.text_layout, &content.text);
    }
}

impl Widget for EmacsWindow {
    type Action = ();

    fn register_children(&mut self, _ctx: &mut masonry::core::RegisterCtx<'_>) {}

    fn layout(
        &mut self,
        _ctx: &mut masonry::core::LayoutCtx<'_>,
        _props: &mut masonry::core::PropertiesMut<'_>,
        bc: &masonry::core::BoxConstraints,
    ) -> Size {
        println!("calling layout in window...");
        let size = Size::new(
            self.layout.size.width as f64,
            self.layout.size.height as f64,
        );
        bc.constrain(size)
    }

    fn paint(
        &mut self,
        ctx: &mut masonry::core::PaintCtx<'_>,
        _props: &masonry::core::PropertiesRef<'_>,
        scene: &mut masonry::vello::Scene,
    ) {
        println!("calling paint in window...");
        let size = ctx.size();
        let rect = size.to_rect();
        scene.fill(
            peniko::Fill::NonZero,
            Affine::IDENTITY,
            palette::css::WHITE,
            None,
            &rect,
        );
        let (font_cx, layout_cx) = ctx.text_contexts();
        self.layout_text(font_cx, layout_cx);
        masonry::core::render_text(
            scene,
            Affine::IDENTITY,
            &self.text_layout,
            &self.brushes,
            true,
        );
    }

    fn accessibility_role(&self) -> masonry::accesskit::Role {
        masonry::accesskit::Role::Application
    }

    fn accessibility(
        &mut self,
        _ctx: &mut masonry::core::AccessCtx<'_>,
        _props: &masonry::core::PropertiesRef<'_>,
        _node: &mut masonry::accesskit::Node,
    ) {
    }

    fn children_ids(&self) -> masonry::core::ChildrenIds {
        masonry::core::ChildrenIds::new()
    }
}
