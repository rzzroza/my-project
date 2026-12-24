//! Chunk & model voxel mesher: hidden face culling, 4-level AO, dithering, diagonal quad flip.

use crate::math::hash3;
use crate::voxel::palette::{MatClass, entry, to_linear_rgba};
use crate::voxel::{CHUNK_SIZE, CHUNK_VOLUME, Chunk, VoxModel, VoxelWorld};
use bevy_asset::RenderAssetUsages;
use bevy_math::{IVec3, Vec3};
use bevy_mesh::{Indices, Mesh, PrimitiveTopology};
use rayon::prelude::*;

/// 4-level Vertex Ambient Occlusion brightness factors `[0, 1, 2, 3]`.
pub const AOF: [f32; 4] = [0.40, 0.62, 0.83, 1.00];

struct FaceSpec {
    normal: [i32; 3],
    corners: [[i32; 3]; 4],
    ta: usize,
    tb: usize,
}

/// Canonical 6 voxel faces matching CCW winding and tangent axes `(ta, tb)`.
const FACES: [FaceSpec; 6] = [
    FaceSpec {
        normal: [1, 0, 0],
        corners: [[1, 0, 0], [1, 1, 0], [1, 1, 1], [1, 0, 1]],
        ta: 1,
        tb: 2,
    },
    FaceSpec {
        normal: [-1, 0, 0],
        corners: [[0, 0, 0], [0, 0, 1], [0, 1, 1], [0, 1, 0]],
        ta: 1,
        tb: 2,
    },
    FaceSpec {
        normal: [0, 1, 0],
        corners: [[0, 1, 0], [0, 1, 1], [1, 1, 1], [1, 1, 0]],
        ta: 0,
        tb: 2,
    },
    FaceSpec {
        normal: [0, -1, 0],
        corners: [[0, 0, 0], [1, 0, 0], [1, 0, 1], [0, 0, 1]],
        ta: 0,
        tb: 2,
    },
    FaceSpec {
        normal: [0, 0, 1],
        corners: [[0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]],
        ta: 0,
        tb: 1,
    },
    FaceSpec {
        normal: [0, 0, -1],
        corners: [[0, 0, 0], [0, 1, 0], [1, 1, 0], [1, 0, 0]],
        ta: 0,
        tb: 1,
    },
];

/// CPU-side vertex/index staging buffer for one material bucket (`Opaque`, `Emissive`, `Glass`).
#[derive(Clone, Debug, Default)]
pub struct MeshBuffers {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub colors: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
}

impl MeshBuffers {
    /// Returns true if no faces were emitted.
    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.positions.is_empty()
    }

    /// Translates all vertex positions by `-pivot`.
    pub fn translate(&mut self, offset: Vec3) {
        if offset == Vec3::ZERO {
            return;
        }
        for p in &mut self.positions {
            p[0] += offset.x;
            p[1] += offset.y;
            p[2] += offset.z;
        }
    }

    /// Converts these staging buffers into a Bevy `Mesh` using `u16` indices when `<= 65_535` vertices.
    #[must_use]
    pub fn into_bevy_mesh(self) -> Option<Mesh> {
        if self.positions.is_empty() {
            return None;
        }
        let v_count = self.positions.len();
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.colors);

        if v_count <= 65_535 {
            let idx16: Vec<u16> = self.indices.into_iter().map(|i| i as u16).collect();
            mesh.insert_indices(Indices::U16(idx16));
        } else {
            mesh.insert_indices(Indices::U32(self.indices));
        }
        Some(mesh)
    }

    /// Merges multiple staging buffers of the same `MatClass` into a single draw-call buffer.
    #[must_use]
    pub fn merge(parts: Vec<Self>) -> Option<Self> {
        let total_verts: usize = parts.iter().map(|p| p.positions.len()).sum();
        if total_verts == 0 {
            return None;
        }
        let total_indices: usize = parts.iter().map(|p| p.indices.len()).sum();
        let mut merged = Self {
            positions: Vec::with_capacity(total_verts),
            normals: Vec::with_capacity(total_verts),
            colors: Vec::with_capacity(total_verts),
            indices: Vec::with_capacity(total_indices),
        };
        for part in parts {
            let base = merged.positions.len() as u32;
            merged.positions.extend(part.positions);
            merged.normals.extend(part.normals);
            merged.colors.extend(part.colors);
            merged.indices.extend(part.indices.into_iter().map(|i| i + base));
        }
        Some(merged)
    }
}

/// Computes the 4-level vertex AO value `[0..=3]` given `side1`, `side2`, and `corner` occupancy.
#[inline]
#[must_use]
pub const fn compute_vertex_ao(side1: bool, side2: bool, corner: bool) -> u8 {
    if side1 && side2 {
        0
    } else {
        3 - (side1 as u8 + side2 as u8 + corner as u8)
    }
}

/// Builds raw `[Opaque, Emissive, Glass]` mesh buffers for one chunk.
#[must_use]
pub fn mesh_chunk_buffers<F>(
    world: &VoxelWorld,
    chunk: &Chunk,
    shade_fn: Option<&F>,
) -> [MeshBuffers; 3]
where
    F: Fn(i32, i32, i32, [i32; 3]) -> f32 + Sync,
{
    let mut buckets = [
        MeshBuffers::default(),
        MeshBuffers::default(),
        MeshBuffers::default(),
    ];
    let base_x = chunk.coord.x * CHUNK_SIZE;
    let base_y = chunk.coord.y * CHUNK_SIZE;
    let base_z = chunk.coord.z * CHUNK_SIZE;

    for idx in 0..CHUNK_VOLUME {
        let voxel_id = chunk.data[idx];
        if voxel_id == 0 {
            continue;
        }
        let pc = entry(voxel_id);
        let cls = pc.class;
        let x = base_x + (idx >> 10) as i32;
        let y = base_y + ((idx >> 5) & 31) as i32;
        let z = base_z + (idx & 31) as i32;
        let dither = 1.0 + (hash3(x, y, z) - 0.5) * 2.0 * pc.dither;

        for face in &FACES {
            let d = face.normal;
            let nx = x + d[0];
            let ny = y + d[1];
            let nz = z + d[2];

            let nb = world.get(nx, ny, nz);
            if nb != 0 {
                let nb_cls = entry(nb).class;
                if !(nb_cls == MatClass::Glass && cls != MatClass::Glass) {
                    continue;
                }
            }

            let sh = shade_fn.map_or(1.0, |f| f(x, y, z, d));
            let buf = &mut buckets[cls.index()];
            let base_vert = buf.positions.len() as u32;
            let mut ao_levels = [3u8; 4];

            for (k, v) in face.corners.iter().enumerate() {
                let ao = if cls == MatClass::Opaque {
                    let oa = if v[face.ta] != 0 { 1 } else { -1 };
                    let ob = if v[face.tb] != 0 { 1 } else { -1 };
                    let (mut ax, mut ay, mut az) = (nx, ny, nz);
                    let (mut bx, mut by, mut bz) = (nx, ny, nz);
                    let (mut cx, mut cy, mut cz) = (nx, ny, nz);

                    if face.ta == 0 {
                        ax += oa;
                        cx += oa;
                    } else {
                        ay += oa;
                        cy += oa;
                    }
                    if face.tb == 1 {
                        by += ob;
                        cy += ob;
                    } else {
                        bz += ob;
                        cz += ob;
                    }
                    let s1 = world.get(ax, ay, az) != 0;
                    let s2 = world.get(bx, by, bz) != 0;
                    let s3 = world.get(cx, cy, cz) != 0;
                    compute_vertex_ao(s1, s2, s3)
                } else {
                    3
                };

                ao_levels[k] = ao;
                let br = dither * sh * AOF[ao as usize];
                buf.positions
                    .push([(x + v[0]) as f32, (y + v[1]) as f32, (z + v[2]) as f32]);
                buf.normals.push([d[0] as f32, d[1] as f32, d[2] as f32]);
                buf.colors.push(to_linear_rgba(pc, br));
            }

            if ao_levels[0] + ao_levels[2] >= ao_levels[1] + ao_levels[3] {
                buf.indices.extend_from_slice(&[
                    base_vert,
                    base_vert + 1,
                    base_vert + 2,
                    base_vert,
                    base_vert + 2,
                    base_vert + 3,
                ]);
            } else {
                buf.indices.extend_from_slice(&[
                    base_vert + 1,
                    base_vert + 2,
                    base_vert + 3,
                    base_vert + 1,
                    base_vert + 3,
                    base_vert,
                ]);
            }
        }
    }

    buckets
}

/// Meshes one chunk directly into `[Option<Mesh>; 3]` (`Opaque`, `Emissive`, `Glass`).
#[must_use]
pub fn mesh_chunk(world: &VoxelWorld, chunk: &Chunk) -> [Option<Mesh>; 3] {
    let no_shade: Option<&fn(i32, i32, i32, [i32; 3]) -> f32> = None;
    let [b0, b1, b2] = mesh_chunk_buffers(world, chunk, no_shade);
    [b0.into_bevy_mesh(), b1.into_bevy_mesh(), b2.into_bevy_mesh()]
}

/// Meshes all non-empty chunks in `world` in parallel using `rayon`.
#[must_use]
pub fn mesh_world_parallel(world: &VoxelWorld) -> Vec<(IVec3, [Option<Mesh>; 3])> {
    let chunks: Vec<&Chunk> = world.non_empty_chunks().collect();
    chunks
        .into_par_iter()
        .map(|chunk| (chunk.coord, mesh_chunk(world, chunk)))
        .collect()
}

/// Builds merged `[Opaque, Emissive, Glass]` Bevy meshes for a standalone `VoxModel`, offset by `-model.pivot`.
#[must_use]
pub fn mesh_vox_model<F>(model: &VoxModel, shade_fn: Option<&F>) -> [Option<Mesh>; 3]
where
    F: Fn(i32, i32, i32, [i32; 3]) -> f32 + Sync,
{
    let mut parts: [Vec<MeshBuffers>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    for chunk in model.world.non_empty_chunks() {
        let [b0, b1, b2] = mesh_chunk_buffers(&model.world, chunk, shade_fn);
        if !b0.is_empty() {
            parts[0].push(b0);
        }
        if !b1.is_empty() {
            parts[1].push(b1);
        }
        if !b2.is_empty() {
            parts[2].push(b2);
        }
    }

    let [p0, p1, p2] = parts;
    let mut out = [None, None, None];
    for (idx, bucket) in [p0, p1, p2].into_iter().enumerate() {
        if let Some(mut merged) = MeshBuffers::merge(bucket) {
            merged.translate(-model.pivot);
            out[idx] = merged.into_bevy_mesh();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voxel::palette::id;

    #[test]
    fn single_voxel_emits_6_faces_and_u16_indices() {
        let mut world = VoxelWorld::new();
        world.set(0, 0, 0, id::WHITE);
        let meshes = mesh_world_parallel(&world);
        assert_eq!(meshes.len(), 1);
        let opaque = meshes[0].1[0].as_ref().expect("single voxel has opaque mesh");
        assert_eq!(opaque.count_vertices(), 24);
        match opaque.indices().expect("has indices") {
            Indices::U16(v) => assert_eq!(v.len(), 36),
            Indices::U32(_) => panic!("expected U16 indices for 24 vertices"),
        }
    }

    #[test]
    fn adjacent_opaque_voxels_cull_shared_face() {
        let mut world = VoxelWorld::new();
        world.set(0, 0, 0, id::PANEL);
        world.set(1, 0, 0, id::PANEL);
        let meshes = mesh_world_parallel(&world);
        let opaque = meshes[0].1[0].as_ref().expect("opaque mesh");
        // Two cubes share 2 hidden faces => 12 - 2 = 10 faces => 40 vertices.
        assert_eq!(opaque.count_vertices(), 40);
    }

    #[test]
    fn opaque_face_adjacent_to_glass_is_preserved() {
        let mut world = VoxelWorld::new();
        world.set(0, 0, 0, id::PANEL);
        world.set(1, 0, 0, id::GLASS);
        let meshes = mesh_world_parallel(&world);
        let opaque = meshes[0].1[0].as_ref().expect("opaque mesh");
        let glass = meshes[0].1[2].as_ref().expect("glass mesh");
        // Opaque keeps all 6 faces (adjacent to glass is not culled); glass culls its -X face against opaque (5 faces).
        assert_eq!(opaque.count_vertices(), 24);
        assert_eq!(glass.count_vertices(), 20);
    }

    #[test]
    fn vertex_ao_and_diagonal_flip_work_correctly() {
        assert_eq!(compute_vertex_ao(true, true, false), 0);
        assert_eq!(compute_vertex_ao(true, true, true), 0);
        assert_eq!(compute_vertex_ao(true, false, false), 2);
        assert_eq!(compute_vertex_ao(false, false, false), 3);

        // Concave L-corner: one neighbor blocks one corner of +Y face at (0,0,0), flipping diagonal.
        let mut world = VoxelWorld::new();
        world.set(0, 0, 0, id::WHITE);
        world.set(1, 1, 1, id::WHITE); // corner blocker at (+1, +1, +1) -> reduces ao[2] on +Y face? Wait: check +Y corners.
        world.set(-1, 1, 0, id::WHITE); // blocks side along -X on +Y face at (0,0,0).
        world.set(0, 1, -1, id::WHITE); // blocks side along -Z on +Y face at (0,0,0) -> corner 0 has s1=1,s2=1 => ao[0]=0!
        let chunk = world.non_empty_chunks().next().unwrap();
        let no_shade: Option<&fn(i32, i32, i32, [i32; 3]) -> f32> = None;
        let [buf, _, _] = mesh_chunk_buffers(&world, chunk, no_shade);
        // Ensure indices remain valid triangle indices and all vertices are emitted.
        assert!(!buf.is_empty());
        assert_eq!(buf.indices.len() % 6, 0);
        // On +Y face of (0,0,0), ao[0] == 0 and ao[2] == 2 (Wait: (1,1,1) also lowers ao[2]), check direct flip case:
        // With (1,1,1) removed, ao[0]=0, ao[1]=2, ao[2]=3? No: (-1,1,0) hits v=(0,1,0) and (0,1,1); (0,1,-1) hits v=(0,1,0) and (1,1,0) => ao[0]=0, ao[1]=2, ao[2]=3, ao[3]=2 -> ao[0]+ao[2]=3 < ao[1]+ao[3]=4 => flipped!
        let mut w2 = VoxelWorld::new();
        w2.set(0, 0, 0, id::WHITE);
        w2.set(-1, 1, 0, id::WHITE);
        w2.set(0, 1, -1, id::WHITE);
        let ch2 = w2.non_empty_chunks().next().unwrap();
        let [b2, _, _] = mesh_chunk_buffers(&w2, ch2, no_shade);
        // Find the +Y face (normal [0, 1, 0]) of voxel (0,0,0) and assert its quad uses flipped winding (b+1, b+2, b+3, b+1, b+3, b).
        let mut found_flipped = false;
        for tri_pair in b2.indices.chunks_exact(6) {
            let v0 = tri_pair[0] as usize;
            if b2.normals[v0] == [0.0, 1.0, 0.0] && b2.positions[v0][1] == 1.0 {
                // Flipped quad starts at base+1 instead of base, so tri_pair[5] == tri_pair[0] - 1.
                if tri_pair[5] + 1 == tri_pair[0] {
                    found_flipped = true;
                }
            }
        }
        assert!(found_flipped, "expected +Y concave corner quad to flip diagonal");
    }

    #[test]
    fn large_buffer_switches_to_u32_indices() {
        let mut buf = MeshBuffers::default();
        for i in 0..65_540u32 {
            buf.positions.push([i as f32, 0.0, 0.0]);
            buf.normals.push([0.0, 1.0, 0.0]);
            buf.colors.push([1.0, 1.0, 1.0, 1.0]);
        }
        buf.indices.extend_from_slice(&[0, 1, 2]);
        let mesh = buf.into_bevy_mesh().expect("non-empty mesh");
        assert!(matches!(mesh.indices(), Some(Indices::U32(_))));
    }

    #[test]
    fn vox_model_pivot_offsets_vertices() {
        let mut model = VoxModel::new(Vec3::new(0.5, 1.0, 0.5));
        model.set(0, 0, 0, id::ORANGE);
        let no_shade: Option<&fn(i32, i32, i32, [i32; 3]) -> f32> = None;
        let [opaque, _, _] = mesh_vox_model(&model, no_shade);
        let mesh = opaque.expect("opaque model mesh");
        let positions = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .expect("positions")
            .as_float3()
            .expect("float3");
        assert!(positions.iter().any(|p| (p[0] + 0.5).abs() < 1e-6 && (p[1] + 1.0).abs() < 1e-6));
    }
}
