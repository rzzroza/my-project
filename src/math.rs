//! Deterministic math primitives, LCG PRNG, 3D spatial hash, and Value Noise / FBM.

use crate::config::WORLD_SEED;

const NOISE_SIZE: usize = 256;
const NOISE_MASK: i32 = (NOISE_SIZE as i32) - 1;

/// Deterministic 32-bit Linear Congruential Generator matching `LUNA-7` spec (`seed = 90210`).
#[derive(Clone, Debug)]
pub struct LcgRng {
    state: u32,
}

impl LcgRng {
    /// Creates a new generator with the given seed.
    #[must_use]
    pub const fn new(seed: u32) -> Self {
        Self { state: seed }
    }

    /// Creates a generator seeded with `WORLD_SEED` (`90210`).
    #[must_use]
    pub const fn world_default() -> Self {
        Self::new(WORLD_SEED)
    }

    /// Advances the generator and returns the raw `u32` state.
    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        self.state = self.state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.state
    }

    /// Returns a uniform float in `[0.0, 1.0)`.
    #[inline]
    pub fn next_f32(&mut self) -> f32 {
        (self.next_u32() as f32) / 4_294_967_296.0
    }

    /// Returns a uniform float in `[min, max)`.
    #[inline]
    pub fn range_f32(&mut self, min: f32, max: f32) -> f32 {
        min + self.next_f32() * (max - min)
    }

    /// Returns an inclusive integer in `[min, max]`.
    #[inline]
    pub fn range_i32(&mut self, min: i32, max: i32) -> i32 {
        let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
        let span = (hi - lo) as f32 + 1.0;
        let val = (lo as f32 + self.next_f32() * span).floor() as i32;
        val.clamp(lo, hi)
    }

    /// Picks a deterministic element from a non-empty slice.
    #[inline]
    pub fn pick<'a, T>(&mut self, slice: &'a [T]) -> Option<&'a T> {
        if slice.is_empty() {
            return None;
        }
        let idx = ((self.next_f32() * slice.len() as f32) as usize).min(slice.len() - 1);
        slice.get(idx)
    }
}

/// Deterministic 3D integer coordinate hash normalized to `[0.0, 1.0]`.
#[inline]
#[must_use]
pub fn hash3(x: i32, y: i32, z: i32) -> f32 {
    let mut h = x.wrapping_mul(73_856_093)
        ^ y.wrapping_mul(19_349_663)
        ^ z.wrapping_mul(83_492_791);
    h = h.wrapping_mul(h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    ((h as u32) & 1023) as f32 / 1023.0
}

/// Linear interpolation between `a` and `b`.
#[inline]
#[must_use]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Cubic Hermite smoothstep clamped to `[0.0, 1.0]`.
#[inline]
#[must_use]
pub fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Periodic `256 x 256` value-noise lookup grid for deterministic terrain and planet FBM.
#[derive(Clone, Debug)]
pub struct ValueNoiseGrid {
    table: Vec<f32>,
}

impl ValueNoiseGrid {
    /// Populates the `256 x 256` lookup table using the supplied PRNG.
    #[must_use]
    pub fn from_rng(rng: &mut LcgRng) -> Self {
        let mut table = Vec::with_capacity(NOISE_SIZE * NOISE_SIZE);
        for _ in 0..(NOISE_SIZE * NOISE_SIZE) {
            table.push(rng.next_f32());
        }
        Self { table }
    }

    #[inline]
    fn grid(&self, ix: i32, iz: i32) -> f32 {
        let x = (ix & NOISE_MASK) as usize;
        let z = (iz & NOISE_MASK) as usize;
        self.table[x * NOISE_SIZE + z]
    }

    /// Evaluates 2D value noise with cubic Hermite interpolation in `[0.0, 1.0)`.
    #[must_use]
    pub fn vnoise(&self, x: f32, z: f32) -> f32 {
        let xi = x.floor() as i32;
        let zi = z.floor() as i32;
        let fx = x - xi as f32;
        let fz = z - zi as f32;
        let sx = fx * fx * (3.0 - 2.0 * fx);
        let sz = fz * fz * (3.0 - 2.0 * fz);

        let v00 = self.grid(xi, zi);
        let v10 = self.grid(xi + 1, zi);
        let v01 = self.grid(xi, zi + 1);
        let v11 = self.grid(xi + 1, zi + 1);

        lerp(lerp(v00, v10, sx), lerp(v01, v11, sx), sz)
    }

    /// Evaluates 2D Fractal Brownian Motion with lacunarity `2.13` and gain `0.5`.
    #[must_use]
    pub fn fbm(&self, x: f32, z: f32, octaves: u32) -> f32 {
        if octaves == 0 {
            return 0.0;
        }
        let mut sum = 0.0;
        let mut amp = 1.0;
        let mut freq = 1.0;
        let mut norm = 0.0;
        for _ in 0..octaves {
            sum += amp * self.vnoise(x * freq, z * freq);
            norm += amp;
            amp *= 0.5;
            freq *= 2.13;
        }
        sum / norm
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rng_is_deterministic_with_world_seed() {
        let mut a = LcgRng::world_default();
        let mut b = LcgRng::world_default();
        for _ in 0..128 {
            assert_eq!(a.next_u32(), b.next_u32());
        }
    }

    #[test]
    fn hash3_is_bounded_and_deterministic() {
        for x in -5..5 {
            for y in -3..3 {
                for z in -5..5 {
                    let v = hash3(x, y, z);
                    assert!((0.0..=1.0).contains(&v));
                    assert_eq!(v, hash3(x, y, z));
                }
            }
        }
    }

    #[test]
    fn fbm_stays_normalized_for_negative_coords() {
        let mut rng = LcgRng::world_default();
        let noise = ValueNoiseGrid::from_rng(&mut rng);
        for x in [-160.5_f32, -12.3, 0.0, 42.7, 159.9] {
            for z in [-160.5_f32, -0.25, 88.1, 159.0] {
                let n = noise.fbm(x * 0.024 + 7.0, z * 0.024 + 3.0, 4);
                assert!((0.0..=1.0).contains(&n));
            }
        }
    }

    #[test]
    fn smoothstep_bounds() {
        assert_eq!(smoothstep(-1.0), 0.0);
        assert_eq!(smoothstep(0.0), 0.0);
        assert_eq!(smoothstep(0.5), 0.5);
        assert_eq!(smoothstep(1.0), 1.0);
        assert_eq!(smoothstep(2.0), 1.0);
    }
}
