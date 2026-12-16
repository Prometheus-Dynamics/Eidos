//! The Rayon routes, including decoded derived-luma planes, write exactly
//! what the serial routes write.
//!
//! A one-thread pool makes the automatic scheduler pick the serial route. In
//! a four-thread pool each op reports the executor the shared Auto policy
//! plans for its work hint on this target: outputs are compared byte for
//! byte first, then the reported route is checked against that plan.

use super::*;
use eidos_frame::LumaSourceKind;
use eidos_frame::row_execution::{RowExecutionPolicy, RowExecutionWorkHint, planned_parallelism};

type Hint = RowExecutionWorkHint;
const BALANCED: Hint = RowExecutionWorkHint::Balanced;

/// The policy an op schedules with: Auto for a work hint, or the light
/// byte-kernel policy of [`eidos_frame::row_execution::light_kernel_policy`].
#[derive(Clone, Copy)]
enum Plan {
    Auto(Hint),
    Light(Hint),
}

impl From<Hint> for Plan {
    fn from(hint: Hint) -> Self {
        Self::Auto(hint)
    }
}

impl Plan {
    /// The executor the plan selects for a `width` x `height` luma frame in
    /// the current pool.
    fn planned(self, width: u32, height: u32) -> CvParallelismKind {
        let (width, height) = (width as usize, height as usize);
        let (policy, hint) = match self {
            Self::Auto(hint) => (RowExecutionPolicy::Auto, hint),
            Self::Light(hint) => (
                eidos_frame::row_execution::light_kernel_policy(width * height),
                hint,
            ),
        };
        planned_parallelism(policy, hint, height, width * height).expect("plan")
    }
}

/// The luma source kind a fixture format reads as.
fn source_kind(format: FixtureFormat) -> LumaSourceKind {
    let frame = noise(format, 4, 4);
    eidos_frame::luma_source(&frame, eidos_frame::LumaPolicy::PreferNative)
        .expect("luma source")
        .kind()
}

fn derived(format: FixtureFormat) -> bool {
    !matches!(
        source_kind(format),
        LumaSourceKind::Native | LumaSourceKind::Nv12
    )
}

fn packed(format: FixtureFormat) -> bool {
    matches!(source_kind(format), LumaSourceKind::PackedColor(_))
}

const FORMATS: [FixtureFormat; 6] = [
    FixtureFormat::R8,
    FixtureFormat::Nv12,
    FixtureFormat::Yuyv,
    FixtureFormat::Rgb3,
    FixtureFormat::Bgra,
    FixtureFormat::Bg24,
];

fn run_in<R: Send>(threads: usize, work: impl FnOnce() -> R + Send) -> R {
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .expect("pool")
        .install(work)
}

fn noise(format: FixtureFormat, width: u32, height: u32) -> FrameLease {
    noise_seeded(format, width, height, 0x5eed_0001)
}

fn noise_seeded(format: FixtureFormat, width: u32, height: u32, seed: u32) -> FrameLease {
    FrameFixture::new(FixtureSize { width, height })
        .format(format)
        .pattern(FixturePattern::DeterministicNoise {
            seed,
            low: 0,
            high: 255,
        })
        .build()
        .expect("source")
}

/// Runs `apply` on a fresh op in a one-thread and a four-thread pool, for
/// every format and two sizes, checks the outputs match, then checks each
/// pool reported the executor Auto plans for `hint(format)`. The
/// four-thread op first filters another frame, so its pooled task buffers
/// come back holding stale rows.
fn check<Op: CvInstrumentedOp, P: Into<Plan>>(
    name: &str,
    new: impl Fn() -> Op + Sync,
    hint: impl Fn(FixtureFormat) -> P + Sync,
    apply: impl Fn(&mut Op, &FrameLease, usize) -> Vec<u8> + Sync,
) {
    for (width, height) in [(640, 480), (642, 410)] {
        for format in FORMATS {
            let src = noise(format, width, height);
            let other = noise_seeded(format, width, height, 0x0dd_5eed);
            let run = |threads: usize| {
                run_in(threads, || {
                    let mut op = new();
                    let padding = if threads == 1 { 0 } else { 5 };
                    if threads > 1 {
                        apply(&mut op, &other, padding);
                    }
                    let out = apply(&mut op, &src, padding);
                    let planned = hint(format).into().planned(width, height);
                    (out, op.metrics().selected_parallelism, planned)
                })
            };
            let (serial, serial_kind, _) = run(1);
            let (parallel, parallel_kind, planned) = run(4);
            assert!(
                serial == parallel,
                "{name} {format:?} {width}x{height}: Rayon output differs from serial"
            );
            assert_eq!(serial_kind, CvParallelismKind::Serial, "{name} {format:?}");
            assert_eq!(parallel_kind, planned, "{name} {format:?} {width}x{height}");
        }
    }
}

fn luma_out(
    op_apply: impl FnOnce(FrameToFrameArgs<'_>) -> EidosResult<()>,
    src: &FrameLease,
    padding: usize,
) -> Vec<u8> {
    let descriptor = src.descriptor();
    let mut dst = luma_dst(descriptor.width, descriptor.height, padding);
    op_apply(FrameToFrameArgs {
        src: src.into(),
        dst: &mut dst,
    })
    .expect("apply");
    dst.as_frame().to_visible_vec().expect("dst bytes")
}

fn edge_out(
    op_apply: impl FnOnce(EdgeArgs<'_>) -> EidosResult<()>,
    src: &FrameLease,
    padding: usize,
) -> Vec<u8> {
    let descriptor = src.descriptor();
    let mut dst = edge_dst(descriptor.width, descriptor.height, padding);
    op_apply(EdgeArgs {
        src: src.into(),
        dst: &mut dst,
    })
    .expect("apply");
    dst.as_frame().to_visible_vec().expect("dst bytes")
}

#[test]
fn rayon_blur_routes_match_serial() {
    let clamp = |radius| BlurConfig {
        radius,
        border: BorderMode::Clamp,
    };
    check(
        "box",
        || BoxBlur::new(clamp(1)),
        // The box vector route runs derived rows in parallel undecoded.
        |format| {
            if crate::blur::baseline::box_3x3_vector_route_applies(source_kind(format)) {
                BALANCED
            } else {
                blur_3x3_hint(format)
            }
        },
        |op, src, pad| luma_out(|args| op.apply(args), src, pad),
    );
    check(
        "gaussian",
        || GaussianBlur::new(clamp(1)),
        blur_3x3_hint,
        |op, src, pad| luma_out(|args| op.apply(args), src, pad),
    );
    for radius in [2, 3] {
        check(
            "box ring",
            || BoxBlur::new(clamp(radius)),
            blur_3x3_hint,
            |op, src, pad| luma_out(|args| op.apply(args), src, pad),
        );
        check(
            "gaussian ring",
            || GaussianBlur::new(clamp(radius)),
            blur_3x3_hint,
            |op, src, pad| luma_out(|args| op.apply(args), src, pad),
        );
    }
    for radius in [1, 2, 3] {
        check(
            "median",
            || MedianBlur::new(clamp(radius)),
            // Radius 2 and the YUYV 3x3 run derived rows in parallel
            // themselves; the rest decode derived luma first.
            move |format| {
                if radius == 2 || !derived(format) || (radius == 1 && !packed(format)) {
                    BALANCED
                } else {
                    crate::blur::window_derived_decode_hint(radius)
                }
            },
            |op, src, pad| luma_out(|args| op.apply(args), src, pad),
        );
    }
    check(
        "speckle",
        || {
            SpeckleDenoise::new(SpeckleDenoiseConfig {
                radius: 1,
                threshold: 16,
                border: BorderMode::Clamp,
            })
        },
        |_| BALANCED,
        |op, src, pad| luma_out(|args| op.apply(args), src, pad),
    );
    check(
        "bilateral",
        || {
            BilateralFilter::new(BilateralConfig {
                radius: 1,
                spatial_sigma: 1.5,
                range_sigma: 16.0,
                border: BorderMode::Clamp,
                spatial_support: BilateralSpatialSupport::Square,
            })
        },
        |_| BALANCED,
        |op, src, pad| luma_out(|args| op.apply(args), src, pad),
    );
    for (radius, mode) in [(1, LocalFilterMode::Median), (2, LocalFilterMode::Range)] {
        check(
            "local",
            || {
                LocalFilter::new(LocalFilterConfig {
                    radius,
                    mode,
                    border: BorderMode::Clamp,
                })
            },
            // The 5x5 extrema and YUYV 3x3 median run derived rows in
            // parallel themselves; packed 3x3 medians decode first.
            move |format| {
                if radius == 1 && packed(format) {
                    crate::blur::window_derived_decode_hint(radius)
                } else {
                    BALANCED
                }
            },
            |op, src, pad| luma_out(|args| op.apply(args), src, pad),
        );
    }
}

#[test]
fn rayon_convolution_routes_match_serial() {
    check(
        "convolve",
        || {
            ConvolveLuma::new(ConvolutionConfig {
                kernel: &[0, -1, 0, -1, 5, -1, 0, -1, 0],
                width: 3,
                height: 3,
                divisor: 1,
                offset: 0,
                border: BorderMode::Clamp,
                normalization: KernelNormalization::None,
            })
        },
        |format| {
            if derived(format) {
                crate::convolution::CONVOLUTION_DERIVED_DECODE_HINT
            } else {
                crate::convolution::CONVOLUTION_WORK_HINT
            }
        },
        |op, src, pad| luma_out(|args| op.apply(args), src, pad),
    );
    for (kernel, offset, sharpen) in [
        (
            vec![0.0, -1.0, 0.0, -1.0, 5.0, -1.0, 0.0, -1.0, 0.0],
            0.0,
            true,
        ),
        (
            vec![-2.0, -1.0, 0.0, -1.0, 1.0, 1.0, 0.0, 1.0, 2.0],
            128.0,
            false,
        ),
    ] {
        let plan = F32KernelPlan::new(F32KernelConfig {
            kernel,
            width: 3,
            height: 3,
            anchor_x: 1,
            anchor_y: 1,
            scale: 1.0,
            offset,
            border: BorderMode::Clamp,
        })
        .expect("plan");
        check(
            "convolve f32",
            || ConvolveLumaF32::new(plan.clone()),
            // Packed rows decode first; the YUYV cross sharpen runs its own
            // clamped row triples; the rest use the native rows' hint.
            move |format| {
                if packed(format) {
                    crate::convolution::CONVOLUTION_DERIVED_DECODE_HINT
                } else if sharpen && derived(format) {
                    BALANCED
                } else {
                    crate::convolution::CONVOLUTION_WORK_HINT
                }
            },
            |op, src, pad| luma_out(|args| op.apply(args), src, pad),
        );
    }
}

#[test]
fn rayon_edge_routes_match_serial() {
    for config in [
        EdgeConfig::sobel(),
        EdgeConfig::prewitt(),
        EdgeConfig::scharr(),
        EdgeConfig::laplacian(),
        EdgeConfig::roberts(),
    ] {
        check(
            "edge",
            || EdgeLuma::new(config),
            // Outside the vector route, packed rows and the YUYV
            // Sobel-like gradients stream serial rings unless decoded; the
            // YUYV Laplacian and Roberts rows run in parallel undecoded.
            move |format| {
                let serial_ring = packed(format)
                    || (source_kind(format) == LumaSourceKind::Yuyv
                        && matches!(
                            config.kernel,
                            EdgeKernel::Sobel | EdgeKernel::Prewitt | EdgeKernel::Scharr
                        ));
                if serial_ring && !crate::edges::edge_3x3_vector_route_applies(config) {
                    crate::edges::EDGE_DERIVED_DECODE_HINT
                } else {
                    BALANCED
                }
            },
            |op, src, pad| edge_out(|args| op.apply(args), src, pad),
        );
    }
    check(
        "LoG",
        || {
            LaplacianOfGaussian::new(LaplacianOfGaussianConfig {
                radius: 1,
                border: BorderMode::Clamp,
            })
        },
        |_| BALANCED,
        |op, src, pad| edge_out(|args| op.apply(args), src, pad),
    );
    check(
        "DoG",
        || {
            DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
                small_radius: 1,
                large_radius: 2,
                border: BorderMode::Clamp,
            })
        },
        |format| crate::edges::dog_work_hint(source_kind(format)),
        |op, src, pad| luma_out(|args| op.apply(args), src, pad),
    );
    check(
        "gradient",
        || GradientOutput::new(EdgeConfig::sobel()),
        |_| BALANCED,
        |op, src, pad| {
            let descriptor = src.descriptor();
            let (width, height) = (descriptor.width, descriptor.height);
            let mut magnitude = edge_dst(width, height, pad);
            // A tight orientation plane takes the Rayon route.
            let mut orientation = luma_dst(width, height, 0);
            op.apply(GradientOutputArgs {
                src: src.into(),
                magnitude: &mut magnitude,
                orientation: Some(&mut orientation),
            })
            .expect("gradient");
            let mut out = magnitude.as_frame().to_visible_vec().expect("magnitude");
            out.extend(
                orientation
                    .as_frame()
                    .to_visible_vec()
                    .expect("orientation"),
            );
            out
        },
    );
}

#[test]
fn rayon_non_max_suppression_matches_serial() {
    let (width, height) = (640, 480);
    let magnitude = EdgeFrame::from_frame_unchecked(noise(FixtureFormat::R8, width, height));
    let orientation = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize { width, height })
            .pattern(FixturePattern::DeterministicNoise {
                seed: 7,
                low: 0,
                high: 255,
            })
            .build()
            .expect("orientation"),
    );
    let run = |threads| {
        run_in(threads, || {
            let mut op = NonMaxSuppression::new(NonMaxSuppressionConfig { threshold: 8 });
            let mut dst = edge_dst(width, height, 3);
            op.apply(EdgeToEdgeArgs {
                magnitude: &magnitude,
                orientation: &orientation,
                dst: &mut dst,
            })
            .expect("nms");
            (
                dst.as_frame().to_visible_vec().expect("dst"),
                op.metrics().selected_parallelism,
            )
        })
    };
    let (serial, serial_kind) = run(1);
    let (parallel, parallel_kind) = run(4);
    assert!(serial == parallel);
    assert_eq!(serial_kind, CvParallelismKind::Serial);
    assert_eq!(parallel_kind, CvParallelismKind::Rayon);
}

#[test]
fn rayon_window_normalize_routes_match_serial() {
    for radius in [1, 3, 8] {
        check(
            "row-ring normalize",
            || {
                RowRingMeanStddevNormalize::new(RowRingMeanStddevNormalizeConfig {
                    radius,
                    target_mean: 128,
                    target_stddev: 40,
                    min_stddev: 4,
                })
            },
            |_| BALANCED,
            |op, src, pad| luma_out(|args| op.apply(args), src, pad),
        );
    }
    let pixels = noise(FixtureFormat::R8, 640, 480)
        .to_visible_vec()
        .expect("source");
    for radius in [1, 3, 8] {
        let run = |threads| {
            run_in(threads, || {
                let mut op = IntegralMeanStddevNormalize::new(IntegralMeanStddevNormalizeConfig {
                    radius,
                    target_mean: 128,
                    target_stddev: 40,
                    min_stddev: 4,
                });
                let mut frame = luma_dst(640, 480, 3);
                for _ in 0..2 {
                    frame
                        .as_frame_mut()
                        .visible_rows_mut(0)
                        .expect("rows")
                        .for_each_row_mut(|y, mut row| {
                            row.data()[..640].copy_from_slice(&pixels[y * 640..(y + 1) * 640]);
                        });
                    op.apply(LumaInPlaceArgs { frame: &mut frame })
                        .expect("normalize");
                }
                (
                    frame.as_frame().to_visible_vec().expect("frame"),
                    op.metrics().selected_parallelism,
                )
            })
        };
        let (serial, serial_kind) = run(1);
        let (parallel, parallel_kind) = run(4);
        assert!(serial == parallel, "integral normalize radius {radius}");
        assert_eq!(serial_kind, CvParallelismKind::Serial);
        assert_eq!(parallel_kind, CvParallelismKind::Rayon);
    }
}

/// Runs an in-place luma op twice on a copy of `pixels` in a one-thread and
/// a four-thread pool and checks both frames match and the second pool
/// reported Rayon.
fn check_in_place<Op: CvInstrumentedOp>(
    name: &str,
    new: impl Fn() -> Op + Sync,
    apply: impl Fn(&mut Op, &mut LumaFrame) + Sync,
) {
    for (width, height) in [(640, 480), (643, 411)] {
        let pixels = noise(FixtureFormat::R8, width, height)
            .to_visible_vec()
            .expect("source");
        let run = |threads| {
            run_in(threads, || {
                let mut op = new();
                let mut frame = luma_dst(width, height, 3);
                for _ in 0..2 {
                    frame
                        .as_frame_mut()
                        .visible_rows_mut(0)
                        .expect("rows")
                        .for_each_row_mut(|y, mut row| {
                            let w = width as usize;
                            row.data()[..w].copy_from_slice(&pixels[y * w..(y + 1) * w]);
                        });
                    apply(&mut op, &mut frame);
                }
                (
                    frame.as_frame().to_visible_vec().expect("frame"),
                    op.metrics().selected_parallelism,
                )
            })
        };
        let (serial, serial_kind) = run(1);
        let (parallel, parallel_kind) = run(4);
        assert!(serial == parallel, "{name} {width}x{height}");
        assert_eq!(serial_kind, CvParallelismKind::Serial, "{name}");
        assert_eq!(parallel_kind, CvParallelismKind::Rayon, "{name}");
    }
}

#[test]
fn rayon_tile_routes_match_serial() {
    for (tile_width, tile_height) in [(32, 32), (7, 45), (640, 1)] {
        let stddev = TileMeanStddevNormalizeConfig {
            tile_width,
            tile_height,
            target_mean: 128,
            target_stddev: 40,
            min_stddev: 4,
        };
        check_in_place(
            "tile mean/stddev",
            || TileMeanStddevNormalize::new(stddev),
            |op, frame| op.apply(LumaInPlaceArgs { frame }).expect("apply"),
        );
        check_in_place(
            "fixed-point tile mean/stddev",
            || TileMeanStddevFixedPointNormalize::new(stddev),
            |op, frame| op.apply(LumaInPlaceArgs { frame }).expect("apply"),
        );
        check_in_place(
            "tile gain map",
            || {
                TileMeanGainMapCorrection::new(TileMeanGainMapConfig {
                    tile_width,
                    tile_height,
                    target_mean: 140,
                    min_mean: 8,
                    max_gain_milli: 4000,
                })
            },
            |op, frame| op.apply(LumaInPlaceArgs { frame }).expect("apply"),
        );
        check_in_place(
            "tile percentile",
            || {
                TilePercentileContrastStretch::new(TilePercentileContrastConfig {
                    tile_width,
                    tile_height,
                    low_percentile_milli: 20,
                    high_percentile_milli: 980,
                })
            },
            |op, frame| op.apply(LumaInPlaceArgs { frame }).expect("apply"),
        );
    }
    check_in_place(
        "integral normalize",
        || {
            IntegralMeanStddevNormalize::new(IntegralMeanStddevNormalizeConfig {
                radius: 5,
                target_mean: 128,
                target_stddev: 40,
                min_stddev: 4,
            })
        },
        |op, frame| op.apply(LumaInPlaceArgs { frame }).expect("apply"),
    );
}

#[test]
fn rayon_clahe_routes_match_serial() {
    for (tile_width, tile_height, clip_limit) in [(8, 8, 4), (16, 12, 2), (33, 7, 0)] {
        let config = ClaheConfig::pixel_tiles(tile_width, tile_height, clip_limit);
        check_in_place(
            "CLAHE",
            || Clahe::new(config),
            |op, frame| op.apply(LumaInPlaceArgs { frame }).expect("apply"),
        );
        check_in_place(
            "CLAHE 64",
            || Clahe64::new(config),
            |op, frame| op.apply(LumaInPlaceArgs { frame }).expect("apply"),
        );
    }
}

#[test]
fn rayon_pyramid_matches_serial() {
    for border in [BorderMode::Clamp, BorderMode::Reflect101] {
        check(
            "pyramid",
            || ImagePyramid::new(ImagePyramidConfig { levels: 5, border }),
            |_| Plan::Light(crate::pyramid::PYRAMID_WORK_HINT),
            |op, src, _| {
                let output = op
                    .apply(FrameToOwnedPyramidArgs { src: src.into() })
                    .expect("pyramid");
                output
                    .levels
                    .iter()
                    .flat_map(|level| level.as_frame().to_visible_vec().expect("level"))
                    .collect()
            },
        );
    }
}

/// The clamp box and Gaussian: derived rows go parallel only once decoded.
fn blur_3x3_hint(format: FixtureFormat) -> Hint {
    if derived(format) {
        crate::blur::BLUR_3X3_DERIVED_DECODE_HINT
    } else {
        BALANCED
    }
}
