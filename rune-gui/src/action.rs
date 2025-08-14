use render::viewmodel::TaffyId;

#[derive(Debug)]
pub enum UpdateAction {
    UpdateWindow(TaffyId),
    UpdateLayout,
}
