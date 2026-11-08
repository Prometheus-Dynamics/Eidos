//! `mask.filters` on the GPU (`shaders/mask_filters.wgsl`): eidos-mask's
//! mask filters over whole images, each the CPU op's rule exactly: the
//! distance transforms and the watershed seeds, both skeletons, hole fill,
//! border clear and the floods (tile propagation to a fixed point), the
//! majority and sparse-prune windows, the gradient gate, the block-mean
//! downscale and the sparse apply. Images are tight (stride the width) and
//! come back tight. `tests/backend_conformance.rs` holds every one to the
//! eidos-mask op, byte for byte.

use eidos_mask::{
    DistanceMetric, FloodFillOutputMode, GradientGateConfig, NeighborhoodConfig,
    SkeletonizeAlgorithm,
};

use super::GpuDevice;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32};
use super::mask_threshold::{SIDE, propagate};

const SOURCE: &str = concat!(
    include_str!("shaders/propagate.wgsl"),
    include_str!("shaders/mask_filters.wgsl")
);

const SRC: usize = 0;
const SRC2: usize = 1;
const DST: usize = 2;
const PLANE3: usize = 3;
const PLANE4: usize = 4;
const LEVEL: usize = 5;
const BUF6: usize = 6;
const BUF7: usize = 7;
const STAGE: usize = 8;

const COUNT_PIXELS: usize = 0;
const COUNT_REDUCE: usize = 1;
const ROW_DISTANCES: usize = 2;
const DISTANCE_COLUMNS: usize = 3;
const SKELETON_INIT: usize = 4;
const LANTUEJOUL_ERODE: usize = 5;
const LANTUEJOUL_ACCUMULATE: usize = 6;
const ZHANG_SUEN: usize = 7;
const SKELETON_EMIT: usize = 8;
const FLOOD_CLASSIFY: usize = 9;
const PROPAGATE: usize = 10;
const FLOOD_EMIT: usize = 11;
const COUNT_COLUMNS: usize = 12;
const WINDOW_RULE: usize = 13;
const GRADIENT_GATE: usize = 14;
const DOWNSCALE: usize = 15;
const SPARSE_APPLY: usize = 16;

// The shader's codes.
const COUNT_ZERO: u32 = 0;
const METRIC_L1: u32 = 0;
const METRIC_CHESSBOARD: u32 = 1;
const METRIC_L2: u32 = 2;
const METRIC_SIGNED: u32 = 3;
const METRIC_WATERSHED: u32 = 4;
const SKELETON_LANTUEJOUL: u32 = 0;
const SKELETON_ZHANG_SUEN: u32 = 1;
const FLOOD_HOLES: u32 = 0;
const FLOOD_BORDER: u32 = 1;
const FLOOD_SEEDED: u32 = 2;
const FLOOD_MASK_OUTPUT: u32 = 3;
const FLOOD_LUMA: u32 = 4;
const OUT_MASK: u32 = 0;
const OUT_COPY: u32 = 1;
const OUT_ZERO: u32 = 2;
const WINDOW_MAJORITY: u32 = 0;
const WINDOW_PRUNE: u32 = 1;

/// Skeleton iterations per submission: the steps past the fixed point
/// change nothing, so a batch only costs its idle dispatches.
const BATCH: usize = 8;

#[derive(Default, Clone, Copy)]
struct Params {
    size: [u32; 4],
    args: [u32; 4],
    extra: [u32; 4],
    more: [u32; 4],
}

impl Params {
    fn new(width: usize, height: usize, op: u32) -> Self {
        Self {
            size: [
                width as u32,
                height as u32,
                (width * height).div_ceil(4) as u32,
                op,
            ],
            ..Self::default()
        }
    }

    fn bytes(&self) -> Vec<u8> {
        [self.size, self.args, self.extra, self.more]
            .iter()
            .flatten()
            .flat_map(|v| v.to_le_bytes())
            .collect()
    }
}

fn check_len(name: &str, data: &[u8], width: usize, height: usize) -> Result<(), String> {
    if data.len() == width * height {
        Ok(())
    } else {
        Err(format!(
            "mask filters: {name} holds {} bytes, not {width} x {height}",
            data.len()
        ))
    }
}

fn groups(items: usize, size: usize) -> u32 {
    items.div_ceil(size).max(1) as u32
}

fn dispatch(entry: usize, groups: u32) -> Dispatch {
    Dispatch { entry, groups }
}

fn seed_index(seed: (u32, u32), width: usize, height: usize) -> Result<u32, String> {
    let (x, y) = (seed.0 as usize, seed.1 as usize);
    if x >= width || y >= height {
        return Err("mask filters: the flood fill seed is outside the image".into());
    }
    Ok((y * width + x) as u32)
}

/// The mask filters with their buffers, kept across calls.
pub struct GpuMaskFilters {
    kernel: ComputeKernel,
}

impl GpuMaskFilters {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.mask.filters",
                SOURCE,
                &[
                    ("count_pixels", &[SRC, SRC2, LEVEL, BUF6]),
                    ("count_reduce", &[LEVEL]),
                    ("row_distances", &[SRC, PLANE3, PLANE4]),
                    ("distance_columns", &[SRC, DST, PLANE3, PLANE4, LEVEL]),
                    ("skeleton_init", &[SRC, PLANE3, BUF6]),
                    ("lantuejoul_erode", &[LEVEL, BUF6, BUF7]),
                    ("lantuejoul_accumulate", &[PLANE3, BUF6, BUF7]),
                    ("zhang_suen", &[LEVEL, BUF6, BUF7]),
                    ("skeleton_emit", &[DST, PLANE3, LEVEL, BUF6]),
                    ("flood_classify", &[SRC, SRC2, BUF6]),
                    ("propagate_tile", &[LEVEL, BUF6, BUF7]),
                    ("flood_emit", &[SRC, SRC2, DST, BUF6]),
                    ("count_columns", &[SRC, PLANE3]),
                    ("window_rule", &[SRC, DST, PLANE3]),
                    ("gradient_gate", &[SRC, DST]),
                    ("downscale", &[SRC, DST]),
                    ("sparse_apply", &[SRC, SRC2, DST]),
                ],
                64,
                9,
            )?,
        })
    }

    /// Runs `passes` (a parameter block and a dispatch each) and reads the
    /// `n` output bytes.
    fn run_passes(
        &mut self,
        gpu: &GpuDevice,
        passes: &[(Params, Dispatch)],
        n: usize,
    ) -> Result<Vec<u8>, String> {
        let blocks: Vec<Vec<u8>> = passes.iter().map(|(p, _)| p.bytes()).collect();
        let dispatches: Vec<Dispatch> = passes.iter().map(|(_, d)| *d).collect();
        let read = self
            .kernel
            .run_blocks(gpu, STAGE, &blocks, &dispatches, &[(DST, n)])?;
        Ok(read.into_iter().next().unwrap_or_default())
    }

    /// The passes counting `kind` pixels into `level[base]`.
    fn count(base: Params, kind: u32, n: usize, at: usize) -> [(Params, Dispatch); 2] {
        let mut p = base;
        p.size[3] = kind;
        p.args = [at as u32, n.div_ceil(256) as u32, 0, 0];
        [
            (p, dispatch(COUNT_PIXELS, groups(n, 256))),
            (p, dispatch(COUNT_REDUCE, 1)),
        ]
    }

    /// `DistanceTransform::apply_metric`: per pixel the distance to the
    /// nearest zero, capped at 255 (`L2` rounded); `SignedL2Bias128`
    /// 128 minus the distance to the nearest on pixel off the mask, 128
    /// plus the distance to the nearest zero on it.
    pub fn distance_transform(
        &mut self,
        gpu: &GpuDevice,
        metric: DistanceMetric,
        width: usize,
        height: usize,
        mask: &[u8],
    ) -> Result<Vec<u8>, String> {
        let code = match metric {
            DistanceMetric::L1 => METRIC_L1,
            DistanceMetric::Chessboard => METRIC_CHESSBOARD,
            DistanceMetric::L2 => METRIC_L2,
            DistanceMetric::SignedL2Bias128 => METRIC_SIGNED,
        };
        self.distance(gpu, Params::new(width, height, code), mask, false)
    }

    /// `WatershedPrep` (exact L2): 255 where the squared distance to the
    /// nearest zero reaches the cutoff `d^2 - d + 1` of `min_seed_distance`
    /// `d`, by the CPU op's rule.
    pub fn watershed_seeds(
        &mut self,
        gpu: &GpuDevice,
        min_seed_distance: u8,
        width: usize,
        height: usize,
        mask: &[u8],
    ) -> Result<Vec<u8>, String> {
        let d = u32::from(min_seed_distance);
        let cutoff = (d * d).saturating_sub(d) + 1;
        let mut params = Params::new(width, height, METRIC_WATERSHED);
        params.args = [cutoff, 0, 0, 0];
        if d == 0 {
            params.args[1] = 1;
        } else if cutoff > 255 {
            params.args[1] = 2;
        }
        self.distance(gpu, params, mask, params.args[1] == 2)
    }

    fn distance(
        &mut self,
        gpu: &GpuDevice,
        params: Params,
        mask: &[u8],
        count_zeros: bool,
    ) -> Result<Vec<u8>, String> {
        let (width, height) = (params.size[0] as usize, params.size[1] as usize);
        check_len("mask", mask, width, height)?;
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        self.kernel.write(gpu, SRC, mask)?;
        self.kernel
            .reserve(gpu, DST, n.next_multiple_of(4) as u64)?;
        self.kernel.reserve(gpu, PLANE3, 4 * n as u64)?;
        self.kernel.reserve(gpu, PLANE4, 4 * n as u64)?;
        self.kernel
            .reserve(gpu, LEVEL, 4 * (2 + n.div_ceil(256)) as u64)?;
        let mut passes = Vec::new();
        if count_zeros {
            passes.extend(Self::count(params, COUNT_ZERO, n, 0));
        }
        passes.push((params, dispatch(ROW_DISTANCES, groups(n, 64))));
        passes.push((
            params,
            dispatch(DISTANCE_COLUMNS, groups(n.div_ceil(4), 64)),
        ));
        self.run_passes(gpu, &passes, n)
    }

    /// `Skeletonize`: iterative morphology (the union of each erosion less
    /// its opening, the centred rectangle for a mask with no zero) or
    /// Zhang-Suen thinning to its fixed point; 0 or 255.
    pub fn skeletonize(
        &mut self,
        gpu: &GpuDevice,
        algorithm: SkeletonizeAlgorithm,
        width: usize,
        height: usize,
        mask: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len("mask", mask, width, height)?;
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        let code = match algorithm {
            SkeletonizeAlgorithm::IterativeMorphology => SKELETON_LANTUEJOUL,
            SkeletonizeAlgorithm::ZhangSuenThinning => SKELETON_ZHANG_SUEN,
        };
        self.kernel.write(gpu, SRC, mask)?;
        self.kernel
            .reserve(gpu, DST, n.next_multiple_of(4) as u64)?;
        self.kernel.reserve(gpu, PLANE3, 4 * n as u64)?;
        self.kernel.reserve(gpu, BUF6, 4 * n as u64)?;
        self.kernel.reserve(gpu, BUF7, 4 * n as u64)?;
        let g256 = n.div_ceil(256);
        // Flags per step of a batch, then the zero count.
        let steps = if code == SKELETON_LANTUEJOUL {
            BATCH
        } else {
            2 * BATCH
        };
        let count_at = steps * g256;
        self.kernel
            .reserve(gpu, LEVEL, 4 * (count_at + 2 + g256) as u64)?;
        let base = Params::new(width, height, code);
        let mut blocks: Vec<Vec<u8>> = vec![base.bytes()];
        let mut dispatches = vec![dispatch(SKELETON_INIT, groups(n, 64))];
        let mut step = 0usize;
        loop {
            for s in 0..steps {
                let mut p = base;
                p.extra = [(step % 2) as u32, (s * g256) as u32, 0, 0];
                if code == SKELETON_LANTUEJOUL {
                    blocks.push(p.bytes());
                    dispatches.push(dispatch(LANTUEJOUL_ERODE, g256 as u32));
                    blocks.push(p.bytes());
                    dispatches.push(dispatch(LANTUEJOUL_ACCUMULATE, groups(n, 64)));
                } else {
                    p.args[0] = (s % 2) as u32;
                    blocks.push(p.bytes());
                    dispatches.push(dispatch(ZHANG_SUEN, g256 as u32));
                }
                step += 1;
            }
            let read = self.kernel.run_blocks(
                gpu,
                STAGE,
                &blocks,
                &dispatches,
                &[(LEVEL, 4 * steps * g256)],
            )?;
            blocks.clear();
            dispatches.clear();
            let flags: Vec<u32> = bytes_u32(&read[0]).collect();
            // Iterative morphology ends once an erosion leaves nothing;
            // Zhang-Suen once a whole iteration deletes nothing.
            let last = if code == SKELETON_LANTUEJOUL {
                &flags[(steps - 1) * g256..]
            } else {
                &flags[(steps - 2) * g256..]
            };
            if last.iter().all(|&f| f == 0) {
                break;
            }
        }
        let mut emit = base;
        emit.extra[3] = count_at as u32;
        let mut passes = Vec::new();
        passes.extend(Self::count(emit, COUNT_ZERO, n, count_at));
        passes.push((emit, dispatch(SKELETON_EMIT, groups(n.div_ceil(4), 64))));
        self.run_passes(gpu, &passes, n)
    }

    fn flood(
        &mut self,
        gpu: &GpuDevice,
        params: Params,
        mask: &[u8],
        luma: Option<&[u8]>,
    ) -> Result<Vec<u8>, String> {
        let (width, height) = (params.size[0] as usize, params.size[1] as usize);
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        self.kernel.write(gpu, SRC, mask)?;
        if let Some(luma) = luma {
            self.kernel.write(gpu, SRC2, luma)?;
        }
        self.kernel
            .reserve(gpu, DST, n.next_multiple_of(4) as u64)?;
        self.kernel.reserve(gpu, BUF6, 4 * n as u64)?;
        self.kernel.reserve(gpu, BUF7, 4 * n as u64)?;
        let tiles = width.div_ceil(SIDE) * height.div_ceil(SIDE);
        self.kernel.reserve(
            gpu,
            LEVEL,
            4 * (super::mask_threshold::PASSES * tiles) as u64,
        )?;
        let pass = |p: usize| {
            let mut block = params;
            block.extra = [(p % 2) as u32, (p * tiles) as u32, 4, 0];
            block.bytes()
        };
        propagate(
            &mut self.kernel,
            gpu,
            (params.bytes(), FLOOD_CLASSIFY, groups(n, 64)),
            PROPAGATE,
            tiles,
            pass,
        )?;
        self.run_passes(
            gpu,
            &[(params, dispatch(FLOOD_EMIT, groups(n.div_ceil(4), 64)))],
            n,
        )
    }

    /// `HoleFill`: the zeros not 4-connected to the border set to 255.
    pub fn fill_holes(
        &mut self,
        gpu: &GpuDevice,
        width: usize,
        height: usize,
        mask: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len("mask", mask, width, height)?;
        self.flood(gpu, Params::new(width, height, FLOOD_HOLES), mask, None)
    }

    /// `BorderClear`: the on pixels 4-connected to the border set to 0.
    pub fn clear_border(
        &mut self,
        gpu: &GpuDevice,
        width: usize,
        height: usize,
        mask: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len("mask", mask, width, height)?;
        self.flood(gpu, Params::new(width, height, FLOOD_BORDER), mask, None)
    }

    /// `SeededFloodFill::apply`: the seed's 4-connected region of its state
    /// set to `fill` (0, or 255 for any other value); nothing when the
    /// seed's state is already the fill's.
    pub fn flood_fill(
        &mut self,
        gpu: &GpuDevice,
        fill: u8,
        seed: (u32, u32),
        width: usize,
        height: usize,
        mask: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len("mask", mask, width, height)?;
        let mut params = Params::new(width, height, FLOOD_SEEDED);
        params.args = [
            seed_index(seed, width, height)?,
            0,
            if fill == 0 { 0 } else { 255 },
            0,
        ];
        self.flood(gpu, params, mask, None)
    }

    fn output_code(mode: FloodFillOutputMode) -> u32 {
        match mode {
            FloodFillOutputMode::Fill { value: 0 } => OUT_ZERO,
            FloodFillOutputMode::Fill { .. } | FloodFillOutputMode::Mask => OUT_MASK,
            FloodFillOutputMode::Copy => OUT_COPY,
        }
    }

    /// `SeededFloodFill::apply_output`: the seed's 4-connected region of
    /// its state written by `mode` (255, the mask, or 0), 0 elsewhere.
    pub fn flood_fill_output(
        &mut self,
        gpu: &GpuDevice,
        mode: FloodFillOutputMode,
        seed: (u32, u32),
        width: usize,
        height: usize,
        mask: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len("mask", mask, width, height)?;
        let mut params = Params::new(width, height, FLOOD_MASK_OUTPUT);
        params.args = [
            seed_index(seed, width, height)?,
            0,
            Self::output_code(mode),
            0,
        ];
        self.flood(gpu, params, mask, None)
    }

    /// `ToleranceLumaFloodFill`: the seed's 4-connected region of luma
    /// within `tolerance` of the seed's, written by `mode` (255, the luma,
    /// or 0), 0 elsewhere.
    #[allow(clippy::too_many_arguments)]
    pub fn flood_fill_luma(
        &mut self,
        gpu: &GpuDevice,
        tolerance: u8,
        mode: FloodFillOutputMode,
        seed: (u32, u32),
        width: usize,
        height: usize,
        luma: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len("luma", luma, width, height)?;
        let mut params = Params::new(width, height, FLOOD_LUMA);
        params.args = [
            seed_index(seed, width, height)?,
            u32::from(tolerance),
            Self::output_code(mode),
            0,
        ];
        self.flood(gpu, params, luma, Some(luma))
    }

    fn window(
        &mut self,
        gpu: &GpuDevice,
        rule: u32,
        config: NeighborhoodConfig,
        width: usize,
        height: usize,
        mask: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len("mask", mask, width, height)?;
        let n = width * height;
        if n == 0 || config.radius == 0 {
            return Ok(mask.to_vec());
        }
        self.kernel.write(gpu, SRC, mask)?;
        self.kernel
            .reserve(gpu, DST, n.next_multiple_of(4) as u64)?;
        self.kernel.reserve(gpu, PLANE3, 4 * n as u64)?;
        let mut params = Params::new(width, height, rule);
        params.args = [config.radius, config.threshold, 0, 0];
        self.run_passes(
            gpu,
            &[
                (params, dispatch(COUNT_COLUMNS, groups(n, 64))),
                (params, dispatch(WINDOW_RULE, groups(n.div_ceil(4), 64))),
            ],
            n,
        )
    }

    /// `MajorityFilter`: 255 where the clipped window holds at least the
    /// threshold's on pixels (0: half its area plus one), else 0; radius 0
    /// leaves the mask.
    pub fn majority(
        &mut self,
        gpu: &GpuDevice,
        config: NeighborhoodConfig,
        width: usize,
        height: usize,
        mask: &[u8],
    ) -> Result<Vec<u8>, String> {
        self.window(gpu, WINDOW_MAJORITY, config, width, height, mask)
    }

    /// `SparsePruner`: an on pixel whose clipped window holds at most
    /// `max(threshold, 1)` on pixels turns 0; radius 0 leaves the mask.
    pub fn prune(
        &mut self,
        gpu: &GpuDevice,
        config: NeighborhoodConfig,
        width: usize,
        height: usize,
        mask: &[u8],
    ) -> Result<Vec<u8>, String> {
        self.window(gpu, WINDOW_PRUNE, config, width, height, mask)
    }

    /// `GradientGate`, the CPU op's rule: mask pixels where the gradient of
    /// the luma thresholded at level 0 (every pixel on) is under
    /// `min_gradient` turn 0; radius 0 or `min_gradient` 0 leave the mask.
    /// The luma is checked, not read: that threshold keeps every pixel.
    pub fn gradient_gate(
        &mut self,
        gpu: &GpuDevice,
        config: GradientGateConfig,
        width: usize,
        height: usize,
        mask: &[u8],
        luma: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len("mask", mask, width, height)?;
        check_len("luma", luma, width, height)?;
        let n = width * height;
        if n == 0 || config.radius == 0 || config.min_gradient == 0 {
            return Ok(mask.to_vec());
        }
        self.kernel.write(gpu, SRC, mask)?;
        self.kernel
            .reserve(gpu, DST, n.next_multiple_of(4) as u64)?;
        let mut params = Params::new(width, height, 0);
        params.args = [config.radius as u32, u32::from(config.min_gradient), 0, 0];
        self.run_passes(
            gpu,
            &[(params, dispatch(GRADIENT_GATE, groups(n.div_ceil(4), 64)))],
            n,
        )
    }

    /// `MaskDownscale`: per output pixel the floor mean of its `factor`
    /// block; the output is `max(1, width / factor)` by
    /// `max(1, height / factor)`, returned with its size.
    pub fn downscale(
        &mut self,
        gpu: &GpuDevice,
        factor: u32,
        width: usize,
        height: usize,
        mask: &[u8],
    ) -> Result<(usize, usize, Vec<u8>), String> {
        check_len("mask", mask, width, height)?;
        if factor == 0 {
            return Err("mask filters: the downscale factor is 0".into());
        }
        let f = factor as usize;
        let (ow, oh) = ((width / f).max(1), (height / f).max(1));
        if width * height == 0 {
            return Ok((ow, oh, vec![0; ow * oh]));
        }
        let m = ow * oh;
        self.kernel.write(gpu, SRC, mask)?;
        self.kernel
            .reserve(gpu, DST, m.next_multiple_of(4) as u64)?;
        let mut params = Params::new(width, height, 0);
        params.args = [factor, ow as u32, oh as u32, 0];
        let out = self.run_passes(
            gpu,
            &[(params, dispatch(DOWNSCALE, groups(m.div_ceil(4), 64)))],
            m,
        )?;
        Ok((ow, oh, out))
    }

    /// `MaskSparseApply`: `mask` with `value` (0, or 255 for any other
    /// value) where `selection` is on.
    pub fn sparse_apply(
        &mut self,
        gpu: &GpuDevice,
        value: u8,
        width: usize,
        height: usize,
        selection: &[u8],
        mask: &[u8],
    ) -> Result<Vec<u8>, String> {
        check_len("selection", selection, width, height)?;
        check_len("mask", mask, width, height)?;
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        self.kernel.write(gpu, SRC, mask)?;
        self.kernel.write(gpu, SRC2, selection)?;
        self.kernel
            .reserve(gpu, DST, n.next_multiple_of(4) as u64)?;
        let mut params = Params::new(width, height, 0);
        params.args[0] = if value == 0 { 0 } else { 255 };
        self.run_passes(
            gpu,
            &[(params, dispatch(SPARSE_APPLY, groups(n.div_ceil(4), 64)))],
            n,
        )
    }
}
