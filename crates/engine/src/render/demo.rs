use std::error::Error;

use cgmath::prelude::*;

use crate::asset::texture;
use crate::render::draw::DrawItem;
use crate::render::graphics::Graphics;
use crate::render::instance::{Instance, InstanceBuffer};
use crate::render::mesh::Mesh;

const NUM_INSTANCES_PER_ROW: u32 = 10;
const INSTANCE_DISPLACEMENT: cgmath::Vector3<f32> = cgmath::Vector3::new(
    NUM_INSTANCES_PER_ROW as f32 * 0.5,
    0.0,
    NUM_INSTANCES_PER_ROW as f32 * 0.5,
);

/// Temporary demo scene. Delete once the game supplies its own draws.
pub fn scene(
    gfx: &Graphics,
    texture_layout: &wgpu::BindGroupLayout,
) -> Result<Vec<DrawItem>, Box<dyn Error>> {
    let (texture, resources) =
        texture::load_texture(gfx.device(), gfx.queue(), texture_layout, None)?;

    let instances = (0..NUM_INSTANCES_PER_ROW)
        .flat_map(|z| {
            (0..NUM_INSTANCES_PER_ROW).map(move |x| {
                let position = cgmath::Vector3 {
                    x: x as f32,
                    y: 0.0,
                    z: z as f32,
                } - INSTANCE_DISPLACEMENT;

                let rotation = if position.is_zero() {
                    // this is needed so an object at (0, 0, 0) won't get scaled to zero
                    // as Quaternions can affect scale if they're not created correctly
                    cgmath::Quaternion::from_axis_angle(cgmath::Vector3::unit_z(), cgmath::Deg(0.0))
                } else {
                    cgmath::Quaternion::from_axis_angle(position.normalize(), cgmath::Deg(45.0))
                };

                Instance { position, rotation }
            })
        })
        .collect::<Vec<_>>();

    Ok(vec![DrawItem::new(
        Mesh::pentagon(gfx.device()),
        InstanceBuffer::new(gfx.device(), &instances),
        texture,
        resources.bind_group,
    )])
}
