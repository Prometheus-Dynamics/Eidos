use super::*;
use eidos_core::{CvBackendKind, CvInstrumentedOp, CvMetricsLevel, CvOperationId};
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

fn frame(format: FixtureFormat) -> eidos_core::FrameLease {
    FrameFixture::new(FixtureSize {
        width: 64,
        height: 8,
    })
    .format(format)
    .build()
    .expect("frame")
}

fn filled_rect() -> DrawPrimitive {
    DrawPrimitive::Rect {
        rect: RectI {
            x: 0,
            y: 0,
            width: 64,
            height: 8,
        },
        color: Rgba8::RED,
        filled: true,
    }
}

/// The backend the four-channel span fill runs in this build on this CPU.
fn packed4_fill_backend() -> CvBackendKind {
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    if eidos_frame::neon_ready() {
        return eidos_frame::NEON_BACKEND;
    }
    {
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return CvBackendKind::X86Sse2;
        }
        CvBackendKind::ScalarSpecialized
    }
}

fn draw_backend(format: FixtureFormat, config: DrawConfig) -> CvBackendKind {
    let mut frame = frame(format);
    let mut drawer = PrimitiveDrawer::new(config);
    drawer
        .apply(DrawArgs {
            frame: &mut frame,
            primitives: &[filled_rect()],
        })
        .expect("draw");
    assert_eq!(drawer.metrics().operation_id, CvOperationId::DrawPrimitives);
    drawer.metrics().selected_backend
}

#[test]
fn filled_rect_reports_the_span_fill_backend() {
    let mut rgba = frame(FixtureFormat::Rgba);
    let mut drawer =
        PrimitiveDrawer::new(DrawConfig::default()).with_metrics_level(CvMetricsLevel::Summary);
    drawer
        .apply(DrawArgs {
            frame: &mut rgba,
            primitives: &[filled_rect()],
        })
        .expect("draw");
    assert_eq!(drawer.metrics().counters.output_pixels_written, 64 * 8);
    assert_eq!(
        draw_backend(FixtureFormat::Rgba, DrawConfig::default()),
        packed4_fill_backend()
    );
    // Three-byte fills run on the vector layer from its fill threshold.
    assert_eq!(
        draw_backend(FixtureFormat::Rgb3, DrawConfig::default()),
        if 64 >= crate::pixels::min_vector_fill3() {
            crate::pixels::dispatched_backend()
        } else {
            CvBackendKind::ScalarSpecialized
        }
    );
    // The byte fill has its own RVV kernel.
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    assert_eq!(
        draw_backend(FixtureFormat::R8, DrawConfig::default()),
        if eidos_frame::rvv::available() {
            CvBackendKind::Rvv
        } else {
            CvBackendKind::ScalarSpecialized
        }
    );
    // So does the NEON stroke writer on AArch64.
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    assert_eq!(
        draw_backend(FixtureFormat::R8, DrawConfig::default()),
        CvBackendKind::Neon
    );
    #[cfg(not(any(
        all(feature = "rvv", target_arch = "riscv64"),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    assert_eq!(
        draw_backend(FixtureFormat::R8, DrawConfig::default()),
        CvBackendKind::ScalarSpecialized
    );
    assert_eq!(
        draw_backend(
            FixtureFormat::Rgba,
            DrawConfig {
                blend: BlendMode::Additive,
                ..DrawConfig::default()
            }
        ),
        crate::pixels::dispatched_backend()
    );
}

#[test]
fn outlines_report_scalar_even_beside_a_smaller_fill() {
    let mut frame = frame(FixtureFormat::Rgba);
    let mut drawer = PrimitiveDrawer::new(DrawConfig::default());
    drawer
        .apply(DrawArgs {
            frame: &mut frame,
            primitives: &[
                DrawPrimitive::Circle {
                    center: PointI { x: 32, y: 4 },
                    radius: 30,
                    color: Rgba8::GREEN,
                    filled: false,
                },
                DrawPrimitive::Rect {
                    rect: RectI {
                        x: 0,
                        y: 0,
                        width: 4,
                        height: 1,
                    },
                    color: Rgba8::RED,
                    filled: true,
                },
            ],
        })
        .expect("draw");
    assert_eq!(
        drawer.metrics().selected_backend,
        CvBackendKind::ScalarSpecialized
    );
}

#[test]
fn overlays_report_the_operation_id_of_their_blend() {
    for (blend, mask_id, frame_id) in [
        (
            BlendMode::Replace,
            CvOperationId::DrawMaskOverlayReplace,
            CvOperationId::DrawFrameOverlayReplace,
        ),
        (
            BlendMode::SourceOver,
            CvOperationId::DrawMaskOverlaySourceOver,
            CvOperationId::DrawFrameOverlaySourceOver,
        ),
        (
            BlendMode::Additive,
            CvOperationId::DrawMaskOverlayAdditive,
            CvOperationId::DrawFrameOverlayAdditive,
        ),
    ] {
        let config = DrawConfig {
            blend,
            ..DrawConfig::default()
        };
        let mask_overlay = MaskOverlay::new(Rgba8::RED, config);
        assert_eq!(mask_overlay.operation_id(), mask_id);
        assert_eq!(mask_overlay.metrics().operation_id, mask_id);
        let frame_overlay = FrameOverlay::new(config);
        assert_eq!(frame_overlay.operation_id(), frame_id);
        assert_eq!(frame_overlay.metrics().operation_id, frame_id);
    }
}

#[test]
fn heat_map_reports_the_colorization_backend() {
    let mut dst = frame(FixtureFormat::Rgba);
    let heatmap = HeatMapFrame::try_from_frame(frame(FixtureFormat::R8)).expect("heat map");
    let mut drawer = HeatMapDrawer::new(HeatMapStyle::default(), DrawConfig::default())
        .with_metrics_level(CvMetricsLevel::Summary);
    drawer
        .apply(HeatMapDrawArgs {
            frame: &mut dst,
            heatmap: &heatmap,
        })
        .expect("heat map");
    let metrics = drawer.metrics();
    assert_eq!(metrics.operation_id, CvOperationId::DrawHeatMap);
    // The default style colorizes on the vector layer where channels split
    // natively.
    let expected = if crate::pixels::packed_vector_route(true) {
        crate::pixels::dispatched_backend()
    } else {
        CvBackendKind::ScalarSpecialized
    };
    assert_eq!(metrics.selected_backend, expected);
    assert_eq!(metrics.counters.output_pixels_written, 64 * 8);
}
