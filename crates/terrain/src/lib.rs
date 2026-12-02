pub mod noisegen;
pub mod settings;
pub(crate) mod spherecubemap;

use glam::Vec3;
use noise::NoiseFn;

use crate::settings::{ClimateSettings, PaletteSettings, ShapeSettings};
use crate::spherecubemap::SphereCubeMap;

/// Struct containing all the settings to generate a planet
#[derive(Debug, Default, Clone, PartialEq)]
pub struct TerrainSettings {
    pub shape: ShapeSettings,
    pub climate: ClimateSettings,
    pub palette: PaletteSettings,
}

/// Struct that holds the Surface point you sample
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Surface {
    pub albedo: Vec3,
    pub water: bool,
    pub elevation: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Terrain {
    /// Holds the terrain settings
    settings: TerrainSettings,
    /// Holds elevation, temperature and humidity
    eth_map: SphereCubeMap,
}

impl Terrain {
    /// Helper function to generate a SphereCubeMap of Elevation/Temperature/Humidity from the settings
    fn generate_map(settings: &TerrainSettings) -> SphereCubeMap {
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
    pub fn new(settings: TerrainSettings) -> Self {
        Terrain {
            eth_map: Terrain::generate_map(&settings),
            settings,
        }
    }

    /// Call this when shape setting changes and you want to update the terrain in consequence
    pub fn update_shape(&mut self, settings: &TerrainSettings) {
        self.eth_map = Terrain::generate_map(settings);
    }

    /// Samples a point which is the normalised direction on the sphere
    pub fn sample(&self, point: Vec3) -> Surface {
        let [e_raw, t_raw, h_raw] = self.eth_map.sample(point).to_array();
        let sea_level = self.settings.climate.sea_level;
        // Clamp
        let e = e_raw.clamp(0., 1.);
        let mut t = t_raw.clamp(0., 1.);
        let h = h_raw.clamp(0., 1.);
        // Temperature
        t = lerp(
            t,
            1. - point.y.abs(),
            self.settings.climate.latitude_influence,
        );
        // Height above sea level in [0, 1], 1 being the highest point
        let land_height = if sea_level < 1. {
            ((e - sea_level) / (1. - sea_level)).max(0.)
        } else {
            0.
        };
        t -= self.settings.climate.altitude_influence * land_height;
        t = t.clamp(0., 1.);

        // Color depending on above or beneath water
        let water = e < sea_level;
        let albedo = if water {
            water_color(e, t, &self.settings)
        } else {
            land_color(e, t, h, &self.settings)
        };

        Surface {
            albedo,
            water,
            elevation: e,
        }
    }

    /// Get the albedo at a point on the sphere in the sphere's reference frame
    pub fn albedo(&self, point: Vec3) -> Vec3 {
        self.sample(point).albedo
    }
}

/// Water color: shallow to deep with depth, fading into ice below the ice temperature
fn water_color(elevation: f32, temperature: f32, settings: &TerrainSettings) -> Vec3 {
    let sea_level = settings.climate.sea_level;
    let depth = (sea_level - elevation) / sea_level;
    let water = lerpvec(
        settings.palette.shallow_water,
        settings.palette.deep_water,
        depth,
    );
    // 0 is full ice at temperature 0, 1 is open water from the ice temperature up
    let open_water = smoothstep(0., settings.climate.ice_temperature, temperature);
    lerpvec(settings.palette.ice, water, open_water)
}

/// Land color: the biome for the climate, fading in from the beach just above sea level
fn land_color(elevation: f32, temperature: f32, humidity: f32, settings: &TerrainSettings) -> Vec3 {
    let biome = biome_color(&settings.palette.biomes, temperature, humidity);
    let height = elevation - settings.climate.sea_level;
    let beach_blend = smoothstep(0., settings.climate.beach_width, height);
    lerpvec(settings.palette.beach, biome, beach_blend)
}

/// Bilinear interpolation in the 3x3 biome table, `temperature` and `humidity` in `[0, 1]`
/// with the table's rows and columns at 0, 0.5 and 1
fn biome_color(biomes: &[[Vec3; 3]; 3], temperature: f32, humidity: f32) -> Vec3 {
    let t = temperature.clamp(0., 1.) * 2.;
    let h = humidity.clamp(0., 1.) * 2.;
    // Lower row and column of the 2x2 block to blend, at most 1 so +1 stays in the table
    let t0 = (t.floor() as usize).min(1);
    let h0 = (h.floor() as usize).min(1);
    let (tf, hf) = (t - t0 as f32, h - h0 as f32);

    let colder = lerpvec(biomes[t0][h0], biomes[t0][h0 + 1], hf);
    let warmer = lerpvec(biomes[t0 + 1][h0], biomes[t0 + 1][h0 + 1], hf);
    lerpvec(colder, warmer, tf)
}

/// Smooth 0 to 1 transition as `x` goes from `edge0` to `edge1`, 1 when the edges are equal
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    if edge1 <= edge0 {
        return 1.;
    }
    let x = ((x - edge0) / (edge1 - edge0)).clamp(0., 1.);
    x * x * (3. - 2. * x)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn lerpvec(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a + (b - a) * t
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f32 = 1e-5;

    fn assert_vec3_approx_eq(actual: Vec3, expected: Vec3) {
        assert!(
            (actual - expected).length() < EPSILON,
            "expected {:?}, got {:?}",
            expected,
            actual
        );
    }

    /// Table where each entry encodes its own position: (row, column, 0)
    fn indexed_biomes() -> [[Vec3; 3]; 3] {
        std::array::from_fn(|t| std::array::from_fn(|h| Vec3::new(t as f32, h as f32, 0.)))
    }

    #[test]
    fn test_biome_color_hits_table_entries() {
        let biomes = indexed_biomes();
        assert_vec3_approx_eq(biome_color(&biomes, 0., 0.), Vec3::new(0., 0., 0.));
        assert_vec3_approx_eq(biome_color(&biomes, 0.5, 1.), Vec3::new(1., 2., 0.));
        assert_vec3_approx_eq(biome_color(&biomes, 1., 1.), Vec3::new(2., 2., 0.));
    }

    #[test]
    fn test_biome_color_interpolates_between_entries() {
        let biomes = indexed_biomes();
        // A quarter of the way is halfway between the first two rows and columns
        assert_vec3_approx_eq(biome_color(&biomes, 0.25, 0.75), Vec3::new(0.5, 1.5, 0.));
    }

    #[test]
    fn test_water_color_freezes_when_cold() {
        let settings = TerrainSettings::default();
        let elevation = settings.climate.sea_level / 2.;
        let warm = settings.climate.ice_temperature;

        assert_vec3_approx_eq(water_color(elevation, 0., &settings), settings.palette.ice);
        let open = water_color(elevation, warm, &settings);
        let halfway = settings
            .palette
            .shallow_water
            .lerp(settings.palette.deep_water, 0.5);
        assert_vec3_approx_eq(open, halfway);
    }

    #[test]
    fn test_land_color_beach_fades_into_biome() {
        let settings = TerrainSettings::default();
        let sea_level = settings.climate.sea_level;
        let biome = biome_color(&settings.palette.biomes, 0.5, 0.5);

        // At sea level it is all beach, past the beach width it is all biome
        let shore = land_color(sea_level, 0.5, 0.5, &settings);
        assert_vec3_approx_eq(shore, settings.palette.beach);
        let inland = land_color(
            sea_level + settings.climate.beach_width,
            0.5,
            0.5,
            &settings,
        );
        assert_vec3_approx_eq(inland, biome);
    }
}
