//! `motion.pixels` on the GPU (`shaders/motion.wgsl`): eidos-motion's pixel
//! ops over whole images, each the CPU op's rule exactly: the luma pair ops
//! (absolute difference, the mode difference with its neighbour cleanup, the
//! one-pass hysteresis difference) on any luma layout of a pair, with the
//! region of interest; the running-average and running-variance background
//! models (unfused f32, `exact.wgsl`, kept in GPU buffers between frames);
//! the scene-change statistics; the motion highlight; the heat map fade and
//! trail; and the connected regions, whose labels come from per-tile min-label
//! propagation to a fixed point (the area and bounds table is folded from the
//! labels on the host, a linear pass). Images are tight (stride the width
//! times the bytes per pixel) and masks and heat maps come back tight.
//! `tests/backend_conformance.rs` holds every one to the eidos-motion op,
//! byte for byte; written, untested on board.

use eidos_frame::{FrameRoi, LumaSourceKind, PackedChannels};
use eidos_mask::{Component, Components};
use eidos_motion::{
    BackgroundShadowPolicy, BackgroundUpdatePolicy, DifferenceMode, FrameDifferenceConfig,
    HighlightColor, MotionHighlightBlendMode, RunningAverageBackgroundConfig,
    RunningVarianceBackgroundConfig, SceneChangeConfig, SceneChangeMode, SceneChangeReport,
    SceneChangeScore, ThresholdDifferenceConfig,
};

use super::GpuDevice;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32};
use super::mask_threshold::{PASSES, SIDE, propagate};

const SOURCE: &str = concat!(
    include_str!("shaders/exact.wgsl"),
    include_str!("shaders/motion.wgsl")
);

const SRC: usize = 0;
const SRC2: usize = 1;
const DST: usize = 2;
const PLANE3: usize = 3;
const PLANE4: usize = 4;
const LEVEL: usize = 5;
const BUF6: usize = 6;
const BUF7: usize = 7;

const PAIR_BYTES: usize = 0;
const CLEANUP: usize = 1;
const HYSTERESIS: usize = 2;
const FADE: usize = 3;
const TRAIL: usize = 4;
const HIGHLIGHT: usize = 5;
const SCENE_STATS: usize = 6;
const REGION_CLASSIFY: usize = 7;
const LABEL_TILE: usize = 8;

const SEED_MODEL: usize = 0;
const UPDATE_AVERAGE: usize = 1;
const UPDATE_VARIANCE: usize = 2;

// The shader's codes.
const OP_ABS: u32 = 0;
const OP_EXCEEDS: u32 = 1;
const OP_STATES: u32 = 2;
const NONE: u32 = u32::MAX;

const PARAMS_LEN: u64 = 128;
const SCENE_BLOCK: usize = 1024;
const STAT_WORDS: usize = 20;

/// A previous or current frame's luma as the CPU's `LumaSource` reads it:
/// `data` is tight, `width * height` pixels of `kind` (for
/// [`LumaSourceKind::Nv12`] the Y plane alone).
#[derive(Clone, Copy, Debug)]
pub struct LumaImage<'a> {
    pub kind: LumaSourceKind,
    pub data: &'a [u8],
}

fn packed_layout(channels: PackedChannels) -> [u32; 4] {
    match channels {
        PackedChannels::Rgb => [3, 0, 1, 2],
        PackedChannels::Bgr => [3, 2, 1, 0],
        PackedChannels::Rgba => [4, 0, 1, 2],
        PackedChannels::Bgra => [4, 2, 1, 0],
    }
}

/// A luma layout as the shader reads it: bytes per pixel, then the red,
/// green and blue offsets, or the luma offset alone with green [`NONE`].
pub(super) fn luma_layout(kind: LumaSourceKind) -> [u32; 4] {
    match kind {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => [1, 0, NONE, 0],
        LumaSourceKind::Yuyv => [2, 0, NONE, 0],
        LumaSourceKind::Uyvy => [2, 1, NONE, 0],
        LumaSourceKind::PackedColor(channels) => packed_layout(channels),
    }
}

/// The uniform block (see the shader's `Params`).
#[derive(Clone, Copy)]
struct Params {
    size: [u32; 4],
    first: [u32; 4],
    second: [u32; 4],
    args: [u32; 4],
    roi: [u32; 4],
    extra: [u32; 4],
    fargs: [f32; 4],
    more: [f32; 4],
}

impl Params {
    fn new(width: usize, height: usize, words: usize, op: u32) -> Self {
        Self {
            size: [width as u32, height as u32, words as u32, op],
            first: [1, 0, NONE, 0],
            second: [1, 0, NONE, 0],
            args: [0; 4],
            roi: [0, 0, width as u32, height as u32],
            extra: [0; 4],
            fargs: [0.0; 4],
            more: [0.0; 4],
        }
    }

    fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(PARAMS_LEN as usize);
        for v in [
            self.size,
            self.first,
            self.second,
            self.args,
            self.roi,
            self.extra,
        ]
        .iter()
        .flatten()
        {
            out.extend(v.to_le_bytes());
        }
        for v in self.fargs.iter().chain(&self.more) {
            out.extend(v.to_le_bytes());
        }
        out
    }
}

fn check_len(name: &str, data: &[u8], len: usize) -> Result<(), String> {
    if data.len() == len {
        Ok(())
    } else {
        Err(format!(
            "motion: {name} holds {} bytes, not {len}",
            data.len()
        ))
    }
}

fn check_luma(name: &str, image: LumaImage<'_>, w: usize, h: usize) -> Result<(), String> {
    let bpp = luma_layout(image.kind)[0] as usize;
    check_len(name, image.data, w * h * bpp)
}

fn groups(items: usize, size: usize) -> u32 {
    items.div_ceil(size).max(1) as u32
}

/// `roi` clipped to the image as the CPU's rows clip it, or the whole image.
fn roi_bounds(roi: Option<FrameRoi>, width: usize, height: usize) -> [u32; 4] {
    let (w, h) = (width as u32, height as u32);
    match roi {
        Some(r) => [
            r.x.min(w),
            r.y.min(h),
            r.x.saturating_add(r.width).min(w),
            r.y.saturating_add(r.height).min(h),
        ],
        None => [0, 0, w, h],
    }
}

fn mode_code(mode: DifferenceMode) -> u32 {
    match mode {
        DifferenceMode::Absolute => 0,
        DifferenceMode::CurrentBrighter => 1,
        DifferenceMode::CurrentDarker => 2,
    }
}

/// The pixel ops of `motion.pixels` with their buffers, kept across calls
/// (the background models are [`GpuRunningAverage`] and
/// [`GpuRunningVariance`], each its own state).
pub struct GpuMotion {
    kernel: ComputeKernel,
    /// Component index by label, reused between region calls.
    index_of: Vec<u32>,
}

impl GpuMotion {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.motion.pixels",
                SOURCE,
                &[
                    ("pair_bytes", &[SRC, SRC2, DST, PLANE3]),
                    ("cleanup", &[DST, PLANE3]),
                    ("hysteresis", &[DST, PLANE3]),
                    ("fade", &[SRC, DST]),
                    ("trail", &[SRC, SRC2, DST]),
                    ("highlight", &[SRC, SRC2, DST]),
                    ("scene_stats", &[SRC, SRC2, PLANE4]),
                    ("region_classify", &[SRC, BUF6]),
                    ("label_tile", &[LEVEL, BUF6, BUF7]),
                ],
                PARAMS_LEN,
                9,
            )?,
            index_of: Vec::new(),
        })
    }

    /// The pair pass (`first` previous, `second` current), then `second_pass`
    /// when given, reading the output.
    #[allow(clippy::too_many_arguments)]
    fn run_pair(
        &mut self,
        gpu: &GpuDevice,
        params: &mut Params,
        prev: LumaImage<'_>,
        current: LumaImage<'_>,
        width: usize,
        height: usize,
        second_pass: Option<usize>,
    ) -> Result<Vec<u8>, String> {
        check_luma("previous frame", prev, width, height)?;
        check_luma("current frame", current, width, height)?;
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        params.first = luma_layout(prev.kind);
        params.second = luma_layout(current.kind);
        params.args[3] = u32::from(second_pass.is_some());
        self.kernel.write(gpu, SRC, prev.data)?;
        self.kernel.write(gpu, SRC2, current.data)?;
        let words = n.div_ceil(4);
        self.kernel.reserve(gpu, DST, words as u64 * 4)?;
        self.kernel.reserve(gpu, PLANE3, words as u64 * 4)?;
        let pair = Dispatch {
            entry: PAIR_BYTES,
            groups: groups(words, 64),
        };
        let second = second_pass.map(|entry| Dispatch {
            entry,
            groups: groups(words, 64),
        });
        let dispatches: Vec<Dispatch> = core::iter::once(pair).chain(second).collect();
        let read = self
            .kernel
            .run(gpu, &params.bytes(), &dispatches, &[(DST, n)])?;
        Ok(read.into_iter().next().unwrap_or_default())
    }

    /// `AbsoluteDifference::apply` (`roi` `None`) or `apply_roi`: `|current -
    /// previous|`, zero outside the region.
    pub fn absolute_difference(
        &mut self,
        gpu: &GpuDevice,
        prev: LumaImage<'_>,
        current: LumaImage<'_>,
        width: usize,
        height: usize,
        roi: Option<FrameRoi>,
    ) -> Result<Vec<u8>, String> {
        let mut params = Params::new(width, height, (width * height).div_ceil(4), OP_ABS);
        params.roi = roi_bounds(roi, width, height);
        self.run_pair(gpu, &mut params, prev, current, width, height, None)
    }

    /// `FrameDifference::apply` (`roi` `None`) or `apply_roi`: 255 where the
    /// mode's delta exceeds the threshold; the cleanup runs on the whole
    /// frame only, as on the CPU.
    pub fn difference(
        &mut self,
        gpu: &GpuDevice,
        config: FrameDifferenceConfig,
        prev: LumaImage<'_>,
        current: LumaImage<'_>,
        width: usize,
        height: usize,
        roi: Option<FrameRoi>,
    ) -> Result<Vec<u8>, String> {
        let mut params = Params::new(width, height, (width * height).div_ceil(4), OP_EXCEEDS);
        params.args[0] = mode_code(config.mode);
        params.args[1] = u32::from(config.threshold);
        params.roi = roi_bounds(roi, width, height);
        let second = match (roi, config.cleanup) {
            (None, Some(cleanup)) => {
                params.args[2] = u32::from(cleanup.min_neighbors);
                Some(CLEANUP)
            }
            _ => None,
        };
        self.run_pair(gpu, &mut params, prev, current, width, height, second)
    }

    /// `ThresholdDifference::apply`: one 3x3 hysteresis pass over the delta
    /// states.
    pub fn threshold_difference(
        &mut self,
        gpu: &GpuDevice,
        config: ThresholdDifferenceConfig,
        prev: LumaImage<'_>,
        current: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        if config.low > config.high {
            return Err("threshold-difference low threshold exceeds high threshold".into());
        }
        let mut params = Params::new(width, height, (width * height).div_ceil(4), OP_STATES);
        params.args[0] = u32::from(config.low);
        params.args[1] = u32::from(config.high);
        self.run_pair(
            gpu,
            &mut params,
            prev,
            current,
            width,
            height,
            Some(HYSTERESIS),
        )
    }

    /// One image in, one image of the same length out.
    fn byte_op(
        &mut self,
        gpu: &GpuDevice,
        params: &Params,
        entry: usize,
        src: &[u8],
        src2: Option<&[u8]>,
        out: usize,
    ) -> Result<Vec<u8>, String> {
        if out == 0 {
            return Ok(Vec::new());
        }
        self.kernel.write(gpu, SRC, src)?;
        if let Some(src2) = src2 {
            self.kernel.write(gpu, SRC2, src2)?;
        }
        let words = out.div_ceil(4);
        self.kernel.reserve(gpu, DST, words as u64 * 4)?;
        let read = self.kernel.run(
            gpu,
            &params.bytes(),
            &[Dispatch {
                entry,
                groups: groups(words, 64),
            }],
            &[(DST, out)],
        )?;
        Ok(read.into_iter().next().unwrap_or_default())
    }

    /// `HeatMapFade::apply`: every heat byte less `decay`, saturating.
    pub fn heat_map_fade(
        &mut self,
        gpu: &GpuDevice,
        decay: u8,
        width: usize,
        height: usize,
        heat: &[u8],
    ) -> Result<Vec<u8>, String> {
        let n = width * height;
        check_len("heat map", heat, n)?;
        let mut params = Params::new(width, height, n.div_ceil(4), 0);
        params.args[0] = u32::from(decay);
        self.byte_op(gpu, &params, FADE, heat, None, n)
    }

    /// `MotionTrail::apply`: each heat byte plus `active_increment` where the
    /// mask is on, else less `inactive_decay`, saturating.
    #[allow(clippy::too_many_arguments)]
    pub fn motion_trail(
        &mut self,
        gpu: &GpuDevice,
        active_increment: u8,
        inactive_decay: u8,
        width: usize,
        height: usize,
        heat: &[u8],
        mask: &[u8],
    ) -> Result<Vec<u8>, String> {
        let n = width * height;
        check_len("heat map", heat, n)?;
        check_len("mask", mask, n)?;
        let mut params = Params::new(width, height, n.div_ceil(4), 0);
        params.args[0] = u32::from(active_increment);
        params.args[1] = u32::from(inactive_decay);
        self.byte_op(gpu, &params, TRAIL, heat, Some(mask), n)
    }

    /// `MotionHighlighter`: the colour channels of masked pixels blended
    /// with `color` under `blend`; alpha and the rest of the frame kept.
    #[allow(clippy::too_many_arguments)]
    pub fn highlight(
        &mut self,
        gpu: &GpuDevice,
        color: HighlightColor,
        blend: MotionHighlightBlendMode,
        channels: PackedChannels,
        width: usize,
        height: usize,
        frame: &[u8],
        mask: &[u8],
    ) -> Result<Vec<u8>, String> {
        let bpp = channels.bytes_per_pixel();
        let out = width * height * bpp;
        check_len("frame", frame, out)?;
        check_len("mask", mask, width * height)?;
        let mut params = Params::new(width, height, out.div_ceil(4), 0);
        params.first = packed_layout(channels);
        params.args = [
            u32::from(color.r),
            u32::from(color.g),
            u32::from(color.b),
            match blend {
                MotionHighlightBlendMode::Replace => 0,
                MotionHighlightBlendMode::SourceOver => 1,
                MotionHighlightBlendMode::Additive => 2,
            },
        ];
        self.byte_op(gpu, &params, HIGHLIGHT, frame, Some(mask), out)
    }

    /// The statistics of every block of a pair.
    fn scene_stats(
        &mut self,
        gpu: &GpuDevice,
        threshold: u8,
        prev: LumaImage<'_>,
        current: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<SceneStats, String> {
        check_luma("previous frame", prev, width, height)?;
        check_luma("current frame", current, width, height)?;
        let n = width * height;
        let mut stats = SceneStats::default();
        if n == 0 {
            return Ok(stats);
        }
        let mut params = Params::new(width, height, 0, 0);
        params.first = luma_layout(prev.kind);
        params.second = luma_layout(current.kind);
        params.args[0] = u32::from(threshold);
        self.kernel.write(gpu, SRC, prev.data)?;
        self.kernel.write(gpu, SRC2, current.data)?;
        let blocks = n.div_ceil(SCENE_BLOCK);
        let len = 4 * STAT_WORDS * blocks;
        self.kernel.reserve(gpu, PLANE4, len as u64)?;
        let read = self.kernel.run(
            gpu,
            &params.bytes(),
            &[Dispatch {
                entry: SCENE_STATS,
                groups: groups(blocks, 64),
            }],
            &[(PLANE4, len)],
        )?;
        let words: Vec<u32> = bytes_u32(&read[0]).collect();
        for block in words.as_chunks::<STAT_WORDS>().0 {
            stats.changed += u64::from(block[0]);
            stats.high += u64::from(block[1]);
            stats.delta_sum += u64::from(block[2]);
            stats.largest = stats.largest.max(block[3] as u8);
            for (total, count) in stats.histogram.iter_mut().zip(&block[4..]) {
                *total += *count as usize;
            }
        }
        Ok(stats)
    }

    /// `SceneChangeScorer::score` in the configured mode.
    pub fn scene_score(
        &mut self,
        gpu: &GpuDevice,
        config: SceneChangeConfig,
        prev: LumaImage<'_>,
        current: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<SceneChangeScore, String> {
        let stats = self.scene_stats(gpu, config.threshold, prev, current, width, height)?;
        let mut score = scene_score_of(&stats, width, height);
        if config.mode == SceneChangeMode::SumOnly {
            score.changed_pixels = 0;
            score.changed_fraction = 0.0;
            score.max_delta = 0;
            score.high_delta_pixels = 0;
        }
        Ok(score)
    }

    /// `SceneChangeScorer::report`: the score and the delta histogram.
    pub fn scene_report(
        &mut self,
        gpu: &GpuDevice,
        config: SceneChangeConfig,
        prev: LumaImage<'_>,
        current: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<SceneChangeReport, String> {
        let stats = self.scene_stats(gpu, config.threshold, prev, current, width, height)?;
        Ok(SceneChangeReport {
            score: scene_score_of(&stats, width, height),
            histogram: stats.histogram,
        })
    }

    /// `MotionRegionExtractor::apply`: the mask's 4-connected regions into
    /// `output`, in the CPU's order (each by its first pixel in raster
    /// order).
    pub fn regions(
        &mut self,
        gpu: &GpuDevice,
        width: usize,
        height: usize,
        mask: &[u8],
        output: &mut Components,
    ) -> Result<(), String> {
        check_len("mask", mask, width * height)?;
        output.items.clear();
        let n = width * height;
        if n == 0 {
            return Ok(());
        }
        self.kernel.write(gpu, SRC, mask)?;
        let tiles = width.div_ceil(SIDE) * height.div_ceil(SIDE);
        self.kernel.reserve(gpu, BUF6, 4 * n as u64)?;
        self.kernel.reserve(gpu, BUF7, 4 * n as u64)?;
        self.kernel
            .reserve(gpu, LEVEL, (4 * PASSES * tiles) as u64)?;
        let base = Params::new(width, height, 0, 0);
        let pass = |p: usize| {
            let mut params = base;
            params.extra[0] = (p % 2) as u32;
            params.extra[1] = (p * tiles) as u32;
            params.bytes()
        };
        propagate(
            &mut self.kernel,
            gpu,
            (base.bytes(), REGION_CLASSIFY, groups(n, 64)),
            LABEL_TILE,
            tiles,
            pass,
        )?;
        let read = self.kernel.run(gpu, &base.bytes(), &[], &[(BUF6, 4 * n)])?;
        self.index_of.clear();
        self.index_of.resize(n + 1, u32::MAX);
        for (i, label) in bytes_u32(&read[0]).enumerate() {
            if label == 0 {
                continue;
            }
            let (x, y) = ((i % width) as u32, (i / width) as u32);
            let slot = &mut self.index_of[label as usize];
            if *slot == u32::MAX {
                *slot = output.items.len() as u32;
                output.items.push(Component {
                    label: output.items.len() as u32 + 1,
                    area: 0,
                    min_x: x,
                    min_y: y,
                    max_x: x,
                    max_y: y,
                });
            }
            let component = &mut output.items[*slot as usize];
            component.area = component.area.saturating_add(1);
            component.min_x = component.min_x.min(x);
            component.min_y = component.min_y.min(y);
            component.max_x = component.max_x.max(x);
            component.max_y = component.max_y.max(y);
        }
        Ok(())
    }
}

/// The scene statistics of a pair, folded from the block results.
#[derive(Default)]
struct SceneStats {
    changed: u64,
    high: u64,
    delta_sum: u64,
    largest: u8,
    histogram: [usize; 16],
}

fn scene_score_of(stats: &SceneStats, width: usize, height: usize) -> SceneChangeScore {
    let total_pixels = width * height;
    let changed_fraction = if total_pixels == 0 {
        0.0
    } else {
        stats.changed as f32 / total_pixels as f32
    };
    let mean_abs_delta = if total_pixels == 0 {
        0.0
    } else {
        stats.delta_sum as f32 / total_pixels as f32
    };
    SceneChangeScore {
        width,
        height,
        total_pixels,
        changed_pixels: stats.changed as usize,
        changed_fraction,
        mean_abs_delta,
        normalized_score: mean_abs_delta / 255.0,
        max_delta: stats.largest,
        high_delta_pixels: stats.high as usize,
    }
}

fn update_code(policy: BackgroundUpdatePolicy) -> u32 {
    match policy {
        BackgroundUpdatePolicy::AdaptAlways => 0,
        BackgroundUpdatePolicy::Freeze => 1,
        BackgroundUpdatePolicy::AdaptUnchangedOnly => 2,
    }
}

fn shadow_code(policy: BackgroundShadowPolicy) -> u32 {
    match policy {
        BackgroundShadowPolicy::Disabled => 0,
        BackgroundShadowPolicy::ConservativeDarker => 1,
    }
}

fn check_alpha(alpha: f32, name: &'static str) -> Result<(), String> {
    if alpha.is_finite() && (0.0..=1.0).contains(&alpha) {
        Ok(())
    } else {
        Err(format!(
            "motion background: {name} must be finite and in [0, 1]"
        ))
    }
}

/// The model buffers of one running background: size and frames as the CPU
/// op's own (a new size starts the model over).
struct BackgroundKernel {
    kernel: ComputeKernel,
    width: usize,
    height: usize,
    frames: u64,
}

impl BackgroundKernel {
    fn new(gpu: &GpuDevice, label: &'static str) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                label,
                SOURCE,
                &[
                    ("seed_model", &[SRC, PLANE3, PLANE4]),
                    ("update_average", &[SRC, DST, PLANE3]),
                    ("update_variance", &[SRC, DST, PLANE3, PLANE4]),
                ],
                PARAMS_LEN,
                5,
            )?,
            width: 0,
            height: 0,
            frames: 0,
        })
    }

    /// One frame: seeds the model (the mask stays clear) on the first frame
    /// or a frame of another size, else runs `update`. `params` holds the
    /// update's arguments; `variance` says whether slot 4 is a model.
    fn apply(
        &mut self,
        gpu: &GpuDevice,
        mut params: Params,
        update: usize,
        variance: bool,
        frame: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        check_luma("frame", frame, width, height)?;
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        params.first = luma_layout(frame.kind);
        self.kernel.write(gpu, SRC, frame.data)?;
        self.kernel.reserve(gpu, PLANE3, 4 * n as u64)?;
        if variance {
            self.kernel.reserve(gpu, PLANE4, 4 * n as u64)?;
        }
        self.kernel.reserve(gpu, DST, n.div_ceil(4) as u64 * 4)?;
        if self.frames == 0 || self.width != width || self.height != height {
            let mut seed = params;
            seed.args[0] = u32::from(variance);
            self.kernel.run(
                gpu,
                &seed.bytes(),
                &[Dispatch {
                    entry: SEED_MODEL,
                    groups: groups(n, 64),
                }],
                &[],
            )?;
            self.width = width;
            self.height = height;
            self.frames = 1;
            return Ok(vec![0; n]);
        }
        let read = self.kernel.run(
            gpu,
            &params.bytes(),
            &[Dispatch {
                entry: update,
                groups: groups(n.div_ceil(4), 64),
            }],
            &[(DST, n)],
        )?;
        self.frames += 1;
        Ok(read.into_iter().next().unwrap_or_default())
    }

    /// The model buffer in slot `slot`.
    fn model(&mut self, gpu: &GpuDevice, slot: usize) -> Result<Vec<f32>, String> {
        let n = self.width * self.height;
        if n == 0 {
            return Ok(Vec::new());
        }
        let params = Params::new(self.width, self.height, 0, 0);
        let read = self
            .kernel
            .run(gpu, &params.bytes(), &[], &[(slot, 4 * n)])?;
        Ok(bytes_u32(&read[0]).map(f32::from_bits).collect())
    }
}

/// `RunningAverageBackground` with its model in GPU buffers.
pub struct GpuRunningAverage {
    model: BackgroundKernel,
    config: RunningAverageBackgroundConfig,
}

impl GpuRunningAverage {
    pub fn new(gpu: &GpuDevice, config: RunningAverageBackgroundConfig) -> Result<Self, String> {
        check_alpha(config.alpha, "running-average alpha")?;
        Ok(Self {
            model: BackgroundKernel::new(gpu, "eidos.motion.running_average")?,
            config,
        })
    }

    /// `apply`: the mask of this frame against the model, which it then
    /// updates by the configured policies.
    pub fn apply(
        &mut self,
        gpu: &GpuDevice,
        frame: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        let mut params = Params::new(width, height, 0, 0);
        params.args[1] = update_code(self.config.update_policy);
        params.args[2] = shadow_code(self.config.shadow_policy);
        params.fargs[0] = self.config.alpha;
        params.fargs[2] = f32::from(self.config.threshold);
        self.model
            .apply(gpu, params, UPDATE_AVERAGE, false, frame, width, height)
    }

    /// The model, per pixel, as the CPU op holds it (for its confidence).
    pub fn mean(&mut self, gpu: &GpuDevice) -> Result<Vec<f32>, String> {
        self.model.model(gpu, PLANE3)
    }
}

/// `RunningVarianceBackground` with its model in GPU buffers.
pub struct GpuRunningVariance {
    model: BackgroundKernel,
    config: RunningVarianceBackgroundConfig,
}

impl GpuRunningVariance {
    pub fn new(gpu: &GpuDevice, config: RunningVarianceBackgroundConfig) -> Result<Self, String> {
        check_alpha(config.alpha, "running-variance alpha")?;
        check_alpha(config.variance_alpha, "running-variance variance alpha")?;
        if !config.sigma_threshold.is_finite() || config.sigma_threshold < 0.0 {
            return Err(
                "motion background: sigma threshold must be finite and non-negative".into(),
            );
        }
        if !config.initial_variance.is_finite() || config.initial_variance < 0.0 {
            return Err(
                "motion background: initial variance must be finite and non-negative".into(),
            );
        }
        Ok(Self {
            model: BackgroundKernel::new(gpu, "eidos.motion.running_variance")?,
            config,
        })
    }

    /// `apply`: the mask of this frame against the model, which it then
    /// updates by the configured policies.
    pub fn apply(
        &mut self,
        gpu: &GpuDevice,
        frame: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        let mut params = Params::new(width, height, 0, 0);
        params.args[1] = update_code(self.config.update_policy);
        params.args[2] = shadow_code(self.config.shadow_policy);
        params.fargs = [
            self.config.alpha,
            self.config.variance_alpha,
            f32::from(self.config.threshold),
            self.config.sigma_threshold,
        ];
        params.more[1] = self.config.initial_variance;
        self.model
            .apply(gpu, params, UPDATE_VARIANCE, true, frame, width, height)
    }

    /// The mean per pixel, as the CPU op holds it.
    pub fn mean(&mut self, gpu: &GpuDevice) -> Result<Vec<f32>, String> {
        self.model.model(gpu, PLANE3)
    }

    /// The variance per pixel, as the CPU op holds it.
    pub fn variance(&mut self, gpu: &GpuDevice) -> Result<Vec<f32>, String> {
        self.model.model(gpu, PLANE4)
    }
}
