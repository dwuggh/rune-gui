use std::collections::HashMap;
use std::sync::Arc;

use masonry::core::{BoxConstraints, NewWidget, WidgetMut};
use masonry::kurbo;
use masonry::{
    core::{Widget, WidgetPod},
    kurbo::Size,
};
use render::taffy::Layout;
use render::viewmodel::FrameId;
use rune_events::ui_events::EventHandler;

use super::EmacsWindow;

pub struct WidgetWithLayout {
    pub widget: WidgetPod<EmacsWindow>,
    pub layout: Layout,
}

impl WidgetWithLayout {
    fn new(widget: WidgetPod<EmacsWindow>, layout: Layout) -> Self {
        Self { widget, layout }
    }
}

pub struct EmacsFrame {
    pub(crate) widgets: HashMap<u64, WidgetWithLayout>,
    event_handler: Arc<dyn EventHandler>,
    layout: Layout,
    frame_id: FrameId,
}

impl EmacsFrame {
    pub fn new(frame_id: FrameId, layout: Layout, event_handler: Arc<dyn EventHandler>) -> Self {
        Self {
            frame_id,
            widgets: HashMap::new(),
            event_handler,
            layout,
        }
    }

    pub fn insert_window(this: &mut WidgetMut<'_, Self>, child: EmacsWindow, idx: u64) {
        println!("inserting window: {idx}");
        // this.widget.insert_window_inner(child, idx);
    }

    pub fn insert_window_inner(&mut self, child: NewWidget<EmacsWindow>, idx: u64) {
        let layout = child.widget.data.layout;
        let widget = child.to_pod();
        self.widgets.insert(
            idx,
            WidgetWithLayout {
                widget,
                layout,
            },
        );
    }

    pub fn child_mut<'t>(this: &'t mut WidgetMut<'_, Self>, id: u64) -> WidgetMut<'t, EmacsWindow> {
        this.ctx
            .get_mut(&mut this.widget.widgets.get_mut(&id).unwrap().widget)
    }
}

impl Widget for EmacsFrame {
    type Action = ();

    fn register_children(&mut self, ctx: &mut masonry::core::RegisterCtx<'_>) {
        println!("calling register children...");
        for child in self.widgets.values_mut() {
            ctx.register_child(&mut child.widget);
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

        let root_size = Size::new(
            self.layout.size.width as f64,
            self.layout.size.height as f64,
        );

        for window in self.widgets.values_mut() {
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

            ctx.run_layout(&mut window.widget, &child_bc);
            ctx.place_child(&mut window.widget, location);
        }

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
        self.widgets.values().map(|w| w.widget.id()).collect()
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
