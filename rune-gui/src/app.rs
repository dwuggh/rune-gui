use std::sync::{Arc, OnceLock};

use render::{viewmodel::ViewModel, BrushMap};
use rune_events::ui_events::EventHandler;
use xilem::{
    AnyWidgetView, AppState, WidgetView, WindowId, WindowOptions,
    core::{View, fork},
    tokio,
    view::task,
};
use tokio::sync::Mutex;

pub static RX: OnceLock<Mutex<tokio::sync::mpsc::Receiver<ViewModel>>> = OnceLock::new();

pub fn init_rx() -> tokio::sync::mpsc::Sender<ViewModel> {
    let (tx, rx) = tokio::sync::mpsc::channel(32);
    RX.get_or_init(|| {
        tokio::sync::Mutex::new(rx)
    });
    tx
}


use crate::view::{FrameView, frame};


pub struct AppData {
    pub viewmodel: ViewModel,
    pub brush_map: Arc<std::sync::Mutex<BrushMap>>,
    pub running: bool,
    pub main_window_id: WindowId,
    pub event_handler: Arc<dyn EventHandler>,
}

impl AppData {
    pub fn new(viewmodel: ViewModel, event_handler: Arc<dyn EventHandler>) -> Self {
        let mut brush_map = BrushMap::default();
        // TODO HACK
        brush_map.brushes.push(render::peniko::Brush::Solid(render::peniko::Color::BLACK));
        let brush_map = Arc::new(std::sync::Mutex::new(brush_map));
        Self {
            viewmodel,
            running: true,
            brush_map,
            main_window_id: WindowId::next(),
            event_handler,
        }
    }
}

impl AppState for AppData {
    fn keep_running(&self) -> bool {
        self.running
    }
}

pub fn app_logic(
    data: &mut AppData,
    // mut rx: tokio::sync::mpsc::Receiver<ViewModel>,
) -> impl Iterator<
    Item = (
        WindowId,
        WindowOptions<AppData>,
        Box<AnyWidgetView<AppData>>,
    ),
> + use<> {
    let f = &data.viewmodel.frames[0];
    let main_frame: FrameView<AppData, ()> = frame(f, data.event_handler.clone());
    std::iter::once((
        data.main_window_id,
        WindowOptions::new("rune").on_close(|state: &mut AppData| {
            state.running = false;
        }),
        fork(
            main_frame,
            task(
                |proxy| async move {
                    let mut rx = RX.get().unwrap().lock().await;
                    while let Some(vm) = rx.recv().await {
                        proxy.message(vm).unwrap();
                    }
                },
                |data: &mut AppData, vm| {
                    data.viewmodel = vm;
                    // data.need_rerender = true;
                },
            ),
        )
        .boxed(),
    ))
}

// pub fn run(event_handler: Arc<dyn EventHandler>) -> anyhow::Result<()> {
//     // let event_loop = xilem::EventLoop::with_user_event().build()?;
//     let viewmodel = ViewModel::new();
//     let state = AppData {
//         viewmodel,
//         running: true,
//         main_window_id: WindowId::next(),
//         event_handler,
//     };
//     let app = Xilem::new(state, app_logic);
//     app.run_in(EventLoop::with_user_event())?;
//     Ok(())
// }
