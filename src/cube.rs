#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Voxel {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

const CHUNK: i32 = 16;

impl Voxel {
    pub fn chunk_xz(self) -> (i32, i32) {
        (self.x.div_euclid(CHUNK), self.z.div_euclid(CHUNK))
    }
    pub fn local(self) -> (u8, u8, u8) {
        (
            self.x.rem_euclid(CHUNK) as u8,
            self.y as u8, // valid only if 0 <= y < 256
            self.z.rem_euclid(CHUNK) as u8,
        )
    }
}
