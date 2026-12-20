//! GPU surface for the checker window.
//!
//! Owns the wgpu device, queue, and surface configuration. The
//! surface is recreated on Android resume and dropped on suspend,
//! because Android can take the window away at any time. Only the
//! egui overlay is drawn; Phase 0a has no 3D scene.

use std::sync::Arc;

use winit::window::Window;

/// Dark blue-grey clear color, so a working frame is obvious and
/// different from a black crash screen.
pub(crate) const CLEAR_COLOR: wgpu::Color = wgpu::Color {
    r: 0.08,
    g: 0.11,
    b: 0.16,
    a: 1.0,
};

pub(crate) struct Gpu {
    pub(crate) surface: wgpu::Surface<'static>,
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    pub(crate) config: wgpu::SurfaceConfiguration,
    pub(crate) egui_renderer: egui_wgpu::Renderer,
    pub(crate) backend_name: String,
    pub(crate) adapter_name: String,
}

impl Gpu {
    pub(crate) fn new(window: Arc<Window>) -> Option<Self> {
        let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
        descriptor.backends = wgpu::Backends::VULKAN | wgpu::Backends::GL;
        let instance = wgpu::Instance::new(descriptor);
        let surface = instance.create_surface(window.clone()).ok()?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }))
        .ok()?;
        let info = adapter.get_info();
        let backend_name = format!("{:?}", info.backend);
        let adapter_name = if info.name.is_empty() {
            "unknown GPU".to_string()
        } else {
            info.name.clone()
        };
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()?;

        let size = window.inner_size();
        let mut config =
            surface.get_default_config(&adapter, size.width.max(1), size.height.max(1))?;
        // Fifo = vsync: FPS follows the display refresh rate.
        config.present_mode = wgpu::PresentMode::Fifo;
        surface.configure(&device, &config);

        let egui_renderer = egui_wgpu::Renderer::new(
            &device,
            config.format,
            egui_wgpu::RendererOptions::default(),
        );

        Some(Self {
            surface,
            device,
            queue,
            config,
            egui_renderer,
            backend_name,
            adapter_name,
        })
    }

    pub(crate) fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
    }
}
