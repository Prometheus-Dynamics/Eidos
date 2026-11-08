//! The `mask.filters` cases: each eidos-mask filter on masks made from the
//! mask inputs (the reference and this build's CPU path), and its GPU path
//! (`eidos_daedalus::gpu::GpuMaskFilters`), byte for byte.

use eidos_mask::{
    BorderClear, DistanceMetric, DistanceTransform, DistanceTransformArgs, FloodFillOutputArgs,
    FloodFillOutputMode, GradientGate, GradientGateArgs, GradientGateConfig, HoleFill,
    LumaFloodFillArgs, LumaFloodFillConfig, MajorityFilter, MaskDownscale, MaskDownscaleArgs,
    MaskDownscaleConfig, MaskInPlaceArgs, MaskSparseApply, MaskSparseApplyArgs, MorphologyArgs,
    NeighborhoodConfig, SeededFloodFill, SeededFloodFillArgs, SeededFloodFillConfig, Skeletonize,
    SkeletonizeAlgorithm, SkeletonizeConfig, SparsePruner, ToleranceLumaFloodFill, WatershedPrep,
    WatershedPrepConfig,
};

use eidos_core::MaskFrame;

use super::mask::{mask_bytes, mask_frame, masks};
use super::{Input, Output, grey_frame};

#[cfg(feature = "gpu")]
type Device = eidos_daedalus::gpu::GpuDevice;

#[cfg(feature = "gpu")]
fn kernel(device: &Device) -> eidos_daedalus::gpu::GpuMaskFilters {
    eidos_daedalus::gpu::GpuMaskFilters::new(device).expect("kernel")
}

/// The masks a filter runs on: the binary and valued masks of the input,
/// one with every pixel on, and the binary mask's complement.
fn sources(input: &Input) -> Vec<Vec<u8>> {
    let (a, b) = masks(input);
    let full = vec![255; a.len()];
    let complement = a.iter().map(|&v| 255 - v).collect();
    vec![a, b, full, complement]
}

/// `apply` on a copy of `mask` in place.
fn in_place(mask: &[u8], w: usize, h: usize, apply: impl FnOnce(MaskInPlaceArgs<'_>)) -> Vec<u8> {
    let mut frame = mask_frame(mask, w, h);
    apply(MaskInPlaceArgs { mask: &mut frame });
    mask_bytes(&frame, w, h)
}

/// `apply` from `mask` into a fresh mask.
fn into_new(
    mask: &[u8],
    w: usize,
    h: usize,
    apply: impl FnOnce(&MaskFrame, &mut MaskFrame),
) -> Vec<u8> {
    let src = mask_frame(mask, w, h);
    let mut dst = mask_frame(&vec![7; w * h], w, h);
    apply(&src, &mut dst);
    mask_bytes(&dst, w, h)
}

const METRICS: [DistanceMetric; 4] = [
    DistanceMetric::L1,
    DistanceMetric::Chessboard,
    DistanceMetric::L2,
    DistanceMetric::SignedL2Bias128,
];

pub(super) fn distance_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut out = Vec::new();
    for source in sources(input) {
        for metric in METRICS {
            out.extend(into_new(&source, w, h, |src, dst| {
                DistanceTransform::new()
                    .apply_metric(metric, DistanceTransformArgs { src, dst })
                    .expect("distance transform")
            }));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn distance_gpu(device: &Device, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut gpu = kernel(device);
    let mut out = Vec::new();
    for source in sources(input) {
        for metric in METRICS {
            out.extend(
                gpu.distance_transform(device, metric, w, h, &source)
                    .expect("gpu distance transform"),
            );
        }
    }
    Output::Bytes(out)
}

/// Seed distances: none, the default, the largest cutoff at most 255 (16:
/// 241) and the first past it.
const SEED_DISTANCES: [u8; 5] = [0, 1, 2, 16, 17];

pub(super) fn watershed_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut out = Vec::new();
    for source in sources(input) {
        for d in SEED_DISTANCES {
            out.extend(into_new(&source, w, h, |src, dst| {
                WatershedPrep::new(WatershedPrepConfig::exact_l2(d))
                    .apply(DistanceTransformArgs { src, dst })
                    .expect("watershed prep")
            }));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn watershed_gpu(device: &Device, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut gpu = kernel(device);
    let mut out = Vec::new();
    for source in sources(input) {
        for d in SEED_DISTANCES {
            out.extend(
                gpu.watershed_seeds(device, d, w, h, &source)
                    .expect("gpu watershed"),
            );
        }
    }
    Output::Bytes(out)
}

fn skeleton_cpu(input: &Input, algorithm: SkeletonizeAlgorithm) -> Output {
    let (w, h) = (input.width, input.height);
    let mut out = Vec::new();
    for source in sources(input) {
        out.extend(into_new(&source, w, h, |src, dst| {
            Skeletonize::with_config(SkeletonizeConfig { algorithm })
                .apply(MorphologyArgs { src, dst })
                .expect("skeletonize")
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn skeleton_gpu(device: &Device, input: &Input, algorithm: SkeletonizeAlgorithm) -> Output {
    let (w, h) = (input.width, input.height);
    let mut gpu = kernel(device);
    let mut out = Vec::new();
    for source in sources(input) {
        out.extend(
            gpu.skeletonize(device, algorithm, w, h, &source)
                .expect("gpu skeletonize"),
        );
    }
    Output::Bytes(out)
}

pub(super) fn skeleton_morphology_cpu(input: &Input) -> Output {
    skeleton_cpu(input, SkeletonizeAlgorithm::IterativeMorphology)
}

#[cfg(feature = "gpu")]
pub(super) fn skeleton_morphology_gpu(device: &Device, input: &Input) -> Output {
    skeleton_gpu(device, input, SkeletonizeAlgorithm::IterativeMorphology)
}

pub(super) fn skeleton_zhang_suen_cpu(input: &Input) -> Output {
    skeleton_cpu(input, SkeletonizeAlgorithm::ZhangSuenThinning)
}

#[cfg(feature = "gpu")]
pub(super) fn skeleton_zhang_suen_gpu(device: &Device, input: &Input) -> Output {
    skeleton_gpu(device, input, SkeletonizeAlgorithm::ZhangSuenThinning)
}

pub(super) fn holes_border_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut out = Vec::new();
    for source in sources(input) {
        out.extend(in_place(&source, w, h, |args| {
            HoleFill::new().apply(args).expect("hole fill")
        }));
        out.extend(in_place(&source, w, h, |args| {
            BorderClear::new().apply(args).expect("border clear")
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn holes_border_gpu(device: &Device, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut gpu = kernel(device);
    let mut out = Vec::new();
    for source in sources(input) {
        out.extend(
            gpu.fill_holes(device, w, h, &source)
                .expect("gpu hole fill"),
        );
        out.extend(
            gpu.clear_border(device, w, h, &source)
                .expect("gpu border clear"),
        );
    }
    Output::Bytes(out)
}

fn seeds(input: &Input) -> [(u32, u32); 3] {
    let (w, h) = (input.width as u32, input.height as u32);
    [(0, 0), (w / 2, h / 2), (w - 1, h - 1)]
}

const OUTPUT_MODES: [FloodFillOutputMode; 4] = [
    FloodFillOutputMode::Mask,
    FloodFillOutputMode::Copy,
    FloodFillOutputMode::Fill { value: 0 },
    FloodFillOutputMode::Fill { value: 9 },
];

pub(super) fn flood_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut out = Vec::new();
    for source in sources(input) {
        for (seed_x, seed_y) in seeds(input) {
            for fill in [0u8, 255, 3] {
                out.extend(in_place(&source, w, h, |args| {
                    SeededFloodFill::new(SeededFloodFillConfig { fill })
                        .apply(SeededFloodFillArgs {
                            mask: args.mask,
                            seed_x,
                            seed_y,
                        })
                        .expect("seeded flood fill");
                }));
            }
            for mode in OUTPUT_MODES {
                out.extend(into_new(&source, w, h, |src, dst| {
                    SeededFloodFill::new(SeededFloodFillConfig { fill: 255 })
                        .apply_output(
                            mode,
                            FloodFillOutputArgs {
                                src,
                                dst,
                                seed_x,
                                seed_y,
                            },
                        )
                        .expect("seeded flood output");
                }));
            }
        }
    }
    let luma = grey_frame(&input.grey, w, h);
    for (seed_x, seed_y) in seeds(input) {
        for tolerance in [0u8, 9, 40, 255] {
            for output in OUTPUT_MODES {
                let mut dst = mask_frame(&vec![7; w * h], w, h);
                ToleranceLumaFloodFill::new(LumaFloodFillConfig { tolerance, output })
                    .apply(LumaFloodFillArgs {
                        src: &luma,
                        dst: &mut dst,
                        seed_x,
                        seed_y,
                    })
                    .expect("luma flood fill");
                out.extend(mask_bytes(&dst, w, h));
            }
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn flood_gpu(device: &Device, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut gpu = kernel(device);
    let mut out = Vec::new();
    for source in sources(input) {
        for seed in seeds(input) {
            for fill in [0u8, 255, 3] {
                out.extend(
                    gpu.flood_fill(device, fill, seed, w, h, &source)
                        .expect("gpu flood fill"),
                );
            }
            for mode in OUTPUT_MODES {
                out.extend(
                    gpu.flood_fill_output(device, mode, seed, w, h, &source)
                        .expect("gpu flood output"),
                );
            }
        }
    }
    for seed in seeds(input) {
        for tolerance in [0u8, 9, 40, 255] {
            for mode in OUTPUT_MODES {
                out.extend(
                    gpu.flood_fill_luma(device, tolerance, mode, seed, w, h, &input.grey)
                        .expect("gpu luma flood"),
                );
            }
        }
    }
    Output::Bytes(out)
}

/// (radius, threshold): radius 0, the radius-1 routes, wide windows.
const WINDOWS: [(u32, u32); 6] = [(0, 0), (1, 0), (1, 4), (2, 0), (3, 7), (9, 30)];

pub(super) fn windows_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut out = Vec::new();
    for source in sources(input) {
        for (radius, threshold) in WINDOWS {
            let config = NeighborhoodConfig { radius, threshold };
            out.extend(in_place(&source, w, h, |args| {
                MajorityFilter::new(config).apply(args).expect("majority")
            }));
            out.extend(in_place(&source, w, h, |args| {
                SparsePruner::new(config).apply(args).expect("prune")
            }));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn windows_gpu(device: &Device, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut gpu = kernel(device);
    let mut out = Vec::new();
    for source in sources(input) {
        for (radius, threshold) in WINDOWS {
            let config = NeighborhoodConfig { radius, threshold };
            out.extend(
                gpu.majority(device, config, w, h, &source)
                    .expect("gpu majority"),
            );
            out.extend(gpu.prune(device, config, w, h, &source).expect("gpu prune"));
        }
    }
    Output::Bytes(out)
}

const GATES: [(usize, u8); 4] = [(0, 16), (1, 16), (2, 0), (4, 255)];

pub(super) fn gradient_gate_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let gray = grey_frame(&input.grey, w, h);
    let mut out = Vec::new();
    for source in sources(input) {
        for (radius, min_gradient) in GATES {
            out.extend(in_place(&source, w, h, |args| {
                GradientGate::new(GradientGateConfig {
                    radius,
                    min_gradient,
                })
                .apply(GradientGateArgs {
                    mask: args.mask,
                    gray: &gray,
                })
                .expect("gradient gate")
            }));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn gradient_gate_gpu(device: &Device, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let mut gpu = kernel(device);
    let mut out = Vec::new();
    for source in sources(input) {
        for (radius, min_gradient) in GATES {
            let config = GradientGateConfig {
                radius,
                min_gradient,
            };
            out.extend(
                gpu.gradient_gate(device, config, w, h, &source, &input.grey)
                    .expect("gpu gradient gate"),
            );
        }
    }
    Output::Bytes(out)
}

const FACTORS: [u32; 4] = [1, 2, 3, 8];

pub(super) fn downscale_sparse_cpu(input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let srcs = sources(input);
    let mut out = Vec::new();
    for source in &srcs {
        let src = mask_frame(source, w, h);
        for factor in FACTORS {
            let f = factor as usize;
            let (ow, oh) = ((w / f).max(1), (h / f).max(1));
            let mut dst = mask_frame(&vec![7; ow * oh], ow, oh);
            MaskDownscale::new(MaskDownscaleConfig { factor })
                .apply(MaskDownscaleArgs {
                    src: &src,
                    dst: &mut dst,
                })
                .expect("downscale");
            out.extend(mask_bytes(&dst, ow, oh));
        }
    }
    for value in [0u8, 255, 5] {
        let src = mask_frame(&srcs[1], w, h);
        let mut dst = mask_frame(&input.grey, w, h);
        MaskSparseApply::new()
            .apply(MaskSparseApplyArgs {
                src: &src,
                dst: &mut dst,
                value,
            })
            .expect("sparse apply");
        out.extend(mask_bytes(&dst, w, h));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn downscale_sparse_gpu(device: &Device, input: &Input) -> Output {
    let (w, h) = (input.width, input.height);
    let srcs = sources(input);
    let mut gpu = kernel(device);
    let mut out = Vec::new();
    for source in &srcs {
        for factor in FACTORS {
            let (_, _, bytes) = gpu
                .downscale(device, factor, w, h, source)
                .expect("gpu downscale");
            out.extend(bytes);
        }
    }
    for value in [0u8, 255, 5] {
        out.extend(
            gpu.sparse_apply(device, value, w, h, &srcs[1], &input.grey)
                .expect("gpu sparse apply"),
        );
    }
    Output::Bytes(out)
}
