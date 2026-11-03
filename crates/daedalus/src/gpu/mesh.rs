//! `reconstruction.marching_cubes` on the GPU:
//! [`eidos_reconstruction::MeshExtractor::extract`], one workgroup per
//! block (see `shaders/mesh.wgsl`), keeping each block's mesh between calls
//! as the CPU extractor does.
//!
//! The device keeps the volume's voxel words (the
//! [`TsdfVolume::block_words`] layout), the blocks' neighbour links, edge
//! masks and counts, and each block's cached vertices and triangle corners.
//! Each call plans with [`ExtractionSync`] (the CPU extractors' dirty
//! tracking): only the blocks integration changed since go up, and only
//! their ring of neighbours is classified and rebuilt; new blocks relink
//! every block. One submission classifies the listed blocks, whose counts
//! are read back to place their meshes in the caches; a second builds them,
//! scans the bases and assembles the flat mesh from every block's cache in
//! the CPU's order. The topology (which edges carry a vertex, the
//! triangles' indices) is the CPU's exactly; the vertex positions, normals
//! and grey are the CPU's f32 formulas, within a GPU's division and square
//! root rounding.

use eidos_reconstruction::{
    BLOCK_VOXELS, ExtractionConfig, ExtractionSync, TriangleMesh, TsdfVolume, marching_cubes_table,
};

use super::GpuDevice;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32, f32_bytes};
use super::raycast::block_hash;

const SOURCE: &str = concat!(
    include_str!("shaders/exact.wgsl"),
    include_str!("shaders/mesh.wgsl")
);

const PARAMS_LEN: usize = 48;

const WORDS: usize = 0;
const HASH: usize = 1;
const BLOCKS: usize = 2;
const TABLE: usize = 3;
const MASKS: usize = 4;
const COUNTS: usize = 5;
const BASES: usize = 6;
const LIST: usize = 7;
const ARENA: usize = 8;
const CACHE_VERTICES: usize = 9;
const CACHE_CORNERS: usize = 10;
const VERTICES: usize = 11;
const TRIANGLES: usize = 12;
const STAGE: usize = 13;

const LINK: usize = 0;
const CLASSIFY: usize = 1;
const SCAN: usize = 2;
const BUILD: usize = 3;
const ASSEMBLE: usize = 4;

/// Bytes of a block's voxel words.
const BLOCK_BYTES: usize = 2 * BLOCK_VOXELS * 4;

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

/// Where a block's mesh sits in the caches: vertex offset and capacity,
/// triangle offset and capacity.
#[derive(Clone, Copy, Default)]
struct Place {
    vertex: u32,
    vertex_room: u32,
    triangle: u32,
    triangle_room: u32,
}

/// Marching cubes on the GPU, with the volume and the block meshes kept on
/// the device across calls. Use one extractor per volume, as the CPU's.
pub struct GpuMeshExtractor {
    kernel: ComputeKernel,
    sync: ExtractionSync,
    block: Vec<u32>,
    staged: Vec<u8>,
    changed: Vec<u32>,
    rebuild: Vec<u32>,
    /// The blocks the device holds words, links and meshes of.
    cached: usize,
    /// Per block its vertex and triangle counts, as the device has them.
    counts: Vec<[u32; 2]>,
    places: Vec<Place>,
    /// The ends of the used caches (vertices, triangles).
    tops: [usize; 2],
    rebuilt: usize,
}

fn le_bytes(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// Room for `n` with some to spare, so a block that grows a little keeps
/// its place.
fn room(n: u32) -> u32 {
    n + n / 4 + 8
}

impl GpuMeshExtractor {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        let mut kernel = ComputeKernel::new(
            gpu,
            "eidos.reconstruction.marching_cubes",
            SOURCE,
            &[
                ("link", &[HASH, BLOCKS]),
                ("classify", &[WORDS, BLOCKS, TABLE, MASKS, COUNTS, LIST]),
                ("scan", &[COUNTS, BASES]),
                (
                    "build",
                    &[
                        WORDS,
                        BLOCKS,
                        TABLE,
                        MASKS,
                        LIST,
                        ARENA,
                        CACHE_VERTICES,
                        CACHE_CORNERS,
                    ],
                ),
                (
                    "assemble",
                    &[
                        BLOCKS,
                        MASKS,
                        BASES,
                        ARENA,
                        CACHE_VERTICES,
                        CACHE_CORNERS,
                        VERTICES,
                        TRIANGLES,
                    ],
                ),
            ],
            PARAMS_LEN as u64,
            14,
        )?;
        kernel.write(gpu, TABLE, &table_bytes())?;
        Ok(Self {
            kernel,
            sync: ExtractionSync::new(),
            block: vec![0; 2 * BLOCK_VOXELS],
            staged: Vec::new(),
            changed: Vec::new(),
            rebuild: Vec::new(),
            cached: 0,
            counts: Vec::new(),
            places: Vec::new(),
            tops: [0, 0],
            rebuilt: 0,
        })
    }

    /// Blocks rebuilt by the last call (every block after a full
    /// extraction), as [`MeshExtractor::rebuilt_blocks`](eidos_reconstruction::MeshExtractor::rebuilt_blocks).
    pub fn rebuilt_blocks(&self) -> usize {
        self.rebuilt
    }

    /// As [`eidos_reconstruction::MeshExtractor::extract`]: replaces `mesh`
    /// with the zero level set of `volume`, rebuilding only the blocks
    /// changed since the last call (and their neighbours). Blocks on the
    /// readbacks.
    pub fn extract(
        &mut self,
        gpu: &GpuDevice,
        volume: &TsdfVolume,
        config: &ExtractionConfig,
        mesh: &mut TriangleMesh,
    ) -> Result<(), String> {
        mesh.clear();
        let result = self.run(gpu, volume, config, mesh);
        if result.is_err() {
            // The device's state is unknown: start over next time.
            self.sync.reset();
            self.cached = 0;
            mesh.clear();
        }
        result
    }

    fn params(
        &self,
        volume: &TsdfVolume,
        config: &ExtractionConfig,
        mask: u32,
        listed: usize,
    ) -> Vec<u8> {
        let codec = volume.codec();
        let min_weight = config.min_weight.max(f32::MIN_POSITIVE);
        let mut params = le_bytes(&[
            volume.block_count() as u32,
            min_weight_code(codec.weight_scale, min_weight),
            u32::from(codec.store_grey),
            mask,
        ]);
        params.extend_from_slice(&f32_bytes(&[
            volume.voxel_size(),
            codec.tsdf_scale,
            codec.grey_scale,
            0.0,
        ]));
        params.extend(le_bytes(&[listed as u32, 0, 0, 0]));
        params
    }

    fn run(
        &mut self,
        gpu: &GpuDevice,
        volume: &TsdfVolume,
        config: &ExtractionConfig,
        mesh: &mut TriangleMesh,
    ) -> Result<(), String> {
        let blocks = volume.block_count();
        let full = self.sync.plan(
            volume,
            config.min_weight,
            self.cached,
            &mut self.changed,
            &mut self.rebuild,
        );
        self.rebuilt = self.rebuild.len();
        if blocks == 0 {
            self.cached = 0;
            self.sync.synced(volume, config.min_weight);
            return Ok(());
        }
        if full {
            self.places.clear();
            self.tops = [0, 0];
        }
        self.places.resize(blocks, Place::default());
        self.counts.resize(blocks, [0, 0]);

        // The changed blocks' voxel words, a run of consecutive blocks a
        // write.
        self.kernel
            .grow(gpu, WORDS, (blocks * BLOCK_BYTES) as u64)?;
        let mut i = 0;
        while i < self.changed.len() {
            let first = self.changed[i] as usize;
            let mut end = i + 1;
            while end < self.changed.len() && self.changed[end] as usize == first + (end - i) {
                end += 1;
            }
            self.staged.clear();
            for &b in &self.changed[i..end] {
                volume.block_words(b as usize, &mut self.block);
                self.staged
                    .extend(self.block.iter().flat_map(|w| w.to_le_bytes()));
            }
            self.kernel
                .write_at(gpu, WORDS, (first * BLOCK_BYTES) as u64, &self.staged)?;
            i = end;
        }
        // New blocks (or none known) relink every block.
        let relink = full || blocks != self.cached;
        let mut mask = 0;
        if relink {
            let hash;
            (hash, mask) = block_hash(volume.block_coords());
            self.kernel.write(gpu, HASH, &hash)?;
            let mut coords = vec![0u8; blocks * BLOCK_WORDS * 4];
            for (b, c) in volume.block_coords().iter().enumerate() {
                for (k, v) in c.iter().enumerate() {
                    let at = (b * BLOCK_WORDS + 27 + k) * 4;
                    coords[at..at + 4].copy_from_slice(&v.to_le_bytes());
                }
            }
            self.kernel.write(gpu, BLOCKS, &coords)?;
        }
        self.kernel
            .grow(gpu, MASKS, (blocks * MASK_WORDS * 4) as u64)?;
        self.kernel.grow(gpu, COUNTS, (blocks * 8) as u64)?;
        self.kernel
            .reserve(gpu, BASES, ((2 + 2 * blocks) * 4) as u64)?;

        // Classify the listed blocks and read their counts.
        let mut dispatches = Vec::new();
        let mut blocks_params = Vec::new();
        if relink {
            dispatches.push(Dispatch {
                entry: LINK,
                groups: (blocks * 27).div_ceil(64) as u32,
            });
            blocks_params.push(self.params(volume, config, mask, 0));
        }
        if !self.rebuild.is_empty() {
            self.kernel.write(gpu, LIST, &le_bytes(&self.rebuild))?;
            dispatches.push(Dispatch {
                entry: CLASSIFY,
                groups: self.rebuild.len() as u32,
            });
            blocks_params.push(self.params(volume, config, mask, self.rebuild.len()));
        }
        if !dispatches.is_empty() {
            let read = self.kernel.run_blocks(
                gpu,
                STAGE,
                &blocks_params,
                &dispatches,
                &[(COUNTS, blocks * 8)],
            )?;
            for (count, pair) in self
                .counts
                .iter_mut()
                .zip(bytes_u32(&read[0]).collect::<Vec<_>>().as_chunks::<2>().0)
            {
                *count = *pair;
            }
        }
        self.cached = blocks;

        // Place the listed blocks' meshes: in place when they fit, else at
        // the caches' ends; when the caches are mostly gaps, every block
        // is placed afresh and rebuilt.
        let mut build = core::mem::take(&mut self.rebuild);
        for &b in &build {
            let [v, t] = self.counts[b as usize];
            let place = &mut self.places[b as usize];
            if v > place.vertex_room {
                place.vertex = self.tops[0] as u32;
                place.vertex_room = room(v);
                self.tops[0] += place.vertex_room as usize;
            }
            if t > place.triangle_room {
                place.triangle = self.tops[1] as u32;
                place.triangle_room = room(t);
                self.tops[1] += place.triangle_room as usize;
            }
        }
        let live = self.places.iter().fold([0usize; 2], |[v, t], p| {
            [v + p.vertex_room as usize, t + p.triangle_room as usize]
        });
        if self.tops[0] > 2 * live[0] + 4096 || self.tops[1] > 2 * live[1] + 4096 {
            self.tops = [0, 0];
            for (place, &[v, t]) in self.places.iter_mut().zip(&self.counts) {
                *place = Place {
                    vertex: self.tops[0] as u32,
                    vertex_room: room(v),
                    triangle: self.tops[1] as u32,
                    triangle_room: room(t),
                };
                self.tops[0] += place.vertex_room as usize;
                self.tops[1] += place.triangle_room as usize;
            }
            build.clear();
            build.extend(0..blocks as u32);
            self.kernel.write(gpu, LIST, &le_bytes(&build))?;
        }
        self.rebuild = build;
        self.sync.synced(volume, config.min_weight);

        let (vertices, triangles) = self.counts.iter().fold((0usize, 0usize), |(v, t), c| {
            (v + c[0] as usize, t + c[1] as usize)
        });
        self.kernel
            .grow(gpu, CACHE_VERTICES, (self.tops[0] * 32) as u64)?;
        self.kernel
            .grow(gpu, CACHE_CORNERS, (self.tops[1] * 12) as u64)?;
        let arena: Vec<u32> = self
            .places
            .iter()
            .flat_map(|p| [p.vertex, p.triangle])
            .collect();
        self.kernel.write(gpu, ARENA, &le_bytes(&arena))?;
        let mut dispatches = Vec::new();
        let mut blocks_params = Vec::new();
        if !self.rebuild.is_empty() {
            dispatches.push(Dispatch {
                entry: BUILD,
                groups: self.rebuild.len() as u32,
            });
            blocks_params.push(self.params(volume, config, mask, self.rebuild.len()));
        }
        if vertices == 0 || triangles == 0 {
            // A vertex always has a triangle on it and the reverse; the
            // listed blocks are still built for the next call.
            if !dispatches.is_empty() {
                self.kernel
                    .run_blocks(gpu, STAGE, &blocks_params, &dispatches, &[])?;
            }
            return Ok(());
        }
        self.kernel.reserve(gpu, VERTICES, (vertices * 32) as u64)?;
        self.kernel
            .reserve(gpu, TRIANGLES, (triangles * 12) as u64)?;
        dispatches.push(Dispatch {
            entry: SCAN,
            groups: 1,
        });
        blocks_params.push(self.params(volume, config, mask, 0));
        dispatches.push(Dispatch {
            entry: ASSEMBLE,
            groups: blocks as u32,
        });
        blocks_params.push(self.params(volume, config, mask, 0));
        let read = self.kernel.run_blocks(
            gpu,
            STAGE,
            &blocks_params,
            &dispatches,
            &[(VERTICES, vertices * 32), (TRIANGLES, triangles * 12)],
        )?;
        let has_grey = volume.codec().store_grey;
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
