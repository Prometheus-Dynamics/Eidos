//! `filter.blur` on the GPU (`shaders/filter_blur.wgsl` and
//! `shaders/filter_guided.wgsl`): the box and Gaussian blurs, the median and
//! local rank filters, the speckle rule, the bilateral filter on both CPU
//! routes (float and fixed-point) and the fast guided filter, on any luma
//! layout and border. Weight tables are computed on the host, the way the
//! CPU computes them, and the shaders apply them in the CPU's order.
//! `tests/backend_conformance.rs` holds every op to the eidos-filter op,
//! byte for byte; written, untested on board.
//!
//! The Gaussian sums follow the CPU's: u32 through radius 6, and past it
//! (a window sum reaches `255 * 16^r`) exact multi-word integers, which the
//! CPU holds in u64 or 320 bits, up to the documented radius 63.

use eidos_filter::{
    BilateralConfig, BilateralSpatialSupport, BlurConfig, BorderMode, FastGuidedFilterConfig,
    LocalFilterConfig, LocalFilterMode, SpeckleDenoiseConfig,
};
use eidos_frame::LumaSourceKind;

use super::filter_common::{LUMA, PARAMS_LEN, Params, SRC, groups, upload_luma};
use super::kernel::{ComputeKernel, Dispatch, f32_bytes};
use super::{GpuDevice, LumaImage};

const SOURCE: &str = concat!(
    include_str!("shaders/exact.wgsl"),
    include_str!("shaders/wide.wgsl"),
    include_str!("shaders/luma_source.wgsl"),
    include_str!("shaders/filter_blur.wgsl")
);

const GUIDED_SOURCE: &str = concat!(
    include_str!("shaders/exact.wgsl"),
    include_str!("shaders/wide.wgsl"),
    include_str!("shaders/luma_source.wgsl"),
    include_str!("shaders/filter_guided.wgsl")
);

const DST: usize = 2;
const SUMS: usize = 3;
const WEIGHTS: usize = 4;
const SPATIAL: usize = 5;
const RANGE: usize = 6;

const DECODE: usize = 0;
const BLUR_H: usize = 1;
const BLUR_V: usize = 2;
const LOCAL: usize = 3;
const BILATERAL_FLOAT: usize = 4;
const BILATERAL_FIXED: usize = 5;
const GAUSS_H: usize = 6;
const GAUSS_V: usize = 7;

/// The largest Gaussian radius the u32 sums hold on every image, and the
/// largest the op documents (`eidos-filter` refuses one above it).
pub(super) const GAUSSIAN_U32_MAX_RADIUS: u32 = 6;
pub(super) const GAUSSIAN_MAX_RADIUS: u32 = 63;

const LOCAL_MIN: u32 = 0;
const LOCAL_MAX: u32 = 1;
const LOCAL_MEAN: u32 = 2;
const LOCAL_RANGE: u32 = 3;
const LOCAL_RANK: u32 = 4;
const LOCAL_SPECKLE: u32 = 5;

const WEIGHT_SCALE: f32 = 1_048_576.0;

/// The epsilon past which [`GpuFastGuided`] refuses: the op's documented
/// range. The exact division needs quotients above about 2^-70.
const GUIDED_MAX_EPSILON: f32 = 65025.0;

/// `filter.blur`'s window filters with their buffers, kept across calls.
pub struct GpuBlur {
    kernel: ComputeKernel,
}

impl GpuBlur {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.filter.blur",
                SOURCE,
                &[
                    ("decode_luma", &[SRC, LUMA]),
                    ("blur_horizontal", &[LUMA, SUMS, WEIGHTS]),
                    ("blur_vertical", &[DST, SUMS, WEIGHTS]),
                    ("local_window", &[LUMA, DST]),
                    ("bilateral_float", &[LUMA, DST, SPATIAL, RANGE]),
                    ("bilateral_fixed", &[LUMA, DST, WEIGHTS]),
                    ("gauss_horizontal", &[LUMA, SUMS, WEIGHTS]),
                    ("gauss_vertical", &[DST, SUMS, WEIGHTS]),
                ],
                PARAMS_LEN,
                7,
            )?,
        })
    }

    fn run(
        &mut self,
        gpu: &GpuDevice,
        params: &Params,
        n: usize,
        passes: &[(usize, u32)],
    ) -> Result<Vec<u8>, String> {
        let words = n.div_ceil(4);
        self.kernel.reserve(gpu, LUMA, 4 * words as u64)?;
        self.kernel.reserve(gpu, DST, 4 * words as u64)?;
        let mut dispatches = vec![Dispatch {
            entry: DECODE,
            groups: groups(words, 64),
        }];
        dispatches.extend(
            passes
                .iter()
                .map(|&(entry, groups)| Dispatch { entry, groups }),
        );
        let read = self
            .kernel
            .run(gpu, &params.bytes(), &dispatches, &[(DST, n)])?;
        Ok(read.into_iter().next().unwrap_or_default())
    }

    /// The separable sum with `kernel` taps on each axis and the rounding
    /// divisor `area`.
    fn separable(
        &mut self,
        gpu: &GpuDevice,
        config: BlurConfig,
        taps: &[u32],
        area: u32,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        if config.border == BorderMode::Skip && config.radius > 0 {
            return Err("blur: sample skipped by border policy".to_string());
        }
        let mut params = Params::new(width, height, config.border);
        params.args[0] = config.radius;
        // The whole row a Constant border gives, as the CPU's padded copy
        // sums it (Transparent reads zeros).
        let fill = match config.border {
            BorderMode::Constant(value) => u32::from(value),
            _ => 0,
        };
        params.extra[0] = taps.iter().fold(0u32, |sum, &tap| {
            sum.saturating_add(fill.saturating_mul(tap))
        });
        params.extra[1] = area;
        upload_luma(&mut self.kernel, gpu, &mut params, src, width, height)?;
        let bytes: Vec<u8> = taps.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.kernel.write(gpu, WEIGHTS, &bytes)?;
        self.kernel.reserve(gpu, SUMS, 4 * n as u64)?;
        self.run(
            gpu,
            &params,
            n,
            &[(BLUR_H, groups(n, 64)), (BLUR_V, groups(n.div_ceil(4), 64))],
        )
    }

    /// `BoxBlur::apply`. A read outside the image under [`BorderMode::Skip`]
    /// is `Err` as on the CPU.
    pub fn box_blur(
        &mut self,
        gpu: &GpuDevice,
        config: BlurConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        let diameter = config.radius.saturating_mul(2).saturating_add(1);
        let area = diameter.saturating_mul(diameter).max(1);
        let taps = vec![1u32; diameter as usize];
        self.separable(gpu, config, &taps, area, src, width, height)
    }

    /// `GaussianBlur::apply`.
    pub fn gaussian_blur(
        &mut self,
        gpu: &GpuDevice,
        config: BlurConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        if config.radius > GAUSSIAN_MAX_RADIUS {
            return Err("gaussian_blur: radius is above 63".to_string());
        }
        if config.radius > GAUSSIAN_U32_MAX_RADIUS {
            return self.gaussian_exact(gpu, config, src, width, height);
        }
        // Exact in u32 through radius 6: the taps total 4^r and the window
        // sum plus its rounding half is at most 255 * 2^24 + 2^23.
        let taps = binomial_taps(config.radius as usize);
        let kernel_sum = taps
            .iter()
            .fold(0u32, |sum, &tap| sum.wrapping_add(tap))
            .max(1);
        let area = kernel_sum.saturating_mul(kernel_sum).max(1);
        self.separable(gpu, config, &taps, area, src, width, height)
    }

    /// The Gaussian of radius 7 to 63 in multi-word integers.
    fn gaussian_exact(
        &mut self,
        gpu: &GpuDevice,
        config: BlurConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        if config.border == BorderMode::Skip {
            return Err("blur: sample skipped by border policy".to_string());
        }
        let radius = config.radius as usize;
        let limbs = |bits: usize| bits.div_ceil(32) as u32;
        // A horizontal sum is below 2^(2r + 8); a window sum plus its
        // rounding half is below 2^(4r + 9).
        let (hl, vl) = (limbs(2 * radius + 8), limbs(4 * radius + 9));
        let mut params = Params::new(width, height, config.border);
        params.args[0] = config.radius;
        params.extra[2] = hl;
        params.extra[3] = vl;
        upload_luma(&mut self.kernel, gpu, &mut params, src, width, height)?;
        self.kernel.write(gpu, WEIGHTS, &binomial_limbs(radius))?;
        self.kernel
            .reserve(gpu, SUMS, 4 * u64::from(hl) * n as u64)?;
        self.run(
            gpu,
            &params,
            n,
            &[
                (GAUSS_H, groups(n, 64)),
                (GAUSS_V, groups(n.div_ceil(4), 64)),
            ],
        )
    }

    /// `MedianBlur::apply`.
    pub fn median_blur(
        &mut self,
        gpu: &GpuDevice,
        config: BlurConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        let diameter = config.radius.saturating_mul(2).saturating_add(1);
        let rank = diameter.saturating_mul(diameter) / 2;
        self.local(
            gpu,
            config.radius,
            config.border,
            (LOCAL_RANK, rank, 0),
            config.radius > 0,
            src,
            width,
            height,
        )
    }

    /// `LocalFilter::apply`. `Err` for a rank past 100, as on the CPU: the
    /// rank is a percentile of the window.
    pub fn local_filter(
        &mut self,
        gpu: &GpuDevice,
        config: LocalFilterConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        let diameter = config.radius.saturating_mul(2).saturating_add(1);
        let window = diameter.saturating_mul(diameter);
        let mode = match config.mode {
            LocalFilterMode::Min => (LOCAL_MIN, 0, 0),
            LocalFilterMode::Max => (LOCAL_MAX, 0, 0),
            LocalFilterMode::Mean => (LOCAL_MEAN, 0, 0),
            LocalFilterMode::Range => (LOCAL_RANGE, 0, 0),
            LocalFilterMode::Median => (LOCAL_RANK, window / 2, 0),
            LocalFilterMode::Rank { rank } => {
                if rank > 100 {
                    return Err("local_filter: the rank is a percentile, 0 to 100".to_string());
                }
                let target = (u32::from(rank).saturating_mul(window.saturating_sub(1)) + 50) / 100;
                (LOCAL_RANK, target, 0)
            }
        };
        self.local(
            gpu,
            config.radius,
            config.border,
            mode,
            config.radius > 0,
            src,
            width,
            height,
        )
    }

    /// `SpeckleDenoise::apply`.
    pub fn denoise_speckles(
        &mut self,
        gpu: &GpuDevice,
        config: SpeckleDenoiseConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        let diameter = config.radius.saturating_mul(2).saturating_add(1);
        let rank = diameter.saturating_mul(diameter) / 2;
        self.local(
            gpu,
            config.radius,
            config.border,
            (LOCAL_SPECKLE, rank, u32::from(config.threshold)),
            config.radius > 0 && config.threshold != 0,
            src,
            width,
            height,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn local(
        &mut self,
        gpu: &GpuDevice,
        radius: u32,
        border: BorderMode,
        (mode, rank, threshold): (u32, u32, u32),
        reads_outside: bool,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        if border == BorderMode::Skip && reads_outside {
            return Err("local: sample skipped by border policy".to_string());
        }
        let mut params = Params::new(width, height, border);
        params.args = [radius, mode, rank, threshold];
        upload_luma(&mut self.kernel, gpu, &mut params, src, width, height)?;
        self.run(gpu, &params, n, &[(LOCAL, groups(n.div_ceil(4), 64))])
    }

    /// `BilateralFilter::apply`: the fixed-point route at radius 1 under
    /// Clamp, the float route otherwise.
    pub fn bilateral(
        &mut self,
        gpu: &GpuDevice,
        config: BilateralConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        if !config.spatial_sigma.is_finite() || config.spatial_sigma <= 0.0 {
            return Err("bilateral: spatial sigma must be positive".to_string());
        }
        if !config.range_sigma.is_finite() || config.range_sigma <= 0.0 {
            return Err("bilateral: range sigma must be positive".to_string());
        }
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        if config.border == BorderMode::Skip && config.radius > 0 {
            return Err("bilateral: sample skipped by border policy".to_string());
        }
        let disc = config.spatial_support == BilateralSpatialSupport::Disc;
        let mut params = Params::new(width, height, config.border);
        params.args[0] = config.radius;
        params.args[1] = u32::from(disc);
        upload_luma(&mut self.kernel, gpu, &mut params, src, width, height)?;
        let spatial_denom = 2.0 * config.spatial_sigma * config.spatial_sigma;
        let range_denom = 2.0 * config.range_sigma * config.range_sigma;
        let entry = if config.radius == 1 && config.border == BorderMode::Clamp {
            let table = bilateral_fixed_table(disc, spatial_denom, range_denom);
            let bytes: Vec<u8> = table.iter().flat_map(|v| v.to_le_bytes()).collect();
            self.kernel.write(gpu, WEIGHTS, &bytes)?;
            BILATERAL_FIXED
        } else {
            let radius = config.radius as i32;
            let diameter = (2 * radius + 1) as usize;
            let mut spatial = vec![0.0f32; diameter * diameter];
            for ky in 0..diameter {
                for kx in 0..diameter {
                    let dx = kx as i32 - radius;
                    let dy = ky as i32 - radius;
                    spatial[ky * diameter + kx] =
                        (-((dx * dx + dy * dy) as f32) / spatial_denom).exp();
                }
            }
            let range: Vec<f32> = (0..256)
                .map(|dr| {
                    let dr = dr as f32;
                    (-(dr * dr) / range_denom).exp()
                })
                .collect();
            self.kernel.write(gpu, SPATIAL, &f32_bytes(&spatial))?;
            self.kernel.write(gpu, RANGE, &f32_bytes(&range))?;
            BILATERAL_FLOAT
        };
        self.run(gpu, &params, n, &[(entry, groups(n.div_ceil(4), 64))])
    }
}

/// The CPU's u32 Gaussian weights: row `2 * radius` of Pascal's triangle
/// with its saturating arithmetic (exact through radius 15; the blur uses
/// them through radius 6).
pub(super) fn binomial_taps(radius: usize) -> Vec<u32> {
    if radius == 0 {
        return vec![1];
    }
    let order = radius.saturating_mul(2);
    let mut value = 1u32;
    let mut weights = vec![value];
    for k in 1..=order {
        let numerator = order.saturating_sub(k).saturating_add(1) as u32;
        value = value.saturating_mul(numerator) / k as u32;
        weights.push(value.max(1));
    }
    weights
}

/// Row `2 * radius` of Pascal's triangle, exact, four u32 limbs a weight
/// (`C(126, 63) < 2^123`).
pub(super) fn binomial_limbs(radius: usize) -> Vec<u8> {
    let mut row = vec![1u128];
    for _ in 0..radius * 2 {
        let mut next = vec![1u128; row.len() + 1];
        for k in 1..row.len() {
            next[k] = row[k - 1] + row[k];
        }
        row = next;
    }
    row.iter()
        .flat_map(|w| (0..4).flat_map(move |l| ((*w >> (32 * l)) as u32).to_le_bytes()))
        .collect()
}

fn fixed_weight(weight: f32) -> u32 {
    (weight * WEIGHT_SCALE).round().max(1.0) as u32
}

/// The fixed-point weights of the radius-1 Clamp route: the corner table,
/// the side table and the center weight, indexed by the absolute difference.
fn bilateral_fixed_table(disc: bool, spatial_denom: f32, range_denom: f32) -> Vec<u32> {
    let range = |dr: usize| {
        let diff = dr as f32;
        (-(diff * diff) / range_denom).exp()
    };
    let corner = (-(2.0f32) / spatial_denom).exp();
    let side = (-(1.0f32) / spatial_denom).exp();
    let mut table = vec![0u32; 768];
    for dr in 0..256 {
        table[dr] = if disc {
            0
        } else {
            fixed_weight(corner * range(dr))
        };
        table[256 + dr] = fixed_weight(side * range(dr));
        table[512 + dr] = if disc {
            WEIGHT_SCALE as u32
        } else {
            fixed_weight(range(dr))
        };
    }
    table
}

const LOW: usize = 2;
const INTEGRAL: usize = 3;
const SQUARES: usize = 4;
const COEFF: usize = 5;
const FLOAT_INTEGRAL: usize = 6;
const GUIDED_DST: usize = 7;

const GUIDED_DECODE: usize = 0;
const DOWNSAMPLE: usize = 1;
const INTEGRAL_ROWS: usize = 2;
const INTEGRAL_COLUMNS: usize = 3;
const COEFFICIENTS: usize = 4;
const FLOAT_ROWS_A: usize = 5;
const FLOAT_ROWS_B: usize = 6;
const FLOAT_COLUMNS: usize = 7;
const BOX_MEAN_A: usize = 8;
const BOX_MEAN_B: usize = 9;
const GUIDED_OUTPUT: usize = 10;

/// `FastGuidedFilter` with its buffers, kept across calls.
pub struct GpuFastGuided {
    kernel: ComputeKernel,
}

impl GpuFastGuided {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.filter.fast_guided",
                GUIDED_SOURCE,
                &[
                    ("decode_luma", &[SRC, LUMA]),
                    ("downsample", &[LUMA, LOW]),
                    ("integral_rows", &[LOW, INTEGRAL, SQUARES]),
                    ("integral_columns", &[INTEGRAL, SQUARES]),
                    ("coefficients", &[INTEGRAL, SQUARES, COEFF]),
                    ("float_rows_a", &[COEFF, FLOAT_INTEGRAL]),
                    ("float_rows_b", &[COEFF, FLOAT_INTEGRAL]),
                    ("float_columns", &[FLOAT_INTEGRAL]),
                    ("box_mean_a", &[COEFF, FLOAT_INTEGRAL]),
                    ("box_mean_b", &[COEFF, FLOAT_INTEGRAL]),
                    ("guided_output", &[LUMA, COEFF, GUIDED_DST]),
                ],
                PARAMS_LEN,
                8,
            )?,
        })
    }

    /// `FastGuidedFilter::apply`. `Err` for what the CPU refuses: a packed
    /// source, an epsilon that is negative or not finite, a border other
    /// than Clamp; and for an epsilon past the op's documented 65025.
    pub fn apply(
        &mut self,
        gpu: &GpuDevice,
        config: FastGuidedFilterConfig,
        src: LumaImage<'_>,
        width: usize,
        height: usize,
    ) -> Result<Vec<u8>, String> {
        if config.epsilon < 0.0 || !config.epsilon.is_finite() {
            return Err("fast_guided: epsilon must be finite and non-negative".to_string());
        }
        if config.epsilon > GUIDED_MAX_EPSILON {
            return Err("fast_guided: epsilon is past its documented range".to_string());
        }
        if !matches!(src.kind, LumaSourceKind::Native | LumaSourceKind::Nv12) {
            return Err("fast_guided: the source must be a luma plane".to_string());
        }
        if config.border != BorderMode::Clamp {
            return Err("fast_guided: the border must be Clamp".to_string());
        }
        let n = width * height;
        if n == 0 {
            return Ok(Vec::new());
        }
        let subsampling = config.subsampling.max(1) as usize;
        let low_width = width.div_ceil(subsampling);
        let low_height = height.div_ceil(subsampling);
        let low_n = low_width * low_height;
        let radius = if subsampling > 1 {
            (config.radius as usize).div_ceil(subsampling).max(1)
        } else {
            config.radius as usize
        };
        let mut params = Params::new(width, height, BorderMode::Clamp);
        params.args = [
            low_width as u32,
            low_height as u32,
            subsampling as u32,
            radius as u32,
        ];
        params.fargs = [0.0, config.epsilon, 0.0, 0.0];
        upload_luma(&mut self.kernel, gpu, &mut params, src, width, height)?;
        let integral_entries = ((low_width + 1) * (low_height + 1)) as u64;
        let words = n.div_ceil(4);
        self.kernel.reserve(gpu, LUMA, 4 * words as u64)?;
        self.kernel
            .reserve(gpu, LOW, 4 * low_n.div_ceil(4) as u64)?;
        self.kernel.reserve(gpu, INTEGRAL, 4 * integral_entries)?;
        self.kernel.reserve(gpu, SQUARES, 8 * integral_entries)?;
        self.kernel.reserve(gpu, COEFF, 8 * low_n as u64)?;
        self.kernel
            .reserve(gpu, FLOAT_INTEGRAL, 4 * integral_entries)?;
        self.kernel.reserve(gpu, GUIDED_DST, 4 * words as u64)?;
        let rows = groups(low_height, 64);
        let columns = groups(low_width, 64);
        let pixels = groups(low_n, 64);
        let dispatches = [
            (GUIDED_DECODE, groups(words, 64)),
            (DOWNSAMPLE, groups(low_n.div_ceil(4), 64)),
            (INTEGRAL_ROWS, rows),
            (INTEGRAL_COLUMNS, columns),
            (COEFFICIENTS, pixels),
            (FLOAT_ROWS_A, rows),
            (FLOAT_COLUMNS, columns),
            (BOX_MEAN_A, pixels),
            (FLOAT_ROWS_B, rows),
            (FLOAT_COLUMNS, columns),
            (BOX_MEAN_B, pixels),
            (GUIDED_OUTPUT, groups(words, 64)),
        ]
        .map(|(entry, groups)| Dispatch { entry, groups });
        let read = self
            .kernel
            .run(gpu, &params.bytes(), &dispatches, &[(GUIDED_DST, n)])?;
        Ok(read.into_iter().next().unwrap_or_default())
    }
}
