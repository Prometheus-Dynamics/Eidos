//! What the surface kernels share: a block with the ring of voxels around
//! it copied out of its neighbourhood (so the kernels index one flat array
//! and never look up a block), and the plan of which blocks an extraction
//! must rebuild since the last one.

#[allow(unused_imports)]
use eidos_core::prelude::*;

use crate::volume::{
    BLOCK_SIDE, BLOCK_VOXELS, NO_BLOCK, TsdfVolume, VoxelData, decode_grey, decode_tsdf,
    decode_tsdf8, neighbour_slot,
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
    pub grey: [f32; PAD_VOXELS],
    /// Per padded row `py + PAD pz`, bit `px` set where the voxel is observed
    /// (`tsdf` is not NaN) and where it is negative. Filled by `gather`.
    pub obs: [u16; PAD_AREA],
    pub neg: [u16; PAD_AREA],
}

impl Default for Pad {
    fn default() -> Self {
        Self {
            tsdf: [f32::NAN; PAD_VOXELS],
            grey: [0.0; PAD_VOXELS],
            obs: [0; PAD_AREA],
            neg: [0; PAD_AREA],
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
                                    self.grey[dst..dst + len].fill(0.0);
                                }
                                continue;
                            }
                            let src = n as usize * BLOCK_VOXELS + sx + BLOCK_SIDE * sy + 64 * sz;
                            let weights = &weight[src..src + len];
                            let values = &tsdf[src..src + len];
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
                                if has_grey {
                                    rvv::decode_grey_run(
                                        &grey[src..src + len],
                                        &mut self.grey[dst..dst + len],
                                    );
                                }
                                continue;
                            }
                            #[cfg(all(feature = "neon", target_arch = "aarch64"))]
                            if lanes {
                                let (obs, neg) = neon::decode_run(
                                    weights,
                                    values,
                                    weight_scale,
                                    min_weight,
                                    &mut self.tsdf[dst..dst + len],
                                );
                                obs_row |= obs << px;
                                neg_row |= neg << px;
                                if has_grey {
                                    neon::decode_grey_run(
                                        &grey[src..src + len],
                                        &mut self.grey[dst..dst + len],
                                    );
                                }
                                continue;
                            }
                            for (i, ((out, &w), &value)) in self.tsdf[dst..dst + len]
                                .iter_mut()
                                .zip(weights)
                                .zip(values)
                                .enumerate()
                            {
                                let v = if w > 0 && f32::from(w) / weight_scale >= min_weight {
                                    decode_tsdf(value)
                                } else {
                                    f32::NAN
                                };
                                *out = v;
                                obs_row |= u16::from(!v.is_nan()) << (px + i);
                                neg_row |= u16::from(v < 0.0) << (px + i);
                            }
                            if has_grey {
                                for (out, &g) in self.grey[dst..dst + len]
                                    .iter_mut()
                                    .zip(&grey[src..src + len])
                                {
                                    *out = decode_grey(g);
                                }
                            }
                        }
                        self.obs[py + PAD * pz] = obs_row;
                        self.neg[py + PAD * pz] = neg_row;
                    }
                }
            }
            VoxelData::Compact8 { tsdf, weight } => {
                if has_grey {
                    self.grey.fill(0.0);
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
                                let v = if w > 0 && f32::from(w) / weight_scale >= min_weight {
                                    decode_tsdf8(value)
                                } else {
                                    f32::NAN
                                };
                                *out = v;
                                obs_row |= u16::from(!v.is_nan()) << (px + i);
                                neg_row |= u16::from(v < 0.0) << (px + i);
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
