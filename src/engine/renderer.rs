use glow::HasContext;
use glutin::context::PossiblyCurrentContext;
use glutin::display::GetGlDisplay;
use glutin::prelude::*;
use glutin::surface::{Surface, WindowSurface};
use glutin_winit::GlWindow;
use imgui_winit_support::{HiDpiMode, WinitPlatform};
use std::time::Instant;
use winit::event_loop::ActiveEventLoop;
use winit::raw_window_handle::HasWindowHandle;
use winit::window::{Window, WindowAttributes};

pub struct RenderContext {
    pub window: Window,
    pub gl_context: PossiblyCurrentContext,
    pub gl_surface: Surface<WindowSurface>,
    pub imgui: imgui::Context,
    pub platform: WinitPlatform,
    pub renderer: imgui_glow_renderer::AutoRenderer,
    last_frame: Instant,
}

impl RenderContext {
    pub fn new(event_loop: &ActiveEventLoop) -> Self {
        let attrs = WindowAttributes::default().with_title("Game Engine");

        let (window, gl_config) = glutin_winit::DisplayBuilder::new()
            .with_window_attributes(Some(attrs))
            .build(
                event_loop,
                glutin::config::ConfigTemplateBuilder::new(),
                |configs| {
                    configs
                        .reduce(|a, b| {
                            if a.num_samples() > b.num_samples() {
                                a
                            } else {
                                b
                            }
                        })
                        .unwrap()
                },
            )
            .unwrap();

        let window = window.unwrap();
        let gl_display = gl_config.display();

        let context_attribs = glutin::context::ContextAttributesBuilder::new()
            .build(Some(window.window_handle().unwrap().into()));

        let gl_context = unsafe {
            gl_display
                .create_context(&gl_config, &context_attribs)
                .unwrap()
        };

        let surface_attribs = window.build_surface_attributes(Default::default()).unwrap();
        let gl_surface = unsafe {
            gl_display
                .create_window_surface(&gl_config, &surface_attribs)
                .unwrap()
        };

        let gl_context = gl_context.make_current(&gl_surface).unwrap();

        let gl =
            unsafe { glow::Context::from_loader_function_cstr(|s| gl_display.get_proc_address(s)) };

        let mut imgui = imgui::Context::create();
        imgui.set_ini_filename(None);
        imgui.io_mut().key_repeat_delay = 0.5;
        imgui.io_mut().key_repeat_rate = 0.05;

        let mut platform = WinitPlatform::new(&mut imgui);
        platform.attach_window(imgui.io_mut(), &window, HiDpiMode::Default);

        let renderer = imgui_glow_renderer::AutoRenderer::new(gl, &mut imgui).unwrap();

        Self {
            window,
            gl_context,
            gl_surface,
            imgui,
            platform,
            renderer,
            last_frame: Instant::now(),
        }
    }

    pub fn draw<F: FnOnce(&imgui::Ui)>(&mut self, f: F) {
        let now = Instant::now();
        self.imgui
            .io_mut()
            .update_delta_time(now.saturating_duration_since(self.last_frame));
        self.last_frame = now;

        self.platform
            .prepare_frame(self.imgui.io_mut(), &self.window)
            .unwrap();
        let ui = self.imgui.frame();
        f(ui);
        unsafe { self.renderer.gl_context().clear(glow::COLOR_BUFFER_BIT) };
        self.platform.prepare_render(ui, &self.window);
        let draw_data = self.imgui.render();
        self.renderer.render(draw_data).unwrap();
        self.gl_surface.swap_buffers(&self.gl_context).unwrap();
    }
}
