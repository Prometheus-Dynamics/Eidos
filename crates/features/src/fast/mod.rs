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
    #[cfg(feature = "rayon")]
    band_workers: Vec<(FastScratch, Vec<KeyPoint>)>,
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
            #[cfg(feature = "rayon")]
            band_workers: Vec::new(),
        }
    }

    pub fn config(&self) -> FastConfig {
        self.config
    }

    /// Detects the corners of `image`, replacing `out`.
    pub fn detect(&mut self, image: BorrowedLuma<'_>, out: &mut Vec<KeyPoint>) -> EidosResult<()> {
        self.detect_routed(image, FourCc::R8, out, Route::best())
    }

    /// Detects corners whose row `y` lies in `y_range` (clamped to
    /// `3..image.height() - 3`), replacing `out`.
    ///
    /// Automatically includes the 1-row NMS halo above and below `y_range`, so
    /// splitting an image across N [`FastDetector`] instances and concatenating
    /// their outputs in band order matches [`Self::detect`] bit-for-bit in
    /// row-major order.
    pub fn detect_band(
        &mut self,
        image: &BorrowedLuma<'_>,
        y_range: core::ops::Range<usize>,
        out: &mut Vec<KeyPoint>,
    ) -> EidosResult<()> {
        if y_range.start > y_range.end || y_range.end > image.height() {
            return Err(eidos_core::EidosError::InvalidFrameDescriptor {
                reason: "FAST band y_range is outside image height",
            });
        }
        let config = self.config;
        let scratch = &mut self.scratch;
        let route = Route::best();
        self.metrics
            .measure(FourCc::R8, FourCc::R8, grey_dimensions(image), || {
                let backend = detect_fast_band(image, y_range, config, scratch, route, out);
                let mut run = CvRun::new(CvPathKind::Native, backend);
                run.input_pixels = (image.width() * image.height()) as u64;
                run.output_pixels = out.len() as u64;
                Ok(((), run))
            })
    }

    /// Detects corners over `image` using `exec` to dispatch row bands across
    /// one or more homogeneous or heterogeneous workers, replacing `out`.
    ///
    /// Reassembles per-band outputs in strictly increasing row-band order so
    /// the returned keypoints match [`Self::detect`] bit-for-bit regardless of
    /// worker count, band weights, or completion order.
    pub fn detect_with_executor(
        &mut self,
        image: &BorrowedLuma<'_>,
        exec: &impl eidos_core::BandExecutor,
        out: &mut Vec<KeyPoint>,
    ) -> EidosResult<()> {
        if exec.worker_count() <= 1 {
            return self.detect(image.as_borrowed(), out);
        }
        let width = image.width();
        let height = image.height();
        let stride = image.stride();
        let data = image.data();
        let config = self.config;
        let route = Route::best();

        self.metrics
            .measure(FourCc::R8, FourCc::R8, grey_dimensions(image), || {
                out.clear();
                if width < 7 || height < 7 {
                    let mut run = CvRun::new(CvPathKind::Native, CvBackendKind::Scalar);
                    run.input_pixels = (width * height) as u64;
                    return Ok(((), run));
                }
                let bands = eidos_core::sync::Mutex::new(Vec::<(usize, Vec<KeyPoint>)>::new());
                let backend_slot = eidos_core::sync::Mutex::new(CvBackendKind::Scalar);
                exec.run_bands(height, |band_idx, y_range| {
                    let Ok(view) = BorrowedLuma::grey(data, width, height, stride) else {
                        return;
                    };
                    let mut local_scratch = FastScratch::default();
                    let mut local_out = Vec::new();
                    let band_backend = detect_fast_band(
                        &view,
                        y_range,
                        config,
                        &mut local_scratch,
                        route,
                        &mut local_out,
                    );
                    if band_idx == 0 {
                        let mut b = match backend_slot.lock() {
                            Ok(g) => g,
                            Err(p) => p.into_inner(),
                        };
                        *b = band_backend;
                    }
                    let mut guard = match bands.lock() {
                        Ok(g) => g,
                        Err(p) => p.into_inner(),
                    };
                    guard.push((band_idx, local_out));
                });
                let mut collected = match bands.into_inner() {
                    Ok(v) => v,
                    Err(p) => p.into_inner(),
                };
                collected.sort_unstable_by_key(|(idx, _)| *idx);
                let total: usize = collected.iter().map(|(_, v)| v.len()).sum();
                out.reserve(total);
                for (_, kps) in collected {
                    out.extend_from_slice(&kps);
                }
                let backend = match backend_slot.into_inner() {
                    Ok(b) => b,
                    Err(p) => p.into_inner(),
                };
                let mut run = CvRun::new(CvPathKind::Native, backend);
                run.input_pixels = (width * height) as u64;
                run.output_pixels = out.len() as u64;
                Ok(((), run))
            })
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
        #[cfg(feature = "rayon")]
        let band_workers = &mut self.band_workers;
        self.metrics
            .measure(format, FourCc::R8, grey_dimensions(&image), || {
                #[cfg(feature = "rayon")]
                let backend = {
                    let threads = rayon::current_num_threads();
                    let height = image.height();
                    if threads > 1 && height >= 128 && image.width() >= 7 {
                        let bands = threads.min(4).min(height / 32).max(1);
                        if bands > 1 {
                            use rayon::prelude::*;
                            if band_workers.len() < bands {
                                band_workers
                                    .resize_with(bands, || (FastScratch::default(), Vec::new()));
                            }
                            let band_h = height.div_ceil(bands);
                            let image_ref = &image;
                            let first_backend = band_workers[..bands]
                                .par_iter_mut()
                                .enumerate()
                                .map(|(band_idx, (local_scratch, local_out))| {
                                    let y0 = (band_idx * band_h).min(height);
                                    let y1 = ((band_idx + 1) * band_h).min(height);
                                    local_out.clear();
                                    detect_fast_band(
                                        image_ref,
                                        y0..y1,
                                        config,
                                        local_scratch,
                                        route,
                                        local_out,
                                    )
                                })
                                .reduce(|| CvBackendKind::Scalar, |a, _| a);
                            out.clear();
                            let total: usize =
                                band_workers[..bands].iter().map(|(_, kps)| kps.len()).sum();
                            out.reserve(total);
                            for (_, kps) in &band_workers[..bands] {
                                out.extend_from_slice(kps);
                            }
                            first_backend
                        } else {
                            detect_fast(&image, config, scratch, route, out)
                        }
                    } else {
                        detect_fast(&image, config, scratch, route, out)
                    }
                };
                #[cfg(not(feature = "rayon"))]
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

/// [`row_candidates_scalar`] with the circle size `P` a constant. For the
/// 16-point circle (`P == 16`), uses [`row_candidates_16_fast`] (compass-pair
/// prefilter + 32-bit circular 9-run bitmask, bounds-check-free and without
/// 64-bit SWAR emulation).
fn row_candidates_for<const P: usize>(
    rows: &[&[u8]; 7],
    width: usize,
    start: usize,
    threshold: u8,
    kind: FastType,
    out: &mut Vec<u32>,
) {
    if P == 16 {
        row_candidates_16_fast(rows, width, start, threshold, out);
        return;
    }
    let end = width.saturating_sub(3);
    if start >= end {
        return;
    }
    let circle = circle_slices(rows, kind);
    for x in start..end {
        if is_corner::<P>(&circle, rows[3][x], x - 3, threshold) {
            out.push(x as u32);
        }
    }
}

/// Bounds-check-free scalar FAST 9/16 row scan over `start..width - 3`.
///
/// Rejects flat/smooth pixels in the hot loop with one unsigned range test on
/// the vertical compass pair `(0, 8)`, then tests the horizontal compass pair
/// `(4, 12)` (equivalent to requiring two adjacent compass points on the same
/// side), and calls the out-of-line 16-point bitmask test only for surviving
/// candidates so register pressure and stack spills stay minimal on 32-bit
/// targets (RV32, Xtensa, Cortex-M) as well as 64-bit hosts.
fn row_candidates_16_fast(
    rows: &[&[u8]; 7],
    width: usize,
    start: usize,
    threshold: u8,
    out: &mut Vec<u32>,
) {
    let end = width.saturating_sub(3);
    if start < 3 || start >= end {
        return;
    }
    let len = end - start;
    // Slice every hot row to `len` once so the inner loop has no bounds checks.
    let centre = &rows[3][start..end];
    let r_top = &rows[0][start..end]; // point 8: (0, -3)
    let r_bot = &rows[6][start..end]; // point 0: (0, +3)
    let r_left = &rows[3][start - 3..end - 3]; // point 12: (-3, 0)
    let r_right = &rows[3][start + 3..end + 3]; // point 4: (+3, 0)
    let t = i32::from(threshold);
    let span = (t as u32) * 2;

    for i in 0..len {
        let v = i32::from(centre[i]);
        let lo = v - t;
        // Any 9-arc on the 16-point circle must include point 4 or point 12
        // (otherwise the longest contiguous run is 7). Testing the horizontal
        // compass pair first keeps rejected pixels on a single row (`rows[3]`,
        // one sequential cache/flash-XIP line) and saves two row-pointer adds.
        // `(c - lo) as u32 <= 2*t` holds iff `v - t <= c <= v + t`.
        let p12 = i32::from(r_left[i]);
        let p4 = i32::from(r_right[i]);
        let d12 = (p12 - lo) as u32;
        let d4 = (p4 - lo) as u32;
        if (d12 <= span) & (d4 <= span) {
            continue;
        }
        let hi = v + t;
        let p0 = i32::from(r_bot[i]);
        let p8 = i32::from(r_top[i]);
        let dark = ((p0 < lo) | (p8 < lo)) & ((p4 < lo) | (p12 < lo));
        let bright = ((p0 > hi) | (p8 > hi)) & ((p4 > hi) | (p12 > hi));
        if dark | bright {
            let x = start + i;
            if check_circle_16_bitmask(rows, x, lo, hi, dark, bright) {
                out.push(x as u32);
            }
        }
    }
}

/// Whether a 16-bit mask in the low bits of `m` contains nine circularly
/// consecutive set bits.
#[inline(always)]
fn has_circular_run9_16(m: u32) -> bool {
    let m = m | (m << 16);
    let a = m & (m >> 1);
    let b = a & (a >> 2);
    let c = b & (b >> 4);
    (c & (m >> 8)) != 0
}

/// Exact 9-of-16 circular arc test for pixel `x` once the compass pairs have
/// narrowed the candidate to `dark` and/or `bright`.
///
/// Checks the 4 diagonal compass points `{2, 6, 10, 14}` first (any 9-arc must
/// also contain two adjacent diagonal compass points on the same side) so most
/// remaining non-corner edge pixels exit without reading the other 12 points.
#[inline(never)]
fn check_circle_16_bitmask(
    rows: &[&[u8]; 7],
    x: usize,
    lo: i32,
    hi: i32,
    mut dark: bool,
    mut bright: bool,
) -> bool {
    let (xm3, xm2, xm1, xp1, xp2, xp3) = (x - 3, x - 2, x - 1, x + 1, x + 2, x + 3);
    let r1 = &rows[1][xm2..=xp2];
    let r5 = &rows[5][xm2..=xp2];
    let p2 = i32::from(r5[4]); // (+2, +2)
    let p6 = i32::from(r1[4]); // (+2, -2)
    let p10 = i32::from(r1[0]); // (-2, -2)
    let p14 = i32::from(r5[0]); // (-2, +2)
    dark &= ((p2 < lo) | (p10 < lo)) & ((p6 < lo) | (p14 < lo));
    bright &= ((p2 > hi) | (p10 > hi)) & ((p6 > hi) | (p14 > hi));
    if !(dark | bright) {
        return false;
    }

    let r0 = &rows[0][xm1..=xp1];
    let r2 = &rows[2][xm3..=xp3];
    let r3 = &rows[3][xm3..=xp3];
    let r4 = &rows[4][xm3..=xp3];
    let r6 = &rows[6][xm1..=xp1];
    let ring: [u8; 16] = [
        r6[1], // 0:  ( 0, +3)
        r6[2], // 1:  (+1, +3)
        r5[4], // 2:  (+2, +2)
        r4[6], // 3:  (+3, +1)
        r3[6], // 4:  (+3,  0)
        r2[6], // 5:  (+3, -1)
        r1[4], // 6:  (+2, -2)
        r0[2], // 7:  (+1, -3)
        r0[1], // 8:  ( 0, -3)
        r0[0], // 9:  (-1, -3)
        r1[0], // 10: (-2, -2)
        r2[0], // 11: (-3, -1)
        r3[0], // 12: (-3,  0)
        r4[0], // 13: (-3, +1)
        r5[0], // 14: (-2, +2)
        r6[0], // 15: (-1, +3)
    ];
    if dark {
        let mut m = 0u32;
        for k in 0..16 {
            m |= u32::from(i32::from(ring[k]) < lo) << k;
        }
        if has_circular_run9_16(m) {
            return true;
        }
    }
    if bright {
        let mut m = 0u32;
        for k in 0..16 {
            m |= u32::from(i32::from(ring[k]) > hi) << k;
        }
        if has_circular_run9_16(m) {
            return true;
        }
    }
    false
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
#[inline(never)]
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
    detect_fast_band(image, 0..image.height(), config, scratch, route, out)
}

/// Runs FAST over `y_range` (clamped to `3..height - 3`) with a 1-row NMS halo
/// on each side so band splits match full-frame [`detect_fast`] identically.
pub(crate) fn detect_fast_band(
    image: &BorrowedLuma<'_>,
    y_range: core::ops::Range<usize>,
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
    let emit_start = y_range.start.max(3);
    let emit_end = y_range.end.min(height - 3);
    if emit_start >= emit_end {
        return CvBackendKind::Scalar;
    }
    let scan_start = emit_start.saturating_sub(1).max(3);
    for i in 0..3 {
        scratch.scores[i].clear();
        scratch.scores[i].resize(width, 0);
        scratch.corners[i].clear();
    }
    let mut vector_pixels = 0usize;
    let mut backend = CvBackendKind::Scalar;
    for y in scan_start..=emit_end {
        let slot = (y - scan_start) % 3;
        // Only clear the sparse candidate positions written on the previous
        // cycle of this ring slot rather than zeroing the entire row.
        for &x in &scratch.corners[slot] {
            scratch.scores[slot][x as usize] = 0;
        }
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
            if config.nonmax_suppression && !corners.is_empty() {
                // The kernel scored the corners before column `scored`.
                let first = corners.partition_point(|&x| (x as usize) < scored);
                if first < corners.len() {
                    let circle = circle_slices(&rows, config.kind);
                    for &x in &corners[first..] {
                        let x = x as usize;
                        scores[x] =
                            corner_score(&circle, rows[3][x], x - 3, config.threshold, config.kind);
                    }
                }
            }
        }
        if y == scan_start {
            continue;
        }
        let prev_y = y - 1;
        if prev_y < emit_start || prev_y >= emit_end {
            continue;
        }
        let prev = (y - 1 - scan_start) % 3;
        let pprev = (y + 1 - scan_start) % 3;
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
                let mut keypoint = KeyPoint::new(x as f32, prev_y as f32, 7.0);
                keypoint.response = f32::from(score);
                out.push(keypoint);
            }
        }
    }
    let scanned_rows = (emit_end + 1).min(height - 3).saturating_sub(scan_start);
    let tested = (width - 6) * scanned_rows;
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

    struct TestScopedExecutor(&'static [u32]);

    impl eidos_core::BandExecutor for TestScopedExecutor {
        fn worker_count(&self) -> usize {
            self.0.iter().filter(|&&w| w > 0).count().max(1)
        }

        fn run_bands<F>(&self, total_rows: usize, f: F)
        where
            F: Fn(usize, core::ops::Range<usize>) + Sync,
        {
            std::thread::scope(|s| {
                eidos_core::for_each_weighted_band(total_rows, self.0, |idx, range| {
                    let f_ref = &f;
                    s.spawn(move || f_ref(idx, range));
                });
            });
        }

        fn run_bands_mut<F>(&self, total_rows: usize, dst_stride: usize, dst: &mut [u8], f: F)
        where
            F: Fn(usize, core::ops::Range<usize>, &mut [u8]) + Sync,
        {
            std::thread::scope(|s| {
                eidos_core::for_each_weighted_band_mut(
                    total_rows,
                    dst_stride,
                    dst,
                    self.0,
                    |idx, range, slice| {
                        let f_ref = &f;
                        s.spawn(move || f_ref(idx, range, slice));
                    },
                );
            });
        }
    }

    /// Splitting an image into bands manually or via a symmetric/heterogeneous
    /// N-core [`eidos_core::BandExecutor`] produces bit-identical keypoints in
    /// row-major order across every split row, including boundaries right on
    /// corners (testing the 1-row NMS halo).
    #[test]
    fn detect_band_and_ncore_executor_match_full_frame_identically() {
        let (width, height) = (79, 61);
        let pixels = image(width, height, 0, 0xBEEF_1234_5678_9ABC);
        let luma = BorrowedLuma::tight_grey(&pixels, width, height).expect("luma");
        for nms in [true, false] {
            let config = FastConfig {
                threshold: 25,
                nonmax_suppression: nms,
                kind: FastType::Type9_16,
            };
            let mut full_det = FastDetector::new(config);
            let mut want = Vec::new();
            full_det
                .detect(luma.as_borrowed(), &mut want)
                .expect("full");
            assert!(!want.is_empty());

            let mut d0 = FastDetector::new(config);
            let mut d1 = FastDetector::new(config);
            let (mut k0, mut k1) = (Vec::new(), Vec::new());
            for mid in [0usize, 3, 4, 5, height / 2, height - 4, height - 3, height] {
                d0.detect_band(&luma, 0..mid, &mut k0).expect("band 0");
                d1.detect_band(&luma, mid..height, &mut k1).expect("band 1");
                let mut combined = k0.clone();
                combined.extend_from_slice(&k1);
                assert_eq!(combined, want, "nms={nms} mid={mid}");
            }

            let mut exec_det = FastDetector::new(config);
            let mut got = Vec::new();
            exec_det
                .detect_with_executor(&luma, &eidos_core::InlineExecutor, &mut got)
                .expect("inline");
            assert_eq!(got, want, "nms={nms} inline");

            for weights in [&[1u32, 1][..], &[9, 1], &[5, 3, 1], &[1, 1, 1, 1]] {
                exec_det
                    .detect_with_executor(&luma, &TestScopedExecutor(weights), &mut got)
                    .expect("ncore");
                assert_eq!(got, want, "nms={nms} weights={weights:?}");
            }
        }
    }

    /// Exhaustively checks [`has_circular_run9_16`] against a naive circular
    /// run counter over all 65,536 16-bit masks.
    #[test]
    fn circular_run9_bitmask_matches_naive_for_all_16bit_masks() {
        for mask in 0u32..=0xffff {
            let mut max_run = 0u32;
            let mut run = 0u32;
            for k in 0..25 {
                if (mask >> (k % 16)) & 1 != 0 {
                    run += 1;
                    max_run = max_run.max(run);
                } else {
                    run = 0;
                }
            }
            assert_eq!(has_circular_run9_16(mask), max_run >= 9, "mask {mask:#06x}");
        }
    }

    /// The 9/16 row test finds exactly the pixels the per-pixel test does, at
    /// every threshold, on noise and on images of only 0 and 255.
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

    #[cfg(feature = "rayon")]
    #[test]
    fn rayon_fast_matches_serial_bit_for_bit() {
        let (w, h) = (320usize, 240usize);
        let pixels = image(w, h, 0, 42);
        let img = BorrowedLuma::tight_grey(&pixels, w, h).expect("luma");
        let run = |threads: usize| {
            rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build()
                .expect("pool")
                .install(|| {
                    let mut det = FastDetector::new(FastConfig {
                        threshold: 20,
                        nonmax_suppression: true,
                        kind: FastType::Type9_16,
                    });
                    let mut out = Vec::new();
                    det.detect(img.as_borrowed(), &mut out).expect("detect");
                    out
                })
        };
        let serial = run(1);
        let parallel = run(4);
        assert!(!serial.is_empty());
        assert_eq!(serial, parallel);
    }
}
