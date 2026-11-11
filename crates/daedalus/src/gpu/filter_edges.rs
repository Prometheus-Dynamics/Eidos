//! `filter.edges` on the GPU (`shaders/filter_edges.wgsl`): the edge kernels
//! and gradient magnitudes of `EdgeLuma` and `GradientOutput`, the gradient
//! orientation, `Canny` (hysteresis by tile propagation), the Laplacian and
//! difference of Gaussians, and `NonMaxSuppression`, each on any luma layout
//! with the CPU's border rule and exact integer arithmetic.
//!
//! The orientation byte is the CPU's `round((atan2f(gy, gx) + pi) * scale)`
//! rule: the shader computes the true rounding of the exact angle against
//! tangent thresholds in integers, and the CPU's float steps' disagreements
//! (lattice points within a hair of a threshold) come from the host, which
//! runs those very float steps with the same `atan2f` and uploads them as an
//! exception list. `tests/backend_conformance.rs` holds every op to the
//! eidos-filter op, byte for byte; written, untested on board.

use eidos_filter::{
    BorderMode, CannyAperture, CannyConfig, DifferenceOfGaussiansConfig, EdgeConfig, EdgeKernel,
    LaplacianOfGaussianConfig,
};

use super::filter_blur::{GAUSSIAN_MAX_RADIUS, GAUSSIAN_U32_MAX_RADIUS, binomial_limbs};
use super::filter_common::{LUMA, PARAMS_LEN, Params, SRC, groups, upload_luma};
use super::kernel::{ComputeKernel, Dispatch};
use super::mask_threshold::{PASSES, SIDE, propagate};
use super::{GpuDevice, LumaImage};

const SOURCE: &str = concat!(
    include_str!("shaders/wide.wgsl"),
    include_str!("shaders/luma_source.wgsl"),
    include_str!("shaders/propagate.wgsl"),
    include_str!("shaders/filter_edges.wgsl")
);

const DST: usize = 2;
const GRAD: usize = 3;
const ORIENT: usize = 4;
const LEVEL: usize = 5;
const BUF6: usize = 6;
const BUF7: usize = 7;
const STAGE: usize = 8;
const WEIGHTS: usize = 9;
const BLUR0: usize = 10;
const BLUR1: usize = 11;
const TABLE: usize = 12;

const DECODE: usize = 0;
const EDGE_MAGNITUDE: usize = 1;
const GRADIENT_ANGLE: usize = 2;
const CANNY_GRADIENT: usize = 3;
const CANNY_SUPPRESS: usize = 4;
const PROPAGATE: usize = 5;
const CANNY_EMIT: usize = 6;
const GAUSS_H: usize = 7;
const GAUSS_V: usize = 8;
const LOG_FINAL: usize = 9;
const DOG_FINAL: usize = 10;
const NMS: usize = 11;
const GAUSS_H_EXACT: usize = 12;
const GAUSS_V_EXACT: usize = 13;

const KIND_SOBEL: u32 = 0;
const KIND_PREWITT: u32 = 1;
const KIND_SCHARR: u32 = 2;
const KIND_LAPLACIAN: u32 = 3;
const KIND_ROBERTS: u32 = 4;

const fn edge_kind(kernel: EdgeKernel) -> u32 {
    match kernel {
        EdgeKernel::Sobel => KIND_SOBEL,
        EdgeKernel::Prewitt => KIND_PREWITT,
        EdgeKernel::Scharr => KIND_SCHARR,
        EdgeKernel::Laplacian => KIND_LAPLACIAN,
        EdgeKernel::Roberts => KIND_ROBERTS,
    }
}

/// Appends the Gaussian weights of `radius` to `out` and returns their
/// offset: one word a weight up to radius 6 (`prepare_gaussian_integer_kernel`,
/// exact there), past it the exact binomials at four words a weight.
fn push_binomial_weights(radius: usize, out: &mut Vec<u32>) -> u32 {
    let base = out.len() as u32;
    if radius > GAUSSIAN_U32_MAX_RADIUS as usize {
        out.extend(
            binomial_limbs(radius)
                .as_chunks::<4>()
                .0
                .iter()
                .map(|word| u32::from_le_bytes(*word)),
        );
        return base;
    }
    let mut value = 1u32;
    out.push(value);
    for k in 1..=radius * 2 {
        value = value * (radius * 2 - k + 1) as u32 / k as u32;
        out.push(value);
    }
    base
}

/// The words of a horizontal sum at `radius`: one up to radius 6, past it
/// the limbs of `2r + 8` bits.
fn horizontal_sum_words(radius: usize) -> u64 {
    if radius > GAUSSIAN_U32_MAX_RADIUS as usize {
        (2 * radius + 8).div_ceil(32) as u64
    } else {
        1
    }
}

/// A gradient of [`GpuEdges::gradient_output`]: magnitude and, when asked,
/// orientation, each tight.
#[derive(Debug, PartialEq)]
pub struct GradientImages {
    pub magnitude: Vec<u8>,
    pub orientation: Option<Vec<u8>>,
}

/// `filter.edges`' kernels with their buffers, kept across calls.
pub struct GpuEdges {
    kernel: ComputeKernel,
    /// Radius the orientation table in slot 12 covers, 0 for none.
    table_radius: u32,
    weights: Vec<u32>,
}

impl GpuEdges {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.filter.edges",
                SOURCE,
                &[
                    ("decode_luma", &[SRC, LUMA]),
                    ("edge_magnitude", &[LUMA, DST]),
                    ("gradient_angle", &[LUMA, ORIENT, TABLE]),
                    ("canny_gradient", &[LUMA, GRAD]),
                    ("canny_suppress", &[GRAD, BUF6]),
                    ("propagate_tile", &[LEVEL, BUF6, BUF7]),
                    ("canny_emit", &[DST, BUF6]),
                    ("gauss_horizontal", &[LUMA, GRAD, WEIGHTS]),
                    ("gauss_vertical", &[GRAD, WEIGHTS, BLUR0, BLUR1]),
                    ("log_final", &[DST, BLUR0]),
                    ("dog_final", &[DST, BLUR0, BLUR1]),
                    ("nms", &[SRC, LUMA, DST]),
                    ("gauss_horizontal_exact", &[LUMA, GRAD, WEIGHTS]),
                    ("gauss_vertical_exact", &[GRAD, WEIGHTS, BLUR0, BLUR1]),
                ],
                PARAMS_LEN,
                13,
            )?,
            table_radius: 0,
            weights: Vec::new(),
        })
    }

    /// Runs the decode of the frame's luma and the `edge_magnitude` entry
    /// for `kind`, reading `DST`.
    fn run_edge(
        &mut self,
        gpu: &GpuDevice,
        kind: u32,
        border: BorderMode,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        let n = width * height;
        let mut params = Params::new(width, height, border);
        params.args[0] = kind;
        upload_luma(&mut self.kernel, gpu, &mut params, src, width, height)?;
        self.prepare_luma_dst(gpu, n)?;
        let words = n.div_ceil(4);
        let read = self.kernel.run(
            gpu,
            &params.bytes(),
            &[
                Dispatch {
                    entry: DECODE,
                    groups: groups(words, 64),
                },
                Dispatch {
                    entry: EDGE_MAGNITUDE,
                    groups: groups(words, 64),
                },
            ],
            &[(DST, n)],
        )?;
        Ok(read.into_iter().next().unwrap_or_default())
    }

    fn prepare_luma_dst(&mut self, gpu: &GpuDevice, n: usize) -> Result<(), String> {
        let words = n.div_ceil(4) as u64;
        self.kernel.reserve(gpu, LUMA, 4 * words)?;
        self.kernel.reserve(gpu, DST, 4 * words)
    }

    /// `EdgeLuma::apply`: Sobel, Prewitt, Scharr, Laplacian or Roberts
    /// magnitudes with `config.border`. `Err` under [`BorderMode::Skip`]
    /// (every kernel reads outside the image on the CPU too).
    pub fn edge_luma(
        &mut self,
        gpu: &GpuDevice,
        config: EdgeConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        if config.border == BorderMode::Skip {
            return Err("edge_luma: sample skipped by border policy".to_string());
        }
        self.run_edge(
            gpu,
            edge_kind(config.kernel),
            config.border,
            src,
            width,
            height,
        )
    }

    /// `GradientOutput::apply`: the magnitude and (if `with_orientation`)
    /// orientation of a directional kernel. `Err` for a Laplacian or Roberts
    /// kernel and under [`BorderMode::Skip`], as on the CPU.
    pub fn gradient_output(
        &mut self,
        gpu: &GpuDevice,
        config: EdgeConfig,
        with_orientation: bool,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<GradientImages, String> {
        let kind = match config.kernel {
            EdgeKernel::Sobel | EdgeKernel::Prewitt | EdgeKernel::Scharr => {
                edge_kind(config.kernel)
            }
            EdgeKernel::Laplacian | EdgeKernel::Roberts => {
                return Err("gradient output requires a directional edge kernel".to_string());
            }
        };
        let n = width * height;
        if n == 0 {
            return Ok(GradientImages {
                magnitude: Vec::new(),
                orientation: with_orientation.then(Vec::new),
            });
        }
        if config.border == BorderMode::Skip {
            return Err("gradient output: sample skipped by border policy".to_string());
        }
        let magnitude = self.run_edge(gpu, kind, config.border, src, width, height)?;
        let orientation = if with_orientation {
            let radius = if kind == KIND_SCHARR { 4080 } else { 1020 };
            self.ensure_orientation_table(gpu, radius)?;
            let words = n.div_ceil(4);
            self.kernel.reserve(gpu, ORIENT, 4 * words as u64)?;
            let mut params = Params::new(width, height, config.border);
            params.args[0] = kind;
            // The luma is already decoded by the magnitude pass.
            let read = self.kernel.run(
                gpu,
                &params.bytes(),
                &[Dispatch {
                    entry: GRADIENT_ANGLE,
                    groups: groups(words, 64),
                }],
                &[(ORIENT, n)],
            )?;
            read.into_iter().next()
        } else {
            None
        };
        Ok(GradientImages {
            magnitude,
            orientation,
        })
    }

    fn ensure_orientation_table(&mut self, gpu: &GpuDevice, radius: u32) -> Result<(), String> {
        if self.table_radius >= radius {
            return Ok(());
        }
        let table = orientation_table(radius);
        let bytes: Vec<u8> = table.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.kernel.write(gpu, TABLE, &bytes)?;
        self.table_radius = radius;
        Ok(())
    }

    /// `Canny::apply`.
    pub fn canny(
        &mut self,
        gpu: &GpuDevice,
        config: CannyConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        let (low, high) = integer_thresholds(config);
        let mut params = Params::new(width, height, BorderMode::Clamp);
        params.args = [
            match config.aperture {
                CannyAperture::Sobel => KIND_SOBEL,
                CannyAperture::Scharr => KIND_SCHARR,
            },
            low as u32,
            high as u32,
            u32::from(config.l2_gradient),
        ];
        upload_luma(&mut self.kernel, gpu, &mut params, src, width, height)?;
        self.prepare_luma_dst(gpu, n)?;
        self.kernel.reserve(gpu, GRAD, 4 * n as u64)?;
        self.kernel.reserve(gpu, BUF6, 4 * n as u64)?;
        self.kernel.reserve(gpu, BUF7, 4 * n as u64)?;
        let tiles = width.div_ceil(SIDE) * height.div_ceil(SIDE);
        self.kernel
            .reserve(gpu, LEVEL, (4 * PASSES * tiles) as u64)?;
        let words = n.div_ceil(4);
        self.kernel.run(
            gpu,
            &params.bytes(),
            &[
                Dispatch {
                    entry: DECODE,
                    groups: groups(words, 64),
                },
                Dispatch {
                    entry: CANNY_GRADIENT,
                    groups: groups(n, 64),
                },
            ],
            &[],
        )?;
        let pass = |p: usize| {
            let mut block = Params::new(width, height, BorderMode::Clamp);
            block.extra = [(p % 2) as u32, (p * tiles) as u32, 8, 0];
            block.bytes()
        };
        propagate(
            &mut self.kernel,
            gpu,
            (params.bytes(), CANNY_SUPPRESS, groups(n, 64)),
            PROPAGATE,
            tiles,
            pass,
        )?;
        let read = self.kernel.run(
            gpu,
            &params.bytes(),
            &[Dispatch {
                entry: CANNY_EMIT,
                groups: groups(words, 64),
            }],
            &[(DST, n)],
        )?;
        Ok(read.into_iter().next().unwrap_or_default())
    }

    /// Runs the Gaussian blur of `gaussian_to_buffer` into plane `plane` of
    /// the blur buffers: `(blocks, dispatches)` extended with the two passes.
    #[allow(clippy::too_many_arguments)]
    fn gauss_passes(
        &mut self,
        width: usize,
        height: usize,
        radius: usize,
        border: BorderMode,
        base: u32,
        plane: u32,
        blocks: &mut Vec<Vec<u8>>,
        dispatches: &mut Vec<Dispatch>,
    ) {
        let n = width * height;
        let mut h = Params::new(width, height, border);
        let exact = radius > GAUSSIAN_U32_MAX_RADIUS as usize;
        if exact {
            // The CPU's exact route: the limbs of a horizontal sum and of a
            // window sum with its rounding half.
            h.args = [radius as u32, base, 0, 0];
            h.extra[2] = (2 * radius + 8).div_ceil(32) as u32;
            h.extra[3] = (4 * radius + 9).div_ceil(32) as u32;
        } else {
            let start = base as usize;
            let kernel_sum: u32 = self.weights[start..start + 2 * radius + 1].iter().sum();
            h.args = [radius as u32, base, kernel_sum, kernel_sum * kernel_sum];
        }
        blocks.push(h.bytes());
        dispatches.push(Dispatch {
            entry: if exact { GAUSS_H_EXACT } else { GAUSS_H },
            groups: groups(n, 64),
        });
        let mut v = h;
        v.extra[0] = plane;
        blocks.push(v.bytes());
        dispatches.push(Dispatch {
            entry: if exact { GAUSS_V_EXACT } else { GAUSS_V },
            groups: groups(n.div_ceil(4), 64),
        });
    }

    /// `LaplacianOfGaussian::apply`. `Err` under [`BorderMode::Skip`] with a
    /// positive radius and for a radius above 63, as on the CPU.
    pub fn laplacian_of_gaussian(
        &mut self,
        gpu: &GpuDevice,
        config: LaplacianOfGaussianConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        if config.border == BorderMode::Skip && config.radius > 0 {
            return Err("laplacian of gaussian: sample skipped by border policy".to_string());
        }
        if config.radius > GAUSSIAN_MAX_RADIUS {
            return Err("laplacian of gaussian: radius is above 63".to_string());
        }
        let mut params = Params::new(width, height, config.border);
        upload_luma(&mut self.kernel, gpu, &mut params, src, width, height)?;
        self.weights.clear();
        push_binomial_weights(config.radius as usize, &mut self.weights);
        self.upload_weights(gpu, n, horizontal_sum_words(config.radius as usize))?;
        let words = n.div_ceil(4);
        let mut blocks = vec![params.bytes()];
        let mut dispatches = vec![Dispatch {
            entry: DECODE,
            groups: groups(words, 64),
        }];
        self.gauss_passes(
            width,
            height,
            config.radius as usize,
            config.border,
            0,
            0,
            &mut blocks,
            &mut dispatches,
        );
        blocks.push(params.bytes());
        dispatches.push(Dispatch {
            entry: LOG_FINAL,
            groups: groups(words, 64),
        });
        let read = self
            .kernel
            .run_blocks(gpu, STAGE, &blocks, &dispatches, &[(DST, n)])?;
        Ok(read.into_iter().next().unwrap_or_default())
    }

    /// Uploads the weights and reserves the blur buffers, `sum_words` words
    /// a pixel for the horizontal sums.
    fn upload_weights(&mut self, gpu: &GpuDevice, n: usize, sum_words: u64) -> Result<(), String> {
        let bytes: Vec<u8> = self.weights.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.kernel.write(gpu, WEIGHTS, &bytes)?;
        let words = n.div_ceil(4) as u64;
        self.prepare_luma_dst(gpu, n)?;
        self.kernel.reserve(gpu, GRAD, 4 * sum_words * n as u64)?;
        self.kernel.reserve(gpu, BLUR0, 4 * words)?;
        self.kernel.reserve(gpu, BLUR1, 4 * words)
    }

    /// `DifferenceOfGaussians::apply`. `Err` when the small radius is larger
    /// than the large one, under [`BorderMode::Skip`] unless both radii are
    /// zero, and for a radius above 63, as on the CPU.
    pub fn difference_of_gaussians(
        &mut self,
        gpu: &GpuDevice,
        config: DifferenceOfGaussiansConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        if config.small_radius > config.large_radius {
            return Err("DoG small radius must be less than or equal to large radius".to_string());
        }
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        if config.border == BorderMode::Skip && config.large_radius > 0 {
            return Err("difference of gaussians: sample skipped by border policy".to_string());
        }
        if config.large_radius > GAUSSIAN_MAX_RADIUS {
            return Err("difference of gaussians: radius is above 63".to_string());
        }
        let mut params = Params::new(width, height, config.border);
        upload_luma(&mut self.kernel, gpu, &mut params, src, width, height)?;
        let (small, large) = (config.small_radius as usize, config.large_radius as usize);
        self.weights.clear();
        push_binomial_weights(small, &mut self.weights);
        let base_large = push_binomial_weights(large, &mut self.weights);
        self.upload_weights(gpu, n, horizontal_sum_words(large))?;
        let words = n.div_ceil(4);
        let mut blocks = vec![params.bytes()];
        let mut dispatches = vec![Dispatch {
            entry: DECODE,
            groups: groups(words, 64),
        }];
        self.gauss_passes(
            width,
            height,
            small,
            config.border,
            0,
            0,
            &mut blocks,
            &mut dispatches,
        );
        self.gauss_passes(
            width,
            height,
            large,
            config.border,
            base_large,
            1,
            &mut blocks,
            &mut dispatches,
        );
        blocks.push(params.bytes());
        dispatches.push(Dispatch {
            entry: DOG_FINAL,
            groups: groups(words, 64),
        });
        let read = self
            .kernel
            .run_blocks(gpu, STAGE, &blocks, &dispatches, &[(DST, n)])?;
        Ok(read.into_iter().next().unwrap_or_default())
    }

    /// `NonMaxSuppression::apply`.
    pub fn non_max_suppression(
        &mut self,
        gpu: &GpuDevice,
        threshold: u8,
        magnitude: &[u8],
        orientation: &[u8],
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        let n = width * height;
        if magnitude.len() != n || orientation.len() != n {
            return Err("non_max_suppression: plane sizes differ".to_string());
        }
        if n == 0 {
            return Ok(Vec::new());
        }
        let mut params = Params::new(width, height, BorderMode::Clamp);
        params.args[0] = u32::from(threshold);
        self.kernel.write(gpu, SRC, orientation)?;
        self.kernel.write(gpu, LUMA, magnitude)?;
        self.kernel.reserve(gpu, DST, 4 * n.div_ceil(4) as u64)?;
        let read = self.kernel.run(
            gpu,
            &params.bytes(),
            &[Dispatch {
                entry: NMS,
                groups: groups(n.div_ceil(4), 64),
            }],
            &[(DST, n)],
        )?;
        Ok(read.into_iter().next().unwrap_or_default())
    }
}

/// Integer magnitude thresholds of `Canny`, as the CPU derives them.
fn integer_thresholds(config: CannyConfig) -> (i32, i32) {
    let (mut low, mut high) = (
        f64::from(config.low_threshold),
        f64::from(config.high_threshold),
    );
    if config.l2_gradient {
        low = low.min(32_767.0);
        high = high.min(32_767.0);
        if low > 0.0 {
            low *= low;
        }
        if high > 0.0 {
            high *= high;
        }
    }
    let (low, high) = (floor_i32(low), floor_i32(high));
    if low > high { (high, low) } else { (low, high) }
}

fn floor_i32(value: f64) -> i32 {
    let truncated = value as i32;
    if (truncated as f64) > value {
        truncated - 1
    } else {
        truncated
    }
}

// ------------------------------------------------------- orientation table

const ORIENT_HALF: usize = 64;
const ORIENT_WHOLE: usize = 63;
const GRADIENT_LUT_RADIUS: i32 = 1020;

/// Angle-to-byte scale of the true value: `255 / 2 pi`, in f64.
fn angle_scale() -> f64 {
    255.0 / (2.0 * core::f64::consts::PI)
}

/// The Q31 (cos, sin) of a threshold angle.
fn q31_pair(theta: f64) -> (u32, u32) {
    let c = (theta.cos() * 2_147_483_648.0).round() as u32;
    let s = (theta.sin() * 2_147_483_648.0).round() as u32;
    (c, s)
}

/// The threshold angles: `ORIENT_HALF` at half-integer bytes, then
/// `ORIENT_WHOLE` at whole bytes from 1.
fn threshold_angles() -> Vec<f64> {
    let scale = angle_scale();
    (0..ORIENT_HALF)
        .map(|k| (k as f64 + 0.5) / scale)
        .chain((1..=ORIENT_WHOLE).map(|m| m as f64 / scale))
        .collect()
}

/// `(count past the half-integer thresholds, count past the whole ones)`
/// of a gradient, in the shader's integer comparison.
fn classify(ax: u32, ay: u32, q31: &[(u32, u32)]) -> (u32, u32) {
    let past = |base: usize, n: usize| {
        let (mut lo, mut hi) = (0u32, n as u32);
        while lo < hi {
            let mid = (lo + hi) / 2;
            let (c, s) = q31[base + mid as usize];
            if u64::from(ax) * u64::from(s) < u64::from(ay) * u64::from(c) {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        lo
    };
    (past(0, ORIENT_HALF), past(ORIENT_HALF, ORIENT_WHOLE))
}

/// The shader's byte (before exceptions) for quadrant `q` (0 nn, 1 pp, 2 pn,
/// 3 np).
fn table_byte(q: u32, half: u32, whole: u32) -> u8 {
    (match q {
        0 => half,
        3 => 255 - half,
        1 => 128 + whole,
        _ => 127 - whole,
    }) as u8
}

/// The CPU's orientation byte of nonzero (gx, gy), through its own float
/// steps: per-quadrant in the table radius, `atan2f` directly outside it.
fn cpu_orientation(gx: i32, gy: i32) -> u8 {
    let (ax, ay) = (gx.abs(), gy.abs());
    if ax <= GRADIENT_LUT_RADIUS && ay <= GRADIENT_LUT_RADIUS {
        let scale = 255.0 / (core::f32::consts::PI * 2.0);
        let pi = core::f32::consts::PI;
        let theta = (ay as f32).atan2(ax as f32);
        let value = match (gx > 0, gy > 0) {
            (true, true) => (theta + pi) * scale,
            (true, false) => (pi - theta) * scale,
            (false, true) => (pi * 2.0 - theta) * scale,
            (false, false) => theta * scale,
        };
        return value.round() as u8;
    }
    let angle = (gy as f32).atan2(gx as f32);
    ((angle + core::f32::consts::PI) * (255.0 / (core::f32::consts::PI * 2.0))).round() as u8
}

/// The shader's table for gradients of magnitude up to `radius` on an axis:
/// the thresholds and the CPU's exceptions, found by evaluating its float
/// steps at every lattice point within a hair of a threshold (the float
/// steps carry an error far below the hair, so nothing farther can differ).
fn orientation_table(radius: u32) -> Vec<u32> {
    let angles = threshold_angles();
    let q31: Vec<(u32, u32)> = angles.iter().map(|&a| q31_pair(a)).collect();
    // Half a thousandth of a byte, in radians.
    let margin = 5e-4 / angle_scale();
    let mut exceptions: Vec<(u32, u32)> = Vec::new();
    for &theta in &angles {
        let t = theta.tan();
        for ax in 1..=radius {
            let y = f64::from(ax) * t;
            let delta = f64::from(ax) * (1.0 + t * t) * margin;
            let first = (y - delta).ceil().max(1.0);
            let last = (y + delta).floor().min(f64::from(radius));
            let mut ay = first;
            while ay <= last {
                let ay_int = ay as u32;
                let (half, whole) = classify(ax, ay_int, &q31);
                for (q, sx, sy) in [(0u32, -1, -1), (1, 1, 1), (2, 1, -1), (3, -1, 1)] {
                    let cpu = cpu_orientation(sx * ax as i32, sy * ay_int as i32);
                    if cpu != table_byte(q, half, whole) {
                        exceptions.push(((q << 24) | (ay_int << 12) | ax, u32::from(cpu)));
                    }
                }
                ay += 1.0;
            }
        }
    }
    exceptions.sort_unstable();
    exceptions.dedup();
    let mut table = Vec::with_capacity(1 + 2 * angles.len() + 2 * exceptions.len());
    table.push(exceptions.len() as u32);
    for (c, s) in q31 {
        table.push(c);
        table.push(s);
    }
    for (key, value) in exceptions {
        table.push(key);
        table.push(value);
    }
    table
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every lattice point of the Scharr range: the shader's rule (threshold
    /// classification plus exceptions) against the CPU's float steps.
    /// Exhaustive; run by hand with `--ignored`.
    #[test]
    #[ignore = "exhaustive over 16.6 million gradients"]
    fn orientation_table_equals_the_cpu_rule() {
        let radius = 4080u32;
        let table = orientation_table(radius);
        let exceptions: std::collections::HashMap<u32, u32> = table
            [1 + 2 * (ORIENT_HALF + ORIENT_WHOLE)..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| (p[0], p[1]))
            .collect();
        let q31: Vec<(u32, u32)> = threshold_angles().iter().map(|&a| q31_pair(a)).collect();
        let mut bad = 0u64;
        for ay in 1..=radius {
            for ax in 1..=radius {
                let (half, whole) = classify(ax, ay, &q31);
                for (q, sx, sy) in [(0u32, -1, -1), (1, 1, 1), (2, 1, -1), (3, -1, 1)] {
                    let key = (q << 24) | (ay << 12) | ax;
                    let got = exceptions
                        .get(&key)
                        .copied()
                        .unwrap_or(u32::from(table_byte(q, half, whole)));
                    let cpu = u32::from(cpu_orientation(sx * ax as i32, sy * ay as i32));
                    if got != cpu {
                        bad += 1;
                    }
                }
            }
        }
        assert_eq!(bad, 0, "{} exceptions", exceptions.len());
    }
}
