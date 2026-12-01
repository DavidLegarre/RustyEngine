use std::error::Error;
use std::sync::Arc;

use winit::window::Window;

use crate::render::frame::Frame;
use crate::render::gpu::Gpu;
use crate::render::swapchain::Swapchain;

/// Owns the GPU device and the window surface: the only type that knows about
/// winit. Content and frame recording live elsewhere.
pub struct Graphics {
    gpu: Gpu,
    swapchain: Swapchain,
}

impl Graphics {
    pub fn new(window: Arc<Window>) -> Result<Self, Box<dyn Error>> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let surface = instance.create_surface(window.clone())?;

        let (gpu, adapter) = Gpu::from_surface(&instance, &surface)?;
        let swapchain = Swapchain::new(surface, &adapter, gpu.device(), window.inner_size())?;

        Ok(Self { gpu, swapchain })
    }

    pub fn device(&self) -> &wgpu::Device {
        self.gpu.device()
    }

    pub fn queue(&self) -> &wgpu::Queue {
        self.gpu.queue()
    }

    pub fn format(&self) -> wgpu::TextureFormat {
        self.swapchain.format()
    }

    pub fn aspect(&self) -> f32 {
        self.swapchain.aspect()
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.swapchain.resize(self.gpu.device(), width, height);
    }

    pub fn acquire(&self) -> Option<Frame> {
        self.swapchain.acquire(self.gpu.device())
    }

    pub fn depth_view(&self) -> &wgpu::TextureView {
        self.swapchain.depth_view()
    }
}
