
use masonry::core::WidgetId;
use masonry_winit::app::{
    MasonryUserEvent, WindowId,
};

use masonry_winit::winit::event_loop::EventLoopProxy;

pub mod action;
pub mod app;
pub mod view;
pub mod widget;

pub use render;
pub use rune_events;
pub use rune_events::ui_events::EventHandler;
pub use xilem;

pub struct EventReceiver {
    proxy: EventLoopProxy<MasonryUserEvent>,
    window_id: WindowId,
    widget_id: WidgetId,
}

impl EventReceiver {
    pub fn recv<T: anymore::AnyDebug + Send>(&mut self, event: T) -> anyhow::Result<()> {
        self.proxy
            .send_event(MasonryUserEvent::Action(
                self.window_id,
                Box::new(event),
                self.widget_id,
            ))
            .map_err(|e| anyhow::anyhow!("loop closed on {e:?}"))
    }
}
