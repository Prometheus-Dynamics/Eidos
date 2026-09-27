use super::*;
use eidos_core::{
    CvBackendKind, CvInstrumentedOp, CvOperationId, CvPathDeclaration, CvPathKind, FourCc,
    FrameLease, cv_path_declaration,
};
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};

type ApplyColorspace = fn(&FrameLease, &mut FrameLease) -> EidosResult<()>;

#[test]
fn packed_colorspace_facades_declare_and_accept_every_layout_pair() {
    let formats = [
        (FourCc::RG24, FixtureFormat::Rgb3, 3),
        (FourCc::RGB3, FixtureFormat::Rgb3FourCc, 3),
        (FourCc::BGR3, FixtureFormat::Bgr3, 3),
        (FourCc::BG24, FixtureFormat::Bg24, 3),
        (FourCc::RGBA, FixtureFormat::Rgba, 4),
        (FourCc::BGRA, FixtureFormat::Bgra, 4),
    ];
    let operations: [(CvOperationId, &'static [CvPathDeclaration], ApplyColorspace); 6] = [
        (
            CvOperationId::ColorRgbToHsv,
            RgbToHsvFrame::supported_paths(),
            apply_rgb_to_hsv,
        ),
        (
            CvOperationId::ColorHsvToRgb,
            HsvToRgbFrame::supported_paths(),
            apply_hsv_to_rgb,
        ),
        (
            CvOperationId::ColorRgbToYcbcr,
            RgbToYcbcrFrame::supported_paths(),
            apply_rgb_to_ycbcr,
        ),
        (
            CvOperationId::ColorYcbcrToRgb,
            YcbcrToRgbFrame::supported_paths(),
            apply_ycbcr_to_rgb,
        ),
        (
            CvOperationId::ColorRgbToLab,
            RgbToLabFrame::supported_paths(),
            apply_rgb_to_lab,
        ),
        (
            CvOperationId::ColorLabToRgb,
            LabToRgbFrame::supported_paths(),
            apply_lab_to_rgb,
        ),
    ];

    for (operation_id, paths, apply) in operations {
        assert_eq!(paths.len(), 36, "{operation_id:?}");
        assert!(paths.iter().all(|path| path.operation_id == operation_id));

        for &(input_fourcc, input_fixture, input_bytes) in &formats {
            for &(output_fourcc, output_fixture, output_bytes) in &formats {
                let path =
                    cv_path_declaration(paths, input_fourcc, output_fourcc).unwrap_or_else(|| {
                        panic!("missing {operation_id:?} {input_fourcc:?}->{output_fourcc:?}")
                    });
                assert_eq!(
                    path.path_kind,
                    if input_fourcc == output_fourcc {
                        CvPathKind::Native
                    } else {
                        CvPathKind::Converted
                    }
                );
                assert_eq!(path.io_shape.input_reads_per_pixel, input_bytes);
                assert_eq!(path.io_shape.output_writes_per_pixel, output_bytes);

                let src = FrameFixture::new(FixtureSize {
                    width: 3,
                    height: 2,
                })
                .format(input_fixture)
                .stride_padding(3)
                .pattern(FixturePattern::HorizontalGradient)
                .build()
                .expect("packed colorspace source");
                let mut dst = FrameFixture::new(FixtureSize {
                    width: 3,
                    height: 2,
                })
                .format(output_fixture)
                .stride_padding(5)
                .build()
                .expect("packed colorspace destination");
                apply(&src, &mut dst).unwrap_or_else(|error| {
                    panic!(
                        "declared {operation_id:?} path {input_fourcc:?}->{output_fourcc:?} was rejected: {error}"
                    )
                });
            }
        }
    }
}

fn fixture(format: FixtureFormat, width: u32) -> FrameLease {
    FrameFixture::new(FixtureSize { width, height: 4 })
        .format(format)
        .pattern(FixturePattern::HorizontalGradient)
        .build()
        .expect("fixture")
}

/// The backend a YCbCr conversion runs on this build and CPU: the vector
/// kernel on AVX2 or NEON for every layout, otherwise the scalar rows, whose
/// SSE4.1 kernel only covers four-channel to four-channel pairs.
fn expected_ycbcr_backend(four_channel_pair: bool) -> CvBackendKind {
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if std::is_x86_feature_detected!("avx2") {
            return CvBackendKind::X86Avx2;
        }
        if four_channel_pair
            && std::is_x86_feature_detected!("ssse3")
            && std::is_x86_feature_detected!("sse4.1")
        {
            return CvBackendKind::X86Sse41;
        }
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        let _ = four_channel_pair;
        return CvBackendKind::Neon;
    }
    #[allow(unreachable_code)]
    {
        let _ = four_channel_pair;
        CvBackendKind::ScalarSpecialized
    }
}

#[test]
fn packed_colorspace_reports_the_route_that_ran() {
    let rgba = fixture(FixtureFormat::Rgba, 64);
    let rgb = fixture(FixtureFormat::Rgb3, 64);

    let mut ycbcr = RgbToYcbcrFrame::new();
    let mut dst = fixture(FixtureFormat::Bgra, 64);
    ycbcr
        .apply(ColorConvertArgs {
            src: &rgba,
            dst: &mut dst,
        })
        .expect("rgba ycbcr");
    let metrics = ycbcr.metrics();
    assert_eq!(metrics.operation_id, CvOperationId::ColorRgbToYcbcr);
    assert_eq!(metrics.input_format, Some(FourCc::RGBA));
    assert_eq!(metrics.output_format, Some(FourCc::BGRA));
    assert_eq!(metrics.selected_path, CvPathKind::Converted);
    assert_eq!(metrics.selected_backend, expected_ycbcr_backend(true));

    // Three-channel layouts only take the vector kernel.
    let mut dst = fixture(FixtureFormat::Rgb3, 64);
    ycbcr
        .apply(ColorConvertArgs {
            src: &rgb,
            dst: &mut dst,
        })
        .expect("rgb ycbcr");
    assert_eq!(ycbcr.metrics().selected_path, CvPathKind::Native);
    assert_eq!(
        ycbcr.metrics().selected_backend,
        expected_ycbcr_backend(false)
    );

    let mut to_rgb = YcbcrToRgbFrame::new();
    let mut dst = fixture(FixtureFormat::Rgba, 64);
    let plan = to_rgb.prepare(&rgba, &dst).expect("plan");
    to_rgb
        .apply_prepared(
            plan,
            ColorConvertArgs {
                src: &rgba,
                dst: &mut dst,
            },
        )
        .expect("prepared ycbcr to rgb");
    assert_eq!(to_rgb.metrics().selected_path, CvPathKind::Native);
    assert_eq!(
        to_rgb.metrics().selected_backend,
        expected_ycbcr_backend(true)
    );

    let mut lab = RgbToLabFrame::new();
    let mut dst = fixture(FixtureFormat::Rgb3, 64);
    lab.apply_roi(ColorConvertRoiArgs {
        src: &rgb,
        dst: &mut dst,
        roi: eidos_frame::FrameRoi {
            x: 1,
            y: 1,
            width: 3,
            height: 2,
        },
    })
    .expect("lab roi");
    let metrics = lab.metrics();
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.selected_backend, CvBackendKind::ScalarSpecialized);
    assert_eq!(metrics.roi_dimensions.expect("roi").width, 3);
}

/// The standard-bilinear four-channel demosaic kernel, when this build and
/// CPU run one (four-channel stores need no SSSE3 shuffle).
fn expected_bayer_rgba_vector_backend() -> Option<CvBackendKind> {
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    if std::is_x86_feature_detected!("sse2") {
        return Some(CvBackendKind::X86Sse2);
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    return Some(CvBackendKind::Neon);
    #[allow(unreachable_code)]
    None
}

#[test]
fn bayer_demosaic_reports_vector_only_for_standard_bilinear() {
    let bayer = fixture(FixtureFormat::BayerRggb, 64);
    let mut dst = fixture(FixtureFormat::Rgba, 64);

    let mut smoothed = BayerDemosaicToRgb::new();
    smoothed
        .apply(ColorConvertArgs {
            src: &bayer,
            dst: &mut dst,
        })
        .expect("smoothed demosaic");
    assert_eq!(smoothed.metrics().selected_path, CvPathKind::Native);
    assert_eq!(
        smoothed.metrics().selected_backend,
        CvBackendKind::ScalarSpecialized
    );

    let mut bilinear = BayerDemosaicToRgb::new_with_algorithm(BayerDemosaicAlgorithm::Bilinear3x3);
    bilinear
        .apply(ColorConvertArgs {
            src: &bayer,
            dst: &mut dst,
        })
        .expect("bilinear demosaic");
    assert_eq!(
        bilinear.metrics().selected_backend,
        expected_bayer_rgba_vector_backend().unwrap_or(CvBackendKind::ScalarSpecialized)
    );

    // A row too narrow for one 16-pixel chunk stays scalar.
    let narrow = fixture(FixtureFormat::BayerRggb, 8);
    let mut narrow_dst = fixture(FixtureFormat::Rgba, 8);
    bilinear
        .apply(ColorConvertArgs {
            src: &narrow,
            dst: &mut narrow_dst,
        })
        .expect("narrow demosaic");
    assert_eq!(
        bilinear.metrics().selected_backend,
        CvBackendKind::ScalarSpecialized
    );
}

fn apply_rgb_to_hsv(src: &FrameLease, dst: &mut FrameLease) -> EidosResult<()> {
    RgbToHsvFrame::new().apply(ColorConvertArgs { src, dst })
}

fn apply_hsv_to_rgb(src: &FrameLease, dst: &mut FrameLease) -> EidosResult<()> {
    HsvToRgbFrame::new().apply(ColorConvertArgs { src, dst })
}

fn apply_rgb_to_ycbcr(src: &FrameLease, dst: &mut FrameLease) -> EidosResult<()> {
    RgbToYcbcrFrame::new().apply(ColorConvertArgs { src, dst })
}

fn apply_ycbcr_to_rgb(src: &FrameLease, dst: &mut FrameLease) -> EidosResult<()> {
    YcbcrToRgbFrame::new().apply(ColorConvertArgs { src, dst })
}

fn apply_rgb_to_lab(src: &FrameLease, dst: &mut FrameLease) -> EidosResult<()> {
    RgbToLabFrame::new().apply(ColorConvertArgs { src, dst })
}

fn apply_lab_to_rgb(src: &FrameLease, dst: &mut FrameLease) -> EidosResult<()> {
    LabToRgbFrame::new().apply(ColorConvertArgs { src, dst })
}
