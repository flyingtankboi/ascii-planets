use glam::{Quat, Vec3};
use terrain::{Terrain, TerrainSettings};

use crate::geometry::{HasPose, Pose, Sphere};

// Represents the planets in the scene
#[derive(Debug, Clone, PartialEq)]
pub struct Planet {
    /// Pose in 3D space.
    /// see [`Pose`]
    pub pose: Pose,
    /// The simple geometric form used
    pub geometry: Sphere,
    /// Spin speed along its local Y axis in radian per second
    pub spin_speed: f32,
    /// The planets texture
    pub terrain: Option<Terrain>,
}

impl HasPose for Planet {
    fn pose(&self) -> &Pose {
        &self.pose
    }

    fn pose_mut(&mut self) -> &mut Pose {
        &mut self.pose
    }
}

impl Planet {
    /// Creates a planet given only a position and radius for use in simple scenes
    pub fn from_geometry(position: Vec3, radius: f32) -> Self {
        Planet {
            pose: Pose::new(position, Quat::IDENTITY),
            geometry: Sphere { radius },
            spin_speed: 0.,
            terrain: None,
        }
    }

    /// Sets the spin speed of the planet
    pub fn with_spin_speed(self, spin_speed: f32) -> Self {
        Planet { spin_speed, ..self }
    }

    /// Add a tilt with angles in radians
    pub fn with_tilt(self, angle: f32) -> Self {
        let tilt = Quat::from_rotation_z(angle);

        Planet {
            pose: Pose {
                position: self.position(),
                orientation: tilt * self.orientation(),
            },
            ..self
        }
    }

    /// Add a terrain
    pub fn with_terrain(self, terrain: TerrainSettings) -> Self {
        Planet {
            terrain: Some(Terrain::new(terrain)),
            ..self
        }
    }

    /// Get the planet's radius
    pub fn radius(&self) -> f32 {
        self.geometry.radius
    }

    /// Spin for a time dt in millisecond
    pub fn step(&mut self, dt: f32) {
        let delta = Quat::from_rotation_y(self.spin_speed * dt / 1000.);
        self.set_orientation((self.orientation() * delta).normalize());
    }

    /// Gives the albedo of a point (projected to the sphere) of the planet
    pub fn albedo(&self, point: Vec3) -> Vec3 {
        if let Some(terrain) = &self.terrain {
            let offset = point - self.position();

            let p = (self.orientation().inverse() * offset).normalize();
            terrain.albedo(p)
        } else {
            Vec3::new(1., 1., 1.)
        }
    }
}
