use std::sync::{Arc, Mutex};

use masonry::parley::Layout as ParleyLayout;
use masonry::{
    core::{BrushIndex, Widget},
    kurbo::Size,
    palette,
    parley::{FontContext, LayoutContext},
};
use render::taffy::Layout;
use render::viewmodel::WindowContent;
use masonry::kurbo::Affine;
use render::{
    peniko::{self},
    viewmodel::Window,
};
use render::{BrushMap, FaceMap};
pub struct EmacsWindow {
    pub(crate) data: Window,
    layout: Layout,
    text_layout: ParleyLayout<BrushIndex>,
    brushes: Arc<Mutex<BrushMap>>,
    face_map: Arc<Mutex<FaceMap>>,
}

impl EmacsWindow {
    pub fn new(
        data: &Window,
        face_map: Arc<Mutex<FaceMap>>,
        brushes: Arc<Mutex<BrushMap>>,
    ) -> Self {
        let layout = data.layout;
        Self {
            data: data.clone(),
            layout,
            text_layout: ParleyLayout::new(),
            brushes,
            face_map,
        }
    }

    fn data(&self) -> Option<Arc<WindowContent>> {
        self.data.content.upgrade()
    }

    fn layout_text(
        &mut self,
        font_cx: &mut FontContext,
        layout_cx: &mut LayoutContext<BrushIndex>,
    ) {
        let Some(data) = self.data() else {
            // panic!();
            println!("data expired!");
            return;
        };
        let content = data.as_text_buffer().unwrap();
        let mut builder = layout_cx.ranged_builder(font_cx, &content.text, 1., true);
        let face_map = self.face_map.lock().unwrap();
        let mut brush_map = self.brushes.lock().unwrap();
        for (range, face_name) in &content.spans {
            let Some(face) = face_map.get(face_name) else {
                continue;
            };
            let style = face_map.resolve(face, &mut brush_map);
            for prop in style {
                builder.push(prop, range.clone());
            }
            // face.build_style(&mut builder, range.clone());
        }
        builder.build_into(&mut self.text_layout, &content.text);
        self.text_layout.break_all_lines(None);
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
        props: &masonry::core::PropertiesRef<'_>,
        scene: &mut masonry::vello::Scene,
    ) {
        let size = ctx.size();
        let rect = size.to_rect();
        println!("calling paint in window... for region {rect:?}");
        scene.fill(
            peniko::Fill::NonZero,
            Affine::IDENTITY,
            palette::css::WHITE,
            None,
            &rect,
        );
        let (font_cx, layout_cx) = ctx.text_contexts();
        self.layout_text(font_cx, layout_cx);
        let brushes = self.brushes.lock().unwrap();
        masonry::core::render_text(
            scene,
            Affine::IDENTITY,
            &self.text_layout,
            &brushes.brushes,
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
