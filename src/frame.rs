use std::collections::{HashMap, HashSet};
use std::sync::{Arc, RwLock};

use masonry::core::{BoxConstraints, ChildrenIds, NewWidget};
use masonry::parley::Layout;
use masonry::{
    core::{BrushIndex, Widget, WidgetPod},
    kurbo::Size,
    palette,
    parley::{FontContext, LayoutContext},
};
use render::taffy;
use render::viewmodel::TaffyId;
use render::{
    kurbo::{self, Affine},
    peniko::{self, Brush},
    viewmodel::{ViewModel, WindowContent},
};
use rune_events::ui_events::EventHandler;

pub struct EmacsFrame {
    viewmodel: Arc<RwLock<ViewModel>>,
    pub(crate) widgets: HashMap<TaffyId, WidgetPod<EmacsBuffer>>,
    event_handler: Box<dyn EventHandler>,
}

impl EmacsFrame {
    pub fn new(viewmodel: Arc<RwLock<ViewModel>>, event_handler: Box<dyn EventHandler>) -> Self {
        Self {
            viewmodel,
            widgets: HashMap::new(),
            event_handler,
        }
    }

    pub fn update_children(&mut self) {
        let mut kept_nodes = HashSet::new();
        let mut nodes_to_add = Vec::new();
        let mut nodes_to_update = Vec::new();
        let mut nodes_to_remove = Vec::new();

        // 1. Walk the widget nodes from the windows field
        let mut vm = self.viewmodel.write().unwrap();

        // Collect all widget node IDs first
        let widget_node_ids: Vec<_> = vm.windows.keys().copied().collect();

        // Only process nodes that have window data (actual widget nodes)
        for &node_id in &widget_node_ids {
            kept_nodes.insert(node_id);

            // Check if this node is new
            if !self.widgets.contains_key(&node_id) {
                nodes_to_add.push(node_id);
            }
        }

        // Check for dirty windows separately to avoid borrow conflicts
        for &node_id in &widget_node_ids {
            if let Some(window) = vm.get_window_mut(node_id) {
                if window.dirty {
                    window.dirty = false;
                    nodes_to_update.push(node_id);
                }
            }
        }

        // Find widgets that should be removed (no longer in windows)
        for &existing_node_id in self.widgets.keys() {
            if !kept_nodes.contains(&existing_node_id) {
                nodes_to_remove.push(existing_node_id);
            }
        }

        // Remove obsolete widgets
        for node in nodes_to_remove {
            self.widgets.remove(&node);
        }

        // Add new widgets
        for node in nodes_to_add {
            if let Some(window) = vm.get_window(node) {
                if let Ok(layout) = vm.layout_tree.layout(node) {
                    let window_widget =
                        NewWidget::new(EmacsBuffer::new(window.content.clone(), *layout));
                    self.widgets.insert(node, window_widget.to_pod());
                }
            }
        }

        for w in vm.windows.values_mut() {
            w.dirty = false;
        }
    }
}

impl Widget for EmacsFrame {
    type Action = ();

    fn register_children(&mut self, ctx: &mut masonry::core::RegisterCtx<'_>) {
        for child in self.widgets.values_mut() {
            ctx.register_child(child);
        }
    }

    fn layout(
        &mut self,
        ctx: &mut masonry::core::LayoutCtx<'_>,
        _props: &mut masonry::core::PropertiesMut<'_>,
        bc: &masonry::core::BoxConstraints,
    ) -> Size {
        // Update children before layout
        self.update_children();

        let Ok(vm) = self.viewmodel.write() else {
            return bc.min();
        };

        // Only layout widget nodes (those that have window data)
        for node in vm.widget_nodes() {
            if node == vm.root {
                continue;
            }

            if let Ok(child_layout) = vm.layout_tree.layout(node) {
                let child_bc = BoxConstraints::new(
                    Size::new(0., 0.),
                    Size::new(
                        child_layout.size.width as f64,
                        child_layout.size.height as f64,
                    ),
                );
                let location = kurbo::Point::new(
                    child_layout.location.x as f64,
                    child_layout.location.y as f64,
                );

                if let Some(child) = self.widgets.get_mut(&node) {
                    ctx.run_layout(child, &child_bc);
                    ctx.place_child(child, location);
                }
            }
        }

        let Some(root_layout) = vm.root_layout() else {
            return bc.min();
        };
        let root_size = Size::new(
            root_layout.size.width as f64,
            root_layout.size.height as f64,
        );
        bc.constrain(root_size)
    }

    fn paint(
        &mut self,
        _ctx: &mut masonry::core::PaintCtx<'_>,
        _props: &masonry::core::PropertiesRef<'_>,
        _scene: &mut masonry::vello::Scene,
    ) {
    }

    fn accessibility_role(&self) -> masonry::accesskit::Role {
        masonry::accesskit::Role::GraphicsObject
    }

    fn accessibility(
        &mut self,
        _ctx: &mut masonry::core::AccessCtx<'_>,
        _props: &masonry::core::PropertiesRef<'_>,
        _node: &mut masonry::accesskit::Node,
    ) {
    }

    fn children_ids(&self) -> masonry::core::ChildrenIds {
        let mut ids = ChildrenIds::new();
        for widget in self.widgets.values() {
            ids.push(widget.id());
        }
        ids
    }

    fn on_text_event(
        &mut self,
        _ctx: &mut masonry::core::EventCtx<'_>,
        _props: &mut masonry::core::PropertiesMut<'_>,
        event: &masonry::core::TextEvent,
    ) {
        let _ = self
            .event_handler
            .handle_event(rune_events::InputEvent::TextEvent(event.clone().into()));
    }

    fn on_pointer_event(
        &mut self,
        _ctx: &mut masonry::core::EventCtx<'_>,
        _props: &mut masonry::core::PropertiesMut<'_>,
        _event: &masonry::core::PointerEvent,
    ) {
        let _ = self
            .event_handler
            .handle_event(rune_events::InputEvent::PointerEvent);
    }
}

pub struct EmacsBuffer {
    content: Arc<WindowContent>,
    layout: taffy::Layout,
    text_layout: Layout<BrushIndex>,
    brushes: Vec<Brush>,
}

impl EmacsBuffer {
    fn new(content: Arc<WindowContent>, layout: taffy::Layout) -> Self {
        Self {
            content,
            layout,
            text_layout: Layout::new(),
            brushes: Vec::new(),
        }
    }

    fn layout_text(
        &mut self,
        font_cx: &mut FontContext,
        layout_cx: &mut LayoutContext<BrushIndex>,
    ) {
        let content = self.content.as_text_buffer().unwrap();
        let mut builder = layout_cx.ranged_builder(font_cx, &content.text, 1., true);
        for (range, face) in &content.spans {
            face.build_style(&mut builder, range.clone());
        }
        builder.build_into(&mut self.text_layout, &content.text);
    }
}

impl Widget for EmacsBuffer {
    type Action = ();

    fn register_children(&mut self, _ctx: &mut masonry::core::RegisterCtx<'_>) {}

    fn layout(
        &mut self,
        _ctx: &mut masonry::core::LayoutCtx<'_>,
        _props: &mut masonry::core::PropertiesMut<'_>,
        bc: &masonry::core::BoxConstraints,
    ) -> Size {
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
