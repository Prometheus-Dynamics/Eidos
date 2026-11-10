//! The `mask.threshold` cases: each eidos-mask threshold op on grey frames
//! (the reference and this build's CPU path), and its GPU path
//! (`eidos_daedalus::gpu::GpuMaskThreshold`), byte for byte.

use eidos_mask::{
    AdaptiveGaussianThreshold, AdaptiveMeanThreshold, AdaptiveThresholdConfig,
    BradleyRothThreshold, BradleyRothThresholdConfig, HysteresisThreshold,
    HysteresisThresholdConfig, IntegralNiblackThreshold, IntegralSauvolaThreshold,
    LocalThresholdConfig, MeanSauvolaCascadeThreshold, MeanSauvolaCascadeThresholdConfig,
    NiblackThreshold, OtsuThreshold, OtsuThresholdArgs, SauvolaThreshold, ThresholdArgs,
    ThresholdConfig, ThresholdLuma, ThresholdPolarity, TriangleThreshold,
};

use super::{FixtureSize, FrameFixture, Input, Output, grey_frame, grey_inputs, texture};

/// The grey inputs plus smooth two-level scenes (blobs on a background, a
/// few levels of noise), where the global levels and hysteresis have
/// structure to find.
pub(super) fn mask_inputs() -> Vec<Input> {
    let mut out = grey_inputs();
    for &(w, h) in &[(64, 1), (211, 97), (320, 240)] {
        let grey: Vec<u8> = (0..w * h)
            .map(|i| {
                let (x, y) = ((i % w) as f64, (i / w) as f64);
                // `texture` is 0..255: scaled to 0..1, the blobs are where
                // the coarse noise is over 0.55, and the fine noise moves
                // each level by up to 20.
                let t = texture(x * 0.11, y * 0.11) / 255.0;
                let base = if t > 0.55 { 190.0 } else { 60.0 };
                let fine = texture(x * 0.7, y * 0.7) / 255.0;
                (base + 40.0 * (fine - 0.5)).clamp(0.0, 255.0) as u8
            })
            .collect();
        out.push(Input::grey(format!("blobs {w}x{h}"), w, h, grey));
    }
    out
}

/// The mask `apply` writes for `input`, tight.
fn mask_of(input: &Input, apply: impl FnOnce(ThresholdArgs<'_>)) -> Vec<u8> {
    let (w, h) = (input.width, input.height);
    let src = grey_frame(&input.grey, w, h);
    let mut dst = FrameFixture::new(FixtureSize {
        width: w as u32,
        height: h as u32,
    })
    .stride_padding(2)
    .build_mask()
    .expect("mask");
    apply(ThresholdArgs {
        src: &src,
        dst: &mut dst,
    });
    let plane = dst.as_frame().planes().pop().expect("plane");
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        out.extend_from_slice(&plane.data()[y * plane.stride()..][..w]);
    }
    out
}

#[cfg(feature = "gpu")]
fn gpu_kernel(device: &eidos_daedalus::gpu::GpuDevice) -> eidos_daedalus::gpu::GpuMaskThreshold {
    eidos_daedalus::gpu::GpuMaskThreshold::new(device).expect("kernel")
}

const FIXED_LEVELS: [u8; 5] = [0, 1, 77, 128, 255];

pub(super) fn fixed_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for level in FIXED_LEVELS {
        out.extend(mask_of(input, |args| {
            ThresholdLuma::new(ThresholdConfig { level })
                .apply(args)
                .expect("threshold")
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn fixed_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let mut gpu = gpu_kernel(device);
    let mut out = Vec::new();
    for level in FIXED_LEVELS {
        out.extend(
            gpu.fixed(device, level, input.width, input.height, &input.grey)
                .expect("gpu threshold"),
        );
    }
    Output::Bytes(out)
}

/// (radius, offset, inverted): the detector's radius 3, the radius-5 and
/// radius-8 routes, and wide and edge offsets.
const MEAN_SETTINGS: [(usize, i16, bool); 7] = [
    (3, 7, false),
    (3, -5, true),
    (5, 7, false),
    (8, 0, false),
    (1, 255, false),
    (20, -255, true),
    (63, 12, false),
];

pub(super) fn adaptive_mean_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for (radius, offset, inverted) in MEAN_SETTINGS {
        let polarity = if inverted {
            ThresholdPolarity::BinaryInv
        } else {
            ThresholdPolarity::Binary
        };
        out.extend(mask_of(input, |args| {
            AdaptiveMeanThreshold::new(AdaptiveThresholdConfig { radius, offset })
                .apply_with_polarity(args, polarity)
                .expect("adaptive mean")
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn adaptive_mean_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    use eidos_daedalus::gpu::WindowThreshold;
    let mut gpu = gpu_kernel(device);
    let mut out = Vec::new();
    for (radius, offset, inverted) in MEAN_SETTINGS {
        out.extend(
            gpu.window(
                device,
                WindowThreshold::AdaptiveMean { offset, inverted },
                radius,
                input.width,
                input.height,
                &input.grey,
            )
            .expect("gpu adaptive mean"),
        );
    }
    Output::Bytes(out)
}

/// (radius, offset): the u64 radii, the first wide one and the widest.
const GAUSSIAN_SETTINGS: [(usize, i16); 6] = [(1, 0), (3, 7), (7, -9), (14, 3), (15, 5), (63, 2)];

/// The Gaussian settings an input gets: the widest only on small images
/// (it costs the CPU reference 127 x 127 multi-word products a pixel).
fn gaussian_settings(input: &Input) -> impl Iterator<Item = (usize, i16)> {
    let small = input.width * input.height <= 20_000;
    GAUSSIAN_SETTINGS
        .into_iter()
        .filter(move |&(radius, _)| radius < 63 || small)
}

pub(super) fn gaussian_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for (radius, offset) in gaussian_settings(input) {
        out.extend(mask_of(input, |args| {
            AdaptiveGaussianThreshold::new(AdaptiveThresholdConfig { radius, offset })
                .apply(args)
                .expect("gaussian")
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn gaussian_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let mut gpu = gpu_kernel(device);
    let mut out = Vec::new();
    for (radius, offset) in gaussian_settings(input) {
        out.extend(
            gpu.gaussian(
                device,
                radius,
                offset,
                input.width,
                input.height,
                &input.grey,
            )
            .expect("gpu gaussian"),
        );
    }
    Output::Bytes(out)
}

const BRADLEY_SETTINGS: [(usize, u16); 4] = [(1, 100), (7, 150), (30, 0), (255, 1000)];

pub(super) fn bradley_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for (radius, sensitivity_milli) in BRADLEY_SETTINGS {
        out.extend(mask_of(input, |args| {
            BradleyRothThreshold::new(BradleyRothThresholdConfig {
                radius,
                sensitivity_milli,
            })
            .apply(args)
            .expect("bradley-roth")
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn bradley_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    use eidos_daedalus::gpu::WindowThreshold;
    let mut gpu = gpu_kernel(device);
    let mut out = Vec::new();
    for (radius, sensitivity_milli) in BRADLEY_SETTINGS {
        out.extend(
            gpu.window(
                device,
                WindowThreshold::BradleyRoth { sensitivity_milli },
                radius,
                input.width,
                input.height,
                &input.grey,
            )
            .expect("gpu bradley-roth"),
        );
    }
    Output::Bytes(out)
}

/// (radius, k milli): the default, negative and large k, a window whose
/// sums of squares pass 2^32 (radius 150) and the widest.
const LOCAL_SETTINGS: [(usize, i16); 5] = [(7, 340), (3, -200), (1, 2000), (20, 500), (150, 340)];

/// The local-statistics op `which` (0 Sauvola, 1 Niblack, 2 integral
/// Sauvola, 3 integral Niblack) at every setting.
fn local_cpu(input: &Input, which: u8) -> Output {
    let mut out = Vec::new();
    for (radius, k_milli) in LOCAL_SETTINGS {
        let config = LocalThresholdConfig { radius, k_milli };
        out.extend(mask_of(input, |args| match which {
            0 => SauvolaThreshold::new(config).apply(args).expect("sauvola"),
            1 => NiblackThreshold::new(config).apply(args).expect("niblack"),
            2 => IntegralSauvolaThreshold::new(config)
                .apply(args)
                .expect("integral sauvola"),
            _ => IntegralNiblackThreshold::new(config)
                .apply(args)
                .expect("integral niblack"),
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn local_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input, sauvola: bool) -> Output {
    use eidos_daedalus::gpu::WindowThreshold;
    let mut gpu = gpu_kernel(device);
    let mut out = Vec::new();
    for (radius, k_milli) in LOCAL_SETTINGS {
        let rule = if sauvola {
            WindowThreshold::Sauvola { k_milli }
        } else {
            WindowThreshold::Niblack { k_milli }
        };
        out.extend(
            gpu.window(device, rule, radius, input.width, input.height, &input.grey)
                .expect("gpu local statistics"),
        );
    }
    Output::Bytes(out)
}

pub(super) fn sauvola_cpu(input: &Input) -> Output {
    local_cpu(input, 0)
}

pub(super) fn niblack_cpu(input: &Input) -> Output {
    local_cpu(input, 1)
}

pub(super) fn integral_sauvola_cpu(input: &Input) -> Output {
    local_cpu(input, 2)
}

pub(super) fn integral_niblack_cpu(input: &Input) -> Output {
    local_cpu(input, 3)
}

#[cfg(feature = "gpu")]
pub(super) fn sauvola_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    local_gpu(device, input, true)
}

#[cfg(feature = "gpu")]
pub(super) fn niblack_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    local_gpu(device, input, false)
}

const CASCADE_SETTINGS: [MeanSauvolaCascadeThresholdConfig; 4] = [
    MeanSauvolaCascadeThresholdConfig {
        radius: 7,
        mean_offset: 7,
        sauvola_k_milli: 340,
        confidence_margin: 8,
    },
    MeanSauvolaCascadeThresholdConfig {
        radius: 3,
        mean_offset: -20,
        sauvola_k_milli: -150,
        confidence_margin: 0,
    },
    MeanSauvolaCascadeThresholdConfig {
        radius: 12,
        mean_offset: 0,
        sauvola_k_milli: 900,
        confidence_margin: 255,
    },
    MeanSauvolaCascadeThresholdConfig {
        radius: 1,
        mean_offset: 255,
        sauvola_k_milli: 340,
        confidence_margin: 30,
    },
];

pub(super) fn cascade_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for config in CASCADE_SETTINGS {
        out.extend(mask_of(input, |args| {
            MeanSauvolaCascadeThreshold::new(config)
                .apply(args)
                .expect("cascade")
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn cascade_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    use eidos_daedalus::gpu::WindowThreshold;
    let mut gpu = gpu_kernel(device);
    let mut out = Vec::new();
    for config in CASCADE_SETTINGS {
        out.extend(
            gpu.window(
                device,
                WindowThreshold::MeanSauvolaCascade {
                    mean_offset: config.mean_offset,
                    sauvola_k_milli: config.sauvola_k_milli,
                    confidence_margin: config.confidence_margin,
                },
                config.radius,
                input.width,
                input.height,
                &input.grey,
            )
            .expect("gpu cascade"),
        );
    }
    Output::Bytes(out)
}

/// The level, then the mask.
fn global_cpu(input: &Input, otsu: bool) -> Output {
    let (w, h) = (input.width, input.height);
    let src = grey_frame(&input.grey, w, h);
    let mut dst = FrameFixture::new(FixtureSize {
        width: w as u32,
        height: h as u32,
    })
    .build_mask()
    .expect("mask");
    let args = OtsuThresholdArgs {
        src: &src,
        dst: &mut dst,
    };
    let level = if otsu {
        OtsuThreshold::new().apply(args).expect("otsu")
    } else {
        TriangleThreshold::new().apply(args).expect("triangle")
    };
    let plane = dst.as_frame().planes().pop().expect("plane");
    let mut out = vec![level];
    for y in 0..h {
        out.extend_from_slice(&plane.data()[y * plane.stride()..][..w]);
    }
    Output::Bytes(out)
}

pub(super) fn otsu_cpu(input: &Input) -> Output {
    global_cpu(input, true)
}

pub(super) fn triangle_cpu(input: &Input) -> Output {
    global_cpu(input, false)
}

#[cfg(feature = "gpu")]
fn global_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input, otsu: bool) -> Output {
    use eidos_daedalus::gpu::GlobalLevel;
    let level = if otsu {
        GlobalLevel::Otsu
    } else {
        GlobalLevel::Triangle
    };
    let (level, mask) = gpu_kernel(device)
        .global(device, level, input.width, input.height, &input.grey)
        .expect("gpu global level");
    let mut out = vec![level];
    out.extend(mask);
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn otsu_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    global_gpu(device, input, true)
}

#[cfg(feature = "gpu")]
pub(super) fn triangle_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    global_gpu(device, input, false)
}

const HYSTERESIS_LEVELS: [(u8, u8); 4] = [(64, 128), (200, 90), (0, 255), (120, 120)];

pub(super) fn hysteresis_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for (low, high) in HYSTERESIS_LEVELS {
        out.extend(mask_of(input, |args| {
            HysteresisThreshold::new(HysteresisThresholdConfig { low, high })
                .apply(args)
                .expect("hysteresis")
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn hysteresis_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let mut gpu = gpu_kernel(device);
    let mut out = Vec::new();
    for (low, high) in HYSTERESIS_LEVELS {
        out.extend(
            gpu.hysteresis(device, low, high, input.width, input.height, &input.grey)
                .expect("gpu hysteresis"),
        );
    }
    Output::Bytes(out)
}

/// Pairs of f64 bits for the soft-f64 check: integers and their ratios as
/// the kernels make them, values around rounding ties, and scattered bit
/// patterns of normal numbers.
pub(super) fn wide_inputs() -> Vec<Input> {
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut lhs = Vec::new();
    let mut rhs = Vec::new();
    let mut push = |a: f64, b: f64| {
        lhs.push(a.to_bits());
        rhs.push(b.to_bits());
    };
    for (a, b) in [
        (0.0, 0.0),
        (-0.0, -0.0),
        (1.0, 3.0),
        (2.0, -2.0),
        (255.0, 1.0e-3),
        (f64::EPSILON, 1.0),
        (9007199254740993.0, 1.0),
        (1.5, 0.75),
    ] {
        push(a, b);
    }
    for _ in 0..4000 {
        let r = next();
        match r % 4 {
            0 => {
                let a = (next() % 2_000_000_000) as f64;
                let b = (next() % 70_000 + 1) as f64;
                push(a / b, if r & 4 == 0 { b } else { -a });
            }
            1 => push((next() >> 11) as f64, ((next() >> 30) | 1) as f64),
            2 => {
                // Exponents within 2^-60 .. 2^60.
                let bits =
                    |v: u64| (v & 0x800f_ffff_ffff_ffff) | ((1023 - 60 + (v >> 52) % 121) << 52);
                push(f64::from_bits(bits(next())), f64::from_bits(bits(next())));
            }
            _ => {
                let a = (next() % 1000) as f64 + 0.5;
                push(a, a + (next() % 3) as f64);
            }
        }
    }
    let as_bytes = |v: &[u64]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
    let mut input = Input::grey(String::from("f64 pairs"), 0, 0, Vec::new());
    input.others = vec![as_bytes(&lhs), as_bytes(&rhs)];
    vec![input]
}

fn wide_pairs(input: &Input) -> (Vec<u64>, Vec<u64>) {
    let words = |b: &[u8]| {
        b.as_chunks::<8>()
            .0
            .iter()
            .map(|c| u64::from_le_bytes(*c))
            .collect()
    };
    (words(&input.others[0]), words(&input.others[1]))
}

pub(super) fn wide_cpu(input: &Input) -> Output {
    let (lhs, rhs) = wide_pairs(input);
    let mut out = Vec::new();
    for (&a, &b) in lhs.iter().zip(&rhs) {
        let (x, y) = (f64::from_bits(a), f64::from_bits(b));
        // Subnormal results flush to zero; a NaN's sign is the CPU's own
        // choice, so NaNs compare in canonical form.
        let flush = |v: f64| match v {
            v if v.is_subnormal() => 0.0f64.copysign(v),
            v if v.is_nan() => f64::NAN,
            v => v,
        };
        for v in [
            flush(x + y).to_bits(),
            flush(x - y).to_bits(),
            flush(x * y).to_bits(),
            flush(x / y).to_bits(),
            x.abs().sqrt().to_bits(),
            u64::from(x < y),
            (a as f64).to_bits(),
            u64::from((a as f32).to_bits()),
            u64::from(((a as u32) as f32).to_bits()),
        ] {
            out.extend(v.to_le_bytes());
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn wide_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let (lhs, rhs) = wide_pairs(input);
    let out = eidos_daedalus::gpu::GpuWideCheck::new(device)
        .expect("kernel")
        .run(device, &lhs, &rhs)
        .expect("wide check");
    Output::Bytes(out.iter().flat_map(|v| v.to_le_bytes()).collect())
}

// ---------------------------------------------------------------- mask.ops

use eidos_core::MaskFrame;
use eidos_frame::FrameRoi;
use eidos_mask::{
    Connectivity, GrayscaleArithmetic, GrayscaleArithmeticArgs, GrayscaleArithmeticConfig,
    GrayscaleArithmeticOp, HitOrMiss, HitOrMissArgs, HitOrMissKernel, HitOrMissValue, MaskCombine,
    MaskCombineArgs, MaskCombineOp, MaskCopy, MaskCopyArgs, MaskFill, MaskFillArgs,
    MorphologicalReconstruction, MorphologicalReconstructionArgs, Morphology, MorphologyArgs,
    MorphologyKernel, MorphologyKernelConfig, MorphologyOp,
};

/// A mask frame (padded stride) holding `bytes`.
pub(super) fn mask_frame(bytes: &[u8], width: usize, height: usize) -> MaskFrame {
    let mut frame = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .stride_padding(3)
    .build_mask()
    .expect("mask");
    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[..width].copy_from_slice(&bytes[y * width..(y + 1) * width]);
        });
    frame
}

pub(super) fn mask_bytes(frame: &MaskFrame, width: usize, height: usize) -> Vec<u8> {
    let plane = frame.as_frame().planes().pop().expect("plane");
    let mut out = Vec::with_capacity(width * height);
    for y in 0..height {
        out.extend_from_slice(&plane.data()[y * plane.stride()..][..width]);
    }
    out
}

/// Two masks of an input: a binary one (luma at least 128), and one whose
/// on pixels keep assorted nonzero values (luma a multiple of 3).
pub(super) fn masks(input: &Input) -> (Vec<u8>, Vec<u8>) {
    let binary = input
        .grey
        .iter()
        .map(|&v| if v >= 128 { 255 } else { 0 })
        .collect();
    let valued = input
        .grey
        .iter()
        .map(|&v| if v % 3 == 0 { v | 1 } else { 0 })
        .collect();
    (binary, valued)
}

const COMBINE_OPS: [MaskCombineOp; 5] = [
    MaskCombineOp::And,
    MaskCombineOp::Or,
    MaskCombineOp::Xor,
    MaskCombineOp::Subtract,
    MaskCombineOp::Replace,
];

pub(super) fn combine_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let (a, b) = masks(input);
    let (lhs, rhs) = (mask_frame(&a, w, h), mask_frame(&b, w, h));
    let mut out = Vec::new();
    for op in COMBINE_OPS {
        for (l, r) in [(&lhs, &rhs), (&rhs, &lhs)] {
            let mut dst = mask_frame(&vec![0; w * h], w, h);
            MaskCombine::new(op)
                .apply(MaskCombineArgs {
                    lhs: l,
                    rhs: r,
                    dst: &mut dst,
                })
                .expect("combine");
            out.extend(mask_bytes(&dst, w, h));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn combine_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let (a, b) = masks(input);
    let mut gpu = eidos_daedalus::gpu::GpuMaskOps::new(device).expect("kernel");
    let mut out = Vec::new();
    for op in COMBINE_OPS {
        for (l, r) in [(&a, &b), (&b, &a)] {
            out.extend(gpu.combine(device, op, w, h, l, r).expect("gpu combine"));
        }
    }
    Output::Bytes(out)
}

/// Regions: everything, an inner block, the last column, nothing.
fn regions(w: usize, h: usize) -> Vec<Option<(usize, usize, usize, usize)>> {
    vec![
        None,
        Some((w / 4, h / 3, w.div_ceil(2), h.div_ceil(2))),
        Some((w - 1, 0, 1, h)),
        Some((0, 0, 0, 0)),
    ]
}

fn roi((x, y, width, height): (usize, usize, usize, usize)) -> FrameRoi {
    FrameRoi {
        x: x as u32,
        y: y as u32,
        width: width as u32,
        height: height as u32,
    }
}

pub(super) fn fill_copy_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let (a, b) = masks(input);
    let mut out = Vec::new();
    for (k, region) in regions(w, h).into_iter().enumerate() {
        let mut mask = mask_frame(&a, w, h);
        let filled = MaskFill::new().apply(MaskFillArgs {
            mask: &mut mask,
            value: [0u8, 255, 7, 1][k],
            roi: region.map(roi),
        });
        out.push(u8::from(filled.is_ok()));
        out.extend(mask_bytes(&mask, w, h));
        let src = mask_frame(&b, w, h);
        let mut dst = mask_frame(&a, w, h);
        let copied = MaskCopy::new().apply(MaskCopyArgs {
            src: &src,
            dst: &mut dst,
            roi: region.map(roi),
        });
        out.push(u8::from(copied.is_ok()));
        out.extend(mask_bytes(&dst, w, h));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn fill_copy_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let (a, b) = masks(input);
    let mut gpu = eidos_daedalus::gpu::GpuMaskOps::new(device).expect("kernel");
    let mut out = Vec::new();
    for (k, region) in regions(w, h).into_iter().enumerate() {
        // An empty region is an error on the CPU, and the mask is untouched.
        let empty = region.is_some_and(|(_, _, rw, rh)| rw == 0 || rh == 0);
        out.push(u8::from(!empty));
        if empty {
            out.extend(&a);
        } else {
            out.extend(
                gpu.fill(device, [0u8, 255, 7, 1][k], region, w, h, &a)
                    .expect("fill"),
            );
        }
        out.push(u8::from(!empty));
        if empty {
            out.extend(&a);
        } else {
            out.extend(gpu.copy(device, region, w, h, &b, &a).expect("copy"));
        }
    }
    Output::Bytes(out)
}

const ARITHMETIC_OPS: [GrayscaleArithmeticOp; 5] = [
    GrayscaleArithmeticOp::AbsDiff,
    GrayscaleArithmeticOp::SaturatingAdd,
    GrayscaleArithmeticOp::SaturatingSubtract,
    GrayscaleArithmeticOp::Min,
    GrayscaleArithmeticOp::Max,
];

/// The input and a second luma: the input reversed and shifted.
fn second_luma(input: &Input) -> Vec<u8> {
    input
        .grey
        .iter()
        .rev()
        .enumerate()
        .map(|(i, &v)| v.wrapping_add((i * 7) as u8))
        .collect()
}

pub(super) fn arithmetic_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let other = second_luma(input);
    let (lhs, rhs) = (grey_frame(&input.grey, w, h), grey_frame(&other, w, h));
    let mut out = Vec::new();
    for op in ARITHMETIC_OPS {
        for threshold in [None, Some(0), Some(30), Some(255)] {
            let mut dst = mask_frame(&vec![0; w * h], w, h);
            GrayscaleArithmetic::new(GrayscaleArithmeticConfig { op, threshold })
                .apply(GrayscaleArithmeticArgs {
                    lhs: &lhs,
                    rhs: &rhs,
                    dst: &mut dst,
                })
                .expect("arithmetic");
            out.extend(mask_bytes(&dst, w, h));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn arithmetic_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let other = second_luma(input);
    let mut gpu = eidos_daedalus::gpu::GpuMaskOps::new(device).expect("kernel");
    let mut out = Vec::new();
    for op in ARITHMETIC_OPS {
        for threshold in [None, Some(0), Some(30), Some(255)] {
            out.extend(
                gpu.arithmetic(device, op, threshold, w, h, &input.grey, &other)
                    .expect("gpu arithmetic"),
            );
        }
    }
    Output::Bytes(out)
}

const MORPHOLOGY_OPS: [MorphologyOp; 7] = [
    MorphologyOp::Erode,
    MorphologyOp::Dilate,
    MorphologyOp::Open,
    MorphologyOp::Close,
    MorphologyOp::Gradient,
    MorphologyOp::TopHat,
    MorphologyOp::BlackHat,
];

fn morphology_kernels() -> Vec<MorphologyKernel> {
    vec![
        MorphologyKernel::rect(0),
        MorphologyKernel::rect(1),
        MorphologyKernel::rect(2),
        MorphologyKernel::rect(6),
        MorphologyKernel::cross(2),
        MorphologyKernel::ellipse(3),
        MorphologyKernel::Binary {
            width: 3,
            height: 2,
            anchor_x: 0,
            anchor_y: 1,
            values: vec![1, 0, 1, 0, 1, 1],
        },
    ]
}

pub(super) fn morphology_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let (a, b) = masks(input);
    let mut out = Vec::new();
    for source in [&a, &b] {
        let src = mask_frame(source, w, h);
        for kernel in morphology_kernels() {
            for op in MORPHOLOGY_OPS {
                let mut dst = mask_frame(&vec![0; w * h], w, h);
                let args = MorphologyArgs {
                    src: &src,
                    dst: &mut dst,
                };
                // The rectangle through `apply` (its own routes), the others
                // through `apply_kernel`.
                match kernel {
                    MorphologyKernel::Rect { radius } => {
                        Morphology::new(eidos_mask::MorphologyConfig { op, radius })
                            .apply(args)
                            .expect("morphology")
                    }
                    _ => Morphology::new(eidos_mask::MorphologyConfig { op, radius: 1 })
                        .apply_kernel(
                            args,
                            &MorphologyKernelConfig {
                                op,
                                kernel: kernel.clone(),
                            },
                        )
                        .expect("morphology kernel"),
                }
                out.extend(mask_bytes(&dst, w, h));
            }
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn morphology_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let (a, b) = masks(input);
    let mut gpu = eidos_daedalus::gpu::GpuMaskOps::new(device).expect("kernel");
    let mut out = Vec::new();
    for source in [&a, &b] {
        for kernel in morphology_kernels() {
            for op in MORPHOLOGY_OPS {
                out.extend(
                    gpu.morphology(device, op, &kernel, w, h, source)
                        .expect("gpu morphology"),
                );
            }
        }
    }
    Output::Bytes(out)
}

fn hit_or_miss_kernels() -> Vec<HitOrMissKernel> {
    use HitOrMissValue::{Any, Background as B, Foreground as F};
    vec![
        // A top-left corner.
        HitOrMissKernel::new(3, 3, 1, 1, vec![B, B, Any, B, F, F, Any, F, Any]),
        // An isolated pixel.
        HitOrMissKernel::new(3, 3, 1, 1, vec![B, B, B, B, F, B, B, B, B]),
        // A horizontal run end, off-centre anchor.
        HitOrMissKernel::new(4, 1, 3, 0, vec![F, F, F, B]),
        HitOrMissKernel::new(1, 1, 0, 0, vec![F]),
    ]
}

pub(super) fn hit_or_miss_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let (a, b) = masks(input);
    let mut out = Vec::new();
    for source in [&a, &b] {
        let src = mask_frame(source, w, h);
        for kernel in hit_or_miss_kernels() {
            let mut dst = mask_frame(&vec![0; w * h], w, h);
            HitOrMiss::new(kernel)
                .apply(HitOrMissArgs {
                    src: &src,
                    dst: &mut dst,
                })
                .expect("hit-or-miss");
            out.extend(mask_bytes(&dst, w, h));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn hit_or_miss_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let (a, b) = masks(input);
    let mut gpu = eidos_daedalus::gpu::GpuMaskOps::new(device).expect("kernel");
    let mut out = Vec::new();
    for source in [&a, &b] {
        for kernel in hit_or_miss_kernels() {
            out.extend(
                gpu.hit_or_miss(device, &kernel, w, h, source)
                    .expect("gpu hit-or-miss"),
            );
        }
    }
    Output::Bytes(out)
}

/// (marker, mask) pairs: sparse seeds in the binary mask, the valued mask
/// as its own marker (equal: copied as is), and seeds outside the mask.
fn reconstruction_pairs(input: &Input) -> Vec<(Vec<u8>, Vec<u8>)> {
    let (a, b) = masks(input);
    let seeds: Vec<u8> = a
        .iter()
        .enumerate()
        .map(|(i, &v)| if i % 97 == 0 { v } else { 0 })
        .collect();
    let outside: Vec<u8> = (0..a.len())
        .map(|i| if i % 31 == 0 { 9 } else { 0 })
        .collect();
    vec![(seeds, a.clone()), (b.clone(), b), (outside, a)]
}

pub(super) fn reconstruct_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut out = Vec::new();
    for (marker, mask) in reconstruction_pairs(input) {
        for connectivity in [Connectivity::Four, Connectivity::Eight] {
            let mut dst = mask_frame(&vec![0; w * h], w, h);
            MorphologicalReconstruction::new(connectivity)
                .apply(MorphologicalReconstructionArgs {
                    marker: &mask_frame(&marker, w, h),
                    mask: &mask_frame(&mask, w, h),
                    dst: &mut dst,
                })
                .expect("reconstruction");
            out.extend(mask_bytes(&dst, w, h));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn reconstruct_gpu(device: &eidos_daedalus::gpu::GpuDevice, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut gpu = eidos_daedalus::gpu::GpuMaskOps::new(device).expect("kernel");
    let mut out = Vec::new();
    for (marker, mask) in reconstruction_pairs(input) {
        for connectivity in [Connectivity::Four, Connectivity::Eight] {
            out.extend(
                gpu.reconstruct(device, connectivity, w, h, &marker, &mask)
                    .expect("gpu reconstruction"),
            );
        }
    }
    Output::Bytes(out)
}
