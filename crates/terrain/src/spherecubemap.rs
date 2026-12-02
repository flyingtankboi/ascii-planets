use glam::{USizeVec2, Vec2, Vec3};

#[derive(Debug, Clone, PartialEq)]
pub struct SphereCubeMap {
    pub res: usize,
    /// Order: [+X, -X, +Y, -Y, +Z, -Z], storing linear RGB albedo in [0.0, 1.0]
    pub faces: [Vec<Vec3>; 6],
}

impl SphereCubeMap {
    /// Generates a cube map by evaluating `noise_fn` at every normalized 3D sphere point.
    pub fn generate<F>(res: usize, mut noise_fn: F) -> Self
    where
        F: FnMut(Vec3) -> Vec3,
    {
        let faces = std::array::from_fn(|face| {
            let mut pixels = vec![Vec3::ZERO; res * res];

            for y in 0..res {
                for x in 0..res {
                    let uv = (Vec2::new(x as f32, y as f32) + 0.5) / res as f32 * 2.0 - 1.0;
                    let dir = face_uv_to_dir(face, uv);
                    pixels[y * res + x] = noise_fn(dir);
                }
            }

            pixels
        });

        Self { res, faces }
    }

    /// Fetches a bilinearly interpolated RGB albedo (`Vec3` in [0.0, 1.0]) for any 3D point on the sphere.
    pub fn sample(&self, pos: Vec3) -> Vec3 {
        if pos.length_squared() == 0.0 {
            return Vec3::ZERO;
        }

        let (face, uv) = dir_to_face_uv(pos);
        let max_idx = (self.res - 1) as f32;

        let coord = (uv * max_idx).clamp(Vec2::ZERO, Vec2::splat(max_idx));
        let p0 = coord.floor().as_usizevec2();
        let p1 = (p0 + 1).min(USizeVec2::splat(self.res - 1));
        let t = coord.fract();

        let grid = &self.faces[face];
        let c00 = grid[p0.y * self.res + p0.x];
        let c10 = grid[p0.y * self.res + p1.x];
        let c01 = grid[p1.y * self.res + p0.x];
        let c11 = grid[p1.y * self.res + p1.x];

        let top = c00.lerp(c10, t.x);
        let bottom = c01.lerp(c11, t.x);
        top.lerp(bottom, t.y)
    }
}

fn face_uv_to_dir(face: usize, uv: Vec2) -> Vec3 {
    let raw = match face {
        0 => Vec3::new(1.0, -uv.y, -uv.x),  // +X
        1 => Vec3::new(-1.0, -uv.y, uv.x),  // -X
        2 => Vec3::new(uv.x, 1.0, uv.y),    // +Y
        3 => Vec3::new(uv.x, -1.0, -uv.y),  // -Y
        4 => Vec3::new(uv.x, -uv.y, 1.0),   // +Z
        _ => Vec3::new(-uv.x, -uv.y, -1.0), // -Z
    };
    raw.normalize()
}

fn dir_to_face_uv(dir: Vec3) -> (usize, Vec2) {
    let a = dir.abs();
    let (face, ma, uc, vc) = if a.x >= a.y && a.x >= a.z {
        if dir.x > 0.0 {
            (0, a.x, -dir.z, -dir.y)
        } else {
            (1, a.x, dir.z, -dir.y)
        }
    } else if a.y >= a.x && a.y >= a.z {
        if dir.y > 0.0 {
            (2, a.y, dir.x, dir.z)
        } else {
            (3, a.y, dir.x, -dir.z)
        }
    } else if dir.z > 0.0 {
        (4, a.z, dir.x, -dir.y)
    } else {
        (5, a.z, -dir.x, -dir.y)
    };

    let uv = (Vec2::new(uc, vc) / ma + 1.0) * 0.5;
    (face, uv)
}
