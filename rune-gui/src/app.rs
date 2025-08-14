use std::{
    sync::{Arc, RwLock},
    time::Duration,
};

use render::viewmodel::ViewModel;
use rune_events::ui_events::EventHandler;
use xilem::{
    AnyWidgetView, AppState, EventLoop, WidgetView, WindowId, WindowOptions, Xilem,
    core::{View, fork},
    view::task_raw,
};

use crate::view::{FrameView, frame};

pub struct AppData {
    pub viewmodel: Arc<RwLock<ViewModel>>,
    need_rerender: bool,
    running: bool,
    main_window_id: WindowId,
    event_handler: Arc<dyn EventHandler>,
}

impl AppData {
    pub fn new(viewmodel: Arc<RwLock<ViewModel>>, event_handler: Arc<dyn EventHandler>) -> Self {
        Self {
            viewmodel,
            need_rerender: true,
            running: true,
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
) -> impl Iterator<
    Item = (
        WindowId,
        WindowOptions<AppData>,
        Box<AnyWidgetView<AppData>>,
    ),
> + use<> {
    let main_frame_id = data.viewmodel.read().unwrap().main_frame_id;
    let main_frame: FrameView<AppData, (), ()> = frame(
        main_frame_id,
        data.viewmodel.clone(),
        data.event_handler.clone(),
    );
    let viewmodel = data.viewmodel.clone();
    std::iter::once((
        data.main_window_id,
        WindowOptions::new("rune").on_close(|state: &mut AppData| {
            state.running = false;
        }),
        fork(
            main_frame,
            task_raw(
                move |proxy| {
                    let viewmodel = viewmodel.clone();
                    async move {
                        let mut interval = xilem::tokio::time::interval(Duration::from_secs(1));
                        loop {
                            println!("checking updates...");
                            interval.tick().await;
                            let vm = viewmodel.read().unwrap();
                            let main_frame = vm.get_main_frame().unwrap();
                            if main_frame.dirty {
                                proxy.message(());
                            }
                        }
                    }
                },
                |data: &mut AppData, ()| {
                    data.need_rerender = true;
                },
            ),
        )
        .boxed(),
    ))
}

pub fn run(event_handler: Arc<dyn EventHandler>) -> anyhow::Result<()> {
    // let event_loop = xilem::EventLoop::with_user_event().build()?;
    let viewmodel = ViewModel::new();
    let viewmodel = Arc::new(RwLock::new(viewmodel));
    let state = AppData {
        viewmodel,
        need_rerender: true,
        running: true,
        main_window_id: WindowId::next(),
        event_handler,
    };
    let app = Xilem::new(state, app_logic);
    app.run_in(EventLoop::with_user_event())?;
    Ok(())
}
