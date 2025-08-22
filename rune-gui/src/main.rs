use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex, RwLock},
};

use render::{face::{Face, TextBrush}, peniko, viewmodel::{FrameState, TextBuffer, ViewModel, Window, WindowContent}, FaceMap, Field};
use render::{frame_layout::FrameLayout, taffy::NodeId};
use rune_events::{InputEvent, TextEvent};
use rune_gui::{
    app::{app_logic, AppData, RX}, view::{frame, FrameView}, EventHandler
};
use xilem::{
    EventLoop, WidgetView, WindowOptions, Xilem,
    core::fork,
    tokio::{
        self,
        sync::mpsc::{Receiver, Sender, UnboundedReceiver, unbounded_channel},
    },
    view::task,
};

struct SimpleHandler {
    frame_layout: FrameLayout,
    windows: Mutex<HashSet<NodeId>>,
    tx: tokio::sync::mpsc::Sender<ViewModel>,
    faces: Arc<Mutex<FaceMap>>,
    window_content: Arc<WindowContent>,
}

unsafe impl Send for SimpleHandler {}
unsafe impl Sync for SimpleHandler {}

impl SimpleHandler {
    fn new(frame_layout: FrameLayout, tx: tokio::sync::mpsc::Sender<ViewModel>) -> Self {
        let mut windows = HashSet::new();
        windows.insert(frame_layout.main);
        let windows = Mutex::new(windows);
        let mut faces = FaceMap::default();
        let mut face = Face::new("default", 14.);
        face.brush = TextBrush::default();
        face.brush.foreground = Field::Explicit(Some(peniko::Color::BLACK));
        let face_name = face.name.clone();
        faces.insert(face);
        let spans = vec![((0..3), face_name)];
        let window_content = WindowContent::TextBuffer(TextBuffer {
            text: "test".to_string(),
            spans,
        });
        let window_content = Arc::new(window_content);
        Self {
            frame_layout,
            tx,
            windows,
            faces: Arc::new(Mutex::new(faces)),
            window_content,
        }
    }
}

impl EventHandler for SimpleHandler {
    fn handle_event(&self, event: InputEvent) -> anyhow::Result<()> {
        match event {
            InputEvent::TextEvent(text_event) => {
                if let TextEvent::Keyboard(key) = text_event {
                    // let mut vm = self.vm.write().unwrap();

                    let vm = self
                        .frame_layout
                        .gen_viewmodel(self.faces.clone(), std::iter::once((self.frame_layout.main, self.window_content.clone())));
                    self.tx.blocking_send(vm).unwrap();

                    // let mut windows = self.windows.lock().unwrap();
                    // if windows.remove(&self.frame_layout.main) {
                    //     // self.frame_layout.split(, direction)
                    // }
                }
                Ok(())
            }
            InputEvent::PointerEvent => Ok(()),
        }
    }
}

pub fn run(tx: Sender<ViewModel>) -> anyhow::Result<()> {
    // let event_loop = xilem::EventLoop::with_user_event().build()?;
    let frame_layout = FrameLayout::new(1920.0, 1080.0);
    // let (w1, w2) = frame_layout.hsplit(frame_layout.main)?;

    let window_content = Arc::new(WindowContent::TextBuffer(TextBuffer {
        text: "hello".to_string(),
        spans: Vec::new(),
    }));
    // let (tx, rx) = tokio::sync::mpsc::channel(32);
    let event_handler = Arc::new(SimpleHandler::new(frame_layout, tx));
    let viewmodel = event_handler.frame_layout.gen_viewmodel(event_handler.faces.clone(), std::iter::empty());
    let state = AppData::new(viewmodel, event_handler);
    let app = Xilem::new(state, app_logic);
    app.run_in(EventLoop::with_user_event())?;
    Ok(())
}

fn main() {
    env_logger::init();
    let (tx, rx) = tokio::sync::mpsc::channel(32);
    RX.get_or_init(|| {
        tokio::sync::Mutex::new(rx)
    });
    run(tx).unwrap();
}
