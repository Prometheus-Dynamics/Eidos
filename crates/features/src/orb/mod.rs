//! ORB with OpenCV `ORB` semantics (`ORB::create` defaults: 500 features,
//! scale factor 1.2, 8 levels, edge threshold 31, first level 0, `WTA_K`
//! 2, Harris score, patch size 31, FAST threshold 20).
//!
//! Detection, per pyramid level ([`crate::pyramid`]): FAST 9/16 with
//! suppression; points within `edge_threshold` of the level's border are
//! dropped; the strongest `2 n` by FAST score are kept (`n` the level's
//! share of `n_features`, a geometric series as in OpenCV), ranked again by
//! the Harris measure over a 7x7 block, and the strongest `n` kept. Ties at
//! the cut are all kept, as `KeyPointsFilter::retainBest` keeps them. Each
//! point's angle is the intensity centroid's direction over the circular
//! patch (`ICAngles`, with OpenCV's `fastAtan2` polynomial), and its
//! coordinates are scaled to the full-size image.
//!
//! Descriptors: the 256 tests of OpenCV's learned pattern ([`crate::pattern`];
//! a seeded random pattern for other patch sizes, as OpenCV), rotated by the
//! keypoint angle and rounded to pixels, on the smoothed level.
//!
//! Intentional differences from OpenCV:
//!
//! - Keypoints come out level by level, each level strongest first (ties in
//!   detection order). OpenCV's order within a level is whatever its
//!   `nth_element` leaves; the set of keypoints is the same.
//! - The Gaussian smoothing uses separate multiplies and adds. OpenCV fuses
//!   them where the CPU has FMA (AVX2, NEON), so a smoothed pixel very close
//!   to a rounding boundary can differ by one and flip a test.
//! - Only `WTA_K = 2` and `first_level = 0`, and no detection mask.

use crate::grey_dimensions;
use alloc::vec::Vec;
use eidos_core::FrameRef;
use eidos_frame::BorrowedLuma;

use crate::fast::{FastScratch, detect_fast};
use crate::image::round_even;
use crate::pattern::ORB_PATTERN_31;
use crate::pyramid::{PaddedView, Pyramid, level_centre};
use crate::route::Route;
use crate::{BinaryDescriptors, EidosResult, FastConfig, FastType, KeyPoint};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{
    CvBackendKind, CvMetricsState, CvOperationId, CvPathDeclaration, CvPathKind, CvRun, EidosError,
    FourCc,
};

/// Bytes of an ORB (or BRIEF) descriptor: 256 tests.
pub const ORB_DESCRIPTOR_BYTES: usize = 32;

/// The Harris block the pyramid border allows for (OpenCV's
/// `HARRIS_BLOCK_SIZE`); the response itself sums a 7x7 block, as OpenCV's
/// `computeKeyPoints` calls `HarrisResponses` with 7.
const HARRIS_BLOCK_SIZE: usize = 9;
const HARRIS_RESPONSE_BLOCK: usize = 7;
const HARRIS_K: f32 = 0.04;

/// How ORB ranks the FAST corners of a level.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum OrbScore {
    /// The Harris measure (OpenCV's default, `HARRIS_SCORE`).
    #[default]
    Harris,
    /// The FAST score (`FAST_SCORE`).
    Fast,
}

/// Configuration of [`Orb`] (`ORB::create`'s parameters).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OrbConfig {
    /// Keypoints to keep over all levels.
    pub n_features: u32,
    /// Size ratio between consecutive levels (> 1).
    pub scale_factor: f32,
    /// Pyramid levels, the full-size one included.
    pub n_levels: u32,
    /// Points closer than this to a level's border are not detected.
    pub edge_threshold: u32,
    /// Side of the oriented patch (OpenCV's `patchSize`, at least 2).
    pub patch_size: u32,
    /// FAST threshold of the detector.
    pub fast_threshold: u8,
    pub score: OrbScore,
}

impl Default for OrbConfig {
    fn default() -> Self {
        Self {
            n_features: 500,
            scale_factor: 1.2,
            n_levels: 8,
            edge_threshold: 31,
            patch_size: 31,
            fast_threshold: 20,
            score: OrbScore::Harris,
        }
    }
}

/// ORB with its pyramid, detection and descriptor buffers.
#[derive(Debug)]
pub struct Orb {
    config: OrbConfig,
    metrics: CvMetricsState,
    pub(crate) sampler: Sampler,
    pyramid: Pyramid,
    fast: FastScratch,
    level_points: Vec<KeyPoint>,
    responses: Vec<f32>,
    per_level: Vec<usize>,
    /// Half-widths of the circular patch's rows (OpenCV's `umax`).
    umax: Vec<i32>,
    /// `compute`'s keypoints regrouped by octave.
    grouped: Vec<KeyPoint>,
}

pub(crate) const ORB_PATHS: &[CvPathDeclaration] = &[
    CvPathDeclaration::new(
        CvOperationId::FeaturesOrb,
        CvPathKind::Native,
        FourCc::R8,
        FourCc::R8,
        1,
        0,
    ),
    CvPathDeclaration::new(
        CvOperationId::FeaturesOrb,
        CvPathKind::Native,
        FourCc::GREY,
        FourCc::R8,
        1,
        0,
    ),
    CvPathDeclaration::new(
        CvOperationId::FeaturesOrb,
        CvPathKind::Native,
        FourCc::NV12,
        FourCc::R8,
        1,
        0,
    ),
];

#[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
mod armv7;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86;

eidos_core::impl_cv_instrumented_op!(Orb, CvOperationId::FeaturesOrb, paths = ORB_PATHS);

impl Orb {
    pub fn new(config: OrbConfig) -> Self {
        Self {
            config,
            metrics: CvMetricsState::new(CvOperationId::FeaturesOrb),
            sampler: Sampler::new(config.patch_size),
            pyramid: Pyramid::default(),
            fast: FastScratch::default(),
            level_points: Vec::new(),
            responses: Vec::new(),
            per_level: Vec::new(),
            umax: circle_rows(config.patch_size as usize / 2),
            grouped: Vec::new(),
        }
    }

    pub fn config(&self) -> OrbConfig {
        self.config
    }

    /// Detects keypoints and computes their descriptors (OpenCV
    /// `detectAndCompute` without a mask), replacing both outputs.
    pub fn detect_and_compute(
        &mut self,
        image: BorrowedLuma<'_>,
        keypoints: &mut Vec<KeyPoint>,
        descriptors: &mut BinaryDescriptors,
    ) -> EidosResult<()> {
        self.run(
            image,
            FourCc::R8,
            keypoints,
            Some(descriptors),
            Route::best(),
        )
    }

    /// [`detect_and_compute`](Self::detect_and_compute) on the luma plane
    /// of `frame`.
    pub fn detect_and_compute_frame<'f>(
        &mut self,
        frame: impl Into<FrameRef<'f>>,
        keypoints: &mut Vec<KeyPoint>,
        descriptors: &mut BinaryDescriptors,
    ) -> EidosResult<()> {
        let frame = frame.into();
        let image = BorrowedLuma::from_frame_ref(frame)?;
        self.run(
            image,
            frame.format().code,
            keypoints,
            Some(descriptors),
            Route::best(),
        )
    }

    /// Detects keypoints only.
    pub fn detect(
        &mut self,
        image: BorrowedLuma<'_>,
        keypoints: &mut Vec<KeyPoint>,
    ) -> EidosResult<()> {
        self.run(image, FourCc::R8, keypoints, None, Route::best())
    }

    /// Descriptors of given keypoints (OpenCV `compute`): points within
    /// `edge_threshold` of the image border (or off the image, or on a
    /// level too small to exist) are dropped, the rest are
    /// grouped by `octave` (stably) and described at their level with
    /// their `angle`; the pyramid has as many levels as the largest octave
    /// needs.
    pub fn compute(
        &mut self,
        image: BorrowedLuma<'_>,
        keypoints: &mut Vec<KeyPoint>,
        descriptors: &mut BinaryDescriptors,
    ) -> EidosResult<()> {
        let config = self.config;
        validate(config)?;
        self.metrics
            .measure(FourCc::R8, FourCc::R8, grey_dimensions(&image), || {
                if keypoints.iter().any(|k| k.octave < 0) {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "ORB keypoint octaves must not be negative",
                    });
                }
                run_by_image_border(
                    keypoints,
                    image.width(),
                    image.height(),
                    config.edge_threshold,
                );
                // Points off the image (possible with edge threshold 0) cannot
                // be described.
                let (w, h) = (image.width() as f32, image.height() as f32);
                keypoints.retain(|k| k.x >= 0.0 && k.y >= 0.0 && k.x < w && k.y < h);
                let levels = keypoints
                    .iter()
                    .map(|k| k.octave as usize + 1)
                    .max()
                    .unwrap_or(1);
                // Group by octave, keeping the order within each (OpenCV's
                // regrouping when the input is not sorted by level).
                self.grouped.clear();
                for level in 0..levels as i32 {
                    self.grouped
                        .extend(keypoints.iter().filter(|k| k.octave == level).copied());
                }
                keypoints.clear();
                keypoints.extend_from_slice(&self.grouped);
                self.pyramid.build(
                    &image,
                    levels,
                    config.scale_factor,
                    pyramid_border(config),
                    Route::best(),
                );
                let pyramid = &self.pyramid;
                keypoints.retain(|k| {
                    let level = pyramid.levels[k.octave as usize];
                    level.width > 0 && level.height > 0
                });
                let backend = self.pyramid.smooth_around(
                    Route::best(),
                    keypoints,
                    true,
                    self.sampler.reach(true),
                );
                self.sampler
                    .describe(&self.pyramid, keypoints, descriptors, true, Route::best());
                let mut run = CvRun::new(CvPathKind::Native, backend);
                run.input_pixels = (image.width() * image.height()) as u64;
                run.output_pixels = keypoints.len() as u64;
                Ok(((), run))
            })
    }

    pub(crate) fn run(
        &mut self,
        image: BorrowedLuma<'_>,
        format: FourCc,
        keypoints: &mut Vec<KeyPoint>,
        descriptors: Option<&mut BinaryDescriptors>,
        route: Route,
    ) -> EidosResult<()> {
        let config = self.config;
        validate(config)?;
        let Self {
            metrics,
            sampler,
            pyramid,
            fast,
            level_points,
            responses,
            per_level,
            umax,
            ..
        } = self;
        metrics.measure(format, FourCc::R8, grey_dimensions(&image), || {
            pyramid.build(
                &image,
                config.n_levels as usize,
                config.scale_factor,
                pyramid_border(config),
                route,
            );
            let mut backend = detect_keypoints(
                pyramid,
                config,
                umax,
                fast,
                level_points,
                responses,
                per_level,
                route,
                keypoints,
            );
            if let Some(descriptors) = descriptors {
                backend = pyramid.smooth_around(route, keypoints, true, sampler.reach(true));
                sampler.describe(pyramid, keypoints, descriptors, true, route);
            }
            let mut run = CvRun::new(CvPathKind::Native, backend);
            run.input_pixels = (image.width() * image.height()) as u64;
            run.output_pixels = keypoints.len() as u64;
            Ok(((), run))
        })
    }
}

fn validate(config: OrbConfig) -> EidosResult<()> {
    if config.scale_factor.is_nan()
        || config.scale_factor <= 1.0
        || !config.scale_factor.is_finite()
    {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "ORB scale factor must be greater than 1",
        });
    }
    if config.n_levels == 0 || config.n_levels > 32 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "ORB level count must be in 1..=32",
        });
    }
    if config.patch_size < 2 || config.patch_size > 255 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "ORB patch size must be in 2..=255",
        });
    }
    if config.edge_threshold > 4096 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "ORB edge threshold must be at most 4096",
        });
    }
    Ok(())
}

/// OpenCV's pyramid padding: the edge threshold, the rotated patch's reach
/// or the Harris block's, plus one.
fn pyramid_border(config: OrbConfig) -> usize {
    let half_patch = config.patch_size as usize / 2;
    let desc_patch = (half_patch as f64 * core::f64::consts::SQRT_2).ceil() as usize;
    (config.edge_threshold as usize).max(desc_patch.max(HARRIS_BLOCK_SIZE / 2)) + 1
}

/// ORB's test pattern for `patch_size` (OpenCV's learned pattern at 31,
/// its seeded random one otherwise): test `t` compares `(x0, y0)` with
/// `(x1, y1)`. With [`orb_pyramid_border`] and [`orb_validate`], what a GPU
/// form of [`Orb::compute`] and [`crate::Brief`] needs (eidos-daedalus).
#[doc(hidden)]
pub fn orb_test_pattern(patch_size: u32) -> Vec<[i8; 4]> {
    if patch_size == 31 {
        ORB_PATTERN_31.to_vec()
    } else {
        random_pattern(patch_size as i32)
    }
}

/// The padding of [`Orb`]'s pyramid for `config`.
#[doc(hidden)]
pub fn orb_pyramid_border(config: OrbConfig) -> usize {
    pyramid_border(config)
}

/// [`Orb`]'s check of `config`.
#[doc(hidden)]
pub fn orb_validate(config: OrbConfig) -> EidosResult<()> {
    validate(config)
}

/// `KeyPointsFilter::runByImageBorder`.
pub(crate) fn run_by_image_border(
    keypoints: &mut Vec<KeyPoint>,
    width: usize,
    height: usize,
    border: u32,
) {
    if border == 0 {
        return;
    }
    let b = border as usize;
    if height <= 2 * b || width <= 2 * b {
        keypoints.clear();
        return;
    }
    let (lo, hi_x, hi_y) = (b as f32, (width - b) as f32, (height - b) as f32);
    keypoints.retain(|k| lo <= k.x && k.x < hi_x && lo <= k.y && k.y < hi_y);
}

/// `KeyPointsFilter::retainBest`: every point at least as strong as the
/// `n`-th strongest, in their order.
fn retain_best(points: &mut Vec<KeyPoint>, n: usize, responses: &mut Vec<f32>) {
    if points.len() <= n {
        return;
    }
    if n == 0 {
        points.clear();
        return;
    }
    responses.clear();
    responses.extend(points.iter().map(|k| k.response));
    let (_, &mut cut, _) = responses.select_nth_unstable_by(n - 1, |a, b| b.total_cmp(a));
    points.retain(|k| k.response >= cut);
}

/// Each level's share of `n_features` (OpenCV's `nfeaturesPerLevel`).
fn features_per_level(config: OrbConfig, out: &mut Vec<usize>) {
    out.clear();
    let levels = config.n_levels as usize;
    let factor = (1.0 / f64::from(config.scale_factor)) as f32;
    let mut desired = config.n_features as f32 * (1.0 - factor)
        / (1.0 - f64::from(factor).powf(levels as f64) as f32);
    let mut sum = 0usize;
    for _ in 0..levels - 1 {
        let n = desired.round_ties_even().max(0.0) as usize;
        out.push(n);
        sum += n;
        desired *= factor;
    }
    out.push((config.n_features as usize).saturating_sub(sum));
}

fn detect_keypoints(
    pyramid: &Pyramid,
    config: OrbConfig,
    umax: &[i32],
    fast: &mut FastScratch,
    level_points: &mut Vec<KeyPoint>,
    responses: &mut Vec<f32>,
    per_level: &mut Vec<usize>,
    route: Route,
    out: &mut Vec<KeyPoint>,
) -> CvBackendKind {
    out.clear();
    features_per_level(config, per_level);
    let fast_config = FastConfig {
        threshold: config.fast_threshold,
        nonmax_suppression: true,
        kind: FastType::Type9_16,
    };
    let half_patch = config.patch_size as usize / 2;
    let mut backend = CvBackendKind::Scalar;
    for (level, info) in pyramid.levels.iter().enumerate() {
        if info.width == 0 || info.height == 0 {
            continue;
        }
        let wanted = per_level[level];
        let image = pyramid.level(level);
        let view = pyramid.padded(level);
        let kind = detect_fast(&image, fast_config, fast, route, level_points);
        if level == 0 {
            backend = kind;
        }
        run_by_image_border(level_points, info.width, info.height, config.edge_threshold);
        let keep = match config.score {
            OrbScore::Harris => 2 * wanted,
            OrbScore::Fast => wanted,
        };
        retain_best(level_points, keep, responses);
        if config.score == OrbScore::Harris {
            #[cfg(feature = "rayon")]
            if level_points.len() >= 128
                && info.width * info.height >= 100_000
                && rayon::current_num_threads() > 1
            {
                use rayon::prelude::*;
                let chunk =
                    (level_points.len() / (rayon::current_num_threads() * 4)).clamp(16, 128);
                level_points.par_chunks_mut(chunk).for_each(|pts| {
                    for point in pts {
                        point.response =
                            harris_response(view, point.x as isize, point.y as isize, route);
                    }
                });
            } else {
                for point in level_points.iter_mut() {
                    point.response =
                        harris_response(view, point.x as isize, point.y as isize, route);
                }
            }
            #[cfg(not(feature = "rayon"))]
            for point in level_points.iter_mut() {
                point.response = harris_response(view, point.x as isize, point.y as isize, route);
            }
            retain_best(level_points, wanted, responses);
        }
        // Strongest first; ties in detection (row-major) order.
        level_points.sort_unstable_by(|a, b| {
            b.response
                .total_cmp(&a.response)
                .then(a.y.total_cmp(&b.y))
                .then(a.x.total_cmp(&b.x))
        });
        let patch_scale = config.patch_size as f32 * info.scale;
        let octave = level as i32;
        #[cfg(feature = "rayon")]
        if level_points.len() >= 128
            && info.width * info.height >= 100_000
            && rayon::current_num_threads() > 1
        {
            use rayon::prelude::*;
            let chunk = (level_points.len() / (rayon::current_num_threads() * 4)).clamp(16, 128);
            level_points.par_chunks_mut(chunk).for_each(|pts| {
                for point in pts {
                    point.angle = ic_angle(
                        view,
                        point.x as isize,
                        point.y as isize,
                        umax,
                        half_patch,
                        route,
                    );
                    point.octave = octave;
                    point.size = patch_scale;
                    point.x *= info.scale;
                    point.y *= info.scale;
                }
            });
        } else {
            for point in level_points.iter_mut() {
                point.angle = ic_angle(
                    view,
                    point.x as isize,
                    point.y as isize,
                    umax,
                    half_patch,
                    route,
                );
                point.octave = octave;
                point.size = patch_scale;
                point.x *= info.scale;
                point.y *= info.scale;
            }
        }
        #[cfg(not(feature = "rayon"))]
        for point in level_points.iter_mut() {
            point.angle = ic_angle(
                view,
                point.x as isize,
                point.y as isize,
                umax,
                half_patch,
                route,
            );
            point.octave = octave;
            point.size = patch_scale;
            point.x *= info.scale;
            point.y *= info.scale;
        }
        out.extend_from_slice(level_points);
    }
    backend
}

/// ORB's `HarrisResponses` at one point: Sobel sums over the 7x7 block in
/// integers, then the Harris measure in `f32` at OpenCV's scale.
/// The integer sums are exact on every route.
fn harris_response(image: PaddedView<'_>, x0: isize, y0: isize, route: Route) -> f32 {
    let sums = match route {
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        Route::X86 => x86::harris_sums(image, x0, y0),
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => neon::harris_sums(image, x0, y0),
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        Route::Rvv => rvv::harris_sums(image, x0, y0),
        #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
        Route::Armv7 => armv7::harris_sums(image, x0, y0),
        _ => None,
    };
    let (a, b, c) = sums.unwrap_or_else(|| harris_sums(image, x0, y0));
    let scale = 1.0 / ((1 << 2) as f32 * HARRIS_RESPONSE_BLOCK as f32 * 255.0);
    let scale_sq_sq = scale * scale * scale * scale;
    let (a, b, c) = (a as f32, b as f32, c as f32);
    ((a * b - c * c) - HARRIS_K * (a + b) * (a + b)) * scale_sq_sq
}

/// `sum ix^2`, `sum iy^2` and `sum ix iy` of the Sobel derivatives over
/// the 7x7 block around `(x0, y0)`.
fn harris_sums(image: PaddedView<'_>, x0: isize, y0: isize) -> (i32, i32, i32) {
    let r = (HARRIS_RESPONSE_BLOCK / 2) as isize;
    const W: usize = HARRIS_RESPONSE_BLOCK;
    // Per row of the block and the rows around it, per column:
    // `d = p(x + 1) - p(x - 1)` and `s = p(x - 1) + 2 p(x) + p(x + 1)`, so
    // `ix = d(y - 1) + 2 d(y) + d(y + 1)` and `iy = s(y + 1) - s(y - 1)`:
    // the Sobel sums above, regrouped (integers, so exact).
    let mut d = [[0i32; W]; W + 2];
    let mut sm = [[0i32; W]; W + 2];
    let (data, origin, stride) = image.raw();
    for (row, y) in (y0 - r - 1..=y0 + r + 1).enumerate() {
        // The block's row with one pixel either side: `line[col + 1]` is
        // column `x0 - r + col`, with its neighbours at `col` and `col + 2`.
        let start = (origin as isize + y * stride as isize + x0 - r - 1) as usize;
        let line = &data[start..start + W + 2];
        for (col, window) in line.windows(3).enumerate() {
            let (l, c, rr) = (
                i32::from(window[0]),
                i32::from(window[1]),
                i32::from(window[2]),
            );
            d[row][col] = rr - l;
            sm[row][col] = l + 2 * c + rr;
        }
    }
    let (mut a, mut b, mut c) = (0i32, 0i32, 0i32);
    for row in 1..=W {
        for col in 0..W {
            let ix = d[row - 1][col] + 2 * d[row][col] + d[row + 1][col];
            let iy = sm[row + 1][col] - sm[row - 1][col];
            a += ix * ix;
            b += iy * iy;
            c += ix * iy;
        }
    }
    (a, b, c)
}

/// The half-widths of the circular patch's rows (OpenCV's `umax`).
fn circle_rows(half_patch: usize) -> Vec<i32> {
    let mut umax = alloc::vec![0i32; half_patch + 2];
    let sqrt2 = 2f32.sqrt();
    let vmax = (half_patch as f32 * sqrt2 / 2.0 + 1.0).floor() as usize;
    let vmin = (half_patch as f32 * sqrt2 / 2.0).ceil() as usize;
    let hp = half_patch as f64;
    for v in 0..=vmax.min(half_patch + 1) {
        umax[v] = (hp * hp - (v * v) as f64).max(0.0).sqrt().round_ties_even() as i32;
    }
    let mut v0 = 0usize;
    let mut v = half_patch;
    while v >= vmin && v > 0 {
        while umax[v0] == umax[v0 + 1] {
            v0 += 1;
        }
        umax[v] = v0 as i32;
        v0 += 1;
        v -= 1;
    }
    umax
}

/// ORB's `ICAngles`: the direction of the intensity centroid, in degrees
/// (the integer moments are exact on every route).
fn ic_angle(
    image: PaddedView<'_>,
    x: isize,
    y: isize,
    umax: &[i32],
    half_patch: usize,
    route: Route,
) -> f32 {
    let moments = match route {
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        Route::X86 => x86::ic_moments(image, x, y, umax, half_patch),
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => neon::ic_moments(image, x, y, umax, half_patch),
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        Route::Rvv => rvv::ic_moments(image, x, y, umax, half_patch),
        #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
        Route::Armv7 => armv7::ic_moments(image, x, y, umax, half_patch),
        _ => None,
    };
    let (m01, m10) = moments.unwrap_or_else(|| ic_moments(image, x, y, umax, half_patch));
    fast_atan2(m01 as f32, m10 as f32)
}

/// The patch's moments `m01` and `m10` around `(x, y)`.
fn ic_moments(
    image: PaddedView<'_>,
    x: isize,
    y: isize,
    umax: &[i32],
    half_patch: usize,
) -> (i32, i32) {
    let half = half_patch as isize;
    let (mut m01, mut m10) = (0i32, 0i32);
    // Rows of the patch as slices: `row(v)` is the pixels `x - d ..= x + d`
    // of row `y + v` (sign-aware), whose u-th entry is column `x + u`.
    let (data, origin, stride) = image.raw();
    let centre = (origin as isize + y * stride as isize + x) as usize;
    let stride = stride as isize;
    let row_at = |offset: isize, d: isize| -> &[u8] {
        let start = (centre as isize + offset - d) as usize;
        &data[start..start + (2 * d + 1) as usize]
    };
    {
        let line = row_at(0, half);
        for (i, &p) in line.iter().enumerate() {
            m10 += (i as i32 - half as i32) * i32::from(p);
        }
    }
    for v in 1..=half {
        let d = umax[v as usize] as isize;
        let below = row_at(v * stride, d);
        let above = row_at(-v * stride, d);
        let mut v_sum = 0i32;
        for (i, (&p, &m)) in below.iter().zip(above).enumerate() {
            let (p, m) = (i32::from(p), i32::from(m));
            let u = i as i32 - d as i32;
            v_sum += p - m;
            m10 += u * (p + m);
        }
        m01 += v as i32 * v_sum;
    }
    (m01, m10)
}

/// OpenCV `fastAtan2`: degrees in `[0, 360)` from a degree-7 polynomial.
pub(crate) fn fast_atan2(y: f32, x: f32) -> f32 {
    const DEG: f32 = (180.0 / core::f64::consts::PI) as f32;
    // OpenCV's coefficients as `f32` (`0.9997878412794807f` and so on).
    let p1 = 0.999_787_87_f32 * DEG;
    let p3 = -0.325_808_4_f32 * DEG;
    let p5 = 0.155_578_66_f32 * DEG;
    let p7 = -0.044_326_555_f32 * DEG;
    let (ax, ay) = (x.abs(), y.abs());
    let mut a = if ax >= ay {
        let c = ay / (ax + f64::EPSILON as f32);
        let c2 = c * c;
        (((p7 * c2 + p5) * c2 + p3) * c2 + p1) * c
    } else {
        let c = ax / (ay + f64::EPSILON as f32);
        let c2 = c * c;
        90.0 - (((p7 * c2 + p5) * c2 + p3) * c2 + p1) * c
    };
    if x < 0.0 {
        a = 180.0 - a;
    }
    if y < 0.0 {
        a = 360.0 - a;
    }
    a
}

/// Points of the descriptor tests: test `t` compares point `2t` with
/// point `2t + 1`.
const TEST_POINTS: usize = 512;

/// The descriptor tests and their sampling.
#[derive(Debug)]
pub(crate) struct Sampler {
    /// Point coordinates relative to the keypoint, as `f32`.
    xs: Vec<f32>,
    ys: Vec<f32>,
    /// The same split by side of the test: `[first x, first y, second x,
    /// second y]`, test by test (the vector kernels' layout).
    sides: [Vec<f32>; 4],
    /// Rotated, rounded offsets of the points from the keypoint's pixel.
    offsets: Vec<i32>,
    reach_steered: usize,
    reach_upright: usize,
}

impl Sampler {
    pub(crate) fn new(patch_size: u32) -> Self {
        let pattern = if patch_size == 31 {
            ORB_PATTERN_31.to_vec()
        } else {
            random_pattern(patch_size as i32)
        };
        let mut max_sq = 0u32;
        let mut max_coord = 0u32;
        for &[x0, y0, x1, y1] in &pattern {
            for (x, y) in [(x0, y0), (x1, y1)] {
                let ax = x.unsigned_abs() as u32;
                let ay = y.unsigned_abs() as u32;
                max_coord = max_coord.max(ax.max(ay));
                max_sq = max_sq.max(ax * ax + ay * ay);
            }
        }
        let r = max_sq.isqrt();
        let ceil_r = if r * r < max_sq { r + 1 } else { r };
        let reach_steered = (ceil_r + 1) as usize;
        let reach_upright = max_coord as usize;
        let points = pattern
            .iter()
            .flat_map(|&[x0, y0, x1, y1]| [(x0, y0), (x1, y1)]);
        let (xs, ys): (Vec<f32>, Vec<f32>) =
            points.map(|(x, y)| (f32::from(x), f32::from(y))).unzip();
        let side = |values: &[f32], second: usize| -> Vec<f32> {
            values.iter().skip(second).step_by(2).copied().collect()
        };
        let sides = [side(&xs, 0), side(&ys, 0), side(&xs, 1), side(&ys, 1)];
        Self {
            xs,
            ys,
            sides,
            offsets: alloc::vec![0; TEST_POINTS],
            reach_steered,
            reach_upright,
        }
    }

    /// A bound on how far (in either coordinate) a test point lands from
    /// the described pixel: the point's distance from the keypoint, rounded
    /// up, plus one for the rotation's rounding (`steered`); otherwise the
    /// largest coordinate.
    #[inline]
    pub(crate) fn reach(&self, steered: bool) -> usize {
        if steered {
            self.reach_steered
        } else {
            self.reach_upright
        }
    }

    /// Descriptors of `keypoints` (full-size coordinates) on the smoothed
    /// pyramid: `steered`, on each point's octave and rotated by its angle
    /// (ORB); otherwise upright on level 0 (BRIEF). `route`'s kernel
    /// describes the keypoints whose tests it can reach in bounds.
    pub(crate) fn describe(
        &mut self,
        pyramid: &Pyramid,
        keypoints: &[KeyPoint],
        descriptors: &mut BinaryDescriptors,
        steered: bool,
        route: Route,
    ) {
        descriptors.reset(ORB_DESCRIPTOR_BYTES);
        if keypoints.is_empty() {
            return;
        }
        let reach = self.reach(steered);
        let Self {
            xs,
            ys,
            sides,
            offsets,
            ..
        } = self;
        let _ = (&sides, reach);
        if !steered {
            // Unrotated BRIEF: every keypoint is on level 0 with (a, b) = (1, 0),
            // so the 256 (first, second) byte offset pairs are constant across
            // all keypoints.
            let info = pyramid.levels[0];
            let image = pyramid.smoothed_padded(0);
            let stride = image.stride();
            let row = stride as i32;
            let (first, second) = offsets.split_at_mut(TEST_POINTS / 2);
            for t in 0..TEST_POINTS / 2 {
                first[t] = sides[1][t] as i32 * row + sides[0][t] as i32;
                second[t] = sides[3][t] as i32 * row + sides[2][t] as i32;
            }
            let first_ro: &[i32] = first;
            let second_ro: &[i32] = second;
            #[cfg(feature = "rayon")]
            if keypoints.len() >= 128
                && info.width * info.height >= 100_000
                && rayon::current_num_threads() > 1
            {
                use rayon::prelude::*;
                let wpr = descriptors.words_per_row();
                let all_words = descriptors.resize_zeroed(keypoints.len());
                let chunk = (keypoints.len() / (rayon::current_num_threads() * 4)).clamp(32, 256);
                keypoints
                    .par_chunks(chunk)
                    .zip(all_words.par_chunks_mut(chunk * wpr))
                    .for_each(|(kps, out_words)| {
                        for (keypoint, words) in kps.iter().zip(out_words.chunks_exact_mut(wpr)) {
                            describe_one_upright(
                                image, info, stride, reach, first_ro, second_ro, route, keypoint,
                                words,
                            );
                        }
                    });
                return;
            }
            for keypoint in keypoints {
                let words = descriptors.push_zeroed();
                describe_one_upright(
                    image, info, stride, reach, first_ro, second_ro, route, keypoint, words,
                );
            }
            return;
        }
        #[cfg(feature = "rayon")]
        if keypoints.len() >= 128
            && pyramid.levels[0].width * pyramid.levels[0].height >= 100_000
            && rayon::current_num_threads() > 1
        {
            use rayon::prelude::*;
            let wpr = descriptors.words_per_row();
            let all_words = descriptors.resize_zeroed(keypoints.len());
            let chunk = (keypoints.len() / (rayon::current_num_threads() * 4)).clamp(16, 128);
            let xs_s: &[f32] = xs;
            let ys_s: &[f32] = ys;
            keypoints
                .par_chunks(chunk)
                .zip(all_words.par_chunks_mut(chunk * wpr))
                .for_each(|(kps, out_words)| {
                    let mut local_offsets = [0i32; TEST_POINTS];
                    for (keypoint, words) in kps.iter().zip(out_words.chunks_exact_mut(wpr)) {
                        describe_one_steered(
                            pyramid,
                            xs_s,
                            ys_s,
                            sides,
                            reach,
                            route,
                            keypoint,
                            &mut local_offsets,
                            words,
                        );
                    }
                });
            return;
        }
        for keypoint in keypoints {
            let words = descriptors.push_zeroed();
            describe_one_steered(
                pyramid, xs, ys, sides, reach, route, keypoint, offsets, words,
            );
        }
    }
}

#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn describe_one_upright(
    image: PaddedView<'_>,
    info: crate::pyramid::Level,
    stride: isize,
    reach: usize,
    first: &[i32],
    second: &[i32],
    route: Route,
    keypoint: &KeyPoint,
    words: &mut [u64],
) {
    let _ = (reach, route);
    let (cx, cy) = level_centre(keypoint, info);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    if route == Route::X86 && x86::describe_offsets(image, cx, cy, reach, first, second, words) {
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if route == Route::Neon && neon::describe_offsets(image, cx, cy, reach, first, second, words) {
        return;
    }
    let centre = cy * stride + cx;
    for (word, (f, s)) in words
        .iter_mut()
        .zip(first.chunks_exact(64).zip(second.chunks_exact(64)))
    {
        let mut bits = 0u64;
        for (bit, (&fo, &so)) in f.iter().zip(s).enumerate() {
            let less =
                image.at_offset(centre + fo as isize) < image.at_offset(centre + so as isize);
            bits |= u64::from(less) << bit;
        }
        *word = bits;
    }
}

#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn describe_one_steered(
    pyramid: &Pyramid,
    xs: &[f32],
    ys: &[f32],
    sides: &[Vec<f32>; 4],
    reach: usize,
    route: Route,
    keypoint: &KeyPoint,
    offsets: &mut [i32],
    words: &mut [u64],
) {
    let _ = (sides, reach);
    let level = keypoint.octave as usize;
    let info = pyramid.levels[level];
    let image = pyramid.smoothed_padded(level);
    let (cx, cy) = level_centre(keypoint, info);
    let angle = keypoint.angle * (core::f64::consts::PI / 180.0) as f32;
    let (a, b) = (f64::from(angle).cos() as f32, f64::from(angle).sin() as f32);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    if route == Route::X86 && x86::describe(image, cx, cy, a, b, sides, reach, words) {
        return;
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if route == Route::Rvv && rvv::describe(image, cx, cy, a, b, sides, reach, words) {
        return;
    }
    let stride = image.stride();
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if route == Route::Neon {
        let (first, second) = offsets.split_at_mut(TEST_POINTS / 2);
        neon::rotated_offsets(sides, a, b, stride as i32, first, second);
        if neon::describe_offsets(image, cx, cy, reach, first, second, words) {
            return;
        }
        let centre = cy * stride + cx;
        for (word, (first, second)) in words
            .iter_mut()
            .zip(first.chunks_exact(64).zip(second.chunks_exact(64)))
        {
            let mut bits = 0u64;
            for (bit, (&f, &s)) in first.iter().zip(second).enumerate() {
                let less =
                    image.at_offset(centre + f as isize) < image.at_offset(centre + s as isize);
                bits |= u64::from(less) << bit;
            }
            *word = bits;
        }
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    if route == Route::Armv7 {
        let (first, second) = offsets.split_at_mut(TEST_POINTS / 2);
        if armv7::rotated_offsets(sides, a, b, stride as i32, first, second) {
            let centre = cy * stride + cx;
            for (word, (first, second)) in words
                .iter_mut()
                .zip(first.chunks_exact(64).zip(second.chunks_exact(64)))
            {
                let mut bits = 0u64;
                for (bit, (&f, &s)) in first.iter().zip(second).enumerate() {
                    let less =
                        image.at_offset(centre + f as isize) < image.at_offset(centre + s as isize);
                    bits |= u64::from(less) << bit;
                }
                *word = bits;
            }
            return;
        }
    }
    let _ = route;
    let row = stride as i32;
    for ((offset, &px), &py) in offsets.iter_mut().zip(xs.iter()).zip(ys.iter()) {
        let x = px * a - py * b;
        let y = px * b + py * a;
        *offset = round_even(y) as i32 * row + round_even(x) as i32;
    }
    let centre = cy * stride + cx;
    for (word, pairs) in words.iter_mut().zip(offsets.chunks_exact(128)) {
        let mut bits = 0u64;
        for (bit, pair) in pairs.chunks_exact(2).enumerate() {
            let first = image.at_offset(centre + pair[0] as isize);
            let second = image.at_offset(centre + pair[1] as isize);
            bits |= u64::from(first < second) << bit;
        }
        *word = bits;
    }
}

/// `makeRandomPattern`: 512 points from OpenCV's `RNG(0x34985739)`.
fn random_pattern(patch_size: i32) -> Vec<[i8; 4]> {
    let mut state: u64 = 0x3498_5739;
    let mut next = || {
        state = u64::from(state as u32) * 4_164_903_690 + (state >> 32);
        state as u32
    };
    let (lo, hi) = (-patch_size / 2, patch_size / 2 + 1);
    let mut uniform = || (next() % (hi - lo) as u32) as i32 + lo;
    (0..256)
        .map(|_| {
            let (x0, y0, x1, y1) = (uniform(), uniform(), uniform(), uniform());
            [x0 as i8, y0 as i8, x1 as i8, y1 as i8]
        })
        .collect()
}
