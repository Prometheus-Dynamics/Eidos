//! Pyramidal Lucas-Kanade sparse optical flow with OpenCV
//! `calcOpticalFlowPyrLK` semantics.
//!
//! Each point is tracked coarse to fine. On every level the window of the
//! previous image around the point and its Scharr derivatives give the
//! spatial gradient matrix; Newton steps then move the point in the current
//! image until a step is shorter than the criteria's epsilon, the step count
//! reaches the criteria's maximum, or the steps start to oscillate (a step
//! that undoes the last one is halved and ends the level). The level's
//! result, doubled, starts the next finer level.
//!
//! The quantities follow OpenCV so its thresholds carry over:
//!
//! - the window is `2 * window_radius + 1` pixels square (`winSize`);
//! - `pyramid_levels` counts the levels including the full-size one, so it
//!   is OpenCV's `maxLevel + 1`. Levels whose side would be smaller than the
//!   window are dropped, as `buildOpticalFlowPyramid` drops them;
//! - `max_iterations` and `epsilon` are the termination criteria's
//!   `maxCount` and `epsilon` (a step stops the level when its length is at
//!   most `epsilon` pixels);
//! - `min_eigenvalue` is `minEigThreshold`: the smaller eigenvalue of the
//!   gradient matrix built from Scharr derivatives at OpenCV's scale (the
//!   `[3, 10, 3]` kernel, 32 times the per-pixel gradient), divided by
//!   `2^20` and by the window area. A point under it on the full-size level
//!   is [`SparseFlowStatus::LowTexture`];
//! - the error is OpenCV's default `err`: the mean absolute difference, in
//!   grey levels, between the previous window and the tracked window in the
//!   current image. It is zero for a point that was not tracked.
//!
//! [`SparseFlowStatus::Tracked`] is OpenCV's `status = 1`; every other
//! status is `status = 0`. A window that leaves the image by more than its
//! own size is [`SparseFlowStatus::OutOfBounds`], and a point whose solve
//! turns non-finite is [`SparseFlowStatus::NotConverged`]. Like OpenCV, a
//! point that reaches the step limit without meeting epsilon is still
//! tracked.
//!
//! The pyramid levels come from [`eidos_filter::ImagePyramid`] (2x2 area
//! reduction rather than OpenCV's 5x5 Gaussian, so results agree with
//! OpenCV to sub-pixel noise rather than bit for bit). Pixels outside a
//! level read as the reflect-101 border and derivatives outside it as zero,
//! as OpenCV pads its pyramids. Interpolation is bilinear in `f32`.

use crate::{
    EidosResult, FlowVector, MotionPoint, SparseFlowObservation, SparseFlowStatus,
    SparseLucasKanade, SparseLucasKanadeArgs, SparseLucasKanadeConfig,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{
    CvBackendKind, CvDimensions, CvMetricsState, CvOperationId, CvRun, EidosError, FourCc,
    FrameLease,
};
use eidos_filter::{FrameToOwnedPyramidArgs, ImagePyramid, ImagePyramidConfig};
use eidos_frame::{LumaPolicy, luma_source};

use super::planning::{
    SPARSE_LUCAS_KANADE_PATHS, validate_flow_points, validate_sparse_lucas_kanade_config,
};
use crate::luma_pair::{luma_pair_path, luma_pair_rows};

/// OpenCV's `FLT_SCALE`: the gradient matrix of Scharr derivatives at the
/// kernel's scale is divided by `2^20`. With derivatives at the per-pixel
/// scale (the kernel's output over 32) that is a division by 1024.
const GRADIENT_SCALE: f32 = 1.0 / 1024.0;

/// Tracks `args.points` from `args.prev` into `args.current`, one
/// observation per point, in order.
pub fn track_sparse_lucas_kanade(
    args: SparseLucasKanadeArgs<'_>,
    config: SparseLucasKanadeConfig,
) -> EidosResult<Vec<SparseFlowObservation>> {
    let mut out = Vec::with_capacity(args.points.len());
    SparseLucasKanade::new(config).track_into(args, &mut out)?;
    Ok(out)
}

impl SparseLucasKanadeConfig {
    /// The configuration of an OpenCV `calcOpticalFlowPyrLK` call:
    /// `winSize` (an even size takes the next odd one), `maxLevel`, the
    /// termination criteria's `maxCount` and `epsilon`, and
    /// `minEigThreshold`.
    pub fn opencv(
        window_size: u32,
        max_level: u8,
        max_count: u16,
        epsilon: f32,
        min_eig_threshold: f32,
    ) -> Self {
        Self {
            window_radius: window_size / 2,
            pyramid_levels: max_level.saturating_add(1),
            max_iterations: max_count,
            epsilon,
            min_eigenvalue: min_eig_threshold,
            luma_policy: LumaPolicy::PreferNative,
        }
    }
}

impl SparseLucasKanade {
    pub fn new(config: SparseLucasKanadeConfig) -> Self {
        Self {
            config,
            metrics: CvMetricsState::new(CvOperationId::MotionSparseLucasKanade),
            workspace: LucasKanadeWorkspace::default(),
        }
    }

    pub fn config(&self) -> SparseLucasKanadeConfig {
        self.config
    }

    /// Tracks `args.points`, replacing `out` with one observation per point.
    pub fn track_into(
        &mut self,
        args: SparseLucasKanadeArgs<'_>,
        out: &mut Vec<SparseFlowObservation>,
    ) -> EidosResult<()> {
        self.track_impl(args, None, out)
    }

    /// [`track_into`](Self::track_into) starting each point from a guess of
    /// where it is in the current frame (OpenCV's
    /// `OPTFLOW_USE_INITIAL_FLOW`), such as a motion model's prediction.
    pub fn track_from_guesses_into(
        &mut self,
        args: SparseLucasKanadeArgs<'_>,
        guesses: &[MotionPoint],
        out: &mut Vec<SparseFlowObservation>,
    ) -> EidosResult<()> {
        if guesses.len() != args.points.len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "sparse Lucas-Kanade needs one guess per point",
            });
        }
        if guesses.iter().any(|p| !p.x.is_finite() || !p.y.is_finite()) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "sparse Lucas-Kanade guesses must be finite",
            });
        }
        self.track_impl(args, Some(guesses), out)
    }

    fn track_impl(
        &mut self,
        args: SparseLucasKanadeArgs<'_>,
        guesses: Option<&[MotionPoint]>,
        out: &mut Vec<SparseFlowObservation>,
    ) -> EidosResult<()> {
        let config = self.config;
        let workspace = &mut self.workspace;
        let descriptor = args.prev.descriptor();
        self.metrics.measure(
            descriptor.fourcc,
            FourCc::R8,
            CvDimensions::from(&descriptor),
            || {
                validate_sparse_lucas_kanade_config(config)?;
                let (prev_rows, current_rows) = luma_pair_rows(
                    args.prev,
                    args.current,
                    config.luma_policy,
                    "sparse Lucas-Kanade luma source shapes differ",
                )?;
                let (width, height) = (prev_rows.width(), prev_rows.len());
                validate_flow_points(args.points, width, height)?;
                let path = luma_pair_path(prev_rows.kind(), current_rows.kind());
                let levels = pyramid_level_count(config, width, height);
                workspace.build(args.prev, args.current, levels)?;
                let window = Window::new(config.window_radius as usize);
                workspace.patch.resize(window.area());
                out.clear();
                out.reserve(args.points.len());
                for (index, &point) in args.points.iter().enumerate() {
                    let guess = guesses.map(|guesses| guesses[index]);
                    out.push(track_point(workspace, &window, config, point, guess));
                }
                let pixels = (width * height) as u64;
                let mut run = CvRun::new(path, CvBackendKind::Scalar);
                run.input_pixels = 2 * pixels;
                run.output_pixels = args.points.len() as u64;
                Ok(((), run))
            },
        )
    }
}

/// OpenCV keeps a level only while both sides are at least the window size.
fn pyramid_level_count(config: SparseLucasKanadeConfig, width: usize, height: usize) -> usize {
    let window = 2 * config.window_radius as usize + 1;
    let mut levels = 1;
    let (mut w, mut h) = (width / 2, height / 2);
    while levels < config.pyramid_levels as usize && w >= window && h >= window {
        levels += 1;
        w /= 2;
        h /= 2;
    }
    levels
}

/// The pyramids of the previous and current frame and the previous
/// frame's Scharr derivatives, kept between calls.
#[derive(Default)]
pub struct LucasKanadeWorkspace {
    pyramid: Option<ImagePyramid>,
    prev_levels: eidos_filter::PyramidWorkspace,
    current_levels: eidos_filter::PyramidWorkspace,
    levels: Vec<Level>,
    scharr: ScharrRows,
    patch: Patch,
}

/// One pyramid level, packed without row padding.
#[derive(Default)]
struct Level {
    width: usize,
    height: usize,
    prev: Vec<u8>,
    current: Vec<u8>,
    /// Scharr `[dx, dy]` per pixel of `prev`, at the kernel's scale.
    gradient: Vec<[i16; 2]>,
}

/// The previous window and its derivatives at one point and level.
#[derive(Default)]
struct Patch {
    values: Vec<f32>,
    dx: Vec<f32>,
    dy: Vec<f32>,
}

impl Patch {
    fn resize(&mut self, area: usize) {
        self.values.resize(area, 0.0);
        self.dx.resize(area, 0.0);
        self.dy.resize(area, 0.0);
    }
}

impl LucasKanadeWorkspace {
    fn build(&mut self, prev: &FrameLease, current: &FrameLease, levels: usize) -> EidosResult<()> {
        let config = ImagePyramidConfig {
            levels,
            border: eidos_filter::BorderMode::Reflect101,
        };
        let pyramid = match &mut self.pyramid {
            Some(pyramid) if pyramid.config() == config => pyramid,
            slot => slot.insert(ImagePyramid::new(config)),
        };
        pyramid.apply_into(FrameToOwnedPyramidArgs { src: prev }, &mut self.prev_levels)?;
        pyramid.apply_into(
            FrameToOwnedPyramidArgs { src: current },
            &mut self.current_levels,
        )?;
        let built = self
            .prev_levels
            .levels
            .len()
            .min(self.current_levels.levels.len());
        self.levels.resize_with(built, Level::default);
        for (index, level) in self.levels.iter_mut().enumerate() {
            let (width, height) =
                pack_luma(self.prev_levels.levels[index].as_frame(), &mut level.prev)?;
            pack_luma(
                self.current_levels.levels[index].as_frame(),
                &mut level.current,
            )?;
            level.width = width;
            level.height = height;
            scharr_gradient(
                &level.prev,
                width,
                height,
                &mut self.scharr,
                &mut level.gradient,
            );
        }
        Ok(())
    }
}

/// Copies a luma frame's visible pixels into `dst`, row after row.
fn pack_luma(frame: &FrameLease, dst: &mut Vec<u8>) -> EidosResult<(usize, usize)> {
    let source = luma_source(frame, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let (width, height) = (rows.width(), rows.len());
    dst.resize(width * height, 0);
    for (y, chunk) in dst.chunks_exact_mut(width.max(1)).enumerate().take(height) {
        rows.row(y)?.copy_luma_to(chunk)?;
    }
    Ok((width, height))
}

/// Reflect-101 index into `0..len` (`-1` reads 1, `len` reads `len - 2`).
#[inline]
fn reflect101(index: isize, len: usize) -> usize {
    let len = len as isize;
    if len == 1 {
        return 0;
    }
    let mut index = index;
    if index < 0 {
        index = -index;
    }
    if index >= len {
        index = 2 * len - 2 - index;
    }
    index.clamp(0, len - 1) as usize
}

/// OpenCV's `calcScharrDeriv`: `[3, 10, 3]` smoothing across the
/// `[-1, 0, 1]` difference, reflect-101 at the borders.
fn scharr_gradient(
    src: &[u8],
    width: usize,
    height: usize,
    rows: &mut ScharrRows,
    dst: &mut Vec<[i16; 2]>,
) {
    dst.resize(width * height, [0, 0]);
    if width == 0 || height == 0 {
        return;
    }
    let ScharrRows { smooth, diff } = rows;
    smooth.resize(width, 0);
    diff.resize(width, 0);
    for y in 0..height {
        let above = &src[reflect101(y as isize - 1, height) * width..][..width];
        let row = &src[y * width..][..width];
        let below = &src[reflect101(y as isize + 1, height) * width..][..width];
        for x in 0..width {
            let (a, r, b) = (above[x] as i32, row[x] as i32, below[x] as i32);
            smooth[x] = 3 * (a + b) + 10 * r;
            diff[x] = b - a;
        }
        let out = &mut dst[y * width..][..width];
        for x in 0..width {
            let left = reflect101(x as isize - 1, width);
            let right = reflect101(x as isize + 1, width);
            let dx = smooth[right] - smooth[left];
            let dy = 3 * (diff[left] + diff[right]) + 10 * diff[x];
            out[x] = [dx as i16, dy as i16];
        }
    }
}

/// One row of the Scharr pass: the vertical smoothing and difference.
#[derive(Default)]
struct ScharrRows {
    smooth: Vec<i32>,
    diff: Vec<i32>,
}

/// A square window of `2 * radius + 1` pixels around a point.
struct Window {
    size: usize,
    half: f32,
}

impl Window {
    fn new(radius: usize) -> Self {
        Self {
            size: 2 * radius + 1,
            half: radius as f32,
        }
    }

    fn area(&self) -> usize {
        self.size * self.size
    }
}

/// Bilinear weights of a sub-pixel offset.
#[derive(Clone, Copy)]
struct Bilinear {
    w00: f32,
    w01: f32,
    w10: f32,
    w11: f32,
}

impl Bilinear {
    fn new(ax: f32, ay: f32) -> Self {
        Self {
            w00: (1.0 - ax) * (1.0 - ay),
            w01: ax * (1.0 - ay),
            w10: (1.0 - ax) * ay,
            w11: ax * ay,
        }
    }
}

/// Whether the window whose top-left pixel is `(x, y)` has its bilinear
/// neighbours inside a `width` x `height` level.
#[inline]
fn window_inside(x: isize, y: isize, size: usize, width: usize, height: usize) -> bool {
    x >= 0 && y >= 0 && x as usize + size < width && y as usize + size < height
}

/// OpenCV drops a window whose top-left pixel is more than a window
/// outside the level.
#[inline]
fn window_lost(x: isize, y: isize, size: usize, width: usize, height: usize) -> bool {
    x < -(size as isize) || y < -(size as isize) || x >= width as isize || y >= height as isize
}

/// Samples the previous window and its derivatives with top-left at `x0`
/// (sub-pixel), returning the spatial gradient matrix `(a11, a12, a22)` at
/// OpenCV's scale.
fn sample_prev_patch(
    level: &Level,
    window: &Window,
    x0: isize,
    y0: isize,
    weights: Bilinear,
    patch: &mut Patch,
) -> (f32, f32, f32) {
    let (width, height, size) = (level.width, level.height, window.size);
    let (mut a11, mut a12, mut a22) = (0.0f32, 0.0f32, 0.0f32);
    let inside = window_inside(x0, y0, size, width, height);
    for wy in 0..size {
        for wx in 0..size {
            let (x, y) = (x0 + wx as isize, y0 + wy as isize);
            let (value, gx, gy) = if inside {
                let i = y as usize * width + x as usize;
                let image = &level.prev;
                let g = &level.gradient;
                let value = image[i] as f32 * weights.w00
                    + image[i + 1] as f32 * weights.w01
                    + image[i + width] as f32 * weights.w10
                    + image[i + width + 1] as f32 * weights.w11;
                let gx = g[i][0] as f32 * weights.w00
                    + g[i + 1][0] as f32 * weights.w01
                    + g[i + width][0] as f32 * weights.w10
                    + g[i + width + 1][0] as f32 * weights.w11;
                let gy = g[i][1] as f32 * weights.w00
                    + g[i + 1][1] as f32 * weights.w01
                    + g[i + width][1] as f32 * weights.w10
                    + g[i + width + 1][1] as f32 * weights.w11;
                (value, gx, gy)
            } else {
                let value = bilinear_border(&level.prev, width, height, x, y, weights);
                let gradient = |x: isize, y: isize| -> [f32; 2] {
                    if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
                        [0.0, 0.0]
                    } else {
                        let g = level.gradient[y as usize * width + x as usize];
                        [g[0] as f32, g[1] as f32]
                    }
                };
                let (g00, g01, g10, g11) = (
                    gradient(x, y),
                    gradient(x + 1, y),
                    gradient(x, y + 1),
                    gradient(x + 1, y + 1),
                );
                let gx = g00[0] * weights.w00
                    + g01[0] * weights.w01
                    + g10[0] * weights.w10
                    + g11[0] * weights.w11;
                let gy = g00[1] * weights.w00
                    + g01[1] * weights.w01
                    + g10[1] * weights.w10
                    + g11[1] * weights.w11;
                (value, gx, gy)
            };
            // Per-pixel gradients: the Scharr kernel sums to 32.
            let (gx, gy) = (gx / 32.0, gy / 32.0);
            let i = wy * size + wx;
            patch.values[i] = value;
            patch.dx[i] = gx;
            patch.dy[i] = gy;
            a11 += gx * gx;
            a12 += gx * gy;
            a22 += gy * gy;
        }
    }
    (
        a11 * GRADIENT_SCALE,
        a12 * GRADIENT_SCALE,
        a22 * GRADIENT_SCALE,
    )
}

/// One bilinear sample of a reflect-101 bordered image.
#[inline]
fn bilinear_border(
    image: &[u8],
    width: usize,
    height: usize,
    x: isize,
    y: isize,
    weights: Bilinear,
) -> f32 {
    let (x0, x1) = (reflect101(x, width), reflect101(x + 1, width));
    let (y0, y1) = (reflect101(y, height), reflect101(y + 1, height));
    image[y0 * width + x0] as f32 * weights.w00
        + image[y0 * width + x1] as f32 * weights.w01
        + image[y1 * width + x0] as f32 * weights.w10
        + image[y1 * width + x1] as f32 * weights.w11
}

/// Walks the current window with top-left at `(x0, y0)` against the
/// previous patch, calling `each(index, difference)` per pixel.
#[inline]
fn for_each_difference(
    level: &Level,
    window: &Window,
    x0: isize,
    y0: isize,
    weights: Bilinear,
    patch: &Patch,
    mut each: impl FnMut(usize, f32),
) {
    let (width, height, size) = (level.width, level.height, window.size);
    let image = &level.current;
    if window_inside(x0, y0, size, width, height) {
        for wy in 0..size {
            let row = (y0 as usize + wy) * width + x0 as usize;
            for wx in 0..size {
                let i = row + wx;
                let value = image[i] as f32 * weights.w00
                    + image[i + 1] as f32 * weights.w01
                    + image[i + width] as f32 * weights.w10
                    + image[i + width + 1] as f32 * weights.w11;
                let index = wy * size + wx;
                each(index, value - patch.values[index]);
            }
        }
    } else {
        for wy in 0..size {
            for wx in 0..size {
                let (x, y) = (x0 + wx as isize, y0 + wy as isize);
                let value = bilinear_border(image, width, height, x, y, weights);
                let index = wy * size + wx;
                each(index, value - patch.values[index]);
            }
        }
    }
}

/// Integer top-left pixel and bilinear weights of a sub-pixel top-left.
#[inline]
fn split_point(x: f32, y: f32) -> (isize, isize, Bilinear) {
    let (fx, fy) = (x.floor(), y.floor());
    (fx as isize, fy as isize, Bilinear::new(x - fx, y - fy))
}

fn track_point(
    workspace: &mut LucasKanadeWorkspace,
    window: &Window,
    config: SparseLucasKanadeConfig,
    point: MotionPoint,
    guess: Option<MotionPoint>,
) -> SparseFlowObservation {
    let levels = &workspace.levels;
    let patch = &mut workspace.patch;
    let half = window.half;
    let area = window.area() as f32;
    let epsilon_squared = config.epsilon * config.epsilon;
    let top = levels.len() - 1;
    let top_scale = 1.0 / (1u32 << top) as f32;
    let start = guess.unwrap_or(point);
    // The window centre in the current image, in the level's pixels.
    let (mut next_x, mut next_y) = (start.x * top_scale, start.y * top_scale);
    let mut status = SparseFlowStatus::Tracked;
    let mut error = 0.0;
    for level_index in (0..=top).rev() {
        let level = &levels[level_index];
        if level_index != top {
            next_x *= 2.0;
            next_y *= 2.0;
        }
        let scale = 1.0 / (1u32 << level_index) as f32;
        let (prev_x, prev_y) = (point.x * scale - half, point.y * scale - half);
        let (px, py, prev_weights) = split_point(prev_x, prev_y);
        if window_lost(px, py, window.size, level.width, level.height) {
            if level_index == 0 {
                status = SparseFlowStatus::OutOfBounds;
            }
            continue;
        }
        let (a11, a12, a22) = sample_prev_patch(level, window, px, py, prev_weights, patch);
        let determinant = a11 * a22 - a12 * a12;
        let min_eigenvalue =
            (a22 + a11 - ((a11 - a22) * (a11 - a22) + 4.0 * a12 * a12).sqrt()) / (2.0 * area);
        if min_eigenvalue < config.min_eigenvalue || determinant < f32::EPSILON {
            if level_index == 0 {
                status = SparseFlowStatus::LowTexture;
            }
            continue;
        }
        let inverse = 1.0 / determinant;
        let (mut x, mut y) = (next_x - half, next_y - half);
        let mut previous_step = (0.0f32, 0.0f32);
        for iteration in 0..config.max_iterations {
            let (nx, ny, weights) = split_point(x, y);
            if window_lost(nx, ny, window.size, level.width, level.height) {
                if level_index == 0 {
                    status = SparseFlowStatus::OutOfBounds;
                }
                break;
            }
            let (mut b1, mut b2) = (0.0f32, 0.0f32);
            for_each_difference(level, window, nx, ny, weights, patch, |i, difference| {
                b1 += difference * patch.dx[i];
                b2 += difference * patch.dy[i];
            });
            let (b1, b2) = (b1 * GRADIENT_SCALE, b2 * GRADIENT_SCALE);
            let step = (
                (a12 * b2 - a22 * b1) * inverse,
                (a12 * b1 - a11 * b2) * inverse,
            );
            x += step.0;
            y += step.1;
            if step.0 * step.0 + step.1 * step.1 <= epsilon_squared {
                break;
            }
            if iteration > 0
                && (step.0 + previous_step.0).abs() < 0.01
                && (step.1 + previous_step.1).abs() < 0.01
            {
                x -= step.0 * 0.5;
                y -= step.1 * 0.5;
                break;
            }
            previous_step = step;
        }
        next_x = x + half;
        next_y = y + half;
        if level_index == 0 && status == SparseFlowStatus::Tracked {
            let (nx, ny, weights) = split_point(x, y);
            if window_lost(nx, ny, window.size, level.width, level.height) {
                status = SparseFlowStatus::OutOfBounds;
            } else {
                let mut sum = 0.0f32;
                for_each_difference(level, window, nx, ny, weights, patch, |_, difference| {
                    sum += difference.abs();
                });
                error = sum / area;
            }
        }
    }
    if status == SparseFlowStatus::Tracked && !(next_x.is_finite() && next_y.is_finite()) {
        status = SparseFlowStatus::NotConverged;
    }
    if status != SparseFlowStatus::Tracked {
        error = 0.0;
    }
    let end = MotionPoint {
        x: next_x,
        y: next_y,
    };
    SparseFlowObservation {
        flow: FlowVector {
            start: point,
            end,
            dx: end.x - point.x,
            dy: end.y - point.y,
        },
        status,
        error,
    }
}

eidos_core::impl_cv_instrumented_op!(
    SparseLucasKanade,
    CvOperationId::MotionSparseLucasKanade,
    paths = SPARSE_LUCAS_KANADE_PATHS
);
