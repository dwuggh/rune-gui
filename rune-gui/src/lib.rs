use std::sync::{Arc, RwLock};

use action::UpdateAction;
use masonry::core::{ErasedAction, NewWidget, WidgetId};
use masonry::theme::default_property_set;
use masonry_winit::app::{
    AppDriver, DriverCtx, MasonryState, MasonryUserEvent, NewWindow, WindowId,
};
use masonry_winit::winit;

use masonry_winit::winit::event_loop::{EventLoop, EventLoopProxy};
use masonry_winit::winit::window::Window;

pub mod action;
pub mod app;
mod frame;
mod gpu_resources;
mod vello_renderer;
mod view;
mod widget;

pub use render;
use render::viewmodel::ViewModel;
pub use rune_events;
pub use rune_events::ui_events::EventHandler;
use widget::EmacsFrame;

pub struct Driver {
    viewmodel: Arc<RwLock<ViewModel>>,
}

impl Driver {
    pub fn new(viewmodel: Arc<RwLock<ViewModel>>) -> Self {
        Self { viewmodel }
    }
}

impl masonry_winit::app::AppDriver for Driver {
    fn on_action(
        &mut self,
        window_id: WindowId,
        ctx: &mut DriverCtx<'_, '_>,
        widget_id: WidgetId,
        action: ErasedAction,
    ) {
        log::info!("{:?}", action);
        if action.is::<UpdateAction>() {
            let action = action.downcast::<UpdateAction>().unwrap();
            match *action {
                UpdateAction::UpdateWindow(_node_id) => {
                    // let window = vm.layout_tree.get_node_context_mut(node_id).unwrap();
                    ctx.render_root(window_id)
                        .edit_widget(widget_id, |mut widget_mut| {
                            let frame_widget_mut = widget_mut.downcast::<EmacsFrame>();
                            frame_widget_mut.widget.update_children();
                        });
                }
                UpdateAction::UpdateLayout => todo!(),
            }
        }
    }
}

pub struct App {
    masonry_state: MasonryState<'static>,
    app_driver: Box<dyn AppDriver>,
}

impl winit::application::ApplicationHandler<MasonryUserEvent> for App {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        self.masonry_state
            .handle_resumed(event_loop, &mut *self.app_driver);
    }

    fn suspended(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        self.masonry_state.handle_suspended(event_loop);
    }

    fn about_to_wait(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        self.masonry_state.handle_about_to_wait(event_loop);
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        self.masonry_state.handle_window_event(
            event_loop,
            window_id,
            event,
            self.app_driver.as_mut(),
        );
    }

    fn user_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        event: MasonryUserEvent,
    ) {
        self.masonry_state
            .handle_user_event(event_loop, event, self.app_driver.as_mut());
    }

    fn device_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        device_id: winit::event::DeviceId,
        event: winit::event::DeviceEvent,
    ) {
        self.masonry_state.handle_device_event(
            event_loop,
            device_id,
            event,
            self.app_driver.as_mut(),
        );
    }

    fn new_events(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        cause: winit::event::StartCause,
    ) {
        self.masonry_state.handle_new_events(event_loop, cause);
    }

    fn exiting(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        self.masonry_state.handle_exiting(event_loop);
    }

    fn memory_warning(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        self.masonry_state.handle_memory_warning(event_loop);
    }
}

pub fn create_event_loop() -> anyhow::Result<EventLoop<MasonryUserEvent>> {
    let event_loop = EventLoop::with_user_event().build()?;
    Ok(event_loop)
}

pub fn build_app(
    event_handler: Arc<dyn EventHandler>,
    event_loop: &EventLoop<MasonryUserEvent>,
) -> anyhow::Result<(App, EventReceiver)> {
    let viewmodel = Arc::new(RwLock::new(ViewModel::new()));
    let frame = EmacsFrame::new(Arc::clone(&viewmodel), 0, event_handler);

    let window_attributes = Window::default_attributes().with_title("rune");
    let window_id = WindowId::next();
    let widget = NewWidget::new(frame).erased();
    let widget_id = widget.id();
    let frames = vec![NewWindow {
        id: window_id,
        attributes: window_attributes,
        root_widget: widget,
    }];
    let masonry_state =
        MasonryState::new(event_loop.create_proxy(), frames, default_property_set());
    let driver = Driver::new(viewmodel);
    let app = App {
        masonry_state,
        app_driver: Box::new(driver),
    };

    let proxy = event_loop.create_proxy();
    let rx = EventReceiver {
        proxy,
        window_id,
        widget_id,
    };
    Ok((app, rx))
}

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
