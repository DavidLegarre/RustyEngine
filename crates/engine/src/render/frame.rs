/// One acquired swapchain image: the texture to present and the view the pass
/// renders into.
pub struct Frame {
    pub texture: wgpu::SurfaceTexture,
    pub view: wgpu::TextureView,
}

/// Per-frame policy that the game will eventually own (sky colour, etc.).
/// Depth clear stays with the pipeline, whose compare mode decides it.
pub struct FrameSettings {
    pub clear_color: wgpu::Color,
}

impl Default for FrameSettings {
    fn default() -> Self {
        Self {
            clear_color: wgpu::Color::BLACK,
        }
    }
}
