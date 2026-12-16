//! Shi-Tomasi and Harris corners with OpenCV `goodFeaturesToTrack`
//! semantics (`GFTTDetector`).
//!
//! 1. The response map ([`crate::response`]): the minimum eigenvalue, or the
//!    Harris measure.
//! 2. Responses at most `quality_level` times the largest become zero
//!    (`threshold(..., THRESH_TOZERO)` with the threshold rounded to `f32`).
//! 3. Candidates are the non-zero pixels equal to the maximum of their 3x3
//!    neighbourhood, one pixel in from the border.
//! 4. Candidates are ordered by response, larger first; ties put the later
//!    pixel in row-major order first, as OpenCV's pointer comparison does.
//! 5. With `min_distance >= 1`, a candidate is taken unless an already
//!    taken corner lies closer than `min_distance` (OpenCV's grid of
//!    `round(min_distance)`-sized cells); `max_corners` (0 = all) stops the
//!    walk. Below 1 the first `max_corners` candidates are taken.
//!
//! Corners come out as keypoints with size `block_size`, angle -1 and the
//! response as `response` (`GFTTDetector`'s keypoints).

use crate::grey_dimensions;
use alloc::vec::Vec;
use eidos_core::FrameRef;
use eidos_frame::BorrowedLuma;

#[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
use crate::response::min_eigen_good_features;
use crate::response::{
    CornerMeasure, ReachScratch, ResponseScratch, min_eigen_peaks, response_map, response_map_rows,
    validate_block_size,
};
use crate::route::Route;
use crate::{EidosResult, KeyPoint};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{
    CvMetricsState, CvOperationId, CvPathDeclaration, CvPathKind, CvRun, EidosError, FourCc,
};

/// Configuration of [`GoodFeatures`] (`goodFeaturesToTrack`'s parameters).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GoodFeaturesConfig {
    /// Most corners to return, strongest first; 0 returns every corner.
    pub max_corners: u32,
    /// Fraction of the strongest response a corner needs (`qualityLevel`).
    pub quality_level: f64,
    /// Smallest distance between returned corners, in pixels.
    pub min_distance: f64,
    /// Side of the gradient-sum window (1..=31).
    pub block_size: u32,
    /// Rank with the Harris measure instead of the minimum eigenvalue.
    pub use_harris: bool,
    /// Harris `k`.
    pub harris_k: f32,
}

impl Default for GoodFeaturesConfig {
    /// `GFTTDetector`'s defaults: 1000 corners, quality 0.01, distance 1,
    /// block 3, minimum eigenvalue, `k = 0.04`.
    fn default() -> Self {
        Self {
            max_corners: 1000,
            quality_level: 0.01,
            min_distance: 1.0,
            block_size: 3,
            use_harris: false,
            harris_k: 0.04,
        }
    }
}

/// Good features to track, with its response map and selection buffers.
#[derive(Debug)]
pub struct GoodFeatures {
    config: GoodFeaturesConfig,
    metrics: CvMetricsState,
    scratch: GoodFeaturesScratch,
}

/// Per-worker reusable scratch for parallel dense `response_map_rows` in [`GoodFeatures`].
#[cfg(feature = "rayon")]
#[derive(Debug, Default)]
struct DenseWorkerScratch {
    response: ResponseScratch,
    map: Vec<f32>,
    row_max: Vec<f32>,
    flags: Vec<u8>,
    candidates: Vec<u64>,
    local_max: f32,
    backend: Option<eidos_core::CvBackendKind>,
    err: Option<EidosError>,
}

#[derive(Debug, Default)]
struct GoodFeaturesScratch {
    response: ResponseScratch,
    /// The last three rows of the response map, ring-indexed (the frame's
    /// map is streamed, never held whole).
    map: Vec<f32>,
    /// The response of the last [`GoodFeatures::detect_region`] rectangle.
    region_map: Vec<f32>,
    /// The bound [`GoodFeatures::detect_region`] limits its map with.
    reach: ReachScratch,
    /// Candidates as sort keys: the response's order-preserving bits, then
    /// the pixel index.
    candidates: Vec<u64>,
    /// Three rows' horizontal 3-maxima, ring-indexed, for the 3x3 peak test.
    row_max: Vec<f32>,
    /// One row's peak flags (a byte per pixel, padded to whole words).
    flags: Vec<u8>,
    /// The minimum-distance grid: first taken corner per cell, then a link
    /// per taken corner.
    cell_heads: Vec<u32>,
    links: Vec<u32>,
    /// Pre-allocated per-worker scratch for Rayon row-band `GoodFeatures`.
    #[cfg(feature = "rayon")]
    par_workers: Vec<(ReachScratch, Vec<u64>)>,
    /// Pre-allocated per-worker scratch for Rayon dense `response_map_rows`.
    #[cfg(feature = "rayon")]
    par_dense_workers: Vec<DenseWorkerScratch>,
}

pub(crate) const GOOD_FEATURES_PATHS: &[CvPathDeclaration] = &[
    CvPathDeclaration::new(
        CvOperationId::FeaturesGoodFeatures,
        CvPathKind::Native,
        FourCc::R8,
        FourCc::R8,
        1,
        0,
    ),
    CvPathDeclaration::new(
        CvOperationId::FeaturesGoodFeatures,
        CvPathKind::Native,
        FourCc::GREY,
        FourCc::R8,
        1,
        0,
    ),
    CvPathDeclaration::new(
        CvOperationId::FeaturesGoodFeatures,
        CvPathKind::Native,
        FourCc::NV12,
        FourCc::R8,
        1,
        0,
    ),
];

eidos_core::impl_cv_instrumented_op!(
    GoodFeatures,
    CvOperationId::FeaturesGoodFeatures,
    paths = GOOD_FEATURES_PATHS
);

const NO_LINK: u32 = u32::MAX;

/// A candidate's sort key: `value`'s bits mapped so that unsigned order is
/// `f32::total_cmp` order, above the pixel index.
/// Pushes the candidates of row `y` whose flag bytes are set (`flags[x]`
/// for column `x + 1`), read eight flags a word, lowest column first.
#[inline(always)]
fn push_flagged(flags: &[u8], values: &[f32], base: usize, candidates: &mut Vec<u64>) {
    for (k, word) in flags.chunks_exact(8).enumerate() {
        let mut bits = u64::from_le_bytes(word.try_into().expect("8 flags"));
        while bits != 0 {
            let x = 1 + 8 * k + bits.trailing_zeros() as usize / 8;
            candidates.push(sort_key(values[x - 1], (base + x) as u32));
            bits &= bits - 1;
        }
    }
}

/// [`push_flagged`] with Zbb's `ctz` (one instruction where the base ISA
/// needs about a dozen). Written, untested on board.
///
/// # Safety
/// The core implements Zbb.
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
#[allow(unsafe_code)]
#[target_feature(enable = "zbb")]
unsafe fn push_flagged_zbb(flags: &[u8], values: &[f32], base: usize, candidates: &mut Vec<u64>) {
    push_flagged(flags, values, base, candidates);
}

/// Whether the candidate flags are read with Zbb (a test can turn it off on
/// its thread through `ZBB_OFF`, so one process checks both forms).
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
fn zbb_flags() -> bool {
    #[cfg(test)]
    if ZBB_OFF.with(|off| off.get()) {
        return false;
    }
    eidos_frame::rvv::zbb()
}

#[cfg(all(test, feature = "rvv", target_arch = "riscv64"))]
std::thread_local! {
    /// Test switch: read the flags without Zbb on this thread.
    pub(crate) static ZBB_OFF: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

fn sort_key(value: f32, index: u32) -> u64 {
    let bits = value.to_bits();
    let ordered = if bits >> 31 == 1 {
        !bits
    } else {
        bits | 1 << 31
    };
    (u64::from(ordered) << 32) | u64::from(index)
}

/// The value a [`sort_key`] was made from.
fn key_value(key: u64) -> f32 {
    let ordered = (key >> 32) as u32;
    f32::from_bits(if ordered >> 31 == 1 {
        ordered & !(1 << 31)
    } else {
        !ordered
    })
}

impl GoodFeatures {
    pub fn new(config: GoodFeaturesConfig) -> Self {
        Self {
            config,
            metrics: CvMetricsState::new(CvOperationId::FeaturesGoodFeatures),
            scratch: GoodFeaturesScratch::default(),
        }
    }

    pub fn config(&self) -> GoodFeaturesConfig {
        self.config
    }

    /// The corners of `image`, replacing `out`, strongest first.
    pub fn detect(&mut self, image: BorrowedLuma<'_>, out: &mut Vec<KeyPoint>) -> EidosResult<()> {
        self.detect_routed(image, FourCc::R8, out, Route::best())
    }

    /// [`detect`](Self::detect) on the luma plane of `frame`.
    pub fn detect_frame<'f>(
        &mut self,
        frame: impl Into<FrameRef<'f>>,
        out: &mut Vec<KeyPoint>,
    ) -> EidosResult<()> {
        let frame = frame.into();
        let image = BorrowedLuma::from_frame_ref(frame)?;
        self.detect_routed(image, frame.format().code, out, Route::best())
    }

    /// The response map the last call ranked (row-major, after the quality
    /// threshold zeroed the weak responses).
    pub fn response(&self) -> &[f32] {
        &self.scratch.map
    }

    /// Appends to `out` the corners of `image` inside the rectangle
    /// `(x0, y0, x1, y1)` (ends exclusive) whose response exceeds
    /// `threshold`, in row-major order: the local maxima of their 3x3
    /// neighbourhood, one pixel in from the image border, as
    /// [`detect`](Self::detect) finds them. The threshold is absolute (a
    /// caller takes it from a full-frame detection, so every rectangle is
    /// judged alike), and neither `max_corners` nor `min_distance` applies;
    /// a NaN threshold is an error.
    /// Only a margin of four pixels around the rectangle is read, so each
    /// response is the full frame's. With the minimum eigenvalue at block
    /// size 3, a cheap `f32` bound first finds the last column and row
    /// whose response can exceed `threshold`, and the response map stops
    /// there (the rectangle's top-left and so every value before it are
    /// unchanged; a rectangle no pixel of which can pass costs only the
    /// bound).
    pub fn detect_region(
        &mut self,
        image: BorrowedLuma<'_>,
        rect: (usize, usize, usize, usize),
        threshold: f32,
        out: &mut Vec<KeyPoint>,
    ) -> EidosResult<()> {
        self.detect_region_with(image, rect, threshold, true, out)
    }

    /// [`detect_region`](Self::detect_region), with or without the bound.
    pub(crate) fn detect_region_with(
        &mut self,
        image: BorrowedLuma<'_>,
        rect: (usize, usize, usize, usize),
        threshold: f32,
        bounded: bool,
        out: &mut Vec<KeyPoint>,
    ) -> EidosResult<()> {
        const MARGIN: usize = 4;
        validate(self.config)?;
        if threshold.is_nan() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "good features region threshold must not be NaN",
            });
        }
        let (width, height) = (image.width(), image.height());
        let (x0, y0) = (rect.0, rect.1);
        let (x1, y1) = (rect.2.min(width), rect.3.min(height));
        if x0 >= x1 || y0 >= y1 {
            return Ok(());
        }
        let (sx0, sy0) = (x0.saturating_sub(MARGIN), y0.saturating_sub(MARGIN));
        let (sx1, sy1) = ((x1 + MARGIN).min(width), (y1 + MARGIN).min(height));
        let (sw, sh) = (sx1 - sx0, sy1 - sy0);
        // The pixels a corner can sit on (one in from the border).
        let (cx0, cy0) = (x0.max(1), y0.max(1));
        let (cx1, cy1) = (
            x1.min(width.saturating_sub(1)),
            y1.min(height.saturating_sub(1)),
        );
        if cx0 >= cx1 || cy0 >= cy1 {
            return Ok(());
        }
        let stride = image.stride();
        let data = &image.data()[sy0 * stride + sx0..];
        let sub = BorrowedLuma::grey(data, sw, sh, stride)?;
        let measure = if self.config.use_harris {
            CornerMeasure::Harris {
                k: self.config.harris_k,
            }
        } else {
            CornerMeasure::MinEigenValue
        };
        let scratch = &mut self.scratch;
        let block = self.config.block_size;
        // The last column and row a corner can sit on, and the map's extent:
        // a response is the full rectangle's up to three pixels in from a
        // cut edge, and the 3x3 peak test reads one past the corner.
        let bounded_path = bounded && block == 3 && measure == CornerMeasure::MinEigenValue;
        if bounded_path {
            let window = (cx0 - sx0, cy0 - sy0, cx1 - sx0, cy1 - sy0);
            min_eigen_peaks(
                &sub,
                window,
                threshold,
                &mut scratch.reach,
                Route::best(),
                |x, y, value| {
                    let mut keypoint =
                        KeyPoint::new((sx0 + x) as f32, (sy0 + y) as f32, block as f32);
                    keypoint.response = value;
                    out.push(keypoint);
                },
            );
            return Ok(());
        }
        let (last_x, last_y, mw) = (cx1 - 1, cy1 - 1, sw);
        response_map(
            &sub,
            block,
            measure,
            &mut scratch.response,
            Route::best(),
            &mut scratch.region_map,
        )?;
        let map = &scratch.region_map;
        for y in cy0..=last_y {
            let sy = y - sy0;
            for x in cx0..=last_x {
                let sx = x - sx0;
                let value = map[sy * mw + sx];
                if value <= threshold {
                    continue;
                }
                let is_max = (sy - 1..=sy + 1).all(|yy| {
                    map[yy * mw + sx - 1..=yy * mw + sx + 1]
                        .iter()
                        .all(|&v| v <= value)
                });
                if is_max {
                    let mut keypoint = KeyPoint::new(x as f32, y as f32, block as f32);
                    keypoint.response = value;
                    out.push(keypoint);
                }
            }
        }
        Ok(())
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
                let backend = good_features(&image, config, scratch, route, out)?;
                let mut run = CvRun::new(CvPathKind::Native, backend);
                run.input_pixels = (image.width() * image.height()) as u64;
                run.output_pixels = out.len() as u64;
                Ok(((), run))
            })
    }
}

/// The largest value of `values` (`f32::MIN` when empty), from eight
/// running maxima (the maximum does not depend on the order).
fn max_of(values: &[f32]) -> f32 {
    let mut lanes = [f32::MIN; 8];
    let mut chunks = values.chunks_exact(8);
    for chunk in &mut chunks {
        for (lane, &v) in lanes.iter_mut().zip(chunk) {
            *lane = lane.max(v);
        }
    }
    let tail = chunks.remainder().iter().copied().fold(f32::MIN, f32::max);
    lanes.into_iter().fold(tail, f32::max)
}

fn validate(config: GoodFeaturesConfig) -> EidosResult<()> {
    validate_block_size(config.block_size)?;
    #[cfg(all(target_pointer_width = "32", not(target_os = "linux")))]
    {
        let q = config.quality_level as f32;
        if q.is_nan() || q <= 0.0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "good features quality level must be positive",
            });
        }
        let d = config.min_distance as f32;
        if d.is_nan() || d < 0.0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "good features minimum distance must not be negative",
            });
        }
    }
    #[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
    {
        if config.quality_level.is_nan() || config.quality_level <= 0.0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "good features quality level must be positive",
            });
        }
        if config.min_distance.is_nan() || config.min_distance < 0.0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "good features minimum distance must not be negative",
            });
        }
    }
    if !config.harris_k.is_finite() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "Harris k must be finite",
        });
    }
    Ok(())
}

fn good_features(
    image: &BorrowedLuma<'_>,
    config: GoodFeaturesConfig,
    scratch: &mut GoodFeaturesScratch,
    route: Route,
    out: &mut Vec<KeyPoint>,
) -> EidosResult<eidos_core::CvBackendKind> {
    validate(config)?;
    out.clear();
    let measure = if config.use_harris {
        CornerMeasure::Harris { k: config.harris_k }
    } else {
        CornerMeasure::MinEigenValue
    };
    let GoodFeaturesScratch {
        response,
        map,
        region_map: _,
        reach,
        candidates,
        row_max,
        flags,
        cell_heads,
        links,
        #[cfg(feature = "rayon")]
        par_workers,
        #[cfg(feature = "rayon")]
        par_dense_workers,
    } = scratch;
    let (width, height) = (image.width(), image.height());
    candidates.clear();
    let peaks = width >= 3 && height >= 3;
    #[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
    let fast_result = if peaks
        && config.block_size == 3
        && measure == CornerMeasure::MinEigenValue
        && config.quality_level < 1.0
    {
        min_eigen_good_features(
            image,
            config.quality_level,
            reach,
            #[cfg(feature = "rayon")]
            par_workers,
            route,
            candidates,
            sort_key,
            key_value,
        )
    } else {
        None
    };
    #[cfg(all(target_pointer_width = "32", not(target_os = "linux")))]
    let fast_result: Option<(f32, eidos_core::CvBackendKind)> = None;

    let (threshold, backend) = if let Some(done) = fast_result {
        done
    } else {
        let _ = reach;
        #[cfg(all(target_pointer_width = "32", not(target_os = "linux")))]
        let quality_f32 = config.quality_level as f32;
        #[cfg(all(target_pointer_width = "32", not(target_os = "linux")))]
        let threshold_of = |max: f32| max * quality_f32;
        #[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
        let quality = config.quality_level;
        #[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
        let threshold_of = |max: f32| (f64::from(max) * quality) as f32;

        // The response map streams through a ring of three rows. The threshold
        // is the whole map's maximum times the quality level, known only after
        // the last row, so the 3x3 peaks are kept above the threshold of the
        // maximum so far (never above the final one: the threshold only rises
        // with the maximum) and the candidates are cut to the final threshold at
        // the end. A value above the final threshold is a local maximum of the
        // thresholded map exactly when it is one of the raw map (every neighbour
        // it could lose to is above the threshold too), so the test runs on the
        // raw values.
        //
        // Local maxima: pixels equal to the maximum of their 3x3 neighbourhood
        // (exact whatever the order of the `max`es), from each row's horizontal
        // 3-maxima, three rows kept in a ring. The test runs over a row into one
        // flag byte per pixel (a loop the compiler vectorizes), and the flags are
        // read eight at a time.
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        let zbb = zbb_flags();
        let n = width.saturating_sub(2);
        let horizontal = |row: &[f32], out: &mut [f32]| {
            let (l, c, r) = (&row[..n], &row[1..][..n], &row[2..][..n]);
            let out = &mut out[1..][..n];
            for x in 0..n {
                out[x] = l[x].max(c[x]).max(r[x]);
            }
        };

        #[cfg(feature = "rayon")]
        let par_done = {
            let margin = (config.block_size as usize / 2) + 2;
            let threads = rayon::current_num_threads();
            let workers =
                if peaks && width * height >= 65_536 && height >= 64.max(margin * 4) && threads > 1
                {
                    threads.min(height / (margin * 2).max(32)).max(1)
                } else {
                    1
                };
            if workers > 1 {
                use rayon::prelude::*;
                if par_dense_workers.len() < workers {
                    par_dense_workers.resize_with(workers, || DenseWorkerScratch {
                        candidates: Vec::with_capacity(4096),
                        ..DenseWorkerScratch::default()
                    });
                }
                let band_rows = height.div_ceil(workers);
                let stride = image.stride();
                let data = image.data();
                par_dense_workers[..workers]
                    .par_iter_mut()
                    .enumerate()
                    .for_each(|(w_idx, w)| {
                        w.candidates.clear();
                        w.local_max = f32::MIN;
                        w.backend = None;
                        w.err = None;
                        let y0 = w_idx * band_rows;
                        let y1 = (y0 + band_rows).min(height);
                        if y0 >= y1 {
                            return;
                        }
                        let sy0 = y0.saturating_sub(margin);
                        let sy1 = (y1 + margin).min(height);
                        let sh = sy1 - sy0;
                        let sub = match BorrowedLuma::grey(&data[sy0 * stride..], width, sh, stride)
                        {
                            Ok(s) => s,
                            Err(e) => {
                                w.err = Some(e);
                                return;
                            }
                        };
                        let peak_lo = y0.max(1);
                        let peak_hi = y1.min(height - 1);
                        w.map.clear();
                        w.map.resize(3 * width, 0.0);
                        w.row_max.clear();
                        w.row_max.resize(3 * width, 0.0);
                        w.flags.clear();
                        w.flags.resize(n.next_multiple_of(8), 0);
                        let mut local_max = f32::MIN;
                        let mut floor = threshold_of(local_max);
                        let mut prune_at = 4096usize;
                        let DenseWorkerScratch {
                            response: w_resp,
                            map: w_map,
                            row_max: w_rmax,
                            flags: w_flags,
                            candidates: w_cands,
                            ..
                        } = w;
                        let on_sub_row = |sy: usize, ring: &[f32]| {
                            let gy = sy0 + sy;
                            let slot = sy % 3;
                            let row = &ring[slot * width..(slot + 1) * width];
                            if gy >= y0 && gy < y1 {
                                let row_best = max_of(row);
                                if row_best > local_max {
                                    local_max = row_best;
                                    floor = threshold_of(local_max);
                                }
                            }
                            horizontal(row, &mut w_rmax[slot * width..(slot + 1) * width]);
                            if sy < 2 {
                                return;
                            }
                            let c_sub = sy - 1;
                            let c_glob = sy0 + c_sub;
                            if c_glob < peak_lo || c_glob >= peak_hi {
                                return;
                            }
                            let ring_max = |k: usize| &w_rmax[(k % 3) * width + 1..][..n];
                            let (above, centre, below) =
                                (ring_max(c_sub - 1), ring_max(c_sub), ring_max(c_sub + 1));
                            let values = &ring[(c_sub % 3) * width + 1..][..n];
                            let marks = &mut w_flags[..n];
                            for x in 0..n {
                                let value = values[x];
                                let peak = (value > floor)
                                    & (value == above[x].max(centre[x]).max(below[x]));
                                marks[x] = u8::from(peak);
                            }
                            #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
                            if zbb {
                                // SAFETY: `zbb` is set only where the core has Zbb.
                                #[allow(unsafe_code)]
                                unsafe {
                                    push_flagged_zbb(w_flags, values, c_glob * width, w_cands)
                                };
                            } else {
                                push_flagged(w_flags, values, c_glob * width, w_cands);
                            }
                            #[cfg(not(all(feature = "rvv", target_arch = "riscv64")))]
                            push_flagged(w_flags, values, c_glob * width, w_cands);
                            if w_cands.len() >= prune_at {
                                w_cands.retain(|&key| key_value(key) > floor);
                                prune_at = (2 * w_cands.len()).max(4096);
                            }
                        };
                        match response_map_rows(
                            &sub,
                            config.block_size,
                            measure,
                            w_resp,
                            route,
                            (w_map, 3),
                            on_sub_row,
                        ) {
                            Ok(backend) => {
                                w.local_max = local_max;
                                w.backend = Some(backend);
                            }
                            Err(e) => {
                                w.err = Some(e);
                            }
                        }
                    });
                let mut global_max = f32::MIN;
                let mut backend = eidos_core::CvBackendKind::Scalar;
                for w in &mut par_dense_workers[..workers] {
                    if let Some(e) = w.err.take() {
                        return Err(e);
                    }
                    if w.local_max > global_max {
                        global_max = w.local_max;
                    }
                    if let Some(b) = w.backend {
                        backend = b;
                    }
                }
                let final_thresh = threshold_of(global_max);
                for w in &par_dense_workers[..workers] {
                    candidates.extend(
                        w.candidates
                            .iter()
                            .copied()
                            .filter(|&k| key_value(k) > final_thresh),
                    );
                }
                Some((final_thresh, backend))
            } else {
                None
            }
        };
        #[cfg(not(feature = "rayon"))]
        let par_done: Option<(f32, eidos_core::CvBackendKind)> = None;

        if let Some(done) = par_done {
            done
        } else {
            map.clear();
            map.resize(3 * width, 0.0);
            row_max.clear();
            row_max.resize(3 * width, 0.0);
            flags.clear();
            flags.resize(n.next_multiple_of(8), 0);
            let mut max_value = f32::MIN;
            let mut floor = threshold_of(max_value);
            let mut prune_at = 4096usize;
            let on_row = |y: usize, ring: &[f32]| {
                let slot = y % 3;
                let row = &ring[slot * width..(slot + 1) * width];
                let row_best = max_of(row);
                if row_best > max_value {
                    max_value = row_best;
                    floor = threshold_of(max_value);
                }
                if !peaks {
                    return;
                }
                horizontal(row, &mut row_max[slot * width..(slot + 1) * width]);
                // Row y - 1 has both neighbours now.
                if y < 2 {
                    return;
                }
                let c = y - 1;
                let ring_max = |k: usize| &row_max[(k % 3) * width + 1..][..n];
                let (above, centre, below) = (ring_max(c - 1), ring_max(c), ring_max(c + 1));
                let values = &ring[(c % 3) * width + 1..][..n];
                let marks = &mut flags[..n];
                for x in 0..n {
                    let value = values[x];
                    let peak = (value > floor) & (value == above[x].max(centre[x]).max(below[x]));
                    marks[x] = u8::from(peak);
                }
                #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
                if zbb {
                    // SAFETY: `zbb` is set only where the core has Zbb.
                    #[allow(unsafe_code)]
                    unsafe {
                        push_flagged_zbb(flags, values, c * width, candidates)
                    };
                } else {
                    push_flagged(flags, values, c * width, candidates);
                }
                #[cfg(not(all(feature = "rvv", target_arch = "riscv64")))]
                push_flagged(flags, values, c * width, candidates);
                // Keep the list near the peaks that can still pass.
                if candidates.len() >= prune_at {
                    candidates.retain(|&key| key_value(key) > floor);
                    prune_at = (2 * candidates.len()).max(4096);
                }
            };
            let backend = response_map_rows(
                image,
                config.block_size,
                measure,
                response,
                route,
                (map, 3),
                on_row,
            )?;
            (threshold_of(max_value), backend)
        }
    };
    candidates.retain(|&key| key_value(key) > threshold);
    // Strongest first, then the higher index first (`total_cmp` descending
    // on the value, descending on the index): the keys sorted descending.
    candidates.sort_unstable_by(|a, b| b.cmp(a));

    let max_corners = config.max_corners as usize;
    let push = |out: &mut Vec<KeyPoint>, key: u64| {
        let index = key as u32;
        let (x, y) = (index as usize % width, index as usize / width);
        let mut keypoint = KeyPoint::new(x as f32, y as f32, config.block_size as f32);
        keypoint.response = key_value(key);
        out.push(keypoint);
    };
    #[cfg(all(target_pointer_width = "32", not(target_os = "linux")))]
    let min_dist_spec: Option<(usize, i64)> = {
        let md = config.min_distance as f32;
        if md >= 1.0 {
            let cell = md.round_ties_even() as usize;
            let md_sq = md * md;
            let md_sq_i64 = if md_sq >= i64::MAX as f32 {
                i64::MAX
            } else {
                md_sq.ceil() as i64
            };
            Some((cell, md_sq_i64))
        } else {
            None
        }
    };
    #[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
    let min_dist_spec: Option<(usize, i64)> = if config.min_distance >= 1.0 {
        let cell = config.min_distance.round_ties_even() as usize;
        let min_distance_sq = config.min_distance * config.min_distance;
        // Corner coordinates are exact integers (pixel indices); for integer
        // squared distance `d2`, `d2 as f64 < min_distance_sq` iff
        // `d2 < ceil(min_distance_sq)`.
        let min_distance_sq_i64 = if min_distance_sq >= i64::MAX as f64 {
            i64::MAX
        } else {
            min_distance_sq.ceil() as i64
        };
        Some((cell, min_distance_sq_i64))
    } else {
        None
    };
    if let Some((cell, min_distance_sq_i64)) = min_dist_spec {
        let grid_width = width.div_ceil(cell);
        let grid_height = height.div_ceil(cell);
        cell_heads.clear();
        cell_heads.resize(grid_width * grid_height, NO_LINK);
        links.clear();
        for &key in candidates.iter() {
            let index = key as u32;
            let (x, y) = (index as usize % width, index as usize / width);
            let (cell_x, cell_y) = (x / cell, y / cell);
            let near = |cx: usize, cy: usize, out: &Vec<KeyPoint>| {
                let mut link = cell_heads[cy * grid_width + cx];
                while link != NO_LINK {
                    let corner = out[link as usize];
                    let dx = x as i64 - corner.x as i64;
                    let dy = y as i64 - corner.y as i64;
                    if dx * dx + dy * dy < min_distance_sq_i64 {
                        return true;
                    }
                    link = links[link as usize];
                }
                false
            };
            let mut good = true;
            'cells: for cy in cell_y.saturating_sub(1)..=(cell_y + 1).min(grid_height - 1) {
                for cx in cell_x.saturating_sub(1)..=(cell_x + 1).min(grid_width - 1) {
                    if near(cx, cy, out) {
                        good = false;
                        break 'cells;
                    }
                }
            }
            if good {
                let head = &mut cell_heads[cell_y * grid_width + cell_x];
                links.push(*head);
                *head = out.len() as u32;
                push(out, key);
                if max_corners > 0 && out.len() == max_corners {
                    break;
                }
            }
        }
    } else {
        for &key in candidates.iter() {
            if max_corners > 0 && out.len() == max_corners {
                break;
            }
            push(out, key);
        }
    }
    Ok(backend)
}

#[cfg(all(test, feature = "rayon"))]
mod rayon_tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn rayon_gftt_matches_serial_bit_for_bit() {
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        for &(w, h) in &[(321usize, 205usize), (640, 400)] {
            let mut img = vec![0u8; w * h];
            for y in 0..h {
                for x in 0..w {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    let base = if ((x / 17) ^ (y / 19)) & 1 == 0 {
                        200u8
                    } else {
                        50u8
                    };
                    img[y * w + x] = base.wrapping_add(((seed >> 28) & 15) as u8);
                }
            }
            for use_harris in [false, true] {
                let cfg = GoodFeaturesConfig {
                    max_corners: 250,
                    quality_level: 0.01,
                    min_distance: 8.0,
                    block_size: 3,
                    use_harris,
                    harris_k: 0.04,
                };
                let mut serial_out = Vec::new();
                rayon::ThreadPoolBuilder::new()
                    .num_threads(1)
                    .build()
                    .expect("1t pool")
                    .install(|| {
                        let mut det = GoodFeatures::new(cfg);
                        det.detect(
                            BorrowedLuma::tight_grey(&img, w, h).expect("luma"),
                            &mut serial_out,
                        )
                        .expect("serial");
                    });
                let mut par_out = Vec::new();
                rayon::ThreadPoolBuilder::new()
                    .num_threads(4)
                    .build()
                    .expect("4t pool")
                    .install(|| {
                        let mut det = GoodFeatures::new(cfg);
                        det.detect(
                            BorrowedLuma::tight_grey(&img, w, h).expect("luma"),
                            &mut par_out,
                        )
                        .expect("par 1");
                        det.detect(
                            BorrowedLuma::tight_grey(&img, w, h).expect("luma"),
                            &mut par_out,
                        )
                        .expect("par 2");
                    });
                assert_eq!(
                    serial_out, par_out,
                    "mismatch on {w}x{h} harris={use_harris}"
                );
                assert!(!par_out.is_empty());
            }
        }
    }
}
