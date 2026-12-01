use crate::asset::texture::TextureObject;
use crate::render::instance::InstanceBuffer;
use crate::render::mesh::Mesh;

/// One mesh + instances + texture drawn with the renderer's pipeline.
/// A `Material` (pipeline + bind group) replaces this shape once a second
/// pipeline exists.
pub struct DrawItem {
    mesh: Mesh,
    instances: InstanceBuffer,
    bind_group: wgpu::BindGroup,
    #[allow(dead_code)] // the bind group samples it; keep the texture alive alongside it
    texture: TextureObject,
}

impl DrawItem {
    pub fn new(
        mesh: Mesh,
        instances: InstanceBuffer,
        texture: TextureObject,
        bind_group: wgpu::BindGroup,
    ) -> Self {
        Self {
            mesh,
            instances,
            bind_group,
            texture,
        }
    }

    /// Bind group 0 is the texture slot; group 1 stays with the camera.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_bind_group(0, &self.bind_group, &[]);
        self.instances.bind(pass);
        self.mesh.draw(pass, 0..self.instances.count());
    }
}
