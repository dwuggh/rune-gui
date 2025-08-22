use std::{
    marker::PhantomData,
    num::NonZeroUsize,
    sync::{Arc, Mutex},
};

use lru::LruCache;
use masonry::core::{Widget, WidgetMut};
use render::{
    taffy::Layout,
    viewmodel::{FrameId, FrameState, HashMap}, FaceMap,
};
use rune_events::{ui_events::EventHandler, InputEvent};
use xilem::{
    core::{
        SuperElement, View, ViewElement, ViewId, ViewMarker,
        ViewPathTracker,
    },
    tokio::sync::mpsc::UnboundedSender,
    Pod, ViewCtx,
};

use crate::{
    app::AppData,
    widget::{EmacsFrame, EmacsWindow},
};

use super::window::WindowView;

pub struct ChannelContext {
    tx: Option<UnboundedSender<InputEvent>>,
}

pub struct FrameView<State, Action> {
    frame_id: FrameId,
    layout: Layout,
    face_map: Arc<Mutex<FaceMap>>,
    windows: HashMap<u64, WindowView>,
    phantom: PhantomData<fn() -> (State, Action)>,
    event_handler: Arc<dyn EventHandler>,
}

impl<State, Action> std::fmt::Debug for FrameView<State, Action> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FrameView")
            .field("frame_id", &self.frame_id)
            .field("layout", &self.layout)
            .field("windows", &self.windows)
            .finish()
    }
}

impl<Action> ViewMarker for FrameView<AppData, Action> {}
impl<Action> View<AppData, Action, ViewCtx> for FrameView<AppData, Action>
where
    Action: 'static,
{
    type Element = Pod<EmacsFrame>;

    type ViewState = FrameViewState;

    fn build(
        &self,
        ctx: &mut ViewCtx,
        app_state: &mut AppData,
    ) -> (Self::Element, Self::ViewState) {
        println!("building...");
        let mut widget = EmacsFrame::new(self.frame_id, self.layout, self.event_handler.clone());
        for (id, window) in self.windows.iter() {
            ctx.with_id(ViewId::new(*id), |ctx| {
                let (child, _) = View::<AppData, Action, _>::build(window, ctx, app_state);
                widget.insert_window_inner(child.new_widget, *id);
            });
        }
        let pod = ctx.create_pod(widget);
        (pod, FrameViewState::default())
    }

    fn rebuild(
        &self,
        prev: &Self,
        view_state: &mut Self::ViewState,
        ctx: &mut ViewCtx,
        mut element: xilem::core::Mut<'_, Self::Element>,
        app_state: &mut AppData,
    ) {
        println!("rebuilding...");

        let mut windows_to_add = Vec::new();
        let mut windows_to_keep = Vec::new();
        let mut windows_to_remove = Vec::new();
        for id in self.windows.keys() {
            if prev.windows.contains_key(id) {
                windows_to_keep.push(*id);
            } else {
                windows_to_add.push(*id);
            }
        }

        for id in prev.windows.keys() {
            if !self.windows.contains_key(id) {
                windows_to_remove.push(*id);
            }
        }

        for id in windows_to_keep {
            let window = self.windows.get(&id).unwrap();
            let prev_window = prev.windows.get(&id).unwrap();
            ctx.with_id(ViewId::new(id), |ctx| {
                // let w = element.ctx.get_mut(&mut element.widget.widgets.get_mut(&id).unwrap().widget);
                let w = EmacsFrame::child_mut(&mut element, id);
                let mut state = None;
                View::<AppData, Action, _>::rebuild(
                    window,
                    prev_window,
                    &mut state,
                    ctx,
                    w,
                    app_state,
                );
            });
        }

        for id in windows_to_add {
            // check cache
            let window_view = self.windows.get(&id).unwrap();
            if let Some(window) = view_state.cache.pop(&id) {
                ctx.with_id(ViewId::new(id), |ctx| {
                    // let w = ctx.create_pod(window);
                    EmacsFrame::insert_window(&mut element, window, id);
                    element.ctx.children_changed();
                })
            } else {
                ctx.with_id(ViewId::new(id), |ctx| {
                    let (child, _) = View::<AppData, Action, _>::build(window_view, ctx, app_state);
                    element.widget.insert_window_inner(child.new_widget, id);
                    element.ctx.children_changed();
                    // element.widget.widgets
                })
            }
        }

        for id in windows_to_remove {
            let window_view = prev.windows.get(&id).unwrap();
            let mut w = element.widget.widgets.remove(&id).unwrap();
            // TODO
            ctx.with_id(ViewId::new(id), |ctx| {
                let child = element.ctx.get_mut(&mut w.widget);
                View::<AppData, Action, _>::teardown(window_view, &mut None, ctx, child, app_state);
                element.ctx.remove_child(w.widget);
            });
            // view_state.cache.push(id, w.widget);
        }

        // element.ctx.request_render();
        println!("rebuild finished...");
        // todo!()
    }

    fn teardown(
        &self,
        view_state: &mut Self::ViewState,
        ctx: &mut ViewCtx,
        mut element: xilem::core::Mut<'_, Self::Element>,
        app_state: &mut AppData,
    ) {
        self.windows.iter().map(|(id, w)| {
            View::<AppData, Action, _>::teardown(
                w,
                &mut None,
                ctx,
                EmacsFrame::child_mut(&mut element, *id),
                app_state,
            )
        });
        ctx.teardown_leaf(element);
        // todo!()
    }

    fn message(
        &self,
        view_state: &mut Self::ViewState,
        message: &mut xilem::core::MessageContext,
        element: xilem::core::Mut<'_, Self::Element>,
        app_state: &mut AppData,
    ) -> xilem::core::MessageResult<Action> {
        println!("messaging...");
        xilem::core::MessageResult::Nop
    }
}

pub fn frame<Action>(
    frame_state: &FrameState,
    event_handler: Arc<dyn EventHandler>,
) -> FrameView<AppData, Action> {
    let frame_id = frame_state.id;
    let layout = frame_state.root_layout;
    let windows = frame_state
        .windows
        .iter()
        .map(|(id, w)| {
            (
                *id,
                WindowView {
                    window_id: *id,
                    face_map: frame_state.face_map.clone(),
                    window: w.clone(),
                },
            )
        })
        .collect::<HashMap<_, _>>();
    FrameView {
        phantom: PhantomData,
        windows,
        face_map: frame_state.face_map.clone(),
        event_handler,
        frame_id,
        layout,
    }
}

pub struct FrameElement {
    /// The child widget.
    child: Pod<EmacsWindow>,
}

pub struct FrameElementMut<'w> {
    parent: WidgetMut<'w, EmacsFrame>,
    idx: usize,
}

impl ViewElement for FrameElement {
    type Mut<'w> = FrameElementMut<'w>;
}

impl<Context> SuperElement<Self, Context> for FrameElement {
    fn upcast(ctx: &mut Context, child: Self) -> Self {
        child
    }

    fn with_downcast_val<R>(
        mut this: xilem::core::Mut<'_, Self>,
        f: impl FnOnce(xilem::core::Mut<'_, Self>) -> R,
    ) -> (Self::Mut<'_>, R) {
        let r = {
            let parent = this.parent.reborrow_mut();
            let reborrow = FrameElementMut {
                idx: this.idx,
                parent,
            };
            f(reborrow)
        };
        (this, r)
    }
}

#[derive(Debug)]
pub struct FrameViewState {
    cache: LruCache<u64, EmacsWindow>,
}

impl FrameViewState {
    pub fn new() -> Self {
        let cache = LruCache::new(NonZeroUsize::new(16).unwrap());
        Self { cache }
    }
}

impl Default for FrameViewState {
    fn default() -> Self {
        Self::new()
    }
}
