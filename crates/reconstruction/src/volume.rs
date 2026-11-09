//! The TSDF volume: sparse 8x8x8 voxel blocks in a hash table.

#[allow(unused_imports)]
use eidos_core::prelude::*;

use eidos_core::sync::{AtomicU32, Ordering};

use crate::paged::Paged;

use eidos_calibration::Se3Transform;

use crate::depth::{ReconstructionError, ReconstructionResult};
use crate::hash::{COORD_LIMIT, KeyMap, pack};

/// The neighbour-table entry of a block with no block there.
pub(crate) const NO_BLOCK: u32 = u32::MAX;

/// A fresh identity for a volume (or for a volume's contents after
/// [`TsdfVolume::clear`]), so an extractor's cache can tell volumes apart.
fn next_uid() -> u32 {
    static NEXT: AtomicU32 = AtomicU32::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// Offset `(dx, dy, dz)` in `-1..=1` of neighbour slot `slot` (its index
/// in a block's 27-entry neighbour table, centre at 13).
#[inline]
pub(crate) fn slot_offset(slot: usize) -> [i32; 3] {
    [
        (slot % 3) as i32 - 1,
        ((slot / 3) % 3) as i32 - 1,
        (slot / 9) as i32 - 1,
    ]
}

/// The neighbour-table slot of block offset `offset` in `-1..=1`.
#[inline]
pub(crate) fn neighbour_slot(offset: [i32; 3]) -> usize {
    (offset[0] + 1 + 3 * (offset[1] + 1) + 9 * (offset[2] + 1)) as usize
}

/// Voxels along each side of a block.
pub const BLOCK_SIDE: usize = 8;
/// Voxels in a block.
pub const BLOCK_VOXELS: usize = BLOCK_SIDE * BLOCK_SIDE * BLOCK_SIDE;
/// Block coordinates a volume holds: `-BLOCK_COORD_LIMIT..BLOCK_COORD_LIMIT`
/// on every axis (65,536 blocks of 8 voxels each way from the origin;
/// about 15.7 km at 3 cm voxels). Surface outside is not integrated.
pub const BLOCK_COORD_LIMIT: i32 = COORD_LIMIT / BLOCK_SIDE as i32;

/// The volume's fixed parameters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TsdfConfig {
    /// Voxel edge length in metres (e.g. 0.02-0.05).
    pub voxel_size: f32,
    /// Truncation distance in metres: signed distances are clamped to
    /// `[-truncation, truncation]` and stored divided by it. At least one
    /// voxel; three to four voxels is typical.
    pub truncation: f32,
    /// Cap on a voxel's accumulated weight. A lower cap lets the volume
    /// follow a changing scene faster (the newest observation always gets
    /// at least `1 / max_weight` of the average).
    pub max_weight: f32,
    /// Keep a running average of the grey value per voxel.
    pub store_grey: bool,
    /// Most blocks the volume allocates (0: no limit). Integration skips
    /// new surface once it is reached and reports the blocks it dropped.
    pub max_blocks: usize,
}

impl TsdfConfig {
    /// `voxel_size` voxels, a truncation of four voxels, weights capped at
    /// 64, grey on, no block limit.
    pub fn with_voxel_size(voxel_size: f32) -> Self {
        Self {
            voxel_size,
            truncation: 4.0 * voxel_size,
            max_weight: 64.0,
            store_grey: true,
            max_blocks: 0,
        }
    }

    pub(crate) fn validate(&self) -> ReconstructionResult<()> {
        if !(self.voxel_size.is_finite() && self.voxel_size > 0.0) {
            return Err(ReconstructionError::InvalidConfig(
                "voxel_size must be positive",
            ));
        }
        if !(self.truncation.is_finite() && self.truncation >= self.voxel_size) {
            return Err(ReconstructionError::InvalidConfig(
                "truncation must be at least one voxel",
            ));
        }
        if !(self.max_weight.is_finite() && self.max_weight > 0.0) {
            return Err(ReconstructionError::InvalidConfig(
                "max_weight must be positive",
            ));
        }
        if self.max_weight > 255.0 {
            return Err(ReconstructionError::InvalidConfig(
                "max_weight must be at most 255 (the grey weight is 16-bit)",
            ));
        }
        Ok(())
    }
}

impl Default for TsdfConfig {
    /// 3 cm voxels (see [`TsdfConfig::with_voxel_size`]).
    fn default() -> Self {
        Self::with_voxel_size(0.03)
    }
}

/// One voxel's state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voxel {
    /// Signed distance over the truncation distance, in `[-1, 1]`:
    /// positive in front of the surface, negative behind it.
    pub tsdf: f32,
    /// Accumulated observation weight (0: never observed).
    pub weight: f32,
    /// Average grey value (0-255; 0 when grey is off or never observed).
    pub grey: f32,
    /// Accumulated weight of the grey average.
    pub grey_weight: f32,
}

/// A truncated signed distance function over sparse voxel blocks, owned by
/// the caller.
///
/// Voxel `(i, j, k)` (global integer coordinates) has its centre at
/// `((i + 0.5) s, (j + 0.5) s, (k + 0.5) s)` in the reference frame, with
/// `s` the voxel size; block `(bx, by, bz)` holds voxels `8 bx..8 bx + 8`
/// on each axis. Blocks are allocated as surfaces are observed and kept
/// until [`TsdfVolume::clear`]. The voxel data is stored one array per
/// quantity (structure of arrays), block after block.
#[derive(Debug)]
pub struct TsdfVolume {
    /// Identity for extraction caches; new on clone and on `clear`.
    uid: u32,
    config: TsdfConfig,
    map: KeyMap,
    coords: Vec<[i32; 3]>,
    /// Per block, the index of the block at each offset in `-1..=1`
    /// (slot [`neighbour_slot`]; the centre is the block itself), or
    /// [`NO_BLOCK`]. Kept as blocks are allocated, so extraction reads
    /// neighbours without a hash lookup.
    pub(crate) neighbours: Vec<[u32; 27]>,
    /// Signed distance per voxel, `TSDF_SCALE` times the stored value in
    /// `[-1, 1]` (see [`encode_tsdf`]).
    pub(crate) tsdf: Paged<i16>,
    /// Accumulated weight in `weight_scale` steps per unit (see
    /// [`TsdfVolume::weight_of`]): `0..=max_weight` spans the whole `u16`.
    pub(crate) weight: Paged<u16>,
    /// Steps per unit of weight: `WEIGHT_CODE_MAX / max_weight`.
    weight_scale: f32,
    /// Running grey average per voxel, in `1 / GREY_SCALE` steps of 0-255.
    /// A `u8` would stop moving once a new view's share of the average is
    /// under half a level.
    pub(crate) grey: Paged<u16>,
    /// Accumulated weight of the grey average, in `1 / GREY_WEIGHT_SCALE`.
    pub(crate) grey_weight: Paged<u16>,
    /// The integration pass that last listed each block: a block whose
    /// stamp is above an extraction's pass has changed since it.
    pub(crate) stamp: Vec<u32>,
    pub(crate) pass: u32,
    /// The voxels are kept elsewhere ([`TsdfVolume::set_voxels_elsewhere`]).
    voxels_elsewhere: bool,
    /// The smallest and largest block coordinates allocated.
    bounds: Option<([i32; 3], [i32; 3])>,
}

impl Clone for TsdfVolume {
    fn clone(&self) -> Self {
        Self {
            uid: next_uid(),
            config: self.config,
            map: self.map.clone(),
            coords: self.coords.clone(),
            neighbours: self.neighbours.clone(),
            tsdf: self.tsdf.clone(),
            weight: self.weight.clone(),
            weight_scale: self.weight_scale,
            grey: self.grey.clone(),
            grey_weight: self.grey_weight.clone(),
            stamp: self.stamp.clone(),
            pass: self.pass,
            bounds: self.bounds,
            voxels_elsewhere: self.voxels_elsewhere,
        }
    }
}

impl TsdfVolume {
    pub fn new(config: TsdfConfig) -> ReconstructionResult<Self> {
        config.validate()?;
        Ok(Self {
            uid: next_uid(),
            weight_scale: WEIGHT_CODE_MAX / config.max_weight,
            config,
            map: KeyMap::default(),
            coords: Vec::new(),
            neighbours: Vec::new(),
            tsdf: Paged::new(TSDF_UNOBSERVED),
            weight: Paged::new(0),
            grey: Paged::new(0),
            grey_weight: Paged::new(0),
            stamp: Vec::new(),
            pass: 0,
            bounds: None,
            voxels_elsewhere: false,
        })
    }

    pub fn config(&self) -> &TsdfConfig {
        &self.config
    }

    pub fn voxel_size(&self) -> f32 {
        self.config.voxel_size
    }

    /// Edge length of a block in metres.
    pub fn block_size(&self) -> f32 {
        self.config.voxel_size * BLOCK_SIDE as f32
    }

    pub fn block_count(&self) -> usize {
        self.coords.len()
    }

    /// Block coordinates of every allocated block, in allocation order.
    pub fn block_coords(&self) -> &[[i32; 3]] {
        &self.coords
    }

    /// Heap bytes the volume holds (capacity, not length).
    pub fn memory_bytes(&self) -> usize {
        self.map.capacity_bytes()
            + self.coords.capacity() * 12
            + self.neighbours.capacity() * 108
            + self.tsdf.capacity_bytes()
            + self.weight.capacity_bytes()
            + self.grey.capacity_bytes()
            + self.grey_weight.capacity_bytes()
            + self.stamp.capacity() * 4
    }

    /// Drops every block and keeps the memory for reuse.
    pub fn clear(&mut self) {
        self.uid = next_uid();
        self.map.clear();
        self.coords.clear();
        self.neighbours.clear();
        self.tsdf.clear();
        self.weight.clear();
        self.grey.clear();
        self.grey_weight.clear();
        self.stamp.clear();
        self.bounds = None;
    }

    /// Drops every block and gives the memory back (for a volume that is
    /// done with, once its surface is extracted).
    pub fn release(&mut self) {
        self.clear();
        self.map = KeyMap::default();
        self.coords = Vec::new();
        self.neighbours = Vec::new();
        let lazy = self.voxels_elsewhere;
        self.tsdf = Paged::new(TSDF_UNOBSERVED);
        self.weight = Paged::new(0);
        self.grey = Paged::new(0);
        self.grey_weight = Paged::new(0);
        self.stamp = Vec::new();
        self.set_voxels_elsewhere(lazy);
    }

    /// Room for `blocks` blocks in the block tables, so allocating one never
    /// rehashes or moves them (a volume that must not stall: a doubling of
    /// tens of thousands of blocks is milliseconds on an A76). Voxel pages
    /// are not made.
    pub fn reserve_blocks(&mut self, blocks: usize) {
        self.map.reserve(blocks);
        let more = blocks.saturating_sub(self.coords.len());
        self.coords.reserve(more);
        self.neighbours.reserve(more);
        self.stamp.reserve(more);
        self.tsdf.reserve_blocks(blocks);
        self.weight.reserve_blocks(blocks);
        self.grey.reserve_blocks(blocks);
        self.grey_weight.reserve_blocks(blocks);
    }

    /// Keeps the voxels elsewhere (a backend that updates them itself, the
    /// GPU's): blocks are allocated without voxel memory here, a block's
    /// voxels exist here only once written ([`set_block_words`]) and until
    /// [`drop_voxels`], and a block without reads as unobserved. Set on an
    /// empty volume.
    ///
    /// [`set_block_words`]: Self::set_block_words
    /// [`drop_voxels`]: Self::drop_voxels
    pub fn set_voxels_elsewhere(&mut self, on: bool) {
        self.voxels_elsewhere = on;
        self.tsdf.set_lazy(on);
        self.weight.set_lazy(on);
        self.grey.set_lazy(on);
        self.grey_weight.set_lazy(on);
    }

    /// Drops the voxels written here (with the voxels kept elsewhere: once
    /// the mesher has read them).
    pub fn drop_voxels(&mut self) {
        self.tsdf.drop_pages();
        self.weight.drop_pages();
        self.grey.drop_pages();
        self.grey_weight.drop_pages();
    }

    /// [`drop_voxels`](Self::drop_voxels) a step at a time: up to `max`
    /// written blocks' voxels per call; true once all are dropped. Nothing
    /// may write voxels until it is done.
    pub fn drop_voxels_step(&mut self, max: usize) -> bool {
        let done = [
            self.tsdf.drop_pages_step(max),
            self.weight.drop_pages_step(max),
            self.grey.drop_pages_step(max),
            self.grey_weight.drop_pages_step(max),
        ];
        done.iter().all(|&d| d)
    }

    /// The blocks within `rings` blocks of `blocks` (each block's 26
    /// neighbours, `rings` times), `blocks` included, each once.
    pub fn grow_blocks(&self, blocks: &[u32], rings: usize) -> Vec<u32> {
        let mut seen = vec![false; self.coords.len()];
        let mut out: Vec<u32> = Vec::new();
        for &b in blocks {
            if (b as usize) < seen.len() && !seen[b as usize] {
                seen[b as usize] = true;
                out.push(b);
            }
        }
        let mut from = 0;
        for _ in 0..rings {
            let to = out.len();
            for i in from..to {
                for &n in &self.neighbours[out[i] as usize] {
                    if n != NO_BLOCK && !seen[n as usize] {
                        seen[n as usize] = true;
                        out.push(n);
                    }
                }
            }
            from = to;
        }
        out
    }

    /// The reference-frame box the allocated blocks span, `(min, max)`
    /// corners in metres; `None` for an empty volume.
    pub fn bounds(&self) -> Option<([f64; 3], [f64; 3])> {
        let size = f64::from(self.block_size());
        self.bounds.map(|(lo, hi)| {
            (
                lo.map(|c| f64::from(c) * size),
                hi.map(|c| f64::from(c + 1) * size),
            )
        })
    }

    /// The index of the block at block coordinates `coords`.
    #[inline]
    pub(crate) fn block_index(&self, coords: [i32; 3]) -> Option<usize> {
        pack(coords, 0)
            .and_then(|key| self.map.get(key))
            .map(|i| i as usize)
    }

    /// The identity extraction caches check.
    pub(crate) fn uid(&self) -> u32 {
        self.uid
    }

    /// The block at `coords`, allocated when missing; `None` outside the
    /// coordinate range or past the block limit.
    pub(crate) fn allocate(&mut self, coords: [i32; 3]) -> Option<usize> {
        if coords
            .iter()
            .any(|&c| !(-BLOCK_COORD_LIMIT..BLOCK_COORD_LIMIT).contains(&c))
        {
            return None;
        }
        let key = pack(coords, 0)?;
        if let Some(index) = self.map.get(key) {
            return Some(index as usize);
        }
        if self.config.max_blocks != 0 && self.coords.len() >= self.config.max_blocks {
            return None;
        }
        let index = self.coords.len() as u32;
        self.map.get_or_insert_with(key, || index);
        // Link the new block and the neighbours already allocated, both ways.
        let mut table = [NO_BLOCK; 27];
        table[13] = index;
        for slot in (0..27).filter(|&s| s != 13) {
            let offset = slot_offset(slot);
            let other = [0, 1, 2].map(|i| coords[i] + offset[i]);
            let Some(other_key) = pack(other, 0) else {
                continue;
            };
            if let Some(n) = self.map.get(other_key) {
                table[slot] = n;
                self.neighbours[n as usize][26 - slot] = index;
            }
        }
        self.neighbours.push(table);
        self.coords.push(coords);
        self.tsdf.push_block(TSDF_UNOBSERVED);
        self.weight.push_block(0);
        if self.config.store_grey {
            self.grey.push_block(0);
            self.grey_weight.push_block(0);
        }
        self.stamp.push(0);
        self.bounds = Some(match self.bounds {
            None => (coords, coords),
            Some((lo, hi)) => (
                [0, 1, 2].map(|i| lo[i].min(coords[i])),
                [0, 1, 2].map(|i| hi[i].max(coords[i])),
            ),
        });
        Some(index as usize)
    }

    /// The stored encoding of the voxels, for a backend that keeps them
    /// itself (the GPU's): see [`VoxelCodec`].
    pub fn codec(&self) -> VoxelCodec {
        VoxelCodec {
            tsdf_scale: TSDF_SCALE,
            unobserved: TSDF_UNOBSERVED,
            weight_scale: self.weight_scale,
            weight_code_max: WEIGHT_CODE_MAX,
            grey_scale: GREY_SCALE,
            grey_weight_scale: GREY_WEIGHT_SCALE,
            max_weight: self.config.max_weight,
            store_grey: self.config.store_grey,
        }
    }

    /// Block `block`'s voxels as words, two a voxel in `x + 8 y + 64 z`
    /// order: the signed distance code in the low 16 bits and the weight
    /// code in the high, then the grey code and the grey weight code (zero
    /// without grey).
    pub fn block_words(&self, block: usize, out: &mut [u32]) {
        let base = block * BLOCK_VOXELS;
        for (i, w) in out.chunks_exact_mut(2).take(BLOCK_VOXELS).enumerate() {
            let at = base + i;
            w[0] = u32::from(self.tsdf[at] as u16) | u32::from(self.weight[at]) << 16;
            w[1] = if self.config.store_grey {
                u32::from(self.grey[at]) | u32::from(self.grey_weight[at]) << 16
            } else {
                0
            };
        }
    }

    /// Sets block `block`'s voxels from words (the layout of
    /// [`block_words`](Self::block_words)).
    pub fn set_block_words(&mut self, block: usize, words: &[u32]) {
        let range = block * BLOCK_VOXELS..(block + 1) * BLOCK_VOXELS;
        let words = words.chunks_exact(2).take(BLOCK_VOXELS);
        for (out, w) in self.tsdf[range.clone()].iter_mut().zip(words.clone()) {
            *out = (w[0] & 0xffff) as u16 as i16;
        }
        for (out, w) in self.weight[range.clone()].iter_mut().zip(words.clone()) {
            *out = (w[0] >> 16) as u16;
        }
        if self.config.store_grey {
            for (out, w) in self.grey[range.clone()].iter_mut().zip(words.clone()) {
                *out = (w[1] & 0xffff) as u16;
            }
            for (out, w) in self.grey_weight[range].iter_mut().zip(words) {
                *out = (w[1] >> 16) as u16;
            }
        }
    }

    /// Sets single voxels from words: voxel `voxels[i]` (`block << 9 |
    /// voxel`) from `words[2 i ..]` (the layout of
    /// [`block_words`](Self::block_words)).
    pub fn set_voxel_words(&mut self, voxels: &[u32], words: &[u32]) {
        for (&v, w) in voxels.iter().zip(words.chunks_exact(2)) {
            let at = (v >> 9) as usize * BLOCK_VOXELS + (v & 511) as usize;
            self.tsdf[at] = (w[0] & 0xffff) as u16 as i16;
            self.weight[at] = (w[0] >> 16) as u16;
            if self.config.store_grey {
                self.grey[at] = (w[1] & 0xffff) as u16;
                self.grey_weight[at] = (w[1] >> 16) as u16;
            }
        }
    }

    /// The voxel at global voxel coordinates, when its block exists.
    pub fn voxel(&self, coords: [i32; 3]) -> Option<Voxel> {
        let block = self.block_index(block_of(coords))?;
        Some(self.voxel_at(block * BLOCK_VOXELS + local_index(coords)))
    }

    /// The accumulated weight of voxel `index`.
    #[inline]
    pub(crate) fn weight_of(&self, index: usize) -> f32 {
        f32::from(self.weight[index]) / self.weight_scale
    }

    /// The weight code of accumulated weight `weight` (never 0 for a
    /// weight above 0: a tiny weight still counts as observed).
    #[inline]
    pub(crate) fn encode_weight(&self, weight: f32) -> u16 {
        if weight > 0.0 {
            (weight * self.weight_scale)
                .round()
                .clamp(1.0, WEIGHT_CODE_MAX) as u16
        } else {
            0
        }
    }

    /// Steps per unit of the weight codes (see [`Self::encode_weight`]).
    #[inline]
    pub(crate) fn weight_scale(&self) -> f32 {
        self.weight_scale
    }

    #[inline]
    pub(crate) fn voxel_at(&self, index: usize) -> Voxel {
        Voxel {
            tsdf: decode_tsdf(self.tsdf[index]),
            weight: self.weight_of(index),
            grey: self.grey.get(index).map_or(0.0, |&g| decode_grey(g)),
            // The grey average is weighted like the surface (see integrate).
            grey_weight: f32::from(self.grey_weight.get(index).copied().unwrap_or(0))
                / GREY_WEIGHT_SCALE,
        }
    }

    /// Every voxel of block `block` (an index into [`Self::block_coords`]),
    /// in `x + 8 y + 64 z` order.
    pub fn block_voxels(&self, block: usize) -> impl Iterator<Item = Voxel> + '_ {
        let base = block * BLOCK_VOXELS;
        (base..base + BLOCK_VOXELS).map(|i| self.voxel_at(i))
    }

    /// The signed distance in metres at a reference-frame point, by
    /// trilinear interpolation of the eight surrounding voxels; `None`
    /// where any of them has a weight below `min_weight` (or no block).
    pub fn signed_distance(&self, point: [f64; 3], min_weight: f32) -> Option<f32> {
        let mut lookup = VoxelLookup::new(self);
        lookup
            .sample(point, min_weight)
            .map(|s| s.tsdf * self.config.truncation)
    }
}

/// `v.floor()` as an integer, for `|v| < 2^31` (saturating beyond, 0 for
/// NaN). Without a rounding instruction (baseline x86-64 has none) `floor`
/// is a library call, which dominated the per-pixel and per-voxel loops.
#[inline]
pub(crate) fn floor_i32(v: f64) -> i32 {
    let t = v as i32;
    if f64::from(t) > v {
        t.saturating_sub(1)
    } else {
        t
    }
}

/// How a [`TsdfVolume`] stores its voxels (two bytes each of signed
/// distance, weight, grey and grey weight), for a backend that updates them
/// itself with the same rules ([`TsdfVolume::codec`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VoxelCodec {
    /// A signed distance in `[-1, 1]` is stored as `round(d * tsdf_scale)`.
    pub tsdf_scale: f32,
    /// The stored signed distance of an unobserved voxel.
    pub unobserved: i16,
    /// A weight `w` is stored as `round(w * weight_scale)`, clamped to
    /// `1..=weight_code_max` above 0.
    pub weight_scale: f32,
    pub weight_code_max: f32,
    /// Grey levels are stored as `round(g * grey_scale)`; the grey weight as
    /// `round(w * grey_weight_scale)`.
    pub grey_scale: f32,
    pub grey_weight_scale: f32,
    /// The accumulated weight cap.
    pub max_weight: f32,
    pub store_grey: bool,
}

/// The stored signed distance of an unobserved voxel (1: in front, far).
const TSDF_UNOBSERVED: i16 = i16::MAX;
/// Stored signed distances: `[-1, 1]` in steps of `1 / TSDF_SCALE`. Voxels
/// take two bytes instead of four.
pub(crate) const TSDF_SCALE: f32 = 32767.0;

/// The stored form of a signed distance in `[-1, 1]`.
#[inline]
pub(crate) fn encode_tsdf(value: f32) -> i16 {
    (value.clamp(-1.0, 1.0) * TSDF_SCALE).round() as i16
}

/// The signed distance a stored value stands for.
#[inline]
pub(crate) fn decode_tsdf(stored: i16) -> f32 {
    f32::from(stored) / TSDF_SCALE
}

/// Largest weight code (`u16`): a volume's weights are spread over
/// `0..=WEIGHT_CODE_MAX` in steps of `max_weight / WEIGHT_CODE_MAX`.
pub(crate) const WEIGHT_CODE_MAX: f32 = 65535.0;
/// Steps per grey level of the stored grey average (`u16`, 0-255).
pub(crate) const GREY_SCALE: f32 = 65535.0 / 255.0;

/// A stored grey average in grey levels.
#[inline]
pub(crate) fn decode_grey(stored: u16) -> f32 {
    f32::from(stored) / GREY_SCALE
}

/// Scale of the stored grey weight (`u16`): steps of `1 / GREY_WEIGHT_SCALE`.
pub(crate) const GREY_WEIGHT_SCALE: f32 = 256.0;

/// The block holding global voxel `coords`.
#[inline]
pub(crate) fn block_of(coords: [i32; 3]) -> [i32; 3] {
    [coords[0] >> 3, coords[1] >> 3, coords[2] >> 3]
}

/// The index of global voxel `coords` within its block.
#[inline]
pub(crate) fn local_index(coords: [i32; 3]) -> usize {
    (coords[0] & 7) as usize | ((coords[1] & 7) as usize) << 3 | ((coords[2] & 7) as usize) << 6
}

/// Index offsets within a block of a cube's eight corners, corner `c` at
/// `(c & 1, c >> 1 & 1, c >> 2)`.
const CORNER_OFFSETS: [usize; 8] = [0, 1, 8, 9, 64, 65, 72, 73];

/// A trilinear sample of the TSDF.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sample {
    pub tsdf: f32,
    /// Gradient of the stored (normalised) value per voxel of distance.
    pub gradient: [f32; 3],
    pub grey: f32,
}

/// Voxel reads across block boundaries, remembering the last block.
pub(crate) struct VoxelLookup<'a> {
    pub volume: &'a TsdfVolume,
    last_block: [i32; 3],
    last_index: Option<usize>,
}

impl<'a> VoxelLookup<'a> {
    pub fn new(volume: &'a TsdfVolume) -> Self {
        Self {
            volume,
            last_block: [i32::MIN; 3],
            last_index: None,
        }
    }

    /// The flat index of global voxel `coords`, when its block exists.
    #[inline]
    pub fn index(&mut self, coords: [i32; 3]) -> Option<usize> {
        let block = block_of(coords);
        if block != self.last_block {
            self.last_block = block;
            self.last_index = self.volume.block_index(block);
        }
        self.last_index
            .map(|b| b * BLOCK_VOXELS + local_index(coords))
    }

    /// The stored tsdf of a voxel observed with at least `min_weight`.
    /// (Used by the reference kernels in the tests only.)
    #[cfg(test)]
    #[inline]
    pub fn tsdf(&mut self, coords: [i32; 3], min_weight: f32) -> Option<f32> {
        let index = self.index(coords)?;
        let weight = self.volume.weight_of(index);
        (weight > 0.0 && weight >= min_weight).then(|| decode_tsdf(self.volume.tsdf[index]))
    }

    /// The TSDF's gradient at a voxel centre by central differences (one
    /// sided where a neighbour is unobserved), in tsdf units per voxel.
    /// (Used by the reference kernels in the tests only.)
    #[cfg(test)]
    pub fn gradient(&mut self, coords: [i32; 3], min_weight: f32) -> [f32; 3] {
        let centre = self.tsdf(coords, min_weight).unwrap_or(0.0);
        let mut gradient = [0.0f32; 3];
        for axis in 0..3 {
            let mut plus = coords;
            plus[axis] += 1;
            let mut minus = coords;
            minus[axis] -= 1;
            gradient[axis] = match (self.tsdf(plus, min_weight), self.tsdf(minus, min_weight)) {
                (Some(p), Some(m)) => 0.5 * (p - m),
                (Some(p), None) => p - centre,
                (None, Some(m)) => centre - m,
                (None, None) => 0.0,
            };
        }
        gradient
    }

    /// The trilinear interpolation of the stored value alone (what
    /// [`Self::sample`] returns as `tsdf`), for marching rays.
    #[inline]
    pub fn value(&mut self, point: [f64; 3], min_weight: f32) -> Option<f32> {
        let inv = 1.0 / f64::from(self.volume.config.voxel_size);
        let mut base = [0i32; 3];
        let mut frac = [0f32; 3];
        for axis in 0..3 {
            let g = point[axis] * inv - 0.5;
            if !(g >= f64::from(-COORD_LIMIT) && g < f64::from(COORD_LIMIT - 1)) {
                return None;
            }
            let floor = floor_i32(g);
            base[axis] = floor;
            frac[axis] = (g - f64::from(floor)) as f32;
        }
        let mut values = [0f32; 8];
        let first = if base.iter().all(|&c| c & 7 != 7) {
            Some(self.index(base)?)
        } else {
            None
        };
        for (corner, value) in values.iter_mut().enumerate() {
            let index = match first {
                Some(first) => first + CORNER_OFFSETS[corner],
                None => self.index([
                    base[0] + (corner & 1) as i32,
                    base[1] + ((corner >> 1) & 1) as i32,
                    base[2] + ((corner >> 2) & 1) as i32,
                ])?,
            };
            let weight = self.volume.weight_of(index);
            if weight <= 0.0 || weight < min_weight {
                return None;
            }
            *value = decode_tsdf(self.volume.tsdf[index]);
        }
        let [fx, fy, fz] = frac;
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        if crate::blocks::neon::available() {
            return Some(crate::blocks::neon::trilinear(&values, frac));
        }
        let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let y0 = lerp(
            lerp(values[0], values[1], fx),
            lerp(values[2], values[3], fx),
            fy,
        );
        let y1 = lerp(
            lerp(values[4], values[5], fx),
            lerp(values[6], values[7], fx),
            fy,
        );
        Some(lerp(y0, y1, fz))
    }

    /// The trilinear sample at a reference-frame point; `None` unless all
    /// eight voxels around it are observed with at least `min_weight`.
    pub fn sample(&mut self, point: [f64; 3], min_weight: f32) -> Option<Sample> {
        let inv = 1.0 / f64::from(self.volume.config.voxel_size);
        let mut base = [0i32; 3];
        let mut frac = [0f32; 3];
        for axis in 0..3 {
            let g = point[axis] * inv - 0.5;
            if !(g >= f64::from(-COORD_LIMIT) && g < f64::from(COORD_LIMIT - 1)) {
                return None;
            }
            let floor = floor_i32(g);
            base[axis] = floor;
            frac[axis] = (g - f64::from(floor)) as f32;
        }
        let mut values = [0f32; 8];
        let mut greys = [0f32; 8];
        let has_grey = self.volume.config.store_grey;
        // All eight in one block (343 of 512 positions): one block lookup.
        let one_block = base.iter().all(|&c| c & 7 != 7);
        let first = if one_block { self.index(base) } else { None };
        if one_block && first.is_none() {
            return None;
        }
        for (corner, value) in values.iter_mut().enumerate() {
            let index = match first {
                Some(first) => first + CORNER_OFFSETS[corner],
                None => self.index([
                    base[0] + (corner & 1) as i32,
                    base[1] + ((corner >> 1) & 1) as i32,
                    base[2] + ((corner >> 2) & 1) as i32,
                ])?,
            };
            let weight = self.volume.weight_of(index);
            if weight <= 0.0 || weight < min_weight {
                return None;
            }
            *value = decode_tsdf(self.volume.tsdf[index]);
            if has_grey {
                greys[corner] = decode_grey(self.volume.grey[index]);
            }
        }
        let [fx, fy, fz] = frac;
        let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
        // Along x, then y, then z.
        let x00 = lerp(values[0], values[1], fx);
        let x10 = lerp(values[2], values[3], fx);
        let x01 = lerp(values[4], values[5], fx);
        let x11 = lerp(values[6], values[7], fx);
        let y0 = lerp(x00, x10, fy);
        let y1 = lerp(x01, x11, fy);
        let tsdf = lerp(y0, y1, fz);
        // Derivatives of the trilinear interpolant.
        let dx = lerp(
            lerp(values[1] - values[0], values[3] - values[2], fy),
            lerp(values[5] - values[4], values[7] - values[6], fy),
            fz,
        );
        let dy = lerp(x10 - x00, x11 - x01, fz);
        let dz = y1 - y0;
        let grey = if has_grey {
            let g00 = lerp(greys[0], greys[1], fx);
            let g10 = lerp(greys[2], greys[3], fx);
            let g01 = lerp(greys[4], greys[5], fx);
            let g11 = lerp(greys[6], greys[7], fx);
            lerp(lerp(g00, g10, fy), lerp(g01, g11, fy), fz)
        } else {
            0.0
        };
        Some(Sample {
            tsdf,
            gradient: [dx, dy, dz],
            grey,
        })
    }
}

/// A rigid transform in `f64` arrays: `apply(p) = r p + t`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Rigid {
    pub r: [[f64; 3]; 3],
    pub t: [f64; 3],
}

impl Rigid {
    pub fn from_se3(pose: &Se3Transform) -> Self {
        Self {
            r: pose.rotation.m,
            t: [pose.translation.x, pose.translation.y, pose.translation.z],
        }
    }

    pub fn inverse(&self) -> Self {
        let r = self.r;
        let rt = [
            [r[0][0], r[1][0], r[2][0]],
            [r[0][1], r[1][1], r[2][1]],
            [r[0][2], r[1][2], r[2][2]],
        ];
        let t = self.t;
        Self {
            r: rt,
            t: [
                -(rt[0][0] * t[0] + rt[0][1] * t[1] + rt[0][2] * t[2]),
                -(rt[1][0] * t[0] + rt[1][1] * t[1] + rt[1][2] * t[2]),
                -(rt[2][0] * t[0] + rt[2][1] * t[1] + rt[2][2] * t[2]),
            ],
        }
    }

    #[inline]
    pub fn apply(&self, p: [f64; 3]) -> [f64; 3] {
        let r = self.r;
        [
            r[0][0] * p[0] + r[0][1] * p[1] + r[0][2] * p[2] + self.t[0],
            r[1][0] * p[0] + r[1][1] * p[1] + r[1][2] * p[2] + self.t[1],
            r[2][0] * p[0] + r[2][1] * p[1] + r[2][2] * p[2] + self.t[2],
        ]
    }

    #[inline]
    pub fn rotate(&self, p: [f64; 3]) -> [f64; 3] {
        let r = self.r;
        [
            r[0][0] * p[0] + r[0][1] * p[1] + r[0][2] * p[2],
            r[1][0] * p[0] + r[1][1] * p[1] + r[1][2] * p[2],
            r[2][0] * p[0] + r[2][1] * p[1] + r[2][2] * p[2],
        ]
    }

    pub fn is_finite(&self) -> bool {
        self.r
            .iter()
            .flatten()
            .chain(self.t.iter())
            .all(|v| v.is_finite())
    }
}
