//! FAST corners with OpenCV `FAST` semantics (`FastFeatureDetector`).
//!
//! A pixel is a corner when enough contiguous pixels of the Bresenham
//! circle around it are all brighter than `centre + threshold` or all darker
//! than `centre - threshold`: 9 of 16 on the radius-3 circle (the default),
//! 7 of 12 on radius 2, or 5 of 8 on radius 1. As in OpenCV:
//!
//! - candidates are searched on rows and columns `3..len - 3` whatever the
//!   circle's radius;
//! - the 12- and 8-point variants keep OpenCV's quick rejection test, which
//!   pairs circle points 8 positions apart on the wrapped 16-entry offset
//!   table, so their corners are exactly OpenCV's (also where that test is
//!   stricter than the plain arc rule);
//! - the score is the largest threshold for which the point is still a
//!   corner, minus one (`cornerScore`); with non-maximum suppression a corner
//!   is kept when its score beats all 8 neighbours' (non-corners score 0);
//! - keypoints have size 7, angle -1, octave 0 and the score as response
//!   (0 without suppression), in row-major order.

use crate::grey_dimensions;
use alloc::vec::Vec;
use eidos_core::FrameRef;
use eidos_frame::BorrowedLuma;

use crate::route::{self, Route};
use crate::{EidosResult, KeyPoint};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{
    CvBackendKind, CvMetricsState, CvOperationId, CvPathDeclaration, CvPathKind, CvRun, FourCc,
};

#[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
mod armv7;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
#[cfg(feature = "simd")]
mod simd;
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86;

/// The circle a FAST test runs on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum FastType {
    /// 5 contiguous of the 8 pixels around (OpenCV `TYPE_5_8`).
    Type5_8,
    /// 7 contiguous of 12 on radius 2 (`TYPE_7_12`).
    Type7_12,
    /// 9 contiguous of 16 on radius 3 (`TYPE_9_16`).
    #[default]
    Type9_16,
}

impl FastType {
    /// Points on the circle.
    pub const fn pattern_size(self) -> usize {
        match self {
            Self::Type5_8 => 8,
            Self::Type7_12 => 12,
            Self::Type9_16 => 16,
        }
    }

    /// Circle offsets `(dx, dy)`, OpenCV's `makeOffsets` order.
    pub(crate) const fn offsets(self) -> &'static [(i8, i8)] {
        match self {
            Self::Type5_8 => &OFFSETS_8,
            Self::Type7_12 => &OFFSETS_12,
            Self::Type9_16 => &OFFSETS_16,
        }
    }
}

pub(crate) const OFFSETS_16: [(i8, i8); 16] = [
    (0, 3),
    (1, 3),
    (2, 2),
    (3, 1),
    (3, 0),
    (3, -1),
    (2, -2),
    (1, -3),
    (0, -3),
    (-1, -3),
    (-2, -2),
    (-3, -1),
    (-3, 0),
    (-3, 1),
    (-2, 2),
    (-1, 3),
];

pub(crate) const OFFSETS_12: [(i8, i8); 12] = [
    (0, 2),
    (1, 2),
    (2, 1),
    (2, 0),
    (2, -1),
    (1, -2),
    (0, -2),
    (-1, -2),
    (-2, -1),
    (-2, 0),
    (-2, 1),
    (-1, 2),
];

pub(crate) const OFFSETS_8: [(i8, i8); 8] = [
    (0, 1),
    (1, 1),
    (1, 0),
    (1, -1),
    (0, -1),
    (-1, -1),
    (-1, 0),
    (-1, 1),
];

/// The quick rejection pairs: offset-table entries 8 apart, wrapped modulo
/// the pattern size, in OpenCV's test order.
pub(crate) const PREFILTER_PAIRS: [(usize, usize); 8] = [
    (0, 8),
    (2, 10),
    (4, 12),
    (6, 14),
    (1, 9),
    (3, 11),
    (5, 13),
    (7, 15),
];

/// Configuration of [`FastDetector`] (OpenCV `FastFeatureDetector`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FastConfig {
    /// Brightness difference a circle pixel needs.
    pub threshold: u8,
    /// Keep only corners whose score beats their 8 neighbours'.
    pub nonmax_suppression: bool,
    pub kind: FastType,
}

impl Default for FastConfig {
    /// OpenCV's defaults: threshold 10, suppression on, 9 of 16.
    fn default() -> Self {
        Self {
            threshold: 10,
            nonmax_suppression: true,
            kind: FastType::Type9_16,
        }
    }
}

/// The FAST detector with its row buffers.
#[derive(Debug)]
pub struct FastDetector {
    config: FastConfig,
    metrics: CvMetricsState,
    scratch: FastScratch,
}

pub(crate) const FAST_PATHS: &[CvPathDeclaration] = &[
    CvPathDeclaration::new(
        CvOperationId::FeaturesFast,
        CvPathKind::Native,
        FourCc::R8,
        FourCc::R8,
        1,
        0,
    ),
    CvPathDeclaration::new(
        CvOperationId::FeaturesFast,
        CvPathKind::Native,
        FourCc::GREY,
        FourCc::R8,
        1,
        0,
    ),
    CvPathDeclaration::new(
        CvOperationId::FeaturesFast,
        CvPathKind::Native,
        FourCc::NV12,
        FourCc::R8,
        1,
        0,
    ),
];

eidos_core::impl_cv_instrumented_op!(
    FastDetector,
    CvOperationId::FeaturesFast,
    paths = FAST_PATHS
);

impl FastDetector {
    pub fn new(config: FastConfig) -> Self {
        Self {
            config,
            metrics: CvMetricsState::new(CvOperationId::FeaturesFast),
            scratch: FastScratch::default(),
        }
    }

    pub fn config(&self) -> FastConfig {
        self.config
    }

    /// Detects the corners of `image`, replacing `out`.
    pub fn detect(&mut self, image: BorrowedLuma<'_>, out: &mut Vec<KeyPoint>) -> EidosResult<()> {
        self.detect_routed(image, FourCc::R8, out, Route::best())
    }

    /// [`detect`](Self::detect) on the luma plane of `frame` (see
    /// [`BorrowedLuma::from_frame`]).
    pub fn detect_frame<'f>(
        &mut self,
        frame: impl Into<FrameRef<'f>>,
        out: &mut Vec<KeyPoint>,
    ) -> EidosResult<()> {
        let frame = frame.into();
        let image = BorrowedLuma::from_frame_ref(frame)?;
        self.detect_routed(image, frame.format().code, out, Route::best())
    }

    pub(crate) fn detect_routed(
        &mut self,
        image: BorrowedLuma<'_>,
        format: FourCc,
        out: &mut Vec<KeyPoint>,
        route: Route,
    ) -> EidosResult<()> {
        let config = self.config;
        let scratch = &mut self.scratch;
        self.metrics
            .measure(format, FourCc::R8, grey_dimensions(&image), || {
                let backend = detect_fast(&image, config, scratch, route, out);
                let mut run = CvRun::new(CvPathKind::Native, backend);
                run.input_pixels = (image.width() * image.height()) as u64;
                run.output_pixels = out.len() as u64;
                Ok(((), run))
            })
    }
}

/// Row buffers of one detection: the scores and corner columns of the
/// last three rows.
#[derive(Debug, Default)]
pub(crate) struct FastScratch {
    scores: [Vec<u8>; 3],
    corners: [Vec<u32>; 3],
}

/// The rows `y - 3 ..= y + 3` around row `y`.
#[inline]
pub(crate) fn window_rows<'a>(image: &'a BorrowedLuma<'_>, y: usize) -> [&'a [u8]; 7] {
    core::array::from_fn(|j| image.line(y + j - 3))
}

/// `circle[k][x - 3]` is circle point `k` (wrapped modulo the circle, as
/// OpenCV's offset table) of the pixel in column `x` of the centre row.
#[inline]
pub(crate) fn circle_slices<'a>(rows: &[&'a [u8]; 7], kind: FastType) -> [&'a [u8]; 16] {
    let pattern = kind.pattern_size();
    let offsets = kind.offsets();
    core::array::from_fn(|k| {
        let (dx, dy) = offsets[k % pattern];
        &rows[(3 + dy as isize) as usize][(3 + dx as isize) as usize..]
    })
}

/// The corner columns of row `rows[3]` (centre row) in `3..width - 3`,
/// scalar, from column `start` on, appended to `out` in order.
pub(crate) fn row_candidates_scalar(
    rows: &[&[u8]; 7],
    width: usize,
    start: usize,
    threshold: u8,
    kind: FastType,
    out: &mut Vec<u32>,
) {
    match kind {
        FastType::Type9_16 => row_candidates_for::<16>(rows, width, start, threshold, kind, out),
        FastType::Type7_12 => row_candidates_for::<12>(rows, width, start, threshold, kind, out),
        FastType::Type5_8 => row_candidates_for::<8>(rows, width, start, threshold, kind, out),
    }
}

/// [`row_candidates_scalar`] with the circle size `P` a constant. On the
/// 16-point circle, blocks of eight pixels whose four compass points rule
/// out a 9-arc ([`quick_rejects_16`]) are skipped before the exact test.
fn row_candidates_for<const P: usize>(
    rows: &[&[u8]; 7],
    width: usize,
    start: usize,
    threshold: u8,
    kind: FastType,
    out: &mut Vec<u32>,
) {
    let circle = circle_slices(rows, kind);
    let end = width.saturating_sub(3);
    let mut x = start;
    if P == 16 {
        while x + 8 <= end {
            if quick_lanes_16(rows, x, threshold) != 0 {
                let mut lanes = corner_lanes_16(rows, x, threshold);
                while lanes != 0 {
                    out.push((x + lanes.trailing_zeros() as usize) as u32);
                    lanes &= lanes - 1;
                }
            }
            x += 8;
        }
    }
    for x in x..end {
        if is_corner::<P>(&circle, rows[3][x], x - 3, threshold) {
            out.push(x as u32);
        }
    }
}

/// Whether the pixel `v` at `circle[k][i]`'s centre is a corner: OpenCV's
/// quick test, then a run of more than `P / 2` circle points all darker
/// than `v - threshold` or all brighter than `v + threshold`.
#[inline(always)]
fn is_corner<const P: usize>(circle: &[&[u8]; 16], v: u8, i: usize, threshold: u8) -> bool {
    let pattern = P;
    let k_arc = pattern / 2;
    let n = pattern + k_arc + 1;
    let t = i32::from(threshold);
    let v = i32::from(v);
    let (lo, hi) = (v - t, v + t);
    // OpenCV's `threshold_tab`: 1 darker by more than the threshold, 2
    // brighter by more.
    let class = |k: usize| {
        let c = i32::from(circle[k][i]);
        u8::from(c < lo) | (u8::from(c > hi) << 1)
    };
    // OpenCV's order, with its early exits after the first and fourth
    // pairs (exits only: the result is the same without them).
    let mut d = class(0) | class(8);
    if d == 0 {
        return false;
    }
    for &(a, b) in &PREFILTER_PAIRS[1..4] {
        d &= class(a) | class(b);
    }
    if d == 0 {
        return false;
    }
    for &(a, b) in &PREFILTER_PAIRS[4..] {
        d &= class(a) | class(b);
    }
    for (bit, darker) in [(1u8, true), (2u8, false)] {
        if d & bit == 0 {
            continue;
        }
        let mut count = 0;
        for k in 0..n {
            let c = i32::from(circle[k % pattern][i]);
            if (darker && c < lo) || (!darker && c > hi) {
                count += 1;
                if count > k_arc {
                    return true;
                }
            } else {
                count = 0;
            }
        }
    }
    false
}

/// The 9/16 corners among columns `x..x + 8` of the centre row, as bits
/// `0..8`, eight pixels at a time (SWAR, as [`quick_lanes_16`]): each 16-bit
/// lane gathers its pixel's 16 circle comparisons into a mask (bit `k` for
/// circle point `k`), and a circular run of nine set bits, found by
/// rotating within the lanes, is a corner. On the 16-point circle a 9-arc
/// passes OpenCV's pair test too, so these are exactly the corners of
/// [`is_corner`]. (Both sides and both halves are always computed: skipping
/// the ones the quick test rules out costs more in branches than it saves.)
#[inline(always)]
fn corner_lanes_16(rows: &[&[u8]; 7], x: usize, threshold: u8) -> u32 {
    const BYTES: u64 = 0x00ff_00ff_00ff_00ff;
    const BIAS: u64 = 0x0400_0400_0400_0400;
    const LANE_BIT: u64 = 0x0001_0001_0001_0001;
    let t1 = (u64::from(threshold) + 1) * LANE_BIT;
    let centre = word8(rows[3], x);
    let points: [u64; 16] = core::array::from_fn(|k| {
        let (dx, dy) = OFFSETS_16[k];
        word8(rows[(3 + dy) as usize], (x as isize + dx as isize) as usize)
    });
    // Rotates every 16-bit lane right by `s` (bit `i + s` to bit `i`).
    let rotate = |m: u64, s: u32| {
        let low = (0xffff_u64 >> s) * LANE_BIT;
        ((m >> s) & low) | ((m << (16 - s)) & !low)
    };
    // A lane with nine circularly consecutive set bits.
    let run9 = |m: u64| {
        let a = m & rotate(m, 1);
        let b = a & rotate(a, 2);
        let c = b & rotate(b, 4);
        c & rotate(m, 8)
    };
    let mut lanes = 0u32;
    for shift in [0, 8] {
        let v = (centre >> shift) & BYTES;
        let (v_bias, v_t1) = (v + BIAS, v + t1);
        let (mut bright, mut dark) = (0u64, 0u64);
        for (k, &w) in points.iter().enumerate() {
            let c = (w >> shift) & BYTES;
            bright |= ((((c + BIAS) - v_t1) >> 10) & LANE_BIT) << k;
            dark |= (((v_bias - (c + t1)) >> 10) & LANE_BIT) << k;
        }
        let corner = run9(bright) | run9(dark);
        for lane in 0..4 {
            if (corner >> (16 * lane)) & 0xffff != 0 {
                lanes |= 1 << (2 * lane + shift / 8);
            }
        }
    }
    lanes
}

/// Eight pixels of a row as one word, pixel `j` in byte `j`.
#[inline(always)]
fn word8(row: &[u8], at: usize) -> u64 {
    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&row[at..at + 8]);
    u64::from_le_bytes(bytes)
}

/// The pixels of columns `x..x + 8` of the centre row that can be 9/16
/// corners, as bits `0..8`: a 9-arc of the 16-point circle holds two
/// neighbouring compass points (0 and 4, 4 and 8, 8 and 12, or 12 and 0)
/// on its side, so the other pixels are not corners. Computed eight at a
/// time in one word (SWAR): the bytes spread to two words of four 16-bit
/// lanes, where `c > v + t` is bit 10 of `(c + 0x400) - (v + t + 1)` and
/// `c < v - t` is bit 10 of `(v + 0x400) - (c + t + 1)`, both exact (no
/// lane borrows from its neighbour).
#[inline(always)]
fn quick_lanes_16(rows: &[&[u8]; 7], x: usize, threshold: u8) -> u32 {
    const BYTES: u64 = 0x00ff_00ff_00ff_00ff;
    const BIAS: u64 = 0x0400_0400_0400_0400;
    let t1 = (u64::from(threshold) + 1) * 0x0001_0001_0001_0001;
    let centre = word8(rows[3], x);
    // Compass points 0, 4, 8, 12: (0, 3), (3, 0), (0, -3), (-3, 0).
    let points = [
        word8(rows[6], x),
        word8(rows[3], x + 3),
        word8(rows[0], x),
        word8(rows[3], x - 3),
    ];
    let mut any = 0u64;
    for shift in [0, 8] {
        let v = (centre >> shift) & BYTES;
        let (v_bias, v_t1) = (v + BIAS, v + t1);
        let side = |w: u64| {
            let c = (w >> shift) & BYTES;
            (((c + BIAS) - v_t1) & BIAS, (v_bias - (c + t1)) & BIAS)
        };
        let q = points.map(side);
        let mut pass = 0;
        for i in 0..4 {
            let j = (i + 1) % 4;
            pass |= (q[i].0 & q[j].0) | (q[i].1 & q[j].1);
        }
        // Lane bit 10 of 16-bit lane `l` is pixel `2 l + shift / 8`.
        any |= pass >> (10 - shift / 8);
    }
    // Pixel `j`'s flag is now bit `16 (j / 2) + (j % 2)`.
    if any == 0 {
        return 0;
    }
    let mut lanes = 0u32;
    for j in 0..8 {
        lanes |= (((any >> (16 * (j / 2) + j % 2)) & 1) as u32) << j;
    }
    lanes
}

/// OpenCV's `cornerScore`: the largest threshold for which `(x, rows[3])`
/// is still a corner, minus one. The arcs are `K + 1` contiguous circle
/// points; the score is `max(threshold, max over arcs of min(centre -
/// point), max over arcs of min(point - centre)) - 1`.
pub(crate) fn corner_score(
    circle: &[&[u8]; 16],
    centre: u8,
    i: usize,
    threshold: u8,
    kind: FastType,
) -> u8 {
    match kind {
        FastType::Type9_16 => corner_score_for::<16>(circle, centre, i, threshold),
        FastType::Type7_12 => corner_score_for::<12>(circle, centre, i, threshold),
        FastType::Type5_8 => corner_score_for::<8>(circle, centre, i, threshold),
    }
}

/// [`corner_score`] for a `P`-point circle at `circle[k][i]`: the minimum
/// and maximum of every arc of `P / 2 + 1` points come from windows
/// doubled in fixed-size arrays (`w2[k]` covers points `k..k + 2`, `w4`
/// four, `w8` eight), which the compiler turns into vector operations.
fn corner_score_for<const P: usize>(
    circle: &[&[u8]; 16],
    centre: u8,
    i: usize,
    threshold: u8,
) -> u8 {
    let arc = P / 2 + 1;
    let v = i16::from(centre);
    // The circle twice around (24 points cover every 9-arc start).
    let d: [i16; 24] = core::array::from_fn(|k| v - i16::from(circle[k % P][i]));
    let windows = |f: fn(i16, i16) -> i16| -> [i16; 16] {
        let w2: [i16; 23] = core::array::from_fn(|k| f(d[k], d[k + 1]));
        let w4: [i16; 21] = core::array::from_fn(|k| f(w2[k], w2[k + 2]));
        let w8: [i16; 17] = core::array::from_fn(|k| f(w4[k], w4[k + 4]));
        // Arcs of 9 (16 points), 7 (12) and 5 (8).
        core::array::from_fn(|k| match arc {
            9 => f(w8[k], d[k + 8]),
            7 => f(f(w4[k], w2[k + 4]), d[k + 6]),
            _ => f(w4[k], d[k + 4]),
        })
    };
    let lows = windows(i16::min);
    let highs = windows(i16::max);
    let mut darker = i16::from(threshold);
    let mut brighter = i16::MAX;
    for k in 0..P {
        darker = darker.max(lows[k]);
        brighter = brighter.min(highs[k]);
    }
    (darker.max(-brighter) - 1) as u8
}

/// Runs FAST on `image` into `out` with `route`'s row kernel; returns the
/// backend that tested most pixels.
pub(crate) fn detect_fast(
    image: &BorrowedLuma<'_>,
    config: FastConfig,
    scratch: &mut FastScratch,
    route: Route,
    out: &mut Vec<KeyPoint>,
) -> CvBackendKind {
    out.clear();
    let (width, height) = (image.width(), image.height());
    if width < 7 || height < 7 {
        return CvBackendKind::Scalar;
    }
    for i in 0..3 {
        scratch.scores[i].clear();
        scratch.scores[i].resize(width, 0);
        scratch.corners[i].clear();
    }
    let mut vector_pixels = 0usize;
    let mut backend = CvBackendKind::Scalar;
    for y in 3..height - 2 {
        let slot = (y - 3) % 3;
        scratch.scores[slot].fill(0);
        scratch.corners[slot].clear();
        if y < height - 3 {
            let rows = window_rows(image, y);
            let (corners, scores) = (&mut scratch.corners[slot], &mut scratch.scores[slot]);
            let (done, kind, scored) = row_candidates(
                &rows,
                width,
                config.threshold,
                config.kind,
                corners,
                config.nonmax_suppression.then_some(&mut scores[..]),
                route,
            );
            if done > 0 {
                vector_pixels += done;
                backend = kind;
            }
            if config.nonmax_suppression {
                let circle = circle_slices(&rows, config.kind);
                // The kernel scored the corners before column `scored`.
                let first = corners.partition_point(|&x| (x as usize) < scored);
                for &x in &corners[first..] {
                    let x = x as usize;
                    scores[x] =
                        corner_score(&circle, rows[3][x], x - 3, config.threshold, config.kind);
                }
            }
        }
        if y == 3 {
            continue;
        }
        let prev = (y - 4) % 3;
        let pprev = (y - 2) % 3;
        let (curr, prev_scores, pprev_scores) = (
            &scratch.scores[slot],
            &scratch.scores[prev],
            &scratch.scores[pprev],
        );
        for &x in &scratch.corners[prev] {
            let x = x as usize;
            let score = prev_scores[x];
            // `&` rather than `&&`: the outcome is unpredictable, the
            // loads are not.
            let keep = !config.nonmax_suppression
                || ((score > prev_scores[x + 1])
                    & (score > prev_scores[x - 1])
                    & (score > pprev_scores[x - 1])
                    & (score > pprev_scores[x])
                    & (score > pprev_scores[x + 1])
                    & (score > curr[x - 1])
                    & (score > curr[x])
                    & (score > curr[x + 1]));
            if keep {
                let mut keypoint = KeyPoint::new(x as f32, (y - 1) as f32, 7.0);
                keypoint.response = f32::from(score);
                out.push(keypoint);
            }
        }
    }
    let tested = (width - 6) * (height - 6);
    if vector_pixels > 0 {
        route::note(backend, vector_pixels);
    }
    route::note(CvBackendKind::Scalar, tested.saturating_sub(vector_pixels));
    if vector_pixels * 2 > tested {
        backend
    } else {
        CvBackendKind::Scalar
    }
}

/// The corner columns of the centre row through `route`'s kernel: the
/// vector kernels test whole lanes, then the scalar kernel finishes the
/// row. Returns the pixels the vector kernel tested, its backend and the
/// column before which the kernel wrote the corners' scores into `scores`.
fn row_candidates(
    rows: &[&[u8]; 7],
    width: usize,
    threshold: u8,
    kind: FastType,
    out: &mut Vec<u32>,
    scores: Option<&mut [u8]>,
    route: Route,
) -> (usize, CvBackendKind, usize) {
    let _ = &scores;
    #[allow(unused_mut)] // Written by the x86 and NEON routes only.
    let mut scored = 3;
    let (next, backend) = match route {
        Route::Scalar => (3, CvBackendKind::Scalar),
        #[cfg(feature = "simd")]
        Route::Simd => (
            simd::row_candidates(rows, width, threshold, kind, out),
            route::portable_simd_backend(),
        ),
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        Route::X86 => {
            let (next, backend, done) =
                x86::row_candidates(rows, width, threshold, kind, out, scores);
            scored = done;
            (next, backend)
        }
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => {
            let (next, done) = neon::row_candidates(rows, width, threshold, kind, out, scores);
            scored = done;
            (next, CvBackendKind::Neon)
        }
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        Route::Rvv => (
            rvv::row_candidates(rows, width, threshold, kind, out),
            CvBackendKind::Rvv,
        ),
        #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
        Route::Armv7 => (
            armv7::row_candidates(rows, width, threshold, kind, out),
            CvBackendKind::NeonArmv7,
        ),
    };
    row_candidates_scalar(rows, width, next, threshold, kind, out);
    (next - 3, backend, scored)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The eight-at-a-time 9/16 row test finds exactly the pixels the
    /// per-pixel test does, at every threshold, on noise and on images of
    /// only 0 and 255 (where the biased differences reach their extremes).
    #[test]
    fn swar_row_test_matches_the_pixel_test() {
        let (width, height) = (61, 23);
        let mut state = 0x1234_5678_9abc_def0u64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for image_kind in 0..3 {
            let pixels: Vec<u8> = (0..width * height)
                .map(|_| match image_kind {
                    0 => next() as u8,
                    1 => {
                        if next() & 1 == 0 {
                            0
                        } else {
                            255
                        }
                    }
                    _ => (next() % 48) as u8 + 100,
                })
                .collect();
            let image = BorrowedLuma::tight_grey(&pixels, width, height).expect("image");
            for threshold in [0u8, 1, 2, 7, 20, 64, 127, 128, 200, 254, 255] {
                for y in 3..height - 3 {
                    let rows = window_rows(&image, y);
                    let mut got = Vec::new();
                    row_candidates_scalar(&rows, width, 3, threshold, FastType::Type9_16, &mut got);
                    let circle = circle_slices(&rows, FastType::Type9_16);
                    let want: Vec<u32> = (3..width - 3)
                        .filter(|&x| is_corner::<16>(&circle, rows[3][x], x - 3, threshold))
                        .map(|x| x as u32)
                        .collect();
                    assert_eq!(
                        got, want,
                        "image {image_kind} threshold {threshold} row {y}"
                    );
                }
            }
        }
    }

    // Shared by the x86 and NEON row-kernel tests.
    /// Random pixels (`kind` 0), 0 and 255 only (1, where the biased
    /// differences reach their extremes), or a narrow band (2).
    #[allow(dead_code)]
    pub(crate) fn image(width: usize, height: usize, kind: u32, seed: u64) -> Vec<u8> {
        let mut state = seed | 1;
        (0..width * height)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                match kind {
                    0 => state as u8,
                    1 => {
                        if state & 1 == 0 {
                            0
                        } else {
                            255
                        }
                    }
                    _ => (state % 48) as u8 + 100,
                }
            })
            .collect()
    }

    /// Runs `kernel` from column 3 over the centre rows of random images
    /// and checks its corners in `3..x` (`x` the first column it left)
    /// against the scalar corners in the same range. Returns the columns
    /// the kernel covered.
    #[allow(clippy::type_complexity, dead_code)]
    pub(crate) fn kernel_matches_scalar_before_its_tail(
        kernel: &dyn Fn(&[&[u8]; 7], usize, u8, FastType, &mut Vec<u32>) -> usize,
    ) -> usize {
        let mut covered = 0;
        for kind in [FastType::Type9_16, FastType::Type7_12, FastType::Type5_8] {
            for width in [35usize, 37, 45, 53, 67, 83, 101, 131] {
                let height = 9;
                for image_kind in 0..3 {
                    let seed = width as u64 * 7 + image_kind as u64;
                    let pixels = image(width, height, image_kind, seed);
                    let image = BorrowedLuma::tight_grey(&pixels, width, height).expect("image");
                    for threshold in [1u8, 5, 20, 48, 128] {
                        for y in 3..height - 3 {
                            let rows = window_rows(&image, y);
                            let mut got = Vec::new();
                            let x = kernel(&rows, width, threshold, kind, &mut got);
                            let mut want = Vec::new();
                            row_candidates_scalar(&rows, width, 3, threshold, kind, &mut want);
                            want.retain(|&c| (c as usize) < x);
                            assert_eq!(
                                got, want,
                                "{kind:?} width {width} image {image_kind} threshold {threshold} row {y} tail {x}"
                            );
                            covered += x - 3;
                        }
                    }
                }
            }
        }
        covered
    }
}
