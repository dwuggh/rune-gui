use std::sync::{Arc, Mutex};

use render::{viewmodel::Window, FaceMap};
use xilem::{
    core::{View, ViewMarker}, Pod, ViewCtx
};

use crate::{app::AppData, widget::EmacsWindow};

#[derive(Clone, Debug)]
pub struct WindowView {
    pub window_id: u64,
    pub window: Window,
    pub face_map: Arc<Mutex<FaceMap>>,
}

impl ViewMarker for WindowView {}
impl<Action> View<AppData, Action, ViewCtx> for WindowView {
    type Element = Pod<EmacsWindow>;

    type ViewState = WindowViewState;

    fn build(&self, ctx: &mut ViewCtx, app_state: &mut AppData) -> (Self::Element, Self::ViewState) {
        let widget = ctx.create_pod(EmacsWindow::new(&self.window, self.face_map.clone(), app_state.brush_map.clone()));
        (widget, None)
    }

    fn rebuild(
        &self,
        prev: &Self,
        view_state: &mut Self::ViewState,
        ctx: &mut ViewCtx,
        mut element: xilem::core::Mut<'_, Self::Element>,
        app_state: &mut AppData,
    ) {
        let need_relayout = element.widget.data.content.upgrade().is_none();
        element.widget.data = self.window.clone();
        if need_relayout {
            element.ctx.request_render();
        }
    }

    fn teardown(
        &self,
        view_state: &mut Self::ViewState,
        ctx: &mut ViewCtx,
        element: xilem::core::Mut<'_, Self::Element>,
        app_state: &mut AppData,
    ) {
        // *view_state = Some(*element.widget);
        // drop(element);
        // todo!()
    }

    fn message(
        &self,
        view_state: &mut Self::ViewState,
        message: &mut xilem::core::MessageContext,
        element: xilem::core::Mut<'_, Self::Element>,
        app_state: &mut AppData,
    ) -> xilem::core::MessageResult<Action> {
        todo!()
    }
}

type WindowViewState = Option<EmacsWindow>;