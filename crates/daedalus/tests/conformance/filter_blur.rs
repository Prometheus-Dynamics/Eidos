//! The `filter.blur` cases: each eidos-filter window filter on frames of
//! every luma layout (the reference and this build's CPU path, tight and
//! strided), and its GPU path, byte for byte. Each op's parameter list
//! covers every CPU route: the fixed radii on Clamp, the sliding-histogram
//! and direct general radii, every other border, the radius-0 and
//! threshold-0 identities, and the parameters both paths must refuse
//! (a read outside the image under `Skip`), which compare as the
//! [`REFUSED`](super::filter_ops) marker, so nothing is skipped.
//!
//! The Gaussian runs each width of its sums on every image, bright ones
//! included: u32 through radius 6, u64 through 14 and 320 bits to the
//! documented 63 (the largest on the small images only), and a radius above
//! it, which both paths refuse.

use eidos_filter::{
    BilateralConfig, BilateralFilter, BilateralSpatialSupport, BlurConfig, BorderMode, BoxBlur,
    FastGuidedFilter, FastGuidedFilterConfig, FrameToFrameArgs, GaussianBlur, LocalFilter,
    LocalFilterConfig, LocalFilterMode, MedianBlur, SpeckleDenoise, SpeckleDenoiseConfig,
};

use super::filter_ops::{self, Variant, cases, frame_for, luma_dst, outcome, variants};
use super::motion::{both_routes, tight_bytes, xorshift};
use super::{Input, Output};

#[cfg(feature = "gpu")]
use super::filter_ops::luma_image;
#[cfg(feature = "gpu")]
use eidos_daedalus::gpu::{GpuBlur, GpuFastGuided};

#[cfg(feature = "gpu")]
type Device = eidos_daedalus::gpu::GpuDevice;

/// The filter inputs, plus dim, black, flat and saturated frames: the
/// guided filter's zero-variance windows and the Gaussian's largest sums.
pub(super) fn blur_inputs() -> Vec<Input> {
    let mut out = filter_ops::filter_inputs();
    let mut seed = 0x8c14_3e05_77a1_f09du64;
    for &(w, h) in &[(17, 9), (64, 1), (1, 5), (31, 22)] {
        let grey = (0..w * h)
            .map(|_| ((xorshift(&mut seed) >> 16) & 15) as u8)
            .collect();
        out.push(Input::grey(format!("dim {w}x{h}"), w, h, grey));
    }
    for &(w, h) in &[(5, 4), (40, 3)] {
        out.push(Input::grey(format!("black {w}x{h}"), w, h, vec![0; w * h]));
    }
    out.push(Input::grey("flat 13x13".into(), 13, 13, vec![200; 13 * 13]));
    out.push(Input::grey("white 11x9".into(), 11, 9, vec![255; 11 * 9]));
    out
}

fn config(radius: u32, border: BorderMode) -> BlurConfig {
    BlurConfig { radius, border }
}

/// The routes shared by the separable blurs and the median. Layouts run the
/// first two parameters.
fn window_configs() -> Vec<BlurConfig> {
    use BorderMode::{Clamp, Constant, Mirror, Reflect101, Repeat, Skip, Transparent};
    vec![
        config(1, Clamp),
        config(2, Clamp),
        config(3, Clamp),
        config(4, Clamp),
        config(9, Clamp),
        config(1, Reflect101),
        config(4, Reflect101),
        config(2, Mirror),
        config(3, Repeat),
        config(1, Constant(9)),
        config(2, Constant(200)),
        config(2, Transparent),
        config(0, Clamp),
        config(2, Skip),
        config(0, Skip),
    ]
}

fn gaussian_configs(input: &Input) -> Vec<BlurConfig> {
    use BorderMode::{Clamp, Constant, Reflect101, Skip, Transparent};
    let mut out = window_configs();
    out.extend([
        config(5, Clamp),
        config(6, Clamp),
        config(7, Clamp),
        config(7, Reflect101),
        config(8, Clamp),
        config(14, Clamp),
        config(15, Clamp),
        config(16, Constant(255)),
        config(17, Transparent),
        config(31, Clamp),
        config(9, Skip),
        config(64, Clamp),
    ]);
    // The window of radius 63 is 127 taps a side: the small images only.
    if input.grey.len() <= 1024 {
        out.push(config(63, Clamp));
        out.push(config(63, Constant(200)));
    }
    out
}

fn cpu_run(
    variant: &Variant,
    apply: impl Fn(FrameToFrameArgs<'_>) -> Result<(), eidos_core::EidosError>,
) -> Vec<u8> {
    both_routes(|pad| {
        let src = frame_for(variant, pad);
        let mut dst = luma_dst(variant.w, variant.h, pad);
        let result = apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        });
        outcome(result.map(|_| tight_bytes(dst.as_frame(), variant.w, variant.h)))
    })
}

pub(super) fn box_blur_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &window_configs()) {
            out.extend(cpu_run(&variant, |args| BoxBlur::new(config).apply(args)));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn box_blur_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuBlur::new(device).expect("kernel");
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &window_configs()) {
            out.extend(outcome(gpu.box_blur(
                device,
                config,
                luma_image(&variant),
                variant.w,
                variant.h,
            )));
        }
    }
    Output::Bytes(out)
}

pub(super) fn gaussian_blur_cpu(input: &Input) -> Output {
    let params = gaussian_configs(input);
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &params) {
            out.extend(cpu_run(&variant, |args| {
                GaussianBlur::new(config).apply(args)
            }));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn gaussian_blur_gpu(device: &Device, input: &Input) -> Output {
    let params = gaussian_configs(input);
    let mut gpu = GpuBlur::new(device).expect("kernel");
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &params) {
            out.extend(outcome(gpu.gaussian_blur(
                device,
                config,
                luma_image(&variant),
                variant.w,
                variant.h,
            )));
        }
    }
    Output::Bytes(out)
}

pub(super) fn median_blur_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &window_configs()) {
            out.extend(cpu_run(&variant, |args| {
                MedianBlur::new(config).apply(args)
            }));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn median_blur_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuBlur::new(device).expect("kernel");
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &window_configs()) {
            out.extend(outcome(gpu.median_blur(
                device,
                config,
                luma_image(&variant),
                variant.w,
                variant.h,
            )));
        }
    }
    Output::Bytes(out)
}

fn speckle_configs() -> Vec<SpeckleDenoiseConfig> {
    use BorderMode::{Clamp, Constant, Mirror, Reflect101, Repeat, Skip, Transparent};
    let cfg = |radius, threshold, border| SpeckleDenoiseConfig {
        radius,
        threshold,
        border,
    };
    vec![
        cfg(1, 24, Clamp),
        cfg(2, 24, Clamp),
        cfg(1, 1, Clamp),
        cfg(1, 255, Clamp),
        cfg(1, 0, Clamp),
        cfg(0, 24, Clamp),
        cfg(3, 10, Reflect101),
        cfg(1, 24, Reflect101),
        cfg(2, 30, Mirror),
        cfg(1, 5, Repeat),
        cfg(2, 7, Constant(9)),
        cfg(1, 24, Transparent),
        cfg(1, 24, Skip),
        cfg(0, 24, Skip),
        cfg(1, 0, Skip),
    ]
}

pub(super) fn speckle_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &speckle_configs()) {
            out.extend(cpu_run(&variant, |args| {
                SpeckleDenoise::new(config).apply(args)
            }));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn speckle_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuBlur::new(device).expect("kernel");
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &speckle_configs()) {
            out.extend(outcome(gpu.denoise_speckles(
                device,
                config,
                luma_image(&variant),
                variant.w,
                variant.h,
            )));
        }
    }
    Output::Bytes(out)
}

fn bilateral_configs() -> Vec<BilateralConfig> {
    use BilateralSpatialSupport::{Disc, Square};
    use BorderMode::{Clamp, Constant, Mirror, Reflect101, Repeat, Skip, Transparent};
    let cfg = |radius, spatial_sigma, range_sigma, border, spatial_support| BilateralConfig {
        radius,
        spatial_sigma,
        range_sigma,
        border,
        spatial_support,
    };
    vec![
        // The fixed-point route: the common disc table and each support.
        cfg(1, 1.5, 16.0, Clamp, Disc),
        cfg(1, 1.5, 16.0, Clamp, Square),
        cfg(1, 3.0, 25.0, Clamp, Disc),
        cfg(1, 0.8, 7.3, Clamp, Square),
        // The float route.
        cfg(2, 3.0, 25.0, Reflect101, Disc),
        cfg(2, 1.1, 40.0, Clamp, Square),
        cfg(3, 2.0, 30.0, Clamp, Disc),
        cfg(5, 7.0, 50.0, Clamp, Disc),
        cfg(1, 1.5, 16.0, Reflect101, Disc),
        cfg(1, 0.4, 0.9, Mirror, Square),
        cfg(2, 2.0, 10.0, Repeat, Disc),
        cfg(1, 1.0, 20.0, Constant(9), Square),
        cfg(2, 1.0, 20.0, Transparent, Disc),
        cfg(2, 0.05, 0.02, Clamp, Disc),
        cfg(0, 1.0, 1.0, Clamp, Disc),
        cfg(1, 1.0, 1.0, Skip, Disc),
        cfg(0, 1.0, 1.0, Skip, Disc),
        // Refused by both.
        cfg(1, 0.0, 1.0, Clamp, Disc),
        cfg(1, 1.0, f32::NAN, Clamp, Disc),
    ]
}

pub(super) fn bilateral_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &bilateral_configs()) {
            out.extend(cpu_run(&variant, |args| {
                BilateralFilter::new(config).apply(args)
            }));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn bilateral_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuBlur::new(device).expect("kernel");
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &bilateral_configs()) {
            out.extend(outcome(gpu.bilateral(
                device,
                config,
                luma_image(&variant),
                variant.w,
                variant.h,
            )));
        }
    }
    Output::Bytes(out)
}

fn guided_configs() -> Vec<FastGuidedFilterConfig> {
    use BorderMode::{Clamp, Reflect101};
    let cfg = |radius, epsilon, subsampling, border| FastGuidedFilterConfig {
        radius,
        epsilon,
        subsampling,
        border,
    };
    vec![
        cfg(4, 100.0, 1, Clamp),
        cfg(1, 100.0, 1, Clamp),
        cfg(2, 0.0, 1, Clamp),
        cfg(6, 1e-30, 1, Clamp),
        cfg(9, 65025.0, 1, Clamp),
        cfg(4, 1.0, 2, Clamp),
        cfg(1, 0.0, 2, Clamp),
        cfg(6, 65025.0, 3, Clamp),
        cfg(5, 0.25, 8, Clamp),
        cfg(0, 10.0, 1, Clamp),
        cfg(0, 0.0, 1, Clamp),
        cfg(0, 10.0, 0, Clamp),
        // Refused by both.
        cfg(4, 100.0, 1, Reflect101),
        cfg(4, -1.0, 1, Clamp),
        cfg(4, f32::INFINITY, 1, Clamp),
    ]
}

pub(super) fn fast_guided_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &guided_configs()) {
            out.extend(cpu_run(&variant, |args| {
                FastGuidedFilter::new(config).apply(args)
            }));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn fast_guided_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuFastGuided::new(device).expect("kernel");
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &guided_configs()) {
            out.extend(outcome(gpu.apply(
                device,
                config,
                luma_image(&variant),
                variant.w,
                variant.h,
            )));
        }
    }
    Output::Bytes(out)
}

fn local_configs() -> Vec<LocalFilterConfig> {
    use BorderMode::{Clamp, Constant, Mirror, Reflect101, Repeat, Skip, Transparent};
    use LocalFilterMode::{Max, Mean, Median, Min, Range, Rank};
    let cfg = |radius, mode, border| LocalFilterConfig {
        radius,
        mode,
        border,
    };
    vec![
        cfg(1, Median, Clamp),
        cfg(2, Range, Clamp),
        cfg(1, Min, Clamp),
        cfg(2, Min, Clamp),
        cfg(2, Max, Clamp),
        cfg(3, Range, Clamp),
        cfg(4, Max, Clamp),
        cfg(3, Min, Clamp),
        cfg(1, Mean, Clamp),
        cfg(3, Mean, Clamp),
        cfg(1, Range, Clamp),
        cfg(2, Median, Clamp),
        cfg(2, Rank { rank: 37 }, Clamp),
        cfg(1, Rank { rank: 100 }, Clamp),
        cfg(3, Rank { rank: 0 }, Clamp),
        cfg(2, Median, Reflect101),
        cfg(2, Range, Mirror),
        cfg(1, Rank { rank: 66 }, Repeat),
        cfg(2, Mean, Constant(9)),
        cfg(1, Min, Transparent),
        cfg(2, Range, Reflect101),
        cfg(0, Range, Clamp),
        cfg(0, Median, Clamp),
        cfg(1, Max, Skip),
        cfg(0, Range, Skip),
        // A rank is a percentile: past 100 both paths refuse.
        cfg(1, Rank { rank: 107 }, Clamp),
        cfg(2, Rank { rank: 101 }, Reflect101),
        cfg(0, Rank { rank: 255 }, Clamp),
    ]
}

pub(super) fn local_filter_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &local_configs()) {
            out.extend(cpu_run(&variant, |args| {
                LocalFilter::new(config).apply(args)
            }));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn local_filter_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = GpuBlur::new(device).expect("kernel");
    let mut out = Vec::new();
    for variant in variants(input) {
        for config in cases(&variant, &local_configs()) {
            out.extend(outcome(gpu.local_filter(
                device,
                config,
                luma_image(&variant),
                variant.w,
                variant.h,
            )));
        }
    }
    Output::Bytes(out)
}
