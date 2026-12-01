use std::error::Error;
use std::sync::Arc;

use winit::window::Window;

use crate::asset::texture::TextureObject;
use crate::render::camera::Camera;
use crate::render::camera::CameraResources;
use crate::render::demo;
use crate::render::draw::DrawItem;
use crate::render::frame::FrameSettings;
use crate::render::graphics::Graphics;
use crate::render::pipeline;

pub struct Renderer {
    gfx: Graphics,
    pipeline: wgpu::RenderPipeline,
    camera_resources: CameraResources,
    draws: Vec<DrawItem>,
    frame: FrameSettings,
}

impl Renderer {
    pub fn new(window: Arc<Window>) -> Result<Self, Box<dyn Error>> {
        let gfx = Graphics::new(window)?;

        // Layouts are the contract: they must exist before the pipeline that uses them.
        let texture_layout = TextureObject::bind_group_layout(gfx.device());
        let camera_layout = CameraResources::bind_group_layout(gfx.device());
        let pipeline = pipeline::create_pipeline(
            gfx.device(),
            gfx.format(),
            &[Some(&texture_layout), Some(&camera_layout)],
        )?;

        let camera_resources = CameraResources::new(
            gfx.device(),
            &camera_layout,
            &Camera::default(),
            gfx.aspect(),
        );
        let draws = demo::scene(&gfx, &texture_layout)?;

        Ok(Self {
            gfx,
            pipeline,
            camera_resources,
            draws,
            frame: FrameSettings::default(),
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.gfx.resize(width, height);
    }

    pub fn render(&mut self, camera: &Camera) {
        let Some(frame) = self.gfx.acquire() else {
            return;
        };

        self.camera_resources
            .update(self.gfx.queue(), camera, self.gfx.aspect());

        let mut encoder = self
            .gfx
            .device()
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("render pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &frame.view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(self.frame.clear_color),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: self.gfx.depth_view(),
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                ..Default::default()
            });
            render_pass.set_pipeline(&self.pipeline);
            render_pass.set_bind_group(1, self.camera_resources.bind_group(), &[]);
            for draw in &self.draws {
                draw.draw(&mut render_pass);
            }
        }
        self.gfx.queue().submit(Some(encoder.finish()));
        self.gfx.queue().present(frame.texture);
    }
}
