//! What the surface kernels share: a block with the ring of voxels around
//! it copied out of its neighbourhood (so the kernels index one flat array
//! and never look up a block), and the plan of which blocks an extraction
//! must rebuild since the last one.

#[allow(unused_imports)]
use eidos_core::prelude::*;

use crate::volume::{
    BLOCK_SIDE, BLOCK_VOXELS, NO_BLOCK, TsdfVolume, VoxelData, decode_tsdf, decode_tsdf8,
    neighbour_slot,
};

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
pub(crate) mod neon;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;

/// Padded side of a block: its voxels plus one on each side (local
/// `-1..=9`), so every cube and every central difference of the block's
/// cells and edges lies in the padded array.
pub(crate) const PAD: usize = BLOCK_SIDE + 3;
pub(crate) const PAD_AREA: usize = PAD * PAD;
pub(crate) const PAD_VOXELS: usize = PAD * PAD_AREA;
/// The padded index step along each axis.
pub(crate) const STEPS: [usize; 3] = [1, PAD, PAD_AREA];

/// The padded index of block-local voxel `[x, y, z]` (each in `-1..=9`).
#[inline]
pub(crate) fn pad_index(local: [usize; 3]) -> usize {
    (local[0] + 1) + PAD * (local[1] + 1) + PAD_AREA * (local[2] + 1)
}

/// For padded coordinate `p` along an axis, the neighbour offset (-1, 0 or
/// 1) it lies in and its coordinate within that block.
#[inline]
fn split(p: usize) -> (i32, usize) {
    if p == 0 {
        (-1, BLOCK_SIDE - 1)
    } else if p <= BLOCK_SIDE {
        (0, p - 1)
    } else {
        (1, p - 1 - BLOCK_SIDE)
    }
}

/// A block and its ring of neighbours, copied into flat arrays. A voxel
/// that is unobserved (no block there, or a weight below the minimum) is
/// NaN in `tsdf`, so one test covers both.
#[derive(Clone, Debug)]
pub(crate) struct Pad {
    pub tsdf: [f32; PAD_VOXELS],
    /// Raw encoded grey codes (`decode_grey` is applied lazily only at
    /// surface vertices/points).
    pub grey_raw: [u16; PAD_VOXELS],
    /// Per padded row `py + PAD pz`, bit `px` set where the voxel is observed
    /// (`tsdf` is not NaN) and where it is negative. Filled by `gather`.
    pub obs: [u16; PAD_AREA],
    pub neg: [u16; PAD_AREA],
}

impl Default for Pad {
    fn default() -> Self {
        Self {
            tsdf: [f32::NAN; PAD_VOXELS],
            grey_raw: [0; PAD_VOXELS],
            obs: [0; PAD_AREA],
            neg: [0; PAD_AREA],
        }
    }
}

/// Exact smallest raw weight code `c >= 1` (`1..=max_code`) whose decoded
/// weight `f32::from(c) / weight_scale >= min_weight`, or `max_code + 1` when
/// no code qualifies. Matches `w > 0 && f32::from(w) / weight_scale >= min_weight`
/// bit-for-bit for every `w` in `0..=max_code`.
#[inline]
pub(crate) fn min_weight_code(weight_scale: f32, min_weight: f32, max_code: u32) -> u32 {
    if !(weight_scale > 0.0 && weight_scale.is_finite()) || min_weight.is_nan() {
        return max_code + 1;
    }
    // Neither side is NaN here (checked above), so `<` is the negated `>=`.
    if (max_code as f32) / weight_scale < min_weight {
        return max_code + 1;
    }
    let mut lo = 1u32;
    let mut hi = max_code;
    while lo < hi {
        let mid = lo + ((hi - lo) >> 1);
        if (mid as f32) / weight_scale >= min_weight {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    lo
}

/// Fast integer pre-check: returns whether `block`'s `0..=8`³ cube region
/// contains both an observed non-negative voxel and an observed negative
/// voxel. If `false`, the block is guaranteed to own zero mesh vertices and
/// zero triangles.
pub(crate) fn block_has_crossing(volume: &TsdfVolume, block: usize, min_weight: f32) -> bool {
    let neighbours = volume.neighbours[block];
    let weight_scale = volume.weight_scale();
    match &volume.data {
        VoxelData::Standard { tsdf, weight, .. } => {
            let min_code = min_weight_code(weight_scale, min_weight, u32::from(u16::MAX));
            if min_code > u32::from(u16::MAX) {
                return false;
            }
            let min_code = min_code as u16;
            let mut has_pos = false;
            let mut has_neg = false;
            // Scan the block's own 512 contiguous voxels first.
            let base = block * BLOCK_VOXELS;
            for (&w, &v) in weight[base..base + BLOCK_VOXELS]
                .iter()
                .zip(&tsdf[base..base + BLOCK_VOXELS])
            {
                if w >= min_code {
                    if v < 0 {
                        has_neg = true;
                    } else {
                        has_pos = true;
                    }
                    if has_pos && has_neg {
                        return true;
                    }
                }
            }
            // Check the +x/+y/+z 1-voxel boundary layers (local coordinate 8).
            const FACES: [(i32, i32, i32, usize, usize, usize); 7] = [
                (1, 0, 0, 1, BLOCK_SIDE, BLOCK_SIDE),
                (0, 1, 0, BLOCK_SIDE, 1, BLOCK_SIDE),
                (0, 0, 1, BLOCK_SIDE, BLOCK_SIDE, 1),
                (1, 1, 0, 1, 1, BLOCK_SIDE),
                (1, 0, 1, 1, BLOCK_SIDE, 1),
                (0, 1, 1, BLOCK_SIDE, 1, 1),
                (1, 1, 1, 1, 1, 1),
            ];
            for &(dx, dy, dz, nx, ny, nz) in &FACES {
                let n = neighbours[neighbour_slot([dx, dy, dz])];
                if n == NO_BLOCK {
                    continue;
                }
                let nbase = n as usize * BLOCK_VOXELS;
                for z in 0..nz {
                    for y in 0..ny {
                        let off = nbase + BLOCK_SIDE * y + 64 * z;
                        for (&w, &v) in weight[off..off + nx].iter().zip(&tsdf[off..off + nx]) {
                            if w >= min_code {
                                if v < 0 {
                                    has_neg = true;
                                } else {
                                    has_pos = true;
                                }
                                if has_pos && has_neg {
                                    return true;
                                }
                            }
                        }
                    }
                }
            }
            false
        }
        VoxelData::Compact8 { tsdf, weight } => {
            let min_code = min_weight_code(weight_scale, min_weight, u32::from(u8::MAX));
            if min_code > u32::from(u8::MAX) {
                return false;
            }
            let min_code = min_code as u8;
            let mut has_pos = false;
            let mut has_neg = false;
            let base = block * BLOCK_VOXELS;
            for (&w, &v) in weight[base..base + BLOCK_VOXELS]
                .iter()
                .zip(&tsdf[base..base + BLOCK_VOXELS])
            {
                if w >= min_code {
                    if v < 0 {
                        has_neg = true;
                    } else {
                        has_pos = true;
                    }
                    if has_pos && has_neg {
                        return true;
                    }
                }
            }
            const FACES: [(i32, i32, i32, usize, usize, usize); 7] = [
                (1, 0, 0, 1, BLOCK_SIDE, BLOCK_SIDE),
                (0, 1, 0, BLOCK_SIDE, 1, BLOCK_SIDE),
                (0, 0, 1, BLOCK_SIDE, BLOCK_SIDE, 1),
                (1, 1, 0, 1, 1, BLOCK_SIDE),
                (1, 0, 1, 1, BLOCK_SIDE, 1),
                (0, 1, 1, BLOCK_SIDE, 1, 1),
                (1, 1, 1, 1, 1, 1),
            ];
            for &(dx, dy, dz, nx, ny, nz) in &FACES {
                let n = neighbours[neighbour_slot([dx, dy, dz])];
                if n == NO_BLOCK {
                    continue;
                }
                let nbase = n as usize * BLOCK_VOXELS;
                for z in 0..nz {
                    for y in 0..ny {
                        let off = nbase + BLOCK_SIDE * y + 64 * z;
                        for (&w, &v) in weight[off..off + nx].iter().zip(&tsdf[off..off + nx]) {
                            if w >= min_code {
                                if v < 0 {
                                    has_neg = true;
                                } else {
                                    has_pos = true;
                                }
                                if has_pos && has_neg {
                                    return true;
                                }
                            }
                        }
                    }
                }
            }
            false
        }
    }
}

/// The padded x runs of a row: the first padded x, its length, the
/// neighbour offset in x and the block-local x where the run starts.
const RUNS: [(usize, usize, i32, usize); 3] = [
    (0, 1, -1, BLOCK_SIDE - 1),
    (1, BLOCK_SIDE, 0, 0),
    (1 + BLOCK_SIDE, 2, 1, 0),
];

impl Pad {
    /// Fills the padded arrays for block `block`; `grey` only when the
    /// volume keeps grey. Each row is copied in runs of voxels that share a
    /// neighbour block.
    pub(crate) fn gather(
        &mut self,
        volume: &TsdfVolume,
        block: usize,
        min_weight: f32,
        has_grey: bool,
    ) {
        let neighbours = volume.neighbours[block];
        let weight_scale = volume.weight_scale();
        match &volume.data {
            VoxelData::Standard {
                tsdf, weight, grey, ..
            } => {
                let min_code = min_weight_code(weight_scale, min_weight, u32::from(u16::MAX));
                #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
                let lanes = rvv::available();
                #[cfg(all(feature = "neon", target_arch = "aarch64"))]
                let lanes = neon::available();
                for pz in 0..PAD {
                    let (dz, sz) = split(pz);
                    for py in 0..PAD {
                        let (dy, sy) = split(py);
                        let row = PAD * py + PAD_AREA * pz;
                        let (mut obs_row, mut neg_row) = (0u16, 0u16);
                        for &(px, len, dx, sx) in &RUNS {
                            let dst = row + px;
                            let n = neighbours[neighbour_slot([dx, dy, dz])];
                            if n == NO_BLOCK {
                                self.tsdf[dst..dst + len].fill(f32::NAN);
                                if has_grey {
                                    self.grey_raw[dst..dst + len].fill(0);
                                }
                                continue;
                            }
                            let src = n as usize * BLOCK_VOXELS + sx + BLOCK_SIDE * sy + 64 * sz;
                            let weights = &weight[src..src + len];
                            let values = &tsdf[src..src + len];
                            if has_grey {
                                self.grey_raw[dst..dst + len]
                                    .copy_from_slice(&grey[src..src + len]);
                            }
                            #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
                            if lanes {
                                let (obs, neg) = rvv::decode_run(
                                    weights,
                                    values,
                                    weight_scale,
                                    min_weight,
                                    &mut self.tsdf[dst..dst + len],
                                );
                                obs_row |= obs << px;
                                neg_row |= neg << px;
                                continue;
                            }
                            #[cfg(all(feature = "neon", target_arch = "aarch64"))]
                            if lanes {
                                let (obs, neg) = neon::decode_run_code(
                                    weights,
                                    values,
                                    min_code,
                                    &mut self.tsdf[dst..dst + len],
                                );
                                obs_row |= obs << px;
                                neg_row |= neg << px;
                                continue;
                            }
                            for (i, ((out, &w), &value)) in self.tsdf[dst..dst + len]
                                .iter_mut()
                                .zip(weights)
                                .zip(values)
                                .enumerate()
                            {
                                if u32::from(w) >= min_code {
                                    let v = decode_tsdf(value);
                                    *out = v;
                                    obs_row |= 1u16 << (px + i);
                                    neg_row |= u16::from(value < 0) << (px + i);
                                } else {
                                    *out = f32::NAN;
                                }
                            }
                        }
                        self.obs[py + PAD * pz] = obs_row;
                        self.neg[py + PAD * pz] = neg_row;
                    }
                }
            }
            VoxelData::Compact8 { tsdf, weight } => {
                let min_code = min_weight_code(weight_scale, min_weight, u32::from(u8::MAX));
                if has_grey {
                    self.grey_raw.fill(0);
                }
                for pz in 0..PAD {
                    let (dz, sz) = split(pz);
                    for py in 0..PAD {
                        let (dy, sy) = split(py);
                        let row = PAD * py + PAD_AREA * pz;
                        let (mut obs_row, mut neg_row) = (0u16, 0u16);
                        for &(px, len, dx, sx) in &RUNS {
                            let dst = row + px;
                            let n = neighbours[neighbour_slot([dx, dy, dz])];
                            if n == NO_BLOCK {
                                self.tsdf[dst..dst + len].fill(f32::NAN);
                                continue;
                            }
                            let src = n as usize * BLOCK_VOXELS + sx + BLOCK_SIDE * sy + 64 * sz;
                            let weights = &weight[src..src + len];
                            let values = &tsdf[src..src + len];
                            for (i, ((out, &w), &value)) in self.tsdf[dst..dst + len]
                                .iter_mut()
                                .zip(weights)
                                .zip(values)
                                .enumerate()
                            {
                                if u32::from(w) >= min_code {
                                    let v = decode_tsdf8(value);
                                    *out = v;
                                    obs_row |= 1u16 << (px + i);
                                    neg_row |= u16::from(value < 0) << (px + i);
                                } else {
                                    *out = f32::NAN;
                                }
                            }
                        }
                        self.obs[py + PAD * pz] = obs_row;
                        self.neg[py + PAD * pz] = neg_row;
                    }
                }
            }
        }
    }
}

/// The TSDF's gradient at padded voxel `p` by central differences (one
/// sided where a neighbour is unobserved), per voxel. Matches
/// `VoxelLookup::gradient`.
#[inline]
pub(crate) fn gradient(pad: &Pad, p: usize) -> [f32; 3] {
    let centre = if pad.tsdf[p].is_nan() {
        0.0
    } else {
        pad.tsdf[p]
    };
    let mut gradient = [0.0f32; 3];
    for (axis, &step) in STEPS.iter().enumerate() {
        let plus = pad.tsdf[p + step];
        let minus = pad.tsdf[p - step];
        gradient[axis] = match (plus.is_nan(), minus.is_nan()) {
            (false, false) => 0.5 * (plus - minus),
            (false, true) => plus - centre,
            (true, false) => centre - minus,
            (true, true) => 0.0,
        };
    }
    gradient
}

/// What an extraction last read: the volume (by identity), its integration
/// pass, and the settings the kernels depend on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Synced {
    pub uid: u32,
    pub pass: u32,
    pub min_weight: f32,
    pub has_grey: bool,
}

/// Fills `list` with the blocks whose per-block output must be rebuilt
/// for `volume` since `synced`, and returns `true` when that is every
/// block (no usable previous extraction, or the volume went back in
/// time). A block's output reads its ring of neighbours, so a block
/// changed by integration (stamped after `synced.pass`) dirties itself
/// and its neighbours; blocks allocated since `cached` are changed too.
pub(crate) fn plan(
    volume: &TsdfVolume,
    synced: Option<Synced>,
    now: Synced,
    cached: usize,
    marks: &mut Vec<bool>,
    list: &mut Vec<u32>,
) -> bool {
    let n = volume.block_count();
    list.clear();
    let usable = synced.is_some_and(|s| {
        s.uid == now.uid
            && s.min_weight == now.min_weight
            && s.has_grey == now.has_grey
            && volume.pass >= s.pass
            && cached <= n
    });
    let Some(synced) = synced.filter(|_| usable) else {
        list.extend(0..n as u32);
        return true;
    };
    marks.clear();
    marks.resize(n, false);
    for block in 0..n {
        if block >= cached || volume.stamp[block] > synced.pass {
            for &neighbour in &volume.neighbours[block] {
                if neighbour != NO_BLOCK {
                    marks[neighbour as usize] = true;
                }
            }
        }
    }
    list.extend(
        marks
            .iter()
            .enumerate()
            .filter(|&(_, &marked)| marked)
            .map(|(block, _)| block as u32),
    );
    false
}

/// The dirty tracking of [`MeshExtractor`](crate::MeshExtractor) and
/// [`CloudExtractor`](crate::CloudExtractor) for an extractor that keeps its
/// per-block output elsewhere (such as on a GPU): which blocks of a volume
/// changed since its last extraction, and which blocks' output reads them.
/// Use one per extractor and volume.
#[derive(Clone, Debug, Default)]
pub struct ExtractionSync {
    synced: Option<Synced>,
    marks: Vec<bool>,
}

impl ExtractionSync {
    pub fn new() -> Self {
        Self::default()
    }

    fn now(volume: &TsdfVolume, min_weight: f32) -> Synced {
        Synced {
            uid: volume.uid(),
            pass: volume.pass,
            min_weight: min_weight.max(f32::MIN_POSITIVE),
            has_grey: volume.config().store_grey,
        }
    }

    /// Plans an extraction of `volume` with `min_weight` (the extraction
    /// config's) by an extractor holding the output of its first `cached`
    /// blocks: `changed` gets the blocks whose voxels changed since the
    /// last [`synced`](Self::synced) extraction or were allocated since,
    /// `rebuild` the blocks whose output reads them (each changed block's
    /// ring of neighbours), both ascending, as the CPU extractors plan.
    /// Returns `true` when nothing from before is usable (another volume,
    /// other settings, no extraction yet): then both are every block.
    pub fn plan(
        &mut self,
        volume: &TsdfVolume,
        min_weight: f32,
        cached: usize,
        changed: &mut Vec<u32>,
        rebuild: &mut Vec<u32>,
    ) -> bool {
        let now = Self::now(volume, min_weight);
        let all = plan(volume, self.synced, now, cached, &mut self.marks, rebuild);
        changed.clear();
        let n = volume.block_count();
        match self.synced.filter(|_| !all) {
            Some(synced) => changed.extend(
                (0..n)
                    .filter(|&b| b >= cached || volume.stamp[b] > synced.pass)
                    .map(|b| b as u32),
            ),
            None => changed.extend(0..n as u32),
        }
        all
    }

    /// Records that the planned extraction of `volume` with `min_weight`
    /// is done: the next plan is relative to it.
    pub fn synced(&mut self, volume: &TsdfVolume, min_weight: f32) {
        self.synced = Some(Self::now(volume, min_weight));
    }

    /// Forgets the last extraction: the next plan is every block.
    pub fn reset(&mut self) {
        self.synced = None;
    }
}

/// The neighbour slot of an edge's owner block: the offset bits (`0` or `1`
/// per axis, bit `k` for axis `k`) of its lower voxel beyond the cell's block.
#[inline]
pub(crate) fn owner_slot(bits: usize) -> usize {
    neighbour_slot([
        (bits & 1) as i32,
        ((bits >> 1) & 1) as i32,
        ((bits >> 2) & 1) as i32,
    ])
}
