use std::error::Error;

use crate::asset::texture::TextureObject;
use crate::render::frame::Frame;

pub struct Swapchain {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    depth: TextureObject,
}

impl Swapchain {
    pub fn new(
        surface: wgpu::Surface<'static>,
        adapter: &wgpu::Adapter,
        device: &wgpu::Device,
        size: winit::dpi::PhysicalSize<u32>,
    ) -> Result<Self, Box<dyn Error>> {
        let config = surface
            .get_default_config(adapter, size.width, size.height)
            .ok_or("Failed to get default surface configuration")?;
        surface.configure(device, &config);
        let depth_texture_dto =
            TextureObject::create_depth_texture(device, &config, "depth_texture");
        Ok(Self {
            surface,
            config,
            depth: depth_texture_dto,
        })
    }

    pub fn format(&self) -> wgpu::TextureFormat {
        self.config.format
    }

    /// Width / height. A minimized window reports height 0, which would make the
    /// projection matrix NaN, so fall back to square.
    pub fn aspect(&self) -> f32 {
        if self.config.height == 0 {
            1.0
        } else {
            self.config.width as f32 / self.config.height as f32
        }
    }

    pub fn resize(&mut self, device: &wgpu::Device, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(device, &self.config);
        self.depth = TextureObject::create_depth_texture(device, &self.config, "depth_texture");
    }

    pub fn acquire(&self, device: &wgpu::Device) -> Option<Frame> {
        match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t)
            | wgpu::CurrentSurfaceTexture::Suboptimal(t) => {
                let view = t
                    .texture
                    .create_view(&wgpu::TextureViewDescriptor::default());
                Some(Frame { texture: t, view })
            }
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(device, &self.config);
                None
            }
            _ => None,
        }
    }

    pub fn depth_view(&self) -> &wgpu::TextureView {
        &self.depth.view
    }
}
