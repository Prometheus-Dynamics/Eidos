//! The `filter.adjustments` cases: each eidos-filter op on luma frames (the
//! reference and this build's CPU path, tight and strided), and its GPU path,
//! byte for byte. Every op covers its CPU routes: the tile sizes that take
//! the 8x8 and full-scan histogram routes and the merged GPU folds, the
//! linear and table sharpening routes and each border. Row-ring normalization
//! also takes every source layout.
//!
//! A job is listed with whether the CPU must refuse it (a bad configuration,
//! or a read outside the image under `Skip`); the CPU half asserts that, so
//! no job can pass because both sides refused it, and a refused job compares
//! equal as the [`REFUSED`](super::filter_ops) marker. The in-place ops take
//! luma frames only, so their cases run the grey and `R8` variants.

use eidos_core::EidosError;
use eidos_filter::{
    ApplyLut, BorderMode, Clahe, Clahe64, ClaheConfig, ContrastStretch, ContrastStretchConfig,
    EqualizeHistogram, FrameToFrameArgs, GammaConfig, GammaCorrection, HighBoostConfig,
    HighBoostSharpen, IntegralMeanStddevNormalize, IntegralMeanStddevNormalizeConfig,
    LogIntensityConfig, LogIntensityCorrection, LumaFrame, LumaInPlaceArgs, LutArgs,
    MinMaxNormalize, RowRingMeanStddevNormalize, RowRingMeanStddevNormalizeConfig,
    TileMeanGainMapConfig, TileMeanGainMapCorrection, TileMeanStddevFixedPointNormalize,
    TileMeanStddevNormalize, TileMeanStddevNormalizeConfig, TilePercentileContrastConfig,
    TilePercentileContrastStretch, UnsharpMask, UnsharpMaskConfig,
};

use super::filter_ops::{Variant, cases, frame_for, luma_dst, outcome, variants};
use super::motion::{Layout, both_routes, tight_bytes};
use super::{Input, Output};

#[cfg(feature = "gpu")]
use super::filter_ops::luma_image;
#[cfg(feature = "gpu")]
use eidos_daedalus::gpu::{GpuAdjustments, GpuSharpen, GpuWindowNormalize};

#[cfg(feature = "gpu")]
type Device = eidos_daedalus::gpu::GpuDevice;

/// A job and whether the CPU must refuse it.
type Job<P> = (P, bool);

pub(super) fn adjust_inputs() -> Vec<Input> {
    super::filter_blur::blur_inputs()
}

fn luma_variants(input: &Input) -> Vec<Variant> {
    variants(input)
        .into_iter()
        .filter(|variant| matches!(variant.layout, Layout::Grey | Layout::R8))
        .collect()
}

/// Runs an in-place op over `input`'s luma frames, tight and strided.
fn in_place<P: Clone>(
    input: &Input,
    jobs: &[Job<P>],
    apply: impl Fn(&P, &mut LumaFrame) -> Result<Vec<u8>, EidosError>,
) -> Output {
    let mut out = Vec::new();
    for variant in luma_variants(input) {
        for (job, refused) in cases(&variant, jobs) {
            out.extend(both_routes(|pad| {
                let mut frame = LumaFrame::from_frame_unchecked(frame_for(&variant, pad));
                let result = apply(&job, &mut frame);
                assert_eq!(
                    result.is_err(),
                    refused,
                    "{}: a job's refusal is not what it lists",
                    input.name
                );
                outcome(result.map(|extra| {
                    let mut bytes = tight_bytes(frame.as_frame(), variant.w, variant.h);
                    bytes.extend(extra);
                    bytes
                }))
            }));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn gpu_in_place<P: Clone, K>(
    device: &Device,
    input: &Input,
    jobs: &[Job<P>],
    kernel: impl Fn(&Device) -> K,
    run: impl Fn(&mut K, &Device, &P, &Variant) -> Result<Vec<u8>, String>,
) -> Output {
    let mut gpu = kernel(device);
    let mut out = Vec::new();
    for variant in luma_variants(input) {
        for (job, _) in cases(&variant, jobs) {
            out.extend(outcome(run(&mut gpu, device, &job, &variant)));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn adjustments(device: &Device) -> GpuAdjustments {
    GpuAdjustments::new(device).expect("kernel")
}

fn luts() -> Vec<Job<[u8; 256]>> {
    let mut noise = [0u8; 256];
    let mut state = 37u32;
    for value in &mut noise {
        state = state.wrapping_mul(2_654_435_761).wrapping_add(11);
        *value = (state >> 24) as u8;
    }
    vec![
        (core::array::from_fn(|i| 255 - i as u8), false),
        (core::array::from_fn(|i| i as u8), false),
        (noise, false),
        ([200; 256], false),
    ]
}

pub(super) fn apply_lut_cpu(input: &Input) -> Output {
    in_place(input, &luts(), |table, frame| {
        ApplyLut::new(*table)
            .apply(LutArgs { frame })
            .map(|_| Vec::new())
    })
}

#[cfg(feature = "gpu")]
pub(super) fn apply_lut_gpu(device: &Device, input: &Input) -> Output {
    gpu_in_place(device, input, &luts(), adjustments, |gpu, d, table, v| {
        gpu.apply_lut(d, table, luma_image(v), v.w, v.h)
    })
}

fn gammas() -> Vec<Job<GammaConfig>> {
    [1.0, 0.5, 2.2, 0.001, -1.0, f32::NAN, 40.0]
        .iter()
        .map(|&gamma| (GammaConfig { gamma }, false))
        .collect()
}

pub(super) fn gamma_cpu(input: &Input) -> Output {
    in_place(input, &gammas(), |config, frame| {
        GammaCorrection::new(*config)
            .apply(LumaInPlaceArgs { frame })
            .map(|_| Vec::new())
    })
}

#[cfg(feature = "gpu")]
pub(super) fn gamma_gpu(device: &Device, input: &Input) -> Output {
    gpu_in_place(device, input, &gammas(), adjustments, |gpu, d, c, v| {
        gpu.gamma_correction(d, *c, luma_image(v), v.w, v.h)
    })
}

fn log_gains() -> Vec<Job<LogIntensityConfig>> {
    [1.0, 5.0, 0.0, 0.25, 1000.0, -3.0]
        .iter()
        .map(|&gain| (LogIntensityConfig { gain }, false))
        .collect()
}

pub(super) fn log_intensity_cpu(input: &Input) -> Output {
    in_place(input, &log_gains(), |config, frame| {
        LogIntensityCorrection::new(*config)
            .apply(LumaInPlaceArgs { frame })
            .map(|_| Vec::new())
    })
}

#[cfg(feature = "gpu")]
pub(super) fn log_intensity_gpu(device: &Device, input: &Input) -> Output {
    gpu_in_place(device, input, &log_gains(), adjustments, |gpu, d, c, v| {
        gpu.log_intensity_correction(d, *c, luma_image(v), v.w, v.h)
    })
}

fn contrast_jobs() -> Vec<Job<ContrastStretchConfig>> {
    let cfg = |low, high| ContrastStretchConfig { low, high };
    vec![
        (cfg(10, 200), false),
        (cfg(0, 255), false),
        (cfg(0, 1), false),
        (cfg(254, 255), false),
        (cfg(127, 128), false),
        (cfg(3, 192), false),
        (cfg(5, 5), true),
        (cfg(9, 3), true),
    ]
}

pub(super) fn contrast_cpu(input: &Input) -> Output {
    in_place(input, &contrast_jobs(), |config, frame| {
        ContrastStretch::new(*config)
            .apply(LumaInPlaceArgs { frame })
            .map(|_| Vec::new())
    })
}

#[cfg(feature = "gpu")]
pub(super) fn contrast_gpu(device: &Device, input: &Input) -> Output {
    gpu_in_place(
        device,
        input,
        &contrast_jobs(),
        adjustments,
        |gpu, d, c, v| gpu.contrast_stretch(d, *c, luma_image(v), v.w, v.h),
    )
}

pub(super) fn min_max_cpu(input: &Input) -> Output {
    in_place(input, &[((), false)], |_, frame| {
        MinMaxNormalize::new()
            .apply(LumaInPlaceArgs { frame })
            .map(|(min, max)| vec![min, max])
    })
}

#[cfg(feature = "gpu")]
pub(super) fn min_max_gpu(device: &Device, input: &Input) -> Output {
    gpu_in_place(
        device,
        input,
        &[((), false)],
        adjustments,
        |gpu, d, (), v| {
            let (mut bytes, (min, max)) = gpu.min_max_normalize(d, luma_image(v), v.w, v.h)?;
            bytes.extend([min, max]);
            Ok(bytes)
        },
    )
}

pub(super) fn equalize_cpu(input: &Input) -> Output {
    in_place(input, &[((), false)], |_, frame| {
        EqualizeHistogram::new()
            .apply(LumaInPlaceArgs { frame })
            .map(|_| Vec::new())
    })
}

#[cfg(feature = "gpu")]
pub(super) fn equalize_gpu(device: &Device, input: &Input) -> Output {
    gpu_in_place(
        device,
        input,
        &[((), false)],
        adjustments,
        |gpu, d, (), v| gpu.equalize_histogram(d, luma_image(v), v.w, v.h),
    )
}

fn clahe_jobs() -> Vec<Job<ClaheConfig>> {
    let cfg = |tile_width, tile_height, clip_limit| ClaheConfig {
        tile_width,
        tile_height,
        clip_limit,
    };
    vec![
        // The 8x8 route, clipped and not.
        (cfg(8, 8, 40), false),
        (cfg(8, 8, 0), false),
        // Few and many touched bins, the excess spread evenly or not.
        (cfg(16, 16, 3), false),
        (cfg(4, 7, 1), false),
        (cfg(64, 64, 40), false),
        (cfg(64, 64, 1), false),
        // Clipping with the darkest occupied bin anywhere (it maps to 0).
        (cfg(8, 8, 2), false),
        (cfg(3, 5, 1), false),
        // A tile over 4096 pixels: the merged folds, the CPU's full scan.
        (cfg(100, 50, 10), false),
        (cfg(100, 50, 0), false),
        // Degenerate tiles and limits: the single-value identity, no excess.
        (cfg(1, 1, 0), false),
        (cfg(3, 2, 100_000), false),
        (cfg(0, 0, 5), false),
        (cfg(5000, 5000, 7), false),
    ]
}

pub(super) fn clahe_cpu(input: &Input) -> Output {
    in_place(input, &clahe_jobs(), |config, frame| {
        Clahe::new(*config)
            .apply(LumaInPlaceArgs { frame })
            .map(|_| Vec::new())
    })
}

#[cfg(feature = "gpu")]
pub(super) fn clahe_gpu(device: &Device, input: &Input) -> Output {
    gpu_in_place(device, input, &clahe_jobs(), adjustments, |gpu, d, c, v| {
        gpu.clahe(d, *c, luma_image(v), v.w, v.h)
    })
}

pub(super) fn clahe_64_cpu(input: &Input) -> Output {
    in_place(input, &clahe_jobs(), |config, frame| {
        Clahe64::new(*config)
            .apply(LumaInPlaceArgs { frame })
            .map(|_| Vec::new())
    })
}

#[cfg(feature = "gpu")]
pub(super) fn clahe_64_gpu(device: &Device, input: &Input) -> Output {
    gpu_in_place(device, input, &clahe_jobs(), adjustments, |gpu, d, c, v| {
        gpu.clahe_64bin(d, *c, luma_image(v), v.w, v.h)
    })
}

fn percentile_jobs() -> Vec<Job<TilePercentileContrastConfig>> {
    let cfg = |tile_width, tile_height, low, high| TilePercentileContrastConfig {
        tile_width,
        tile_height,
        low_percentile_milli: low,
        high_percentile_milli: high,
    };
    vec![
        (cfg(8, 8, 10, 990), false),
        (cfg(16, 8, 0, 1000), false),
        (cfg(64, 64, 250, 750), false),
        (cfg(100, 100, 0, 1), false),
        (cfg(1, 3, 100, 900), false),
        (cfg(0, 0, 400, 600), false),
        (cfg(8, 8, 500, 500), true),
        (cfg(8, 8, 900, 100), true),
        (cfg(8, 8, 10, 1001), true),
    ]
}

pub(super) fn tile_percentile_cpu(input: &Input) -> Output {
    in_place(input, &percentile_jobs(), |config, frame| {
        TilePercentileContrastStretch::new(*config)
            .apply(LumaInPlaceArgs { frame })
            .map(|_| Vec::new())
    })
}

#[cfg(feature = "gpu")]
pub(super) fn tile_percentile_gpu(device: &Device, input: &Input) -> Output {
    gpu_in_place(
        device,
        input,
        &percentile_jobs(),
        adjustments,
        |gpu, d, c, v| gpu.tile_percentile_contrast_stretch(d, *c, luma_image(v), v.w, v.h),
    )
}

fn gain_jobs() -> Vec<Job<TileMeanGainMapConfig>> {
    let cfg =
        |tile_width, tile_height, target_mean, min_mean, max_gain_milli| TileMeanGainMapConfig {
            tile_width,
            tile_height,
            target_mean,
            min_mean,
            max_gain_milli,
        };
    vec![
        (cfg(8, 8, 128, 8, 4000), false),
        (cfg(64, 64, 90, 1, 65535), false),
        (cfg(100, 100, 128, 16, 2000), false),
        (cfg(3, 1, 128, 1, 1000), false),
        (cfg(8, 8, 0, 8, 4000), false),
        (cfg(8, 8, 128, 0, 4000), true),
        (cfg(8, 8, 128, 8, 0), true),
    ]
}

pub(super) fn tile_gain_cpu(input: &Input) -> Output {
    in_place(input, &gain_jobs(), |config, frame| {
        TileMeanGainMapCorrection::new(*config)
            .apply(LumaInPlaceArgs { frame })
            .map(|_| Vec::new())
    })
}

#[cfg(feature = "gpu")]
pub(super) fn tile_gain_gpu(device: &Device, input: &Input) -> Output {
    gpu_in_place(device, input, &gain_jobs(), adjustments, |gpu, d, c, v| {
        gpu.tile_mean_gain_map_correction(d, *c, luma_image(v), v.w, v.h)
    })
}

fn stddev_jobs() -> Vec<Job<TileMeanStddevNormalizeConfig>> {
    let cfg = |tile_width, tile_height, target_mean, target_stddev, min_stddev| {
        TileMeanStddevNormalizeConfig {
            tile_width,
            tile_height,
            target_mean,
            target_stddev,
            min_stddev,
        }
    };
    vec![
        (cfg(8, 8, 128, 48, 4), false),
        (cfg(64, 64, 100, 30, 1), false),
        (cfg(100, 100, 128, 48, 4), false),
        (cfg(1, 1, 0, 255, 1), false),
        (cfg(5, 2, 255, 1, 255), false),
        (cfg(16, 16, 128, 48, 20), false),
        (cfg(8, 8, 128, 0, 4), true),
        (cfg(8, 8, 128, 48, 0), true),
    ]
}

pub(super) fn tile_stddev_cpu(input: &Input) -> Output {
    in_place(input, &stddev_jobs(), |config, frame| {
        TileMeanStddevNormalize::new(*config)
            .apply(LumaInPlaceArgs { frame })
            .map(|_| Vec::new())
    })
}

#[cfg(feature = "gpu")]
pub(super) fn tile_stddev_gpu(device: &Device, input: &Input) -> Output {
    gpu_in_place(
        device,
        input,
        &stddev_jobs(),
        adjustments,
        |gpu, d, c, v| gpu.tile_mean_stddev_normalize(d, *c, luma_image(v), v.w, v.h),
    )
}

pub(super) fn tile_stddev_q16_cpu(input: &Input) -> Output {
    in_place(input, &stddev_jobs(), |config, frame| {
        TileMeanStddevFixedPointNormalize::new(*config)
            .apply(LumaInPlaceArgs { frame })
            .map(|_| Vec::new())
    })
}

#[cfg(feature = "gpu")]
pub(super) fn tile_stddev_q16_gpu(device: &Device, input: &Input) -> Output {
    gpu_in_place(
        device,
        input,
        &stddev_jobs(),
        adjustments,
        |gpu, d, c, v| gpu.tile_mean_stddev_fixed_point_normalize(d, *c, luma_image(v), v.w, v.h),
    )
}

/// `(radius, factor, border, refused)`: the sharpening routes. From radius 7
/// the blur is the Gaussian's exact route (u32 sums would overflow on bright
/// images); the long radii run on every small image.
fn sharpen_jobs(input: &Input, factors: [f32; 3]) -> Vec<Job<(u32, f32, BorderMode)>> {
    use BorderMode::{Clamp, Constant, Mirror, Reflect101, Repeat, Skip, Transparent};
    let [low, fixed, other] = factors;
    let mut out = vec![
        ((1, low, Clamp), false),
        ((1, fixed, Clamp), false),
        ((1, other, Clamp), false),
        ((2, fixed, Clamp), false),
        ((3, other, Clamp), false),
        ((1, low, Reflect101), false),
        ((6, low, Mirror), false),
        ((2, fixed, Repeat), false),
        ((1, fixed, Constant(9)), false),
        ((2, other, Transparent), false),
        ((0, fixed, Clamp), false),
        ((2, fixed, Skip), true),
        ((0, fixed, Skip), false),
    ];
    if input.width * input.height <= 4096 {
        out.push(((6, fixed, Clamp), false));
        out.push(((7, fixed, Clamp), false));
        out.push(((7, other, Reflect101), false));
        out.push(((8, other, Constant(250)), false));
        out.push(((11, low, Transparent), false));
        out.push(((15, fixed, Clamp), false));
        out.push(((16, other, Mirror), false));
        out.push(((31, fixed, Constant(9)), false));
        out.push(((63, low, Clamp), false));
    }
    // Past the exact Gaussian's radius: refused, as GaussianBlur is.
    out.push(((64, fixed, Clamp), true));
    out
}

fn unsharp_jobs(input: &Input) -> Vec<Job<UnsharpMaskConfig>> {
    let mut out: Vec<Job<UnsharpMaskConfig>> = sharpen_jobs(input, [0.5, 1.0, 1.3])
        .into_iter()
        .map(|((radius, amount, border), refused)| {
            (
                UnsharpMaskConfig {
                    radius,
                    amount,
                    border,
                },
                refused,
            )
        })
        .collect();
    let extra = |amount| UnsharpMaskConfig {
        radius: 1,
        amount,
        border: BorderMode::Clamp,
    };
    out.extend([
        (extra(0.75), false),
        (extra(0.0), false),
        (extra(-1.0), false),
        (extra(f32::NAN), false),
        (extra(1e30), false),
    ]);
    out
}

pub(super) fn unsharp_cpu(input: &Input) -> Output {
    in_place(input, &unsharp_jobs(input), |config, frame| {
        UnsharpMask::new(*config)
            .apply(LumaInPlaceArgs { frame })
            .map(|_| Vec::new())
    })
}

#[cfg(feature = "gpu")]
pub(super) fn unsharp_gpu(device: &Device, input: &Input) -> Output {
    gpu_in_place(
        device,
        input,
        &unsharp_jobs(input),
        |d| GpuSharpen::new(d).expect("kernel"),
        |gpu, d, c, v| gpu.unsharp_mask(d, *c, luma_image(v), v.w, v.h),
    )
}

fn high_boost_jobs(input: &Input) -> Vec<Job<HighBoostConfig>> {
    let mut out: Vec<Job<HighBoostConfig>> = sharpen_jobs(input, [1.5, 2.0, 1.2])
        .into_iter()
        .map(|((radius, boost, border), refused)| {
            (
                HighBoostConfig {
                    radius,
                    boost,
                    border,
                },
                refused,
            )
        })
        .collect();
    let extra = |boost| HighBoostConfig {
        radius: 1,
        boost,
        border: BorderMode::Clamp,
    };
    out.extend([
        (extra(1.0), false),
        (extra(9.5), false),
        (extra(0.5), true),
        (extra(f32::NAN), true),
        (extra(f32::INFINITY), true),
    ]);
    out
}

pub(super) fn high_boost_cpu(input: &Input) -> Output {
    in_place(input, &high_boost_jobs(input), |config, frame| {
        HighBoostSharpen::new(*config)
            .apply(LumaInPlaceArgs { frame })
            .map(|_| Vec::new())
    })
}

#[cfg(feature = "gpu")]
pub(super) fn high_boost_gpu(device: &Device, input: &Input) -> Output {
    gpu_in_place(
        device,
        input,
        &high_boost_jobs(input),
        |d| GpuSharpen::new(d).expect("kernel"),
        |gpu, d, c, v| gpu.high_boost(d, *c, luma_image(v), v.w, v.h),
    )
}

fn window_jobs() -> Vec<Job<(usize, u8, u8, u8)>> {
    vec![
        ((1, 128, 48, 4), false),
        ((0, 128, 48, 4), false),
        ((5, 100, 30, 1), false),
        ((40, 128, 48, 10), false),
        ((1000, 0, 255, 1), false),
        ((3, 255, 1, 255), false),
        ((2, 128, 0, 4), true),
        ((2, 128, 48, 0), true),
    ]
}

fn integral_config((radius, m, s, min): (usize, u8, u8, u8)) -> IntegralMeanStddevNormalizeConfig {
    IntegralMeanStddevNormalizeConfig {
        radius,
        target_mean: m,
        target_stddev: s,
        min_stddev: min,
    }
}

fn row_ring_config((radius, m, s, min): (usize, u8, u8, u8)) -> RowRingMeanStddevNormalizeConfig {
    RowRingMeanStddevNormalizeConfig {
        radius,
        target_mean: m,
        target_stddev: s,
        min_stddev: min,
    }
}

/// A frame past 2^32 / 255 pixels, run once (with the flat input): its u32
/// integral wraps (a small window), or a window sums past u32 (one over the
/// whole frame) and the integral is u64.
const PAST_U32: (usize, usize) = (4200, 4100);

fn past_u32_jobs(input: &Input) -> Vec<(usize, u8, u8, u8)> {
    if input.name.starts_with("flat") {
        vec![(1, 128, 48, 4), (5000, 100, 30, 1)]
    } else {
        Vec::new()
    }
}

fn past_u32_frame() -> Vec<u8> {
    let (w, h) = PAST_U32;
    (0..w * h)
        .map(|i| match (i % w * 7 + i / w * 13) % 5 {
            0 => 0,
            1 | 2 => 255,
            _ => (i % 251) as u8,
        })
        .collect()
}

fn with_bytes(out: Output, more: Vec<u8>) -> Output {
    match out {
        Output::Bytes(mut bytes) => {
            bytes.extend(more);
            Output::Bytes(bytes)
        }
        floats => floats,
    }
}

pub(super) fn integral_norm_cpu(input: &Input) -> Output {
    let out = in_place(input, &window_jobs(), |job, frame| {
        IntegralMeanStddevNormalize::new(integral_config(*job))
            .apply(LumaInPlaceArgs { frame })
            .map(|_| Vec::new())
    });
    let mut more = Vec::new();
    for job in past_u32_jobs(input) {
        let (w, h) = PAST_U32;
        let mut frame = LumaFrame::from_frame_unchecked(super::grey_frame(&past_u32_frame(), w, h));
        let result = IntegralMeanStddevNormalize::new(integral_config(job))
            .apply(LumaInPlaceArgs { frame: &mut frame });
        more.extend(outcome(result.map(|_| tight_bytes(frame.as_frame(), w, h))));
    }
    with_bytes(out, more)
}

#[cfg(feature = "gpu")]
pub(super) fn integral_norm_gpu(device: &Device, input: &Input) -> Output {
    let out = gpu_in_place(
        device,
        input,
        &window_jobs(),
        |d| GpuWindowNormalize::new(d).expect("kernel"),
        |gpu, d, job, v| {
            gpu.integral_mean_stddev_normalize(d, integral_config(*job), luma_image(v), v.w, v.h)
        },
    );
    let mut more = Vec::new();
    let mut gpu = GpuWindowNormalize::new(device).expect("kernel");
    for job in past_u32_jobs(input) {
        let (w, h) = PAST_U32;
        let luma = past_u32_frame();
        let image = eidos_daedalus::gpu::LumaImage {
            kind: Layout::Grey.kind(),
            data: &luma,
        };
        more.extend(outcome(gpu.integral_mean_stddev_normalize(
            device,
            integral_config(job),
            image,
            w,
            h,
        )));
    }
    with_bytes(out, more)
}

pub(super) fn row_ring_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for variant in variants(input) {
        for (job, refused) in cases(&variant, &window_jobs()) {
            out.extend(both_routes(|pad| {
                let src = frame_for(&variant, pad);
                let mut dst = luma_dst(variant.w, variant.h, pad);
                let result =
                    RowRingMeanStddevNormalize::new(row_ring_config(job)).apply(FrameToFrameArgs {
                        src: &src,
                        dst: &mut dst,
                    });
                assert_eq!(result.is_err(), refused, "{}: refusal", input.name);
                outcome(result.map(|_| tight_bytes(dst.as_frame(), variant.w, variant.h)))
            }));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn row_ring_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuWindowNormalize::new(device).expect("kernel");
    let mut out = Vec::new();
    for variant in variants(input) {
        for (job, _) in cases(&variant, &window_jobs()) {
            out.extend(outcome(gpu.row_ring_mean_stddev_normalize(
                device,
                row_ring_config(job),
                luma_image(&variant),
                variant.w,
                variant.h,
            )));
        }
    }
    Output::Bytes(out)
}
