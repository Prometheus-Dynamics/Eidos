//! The `motion.pixels` cases: each eidos-motion pixel op on frames of every
//! luma layout (the reference and this build's CPU path, tight and strided),
//! and its GPU path (`eidos_daedalus::gpu::GpuMotion` and the background
//! models), byte for byte. Every case lists its inputs once and both paths
//! walk that list, so nothing is skipped on either side. 4:2:2 and 4:2:0
//! layouts exist at even sizes only, so their frames are built at the size
//! rounded up to even.

use eidos_core::{FrameLease, HeatMapFrame, MaskFrame, MotionMask};
use eidos_frame::{FrameRoi, LumaPolicy};
#[cfg(feature = "gpu")]
use eidos_frame::{LumaSourceKind, PackedChannels};
use eidos_mask::Components;
use eidos_motion::{
    AbsoluteDifference, AbsoluteDifferenceArgs, AbsoluteDifferenceRoiArgs, BackgroundShadowPolicy,
    BackgroundUpdatePolicy, DifferenceMode, FrameDifference, FrameDifferenceArgs,
    FrameDifferenceConfig, FrameDifferenceRoiArgs, HeatMapFade, HeatMapFadeArgs, HeatMapFadeConfig,
    HighlightColor, HighlightMotionArgs, HighlightMotionConfig, MotionCleanupConfig,
    MotionHighlightBlendMode, MotionHighlighter, MotionRegionExtractor, MotionTrail,
    MotionTrailArgs, MotionTrailConfig, RunningAverageBackground, RunningAverageBackgroundArgs,
    RunningAverageBackgroundConfig, RunningVarianceBackground, RunningVarianceBackgroundArgs,
    RunningVarianceBackgroundConfig, SceneChangeConfig, SceneChangeMode, SceneChangeReport,
    SceneChangeScore, SceneChangeScorer, ThresholdDifference, ThresholdDifferenceConfig,
};

use super::mask::masks;
use super::{FixtureFormat, FixtureSize, FrameFixture, Input, Output, texture};

#[cfg(feature = "gpu")]
use eidos_daedalus::gpu::{GpuMotion, GpuRunningAverage, GpuRunningVariance, LumaImage};

#[cfg(feature = "gpu")]
type Device = eidos_daedalus::gpu::GpuDevice;

const SIZES: [(usize, usize); 8] = [
    (1, 1),
    (3, 1),
    (1, 5),
    (2, 2),
    (17, 9),
    (64, 1),
    (130, 37),
    (211, 97),
];

pub(super) fn xorshift(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

/// A byte moved by a little or a lot, or kept.
fn perturb(value: u8, seed: &mut u64) -> u8 {
    let r = xorshift(seed);
    match r % 5 {
        0 => value,
        1 => value.saturating_add((r >> 8) as u8 % 24),
        2 => value.saturating_sub((r >> 8) as u8 % 24),
        3 => value.wrapping_add((r >> 8) as u8),
        _ => (r >> 24) as u8,
    }
}

/// Frame pairs: noise and a smooth scene of a blob on a texture, each with a
/// perturbed second frame (`others[0]`).
pub(super) fn motion_inputs() -> Vec<Input> {
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut out = Vec::new();
    for &(w, h) in SIZES.iter().chain(&[(320, 200)]) {
        let noise: Vec<u8> = (0..w * h)
            .map(|_| (xorshift(&mut seed) >> 16) as u8)
            .collect();
        let smooth: Vec<u8> = (0..w * h)
            .map(|i| {
                let (x, y) = ((i % w) as f64, (i / w) as f64);
                (texture(x * 0.7, y * 0.7) * 2.0).clamp(0.0, 255.0) as u8
            })
            .collect();
        for (name, grey) in [("noise", noise), ("scene", smooth)] {
            let other: Vec<u8> = grey.iter().map(|&v| perturb(v, &mut seed)).collect();
            let mut input = Input::grey(format!("{name} {w}x{h}"), w, h, grey);
            input.others.push(other);
            out.push(input);
        }
    }
    out
}

/// A frame layout of the CPU's luma sources.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Layout {
    R8,
    Grey,
    Rgb,
    Bgr,
    Rgba,
    Bgra,
    Yuyv,
    Uyvy,
    Nv12,
}

impl Layout {
    pub(super) fn fixture(self) -> FixtureFormat {
        match self {
            Self::R8 => FixtureFormat::R8,
            Self::Grey => FixtureFormat::Grey,
            Self::Rgb => FixtureFormat::Rgb3,
            Self::Bgr => FixtureFormat::Bgr3,
            Self::Rgba => FixtureFormat::Rgba,
            Self::Bgra => FixtureFormat::Bgra,
            Self::Yuyv => FixtureFormat::Yuyv,
            Self::Uyvy => FixtureFormat::Uyvy,
            Self::Nv12 => FixtureFormat::Nv12,
        }
    }

    #[cfg(feature = "gpu")]
    pub(super) fn kind(self) -> LumaSourceKind {
        match self {
            Self::R8 | Self::Grey => LumaSourceKind::Native,
            Self::Rgb => LumaSourceKind::PackedColor(PackedChannels::Rgb),
            Self::Bgr => LumaSourceKind::PackedColor(PackedChannels::Bgr),
            Self::Rgba => LumaSourceKind::PackedColor(PackedChannels::Rgba),
            Self::Bgra => LumaSourceKind::PackedColor(PackedChannels::Bgra),
            Self::Yuyv => LumaSourceKind::Yuyv,
            Self::Uyvy => LumaSourceKind::Uyvy,
            Self::Nv12 => LumaSourceKind::Nv12,
        }
    }

    /// Bytes per pixel of plane 0.
    pub(super) fn bpp(self) -> usize {
        match self {
            Self::R8 | Self::Grey | Self::Nv12 => 1,
            Self::Yuyv | Self::Uyvy => 2,
            Self::Rgb | Self::Bgr => 3,
            Self::Rgba | Self::Bgra => 4,
        }
    }

    /// The size this layout's frames are built at, for an input `w` x `h`.
    pub(super) fn size(self, w: usize, h: usize) -> (usize, usize) {
        match self {
            Self::Yuyv | Self::Uyvy => (w.next_multiple_of(2), h),
            Self::Nv12 => (w.next_multiple_of(2), h.next_multiple_of(2)),
            _ => (w, h),
        }
    }
}

/// A frame of `layout` with plane 0 rows taken from tight `bytes` and
/// `pad` bytes of stride padding.
pub(super) fn frame_of(layout: Layout, w: usize, h: usize, bytes: &[u8], pad: usize) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize {
        width: w as u32,
        height: h as u32,
    })
    .format(layout.fixture())
    .stride_padding(pad)
    .build()
    .expect("frame");
    let row = w * layout.bpp();
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut r| {
            r.data()[..row].copy_from_slice(&bytes[y * row..(y + 1) * row]);
        });
    frame
}

/// Plane 0 of `frame` tight.
pub(super) fn tight_bytes(frame: &FrameLease, row: usize, h: usize) -> Vec<u8> {
    let rows = frame.visible_rows(0).expect("rows");
    let mut out = Vec::with_capacity(row * h);
    for y in 0..h {
        out.extend_from_slice(&rows.row(y).expect("row").data()[..row]);
    }
    out
}

pub(super) fn grey_of(bytes: &[u8], w: usize, h: usize, pad: usize) -> FrameLease {
    frame_of(Layout::Grey, w, h, bytes, pad)
}

/// A frame pair: layouts, size and tight bytes of plane 0.
#[derive(Clone)]
struct Pair {
    prev_layout: Layout,
    cur_layout: Layout,
    w: usize,
    h: usize,
    prev: Vec<u8>,
    cur: Vec<u8>,
    /// The Native-layout pair of the input, the one the full parameter
    /// sweep runs on.
    full: bool,
}

const PAIR_LAYOUTS: [(Layout, Layout); 14] = [
    (Layout::R8, Layout::R8),
    (Layout::Rgb, Layout::Rgb),
    (Layout::Bgr, Layout::Bgr),
    (Layout::Rgba, Layout::Rgba),
    (Layout::Bgra, Layout::Bgra),
    (Layout::Yuyv, Layout::Yuyv),
    (Layout::Uyvy, Layout::Uyvy),
    (Layout::Nv12, Layout::Nv12),
    (Layout::Grey, Layout::Rgb),
    (Layout::Yuyv, Layout::Grey),
    (Layout::Grey, Layout::Yuyv),
    (Layout::Rgb, Layout::Bgra),
    (Layout::Uyvy, Layout::Grey),
    (Layout::Rgba, Layout::Yuyv),
];

/// Tight plane-0 bytes of `layout`, noise.
pub(super) fn layout_bytes(layout: Layout, w: usize, h: usize, seed: &mut u64) -> Vec<u8> {
    (0..w * h * layout.bpp())
        .map(|_| (xorshift(seed) >> 8) as u8)
        .collect()
}

/// Every pair of an input: its own grey pair, then each layout pair at
/// the layouts' size.
fn pairs(input: &Input) -> Vec<Pair> {
    let mut out = vec![Pair {
        prev_layout: Layout::Grey,
        cur_layout: Layout::Grey,
        w: input.width,
        h: input.height,
        prev: input.grey.clone(),
        cur: input.others[0].clone(),
        full: true,
    }];
    let mut seed = (input.width as u64) << 32 | input.height as u64 | 0x51;
    for (pl, cl) in PAIR_LAYOUTS {
        let (w0, h0) = pl.size(input.width, input.height);
        let (w, h) = cl.size(w0, h0);
        let prev = layout_bytes(pl, w, h, &mut seed);
        // The current frame of a pair is the perturbed previous bytes when
        // the two layouts match, a frame of its own when they do not.
        let cur = if pl == cl {
            prev.iter().map(|&v| perturb(v, &mut seed)).collect()
        } else {
            layout_bytes(cl, w, h, &mut seed)
        };
        out.push(Pair {
            prev_layout: pl,
            cur_layout: cl,
            w,
            h,
            prev,
            cur,
            full: false,
        });
    }
    out
}

fn rois(w: usize, h: usize) -> Vec<Option<FrameRoi>> {
    let (w, h) = (w as u32, h as u32);
    vec![
        None,
        Some(FrameRoi {
            x: 0,
            y: 0,
            width: w,
            height: h,
        }),
        Some(FrameRoi {
            x: w / 3,
            y: h / 3,
            width: (w / 2).max(1),
            height: (h / 2).max(1),
        }),
        // Partly outside the frame.
        Some(FrameRoi {
            x: w.saturating_sub(1),
            y: h.saturating_sub(1),
            width: w + 5,
            height: h + 5,
        }),
    ]
}

/// Both CPU routes: a tight frame and a strided one, which must agree.
pub(super) fn both_routes(run: impl Fn(usize) -> Vec<u8>) -> Vec<u8> {
    let tight = run(0);
    let strided = run(3);
    assert_eq!(tight, strided, "the tight and strided CPU routes differ");
    tight
}

// ------------------------------------------------------------- absolute difference

fn absolute_cases(input: &Input) -> Vec<(Pair, Option<FrameRoi>)> {
    let mut out = Vec::new();
    for pair in pairs(input) {
        if pair.full {
            for roi in rois(pair.w, pair.h) {
                out.push((pair.clone(), roi));
            }
        } else {
            out.push((pair.clone(), None));
            out.push((pair.clone(), rois(pair.w, pair.h)[2]));
        }
    }
    out
}

pub(super) fn absolute_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for (pair, roi) in absolute_cases(input) {
        let (w, h) = (pair.w, pair.h);
        out.extend(both_routes(|pad| {
            let prev = frame_of(pair.prev_layout, w, h, &pair.prev, pad);
            let current = frame_of(pair.cur_layout, w, h, &pair.cur, pad);
            let mut dst = HeatMapFrame::from_frame_unchecked(grey_of(&vec![7; w * h], w, h, pad));
            let mut op = AbsoluteDifference::new(LumaPolicy::PreferNative);
            match roi {
                Some(roi) => op
                    .apply_roi(AbsoluteDifferenceRoiArgs {
                        prev: &prev,
                        current: &current,
                        dst: &mut dst,
                        roi,
                    })
                    .expect("abs diff roi"),
                None => op
                    .apply(AbsoluteDifferenceArgs {
                        prev: &prev,
                        current: &current,
                        dst: &mut dst,
                    })
                    .expect("abs diff"),
            }
            tight_bytes(dst.as_frame(), w, h)
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn luma(layout: Layout, data: &[u8]) -> LumaImage<'_> {
    LumaImage {
        kind: layout.kind(),
        data,
    }
}

#[cfg(feature = "gpu")]
pub(super) fn absolute_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuMotion::new(device).expect("kernel");
    let mut out = Vec::new();
    for (pair, roi) in absolute_cases(input) {
        out.extend(
            gpu.absolute_difference(
                device,
                luma(pair.prev_layout, &pair.prev),
                luma(pair.cur_layout, &pair.cur),
                pair.w,
                pair.h,
                roi,
            )
            .expect("gpu abs diff"),
        );
    }
    Output::Bytes(out)
}

// ------------------------------------------------------------------ difference

const MODES: [DifferenceMode; 3] = [
    DifferenceMode::Absolute,
    DifferenceMode::CurrentBrighter,
    DifferenceMode::CurrentDarker,
];

fn difference_cases(input: &Input) -> Vec<(Pair, FrameDifferenceConfig, Option<FrameRoi>)> {
    let config = |threshold, mode, cleanup| FrameDifferenceConfig {
        threshold,
        luma_policy: LumaPolicy::PreferNative,
        mode,
        cleanup,
    };
    let mut out = Vec::new();
    for pair in pairs(input) {
        if pair.full {
            for &threshold in &[0u8, 1, 32, 254, 255] {
                for mode in MODES {
                    for &cleanup in &[None, Some(0u8), Some(3), Some(9)] {
                        let cleanup = cleanup.map(|n| MotionCleanupConfig { min_neighbors: n });
                        out.push((pair.clone(), config(threshold, mode, cleanup), None));
                    }
                }
            }
            for roi in rois(pair.w, pair.h) {
                for mode in MODES {
                    // A cleanup is ignored under a region of interest.
                    let cleanup = Some(MotionCleanupConfig { min_neighbors: 3 });
                    out.push((pair.clone(), config(16, mode, cleanup), roi));
                }
            }
        } else {
            for mode in MODES {
                out.push((pair.clone(), config(16, mode, None), None));
            }
            let cleanup = Some(MotionCleanupConfig { min_neighbors: 2 });
            out.push((
                pair.clone(),
                config(16, DifferenceMode::Absolute, cleanup),
                None,
            ));
        }
    }
    out
}

pub(super) fn difference_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for (pair, config, roi) in difference_cases(input) {
        let (w, h) = (pair.w, pair.h);
        out.extend(both_routes(|pad| {
            let prev = frame_of(pair.prev_layout, w, h, &pair.prev, pad);
            let current = frame_of(pair.cur_layout, w, h, &pair.cur, pad);
            let mut dst = MotionMask::from_frame_unchecked(grey_of(&vec![7; w * h], w, h, pad));
            let mut op = FrameDifference::new(config);
            match roi {
                Some(roi) => op
                    .apply_roi(FrameDifferenceRoiArgs {
                        prev: &prev,
                        current: &current,
                        dst: &mut dst,
                        roi,
                    })
                    .expect("difference roi"),
                None => op
                    .apply(FrameDifferenceArgs {
                        prev: &prev,
                        current: &current,
                        dst: &mut dst,
                    })
                    .expect("difference"),
            }
            tight_bytes(dst.as_frame(), w, h)
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn difference_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuMotion::new(device).expect("kernel");
    let mut out = Vec::new();
    for (pair, config, roi) in difference_cases(input) {
        out.extend(
            gpu.difference(
                device,
                config,
                luma(pair.prev_layout, &pair.prev),
                luma(pair.cur_layout, &pair.cur),
                pair.w,
                pair.h,
                roi,
            )
            .expect("gpu difference"),
        );
    }
    Output::Bytes(out)
}

// ------------------------------------------------------- threshold difference

fn threshold_cases(input: &Input) -> Vec<(Pair, ThresholdDifferenceConfig)> {
    let config = |low, high| ThresholdDifferenceConfig {
        low,
        high,
        luma_policy: LumaPolicy::PreferNative,
    };
    let mut out = Vec::new();
    for pair in pairs(input) {
        if pair.full {
            for &(low, high) in &[
                (0u8, 0u8),
                (16, 32),
                (1, 255),
                (32, 32),
                (0, 255),
                (255, 255),
            ] {
                out.push((pair.clone(), config(low, high)));
            }
        } else {
            out.push((pair.clone(), config(16, 32)));
        }
    }
    out
}

pub(super) fn threshold_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for (pair, config) in threshold_cases(input) {
        let (w, h) = (pair.w, pair.h);
        out.extend(both_routes(|pad| {
            let prev = frame_of(pair.prev_layout, w, h, &pair.prev, pad);
            let current = frame_of(pair.cur_layout, w, h, &pair.cur, pad);
            let mut dst = MotionMask::from_frame_unchecked(grey_of(&vec![7; w * h], w, h, pad));
            ThresholdDifference::new(config)
                .apply(FrameDifferenceArgs {
                    prev: &prev,
                    current: &current,
                    dst: &mut dst,
                })
                .expect("threshold difference");
            tight_bytes(dst.as_frame(), w, h)
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn threshold_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuMotion::new(device).expect("kernel");
    let mut out = Vec::new();
    for (pair, config) in threshold_cases(input) {
        out.extend(
            gpu.threshold_difference(
                device,
                config,
                luma(pair.prev_layout, &pair.prev),
                luma(pair.cur_layout, &pair.cur),
                pair.w,
                pair.h,
            )
            .expect("gpu threshold difference"),
        );
    }
    Output::Bytes(out)
}

// ---------------------------------------------------------------- scene change

const SCENE_THRESHOLDS: [u8; 3] = [0, 32, 255];
const SCENE_MODES: [SceneChangeMode; 3] = [
    SceneChangeMode::SumOnly,
    SceneChangeMode::ScoreOnly,
    SceneChangeMode::FullReport,
];

fn score_bytes(score: &SceneChangeScore, out: &mut Vec<u8>) {
    for v in [
        score.width,
        score.height,
        score.total_pixels,
        score.changed_pixels,
        score.high_delta_pixels,
        score.max_delta as usize,
    ] {
        out.extend((v as u64).to_le_bytes());
    }
    for v in [
        score.changed_fraction,
        score.mean_abs_delta,
        score.normalized_score,
    ] {
        out.extend(v.to_bits().to_le_bytes());
    }
}

fn report_bytes(report: &SceneChangeReport, out: &mut Vec<u8>) {
    score_bytes(&report.score, out);
    for v in report.histogram {
        out.extend((v as u64).to_le_bytes());
    }
}

fn scene_cases(input: &Input) -> Vec<(Pair, SceneChangeConfig)> {
    let config = |threshold, mode| SceneChangeConfig {
        threshold,
        luma_policy: LumaPolicy::PreferNative,
        mode,
    };
    let mut out = Vec::new();
    for pair in pairs(input) {
        if pair.full {
            for threshold in SCENE_THRESHOLDS {
                for mode in SCENE_MODES {
                    out.push((pair.clone(), config(threshold, mode)));
                }
            }
        } else {
            out.push((pair.clone(), config(32, SceneChangeMode::SumOnly)));
            out.push((pair.clone(), config(32, SceneChangeMode::FullReport)));
        }
    }
    out
}

pub(super) fn scene_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for (pair, config) in scene_cases(input) {
        let (w, h) = (pair.w, pair.h);
        out.extend(both_routes(|pad| {
            let prev = frame_of(pair.prev_layout, w, h, &pair.prev, pad);
            let current = frame_of(pair.cur_layout, w, h, &pair.cur, pad);
            let mut scorer = SceneChangeScorer::new(config);
            let mut bytes = Vec::new();
            score_bytes(&scorer.score(&prev, &current).expect("score"), &mut bytes);
            report_bytes(&scorer.report(&prev, &current).expect("report"), &mut bytes);
            bytes
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn scene_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuMotion::new(device).expect("kernel");
    let mut out = Vec::new();
    for (pair, config) in scene_cases(input) {
        let prev = luma(pair.prev_layout, &pair.prev);
        let cur = luma(pair.cur_layout, &pair.cur);
        let score = gpu
            .scene_score(device, config, prev, cur, pair.w, pair.h)
            .expect("gpu score");
        score_bytes(&score, &mut out);
        let report = gpu
            .scene_report(device, config, prev, cur, pair.w, pair.h)
            .expect("gpu report");
        report_bytes(&report, &mut out);
    }
    Output::Bytes(out)
}

// ------------------------------------------------------------------ highlight

const PACKED: [Layout; 4] = [Layout::Rgb, Layout::Bgr, Layout::Rgba, Layout::Bgra];
const BLENDS: [MotionHighlightBlendMode; 3] = [
    MotionHighlightBlendMode::Replace,
    MotionHighlightBlendMode::SourceOver,
    MotionHighlightBlendMode::Additive,
];
const COLORS: [HighlightColor; 3] = [
    HighlightColor { r: 255, g: 0, b: 7 },
    HighlightColor {
        r: 0,
        g: 255,
        b: 128,
    },
    HighlightColor {
        r: 255,
        g: 255,
        b: 255,
    },
];

#[cfg(feature = "gpu")]
fn channels_of(layout: Layout) -> PackedChannels {
    match layout.kind() {
        LumaSourceKind::PackedColor(channels) => channels,
        _ => unreachable!("packed layouts only"),
    }
}

fn highlight_cases(input: &Input) -> Vec<(Layout, Vec<u8>, Vec<u8>)> {
    let (binary, valued) = masks(input);
    let mut seed = input.width as u64 ^ 0x1234;
    let mut out = Vec::new();
    for layout in PACKED {
        for mask in [&binary, &valued] {
            let frame = layout_bytes(layout, input.width, input.height, &mut seed);
            out.push((layout, frame, mask.clone()));
        }
    }
    out
}

pub(super) fn highlight_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut out = Vec::new();
    for (layout, frame, mask) in highlight_cases(input) {
        for blend in BLENDS {
            for color in COLORS {
                out.extend(both_routes(|pad| {
                    let mut frame = frame_of(layout, w, h, &frame, pad);
                    let mask = MaskFrame::from_frame_unchecked(grey_of(&mask, w, h, pad));
                    MotionHighlighter::new(HighlightMotionConfig { color })
                        .apply_with_blend(
                            HighlightMotionArgs {
                                frame: &mut frame,
                                mask: &mask,
                            },
                            blend,
                        )
                        .expect("highlight");
                    tight_bytes(&frame, w * layout.bpp(), h)
                }));
            }
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn highlight_gpu(device: &Device, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut gpu = GpuMotion::new(device).expect("kernel");
    let mut out = Vec::new();
    for (layout, frame, mask) in highlight_cases(input) {
        for blend in BLENDS {
            for color in COLORS {
                out.extend(
                    gpu.highlight(
                        device,
                        color,
                        blend,
                        channels_of(layout),
                        w,
                        h,
                        &frame,
                        &mask,
                    )
                    .expect("gpu highlight"),
                );
            }
        }
    }
    Output::Bytes(out)
}

// ------------------------------------------------------------------- heat maps

const DECAYS: [u8; 5] = [0, 1, 8, 128, 255];

pub(super) fn fade_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut out = Vec::new();
    for decay in DECAYS {
        out.extend(both_routes(|pad| {
            let mut heat = HeatMapFrame::from_frame_unchecked(grey_of(&input.grey, w, h, pad));
            HeatMapFade::new(HeatMapFadeConfig { decay })
                .apply(HeatMapFadeArgs { heatmap: &mut heat })
                .expect("fade");
            tight_bytes(heat.as_frame(), w, h)
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn fade_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuMotion::new(device).expect("kernel");
    let mut out = Vec::new();
    for decay in DECAYS {
        out.extend(
            gpu.heat_map_fade(device, decay, input.width, input.height, &input.grey)
                .expect("gpu fade"),
        );
    }
    Output::Bytes(out)
}

const TRAILS: [(u8, u8); 4] = [(32, 4), (0, 0), (255, 255), (1, 200)];

pub(super) fn trail_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let (binary, valued) = masks(input);
    let mut out = Vec::new();
    for mask in [&binary, &valued] {
        for (active_increment, inactive_decay) in TRAILS {
            out.extend(both_routes(|pad| {
                let mask = MotionMask::from_frame_unchecked(grey_of(mask, w, h, pad));
                let mut heat =
                    HeatMapFrame::from_frame_unchecked(grey_of(&input.others[0], w, h, pad));
                MotionTrail::new(MotionTrailConfig {
                    active_increment,
                    inactive_decay,
                })
                .apply(MotionTrailArgs {
                    mask: &mask,
                    heatmap: &mut heat,
                })
                .expect("trail");
                tight_bytes(heat.as_frame(), w, h)
            }));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn trail_gpu(device: &Device, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let (binary, valued) = masks(input);
    let mut gpu = GpuMotion::new(device).expect("kernel");
    let mut out = Vec::new();
    for mask in [&binary, &valued] {
        for (active_increment, inactive_decay) in TRAILS {
            out.extend(
                gpu.motion_trail(
                    device,
                    active_increment,
                    inactive_decay,
                    w,
                    h,
                    &input.others[0],
                    mask,
                )
                .expect("gpu trail"),
            );
        }
    }
    Output::Bytes(out)
}

// ------------------------------------------------------------------ background

/// The frames of a background run: the input's pair several times, then a
/// frame one pixel wider, which starts the model over, and another of it.
fn background_frames(layout: Layout, input: &Input) -> Vec<(usize, usize, Vec<u8>)> {
    let (w, h) = layout.size(input.width, input.height);
    let bpp = layout.bpp();
    let mut seed = (w * h) as u64 ^ 0x77;
    let (first, second) = if layout == Layout::Grey {
        (input.grey.clone(), input.others[0].clone())
    } else {
        let first = layout_bytes(layout, w, h, &mut seed);
        let second = first.iter().map(|&v| perturb(v, &mut seed)).collect();
        (first, second)
    };
    let (w2, h2) = layout.size(w + 1, h);
    let third = layout_bytes(layout, w2, h2, &mut seed);
    let fourth: Vec<u8> = third.iter().map(|&v| perturb(v, &mut seed)).collect();
    debug_assert_eq!(first.len(), w * h * bpp);
    vec![
        (w, h, first.clone()),
        (w, h, second.clone()),
        (w, h, first),
        (w, h, second.clone()),
        (w, h, second),
        (w2, h2, third),
        (w2, h2, fourth),
    ]
}

const BACKGROUND_LAYOUTS: [Layout; 7] = [
    Layout::Grey,
    Layout::Rgb,
    Layout::Bgra,
    Layout::Yuyv,
    Layout::Uyvy,
    Layout::Nv12,
    Layout::Rgba,
];

const UPDATES: [BackgroundUpdatePolicy; 3] = [
    BackgroundUpdatePolicy::AdaptAlways,
    BackgroundUpdatePolicy::Freeze,
    BackgroundUpdatePolicy::AdaptUnchangedOnly,
];
const SHADOWS: [BackgroundShadowPolicy; 2] = [
    BackgroundShadowPolicy::Disabled,
    BackgroundShadowPolicy::ConservativeDarker,
];

/// A value's bits: a model reads through its confidence, compared exactly.
fn push_f32(out: &mut Vec<u8>, value: f32) {
    out.extend(value.to_bits().to_le_bytes());
}

/// Full: every alpha and threshold on the always-adapt route, then every
/// update and shadow route at both thresholds. Otherwise the routes once.
fn average_configs(full: bool) -> Vec<RunningAverageBackgroundConfig> {
    let config = |alpha, threshold, update_policy, shadow_policy| RunningAverageBackgroundConfig {
        alpha,
        threshold,
        luma_policy: LumaPolicy::PreferNative,
        update_policy,
        shadow_policy,
    };
    let mut out = Vec::new();
    if full {
        for alpha in [0.0, 0.05, 0.37, 1.0] {
            for threshold in [0, 10] {
                out.push(config(
                    alpha,
                    threshold,
                    BackgroundUpdatePolicy::AdaptAlways,
                    BackgroundShadowPolicy::Disabled,
                ));
            }
        }
    }
    for update_policy in UPDATES {
        for shadow_policy in SHADOWS {
            for threshold in if full { &[0u8, 10][..] } else { &[8u8][..] } {
                out.push(config(0.37, *threshold, update_policy, shadow_policy));
            }
        }
    }
    out
}

fn average_cases() -> Vec<(Layout, RunningAverageBackgroundConfig)> {
    let mut out = Vec::new();
    for layout in BACKGROUND_LAYOUTS {
        for config in average_configs(layout == Layout::Grey) {
            out.push((layout, config));
        }
    }
    out
}

pub(super) fn average_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for (layout, config) in average_cases() {
        let frames = background_frames(layout, input);
        out.extend(both_routes(|pad| {
            let mut bytes = Vec::new();
            let mut op = RunningAverageBackground::new(config);
            for (w, h, frame) in &frames {
                let frame = frame_of(layout, *w, *h, frame, pad);
                let mut dst =
                    MotionMask::from_frame_unchecked(grey_of(&vec![7; w * h], *w, *h, pad));
                op.apply(RunningAverageBackgroundArgs {
                    frame: &frame,
                    dst: &mut dst,
                })
                .expect("average");
                bytes.extend(tight_bytes(dst.as_frame(), *w, *h));
            }
            // The final model, read through the op's confidence.
            let (w, h) = op.dimensions().expect("dimensions");
            for y in 0..h {
                for x in 0..w {
                    let confidence = op.confidence_at(x, y, 200).expect("confidence");
                    push_f32(&mut bytes, confidence.value);
                }
            }
            bytes
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn average_gpu(device: &Device, input: &Input) -> Output {
    let mut out = Vec::new();
    for (layout, config) in average_cases() {
        let frames = background_frames(layout, input);
        let mut op = GpuRunningAverage::new(device, config).expect("kernel");
        for (w, h, frame) in &frames {
            out.extend(
                op.apply(device, luma(layout, frame), *w, *h)
                    .expect("gpu average"),
            );
        }
        // The CPU's confidence of the final model.
        for background in op.mean(device).expect("mean") {
            let diff = (200.0 - background).abs();
            push_f32(&mut out, (1.0 - diff / 255.0).clamp(0.0, 1.0));
        }
    }
    Output::Bytes(out)
}

/// Full: the rates and sigma on the always-adapt route, then every update
/// and shadow route over the initial variances and thresholds. Otherwise
/// the routes once.
fn variance_configs(full: bool) -> Vec<RunningVarianceBackgroundConfig> {
    let config =
        |rates: (f32, f32), sigma_threshold, initial_variance, threshold, routes: (_, _)| {
            RunningVarianceBackgroundConfig {
                alpha: rates.0,
                variance_alpha: rates.1,
                threshold,
                sigma_threshold,
                initial_variance,
                luma_policy: LumaPolicy::PreferNative,
                update_policy: routes.0,
                shadow_policy: routes.1,
            }
        };
    let always = (
        BackgroundUpdatePolicy::AdaptAlways,
        BackgroundShadowPolicy::Disabled,
    );
    let mut out = Vec::new();
    if full {
        for alpha in [0.05, 0.37, 1.0] {
            for variance_alpha in [0.05, 1.0] {
                for sigma in [0.0, 2.5] {
                    out.push(config((alpha, variance_alpha), sigma, 16.0, 0, always));
                }
            }
        }
    }
    for update_policy in UPDATES {
        for shadow_policy in SHADOWS {
            let routes = (update_policy, shadow_policy);
            if full {
                for initial in [0.0, 16.0, 400.0] {
                    for threshold in [0, 8] {
                        out.push(config((0.37, 0.05), 2.5, initial, threshold, routes));
                    }
                }
            } else {
                out.push(config((0.05, 0.05), 3.0, 16.0, 4, routes));
            }
        }
    }
    out
}

fn variance_cases() -> Vec<(Layout, RunningVarianceBackgroundConfig)> {
    let mut out = Vec::new();
    for layout in BACKGROUND_LAYOUTS {
        for config in variance_configs(layout == Layout::Grey) {
            out.push((layout, config));
        }
    }
    out
}

pub(super) fn variance_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for (layout, config) in variance_cases() {
        let frames = background_frames(layout, input);
        out.extend(both_routes(|pad| {
            let mut bytes = Vec::new();
            let mut op = RunningVarianceBackground::new(config);
            for (w, h, frame) in &frames {
                let frame = frame_of(layout, *w, *h, frame, pad);
                let mut dst =
                    MotionMask::from_frame_unchecked(grey_of(&vec![7; w * h], *w, *h, pad));
                op.apply(RunningVarianceBackgroundArgs {
                    frame: &frame,
                    dst: &mut dst,
                })
                .expect("variance");
                bytes.extend(tight_bytes(dst.as_frame(), *w, *h));
            }
            let (w, h) = op.dimensions().expect("dimensions");
            for y in 0..h {
                for x in 0..w {
                    let confidence = op.confidence_at(x, y, 200).expect("confidence");
                    push_f32(&mut bytes, confidence.value);
                }
            }
            bytes
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn variance_gpu(device: &Device, input: &Input) -> Output {
    let mut out = Vec::new();
    for (layout, config) in variance_cases() {
        let frames = background_frames(layout, input);
        let mut op = GpuRunningVariance::new(device, config).expect("kernel");
        for (w, h, frame) in &frames {
            out.extend(
                op.apply(device, luma(layout, frame), *w, *h)
                    .expect("gpu variance"),
            );
        }
        let mean = op.mean(device).expect("mean");
        let variance = op.variance(device).expect("variance");
        for (mean, variance) in mean.iter().zip(&variance) {
            let normalized = (200.0 - mean).abs() / variance.max(1.0).sqrt().max(1.0);
            let value = (1.0 - normalized / config.sigma_threshold.max(1.0)).clamp(0.0, 1.0);
            push_f32(&mut out, value);
        }
    }
    Output::Bytes(out)
}

// -------------------------------------------------------------------- regions

/// The masks a region run takes: the input's two, a full one, the
/// complement, a serpentine (rows joined at alternating ends), a comb and a
/// checker of runs.
fn region_masks(input: &Input) -> Vec<Vec<u8>> {
    let (w, h) = (input.width, input.height);
    let (binary, valued) = masks(input);
    let complement: Vec<u8> = binary.iter().map(|&v| 255 - v).collect();
    let serpentine: Vec<u8> = (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            if y % 2 == 0 {
                255
            } else if y % 4 == 1 {
                if x == w - 1 { 255 } else { 0 }
            } else if x == 0 {
                255
            } else {
                0
            }
        })
        .collect();
    let comb: Vec<u8> = (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            if y == h - 1 || x % 2 == 0 { 9 } else { 0 }
        })
        .collect();
    let checker: Vec<u8> = (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            if (x / 3 + y / 2).is_multiple_of(2) {
                200
            } else {
                0
            }
        })
        .collect();
    vec![
        binary,
        valued,
        vec![255; w * h],
        complement,
        serpentine,
        comb,
        checker,
    ]
}

fn components_bytes(components: &Components, out: &mut Vec<u8>) {
    out.extend((components.items.len() as u64).to_le_bytes());
    for c in &components.items {
        for v in [c.label, c.area, c.min_x, c.min_y, c.max_x, c.max_y] {
            out.extend(v.to_le_bytes());
        }
    }
}

pub(super) fn regions_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut out = Vec::new();
    for mask in region_masks(input) {
        out.extend(both_routes(|pad| {
            let frame = MotionMask::from_frame_unchecked(grey_of(&mask, w, h, pad));
            let mut bytes = Vec::new();
            let mut extractor = MotionRegionExtractor::new();
            let mut output = Components::default();
            extractor.apply(&frame, &mut output).expect("regions");
            components_bytes(&output, &mut bytes);
            bytes
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn regions_gpu(device: &Device, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut gpu = GpuMotion::new(device).expect("kernel");
    let mut output = Components::default();
    let mut out = Vec::new();
    for mask in region_masks(input) {
        gpu.regions(device, w, h, &mask, &mut output)
            .expect("gpu regions");
        components_bytes(&output, &mut out);
    }
    Output::Bytes(out)
}
