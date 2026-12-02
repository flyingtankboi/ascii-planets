//! Demo scenes you can load with command line --demo

use clap::ValueEnum;
use crossterm::terminal;
use glam::{Quat, Vec3};
use std::f32::consts::FRAC_PI_3;

use render::settings::{GlyphRampChoice, Settings};
use render::stages::map::MapSettings;
use render::stages::quantize::{GlyphRamp, QuantizeSettings};
use render::stages::shading::{DiffuseModel, ShadeSettings, StarSettings};
use render::stages::tonemap::ToneMapSettings;
use scene::Scene;
use scene::camera::{Camera, CameraType};
use scene::geometry::Pose;
use scene::light::{Light, LightType};
use scene::planet::Planet;
use terrain::TerrainSettings;
use terrain::noisegen::{NoiseKind, NoiseSettings};
use terrain::settings::{ClimateSettings, PaletteSettings, ShapeSettings};

/// Enum to store the different demos
#[derive(Clone, ValueEnum)]
pub enum DemoOption {
    /// Simple planet
    Simple,
    /// Three planets with colored lights
    Color,
    /// A moon casting its shadow on a planet
    Eclipse,
    /// Colored point lights and a spot light, with a moon in the spot light's beam
    Lights,
    /// Three worlds from the same generator: earth like, desert and frozen
    Worlds,
    /// A close up of an alien world with ridged mountain ranges
    Alien,
}

impl DemoOption {
    /// Gives the corresponding demo scene and settings
    pub fn build(&self) -> (Scene, Settings) {
        let scene = match self {
            DemoOption::Simple => demo_scene(),
            DemoOption::Color => demo_color_scene(),
            DemoOption::Eclipse => demo_eclipse_scene(),
            DemoOption::Lights => demo_lights_scene(),
            DemoOption::Worlds => demo_worlds_scene(),
            DemoOption::Alien => demo_alien_scene(),
        };
        (scene, demo_settings())
    }
}

/// Height / width ratio of one terminal cell, from the window size in pixels.
/// Returns None if the terminal doesn't report its pixel size.
pub fn terminal_cell_aspect() -> Option<f32> {
    let size = terminal::window_size().ok()?;
    if size.width == 0 || size.height == 0 || size.columns == 0 || size.rows == 0 {
        return None;
    }
    let cell_width = size.width as f32 / size.columns as f32;
    let cell_height = size.height as f32 / size.rows as f32;
    Some(cell_height / cell_width)
}

/// Simple demo scene: one planet lit from the top left, with a dim ambient light.
fn demo_scene() -> Scene {
    let sun_direction = Vec3::new(1., -0.5, 1.).normalize();
    Scene {
        planets: vec![
            Planet::from_geometry(Vec3::new(0., 0., 5.), 2.)
                .with_terrain(TerrainSettings::default()),
        ],
        lights: vec![
            Light {
                pose: Pose::new(Vec3::ZERO, Quat::from_rotation_arc(Vec3::Z, sun_direction)),
                light_type: LightType::DirectionalLight,
                color: Vec3::new(2.5, 2.5, 2.5),
            },
            Light {
                pose: Pose::default(),
                light_type: LightType::AmbientLight,
                color: Vec3::new(0.1, 0.1, 0.1),
            },
        ],
        camera: Camera::new(CameraType::Perspective {
            fov_radian: FRAC_PI_3,
        }),
    }
}

/// Temporary complex demo scene: three planets, lit by a warm sun from the
/// front left, a cyan rim light from behind and a magenta glow from below.
fn demo_color_scene() -> Scene {
    Scene {
        planets: vec![
            // Gas giant in the back
            Planet::from_geometry(Vec3::new(1.5, 0.5, 10.), 3.5),
            // Moon in front, on the left
            Planet::from_geometry(Vec3::new(-2.5, -1., 6.), 2.),
            // Small moon in front of the giant, on the right
            Planet::from_geometry(Vec3::new(1.8, -1.3, 4.5), 1.1),
        ],
        lights: vec![
            directional_light(Vec3::new(1., -0.4, 0.6), Vec3::new(1.6, 0.9, 0.4)),
            directional_light(Vec3::new(-1., 0.1, -0.3), Vec3::new(0.2, 0.9, 1.8)),
            directional_light(Vec3::new(0., 1., 0.2), Vec3::new(0.8, 0.1, 0.6)),
            ambient_light(Vec3::new(0.02, 0.01, 0.04)),
        ],
        camera: Camera::new(CameraType::Perspective {
            fov_radian: FRAC_PI_3,
        }),
    }
}

/// Eclipse demo: a sun from the left, a moon between it and the planet casting a round
/// shadow on the lit side.
fn demo_eclipse_scene() -> Scene {
    let sun_direction = Vec3::new(1., -0.2, 0.4).normalize();
    // Point on the lit side of the planet where the shadow lands, moon placed towards the sun
    let shadow_center = 2. * Vec3::new(-0.6, 0.2, -0.75).normalize();
    let moon_position = shadow_center - 1.3 * sun_direction;
    Scene {
        planets: vec![
            Planet::from_geometry(Vec3::ZERO, 2.),
            Planet::from_geometry(moon_position, 0.5),
        ],
        lights: vec![
            directional_light(sun_direction, Vec3::new(1.4, 1.2, 1.)),
            ambient_light(Vec3::new(0.01, 0.01, 0.02)),
        ],
        // Turned towards the sun so the moon is in view, the orbit camera keeps this orientation
        camera: Camera::with_pose(
            Pose::new(Vec3::ZERO, Quat::from_rotation_y(0.6)),
            CameraType::Perspective {
                fov_radian: FRAC_PI_3,
            },
        ),
    }
}

/// Lights demo: a red and a blue point light close to the surface, and a warm spot light
/// drawing a disc on the planet, with a small moon in its beam casting a shadow inside it.
fn demo_lights_scene() -> Scene {
    let spot_position = Vec3::new(0.6, 1.8, -4.);
    let spot_target = Vec3::new(0.2, 0.3, -1.95);
    Scene {
        planets: vec![
            Planet::from_geometry(Vec3::ZERO, 2.),
            // Closer to the surface than to the spot light, so its shadow fits inside the disc
            Planet::from_geometry(spot_position.lerp(spot_target, 0.75), 0.15),
        ],
        lights: vec![
            point_light(Vec3::new(-2.6, 1., -1.6), Vec3::new(6., 0.5, 0.3)),
            point_light(Vec3::new(2.4, -1.4, -1.8), Vec3::new(0.3, 0.6, 3.5)),
            spot_light(spot_position, spot_target, 0.2, Vec3::new(9., 8., 6.)),
            ambient_light(Vec3::new(0.01, 0.01, 0.02)),
        ],
        // Seen from the right so the moon doesn't hide its own shadow
        camera: Camera::with_pose(
            Pose::new(Vec3::ZERO, Quat::from_rotation_y(-0.5)),
            CameraType::Perspective {
                fov_radian: FRAC_PI_3,
            },
        ),
    }
}

/// Worlds demo: the same generator with three settings side by side, seen from further away.
/// Earth like in the middle, a dry desert world on the left and a frozen world on the right.
fn demo_worlds_scene() -> Scene {
    let earth = TerrainSettings::default();

    // No water and no beach: rusty plains with frost caps at the poles
    let desert = TerrainSettings {
        shape: ShapeSettings {
            elevation: NoiseSettings {
                kind: NoiseKind::Billow,
                frequency: 2.,
                ..NoiseSettings::default()
            },
            ..ShapeSettings::default()
        },
        climate: ClimateSettings {
            sea_level: 0.,
            beach_width: 0.,
            latitude_influence: 0.9,
            ..ClimateSettings::default()
        },
        palette: PaletteSettings {
            biomes: [
                [
                    srgb(0.85, 0.8, 0.78),
                    srgb(0.92, 0.9, 0.9),
                    srgb(0.97, 0.97, 1.),
                ],
                [
                    srgb(0.6, 0.3, 0.15),
                    srgb(0.55, 0.27, 0.15),
                    srgb(0.45, 0.22, 0.12),
                ],
                [
                    srgb(0.8, 0.45, 0.2),
                    srgb(0.72, 0.38, 0.18),
                    srgb(0.62, 0.3, 0.15),
                ],
            ],
            ..PaletteSettings::default()
        },
    };

    // Seas frozen everywhere but the equator, icy lands with dark rock where it is warmer
    let frozen = TerrainSettings {
        shape: ShapeSettings {
            elevation: NoiseSettings::default().with_seed(7),
            ..ShapeSettings::default()
        },
        climate: ClimateSettings {
            latitude_influence: 0.8,
            altitude_influence: 0.8,
            ice_temperature: 0.55,
            ..ClimateSettings::default()
        },
        palette: PaletteSettings {
            biomes: [
                [
                    srgb(0.9, 0.93, 0.97),
                    srgb(0.95, 0.97, 1.),
                    srgb(1., 1., 1.),
                ],
                [
                    srgb(0.55, 0.6, 0.65),
                    srgb(0.7, 0.78, 0.85),
                    srgb(0.85, 0.9, 0.95),
                ],
                [
                    srgb(0.3, 0.3, 0.32),
                    srgb(0.4, 0.42, 0.45),
                    srgb(0.55, 0.6, 0.62),
                ],
            ],
            shallow_water: srgb(0.15, 0.35, 0.5),
            deep_water: srgb(0.03, 0.08, 0.2),
            ice: srgb(0.8, 0.9, 1.),
            ..PaletteSettings::default()
        },
    };

    let planet = |x: f32, terrain| {
        Planet::from_geometry(Vec3::new(x, 0., 0.), 1.)
            .with_tilt(0.4)
            .with_spin_speed(0.3)
            .with_terrain(terrain)
    };

    // Far enough to see the three planets, the orbit camera keeps this altitude
    let mut camera = Camera::new(CameraType::Perspective {
        fov_radian: FRAC_PI_3,
    });
    camera.altitude = 4.5;

    Scene {
        planets: vec![planet(0., earth), planet(-2.6, desert), planet(2.6, frozen)],
        lights: vec![
            directional_light(Vec3::new(1., -0.3, 0.8), Vec3::splat(2.5)),
            ambient_light(Vec3::splat(0.05)),
        ],
        camera,
    }
}

/// Alien demo: ridged noise gives sharp mountain ranges, with a purple and teal palette
/// and glowing turquoise seas.
fn demo_alien_scene() -> Scene {
    let alien = TerrainSettings {
        shape: ShapeSettings {
            elevation: NoiseSettings {
                kind: NoiseKind::RidgedMulti,
                frequency: 1.8,
                octaves: 7,
                ..NoiseSettings::default()
            },
            ..ShapeSettings::default()
        },
        // Ridged noise is mostly high, so a high sea level turns the ridges into island chains
        // and a strong altitude influence turns their crests into cold pale peaks
        climate: ClimateSettings {
            sea_level: 0.65,
            latitude_influence: 0.4,
            altitude_influence: 0.9,
            beach_width: 0.03,
            ..ClimateSettings::default()
        },
        palette: PaletteSettings {
            biomes: [
                [
                    srgb(0.35, 0.2, 0.5),
                    srgb(0.5, 0.35, 0.7),
                    srgb(0.85, 0.8, 1.),
                ],
                [
                    srgb(0.55, 0.15, 0.45),
                    srgb(0.2, 0.55, 0.5),
                    srgb(0.1, 0.45, 0.35),
                ],
                [
                    srgb(0.95, 0.55, 0.2),
                    srgb(0.85, 0.3, 0.4),
                    srgb(0.6, 0.1, 0.35),
                ],
            ],
            shallow_water: srgb(0.2, 0.9, 0.75),
            deep_water: srgb(0.05, 0.15, 0.35),
            beach: srgb(0.95, 0.75, 0.85),
            ice: srgb(0.8, 1., 0.95),
        },
    };

    Scene {
        planets: vec![
            Planet::from_geometry(Vec3::ZERO, 2.)
                .with_tilt(0.3)
                .with_spin_speed(0.15)
                .with_terrain(alien),
        ],
        lights: vec![
            directional_light(Vec3::new(1., -0.2, 0.6), Vec3::new(2.4, 2.2, 2.)),
            // Faint magenta from the other side so the night side isn't black
            directional_light(Vec3::new(-1., 0.3, 0.2), Vec3::new(0.25, 0.05, 0.3)),
            ambient_light(Vec3::new(0.02, 0.01, 0.03)),
        ],
        camera: Camera::new(CameraType::Perspective {
            fov_radian: FRAC_PI_3,
        }),
    }
}

/// Converts a color picked on screen (sRGB) to the linear RGB the palettes expect
fn srgb(r: f32, g: f32, b: f32) -> Vec3 {
    Vec3::new(r, g, b).map(|c| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    })
}

/// Directional light travelling along `direction`
fn directional_light(direction: Vec3, color: Vec3) -> Light {
    Light {
        pose: Pose::new(
            Vec3::ZERO,
            Quat::from_rotation_arc(Vec3::Z, direction.normalize()),
        ),
        light_type: LightType::DirectionalLight,
        color,
    }
}

/// Point light at `position`, its color is divided by the distance squared
fn point_light(position: Vec3, color: Vec3) -> Light {
    Light {
        pose: Pose::new(position, Quat::IDENTITY),
        light_type: LightType::PointLight,
        color,
    }
}

/// Spot light at `position` aimed at `target`, with a cone of half-angle `angle` in radian
fn spot_light(position: Vec3, target: Vec3, angle: f32, color: Vec3) -> Light {
    let direction = (target - position).normalize();
    Light {
        pose: Pose::new(position, Quat::from_rotation_arc(Vec3::Z, direction)),
        light_type: LightType::SpotLight { angle },
        color,
    }
}

/// Ambient light coming from everywhere
fn ambient_light(color: Vec3) -> Light {
    Light {
        pose: Pose::default(),
        light_type: LightType::AmbientLight,
        color,
    }
}

/// Demo settings for all the demos
fn demo_settings() -> Settings {
    Settings {
        shade_settings: ShadeSettings {
            diffuse: DiffuseModel::Lambert,
            cell_aspect: terminal_cell_aspect().unwrap_or(ShadeSettings::default().cell_aspect),
            samples_x: 2,
            samples_y: 4,
            star_settings : StarSettings::default(),
        },
        tone_settings: ToneMapSettings::default(),
        map_settings: MapSettings::default(),
        quantize_settings: QuantizeSettings {
            glyph_ramp: GlyphRamp {
                ramp: GlyphRampChoice::Medium.chars().to_vec(),
            },
        },
    }
}
