use std::collections::{HashMap, HashSet};
use std::sync::{Arc, RwLock};

use masonry::core::{BoxConstraints, ChildrenIds, NewWidget};
use masonry::{
    core::{Widget, WidgetPod},
    kurbo::Size,
};
use render::taffy::NodeId;
use render::viewmodel::FrameId;
use render::{
    kurbo::{self},
    viewmodel::ViewModel,
};
use rune_events::ui_events::EventHandler;

use super::EmacsWindow;

pub struct EmacsFrame {
    pub(crate) viewmodel: Arc<RwLock<ViewModel>>,
    pub(crate) widgets: HashMap<NodeId, WidgetPod<EmacsWindow>>,
    event_handler: Arc<dyn EventHandler>,
    frame_id: FrameId,
}

impl EmacsFrame {
    pub fn new(
        viewmodel: Arc<RwLock<ViewModel>>,
        frame_id: FrameId,
        event_handler: Arc<dyn EventHandler>,
    ) -> Self {
        Self {
            viewmodel,
            frame_id,
            widgets: HashMap::new(),
            event_handler,
        }
    }

    pub fn update_children(&mut self) {
        let mut kept_nodes = HashSet::new();
        let mut nodes_to_add = Vec::new();
        let mut nodes_to_update = Vec::new();
        let mut nodes_to_remove = Vec::new();
        let mut vm = self.viewmodel.write().unwrap();
        let frame = vm.frames.get_mut(&self.frame_id).unwrap();
        println!("updating children...");
        println!("{:?}", frame);

        // Collect all widget node IDs first
        let widget_node_ids: Vec<_> = frame.windows.keys().copied().collect();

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
            if let Some(window) = frame.get_window_mut(node_id)
                && window.dirty
            {
                window.dirty = false;
                nodes_to_update.push(node_id);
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
            if let Some(window) = frame.get_window_mut(node) {
                let layout = window.layout;
                let window_widget = NewWidget::new(EmacsWindow::new(&window.content, layout));
                self.widgets.insert(node, window_widget.to_pod());
                window.dirty = false;
            }
        }
        println!(
            "key of widgets: {:?}",
            self.widgets.keys().collect::<Vec<_>>()
        );
        frame.dirty = false;
    }
}

impl Widget for EmacsFrame {
    type Action = ();

    fn register_children(&mut self, ctx: &mut masonry::core::RegisterCtx<'_>) {
        println!("calling register children...");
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
        // self.update_children();

        println!("calling layout in frame...");
        let Ok(vm) = self.viewmodel.write() else {
            return bc.min();
        };
        let frame_layout = vm.frames.get(&self.frame_id).unwrap();

        // Only layout widget nodes (those that have window data)
        for (id, window) in frame_layout.windows.iter() {
            let child_bc = BoxConstraints::new(
                Size::new(0., 0.),
                Size::new(
                    window.layout.size.width as f64,
                    window.layout.size.height as f64,
                ),
            );
            let location = kurbo::Point::new(
                window.layout.location.x as f64,
                window.layout.location.y as f64,
            );

            if let Some(child) = self.widgets.get_mut(id) {
                ctx.run_layout(child, &child_bc);
                ctx.place_child(child, location);
            }
        }

        let root_size = Size::new(
            frame_layout.root_layout.size.width as f64,
            frame_layout.root_layout.size.height as f64,
        );
        bc.constrain(root_size)
    }

    fn paint(
        &mut self,
        _ctx: &mut masonry::core::PaintCtx<'_>,
        _props: &masonry::core::PropertiesRef<'_>,
        _scene: &mut masonry::vello::Scene,
    ) {
        println!("calling paint on frame...");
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
        ctx: &mut masonry::core::EventCtx<'_>,
        _props: &mut masonry::core::PropertiesMut<'_>,
        event: &masonry::core::TextEvent,
    ) {
        println!("handled");
        ctx.set_handled();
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
