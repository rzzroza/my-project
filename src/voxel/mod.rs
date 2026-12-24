//! Chunked `32x32x32` voxel world storage, Euclidean coordinate mapping, and `VoxModel` primitives.

pub mod mesher;
pub mod palette;

use crate::math::hash3;
use crate::voxel::palette::{MatClass, entry, id};
use bevy_math::{IVec3, Vec3};
use std::collections::HashMap;

/// Side length of one cubic chunk in voxels.
pub const CHUNK_SIZE: i32 = 32;
/// Total number of voxels stored in one chunk (`32^3 = 32,768`).
pub const CHUNK_VOLUME: usize = 32_768;

/// Converts local chunk coordinates `(lx, ly, lz)` in `0..32` into the flat chunk buffer index.
#[inline]
#[must_use]
pub const fn chunk_index(lx: i32, ly: i32, lz: i32) -> usize {
    (((lx & 31) as usize) << 10) | (((ly & 31) as usize) << 5) | ((lz & 31) as usize)
}

/// Converts a world voxel coordinate to `(chunk_coord, local_coord)` using Euclidean division.
#[inline]
#[must_use]
pub fn split_world_coord(pos: IVec3) -> (IVec3, IVec3) {
    (
        pos.div_euclid(IVec3::splat(CHUNK_SIZE)),
        pos.rem_euclid(IVec3::splat(CHUNK_SIZE)),
    )
}

/// Fixed-size `32 x 32 x 32` voxel storage chunk (32 KB payload).
#[derive(Clone, Debug)]
pub struct Chunk {
    pub coord: IVec3,
    pub data: Box<[u8; CHUNK_VOLUME]>,
    pub solid_count: u32,
}

impl Chunk {
    /// Allocates an empty chunk at the given chunk grid coordinate.
    #[must_use]
    pub fn new(coord: IVec3) -> Self {
        Self {
            coord,
            data: Box::new([0; CHUNK_VOLUME]),
            solid_count: 0,
        }
    }

    /// Reads the palette ID at local coordinate `(lx, ly, lz)` in `0..32`.
    #[inline]
    #[must_use]
    pub fn get_local(&self, lx: i32, ly: i32, lz: i32) -> u8 {
        self.data[chunk_index(lx, ly, lz)]
    }
}

/// Sparse hash-mapped world of `32^3` voxel chunks with last-chunk lookup cache.
#[derive(Clone, Debug, Default)]
pub struct VoxelWorld {
    chunks: HashMap<IVec3, Chunk>,
    total_voxels: u64,
    last_chunk: Option<IVec3>,
}

impl VoxelWorld {
    /// Creates an empty voxel world.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Total number of non-air voxels currently stored in the world.
    #[inline]
    #[must_use]
    pub const fn total_voxels(&self) -> u64 {
        self.total_voxels
    }

    /// Number of allocated chunks (including cleared ones until pruned).
    #[inline]
    #[must_use]
    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    /// Iterates over all chunks that contain at least one solid voxel.
    pub fn non_empty_chunks(&self) -> impl Iterator<Item = &Chunk> {
        self.chunks.values().filter(|c| c.solid_count > 0)
    }

    /// Iterates over all solid voxels as `(world_pos, palette_id)`.
    pub fn iter_solid_voxels(&self) -> impl Iterator<Item = (IVec3, u8)> + '_ {
        self.non_empty_chunks().flat_map(|ch| {
            let base = ch.coord * CHUNK_SIZE;
            ch.data.iter().enumerate().filter_map(move |(idx, &val)| {
                if val == 0 {
                    return None;
                }
                let lx = (idx >> 10) as i32;
                let ly = ((idx >> 5) & 31) as i32;
                let lz = (idx & 31) as i32;
                Some((base + IVec3::new(lx, ly, lz), val))
            })
        })
    }

    /// Sets the palette ID at integer world coordinate `(x, y, z)`.
    pub fn set(&mut self, x: i32, y: i32, z: i32, voxel_id: u8) {
        let (chunk_coord, local) = split_world_coord(IVec3::new(x, y, z));
        let idx = chunk_index(local.x, local.y, local.z);

        if voxel_id == 0 && !self.chunks.contains_key(&chunk_coord) {
            return;
        }

        self.last_chunk = Some(chunk_coord);
        let chunk = self
            .chunks
            .entry(chunk_coord)
            .or_insert_with(|| Chunk::new(chunk_coord));

        let prev = chunk.data[idx];
        if prev == 0 && voxel_id != 0 {
            chunk.solid_count += 1;
            self.total_voxels += 1;
        } else if prev != 0 && voxel_id == 0 {
            chunk.solid_count = chunk.solid_count.saturating_sub(1);
            self.total_voxels = self.total_voxels.saturating_sub(1);
        }
        chunk.data[idx] = voxel_id;
    }

    /// Gets the palette ID at integer world coordinate `(x, y, z)` (`0` when absent).
    #[inline]
    #[must_use]
    pub fn get(&self, x: i32, y: i32, z: i32) -> u8 {
        let (chunk_coord, local) = split_world_coord(IVec3::new(x, y, z));
        let Some(chunk) = self.chunks.get(&chunk_coord) else {
            return 0;
        };
        chunk.data[chunk_index(local.x, local.y, local.z)]
    }

    /// Fills an inclusive axis-aligned box `(x0..=x1, y0..=y1, z0..=z1)`.
    pub fn fill_box(
        &mut self,
        x0: i32,
        y0: i32,
        z0: i32,
        x1: i32,
        y1: i32,
        z1: i32,
        voxel_id: u8,
    ) {
        let (ax, bx) = if x0 <= x1 { (x0, x1) } else { (x1, x0) };
        let (ay, by) = if y0 <= y1 { (y0, y1) } else { (y1, y0) };
        let (az, bz) = if z0 <= z1 { (z0, z1) } else { (z1, z0) };
        for x in ax..=bx {
            for z in az..=bz {
                for y in ay..=by {
                    self.set(x, y, z, voxel_id);
                }
            }
        }
    }

    /// Fills a vertical cylinder along Y from `y0..=y1` with optional inner hollow radius `inner_r`.
    pub fn cyl_y(
        &mut self,
        cx: f32,
        cz: f32,
        y0: i32,
        y1: i32,
        r: f32,
        inner_r: Option<f32>,
        mut color_fn: impl FnMut(i32, i32, i32) -> u8,
    ) {
        let (ay, by) = if y0 <= y1 { (y0, y1) } else { (y1, y0) };
        let r2 = (r + 0.5) * (r + 0.5);
        let ri2 = inner_r.map_or(-1.0, |ri| (ri + 0.5) * (ri + 0.5));
        let min_x = (cx - r - 1.0).floor() as i32;
        let max_x = (cx + r + 1.0).ceil() as i32;
        let min_z = (cz - r - 1.0).floor() as i32;
        let max_z = (cz + r + 1.0).ceil() as i32;

        for x in min_x..=max_x {
            for z in min_z..=max_z {
                let dx = x as f32 + 0.5 - cx;
                let dz = z as f32 + 0.5 - cz;
                let d2 = dx * dx + dz * dz;
                if d2 <= r2 && d2 > ri2 {
                    for y in ay..=by {
                        let col = color_fn(x, y, z);
                        if col != 0 {
                            self.set(x, y, z, col);
                        }
                    }
                }
            }
        }
    }

    /// Fills a solid or hollow ellipsoid/sphere with vertical squash `sy`.
    #[allow(clippy::too_many_arguments)]
    pub fn sphere(
        &mut self,
        cx: f32,
        cy: f32,
        cz: f32,
        r: f32,
        shell: bool,
        y_min: i32,
        y_max: i32,
        sy: f32,
        mut color_fn: impl FnMut(i32, i32, i32) -> u8,
    ) {
        let ro2 = (r + 0.5) * (r + 0.5);
        let ri2 = if shell {
            (r - 0.7).max(0.0) * (r - 0.7).max(0.0)
        } else {
            -1.0
        };
        let min_x = (cx - r - 1.0).floor() as i32;
        let max_x = (cx + r + 1.0).ceil() as i32;
        let min_z = (cz - r - 1.0).floor() as i32;
        let max_z = (cz + r + 1.0).ceil() as i32;
        let min_y = y_min.max((cy - r * sy - 1.0).floor() as i32);
        let max_y = y_max.min((cy + r * sy + 1.0).ceil() as i32);
        let safe_sy = if sy.abs() < 1e-4 { 1.0 } else { sy };

        for x in min_x..=max_x {
            for z in min_z..=max_z {
                for y in min_y..=max_y {
                    let dx = x as f32 + 0.5 - cx;
                    let dy = (y as f32 + 0.5 - cy) / safe_sy;
                    let dz = z as f32 + 0.5 - cz;
                    let d2 = dx * dx + dy * dy + dz * dz;
                    if d2 <= ro2 && d2 > ri2 {
                        let col = color_fn(x, y, z);
                        if col != 0 {
                            self.set(x, y, z, col);
                        }
                    }
                }
            }
        }
    }
}

/// Independent voxel model container used for dynamic entities and modular structures (`Active` vs `Rubble`).
#[derive(Clone, Debug, Default)]
pub struct VoxModel {
    pub world: VoxelWorld,
    pub pivot: Vec3,
}

impl VoxModel {
    /// Creates an empty voxel model centered around `(0, 0, 0)` pivot.
    #[must_use]
    pub fn new(pivot: Vec3) -> Self {
        Self {
            world: VoxelWorld::new(),
            pivot,
        }
    }

    /// Sets one voxel at local integer coordinates.
    #[inline]
    pub fn set(&mut self, x: i32, y: i32, z: i32, voxel_id: u8) {
        self.world.set(x, y, z, voxel_id);
    }

    /// Fills an inclusive local box.
    #[inline]
    pub fn box_fill(
        &mut self,
        x0: i32,
        y0: i32,
        z0: i32,
        x1: i32,
        y1: i32,
        z1: i32,
        voxel_id: u8,
    ) {
        self.world.fill_box(x0, y0, z0, x1, y1, z1, voxel_id);
    }

    /// Generates a deterministic collapsed/charred rubble variant per `README.md` Section 7.2.
    #[must_use]
    pub fn to_rubble(&self, seed_salt: i32) -> Self {
        let mut out = Self::new(self.pivot);
        let mut y_min = i32::MAX;
        let mut y_max = i32::MIN;
        let mut x_min = i32::MAX;
        let mut x_max = i32::MIN;
        let mut z_min = i32::MAX;
        let mut z_max = i32::MIN;

        for (pos, _) in self.world.iter_solid_voxels() {
            y_min = y_min.min(pos.y);
            y_max = y_max.max(pos.y);
            x_min = x_min.min(pos.x);
            x_max = x_max.max(pos.x);
            z_min = z_min.min(pos.z);
            z_max = z_max.max(pos.z);
        }

        if y_min > y_max {
            return out;
        }
        let height = (y_max - y_min).max(1) as f32;

        for (pos, col) in self.world.iter_solid_voxels() {
            let mat = entry(col).class;
            let ry = (pos.y - y_min) as f32 / height;
            let h = hash3(pos.x + seed_salt, pos.y, pos.z - seed_salt);

            if matches!(mat, MatClass::Glass | MatClass::Emissive) {
                if h < 0.85 {
                    continue;
                }
                let replacement = if hash3(pos.z, pos.y + 7, pos.x) > 0.82 {
                    id::LORANGE
                } else {
                    id::DARK
                };
                out.set(pos.x, pos.y, pos.z, replacement);
                continue;
            }

            let cutoff = 0.38 + 0.28 * hash3(pos.x.div_euclid(3), seed_salt, pos.z.div_euclid(3));
            let is_frame = col == id::METAL || col == id::PYLON;
            if ry > cutoff && !(is_frame && h > 0.45) {
                continue;
            }

            let final_col = if ry > 0.25 && h < 0.65 {
                if h < 0.30 {
                    id::RUBBLE_CHAR
                } else if h < 0.52 {
                    id::DARK
                } else {
                    id::RUST
                }
            } else {
                col
            };
            out.set(pos.x, pos.y, pos.z, final_col);
        }

        // Low scattered rubble mounds along the ground layer.
        for x in x_min..=x_max {
            for z in z_min..=z_max {
                let h = hash3(x + seed_salt * 3, y_min, z - seed_salt * 5);
                if h > 0.72 && out.world.get(x, y_min, z) == 0 {
                    let rubble_col = if h > 0.86 { id::RUBBLE_CHAR } else { id::CONC };
                    out.set(x, y_min, z, rubble_col);
                    if h > 0.90 {
                        out.set(x, y_min + 1, z, id::RUBBLE_CHAR);
                    }
                }
            }
        }

        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn euclidean_split_handles_negative_table_coords() {
        let (chunk, local) = split_world_coord(IVec3::new(-184, -60, -184));
        assert_eq!(chunk, IVec3::new(-6, -2, -6));
        assert_eq!(local, IVec3::new(8, 4, 8));

        let (c2, l2) = split_world_coord(IVec3::new(-1, -1, -1));
        assert_eq!(c2, IVec3::new(-1, -1, -1));
        assert_eq!(l2, IVec3::new(31, 31, 31));
    }

    #[test]
    fn world_tracks_solid_counts_across_sets_and_clears() {
        let mut world = VoxelWorld::new();
        world.set(-10, -5, 33, id::WOOD);
        world.set(-10, -5, 33, id::WOOD_D);
        assert_eq!(world.total_voxels(), 1);
        assert_eq!(world.get(-10, -5, 33), id::WOOD_D);

        world.set(-10, -5, 33, 0);
        assert_eq!(world.total_voxels(), 0);
        assert_eq!(world.get(-10, -5, 33), 0);
        assert_eq!(world.non_empty_chunks().count(), 0);
    }

    #[test]
    fn to_rubble_collapses_height_and_strips_glass() {
        let mut model = VoxModel::new(Vec3::ZERO);
        model.box_fill(-3, 0, -3, 3, 10, 3, id::PANEL);
        model.box_fill(-2, 4, -2, 2, 10, 2, id::GLASS);
        let rubble = model.to_rubble(17);

        assert!(rubble.world.total_voxels() > 0);
        assert!(rubble.world.total_voxels() < model.world.total_voxels());
        for (_, c) in rubble.world.iter_solid_voxels() {
            assert_ne!(entry(c).class, MatClass::Glass);
        }
    }
}
