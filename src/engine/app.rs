use crate::engine::entity::{Entity, Vec2};
use crate::engine::renderer::RenderContext;
use crate::engine::scene::Scene;
use crate::engine::ui::inspector_panel;
use crate::engine::ui::scene_panel;
use std::collections::HashSet;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::window::WindowId;

pub struct EngineApp {
    context: Option<RenderContext>,
    scene: Scene,
    selected_entity: Option<usize>,
    held_keys: HashSet<PhysicalKey>,
}

impl EngineApp {
    pub fn new() -> Self {
        let mut scene = Scene::new();
        scene.add_entity(Entity::new("Test Entity", Vec2 { x: 0.0, y: 0.0 }, None));

        Self {
            context: None,
            scene,
            selected_entity: None,
            held_keys: HashSet::new(),
        }
    }

    fn should_forward_to_imgui(&mut self, event: &WindowEvent) -> bool {
        match event {
            WindowEvent::KeyboardInput { event, .. } => {
                let key = event.physical_key.clone();
                match event.state {
                    ElementState::Pressed => {
                        if event.repeat || self.held_keys.contains(&key) {
                            return false;
                        }
                        self.held_keys.insert(key);
                        true
                    }
                    ElementState::Released => {
                        self.held_keys.remove(&key);
                        true
                    }
                }
            }
            WindowEvent::Focused(false) => {
                self.held_keys.clear();
                true
            }
            _ => true,
        }
    }
}

impl ApplicationHandler for EngineApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.context = Some(RenderContext::new(event_loop));
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let should_forward = self.should_forward_to_imgui(&event);
        let ctx = match self.context.as_mut() {
            Some(c) => c,
            None => return,
        };

        if should_forward {
            ctx.platform.handle_event::<()>(
                ctx.imgui.io_mut(),
                &ctx.window,
                &winit::event::Event::WindowEvent {
                    window_id: ctx.window.id(),
                    event: event.clone(),
                },
            );
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                ctx.draw(|ui| {
                    scene_panel::draw(ui, &mut self.scene, &mut self.selected_entity);
                    inspector_panel::draw(ui, &mut self.scene, &self.selected_entity);
                });
                ctx.window.request_redraw();
            }
            _ => {},
        }
    }
}

pub fn run() {
    let event_loop = EventLoop::new().unwrap();
    let mut app = EngineApp::new();
    event_loop.run_app(&mut app).unwrap();
}
