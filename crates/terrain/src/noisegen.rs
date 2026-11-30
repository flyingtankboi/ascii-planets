use noise::{
    Billow, Fbm, MultiFractal, NoiseFn, OpenSimplex, Perlin, RidgedMulti,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NoiseKind {
    /// PerlinFbm noise
    PerlinFbm,
    /// SimplexFbm noise
    SimplexFbm,
    /// RidgedMulti noise
    RidgedMulti,
    /// Billow noise
    Billow,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoiseSettings {
    /// Seed used to generate the noise
    pub seed: u32,
    /// The type of noise to use
    pub kind: NoiseKind,
    /// How many levels of detail
    pub octaves: usize, 
    /// Noise frequency
    pub frequency: f64,    
    /// Frequency multiplier 
    pub lacunarity: f64, 
    /// Amplitude decay per octave
    pub persistence: f64,
}

impl NoiseSettings {
    pub fn with_seed(self, seed : u32) -> Self {
        NoiseSettings{seed, ..self}
    }
}

impl Default for NoiseSettings {
    /// A default seed for testing purposes
    fn default() -> Self {
       Self {
            seed: 42,
            kind: NoiseKind::SimplexFbm,
            octaves: 6,
            frequency: 1.5,
            lacunarity: 2.0,
            persistence: 0.5,
        }
    }
}

/// A type to hold any sort of noise function 
pub type Noise = Box<dyn NoiseFn<f64, 3>>;

/// Builds a swappable 3D noise generator from settings
pub(crate) fn build_noise(s: NoiseSettings) -> Noise {
    match s.kind {
        NoiseKind::PerlinFbm => Box::new(
            Fbm::<Perlin>::new(s.seed)
                .set_octaves(s.octaves)
                .set_frequency(s.frequency)
                .set_lacunarity(s.lacunarity)
                .set_persistence(s.persistence),
        ),
        NoiseKind::SimplexFbm => Box::new(
            Fbm::<OpenSimplex>::new(s.seed)
                .set_octaves(s.octaves)
                .set_frequency(s.frequency)
                .set_lacunarity(s.lacunarity)
                .set_persistence(s.persistence),
        ),
        NoiseKind::RidgedMulti => Box::new(
            RidgedMulti::<OpenSimplex>::new(s.seed)
                .set_octaves(s.octaves)
                .set_frequency(s.frequency)
                .set_lacunarity(s.lacunarity)
                .set_persistence(s.persistence),
        ),
        NoiseKind::Billow=> Box::new(
            Billow::<OpenSimplex>::new(s.seed)
                .set_octaves(s.octaves)
                .set_frequency(s.frequency)
                .set_lacunarity(s.lacunarity)
                .set_persistence(s.persistence),
        ),
    }
}