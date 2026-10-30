//! The surface extraction of the previous revision, verbatim (a per-volume
//! edge hash, no block caches): the reference that the block-cached
//! kernels in `mesh.rs` must match, vertex for vertex, up to vertex order.

#![allow(clippy::all, dead_code)]

//! Surface extraction: marching cubes over the allocated blocks, and the
//! surface voxels as a point cloud.

#[allow(unused_imports)]
use eidos_core::prelude::*;

use crate::hash::{KeyMap, pack};
use crate::mc_table::{EDGE_AXIS, EDGE_CORNERS, TABLE};
use crate::volume::{BLOCK_SIDE, BLOCK_VOXELS, TsdfVolume, VoxelLookup};

/// An indexed triangle mesh in the volume's reference frame. Triangles
/// wind counter-clockwise seen from outside (the side the camera saw),
/// and vertices are shared between the triangles that meet at them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TriangleMesh {
    pub positions: Vec<[f32; 3]>,
    /// Unit normals from the TSDF's gradient, pointing out of the surface.
    pub normals: Vec<[f32; 3]>,
    /// Grey per vertex; empty when the volume keeps no grey.
    pub grey: Vec<u8>,
    pub triangles: Vec<[u32; 3]>,
}

impl TriangleMesh {
    pub fn clear(&mut self) {
        self.positions.clear();
        self.normals.clear();
        self.grey.clear();
        self.triangles.clear();
    }

    pub fn vertex_count(&self) -> usize {
        self.positions.len()
    }

    pub fn triangle_count(&self) -> usize {
        self.triangles.len()
    }
}

/// Points in the volume's reference frame with normals and optional grey.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PointCloud {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    /// Grey per point; empty when the volume keeps no grey.
    pub grey: Vec<u8>,
}

impl PointCloud {
    pub fn clear(&mut self) {
        self.positions.clear();
        self.normals.clear();
        self.grey.clear();
    }

    pub fn len(&self) -> usize {
        self.positions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.positions.is_empty()
    }
}

/// Which voxels take part in extraction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExtractionConfig {
    /// Voxels with a lower accumulated weight count as unobserved (a voxel
    /// never observed always does); a cube with an unobserved corner yields
    /// no triangles. 0 keeps every observed voxel; raise it to drop
    /// surfaces seen only briefly.
    pub min_weight: f32,
}

impl Default for ExtractionConfig {
    fn default() -> Self {
        Self { min_weight: 0.0 }
    }
}

/// Marching cubes over a [`TsdfVolume`], keeping its edge-to-vertex table
/// between calls so a repeated extraction into the same mesh allocates
/// only when the surface grows.
#[derive(Clone, Debug, Default)]
pub struct MeshExtractor {
    edges: KeyMap,
}

impl MeshExtractor {
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces `mesh` with the zero level set of `volume`.
    ///
    /// Every cube of eight neighbouring voxel centres whose corners are all
    /// observed is triangulated (cubes on a block's far faces reach into
    /// the neighbouring blocks). A vertex sits on a cube edge where the
    /// linear interpolation of the two corner values crosses zero, and is
    /// shared by every triangle on that edge; its normal and grey are
    /// interpolated from the corners' (normals by central differences of
    /// the TSDF).
    pub fn extract(
        &mut self,
        volume: &TsdfVolume,
        config: &ExtractionConfig,
        mesh: &mut TriangleMesh,
    ) {
        mesh.clear();
        self.edges.clear();
        let min_weight = config.min_weight.max(f32::MIN_POSITIVE);
        let voxel = volume.voxel_size();
        let has_grey = volume.config().store_grey;
        let mut lookup = VoxelLookup::new(volume);
        let mut gradients = VoxelLookup::new(volume);
        for (block, &coords) in volume.block_coords().iter().enumerate() {
            let base = block * BLOCK_VOXELS;
            let origin = coords.map(|c| c * BLOCK_SIDE as i32);
            for local in 0..BLOCK_VOXELS {
                let (x, y, z) = (local & 7, (local >> 3) & 7, local >> 6);
                let cell = [
                    origin[0] + x as i32,
                    origin[1] + y as i32,
                    origin[2] + z as i32,
                ];
                let interior = x < 7 && y < 7 && z < 7;
                let mut values = [0f32; 8];
                let mut indices = [0usize; 8];
                let mut observed = true;
                for corner in 0..8 {
                    let (dx, dy, dz) = (corner & 1, (corner >> 1) & 1, corner >> 2);
                    let index = if interior {
                        base + local + dx + (dy << 3) + (dz << 6)
                    } else {
                        match lookup.index([
                            cell[0] + dx as i32,
                            cell[1] + dy as i32,
                            cell[2] + dz as i32,
                        ]) {
                            Some(index) => index,
                            None => {
                                observed = false;
                                break;
                            }
                        }
                    };
                    let weight = volume.weight_of(index);
                    if weight < min_weight {
                        observed = false;
                        break;
                    }
                    values[corner] = crate::volume::decode_tsdf(volume.tsdf[index]);
                    indices[corner] = index;
                }
                if !observed {
                    continue;
                }
                let mut case = 0usize;
                for (corner, &value) in values.iter().enumerate() {
                    if value < 0.0 {
                        case |= 1 << corner;
                    }
                }
                let count = TABLE.len[case] as usize;
                if count == 0 {
                    continue;
                }
                for triangle in TABLE.edges[case][..count].chunks_exact(3) {
                    let mut ids = [0u32; 3];
                    for (id, &edge) in ids.iter_mut().zip(triangle) {
                        let edge = edge as usize;
                        let [a, b] = EDGE_CORNERS[edge];
                        let lower = [
                            cell[0] + (a & 1) as i32,
                            cell[1] + ((a >> 1) & 1) as i32,
                            cell[2] + (a >> 2) as i32,
                        ];
                        // Inside the block range, so always packs.
                        let key = pack(lower, EDGE_AXIS[edge] as u32).unwrap_or(0);
                        let next = mesh.positions.len() as u32;
                        let (vertex, new) = self.edges.get_or_insert_with(key, || next);
                        *id = vertex;
                        if !new {
                            continue;
                        }
                        let (va, vb) = (values[a], values[b]);
                        let t = if va == vb {
                            0.5
                        } else {
                            (va / (va - vb)).clamp(0.0, 1.0)
                        };
                        let axis = EDGE_AXIS[edge];
                        let mut position = lower.map(|c| (c as f32 + 0.5) * voxel);
                        position[axis] += t * voxel;
                        let mut upper = lower;
                        upper[axis] += 1;
                        let ga = gradients.gradient(lower, min_weight);
                        let gb = gradients.gradient(upper, min_weight);
                        let normal = normalize([
                            ga[0] + (gb[0] - ga[0]) * t,
                            ga[1] + (gb[1] - ga[1]) * t,
                            ga[2] + (gb[2] - ga[2]) * t,
                        ]);
                        mesh.positions.push(position);
                        mesh.normals.push(normal);
                        if has_grey {
                            let (ia, ib) = (indices[a], indices[b]);
                            let (ga, gb) = (
                                crate::volume::decode_grey(volume.grey[ia]),
                                crate::volume::decode_grey(volume.grey[ib]),
                            );
                            let g = ga + (gb - ga) * t;
                            mesh.grey.push(g.round().clamp(0.0, 255.0) as u8);
                        }
                    }
                    mesh.triangles.push(ids);
                }
            }
        }
    }
}

/// Configuration of [`extract_surface_points`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CloudConfig {
    /// Voxels with a lower accumulated weight count as unobserved (a voxel
    /// never observed always does).
    pub min_weight: f32,
}

impl Default for CloudConfig {
    fn default() -> Self {
        Self { min_weight: 0.0 }
    }
}

/// Replaces `cloud` with the volume's surface voxels: every observed voxel
/// with a face neighbour of the other sign whose value is no nearer zero
/// (so each crossing of the zero level between two voxels yields the
/// nearer one, about one point per voxel of surface). Each point is moved
/// along the TSDF's gradient onto the zero level, as far as the linear
/// crossing towards the neighbour on the axis nearest the gradient puts
/// it, and takes the gradient's direction as its normal.
pub fn extract_surface_points(volume: &TsdfVolume, config: &CloudConfig, cloud: &mut PointCloud) {
    cloud.clear();
    let min_weight = config.min_weight.max(f32::MIN_POSITIVE);
    let voxel = volume.voxel_size();
    let has_grey = volume.config().store_grey;
    let mut lookup = VoxelLookup::new(volume);
    for (block, &coords) in volume.block_coords().iter().enumerate() {
        let base = block * BLOCK_VOXELS;
        for local in 0..BLOCK_VOXELS {
            let index = base + local;
            let weight = volume.weight_of(index);
            if weight <= 0.0 || weight < min_weight {
                continue;
            }
            let value = crate::volume::decode_tsdf(volume.tsdf[index]);
            let global = [
                coords[0] * 8 + (local & 7) as i32,
                coords[1] * 8 + ((local >> 3) & 7) as i32,
                coords[2] * 8 + (local >> 6) as i32,
            ];
            // The opposite-signed neighbours no nearer zero; for each, the
            // fraction of the way to it where the TSDF crosses zero.
            let mut crossings = [None::<f32>; 3];
            for axis in 0..3 {
                for step in [-1, 1] {
                    let mut neighbour = global;
                    neighbour[axis] += step;
                    if let Some(other) = lookup.tsdf(neighbour, min_weight) {
                        // Ties go to the negative side.
                        let nearer = value.abs() < other.abs()
                            || (value.abs() == other.abs() && value < 0.0);
                        if (value < 0.0) != (other < 0.0) && nearer {
                            let t = value / (value - other);
                            crossings[axis] = Some(crossings[axis].map_or(t, |c: f32| c.min(t)));
                        }
                    }
                }
            }
            if crossings.iter().all(Option::is_none) {
                continue;
            }
            let gradient = lookup.gradient(global, min_weight);
            let normal = normalize(gradient);
            if normal == [0.0; 3] {
                continue;
            }
            // Distance to the zero level along the normal, from the crossing
            // on the axis the normal is closest to: for a planar surface, the
            // crossing at `t` voxels along axis `a` is `t |n_a|` voxels away.
            let (axis, t) = (0..3)
                .filter_map(|a| crossings[a].map(|t| (a, t)))
                .max_by(|x, y| normal[x.0].abs().total_cmp(&normal[y.0].abs()))
                .unwrap_or((0, 0.0));
            let distance = t * normal[axis].abs() * voxel * if value < 0.0 { -1.0 } else { 1.0 };
            let centre = global.map(|c| (c as f32 + 0.5) * voxel);
            cloud.positions.push([
                centre[0] - normal[0] * distance,
                centre[1] - normal[1] * distance,
                centre[2] - normal[2] * distance,
            ]);
            cloud.normals.push(normal);
            if has_grey {
                cloud.grey.push(
                    crate::volume::decode_grey(volume.grey[index])
                        .round()
                        .clamp(0.0, 255.0) as u8,
                );
            }
        }
    }
}

#[inline]
pub(crate) fn normalize(v: [f32; 3]) -> [f32; 3] {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if n > 0.0 && n.is_finite() {
        [v[0] / n, v[1] / n, v[2] / n]
    } else {
        [0.0; 3]
    }
}
