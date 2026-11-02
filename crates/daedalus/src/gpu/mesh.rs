//! `reconstruction.marching_cubes` on the GPU:
//! [`eidos_reconstruction::MeshExtractor::extract`] of a whole volume, one
//! workgroup per block (see `shaders/mesh.wgsl`).
//!
//! The volume goes up whole at each extraction: its voxel words (the
//! [`TsdfVolume::block_words`] layout), an open-addressing table of its
//! block coordinates (the shader links each block's neighbours from it) and
//! the coordinates. One submission classifies the blocks' edges and cubes
//! and scans the blocks' bases; with the totals read back, a second emits
//! the vertices and triangles in the CPU's order, block after block. The
//! topology (which edges carry a vertex, the triangles' indices) is the
//! CPU's exactly; the vertex positions, normals and grey are the CPU's f32
//! formulas, within a GPU's division and square root rounding.

use eidos_reconstruction::{
    BLOCK_VOXELS, ExtractionConfig, TriangleMesh, TsdfVolume, marching_cubes_table,
};

use super::GpuDevice;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32, f32_bytes};
use super::raycast::block_hash;

const SOURCE: &str = include_str!("shaders/mesh.wgsl");

const PARAMS_LEN: usize = 32;

const WORDS: usize = 0;
const HASH: usize = 1;
const BLOCKS: usize = 2;
const TABLE: usize = 3;
const MASKS: usize = 4;
const BASES: usize = 5;
const VERTICES: usize = 6;
const TRIANGLES: usize = 7;

const LINK: usize = 0;
const CLASSIFY: usize = 1;
const SCAN: usize = 2;
const EMIT: usize = 3;

/// Words per block in the blocks slot: 27 neighbours, then the coordinates.
const BLOCK_WORDS: usize = 30;
/// Words per block in the masks slot: 48 edge mask words, then their ranks.
const MASK_WORDS: usize = 96;

/// The lowest weight code a voxel needs to count as observed under
/// `min_weight` (the CPU's `f32(code) / weight_scale >= min_weight`, which
/// grows with the code), or 65536 when none does.
fn min_weight_code(weight_scale: f32, min_weight: f32) -> u32 {
    let (mut lo, mut hi) = (1u32, 65536u32);
    while lo < hi {
        let mid = (lo + hi) / 2;
        if mid as f32 / weight_scale >= min_weight {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    lo
}

/// The case table as the shader reads it: per case its length and its 36
/// edges packed four to a word, then per edge its lower corner and axis.
fn table_bytes() -> Vec<u8> {
    let (edges, lengths, corners) = marching_cubes_table();
    let mut words = Vec::with_capacity(256 * 10 + 12);
    for (case, entries) in edges.iter().enumerate() {
        words.push(u32::from(lengths[case]));
        for four in entries.as_chunks::<4>().0 {
            words.push(u32::from_le_bytes(*four));
        }
    }
    for (corner, axis) in corners {
        words.push(corner as u32 | (axis as u32) << 8);
    }
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// Marching cubes on the GPU, with its buffers kept across calls. Every
/// call extracts the whole volume (the CPU extractor's cache of unchanged
/// blocks has no GPU form here).
pub struct GpuMeshExtractor {
    kernel: ComputeKernel,
    words: Vec<u32>,
    block: Vec<u32>,
}

impl GpuMeshExtractor {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        let mut kernel = ComputeKernel::new(
            gpu,
            "eidos.reconstruction.marching_cubes",
            SOURCE,
            &[
                ("link", &[HASH, BLOCKS]),
                ("classify", &[WORDS, BLOCKS, TABLE, MASKS, BASES]),
                ("scan", &[BASES]),
                (
                    "emit",
                    &[WORDS, BLOCKS, TABLE, MASKS, BASES, VERTICES, TRIANGLES],
                ),
            ],
            PARAMS_LEN as u64,
            8,
        )?;
        kernel.write(gpu, TABLE, &table_bytes())?;
        Ok(Self {
            kernel,
            words: Vec::new(),
            block: vec![0; 2 * BLOCK_VOXELS],
        })
    }

    /// As [`eidos_reconstruction::MeshExtractor::extract`] on a new
    /// extractor: replaces `mesh` with the zero level set of `volume`.
    /// Blocks on the readbacks.
    pub fn extract(
        &mut self,
        gpu: &GpuDevice,
        volume: &TsdfVolume,
        config: &ExtractionConfig,
        mesh: &mut TriangleMesh,
    ) -> Result<(), String> {
        mesh.clear();
        let blocks = volume.block_count();
        if blocks == 0 {
            return Ok(());
        }
        self.words.clear();
        self.words.reserve(blocks * 2 * BLOCK_VOXELS);
        for b in 0..blocks {
            volume.block_words(b, &mut self.block);
            self.words.extend_from_slice(&self.block);
        }
        let words: Vec<u8> = self.words.iter().flat_map(|w| w.to_le_bytes()).collect();
        self.kernel.write(gpu, WORDS, &words)?;
        let (hash, mask) = block_hash(volume.block_coords());
        self.kernel.write(gpu, HASH, &hash)?;
        let mut coords = vec![0u8; blocks * BLOCK_WORDS * 4];
        for (b, c) in volume.block_coords().iter().enumerate() {
            for (k, v) in c.iter().enumerate() {
                let at = (b * BLOCK_WORDS + 27 + k) * 4;
                coords[at..at + 4].copy_from_slice(&v.to_le_bytes());
            }
        }
        self.kernel.write(gpu, BLOCKS, &coords)?;
        self.kernel
            .reserve(gpu, MASKS, (blocks * MASK_WORDS * 4) as u64)?;
        self.kernel
            .reserve(gpu, BASES, ((2 + 2 * blocks) * 4) as u64)?;

        let codec = volume.codec();
        let has_grey = codec.store_grey;
        let min_weight = config.min_weight.max(f32::MIN_POSITIVE);
        let mut params = Vec::with_capacity(PARAMS_LEN);
        for v in [
            blocks as u32,
            min_weight_code(codec.weight_scale, min_weight),
            u32::from(has_grey),
            mask,
        ] {
            params.extend_from_slice(&v.to_le_bytes());
        }
        params.extend_from_slice(&f32_bytes(&[
            volume.voxel_size(),
            codec.tsdf_scale,
            codec.grey_scale,
            0.0,
        ]));
        let groups = blocks as u32;
        let read = self.kernel.run(
            gpu,
            &params,
            &[
                Dispatch {
                    entry: LINK,
                    groups: (blocks * 27).div_ceil(64) as u32,
                },
                Dispatch {
                    entry: CLASSIFY,
                    groups,
                },
                Dispatch {
                    entry: SCAN,
                    groups: 1,
                },
            ],
            &[(BASES, 8)],
        )?;
        let mut totals = bytes_u32(&read[0]);
        let vertices = totals.next().unwrap_or(0) as usize;
        let triangles = totals.next().unwrap_or(0) as usize;
        if vertices == 0 || triangles == 0 {
            // A vertex always has a triangle on it and the reverse.
            return Ok(());
        }
        self.kernel.reserve(gpu, VERTICES, (vertices * 32) as u64)?;
        self.kernel
            .reserve(gpu, TRIANGLES, (triangles * 12) as u64)?;
        let read = self.kernel.run(
            gpu,
            &params,
            &[Dispatch {
                entry: EMIT,
                groups,
            }],
            &[(VERTICES, vertices * 32), (TRIANGLES, triangles * 12)],
        )?;
        let floats: Vec<f32> = bytes_u32(&read[0]).map(f32::from_bits).collect();
        mesh.positions.reserve(vertices);
        mesh.normals.reserve(vertices);
        for v in floats.as_chunks::<8>().0 {
            mesh.positions.push([v[0], v[1], v[2]]);
            mesh.normals.push([v[4], v[5], v[6]]);
            if has_grey {
                mesh.grey.push(v[3] as u8);
            }
        }
        let ids: Vec<u32> = bytes_u32(&read[1]).collect();
        mesh.triangles.extend_from_slice(ids.as_chunks::<3>().0);
        Ok(())
    }
}
