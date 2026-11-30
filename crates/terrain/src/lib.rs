pub(crate) mod spherecubemap;
pub mod noisegen;
pub mod settings;

use std::slice::GetDisjointMutError;

use glam::Vec3;
use noise::{NoiseFn, Perlin};

use crate::spherecubemap::SphereCubeMap;
use crate::settings::{PaletteSettings,ClimateSettings, ShapeSettings};

#[derive(Debug, Default, Clone, PartialEq)]
pub struct TerrainSettings {
    pub shape : ShapeSettings,
    pub climate : ClimateSettings,
    pub palette : PaletteSettings,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Surface {
    pub albedo : Vec3, 
    pub water : bool,
    pub elevation : f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Terrain {
    /// Holds the terrain settings
    settings : TerrainSettings,
    /// Holds elevation, temperature and humidity
    eth_map : SphereCubeMap,
}

impl Terrain {

    /// Helper function to generate a SphereCubeMap of Elevation/Temperature/Humidity from the settings
    fn generate_map(settings : &TerrainSettings) -> SphereCubeMap {
        let e_noise = noisegen::build_noise(settings.shape.elevation);
        let t_noise = noisegen::build_noise(settings.shape.temperature);
        let h_noise = noisegen::build_noise(settings.shape.humidity);

        SphereCubeMap::generate(settings.shape.resolution, |point| {
            let p = point.as_dvec3().to_array();

            let e = (e_noise.get(p) * 0.5 + 0.5) as f32;
            let t = (t_noise.get(p) * 0.5 + 0.5) as f32;
            let h = (h_noise.get(p) * 0.5 + 0.5) as f32;

            Vec3::new(e, t, h)
        })
    }

    /// Create a new terrain with the given settings
    pub fn new(settings : TerrainSettings) -> Self {
        Terrain{
            eth_map : Terrain::generate_map(&settings),
            settings,
        }
    }

    /// Call this when shape setting changes and you want to update the terrain in consequence
    pub fn update_shape(&mut self, settings : &TerrainSettings) {
        self.eth_map = Terrain::generate_map(settings);
    }

    pub fn sample(&self, point : Vec3) -> Surface {
        let [e,t,h] = self.eth_map.sample(point).to_array();
        Surface::default() // TODO
    }

    /// Get the albedo at a point on the sphere in the sphere's reference frame
    pub fn albedo(&self, point : Vec3) -> Vec3 {
        self.sample(point).albedo
    }
}
