//! Kubelka–Munk color: how pigment in a layer becomes reflected light.
//!
//! Each pigment absorbs (K) and scatters (S) light per meter of thickness.
//! Both add up by volume in a mixture, which is why blue and yellow make green.

/// A value for each band of light: red, green, blue.
pub type Band = [f32; 3];

/// Reflectance a masstone is held within, since K has no value at 0 and a
/// perfect white would absorb nothing.
const REFLECTANCE: std::ops::RangeInclusive<f32> = 0.002..=0.985;

/// Absorption and scattering, per meter or summed over a thickness.
#[derive(Debug, Clone, Copy, Default)]
pub struct Optics {
    pub k: Band,
    pub s: Band,
}

impl Optics {
    /// From the color of an opaque layer and how strongly it scatters.
    pub fn from_masstone(masstone: Band, scattering: f32) -> Self {
        let k = masstone.map(|r| {
            let r = r.clamp(*REFLECTANCE.start(), *REFLECTANCE.end());
            scattering * (1.0 - r) * (1.0 - r) / (2.0 * r)
        });
        Self {
            k,
            s: [scattering; 3],
        }
    }

    pub fn add(&mut self, other: &Self, amount: f32) {
        for band in 0..3 {
            self.k[band] += other.k[band] * amount;
            self.s[band] += other.s[band] * amount;
        }
    }

    /// Color of this layer over a backing. K and S must already be summed over
    /// the layer's thickness.
    pub fn over(&self, backing: Band) -> Band {
        std::array::from_fn(|band| {
            let (k, s, under) = (self.k[band], self.s[band], backing[band]);
            if s <= 0.0 {
                return under;
            }
            let a = 1.0 + k / s;
            let b = (a * a - 1.0).sqrt();
            let depth = b * s;
            let (tanh, cosh) = (depth.tanh(), depth.cosh());
            let below = a * tanh + b;
            let reflected = tanh / below;
            let passed = b / cosh / below;
            reflected + passed * passed * under / (1.0 - reflected * under)
        })
    }
}

pub fn linear_to_srgb(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

pub fn srgb_to_linear(v: f32) -> f32 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLUE: Band = [0.01, 0.02, 0.2];

    fn layer(thickness: f32) -> Band {
        let mut sum = Optics::default();
        sum.add(&Optics::from_masstone(BLUE, 1.0), thickness);
        sum.over([0.8; 3])
    }

    #[test]
    fn a_thick_layer_shows_its_masstone_and_a_thin_one_its_backing() {
        let (thick, thin) = (layer(1000.0), layer(1e-6));
        for band in 0..3 {
            assert!((thick[band] - BLUE[band]).abs() < 1e-4);
            assert!((thin[band] - 0.8).abs() < 1e-3);
        }
        assert_eq!(layer(0.0), [0.8; 3]);
    }
}
