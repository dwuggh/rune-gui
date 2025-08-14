use std::sync::Arc;

pub use taffy::NodeId as TaffyId;
use taffy::{Layout, NodeId};

pub type HashMap<K, V> = std::collections::HashMap<K, V>;

use crate::face::Face;

pub type FrameId = u64;

#[derive(Debug)]
pub struct ViewModel {
    pub frames: HashMap<FrameId, FrameState>,
    pub main_frame_id: FrameId,
}

#[derive(Debug)]
pub struct FrameState {
    pub dirty: bool,
    pub root_layout: Layout,
    pub windows: HashMap<NodeId, Window>,
}

#[derive(Debug)]
pub struct Window {
    pub dirty: bool,
    // TODO
    pub content: Arc<WindowContent>,
    pub layout: Layout,
}

impl Window {
    pub fn new(content: Arc<WindowContent>, layout: Layout) -> Self {
        Self { dirty: true, content, layout }
    }
}

#[derive(Clone, Debug)]
pub enum WindowContent {
    TextBuffer(TextBuffer),
}

#[derive(Clone, Debug)]
pub struct TextBuffer {
    pub text: String,
    pub spans: Vec<(std::ops::Range<usize>, Face)>,
}

impl WindowContent {
    pub fn as_text_buffer(&self) -> Option<&TextBuffer> {
        match self {
            Self::TextBuffer(v) => Some(v),
        }
    }
}

impl FrameState {
    pub fn new(root_layout: Layout, windows: HashMap<NodeId, Window>) -> Self {
        Self { dirty: false, root_layout, windows }
    }

    pub fn root_layout(&self) -> taffy::Layout {
        self.root_layout
    }

    pub fn get_window(&self, id: NodeId) -> Option<&Window> {
        self.windows.get(&id)
    }

    pub fn get_window_mut(&mut self, id: NodeId) -> Option<&mut Window> {
        self.windows.get_mut(&id)
    }
}


impl ViewModel {
    pub fn new() -> ViewModel {
        let frames = HashMap::default();
        ViewModel {
            frames,
            main_frame_id: 0,
        }
    }

    pub fn get_main_frame(&self) -> Option<&FrameState> {
        self.frames.get(&self.main_frame_id)
    }

    pub fn get_main_frame_mut(&mut self) -> Option<&mut FrameState> {
        self.frames.get_mut(&self.main_frame_id)
    }
}
