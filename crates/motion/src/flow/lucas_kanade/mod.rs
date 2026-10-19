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
//! The pyramid levels are 2x2 area reductions (rather than OpenCV's 5x5
//! Gaussian, so results agree with OpenCV to sub-pixel noise rather than bit
//! for bit). Pixels outside a
//! level read as the reflect-101 border and derivatives outside it as zero,
//! as OpenCV pads its pyramids. Interpolation is bilinear with 14-bit
//! integer weights, and the windows are integers too (values with five
//! fractional bits, Scharr derivatives), as OpenCV's `LKTrackerInvoker`
//! computes them; the gradient matrix and the Newton step are then `f32`.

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
use eidos_frame::{LumaPolicy, luma_source};

use super::planning::{
    SPARSE_LUCAS_KANADE_PATHS, validate_flow_points, validate_sparse_lucas_kanade_config,
};
use crate::luma_pair::{luma_pair_path, luma_pair_rows};

/// OpenCV's `FLT_SCALE`: products of two Scharr-scale derivatives (the
/// kernel's output, 32 times the per-pixel gradient) are divided by `2^20`
/// to give the gradient matrix and the Newton right-hand side.
const GRADIENT_SCALE: f32 = 1.0 / 1_048_576.0;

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

/// The packed pyramids of the previous and current frame and the previous
/// frame's Scharr derivatives, kept between calls.
#[derive(Default)]
pub struct LucasKanadeWorkspace {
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
    /// Scharr `dx` and `dy` per pixel of `prev`, at the kernel's scale.
    grad_x: Vec<i16>,
    grad_y: Vec<i16>,
}

/// The previous window and its derivatives at one point and level, as
/// integers (values in [`VALUE_ONE`] units, derivatives at the Scharr scale).
#[derive(Default)]
struct Patch {
    values: Vec<i16>,
    dx: Vec<i16>,
    dy: Vec<i16>,
}

impl Patch {
    fn resize(&mut self, area: usize) {
        self.values.resize(area, 0);
        self.dx.resize(area, 0);
        self.dy.resize(area, 0);
    }
}

impl LucasKanadeWorkspace {
    /// Packs `levels` levels of both frames. Level zero is the frames' luma;
    /// each further level is the 2x2 area reduction of the one above (the
    /// `(a + b + c + d + 2) / 4` of [`eidos_filter::ImagePyramid`], odd
    /// remainders dropped), and every level's previous-frame Scharr
    /// derivatives follow it.
    fn build(&mut self, prev: &FrameLease, current: &FrameLease, levels: usize) -> EidosResult<()> {
        self.levels.resize_with(levels, Level::default);
        let LucasKanadeWorkspace {
            levels: packed,
            scharr,
            ..
        } = self;
        for index in 0..levels {
            let (done, rest) = packed.split_at_mut(index);
            let level = &mut rest[0];
            if let Some(parent) = done.last() {
                level.width = parent.width / 2;
                level.height = parent.height / 2;
                reduce_2x2(
                    &parent.prev,
                    parent.width,
                    &mut level.prev,
                    level.width,
                    level.height,
                );
                reduce_2x2(
                    &parent.current,
                    parent.width,
                    &mut level.current,
                    level.width,
                    level.height,
                );
            } else {
                (level.width, level.height) = pack_luma(prev, &mut level.prev)?;
                pack_luma(current, &mut level.current)?;
            }
            scharr_gradient(
                &level.prev,
                level.width,
                level.height,
                scharr,
                &mut level.grad_x,
                &mut level.grad_y,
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

/// The 2x2 area reduction of a packed `src_width`-wide level into a packed
/// `dst_width` x `dst_height` one: `(a + b + c + d + 2) / 4` per output.
fn reduce_2x2(
    src: &[u8],
    src_width: usize,
    dst: &mut Vec<u8>,
    dst_width: usize,
    dst_height: usize,
) {
    dst.resize(dst_width * dst_height, 0);
    for (y, out) in dst
        .chunks_exact_mut(dst_width.max(1))
        .enumerate()
        .take(dst_height)
    {
        let top = &src[2 * y * src_width..][..2 * dst_width];
        let bottom = &src[(2 * y + 1) * src_width..][..2 * dst_width];
        for (x, o) in out.iter_mut().enumerate() {
            let sum = top[2 * x] as u32
                + top[2 * x + 1] as u32
                + bottom[2 * x] as u32
                + bottom[2 * x + 1] as u32;
            *o = ((sum + 2) / 4) as u8;
        }
    }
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
/// `[-1, 0, 1]` difference, reflect-101 at the borders. `dx` and `dy` are
/// written as two planes.
fn scharr_gradient(
    src: &[u8],
    width: usize,
    height: usize,
    rows: &mut ScharrRows,
    dx_plane: &mut Vec<i16>,
    dy_plane: &mut Vec<i16>,
) {
    dx_plane.resize(width * height, 0);
    dy_plane.resize(width * height, 0);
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
        for (((s, d), &a), (&r, &b)) in smooth
            .iter_mut()
            .zip(diff.iter_mut())
            .zip(above)
            .zip(row.iter().zip(below))
        {
            let (a, r, b) = (a as i32, r as i32, b as i32);
            *s = 3 * (a + b) + 10 * r;
            *d = b - a;
        }
        let out_x = &mut dx_plane[y * width..][..width];
        let out_y = &mut dy_plane[y * width..][..width];
        // The first and last columns mirror their neighbour; the rest read
        // their two neighbours directly.
        let edge = |x: usize| -> (i16, i16) {
            let left = reflect101(x as isize - 1, width);
            let right = reflect101(x as isize + 1, width);
            let dx = smooth[right] - smooth[left];
            let dy = 3 * (diff[left] + diff[right]) + 10 * diff[x];
            (dx as i16, dy as i16)
        };
        if width < 3 {
            for x in 0..width {
                (out_x[x], out_y[x]) = edge(x);
            }
            continue;
        }
        (out_x[0], out_y[0]) = edge(0);
        (out_x[width - 1], out_y[width - 1]) = edge(width - 1);
        for x in 1..width - 1 {
            out_x[x] = (smooth[x + 1] - smooth[x - 1]) as i16;
            out_y[x] = (3 * (diff[x - 1] + diff[x + 1]) + 10 * diff[x]) as i16;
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

/// Bilinear weights of a sub-pixel offset at 14 bits (OpenCV's `W_BITS`):
/// the four sum to [`WEIGHT_ONE`].
#[derive(Clone, Copy)]
struct Bilinear {
    w00: i32,
    w01: i32,
    w10: i32,
    w11: i32,
}

const WEIGHT_BITS: u32 = 14;
const WEIGHT_ONE: i32 = 1 << WEIGHT_BITS;
/// Patch values keep five fractional bits, so a weighted pixel sum shifts
/// right by `WEIGHT_BITS - 5` (a grey level is [`VALUE_ONE`] units).
const VALUE_SHIFT: u32 = WEIGHT_BITS - 5;
const VALUE_ONE: f32 = (1 << 5) as f32;

impl Bilinear {
    fn new(ax: f32, ay: f32) -> Self {
        let fx = ((ax * WEIGHT_ONE as f32).round() as i32).clamp(0, WEIGHT_ONE);
        let fy = ((ay * WEIGHT_ONE as f32).round() as i32).clamp(0, WEIGHT_ONE);
        let round = |v: i32| (v + (1 << (WEIGHT_BITS - 1))) >> WEIGHT_BITS;
        let w00 = round((WEIGHT_ONE - fx) * (WEIGHT_ONE - fy));
        let w01 = round(fx * (WEIGHT_ONE - fy));
        let w10 = round((WEIGHT_ONE - fx) * fy);
        Self {
            w00,
            w01,
            w10,
            w11: WEIGHT_ONE - w00 - w01 - w10,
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

/// A weighted sum of `WEIGHT_BITS`-scaled derivative taps, rounded to the
/// derivative scale.
#[inline]
fn round_weights(acc: i32) -> i32 {
    (acc + (1 << (WEIGHT_BITS - 1))) >> WEIGHT_BITS
}

/// A weighted sum of pixel taps, rounded to [`VALUE_ONE`] units.
#[inline]
fn round_values(acc: i32) -> i32 {
    (acc + (1 << (VALUE_SHIFT - 1))) >> VALUE_SHIFT
}

/// One window row of bilinear values: `out[x]` interpolates the taps
/// `r0[x], r0[x + 1], r1[x], r1[x + 1]`, in [`VALUE_ONE`] units.
#[inline]
fn interp_row_pixels(r0: &[u8], r1: &[u8], w: Bilinear, out: &mut [i16]) {
    for (x, o) in out.iter_mut().enumerate() {
        let acc = r0[x] as i32 * w.w00
            + r0[x + 1] as i32 * w.w01
            + r1[x] as i32 * w.w10
            + r1[x + 1] as i32 * w.w11;
        *o = round_values(acc) as i16;
    }
}

/// One window row of bilinear derivatives, at the kernel's scale.
#[inline]
fn interp_row_planes(r0: &[i16], r1: &[i16], w: Bilinear, out: &mut [i16]) {
    for (x, o) in out.iter_mut().enumerate() {
        let acc = r0[x] as i32 * w.w00
            + r0[x + 1] as i32 * w.w01
            + r1[x] as i32 * w.w10
            + r1[x + 1] as i32 * w.w11;
        *o = round_weights(acc) as i16;
    }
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
    if window_inside(x0, y0, size, width, height) {
        let (x0, y0) = (x0 as usize, y0 as usize);
        for wy in 0..size {
            let top = (y0 + wy) * width + x0;
            let bottom = top + width;
            let out = wy * size..(wy + 1) * size;
            interp_row_pixels(
                &level.prev[top..top + size + 1],
                &level.prev[bottom..bottom + size + 1],
                weights,
                &mut patch.values[out.clone()],
            );
            interp_row_planes(
                &level.grad_x[top..top + size + 1],
                &level.grad_x[bottom..bottom + size + 1],
                weights,
                &mut patch.dx[out.clone()],
            );
            interp_row_planes(
                &level.grad_y[top..top + size + 1],
                &level.grad_y[bottom..bottom + size + 1],
                weights,
                &mut patch.dy[out],
            );
        }
    } else {
        for wy in 0..size {
            for wx in 0..size {
                let (x, y) = (x0 + wx as isize, y0 + wy as isize);
                let i = wy * size + wx;
                patch.values[i] = bordered_value(&level.prev, width, height, x, y, weights);
                patch.dx[i] = bordered_plane(&level.grad_x, width, height, x, y, weights);
                patch.dy[i] = bordered_plane(&level.grad_y, width, height, x, y, weights);
            }
        }
    }
    let (mut a11, mut a12, mut a22) = (0i64, 0i64, 0i64);
    for (&gx, &gy) in patch.dx.iter().zip(&patch.dy) {
        let (gx, gy) = (gx as i64, gy as i64);
        a11 += gx * gx;
        a12 += gx * gy;
        a22 += gy * gy;
    }
    (
        a11 as f32 * GRADIENT_SCALE,
        a12 as f32 * GRADIENT_SCALE,
        a22 as f32 * GRADIENT_SCALE,
    )
}

/// One bilinear value of a reflect-101 bordered image, in [`VALUE_ONE`]
/// units.
#[inline]
fn bordered_value(
    image: &[u8],
    width: usize,
    height: usize,
    x: isize,
    y: isize,
    w: Bilinear,
) -> i16 {
    let (x0, x1) = (reflect101(x, width), reflect101(x + 1, width));
    let (y0, y1) = (reflect101(y, height), reflect101(y + 1, height));
    let acc = image[y0 * width + x0] as i32 * w.w00
        + image[y0 * width + x1] as i32 * w.w01
        + image[y1 * width + x0] as i32 * w.w10
        + image[y1 * width + x1] as i32 * w.w11;
    round_values(acc) as i16
}

/// One bilinear derivative of a bordered plane at `(x, y)`: zero outside
/// the level, as OpenCV pads its derivative images.
#[inline]
fn bordered_plane(
    plane: &[i16],
    width: usize,
    height: usize,
    x: isize,
    y: isize,
    w: Bilinear,
) -> i16 {
    let at = |x: isize, y: isize| -> i32 {
        if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
            0
        } else {
            plane[y as usize * width + x as usize] as i32
        }
    };
    let acc =
        at(x, y) * w.w00 + at(x + 1, y) * w.w01 + at(x, y + 1) * w.w10 + at(x + 1, y + 1) * w.w11;
    round_weights(acc) as i16
}

/// Walks the current window with top-left at `(x0, y0)` against the
/// previous patch, calling `each(index, difference)` per pixel, where the
/// difference is in [`VALUE_ONE`] units.
#[inline]
fn for_each_difference(
    level: &Level,
    window: &Window,
    x0: isize,
    y0: isize,
    weights: Bilinear,
    patch: &Patch,
    mut each: impl FnMut(usize, i32),
) {
    let (width, height, size) = (level.width, level.height, window.size);
    let image = &level.current;
    if window_inside(x0, y0, size, width, height) {
        let (x0, y0) = (x0 as usize, y0 as usize);
        for wy in 0..size {
            let top = (y0 + wy) * width + x0;
            let bottom = top + width;
            let r0 = &image[top..top + size + 1];
            let r1 = &image[bottom..bottom + size + 1];
            for wx in 0..size {
                let index = wy * size + wx;
                let acc = r0[wx] as i32 * weights.w00
                    + r0[wx + 1] as i32 * weights.w01
                    + r1[wx] as i32 * weights.w10
                    + r1[wx + 1] as i32 * weights.w11;
                each(index, round_values(acc) - patch.values[index] as i32);
            }
        }
    } else {
        for wy in 0..size {
            for wx in 0..size {
                let (x, y) = (x0 + wx as isize, y0 + wy as isize);
                let index = wy * size + wx;
                let value = bordered_value(image, width, height, x, y, weights);
                each(index, value as i32 - patch.values[index] as i32);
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
            let (mut b1, mut b2) = (0i64, 0i64);
            for_each_difference(level, window, nx, ny, weights, patch, |i, difference| {
                b1 += (difference * patch.dx[i] as i32) as i64;
                b2 += (difference * patch.dy[i] as i32) as i64;
            });
            let (b1, b2) = (b1 as f32 * GRADIENT_SCALE, b2 as f32 * GRADIENT_SCALE);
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
                let mut sum = 0i64;
                for_each_difference(level, window, nx, ny, weights, patch, |_, difference| {
                    sum += difference.unsigned_abs() as i64;
                });
                error = sum as f32 / VALUE_ONE / area;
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
