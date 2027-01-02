//! Seeded noise. Integer hashing only, so a seed gives the same values
//! everywhere.

/// Mixes a seed with a number into a new seed.
pub fn mix(seed: u64, value: i64) -> u64 {
    // SplitMix64's finalizer.
    let mut z = seed ^ (value as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// A value from 0 to 1 for a whole number.
pub fn unit(seed: u64, value: i64) -> f64 {
    (mix(seed, value) >> 11) as f64 / (1u64 << 53) as f64
}

/// Standard deviation of [`smooth`] noise.
pub const DEVIATION: f64 = 0.2145;

/// Smooth noise from 0 to 1, with one feature per unit of distance.
pub fn smooth(seed: u64, x: f64, y: f64) -> f64 {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (ease(x - x0), ease(y - y0));
    let corner = |dx: i64, dy: i64| unit(mix(seed, x0 as i64 + dx), y0 as i64 + dy);
    let top = lerp(corner(0, 0), corner(1, 0), fx);
    let bottom = lerp(corner(0, 1), corner(1, 1), fx);
    lerp(top, bottom, fy)
}

pub fn ease(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
