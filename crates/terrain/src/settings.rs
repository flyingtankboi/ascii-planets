//! Terrain settings, split by what changing them costs:
//! - [`ShapeSettings`]: the noises, changing them regenerates the cube map
//! - [`ClimateSettings`] and [`PaletteSettings`]: applied when sampling, free to change live
use glam::Vec3;

use crate::noisegen::NoiseSettings;

/// Noises baked into the cube map, changing any of these means regenerating it.
/// Every noise is remapped to `[0, 1]` before being stored.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShapeSettings {
    /// Elevation noise, compared to [`ClimateSettings::sea_level`] for land and water
    pub elevation: NoiseSettings,
    /// Temperature noise, mixed with latitude by [`ClimateSettings::latitude_influence`]
    pub temperature: NoiseSettings,
    /// Humidity noise, picks dry to wet biomes
    pub humidity: NoiseSettings,
    /// Cube map resolution, in texels per face side
    pub resolution: usize,
}

impl Default for ShapeSettings {
    fn default() -> Self {
        ShapeSettings {
            elevation: NoiseSettings::default(),
            // Climate varies over larger regions than the relief, hence lower frequencies
            temperature: NoiseSettings {
                seed: 43,
                octaves: 3,
                frequency: 1.,
                ..NoiseSettings::default()
            },
            humidity: NoiseSettings {
                seed: 44,
                octaves: 4,
                frequency: 1.2,
                ..NoiseSettings::default()
            },
            resolution: 256,
        }
    }
}

/// How the baked noises become a climate, applied when sampling.
/// All values are in the `[0, 1]` range of the noises.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClimateSettings {
    /// Elevation below which it is water, controls how much of the planet is land
    pub sea_level: f32,
    /// How much latitude overrides the temperature noise: 0 ignores latitude,
    /// 1 goes from hot at the equator to cold at the poles
    pub latitude_influence: f32,
    /// How much colder land gets from sea level to the highest point
    pub altitude_influence: f32,
    /// Elevation band above sea level colored as beach
    pub beach_width: f32,
    /// Temperature below which water freezes into ice
    pub ice_temperature: f32,
}

impl Default for ClimateSettings {
    fn default() -> Self {
        ClimateSettings {
            sea_level: 0.5,
            latitude_influence: 0.6,
            altitude_influence: 0.5,
            beach_width: 0.02,
            ice_temperature: 0.1,
        }
    }
}

/// Colors of the planet, applied when sampling.
/// Colors are linear RGB albedo in `[0, 1]`, the render converts them to sRGB on screen,
/// so a color picked on screen must be converted from sRGB to linear first.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaletteSettings {
    /// Land biomes, indexed `[temperature][humidity]`:
    /// rows go cold, temperate, hot and columns go dry, medium, wet
    pub biomes: [[Vec3; 3]; 3],
    /// Water color at sea level
    pub shallow_water: Vec3,
    /// Water color at the lowest elevation
    pub deep_water: Vec3,
    /// Color of the band just above sea level, see [`ClimateSettings::beach_width`]
    pub beach: Vec3,
    /// Color of frozen water, see [`ClimateSettings::ice_temperature`]
    pub ice: Vec3,
}

impl Default for PaletteSettings {
    /// Earth like colors
    fn default() -> Self {
        PaletteSettings {
            biomes: [
                // Cold: dry tundra, tundra, snow
                [
                    Vec3::new(0.263, 0.263, 0.214),
                    Vec3::new(0.342, 0.367, 0.319),
                    Vec3::new(0.89, 0.89, 0.955),
                ],
                // Temperate: steppe, grassland, forest
                [
                    Vec3::new(0.319, 0.342, 0.1),
                    Vec3::new(0.1, 0.263, 0.04),
                    Vec3::new(0.015, 0.1, 0.02),
                ],
                // Hot: desert, savanna, rainforest
                [
                    Vec3::new(0.692, 0.477, 0.187),
                    Vec3::new(0.342, 0.274, 0.064),
                    Vec3::new(0.006, 0.073, 0.01),
                ],
            ],
            shallow_water: Vec3::new(0.013, 0.171, 0.263),
            deep_water: Vec3::new(0.002, 0.01, 0.051),
            beach: Vec3::new(0.711, 0.604, 0.319),
            ice: Vec3::new(0.787, 0.89, 1.),
        }
    }
}
