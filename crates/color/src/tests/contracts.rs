use super::*;
use eidos_core::{
    CvOperationId, CvPathDeclaration, CvPathKind, FourCc, FrameLease, cv_path_declaration,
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

#[test]
fn packed_colorspace_facades_remain_zero_sized() {
    assert_eq!(std::mem::size_of::<RgbToHsvFrame>(), 0);
    assert_eq!(std::mem::size_of::<HsvToRgbFrame>(), 0);
    assert_eq!(std::mem::size_of::<RgbToYcbcrFrame>(), 0);
    assert_eq!(std::mem::size_of::<YcbcrToRgbFrame>(), 0);
    assert_eq!(std::mem::size_of::<RgbToLabFrame>(), 0);
    assert_eq!(std::mem::size_of::<LabToRgbFrame>(), 0);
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
