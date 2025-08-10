use std::sync::Arc;

use fxhash::FxHashMap;
pub use taffy::NodeId as TaffyId;
use taffy::{NodeId, TaffyTree};

use crate::face::Face;

pub struct Window<T = ()> {
    pub dirty: bool,
    pub content: Arc<WindowContent>,
    pub widget: Option<T>,
}

pub enum WindowContent {
    TextBuffer(TextBuffer),
}

impl WindowContent {
    pub fn as_text_buffer(&self) -> Option<&TextBuffer> {
        match self {
            Self::TextBuffer(v) => Some(v),
        }
    }
}

pub struct TextBuffer {
    pub text: String,
    pub spans: Vec<(std::ops::Range<usize>, Face)>,
}

pub struct ViewModel<T = ()> {
    pub layout_tree: TaffyTree,
    pub windows: FxHashMap<NodeId, Window<T>>,
    pub root: NodeId,
}

impl<T> ViewModel<T> {
    pub fn new() -> ViewModel<T> {
        let layout_tree = TaffyTree::new();
        let windows = FxHashMap::default();
        let root = NodeId::new(0);
        ViewModel {
            layout_tree,
            windows,
            root,
        }
    }

    pub fn root_layout(&self) -> Option<&taffy::Layout> {
        self.layout_tree.layout(self.root).ok()
    }

    pub fn get_window(&self, id: NodeId) -> Option<&Window<T>> {
        self.windows.get(&id)
    }

    pub fn get_window_mut(&mut self, id: NodeId) -> Option<&mut Window<T>> {
        self.windows.get_mut(&id)
    }

    pub fn nodes(&self) -> Vec<NodeId> {
        let mut result = Vec::new();
        self.nodes_inner(self.root, &mut result);
        result
    }

    fn nodes_inner(&self, id: NodeId, result: &mut Vec<NodeId>) {
        result.push(id);
        if let Ok(children) = self.layout_tree.children(id) {
            for child in children {
                self.nodes_inner(child, result);
            }
        }
    }

    pub fn widget_nodes(&self) -> Vec<NodeId> {
        self.windows.keys().copied().collect()
    }
}
