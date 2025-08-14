use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

use render::frame_layout::FrameLayout;
use render::viewmodel::{FrameState, TextBuffer, ViewModel, Window, WindowContent};
use rune_events::{InputEvent, TextEvent};
use rune_gui::{
    EventHandler,
    app::{AppData, app_logic},
};
use xilem::{EventLoop, Xilem};

struct SimpleHandler {
    vm: Arc<RwLock<ViewModel>>,
    frame_layout: FrameLayout,
}

unsafe impl Send for SimpleHandler {}
unsafe impl Sync for SimpleHandler {}

impl SimpleHandler {
    fn new(vm: Arc<RwLock<ViewModel>>, frame_layout: FrameLayout) -> Self {
        Self { vm, frame_layout }
    }
}

impl EventHandler for SimpleHandler {
    fn handle_event(&self, event: InputEvent) -> anyhow::Result<()> {
        match event {
            InputEvent::TextEvent(text_event) => {
                if let TextEvent::Keyboard(key) = text_event {
                    let mut vm = self.vm.write().unwrap();

                    let vm_dbg = vm.get_main_frame().unwrap();
                    // println!("viewmodel: {:?} windows len: {}", vm_dbg, vm_dbg.windows.len());

                    let mainframe = vm.get_main_frame_mut().unwrap();
                    mainframe.windows.insert(
                        self.frame_layout.menu_bar,
                        Window::new(
                            Arc::new(WindowContent::TextBuffer(TextBuffer {
                                text: "asd".to_string(),
                                spans: Vec::new(),
                            })),
                            *self.frame_layout.get(self.frame_layout.menu_bar)?,
                        ),
                    );
                    mainframe.dirty = true;
                    // let (w1, w2) = self.frame_layout.hsplit(self.frame_layout.main)?;
                }
                Ok(())
            }
            InputEvent::PointerEvent => Ok(()),
        }
    }
}

pub fn run() -> anyhow::Result<()> {
    // let event_loop = xilem::EventLoop::with_user_event().build()?;
    let mut viewmodel = ViewModel::new();
    let frame_layout = FrameLayout::new(1920.0, 1080.0);
    // let (w1, w2) = frame_layout.hsplit(frame_layout.main)?;
    let mut windows = HashMap::new();
    windows.insert(
        frame_layout.main,
        Window::new(
            Arc::new(WindowContent::TextBuffer(TextBuffer {
                text: "hello".to_string(),
                spans: Vec::new(),
            })),
            *frame_layout.get(frame_layout.main)?,
        ),
    );
    viewmodel.frames.insert(
        viewmodel.main_frame_id,
        FrameState::new(*frame_layout.get(frame_layout.root)?, windows),
    );
    let viewmodel = Arc::new(RwLock::new(viewmodel));
    let vm = viewmodel.clone();
    let event_handler = Arc::new(SimpleHandler::new(vm, frame_layout));
    let state = AppData::new(viewmodel, event_handler);
    let app = Xilem::new(state, app_logic);
    app.run_in(EventLoop::with_user_event())?;
    Ok(())
}

fn main() {
    env_logger::init();
    run().unwrap();
}
