//! Deterministic lunar terrain (`320x320`, `seed = 90210`), 22 craters, 13 pads,
//! closed Catmull-Rom road/orbital rail curves, 110 boulders, and the wooden diorama table.

use crate::math::{LcgRng, ValueNoiseGrid, hash3, lerp, smoothstep};
use crate::voxel::VoxelWorld;
use crate::voxel::palette::id;
use bevy_math::{Vec2, Vec3};

/// Half-width of the square lunar terrain grid (`x, z in -160..160`).
pub const HALF_EXTENT: i32 = 160;
/// Full side length of the lunar terrain grid in voxels (`320 x 320`).
pub const GRID_SIZE: usize = 320;
/// Baseline elevation of the lunar plain (`B = 14`).
pub const BASE_HEIGHT: i32 = 14;
/// Smoothstep blend margin around flat pads in voxels (`M = 6`).
pub const BLEND_MARGIN: f32 = 6.0;
/// Outer half-extent of the wooden diorama tabletop (`-184..=183`).
pub const TABLE_HALF_EXTENT: i32 = 184;
/// World Y elevation of the surrounding room floor.
pub const FLOOR_Y: i32 = -60;
/// Nominal deck height of the elevated orbital monorail track (`y = 29..=30`).
pub const RAIL_Y: f32 = 30.0;

/// Exact 13 control points for the closed lunar rover road (`ROAD_PTS` in `README.md` 6.2).
pub const ROAD_PTS: [[f32; 2]; 13] = [
    [-10.0, 96.0],
    [30.0, 104.0],
    [80.0, 104.0],
    [92.0, 58.0],
    [92.0, 0.0],
    [86.0, -46.0],
    [55.0, -76.0],
    [5.0, -92.0],
    [-42.0, -80.0],
    [-76.0, -52.0],
    [-84.0, -8.0],
    [-78.0, 62.0],
    [-56.0, 102.0],
];

/// Exact 11 control points for the elevated orbital rail (`TRACK_PTS` in `README.md` 6.2).
pub const TRACK_PTS: [[f32; 2]; 11] = [
    [-152.0, -30.0],
    [-152.0, 80.0],
    [-125.0, 146.0],
    [0.0, 150.0],
    [125.0, 146.0],
    [152.0, 80.0],
    [152.0, -30.0],
    [128.0, -118.0],
    [60.0, -132.0],
    [-60.0, -132.0],
    [-125.0, -115.0],
];

/// Geometric footprint of a flattened base pad.
#[derive(Clone, Copy, Debug)]
pub enum PadShape {
    Rect { x0: f32, x1: f32, z0: f32, z1: f32 },
    Circle { cx: f32, cz: f32, r: f32 },
}

impl PadShape {
    /// Returns `0.0` inside the pad, or Euclidean distance outside it.
    #[must_use]
    pub fn distance_outside(self, x: f32, z: f32) -> f32 {
        match self {
            Self::Rect { x0, x1, z0, z1 } => {
                let dx = (x0 - x).max(0.0).max(x - x1);
                let dz = (z0 - z).max(0.0).max(z - z1);
                dx.hypot(dz)
            }
            Self::Circle { cx, cz, r } => ((x - cx).hypot(z - cz) - r).max(0.0),
        }
    }
}

/// Flattened terrain pad specification from `README.md` Section 6.2.
#[derive(Clone, Copy, Debug)]
pub struct PadDef {
    pub name: &'static str,
    pub shape: PadShape,
    pub height: f32,
}

/// Canonical 13 flattened pads of LUNA-7.
pub const PADS: [PadDef; 13] = [
    PadDef {
        name: "Plaza Utama",
        shape: PadShape::Rect {
            x0: -78.0,
            x1: 88.0,
            z0: -32.0,
            z1: 132.0,
        },
        height: 14.0,
    },
    PadDef {
        name: "Container Yard A",
        shape: PadShape::Rect {
            x0: 98.0,
            x1: 142.0,
            z0: 68.0,
            z1: 117.0,
        },
        height: 14.0,
    },
    PadDef {
        name: "Container Yard B",
        shape: PadShape::Rect {
            x0: 100.0,
            x1: 140.0,
            z0: 0.0,
            z1: 40.0,
        },
        height: 14.0,
    },
    PadDef {
        name: "Launch Pad",
        shape: PadShape::Circle {
            cx: 110.0,
            cz: -70.0,
            r: 26.0,
        },
        height: 15.0,
    },
    PadDef {
        name: "Propellant Tanks",
        shape: PadShape::Rect {
            x0: 56.0,
            x1: 90.0,
            z0: -118.0,
            z1: -84.0,
        },
        height: 14.0,
    },
    PadDef {
        name: "Hopper Pad A",
        shape: PadShape::Circle {
            cx: 60.0,
            cz: -40.0,
            r: 11.0,
        },
        height: 14.0,
    },
    PadDef {
        name: "Hopper Pad B",
        shape: PadShape::Circle {
            cx: -118.0,
            cz: -42.0,
            r: 11.0,
        },
        height: 14.0,
    },
    PadDef {
        name: "Mining Floor",
        shape: PadShape::Circle {
            cx: -95.0,
            cz: -85.0,
            r: 12.0,
        },
        height: 5.0,
    },
    PadDef {
        name: "Regolith Plant",
        shape: PadShape::Rect {
            x0: -58.0,
            x1: -22.0,
            z0: -120.0,
            z1: -90.0,
        },
        height: 14.0,
    },
    PadDef {
        name: "Reactor",
        shape: PadShape::Rect {
            x0: -140.0,
            x1: -90.0,
            z0: 80.0,
            z1: 124.0,
        },
        height: 14.0,
    },
    PadDef {
        name: "Solar Farm",
        shape: PadShape::Rect {
            x0: -146.0,
            x1: -90.0,
            z0: -8.0,
            z1: 54.0,
        },
        height: 14.0,
    },
    PadDef {
        name: "Transit Station",
        shape: PadShape::Rect {
            x0: -24.0,
            x1: 24.0,
            z0: 136.0,
            z1: 158.0,
        },
        height: 14.0,
    },
    PadDef {
        name: "Loading Chute",
        shape: PadShape::Rect {
            x0: -56.0,
            x1: -24.0,
            z0: -138.0,
            z1: -122.0,
        },
        height: 14.0,
    },
];

/// Generated crater entry (`22` total: 1 mining crater + 21 rejection-sampled craters).
#[derive(Clone, Copy, Debug)]
pub struct CraterDef {
    pub x: f32,
    pub z: f32,
    pub r: f32,
    pub depth: f32,
    pub rim: f32,
}

/// Closed Catmull-Rom spline with uniform arc-length lookup table (reused in Stage 4 for rover & train).
#[derive(Clone, Debug)]
pub struct ClosedCatmullRom {
    control: Vec<Vec3>,
    samples: Vec<Vec3>,
    cumulative_len: Vec<f32>,
    total_length: f32,
}

impl ClosedCatmullRom {
    /// Builds a closed Catmull-Rom spline from XZ points at fixed elevation `y`.
    #[must_use]
    pub fn from_xz(pts: &[[f32; 2]], y: f32, lut_samples: usize) -> Self {
        let control = pts.iter().map(|&[x, z]| Vec3::new(x, y, z)).collect();
        Self::from_points_3d(control, lut_samples)
    }

    /// Builds a closed Catmull-Rom spline from 3D control points and `lut_samples` uniform arc-length buckets.
    #[must_use]
    pub fn from_points_3d(control: Vec<Vec3>, lut_samples: usize) -> Self {
        let count = lut_samples.max(32);
        let mut raw = Vec::with_capacity(count + 1);
        let mut raw_len = Vec::with_capacity(count + 1);
        let mut acc = 0.0_f32;
        let mut prev = eval_catmull_point(&control, 0.0);
        raw.push(prev);
        raw_len.push(0.0);

        for i in 1..=count {
            let t = i as f32 / count as f32;
            let p = if i == count {
                raw[0]
            } else {
                eval_catmull_point(&control, t)
            };
            acc += p.distance(prev);
            raw.push(p);
            raw_len.push(acc);
            prev = p;
        }

        let total_length = acc.max(1e-4);
        // Resample into uniform arc-length LUT so index lookup is O(1) and constant-speed.
        let mut samples = Vec::with_capacity(count + 1);
        let mut cumulative_len = Vec::with_capacity(count + 1);
        let mut cursor = 0usize;
        for i in 0..=count {
            let target_s = (i as f32 / count as f32) * total_length;
            while cursor + 1 < raw_len.len() && raw_len[cursor + 1] < target_s {
                cursor += 1;
            }
            let p = if cursor + 1 >= raw_len.len() {
                raw[0]
            } else {
                let s0 = raw_len[cursor];
                let s1 = raw_len[cursor + 1];
                let span = (s1 - s0).max(1e-6);
                let frac = ((target_s - s0) / span).clamp(0.0, 1.0);
                raw[cursor].lerp(raw[cursor + 1], frac)
            };
            samples.push(p);
            cumulative_len.push(target_s);
        }

        Self {
            control,
            samples,
            cumulative_len,
            total_length,
        }
    }

    /// Returns total closed-loop length in world units.
    #[inline]
    #[must_use]
    pub const fn total_length(&self) -> f32 {
        self.total_length
    }

    /// Uniformly spaced loop sample points (excluding duplicate endpoint).
    #[inline]
    #[must_use]
    pub fn samples(&self) -> &[Vec3] {
        &self.samples[..self.samples.len().saturating_sub(1)]
    }

    /// Control points defining the spline.
    #[inline]
    #[must_use]
    pub fn control_points(&self) -> &[Vec3] {
        &self.control
    }

    /// Evaluates `(position, unit_tangent)` at uniform arc-length fraction `u` (wrapped to `[0, 1)`).
    #[must_use]
    pub fn sample_at_u(&self, u: f32) -> (Vec3, Vec3) {
        let count = self.samples.len().saturating_sub(1).max(1);
        let u_wrapped = u.rem_euclid(1.0);
        let f_idx = u_wrapped * count as f32;
        let i0 = (f_idx.floor() as usize) % count;
        let i1 = (i0 + 1) % count;
        let frac = f_idx - f_idx.floor();

        let p0 = self.samples[i0];
        let p1 = self.samples[i1];
        let pos = p0.lerp(p1, frac);

        let prev = self.samples[(i0 + count - 1) % count];
        let next = self.samples[(i1 + 1) % count];
        let tangent = (next - prev).normalize_or_zero();
        let tangent = if tangent == Vec3::ZERO {
            (p1 - p0).normalize_or(Vec3::Z)
        } else {
            tangent
        };
        (pos, tangent)
    }

    /// Updates sample Y values in place (used to seat road curve onto smoothed terrain elevation).
    pub fn bake_y(&mut self, mut y_fn: impl FnMut(f32, f32) -> f32) {
        for p in &mut self.samples {
            p.y = y_fn(p.x, p.z);
        }
        let n = self.samples.len();
        if n > 1 {
            self.samples[n - 1] = self.samples[0];
        }
    }

    /// Computes minimum XZ distance from `(x, z)` to the sampled curve segments.
    #[must_use]
    pub fn min_distance_xz(&self, x: f32, z: f32) -> f32 {
        let p = Vec2::new(x, z);
        let pts = self.samples();
        let mut best = f32::MAX;
        for i in 0..pts.len() {
            let a = Vec2::new(pts[i].x, pts[i].z);
            let b = Vec2::new(pts[(i + 1) % pts.len()].x, pts[(i + 1) % pts.len()].z);
            let d = dist_point_to_segment_2d(p, a, b);
            if d < best {
                best = d;
            }
        }
        best
    }

    /// Returns the cumulative arc-length table for diagnostics/testing.
    #[inline]
    #[must_use]
    pub fn cumulative_lengths(&self) -> &[f32] {
        &self.cumulative_len
    }
}

fn eval_catmull_point(pts: &[Vec3], t01: f32) -> Vec3 {
    let n = pts.len();
    if n == 0 {
        return Vec3::ZERO;
    }
    if n == 1 {
        return pts[0];
    }
    let scaled = t01.rem_euclid(1.0) * n as f32;
    let i = (scaled.floor() as usize) % n;
    let t = scaled - scaled.floor();
    let t2 = t * t;
    let t3 = t2 * t;

    let p0 = pts[(i + n - 1) % n];
    let p1 = pts[i];
    let p2 = pts[(i + 1) % n];
    let p3 = pts[(i + 2) % n];

    0.5 * ((2.0 * p1)
        + (-p0 + p2) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}

#[inline]
fn dist_point_to_segment_2d(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let len2 = ab.length_squared();
    if len2 <= 1e-8 {
        return p.distance(a);
    }
    let t = ((p - a).dot(ab) / len2).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

/// Generated lunar terrain heightmap, curves, craters, and table metadata.
#[derive(Clone, Debug)]
pub struct TerrainData {
    pub heights: Vec<f32>,
    pub top_y: Vec<i32>,
    pub craters: Vec<CraterDef>,
    pub road_curve: ClosedCatmullRom,
    pub track_curve: ClosedCatmullRom,
    pub boulder_count: usize,
}

impl TerrainData {
    #[inline]
    fn grid_idx(gx: usize, gz: usize) -> usize {
        gz * GRID_SIZE + gx
    }

    /// Returns smooth terrain elevation `groundY(x, z)` in `O(1)` using bilinear interpolation.
    #[must_use]
    pub fn ground_y(&self, x: f32, z: f32) -> f32 {
        let fx = (x + HALF_EXTENT as f32).clamp(0.0, (GRID_SIZE - 1) as f32);
        let fz = (z + HALF_EXTENT as f32).clamp(0.0, (GRID_SIZE - 1) as f32);
        let x0 = fx.floor() as usize;
        let z0 = fz.floor() as usize;
        let x1 = (x0 + 1).min(GRID_SIZE - 1);
        let z1 = (z0 + 1).min(GRID_SIZE - 1);
        let tx = fx - x0 as f32;
        let tz = fz - z0 as f32;

        let h00 = self.heights[Self::grid_idx(x0, z0)];
        let h10 = self.heights[Self::grid_idx(x1, z0)];
        let h01 = self.heights[Self::grid_idx(x0, z1)];
        let h11 = self.heights[Self::grid_idx(x1, z1)];
        lerp(lerp(h00, h10, tx), lerp(h01, h11, tx), tz)
    }

    /// Returns integer surface voxel Y at `(x, z)` clamped to the `320x320` grid.
    #[must_use]
    pub fn top_voxel_y(&self, x: i32, z: i32) -> i32 {
        let gx = (x + HALF_EXTENT).clamp(0, GRID_SIZE as i32 - 1) as usize;
        let gz = (z + HALF_EXTENT).clamp(0, GRID_SIZE as i32 - 1) as usize;
        self.top_y[Self::grid_idx(gx, gz)]
    }

    /// Minimum horizontal distance from `(x, z)` to any of the 13 pads (`0.0` when inside).
    #[must_use]
    pub fn distance_to_pads(x: f32, z: f32) -> f32 {
        let mut min_d = f32::MAX;
        for pad in &PADS {
            let d = pad.shape.distance_outside(x, z);
            if d < min_d {
                min_d = d;
            }
        }
        min_d
    }

    /// Deterministically generates lunar terrain, craters, pads, road, orbital rail, boulders,
    /// and the wooden diorama table into `world` using `WORLD_SEED = 90_210`.
    #[must_use]
    pub fn generate_into(world: &mut VoxelWorld) -> Self {
        let mut rng = LcgRng::world_default();
        let noise = ValueNoiseGrid::from_rng(&mut rng);

        let mut road_curve = ClosedCatmullRom::from_xz(&ROAD_PTS, BASE_HEIGHT as f32, 512);
        let track_curve = ClosedCatmullRom::from_xz(&TRACK_PTS, RAIL_Y, 512);

        // 1. Place mining crater + 21 rejection-sampled craters (`22` total).
        let mut craters = Vec::with_capacity(22);
        craters.push(CraterDef {
            x: -95.0,
            z: -85.0,
            r: 26.0,
            depth: 10.0,
            rim: 3.0,
        });

        let mut attempts = 0u32;
        while craters.len() < 22 && attempts < 3000 {
            attempts += 1;
            let r = rng.range_f32(4.0, 13.0);
            let cx = rng.range_f32(-148.0, 148.0);
            let cz = rng.range_f32(-148.0, 148.0);

            if Self::distance_to_pads(cx, cz) < r + 5.0 {
                continue;
            }
            if road_curve.min_distance_xz(cx, cz) < r + 7.0 {
                continue;
            }
            if track_curve.min_distance_xz(cx, cz) < r + 5.0 {
                continue;
            }
            if craters
                .iter()
                .any(|c| (cx - c.x).hypot(cz - c.z) < r + c.r + 3.0)
            {
                continue;
            }

            craters.push(CraterDef {
                x: cx,
                z: cz,
                r,
                depth: rng.range_f32(2.2, 5.5),
                rim: rng.range_f32(1.0, 2.5),
            });
        }

        let cell_count = GRID_SIZE * GRID_SIZE;
        let mut heights = vec![BASE_HEIGHT as f32; cell_count];
        let mut crater_depth_mask = vec![0.0_f32; cell_count];
        let mut crater_rim_mask = vec![0.0_f32; cell_count];

        // 2. FBM terrain + northern ridge + crater carving + 13 pad flattening (`M = 6`).
        for gz in 0..GRID_SIZE {
            let z = gz as i32 - HALF_EXTENT;
            let zf = z as f32;
            for gx in 0..GRID_SIZE {
                let x = gx as i32 - HALF_EXTENT;
                let xf = x as f32;

                let mut h = BASE_HEIGHT as f32
                    + 2.4 * (2.0 * noise.fbm(0.024 * xf + 7.0, 0.024 * zf + 3.0, 4) - 1.0)
                    + 1.3 * (2.0 * noise.fbm(0.075 * xf + 40.0, 0.075 * zf + 11.0, 3) - 1.0);

                if zf < -138.0 {
                    let t = ((-138.0 - zf) / 22.0).clamp(0.0, 1.0);
                    h += 17.0 * t * t * (0.55 + 0.5 * noise.fbm(0.05 * xf + 9.0, 0.05 * zf, 4));
                }

                let mut depth_sig = 0.0_f32;
                let mut rim_sig = 0.0_f32;
                for c in &craters {
                    let d = (xf - c.x).hypot(zf - c.z) / c.r;
                    if d < 1.0 {
                        let bowl = (1.0 - d * d).powf(1.3);
                        h -= c.depth * bowl;
                        depth_sig = depth_sig.max(bowl);
                    }
                    if d > 0.72 && d < 1.38 {
                        let u = (d - 0.72) / (1.38 - 0.72);
                        let crest = (std::f32::consts::PI * u).sin().powi(2);
                        h += c.rim * crest;
                        rim_sig = rim_sig.max(crest);
                    }
                }

                let mut best_w = 0.0_f32;
                let mut best_pad_h = h;
                for pad in &PADS {
                    let d = pad.shape.distance_outside(xf, zf);
                    if d < BLEND_MARGIN {
                        let w = 1.0 - smoothstep(d / BLEND_MARGIN);
                        if w > best_w {
                            best_w = w;
                            best_pad_h = pad.height;
                        }
                    }
                }
                if best_w > 0.0 {
                    h = lerp(h, best_pad_h, best_w);
                    depth_sig *= 1.0 - best_w;
                    rim_sig *= 1.0 - best_w;
                }

                let idx = Self::grid_idx(gx, gz);
                heights[idx] = h;
                crater_depth_mask[idx] = depth_sig;
                crater_rim_mask[idx] = rim_sig;
            }
        }

        // 3. Smooth road height with circular moving average `±14` samples and blend roadbed.
        let road_sample_count = road_curve.samples().len();
        let mut raw_road_h = Vec::with_capacity(road_sample_count);
        for p in road_curve.samples() {
            let gx = (p.x.round() as i32 + HALF_EXTENT).clamp(0, GRID_SIZE as i32 - 1) as usize;
            let gz = (p.z.round() as i32 + HALF_EXTENT).clamp(0, GRID_SIZE as i32 - 1) as usize;
            raw_road_h.push(heights[Self::grid_idx(gx, gz)]);
        }

        let mut smooth_road_h = Vec::with_capacity(road_sample_count);
        for i in 0..road_sample_count {
            let mut sum = 0.0_f32;
            for offset in -14_i32..=14_i32 {
                let idx = (i as i32 + offset).rem_euclid(road_sample_count as i32) as usize;
                sum += raw_road_h[idx];
            }
            smooth_road_h.push(sum / 29.0);
        }

        let road_pts: Vec<Vec2> = road_curve
            .samples()
            .iter()
            .map(|p| Vec2::new(p.x, p.z))
            .collect();
        let mut road_mask = vec![false; cell_count];

        for gz in 0..GRID_SIZE {
            let z = (gz as i32 - HALF_EXTENT) as f32;
            for gx in 0..GRID_SIZE {
                let x = (gx as i32 - HALF_EXTENT) as f32;
                let p = Vec2::new(x, z);
                let mut best_d2 = f32::MAX;
                let mut best_i = 0usize;
                for (i, &rp) in road_pts.iter().enumerate() {
                    let d2 = p.distance_squared(rp);
                    if d2 < best_d2 {
                        best_d2 = d2;
                        best_i = i;
                    }
                }
                let d = best_d2.sqrt();
                let idx = Self::grid_idx(gx, gz);
                if d <= 6.8 {
                    let w = 1.0 - smoothstep((d - 3.4).max(0.0) / 3.4);
                    heights[idx] = lerp(heights[idx], smooth_road_h[best_i], w);
                    if d <= 3.4 {
                        road_mask[idx] = true;
                    }
                }
            }
        }

        // 4. Trim terrain under the elevated orbital rail so clearance stays <= `B + 6 = 20`.
        let track_pts: Vec<Vec2> = track_curve
            .samples()
            .iter()
            .map(|p| Vec2::new(p.x, p.z))
            .collect();
        let max_rail_ground = (BASE_HEIGHT + 6) as f32;
        for gz in 0..GRID_SIZE {
            let z = (gz as i32 - HALF_EXTENT) as f32;
            for gx in 0..GRID_SIZE {
                let x = (gx as i32 - HALF_EXTENT) as f32;
                let p = Vec2::new(x, z);
                let mut best_d2 = f32::MAX;
                for &tp in &track_pts {
                    let d2 = p.distance_squared(tp);
                    if d2 < best_d2 {
                        best_d2 = d2;
                    }
                }
                let d = best_d2.sqrt();
                if d <= 9.0 {
                    let idx = Self::grid_idx(gx, gz);
                    if heights[idx] > max_rail_ground {
                        let w = 1.0 - smoothstep((d - 5.5).max(0.0) / 3.5);
                        heights[idx] = lerp(heights[idx], max_rail_ground, w);
                    }
                }
            }
        }

        // Quantize terrain heightmap.
        let mut top_y = Vec::with_capacity(cell_count);
        for &h in &heights {
            top_y.push(h.round().clamp(1.0, 48.0) as i32);
        }

        // 5. Write terrain columns into `VoxelWorld`.
        for gz in 0..GRID_SIZE {
            let z = gz as i32 - HALF_EXTENT;
            for gx in 0..GRID_SIZE {
                let x = gx as i32 - HALF_EXTENT;
                let idx = Self::grid_idx(gx, gz);
                let ty = top_y[idx];
                let surf_col = if road_mask[idx] {
                    id::ROAD
                } else if crater_depth_mask[idx] > 0.35 {
                    id::REG_D
                } else if crater_rim_mask[idx] > 0.25 {
                    id::REG_L
                } else {
                    id::REG
                };

                for y in 0..ty {
                    let sub_col = if y >= ty - 2 && surf_col != id::ROAD {
                        surf_col
                    } else {
                        id::REG_D
                    };
                    world.set(x, y, z, sub_col);
                }
                world.set(x, ty, z, surf_col);
            }
        }

        let mut terrain = Self {
            heights,
            top_y,
            craters,
            road_curve,
            track_curve,
            boulder_count: 0,
        };

        // Seat road curve slightly above quantized road surface for Stage 4 rover traversal.
        let road_y_lookup: Vec<f32> = terrain
            .road_curve
            .samples()
            .iter()
            .map(|p| terrain.ground_y(p.x, p.z).round())
            .collect();
        let mut r_idx = 0usize;
        terrain.road_curve.bake_y(|_, _| {
            let y = road_y_lookup[r_idx % road_y_lookup.len()];
            r_idx += 1;
            y
        });

        // 6. Road tire tracks (`±2.1`) and edge street light strips (`LBLUE` every 9 steps at `±4.6`).
        let road_total = terrain.road_curve.samples().len();
        for step in (0..road_total).step_by(2) {
            let u = step as f32 / road_total as f32;
            let (pos, tangent) = terrain.road_curve.sample_at_u(u);
            let perp = Vec3::new(-tangent.z, 0.0, tangent.x).normalize_or(Vec3::X);

            for side in [-2.1_f32, 2.1_f32] {
                let px = (pos.x + perp.x * side).round() as i32;
                let pz = (pos.z + perp.z * side).round() as i32;
                if in_terrain_bounds(px, pz) {
                    let sy = terrain.top_voxel_y(px, pz);
                    world.set(px, sy, pz, id::TRK);
                }
            }

            if step % 18 == 0 {
                for side in [-4.6_f32, 4.6_f32] {
                    let px = (pos.x + perp.x * side).round() as i32;
                    let pz = (pos.z + perp.z * side).round() as i32;
                    if in_terrain_bounds(px, pz) {
                        let sy = terrain.top_voxel_y(px, pz);
                        world.set(px, sy, pz, id::LBLUE);
                    }
                }
            }
        }

        // 7. Four wild rover tracks meandering on open regolith.
        for track_idx in 0..4 {
            let start_angle = track_idx as f32 * 1.57 + 0.4;
            let mut wx = start_angle.cos() * 124.0;
            let mut wz = start_angle.sin() * 124.0;
            let mut dir = start_angle + 1.2;
            for _ in 0..95 {
                dir += rng.range_f32(-0.18, 0.18);
                wx += dir.cos() * 1.5;
                wz += dir.sin() * 1.5;
                if wx.abs() < 152.0 && wz.abs() < 152.0 && Self::distance_to_pads(wx, wz) > 3.5 {
                    let perp_x = -dir.sin();
                    let perp_z = dir.cos();
                    for wheel in [-1.5_f32, 1.5_f32] {
                        let tx = (wx + perp_x * wheel).round() as i32;
                        let tz = (wz + perp_z * wheel).round() as i32;
                        if in_terrain_bounds(tx, tz) {
                            let sy = terrain.top_voxel_y(tx, tz);
                            if world.get(tx, sy, tz) == id::REG {
                                world.set(tx, sy, tz, id::TRK);
                            }
                        }
                    }
                }
            }
        }

        // 8. 110 boulders outside pads, road, and rail (`r in 1.0..3.6`, `sy = 0.8`).
        let mut placed_boulders = 0usize;
        let mut b_tries = 0u32;
        while placed_boulders < 110 && b_tries < 2500 {
            b_tries += 1;
            let bx = rng.range_f32(-152.0, 152.0);
            let bz = rng.range_f32(-152.0, 152.0);
            let br = rng.range_f32(1.0, 3.6);
            if Self::distance_to_pads(bx, bz) < br + 3.0 {
                continue;
            }
            if terrain.road_curve.min_distance_xz(bx, bz) < br + 6.0 {
                continue;
            }
            if terrain.track_curve.min_distance_xz(bx, bz) < br + 4.0 {
                continue;
            }

            let by = terrain.ground_y(bx, bz);
            let min_y = (by - 1.0).floor() as i32;
            let max_y = (by + br * 1.2).ceil() as i32;
            world.sphere(bx, by + 0.3, bz, br, false, min_y, max_y, 0.8, |x, y, z| {
                if hash3(x, y, z) > 0.25 {
                    id::BOULDER
                } else {
                    id::REG_D
                }
            });
            placed_boulders += 1;
        }
        terrain.boulder_count = placed_boulders;

        // 9. Elevated orbital rail (`y = 29..=30`, `LCYAN` every 6 steps, `PYLON` pillars every 13 steps).
        build_orbital_rail(world, &terrain);

        // 10. Wooden diorama table (`[-184..=183]`), apron frame, front nameplate, and 4 legs down to `y = -60`.
        build_diorama_table(world);

        terrain
    }
}

#[inline]
const fn in_terrain_bounds(x: i32, z: i32) -> bool {
    x >= -HALF_EXTENT && x < HALF_EXTENT && z >= -HALF_EXTENT && z < HALF_EXTENT
}

fn build_orbital_rail(world: &mut VoxelWorld, terrain: &TerrainData) {
    let steps = terrain.track_curve.samples().len();
    for step in 0..steps {
        let u = step as f32 / steps as f32;
        let (pos, tangent) = terrain.track_curve.sample_at_u(u);
        let perp = Vec3::new(-tangent.z, 0.0, tangent.x).normalize_or(Vec3::X);

        // Center beam (`y = 29..=30`) + running rails.
        for offset in -1_i32..=1_i32 {
            let rx = (pos.x + perp.x * offset as f32).round() as i32;
            let rz = (pos.z + perp.z * offset as f32).round() as i32;
            world.set(rx, 29, rz, id::PYLON);
            let top_col = if offset == 0 { id::DARK } else { id::RAIL };
            world.set(rx, 30, rz, top_col);
        }

        if step % 6 == 0 {
            for side in [-2.0_f32, 2.0_f32] {
                let lx = (pos.x + perp.x * side).round() as i32;
                let lz = (pos.z + perp.z * side).round() as i32;
                world.set(lx, 29, lz, id::LCYAN);
            }
        }

        if step % 13 == 0 {
            let px = pos.x.round() as i32;
            let pz = pos.z.round() as i32;
            let ground = if in_terrain_bounds(px, pz) {
                terrain.top_voxel_y(px, pz)
            } else {
                BASE_HEIGHT
            };
            for y in ground..=28 {
                let col = if y <= ground + 1 { id::DARK } else { id::PYLON };
                world.set(px, y, pz, col);
                world.set(px + 1, y, pz, col);
            }
        }
    }
}

fn build_diorama_table(world: &mut VoxelWorld) {
    let min = -TABLE_HALF_EXTENT;
    let max = TABLE_HALF_EXTENT - 1;

    // Main tabletop slab (`y = -4..=-1`) with dark border trim.
    world.fill_box(min, -4, min, max, -1, max, id::WOOD);
    for x in min..=max {
        for y in -4..=-1 {
            for z in [min, min + 1, min + 2, max - 2, max - 1, max] {
                world.set(x, y, z, id::WOOD_D);
            }
        }
    }
    for z in min..=max {
        for y in -4..=-1 {
            for x in [min, min + 1, min + 2, max - 2, max - 1, max] {
                world.set(x, y, z, id::WOOD_D);
            }
        }
    }

    // Perimeter apron skirt (`y = -9..=-5`, 12 voxels thick for lean culling).
    world.fill_box(min, -9, min, max, -5, min + 11, id::WOOD_D);
    world.fill_box(min, -9, max - 11, max, -5, max, id::WOOD_D);
    world.fill_box(min, -9, min + 12, min + 11, -5, max - 12, id::WOOD_D);
    world.fill_box(max - 11, -9, min + 12, max, -5, max - 12, id::WOOD_D);

    // Front illuminated nameplate `[-40..=40, -1..=0, 166..=170]`.
    world.fill_box(-40, -1, 166, 40, 0, 170, id::DARK);
    for x in (-36..=36).step_by(4) {
        world.set(x, 0, 170, id::LCYAN);
    }

    // Four sturdy wooden legs `(±170, ±170)` `11x11` descending to `y = -60`.
    for lx in [-170, 170] {
        for lz in [-170, 170] {
            world.fill_box(lx - 5, FLOOR_Y + 2, lz - 5, lx + 5, -10, lz + 5, id::WOOD_L);
            world.fill_box(lx - 5, FLOOR_Y, lz - 5, lx + 5, FLOOR_Y + 1, lz + 5, id::WOOD_D);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terrain_is_deterministic_with_22_collision_free_craters() {
        let mut w1 = VoxelWorld::new();
        let t1 = TerrainData::generate_into(&mut w1);
        let mut w2 = VoxelWorld::new();
        let t2 = TerrainData::generate_into(&mut w2);

        assert_eq!(w1.total_voxels(), w2.total_voxels());
        assert_eq!(t1.craters.len(), 22);
        assert_eq!(t1.boulder_count, 110);

        // Verify world voxel count sits cleanly inside the `1.5M..=2.5M` mobile budget.
        assert!(
            (1_500_000..=2_500_000).contains(&w1.total_voxels()),
            "unexpected voxel count: {}",
            w1.total_voxels()
        );

        // Check all 21 rejection-sampled craters preserve pad/road/track margins.
        for c in &t1.craters[1..] {
            assert!(TerrainData::distance_to_pads(c.x, c.z) >= c.r + 4.9);
            assert!(t1.road_curve.min_distance_xz(c.x, c.z) >= c.r + 6.5);
            assert!(t1.track_curve.min_distance_xz(c.x, c.z) >= c.r + 4.5);
        }
    }

    #[test]
    fn pad_elevations_and_rail_clearance_match_spec() {
        let mut world = VoxelWorld::new();
        let terrain = TerrainData::generate_into(&mut world);

        // Plaza Utama interior = 14, Launch Pad center = 15, Mining Floor center = 5.
        assert!((terrain.ground_y(0.0, 40.0) - 14.0).abs() < 0.1);
        assert!((terrain.ground_y(110.0, -70.0) - 15.0).abs() < 0.1);
        assert!((terrain.ground_y(-95.0, -85.0) - 5.0).abs() < 0.1);

        // Every point along orbital rail keeps terrain <= BASE_HEIGHT + 6 = 20.
        for p in terrain.track_curve.samples() {
            let gy = terrain.ground_y(p.x, p.z);
            assert!(
                gy <= (BASE_HEIGHT + 6) as f32 + 0.5,
                "rail clearance violated at ({}, {}): ground={gy}",
                p.x,
                p.z
            );
        }

        // Table legs touch FLOOR_Y (-60) and front nameplate has LCYAN accents.
        assert_eq!(world.get(170, FLOOR_Y, 170), id::WOOD_D);
        assert_eq!(world.get(-170, -30, -170), id::WOOD_L);
        assert_eq!(world.get(0, 0, 170), id::LCYAN);
    }

    #[test]
    fn closed_catmull_rom_is_uniform_and_periodic() {
        let curve = ClosedCatmullRom::from_xz(&ROAD_PTS, 14.0, 256);
        let (p0, t0) = curve.sample_at_u(0.0);
        let (p1, t1) = curve.sample_at_u(1.0);
        assert!(p0.distance(p1) < 1e-4);
        assert!(t0.distance(t1) < 1e-4);
        assert!((t0.length() - 1.0).abs() < 1e-4);
        assert!(curve.total_length() > 400.0);
    }
}
