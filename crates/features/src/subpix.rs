//! Sub-pixel corner refinement with OpenCV `cornerSubPix` semantics.
//!
//! Each corner moves to the point `q` where the image gradient at every
//! window pixel `p` is orthogonal to `p - q`: with `G = sum w g g^T` and
//! `b = sum w g g^T p` over the window, the step is `q = G^-1 b`. The window
//! is `2 * window + 1` pixels square around the current estimate, sampled
//! bilinearly (OpenCV's `getRectSubPix` to `f32`, including its incremental
//! weight form); `w` is OpenCV's Gaussian-like weight `exp(-x^2) exp(-y^2)`
//! with `x`, `y` scaled to `[-1, 1]`, zero in the dead zone. Iteration stops
//! after `max_iterations` steps, when a step is at most `epsilon` pixels,
//! when the gradient matrix is singular or when the estimate leaves the
//! image; a corner that ends farther than the window from where it started
//! keeps its start, as in OpenCV.
//!
//! Windows that reach past the image border read the border pixels
//! (replicated). OpenCV's border sampling (`getRectSubPix`'s `adjustRect`)
//! can differ from that for windows over the top or left edge.

use crate::grey_dimensions;

#[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
mod armv7;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
#[cfg(all(feature = "x86", target_arch = "x86_64"))]
mod x86;
use alloc::vec::Vec;
use eidos_frame::BorrowedLuma;

use crate::{EidosResult, KeyPoint};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{
    CvBackendKind, CvMetricsState, CvOperationId, CvPathDeclaration, CvPathKind, CvRun, EidosError,
    FourCc,
};

/// OpenCV's iteration cap.
pub const MAX_SUBPIX_ITERATIONS: u32 = 100;

/// Configuration of [`CornerSubPix`] (`cornerSubPix`'s `winSize`,
/// `zeroZone` and termination criteria).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CornerSubPixConfig {
    /// Half the search window: it spans `2 * half_window + 1` pixels.
    pub half_window: (u32, u32),
    /// Half the dead zone in the window centre whose pixels do not count;
    /// `None` for none (OpenCV's `(-1, -1)`).
    pub zero_zone: Option<(u32, u32)>,
    /// Iteration limit (`TermCriteria::COUNT`), clamped to `1..=100`;
    /// `None` iterates up to 100 times.
    pub max_iterations: Option<u32>,
    /// Stop when a step is at most this long, in pixels
    /// (`TermCriteria::EPS`); `None` does not stop early.
    pub epsilon: Option<f64>,
}

impl Default for CornerSubPixConfig {
    /// A 11x11 window, no dead zone, 40 iterations or a 0.001 pixel step.
    fn default() -> Self {
        Self {
            half_window: (5, 5),
            zero_zone: None,
            max_iterations: Some(40),
            epsilon: Some(0.001),
        }
    }
}

/// Sub-pixel corner refinement with its window and weight buffers.
#[derive(Debug)]
pub struct CornerSubPix {
    config: CornerSubPixConfig,
    metrics: CvMetricsState,
    weights: Vec<f32>,
    patch: Vec<f32>,
}

pub(crate) const CORNER_SUBPIX_PATHS: &[CvPathDeclaration] = &[
    CvPathDeclaration::new(
        CvOperationId::FeaturesCornerSubPix,
        CvPathKind::Native,
        FourCc::R8,
        FourCc::R8,
        1,
        0,
    ),
    CvPathDeclaration::new(
        CvOperationId::FeaturesCornerSubPix,
        CvPathKind::Native,
        FourCc::GREY,
        FourCc::R8,
        1,
        0,
    ),
];

eidos_core::impl_cv_instrumented_op!(
    CornerSubPix,
    CvOperationId::FeaturesCornerSubPix,
    paths = CORNER_SUBPIX_PATHS
);

impl CornerSubPix {
    pub fn new(config: CornerSubPixConfig) -> Self {
        Self {
            config,
            metrics: CvMetricsState::new(CvOperationId::FeaturesCornerSubPix),
            weights: Vec::new(),
            patch: Vec::new(),
        }
    }

    pub fn config(&self) -> CornerSubPixConfig {
        self.config
    }

    /// Refines the positions of `corners` in place.
    pub fn refine(&mut self, image: BorrowedLuma<'_>, corners: &mut [KeyPoint]) -> EidosResult<()> {
        let config = self.config;
        let (weights, patch) = (&mut self.weights, &mut self.patch);
        self.metrics
            .measure(FourCc::R8, FourCc::R8, grey_dimensions(&image), || {
                refine_corners(&image, config, weights, patch, corners)?;
                #[cfg(all(feature = "neon", target_arch = "aarch64"))]
                let backend = CvBackendKind::Neon;
                #[cfg(all(feature = "x86", target_arch = "x86_64"))]
                let backend: CvBackendKind = x86::backend();
                #[cfg(not(any(
                    all(feature = "neon", target_arch = "aarch64"),
                    all(feature = "x86", target_arch = "x86_64")
                )))]
                let backend = CvBackendKind::Scalar;
                let mut run = CvRun::new(CvPathKind::Native, backend);
                run.input_pixels = (image.width() * image.height()) as u64;
                run.output_pixels = corners.len() as u64;
                Ok(((), run))
            })
    }
}

fn refine_corners(
    image: &BorrowedLuma<'_>,
    config: CornerSubPixConfig,
    weights: &mut Vec<f32>,
    patch: &mut Vec<f32>,
    corners: &mut [KeyPoint],
) -> EidosResult<()> {
    let (hw, hh) = (config.half_window.0 as usize, config.half_window.1 as usize);
    if hw == 0 || hh == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "sub-pixel window halves must be positive",
        });
    }
    let (win_w, win_h) = (2 * hw + 1, 2 * hh + 1);
    let max_iterations = config
        .max_iterations
        .map_or(MAX_SUBPIX_ITERATIONS, |n| n.clamp(1, MAX_SUBPIX_ITERATIONS));
    let eps = config.epsilon.map_or(0.0, |e| e.max(0.0));
    let eps = eps * eps;

    if weights.len() != win_w * win_h {
        weights.clear();
        weights.reserve(win_w * win_h);
        for i in 0..win_h {
            let y = (i as f32 - hh as f32) / hh as f32;
            let vy = (-y * y).exp();
            for j in 0..win_w {
                let x = (j as f32 - hw as f32) / hw as f32;
                weights.push(vy * (-x * x).exp());
            }
        }
        if let Some((zw, zh)) = config.zero_zone {
            let (zw, zh) = (zw as usize, zh as usize);
            if 2 * zw + 1 < win_w && 2 * zh + 1 < win_h {
                for i in hh - zh..=hh + zh {
                    for j in hw - zw..=hw + zw {
                        weights[i * win_w + j] = 0.0;
                    }
                }
            }
        }
    }

    let (pw, ph) = (win_w + 2, win_h + 2);
    let patch_len = pw * ph;
    let (width, height) = (image.width() as f32, image.height() as f32);
    let weights_slice: &[f32] = weights;

    #[cfg(feature = "rayon")]
    if corners.len() >= 64 && rayon::current_num_threads() > 1 {
        use rayon::prelude::*;
        let chunk = (corners.len() / (rayon::current_num_threads() * 4)).clamp(16, 128);
        if patch_len <= 512 {
            corners.par_chunks_mut(chunk).for_each(|group| {
                let mut stack_patch = [0.0f32; 512];
                let scratch = &mut stack_patch[..patch_len];
                for corner in group {
                    refine_one_corner(
                        image,
                        weights_slice,
                        (win_w, win_h),
                        (hw, hh),
                        (pw, ph),
                        (width, height),
                        max_iterations,
                        eps,
                        corner,
                        scratch,
                    );
                }
            });
        } else {
            corners.par_chunks_mut(chunk).for_each_init(
                || alloc::vec![0.0f32; patch_len],
                |scratch, group| {
                    for corner in group {
                        refine_one_corner(
                            image,
                            weights_slice,
                            (win_w, win_h),
                            (hw, hh),
                            (pw, ph),
                            (width, height),
                            max_iterations,
                            eps,
                            corner,
                            scratch,
                        );
                    }
                },
            );
        }
        return Ok(());
    }

    patch.clear();
    patch.resize(patch_len, 0.0);
    for corner in corners.iter_mut() {
        refine_one_corner(
            image,
            weights_slice,
            (win_w, win_h),
            (hw, hh),
            (pw, ph),
            (width, height),
            max_iterations,
            eps,
            corner,
            patch,
        );
    }
    Ok(())
}

#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn refine_one_corner(
    image: &BorrowedLuma<'_>,
    weights: &[f32],
    (win_w, win_h): (usize, usize),
    (hw, hh): (usize, usize),
    (pw, ph): (usize, usize),
    (width, height): (f32, f32),
    max_iterations: u32,
    eps: f64,
    corner: &mut KeyPoint,
    scratch: &mut [f32],
) {
    let start = (corner.x, corner.y);
    let mut current = start;
    let mut iteration = 0;
    loop {
        rect_sub_pix(image, current, pw, ph, scratch);
        let [a, b, c, bb1, bb2] = gradient_sums(scratch, weights, (win_w, win_h), (hw, hh));
        let det = a * c - b * b;
        if det.abs() <= f64::EPSILON * f64::EPSILON {
            break;
        }
        let scale = 1.0 / det;
        let next = (
            (f64::from(current.0) + c * scale * bb1 - b * scale * bb2) as f32,
            (f64::from(current.1) - b * scale * bb1 + a * scale * bb2) as f32,
        );
        let dx = f64::from(next.0 - current.0);
        let dy = f64::from(next.1 - current.1);
        let err = dx * dx + dy * dy;
        current = next;
        if current.0 < 0.0 || current.0 >= width || current.1 < 0.0 || current.1 >= height {
            break;
        }
        iteration += 1;
        if iteration >= max_iterations || err <= eps {
            break;
        }
    }
    if (current.0 - start.0).abs() > hw as f32 || (current.1 - start.1).abs() > hh as f32 {
        current = start;
    }
    corner.x = current.0;
    corner.y = current.1;
}

/// OpenCV `getRectSubPix` of a `win_w x win_h` patch centred on `center`,
/// 8-bit to `f32` (`getRectSubPix_8u32f`); border pixels are replicated
/// for patches that reach outside the image.
pub(crate) fn rect_sub_pix(
    image: &BorrowedLuma<'_>,
    center: (f32, f32),
    win_w: usize,
    win_h: usize,
    dst: &mut [f32],
) {
    let cx = center.0 - (win_w as f32 - 1.0) * 0.5;
    let cy = center.1 - (win_h as f32 - 1.0) * 0.5;
    let ipx = cx.floor();
    let ipy = cy.floor();
    let (ix, iy) = (ipx as i64, ipy as i64);
    let (width, height) = (image.width() as i64, image.height() as i64);
    if 0 <= ix && ix + (win_w as i64) < width && 0 <= iy && iy + (win_h as i64) < height {
        let a = (cx - ipx).max(0.0001);
        let b = cy - ipy;
        let (ix, iy) = (ix as usize, iy as usize);
        #[cfg(all(feature = "x86", target_arch = "x86_64"))]
        if x86::rect_sub_pix(image, ix, iy, win_w, win_h, a, b, dst) {
            return;
        }
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        {
            neon::rect_sub_pix(image, ix, iy, win_w, win_h, a, b, dst);
            return;
        }
        #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
        {
            let a12 = a * (1.0 - b);
            let a22 = a * b;
            let b1 = 1.0 - b;
            let b2 = b;
            let s = (1.0 - f64::from(a)) / f64::from(a);
            for i in 0..win_h {
                let row = &image.line(iy + i)[ix..];
                let next = &image.line(iy + i + 1)[ix..];
                let out = &mut dst[i * win_w..(i + 1) * win_w];
                let first = (1.0 - a) * (b1 * f32::from(row[0]) + b2 * f32::from(next[0]));
                sub_pix_row(row, next, (a12, a22, s), first, out);
            }
            return;
        }
    }
    let a = cx - ipx;
    let b = cy - ipy;
    let a11 = (1.0 - a) * (1.0 - b);
    let a12 = a * (1.0 - b);
    let a21 = (1.0 - a) * b;
    let a22 = a * b;
    let at = |x: i64, y: i64| {
        f32::from(image.at(
            x.clamp(0, width - 1) as usize,
            y.clamp(0, height - 1) as usize,
        ))
    };
    for i in 0..win_h {
        let y = iy + i as i64;
        for j in 0..win_w {
            let x = ix + j as i64;
            dst[i * win_w + j] =
                at(x, y) * a11 + at(x + 1, y) * a12 + at(x, y + 1) * a21 + at(x + 1, y + 1) * a22;
        }
    }
}

/// The gradient sums `[a, b, c, bb1, bb2]` of one window over `patch`
/// (`window` plus a one-pixel border), each backend's or the scalar loop.
#[inline(always)]
fn gradient_sums(
    patch: &[f32],
    weights: &[f32],
    window: (usize, usize),
    half: (usize, usize),
) -> [f64; 5] {
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    if let Some(sums) = armv7::gradient_sums(patch, weights, window, half) {
        return sums;
    }
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if let Some(sums) = x86::gradient_sums(patch, weights, window, half) {
        return sums;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        neon::gradient_sums(patch, weights, window, half)
    }
    #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
    {
        scalar::gradient_sums(patch, weights, window, half)
    }
}

/// One interior patch row of [`rect_sub_pix`]: `out[j] = prev + t[j]` with
/// the tap `t[j] = a12 row[j + 1] + a22 next[j + 1]` and `prev` the last
/// tap's carried part `t s` (`first` before the first).
#[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
fn sub_pix_row(row: &[u8], next: &[u8], weights: (f32, f32, f64), first: f32, out: &mut [f32]) {
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    if armv7::sub_pix_row(row, next, weights, first, out) {
        return;
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if rvv::sub_pix_row(row, next, weights, first, out) {
        return;
    }
    scalar::sub_pix_row_from(row, next, weights, first, 0, out)
}

/// The patch row in plain Rust: the portable build's, the NEON form's tail,
/// and its reference.
#[cfg_attr(
    all(feature = "neon", target_arch = "aarch64", not(test)),
    allow(dead_code)
)]
mod scalar {
    /// The window's gradient sums in plain Rust. Always inlined: as a
    /// plain function it took 0.5 M more qemu-aarch64 instructions on the
    /// scalar build's refiner bench.
    #[inline(always)]
    pub(super) fn gradient_sums(
        patch: &[f32],
        weights: &[f32],
        (win_w, win_h): (usize, usize),
        (hw, hh): (usize, usize),
    ) -> [f64; 5] {
        let pw = win_w + 2;
        let (mut a, mut b, mut c, mut bb1, mut bb2) = (0.0f64, 0.0, 0.0, 0.0, 0.0);
        for i in 0..win_h {
            let py = i as f64 - hh as f64;
            let row = &patch[(i + 1) * pw..(i + 2) * pw];
            let above = &patch[i * pw..(i + 1) * pw];
            let below = &patch[(i + 2) * pw..(i + 3) * pw];
            for j in 0..win_w {
                let m = f64::from(weights[i * win_w + j]);
                let tgx = f64::from(row[j + 2] - row[j]);
                let tgy = f64::from(below[j + 1] - above[j + 1]);
                let gxx = tgx * tgx * m;
                let gxy = tgx * tgy * m;
                let gyy = tgy * tgy * m;
                let px = j as f64 - hw as f64;
                a += gxx;
                b += gxy;
                c += gyy;
                bb1 += gxx * px + gxy * py;
                bb2 += gxy * px + gyy * py;
            }
        }
        [a, b, c, bb1, bb2]
    }

    /// [`super::sub_pix_row`] from output `start` on, `prev` the carried
    /// part before it.
    pub(super) fn sub_pix_row_from(
        row: &[u8],
        next: &[u8],
        (a12, a22, s): (f32, f32, f64),
        mut prev: f32,
        start: usize,
        out: &mut [f32],
    ) {
        for j in start..out.len() {
            let t = a12 * f32::from(row[j + 1]) + a22 * f32::from(next[j + 1]);
            out[j] = prev + t;
            prev = (f64::from(t) * s) as f32;
        }
    }
}
