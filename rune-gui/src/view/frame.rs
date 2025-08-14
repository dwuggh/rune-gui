use std::{
    marker::PhantomData,
    sync::{Arc, RwLock},
};

use masonry::core::Widget;
use render::viewmodel::{FrameId, ViewModel};
use rune_events::ui_events::EventHandler;
use xilem::{
    Pod, ViewCtx,
    core::{View, ViewMarker, ViewSequence},
};

use crate::widget::EmacsFrame;

pub struct FrameView<State, Action, Seq> {
    frame_id: FrameId,
    phantom: PhantomData<fn() -> (State, Action, Seq)>,
    viewmodel: Arc<RwLock<ViewModel>>,
    event_handler: Arc<dyn EventHandler>,
}

impl<State, Action, Seq> std::fmt::Debug for FrameView<State, Action, Seq> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FrameView")
            .field("frame_id", &self.frame_id)
            .field("viewmodel", &self.viewmodel)
            .finish()
    }
}

impl<State, Action, Seq> ViewMarker for FrameView<State, Action, Seq> {}
impl<State, Action, Seq> View<State, Action, ViewCtx> for FrameView<State, Action, Seq>
where
    State: 'static,
    Action: 'static,
    Seq: ViewSequence<State, Action, ViewCtx, Pod<dyn Widget>>,
{
    type Element = Pod<EmacsFrame>;

    type ViewState = ();

    fn build(&self, ctx: &mut ViewCtx, app_state: &mut State) -> (Self::Element, Self::ViewState) {
        println!("building...");
        let mut widget = EmacsFrame::new(
            self.viewmodel.clone(),
            self.frame_id,
            self.event_handler.clone(),
        );
        widget.update_children();
        let pod = ctx.create_pod(widget);
        (pod, ())
    }

    fn rebuild(
        &self,
        prev: &Self,
        (): &mut Self::ViewState,
        ctx: &mut ViewCtx,
        mut element: xilem::core::Mut<'_, Self::Element>,
        _: &mut State,
    ) {
        println!("self: {:?} \n prev: {:?}", self, prev);
        println!("rebuilding...");
        element.widget.update_children();
        element.ctx.children_changed();
        element.ctx.request_render();
        println!("rebuild finished...");
        // todo!()
    }

    fn teardown(
        &self,
        view_state: &mut Self::ViewState,
        ctx: &mut ViewCtx,
        element: xilem::core::Mut<'_, Self::Element>,
        app_state: &mut State,
    ) {
        ctx.teardown_leaf(element);
        // todo!()
    }

    fn message(
        &self,
        view_state: &mut Self::ViewState,
        message: &mut xilem::core::MessageContext,
        element: xilem::core::Mut<'_, Self::Element>,
        app_state: &mut State,
    ) -> xilem::core::MessageResult<Action> {
        println!("messaging...");
        xilem::core::MessageResult::Nop
    }
}

pub fn frame<State, Action, Seq>(
    frame_id: FrameId,
    viewmodel: Arc<RwLock<ViewModel>>,
    event_handler: Arc<dyn EventHandler>,
) -> FrameView<State, Action, Seq>
where
    Seq: ViewSequence<State, Action, ViewCtx, Pod<dyn Widget>>,
{
    FrameView {
        phantom: PhantomData,
        viewmodel,
        event_handler,
        frame_id,
    }
}
