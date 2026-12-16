//! Surface extraction: marching cubes over the allocated blocks, and the
//! surface voxels as a point cloud.
//!
//! Both work block by block and keep each block's output between calls, so
//! an extractor used again rebuilds only the blocks integration changed
//! since its last call and their neighbours (see [`crate::blocks::plan`]).
//! A mesh vertex belongs to the block holding its edge's lower voxel, and a
//! triangle names its vertices by owner block and rank within the owner;
//! the flat arrays are assembled from the blocks on each call.

#[allow(unused_imports)]
use eidos_core::prelude::*;

use crate::blocks::{
    PAD, PAD_AREA, Pad, STEPS, Synced, block_has_crossing, gradient, owner_slot, pad_index, plan,
};
use crate::mc_table::{EDGE_AXIS, EDGE_CORNERS, TABLE};
use crate::volume::{BLOCK_SIDE, BLOCK_VOXELS, NO_BLOCK, TsdfVolume, decode_grey};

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

/// The voxels an extraction reads ([`MeshExtractor::reads`]), both lists
/// ascending by block.
#[derive(Clone, Debug, Default)]
pub struct MeshReads {
    /// Blocks read whole: the ones the extraction rebuilds.
    pub blocks: Vec<u32>,
    /// The other blocks it reads a seam of: the block, and its reach (bit
    /// `s` set where a rebuilt block reaches it through that block's
    /// neighbour slot `s`); [`MeshReads::seam_voxels`] lists the voxels.
    pub seams: Vec<[u32; 2]>,
    reach: Vec<u32>,
}

impl MeshReads {
    /// The rows of a seam block's voxels a reach reads: per row `y + 8 z`,
    /// bit `x` set where voxel `x + 8 y + 64 z` is read.
    pub fn seam_rows(reach: u32) -> [u8; 64] {
        // Along an axis, the local coordinates a block at offset -1, 0 or 1
        // from the reader is read at (one layer below a block, two above).
        const LAYERS: [u8; 3] = [0x80, 0xFF, 0x03];
        let mut rows = [0u8; 64];
        let mut bits = reach;
        while bits != 0 {
            let slot = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            let (x, y, z) = (LAYERS[slot % 3], LAYERS[slot / 3 % 3], LAYERS[slot / 9]);
            for (r, row) in rows.iter_mut().enumerate() {
                if (y >> (r & 7)) & 1 == 1 && (z >> (r >> 3)) & 1 == 1 {
                    *row |= x;
                }
            }
        }
        rows
    }

    /// The voxels (`x + 8 y + 64 z`, ascending) a reach reads, into `out`.
    pub fn seam_voxels(reach: u32, out: &mut Vec<u16>) {
        out.clear();
        for (r, &row) in Self::seam_rows(reach).iter().enumerate() {
            let mut xs = row;
            while xs != 0 {
                let x = xs.trailing_zeros() as usize;
                xs &= xs - 1;
                out.push((x + 8 * r) as u16);
            }
        }
    }

    /// How many voxels a reach reads.
    pub fn seam_len(reach: u32) -> usize {
        Self::seam_rows(reach)
            .iter()
            .map(|r| r.count_ones() as usize)
            .sum()
    }
}

/// Edge slots per block: three axes of the block's 512 lower voxels.
const EDGE_SLOTS: usize = 3 * BLOCK_VOXELS;
const SLOT_WORDS: usize = EDGE_SLOTS / 64;
/// A triangle corner is the owner's offset bits above this many bits and
/// the edge slot below them.
const SLOT_BITS: u32 = 11;
const SLOT_MASK: u16 = (1 << SLOT_BITS) - 1;
/// The padded x bits a block owns: x `1..=8` (local `0..=7`).
const OWN: u16 = 0x1FE;

/// One block's mesh: the vertices it owns and its triangles.
#[derive(Clone, Debug, Default)]
struct BlockMesh {
    /// Bit `axis * 512 + lower voxel` is set where the block owns a vertex.
    mask: [u64; SLOT_WORDS],
    /// Owned vertices before each mask word.
    rank: [u16; SLOT_WORDS],
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    grey: Vec<u8>,
    /// Triangles, each corner `(owner offset bits << 11) | edge slot`.
    triangles: Vec<[u16; 3]>,
}

impl BlockMesh {
    /// The rank of the vertex on edge `slot`, which the block owns.
    #[inline]
    fn vertex(&self, slot: usize) -> u32 {
        let (word, bit) = (slot >> 6, slot & 63);
        debug_assert!(self.mask[word] >> bit & 1 == 1, "edge {slot} has no vertex");
        u32::from(self.rank[word]) + (self.mask[word] & ((1u64 << bit) - 1)).count_ones()
    }
}

/// Marching cubes over a [`TsdfVolume`], keeping each block's mesh between
/// calls: a repeated extraction of the same volume rebuilds only the blocks
/// integration changed since (and their neighbours), and allocates only
/// when the surface grows. Use one extractor per volume.
#[derive(Clone, Debug, Default)]
pub struct MeshExtractor {
    synced: Option<Synced>,
    /// The extraction in progress: its settings and the next listed block.
    now: Option<Synced>,
    cursor: usize,
    blocks: Vec<BlockMesh>,
    marks: Vec<bool>,
    list: Vec<u32>,
    bases: Vec<u32>,
    tri_bases: Vec<usize>,
    pad: Pad,
    rebuilt: usize,
}

impl MeshExtractor {
    pub fn new() -> Self {
        Self::default()
    }

    /// Blocks rebuilt by the last call (every block after a full extraction).
    pub fn rebuilt_blocks(&self) -> usize {
        self.rebuilt
    }

    /// Heap bytes the extractor keeps between extractions (capacity): the
    /// cached block meshes and the working lists.
    pub fn memory_bytes(&self) -> usize {
        let blocks: usize = self
            .blocks
            .iter()
            .map(|b| {
                b.positions.capacity() * 12
                    + b.normals.capacity() * 12
                    + b.grey.capacity()
                    + b.triangles.capacity() * 6
            })
            .sum();
        self.blocks.capacity() * core::mem::size_of::<BlockMesh>()
            + blocks
            + self.marks.capacity() / 8
            + self.list.capacity() * 4
            + self.bases.capacity() * 4
            + self.tri_bases.capacity() * core::mem::size_of::<usize>()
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
        self.begin(volume, config);
        while !self.advance(volume, usize::MAX) {}
        self.finish(volume, mesh);
    }

    /// The voxels the next extraction of `volume` reads (with the volume
    /// unchanged until it [`begin`](Self::begin)s), for a volume whose
    /// voxels are kept elsewhere: the blocks it rebuilds whole, and the
    /// voxels of their other neighbours their padded neighbourhoods reach
    /// (one layer below a block, two above).
    pub fn reads(&mut self, volume: &TsdfVolume, config: &ExtractionConfig, reads: &mut MeshReads) {
        let now = self.synced_for(volume, config);
        let all = plan(
            volume,
            self.synced,
            now,
            self.blocks.len(),
            &mut self.marks,
            &mut self.list,
        );
        reads.blocks.clear();
        reads.seams.clear();
        reads.blocks.extend_from_slice(&self.list);
        if all {
            return;
        }
        // Per neighbour outside the rebuilt blocks, bit `s` set where a
        // rebuilt block reaches it through its neighbour slot `s`.
        let n = volume.block_count();
        reads.reach.clear();
        reads.reach.resize(n, 0);
        for &block in &self.list {
            for (slot, &neighbour) in volume.neighbours[block as usize].iter().enumerate() {
                if neighbour != NO_BLOCK && !self.marks[neighbour as usize] {
                    reads.reach[neighbour as usize] |= 1 << slot;
                }
            }
        }
        for (block, &reach) in reads.reach.iter().enumerate() {
            if reach != 0 {
                reads.seams.push([block as u32, reach]);
            }
        }
    }

    fn synced_for(&self, volume: &TsdfVolume, config: &ExtractionConfig) -> Synced {
        Synced {
            uid: volume.uid(),
            pass: volume.pass,
            min_weight: config.min_weight.max(f32::MIN_POSITIVE),
            has_grey: volume.config().store_grey,
        }
    }

    /// Starts an extraction of `volume` to be run in steps: [`advance`] the
    /// blocks to rebuild, then [`finish`] to assemble the mesh. The volume
    /// must not change until `finish`.
    ///
    /// [`advance`]: Self::advance
    /// [`finish`]: Self::finish
    pub fn begin(&mut self, volume: &TsdfVolume, config: &ExtractionConfig) {
        let now = self.synced_for(volume, config);
        plan(
            volume,
            self.synced,
            now,
            self.blocks.len(),
            &mut self.marks,
            &mut self.list,
        );
        self.blocks
            .resize_with(volume.block_count(), BlockMesh::default);
        self.rebuilt = self.list.len();
        self.now = Some(now);
        self.cursor = 0;
    }

    /// Rebuilds up to `units` of the blocks [`begin`](Self::begin) listed.
    /// Returns whether all of them are rebuilt.
    pub fn advance(&mut self, volume: &TsdfVolume, units: usize) -> bool {
        let Some(now) = self.now else {
            return true;
        };
        let voxel = volume.voxel_size();
        let coords = volume.block_coords();
        let end = self.cursor.saturating_add(units).min(self.list.len());
        #[cfg(feature = "rayon")]
        let ran_par = if self.cursor == 0
            && end == self.list.len()
            && end >= 16
            && rayon::current_num_threads() > 1
        {
            use rayon::prelude::*;
            let marks = &self.marks;
            let rebuild_all =
                self.list.len() == self.blocks.len() || marks.len() < self.blocks.len();
            let num_threads = rayon::current_num_threads();
            let chunk = (self.blocks.len() / (num_threads * 4)).clamp(16, 256);
            self.blocks.par_chunks_mut(chunk).enumerate().for_each_init(
                Pad::default,
                |pad, (chunk_idx, block_slice)| {
                    let base = chunk_idx * chunk;
                    for (off, bm) in block_slice.iter_mut().enumerate() {
                        let block = base + off;
                        if !rebuild_all && !marks[block] {
                            continue;
                        }
                        if !block_has_crossing(volume, block, now.min_weight) {
                            bm.mask = [0; SLOT_WORDS];
                            bm.rank = [0; SLOT_WORDS];
                            bm.positions.clear();
                            bm.normals.clear();
                            bm.grey.clear();
                            bm.triangles.clear();
                            continue;
                        }
                        pad.gather(volume, block, now.min_weight, now.has_grey);
                        let origin = coords[block].map(|c| c * BLOCK_SIDE as i32);
                        build_mesh_block(pad, bm, origin, voxel, now.has_grey);
                    }
                },
            );
            true
        } else {
            false
        };
        #[cfg(not(feature = "rayon"))]
        let ran_par = false;
        if !ran_par {
            for &block in &self.list[self.cursor..end] {
                let block = block as usize;
                if !block_has_crossing(volume, block, now.min_weight) {
                    let b = &mut self.blocks[block];
                    b.mask = [0; SLOT_WORDS];
                    b.rank = [0; SLOT_WORDS];
                    b.positions.clear();
                    b.normals.clear();
                    b.grey.clear();
                    b.triangles.clear();
                    continue;
                }
                self.pad.gather(volume, block, now.min_weight, now.has_grey);
                let origin = coords[block].map(|c| c * BLOCK_SIDE as i32);
                build_mesh_block(
                    &self.pad,
                    &mut self.blocks[block],
                    origin,
                    voxel,
                    now.has_grey,
                );
            }
        }
        self.cursor = end;
        end == self.list.len()
    }

    /// Writes the mesh of the rebuilt volume into `mesh` (after the steps of
    /// [`begin`](Self::begin) and [`advance`](Self::advance) are all done).
    pub fn finish(&mut self, volume: &TsdfVolume, mesh: &mut TriangleMesh) {
        let Some(now) = self.now.take() else {
            mesh.clear();
            return;
        };
        self.synced = Some(now);
        self.assemble(volume, mesh, now.has_grey);
    }

    /// Writes the flat mesh from the block caches.
    fn assemble(&mut self, volume: &TsdfVolume, mesh: &mut TriangleMesh, has_grey: bool) {
        self.bases.clear();
        self.bases.reserve(self.blocks.len());
        self.tri_bases.clear();
        self.tri_bases.reserve(self.blocks.len());
        let mut total = 0u32;
        let mut total_tris = 0usize;
        for block in &self.blocks {
            self.bases.push(total);
            self.tri_bases.push(total_tris);
            total += block.positions.len() as u32;
            total_tris += block.triangles.len();
        }
        let total_verts = total as usize;
        if total_verts == 0 && total_tris == 0 {
            mesh.clear();
            return;
        }
        #[cfg(feature = "rayon")]
        if total_tris >= 8192 && rayon::current_num_threads() > 1 {
            use rayon::prelude::*;
            const MAX_CHUNKS: usize = 32;
            let n_blocks = self.blocks.len();
            let n_chunks = (rayon::current_num_threads() * 4)
                .clamp(2, MAX_CHUNKS)
                .min(n_blocks);
            let step = n_blocks.div_ceil(n_chunks);
            let mut ranges = [(0usize, 0usize); MAX_CHUNKS];
            let mut count = 0usize;
            let mut b0 = 0usize;
            while b0 < n_blocks && count < MAX_CHUNKS {
                let b1 = if count + 1 == MAX_CHUNKS {
                    n_blocks
                } else {
                    (b0 + step).min(n_blocks)
                };
                ranges[count] = (b0, b1);
                count += 1;
                b0 = b1;
            }
            // Resize without clearing first so warm buffers skip serial zero-filling
            // of already-initialized elements that parallel workers immediately overwrite.
            mesh.positions.resize(total_verts, [0.0; 3]);
            mesh.normals.resize(total_verts, [0.0; 3]);
            if has_grey {
                mesh.grey.resize(total_verts, 0);
            } else {
                mesh.grey.clear();
            }
            mesh.triangles.resize(total_tris, [0; 3]);

            // Split output slices into disjoint per-chunk views on the stack
            // (zero heap allocation, zero unsafe).
            let mut pos_chunks: [&mut [[f32; 3]]; MAX_CHUNKS] = Default::default();
            let mut norm_chunks: [&mut [[f32; 3]]; MAX_CHUNKS] = Default::default();
            let mut grey_chunks: [&mut [u8]; MAX_CHUNKS] = Default::default();
            let mut tri_chunks: [&mut [[u32; 3]]; MAX_CHUNKS] = Default::default();
            let mut pos_rem = mesh.positions.as_mut_slice();
            let mut norm_rem = mesh.normals.as_mut_slice();
            let mut grey_rem = mesh.grey.as_mut_slice();
            let mut tri_rem = mesh.triangles.as_mut_slice();
            for i in 0..count {
                let (s, e) = ranges[i];
                let v_end = if e < n_blocks {
                    self.bases[e] as usize
                } else {
                    total_verts
                };
                let v_len = v_end - self.bases[s] as usize;
                let t_end = if e < n_blocks {
                    self.tri_bases[e]
                } else {
                    total_tris
                };
                let t_len = t_end - self.tri_bases[s];
                let (p_head, p_tail) = pos_rem.split_at_mut(v_len);
                pos_chunks[i] = p_head;
                pos_rem = p_tail;
                let (n_head, n_tail) = norm_rem.split_at_mut(v_len);
                norm_chunks[i] = n_head;
                norm_rem = n_tail;
                if has_grey {
                    let (g_head, g_tail) = grey_rem.split_at_mut(v_len);
                    grey_chunks[i] = g_head;
                    grey_rem = g_tail;
                }
                let (t_head, t_tail) = tri_rem.split_at_mut(t_len);
                tri_chunks[i] = t_head;
                tri_rem = t_tail;
            }
            let blocks = &self.blocks;
            let bases = &self.bases;
            let neighbours_all = &volume.neighbours;
            let chunk_ranges = &ranges[..count];
            pos_chunks[..count]
                .par_iter_mut()
                .zip(norm_chunks[..count].par_iter_mut())
                .zip(grey_chunks[..count].par_iter_mut())
                .zip(tri_chunks[..count].par_iter_mut())
                .enumerate()
                .for_each(|(ci, (((p_dst, n_dst), g_dst), t_dst))| {
                    let (s, e) = chunk_ranges[ci];
                    let mut v_off = 0usize;
                    let mut t_off = 0usize;
                    for index in s..e {
                        let block = &blocks[index];
                        let nv = block.positions.len();
                        if nv > 0 {
                            p_dst[v_off..v_off + nv].copy_from_slice(&block.positions);
                            n_dst[v_off..v_off + nv].copy_from_slice(&block.normals);
                            if has_grey {
                                g_dst[v_off..v_off + nv].copy_from_slice(&block.grey);
                            }
                            v_off += nv;
                        }
                        if block.triangles.is_empty() {
                            continue;
                        }
                        let neighbours = &neighbours_all[index];
                        let mut owners = [index; 8];
                        for (code, owner) in owners.iter_mut().enumerate() {
                            let n = neighbours[owner_slot(code)];
                            if n != NO_BLOCK {
                                *owner = n as usize;
                            }
                        }
                        let owner_bases = owners.map(|o| bases[o]);
                        for corners in &block.triangles {
                            let mut ids = [0u32; 3];
                            for (id, &corner) in ids.iter_mut().zip(corners) {
                                let code = usize::from(corner >> SLOT_BITS);
                                let slot = usize::from(corner & SLOT_MASK);
                                *id = owner_bases[code] + blocks[owners[code]].vertex(slot);
                            }
                            t_dst[t_off] = ids;
                            t_off += 1;
                        }
                    }
                });
            return;
        }
        mesh.clear();
        mesh.positions
            .reserve(total_verts.saturating_sub(mesh.positions.capacity()));
        mesh.normals
            .reserve(total_verts.saturating_sub(mesh.normals.capacity()));
        if has_grey {
            mesh.grey
                .reserve(total_verts.saturating_sub(mesh.grey.capacity()));
        }
        mesh.triangles
            .reserve(total_tris.saturating_sub(mesh.triangles.capacity()));
        for block in &self.blocks {
            if block.positions.is_empty() {
                continue;
            }
            mesh.positions.extend_from_slice(&block.positions);
            mesh.normals.extend_from_slice(&block.normals);
            if has_grey {
                mesh.grey.extend_from_slice(&block.grey);
            }
        }
        for (index, block) in self.blocks.iter().enumerate() {
            if block.triangles.is_empty() {
                continue;
            }
            let neighbours = &volume.neighbours[index];
            // The block owning each offset-bits code (only blocks that
            // exist are ever named).
            let mut owners = [index; 8];
            for (code, owner) in owners.iter_mut().enumerate() {
                let n = neighbours[owner_slot(code)];
                if n != NO_BLOCK {
                    *owner = n as usize;
                }
            }
            let bases = owners.map(|o| self.bases[o]);
            for corners in &block.triangles {
                let mut ids = [0u32; 3];
                for (id, &corner) in ids.iter_mut().zip(corners) {
                    let code = usize::from(corner >> SLOT_BITS);
                    let slot = usize::from(corner & SLOT_MASK);
                    *id = bases[code] + self.blocks[owners[code]].vertex(slot);
                }
                mesh.triangles.push(ids);
            }
        }
    }
}

/// Rebuilds one block's mesh from its padded neighbourhood. The row masks
/// of [`Pad`] say which cubes have observed corners, which have a negative
/// corner and which have only negative ones, and which edges change sign;
/// the vertices and triangles are made only for those.
fn build_mesh_block(
    pad: &Pad,
    block: &mut BlockMesh,
    origin: [i32; 3],
    voxel: f32,
    has_grey: bool,
) {
    block.positions.clear();
    block.normals.clear();
    block.grey.clear();
    block.triangles.clear();
    let (obs, neg) = (&pad.obs, &pad.neg);
    // Per cube origin row `r = py + PAD pz`, bit `px` set where the cube at
    // `(px, py, pz)` has all eight corners observed (`ok`), has a negative
    // corner (`any`), and has no positive corner (`all` negative).
    let mut ok = [0u16; PAD_AREA];
    let mut any = [0u16; PAD_AREA];
    let mut all = [0u16; PAD_AREA];
    let pairs = |q: u16| q & (q >> 1);
    for pz in 0..PAD - 1 {
        for py in 0..PAD - 1 {
            let r = py + PAD * pz;
            let rows = [r, r + 1, r + PAD, r + PAD + 1];
            ok[r] = rows.iter().fold(!0u16, |m, &q| m & pairs(obs[q]));
            any[r] = rows.iter().fold(0u16, |m, &q| m | (neg[q] | (neg[q] >> 1)));
            all[r] = rows.iter().fold(!0u16, |m, &q| m & pairs(neg[q]));
        }
    }
    // The edges that change sign and belong to a cube with observed corners,
    // one bit per owned lower voxel: mask word `axis * 8 + z`, bit `y * 8 + x`.
    let mut mask = [0u64; SLOT_WORDS];
    for pz in 1..=8 {
        for py in 1..=8 {
            let r = py + PAD * pz;
            let shift = 8 * (py - 1);
            let take = |bits: u16| u64::from((bits >> 1) & 0xFF) << shift;
            // Along x, the cubes at `(px, py - i, pz - j)` contain the edge.
            let x_change = (neg[r] ^ (neg[r] >> 1)) & pairs(obs[r]);
            let x_used = ok[r] | ok[r - 1] | ok[r - PAD] | ok[r - PAD - 1];
            mask[pz - 1] |= take(x_change & x_used & OWN);
            // Along y, the cubes at `(px - i, py, pz - j)`.
            let y_change = (neg[r] ^ neg[r + 1]) & obs[r] & obs[r + 1];
            let c = ok[r] | ok[r - PAD];
            mask[8 + pz - 1] |= take(y_change & (c | (c << 1)) & OWN);
            // Along z, the cubes at `(px - i, py - j, pz)`.
            let z_change = (neg[r] ^ neg[r + PAD]) & obs[r] & obs[r + PAD];
            let c = ok[r] | ok[r - 1];
            mask[16 + pz - 1] |= take(z_change & (c | (c << 1)) & OWN);
        }
    }
    block.mask = mask;
    let mut rank = 0u32;
    for (word, bits) in block.mask.iter().enumerate() {
        block.rank[word] = rank as u16;
        rank += bits.count_ones();
    }
    // The vertices, in slot order.
    for (word, &word_bits) in mask.iter().enumerate() {
        let (axis, z) = (word / 8, word % 8);
        let step = STEPS[axis];
        let mut bits = word_bits;
        while bits != 0 {
            let b = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            let at = [b & 7, (b >> 3) & 7, z];
            let p0 = pad_index(at);
            let p1 = p0 + step;
            let (v0, v1) = (pad.tsdf[p0], pad.tsdf[p1]);
            let t = if v0 == v1 {
                0.5
            } else {
                (v0 / (v0 - v1)).clamp(0.0, 1.0)
            };
            let lower = [0, 1, 2].map(|i| origin[i] + at[i] as i32);
            let mut position = lower.map(|c| (c as f32 + 0.5) * voxel);
            position[axis] += t * voxel;
            let (ga, gb) = (gradient(pad, p0), gradient(pad, p1));
            let normal = normalize([0, 1, 2].map(|i| ga[i] + (gb[i] - ga[i]) * t));
            block.positions.push(position);
            block.normals.push(normal);
            if has_grey {
                let (ia, ib) = (decode_grey(pad.grey_raw[p0]), decode_grey(pad.grey_raw[p1]));
                let g = ia + (ib - ia) * t;
                block.grey.push(g.round().clamp(0.0, 255.0) as u8);
            }
        }
    }
    // The triangles of every cube with a sign change inside it.
    for pz in 1..=8 {
        for py in 1..=8 {
            let r = py + PAD * pz;
            let mut cubes = ok[r] & any[r] & !all[r] & OWN;
            while cubes != 0 {
                let px = cubes.trailing_zeros() as usize;
                cubes &= cubes - 1;
                emit_cube(pad, block, [px - 1, py - 1, pz - 1]);
            }
        }
    }
}

/// The triangles of the cube at block-local `at` (all its corners observed),
/// each corner naming the owner and slot of its edge.
fn emit_cube(pad: &Pad, block: &mut BlockMesh, at: [usize; 3]) {
    // Corner `c` at `(c & 1, c >> 1 & 1, c >> 2)`, as padded offsets.
    let offsets = [
        0,
        STEPS[0],
        STEPS[1],
        STEPS[0] + STEPS[1],
        STEPS[2],
        STEPS[0] + STEPS[2],
        STEPS[1] + STEPS[2],
        STEPS[0] + STEPS[1] + STEPS[2],
    ];
    let p0 = pad_index(at);
    let mut case = 0usize;
    for (corner, &offset) in offsets.iter().enumerate() {
        if pad.tsdf[p0 + offset] < 0.0 {
            case |= 1 << corner;
        }
    }
    let count = TABLE.len[case] as usize;
    for triangle in TABLE.edges[case][..count].chunks_exact(3) {
        let mut corners = [0u16; 3];
        for (corner, &edge) in corners.iter_mut().zip(triangle) {
            let edge = edge as usize;
            let a = EDGE_CORNERS[edge][0];
            let mut code = 0usize;
            let mut owned = [0usize; 3];
            for k in 0..3 {
                let c = at[k] + ((a >> k) & 1);
                code |= (c >> 3) << k;
                owned[k] = c & 7;
            }
            let lower = owned[0] + BLOCK_SIDE * owned[1] + 64 * owned[2];
            let slot = EDGE_AXIS[edge] * BLOCK_VOXELS + lower;
            *corner = ((code as u16) << SLOT_BITS) | slot as u16;
        }
        block.triangles.push(corners);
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

/// The surface voxels of a [`TsdfVolume`] as a point cloud (see
/// [`extract_surface_points`]), keeping each block's points between calls
/// like [`MeshExtractor`] does.
#[derive(Clone, Debug, Default)]
pub struct CloudExtractor {
    synced: Option<Synced>,
    blocks: Vec<PointCloud>,
    marks: Vec<bool>,
    list: Vec<u32>,
    pad: Pad,
    rebuilt: usize,
}

impl CloudExtractor {
    pub fn new() -> Self {
        Self::default()
    }

    /// Blocks rebuilt by the last call (every block after a full extraction).
    pub fn rebuilt_blocks(&self) -> usize {
        self.rebuilt
    }

    /// Replaces `cloud` with the volume's surface voxels, as
    /// [`extract_surface_points`] describes.
    pub fn extract(&mut self, volume: &TsdfVolume, config: &CloudConfig, cloud: &mut PointCloud) {
        let now = Synced {
            uid: volume.uid(),
            pass: volume.pass,
            min_weight: config.min_weight.max(f32::MIN_POSITIVE),
            has_grey: volume.config().store_grey,
        };
        #[allow(unused_variables)]
        let rebuild_all_plan = plan(
            volume,
            self.synced,
            now,
            self.blocks.len(),
            &mut self.marks,
            &mut self.list,
        );
        self.blocks
            .resize_with(volume.block_count(), PointCloud::default);
        self.rebuilt = self.list.len();
        let list = core::mem::take(&mut self.list);
        let voxel = volume.voxel_size();
        let coords = volume.block_coords();
        #[cfg(feature = "rayon")]
        let ran_par = if list.len() >= 16 && rayon::current_num_threads() > 1 {
            use rayon::prelude::*;
            let marks = &self.marks;
            let rebuild_all = rebuild_all_plan || marks.len() < self.blocks.len();
            let num_threads = rayon::current_num_threads();
            let chunk = (self.blocks.len() / (num_threads * 4)).clamp(16, 256);
            self.blocks.par_chunks_mut(chunk).enumerate().for_each_init(
                Pad::default,
                |pad, (chunk_idx, block_slice)| {
                    let base = chunk_idx * chunk;
                    for (off, out) in block_slice.iter_mut().enumerate() {
                        let block = base + off;
                        if !rebuild_all && !marks[block] {
                            continue;
                        }
                        out.clear();
                        pad.gather(volume, block, now.min_weight, now.has_grey);
                        let origin = coords[block].map(|c| c * BLOCK_SIDE as i32);
                        build_cloud_block(pad, out, origin, voxel, now.has_grey);
                    }
                },
            );
            true
        } else {
            false
        };
        #[cfg(not(feature = "rayon"))]
        let ran_par = false;
        if !ran_par {
            for &block in &list {
                let block = block as usize;
                let out = &mut self.blocks[block];
                out.clear();
                self.pad.gather(volume, block, now.min_weight, now.has_grey);
                let origin = coords[block].map(|c| c * BLOCK_SIDE as i32);
                build_cloud_block(&self.pad, out, origin, voxel, now.has_grey);
            }
        }
        self.list = list;
        self.synced = Some(now);
        cloud.clear();
        let total_pts: usize = self.blocks.iter().map(|b| b.positions.len()).sum();
        cloud
            .positions
            .reserve(total_pts.saturating_sub(cloud.positions.capacity()));
        cloud
            .normals
            .reserve(total_pts.saturating_sub(cloud.normals.capacity()));
        if now.has_grey {
            cloud
                .grey
                .reserve(total_pts.saturating_sub(cloud.grey.capacity()));
        }
        for block in &self.blocks {
            if block.positions.is_empty() {
                continue;
            }
            cloud.positions.extend_from_slice(&block.positions);
            cloud.normals.extend_from_slice(&block.normals);
            if now.has_grey {
                cloud.grey.extend_from_slice(&block.grey);
            }
        }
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
    // One block at a time into `cloud` itself, so a call allocates nothing
    // once `cloud` has the capacity.
    let min_weight = config.min_weight.max(f32::MIN_POSITIVE);
    let has_grey = volume.config().store_grey;
    let voxel = volume.voxel_size();
    let mut pad = Pad::default();
    cloud.clear();
    for (block, &coord) in volume.block_coords().iter().enumerate() {
        pad.gather(volume, block, min_weight, has_grey);
        let origin = coord.map(|c| c * BLOCK_SIDE as i32);
        build_cloud_block(&pad, cloud, origin, voxel, has_grey);
    }
}

/// Rebuilds one block's surface points from its padded neighbourhood. Only
/// voxels with an observed face neighbour of the other sign can yield a
/// point; the row masks find them, in the old (local) order.
fn build_cloud_block(
    pad: &Pad,
    out: &mut PointCloud,
    origin: [i32; 3],
    voxel: f32,
    has_grey: bool,
) {
    let (obs, neg) = (&pad.obs, &pad.neg);
    let pad_rows = PAD;
    for pz in 1..=8 {
        for py in 1..=8 {
            let r = py + pad_rows * pz;
            // Sign changes between a voxel (bit `px`) and its +x neighbour
            // (bit `px + 1`), and then likewise for +y, -y, +z and -z.
            let x = (neg[r] ^ (neg[r] >> 1)) & obs[r] & (obs[r] >> 1);
            let y_up = (neg[r] ^ neg[r + 1]) & obs[r] & obs[r + 1];
            let y_down = (neg[r - 1] ^ neg[r]) & obs[r - 1] & obs[r];
            let z_up = (neg[r] ^ neg[r + pad_rows]) & obs[r] & obs[r + pad_rows];
            let z_down = (neg[r - pad_rows] ^ neg[r]) & obs[r - pad_rows] & obs[r];
            let mut candidates = (x | (x << 1) | y_up | y_down | z_up | z_down) & obs[r] & OWN;
            while candidates != 0 {
                let px = candidates.trailing_zeros() as usize;
                candidates &= candidates - 1;
                cloud_point(pad, out, origin, voxel, has_grey, [px - 1, py - 1, pz - 1]);
            }
        }
    }
}

/// The surface point of the observed voxel at block-local `at`, if it has one.
fn cloud_point(
    pad: &Pad,
    out: &mut PointCloud,
    origin: [i32; 3],
    voxel: f32,
    has_grey: bool,
    at: [usize; 3],
) {
    let p = pad_index(at);
    let value = pad.tsdf[p];
    // The opposite-signed neighbours no nearer zero; for each axis, the
    // fraction of the way to the nearest such neighbour where the TSDF
    // crosses zero.
    let mut crossings = [None::<f32>; 3];
    for axis in 0..3 {
        for q in [p - STEPS[axis], p + STEPS[axis]] {
            let other = pad.tsdf[q];
            if other.is_nan() {
                continue;
            }
            // Ties go to the negative side.
            let nearer = value.abs() < other.abs() || (value.abs() == other.abs() && value < 0.0);
            if (value < 0.0) != (other < 0.0) && nearer {
                let t = value / (value - other);
                crossings[axis] = Some(crossings[axis].map_or(t, |c: f32| c.min(t)));
            }
        }
    }
    if crossings.iter().all(Option::is_none) {
        return;
    }
    let normal = normalize(gradient(pad, p));
    if normal == [0.0; 3] {
        return;
    }
    // Distance to the zero level along the normal, from the crossing on the
    // axis the normal is closest to: for a planar surface, the crossing at
    // `t` voxels along axis `a` is `t |n_a|` voxels away.
    let (axis, t) = (0..3)
        .filter_map(|a| crossings[a].map(|t| (a, t)))
        .max_by(|x, y| normal[x.0].abs().total_cmp(&normal[y.0].abs()))
        .unwrap_or((0, 0.0));
    let distance = t * normal[axis].abs() * voxel * if value < 0.0 { -1.0 } else { 1.0 };
    let global = [0, 1, 2].map(|i| origin[i] + at[i] as i32);
    let centre = global.map(|c| (c as f32 + 0.5) * voxel);
    out.positions.push([
        centre[0] - normal[0] * distance,
        centre[1] - normal[1] * distance,
        centre[2] - normal[2] * distance,
    ]);
    out.normals.push(normal);
    if has_grey {
        out.grey
            .push(decode_grey(pad.grey_raw[p]).round().clamp(0.0, 255.0) as u8);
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
