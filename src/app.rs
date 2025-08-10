#![allow(unused)]
use std::sync::Arc;

use render::renderer::Renderer;
use rune_events::{Event, KeyInput, ModifiersState};
use vello::util::RenderSurface;
use vello::{util::RenderContext };
use vello::{wgpu, RendererOptions, Scene};
use winit::{
    application::ApplicationHandler, dpi::LogicalSize, event::WindowEvent, window::Window,
};


pub struct RenderStateActive<'s> {
    surface: RenderSurface<'s>,
    window: Arc<Window>,
}

pub enum RenderState<'s> {
    Suspended(Option<Arc<Window>>),
    Active(RenderStateActive<'s>),
}

pub struct App<'s, R: Renderer> {
    renderer: R,
    context: RenderContext,

    render_state: RenderState<'s>,

    // pub scene: Scene,

    // pub disp: Disp,

    tx: crossbeam::channel::Sender<Event>,
}

impl<'s> ApplicationHandler<rune_events::Command> for App<'s> {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let RenderState::Suspended(cached_window) = &mut self.render_state else {
            return;
        };
        let window = cached_window.take().unwrap_or_else(|| {
            Arc::new(
                event_loop
                    .create_window(
                        Window::default_attributes()
                            .with_inner_size(LogicalSize::new(1920, 1080)) // TODO make configurable
                            .with_resizable(true)
                            .with_title("rgui"),
                    )
                    .unwrap(),
            )
        });
        let size = window.inner_size();
        log::trace!("resumed at size {} {}", size.width, size.height);
        let surface_future = self.context.create_surface(
            window.clone(),
            size.width,
            size.height,
            wgpu::PresentMode::AutoVsync,
        );
        let surface = pollster::block_on(surface_future).expect("Error creating surface");
        log::debug!(
            "surface size: {} {}",
            surface.config.width,
            surface.config.height
        );
        let renderer = Renderer::new(
            &self.context.devices[0].device,
            RendererOptions {
                use_cpu: false,
                antialiasing_support: vello::AaSupport::all(),
                num_init_threads: None,
            },
        )
        .expect("Couldn't create renderer");
        self.render_state = RenderState::Active(RenderStateActive { surface, window });
        self.renderer = Some(renderer);
    }

    fn user_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        event: rgui_events::Command,
    ) {
        let render_state = match &mut self.render_state {
            RenderState::Active(state) => state,
            _ => return,
        };
        match event {
            _ => todo!()
        }
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        let render_state = match &mut self.render_state {
            RenderState::Active(state) if state.window.id() == window_id => state,
            _ => return,
        };
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                log::debug!("resizing window with size {}, {}", size.width, size.height);
                self.context
                    .resize_surface(&mut render_state.surface, size.width, size.height);
                if let Err(e) = self.disp.resize(size.width as f32, size.height as f32) {
                    log::error!("Error resizing display: {}", e);
                }
                // render_state.window.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                // TODO find a way to use self.redraw
                self.renderer.
            }
            WindowEvent::MouseInput {
                device_id,
                state,
                button,
            } => {}
            WindowEvent::MouseWheel {
                device_id,
                delta,
                phase,
            } => {
                log::trace!("mouse wheel event: {:?}", delta);
                match delta {
                    winit::event::MouseScrollDelta::LineDelta(x, y) => {
                        let id = self.disp.frame.selected_window.into();
                        self.disp
                            .scroll(ScrollEvent {
                                ty: crate::display::ScrollType::LineScroll(1),
                                scroll_up: true,
                                id,
                            })
                            .unwrap();
                        render_state.window.request_redraw();
                    }
                    winit::event::MouseScrollDelta::PixelDelta(pos) => {}
                }
            }
            WindowEvent::KeyboardInput {
                device_id,
                event,
                is_synthetic,
            } => {
                let key = event.logical_key;
                match key {
                    // winit::keyboard::Key::Named(named_key) => todo!(),
                    winit::keyboard::Key::Character(c) => {
                        if event.state.is_pressed() {
                            // let id = self.disp.frame.selected_window.into();
                            // let pos = self.disp.get_cursor_pos_selected().unwrap();

                            // self.disp
                            //     .grid_insert(GridInsert {
                            //         id,
                            //         pos,
                            //         content: c.to_string(),
                            //     })
                            //     .unwrap();
                            log::trace!("accepting keyboard input of {}", c);
                            let modifier = ModifiersState::new(false, false, false, false);
                            self.tx
                                .send(Event::KeyInput(KeyInput {
                                    key: c.chars().nth(0).unwrap(),
                                    modifier,
                                }))
                                .unwrap();
                            render_state.window.request_redraw();
                        }
                    }
                    // winit::keyboard::Key::Unidentified(native_key) => todo!(),
                    // winit::keyboard::Key::Dead(_) => todo!(),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn suspended(&mut self, _event_loop: &winit::event_loop::ActiveEventLoop) {
        if let RenderState::Active(state) = &mut self.render_state {
            self.render_state = RenderState::Suspended(Some(state.window.clone()));
        }
        // TODO
    }
}

impl App<'_> {
    pub fn new(tx: crossbeam::channel::Sender<Event>) -> Self {
        App {
            renderer: None,
            context: RenderContext::new(),
            render_state: RenderState::Suspended(None),
            scene: Scene::new(),

            disp: Disp::new("root", 1920.0, 1080.0),
            tx,
        }
    }
}