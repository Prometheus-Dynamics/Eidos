//! Row-parallel overlays against a one-thread pool: output, stride padding
//! included, must match byte for byte and report the executor that ran.

use super::*;
use eidos_core::FrameLeaseCompat as _;
use eidos_core::{
    CvInstrumentedOp, CvMetricsLevel, CvParallelismKind, FrameLease, HeatMapFrame, MaskFrame,
    OverlayFrame,
};
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};

// Odd widths leave vector tails. Every frame is above the two-worker gate
// and, three-byte frames included, above the bandwidth-bound overlays'
// total-size gate (512 KiB: 509 x 352 x 3 is 537 KB), so the two-worker
// run is a Rayon run off AArch64 and its bytes are compared with serial's.
const WIDTH: u32 = 509;
const HEIGHT: u32 = 352;
const PADDING: usize = 7;

const PACKED: [FixtureFormat; 6] = [
    FixtureFormat::Rgb3,
    FixtureFormat::Rgb3FourCc,
    FixtureFormat::Bgr3,
    FixtureFormat::Bg24,
    FixtureFormat::Rgba,
    FixtureFormat::Bgra,
];

const BLENDS: [BlendMode; 3] = [
    BlendMode::Replace,
    BlendMode::SourceOver,
    BlendMode::Additive,
];

fn noise(format: FixtureFormat, seed: u32) -> FrameLease {
    FrameFixture::new(FixtureSize {
        width: WIDTH,
        height: HEIGHT,
    })
    .format(format)
    .stride_padding(PADDING)
    .pattern(FixturePattern::DeterministicNoise {
        seed,
        low: 0,
        high: 255,
    })
    .build()
    .expect("frame")
}

fn plane(frame: &FrameLease) -> Vec<u8> {
    frame.planes().pop().expect("plane").data().to_vec()
}

fn config(blend: BlendMode) -> DrawConfig {
    DrawConfig {
        blend,
        ..DrawConfig::default()
    }
}

/// Runs `draw` on a fresh `format` frame serially and on two workers and
/// checks both wrote the same bytes, on the executor each reports.
fn assert_parallel_matches<O: CvInstrumentedOp>(
    format: FixtureFormat,
    what: &str,
    draw: impl Fn(&mut FrameLease) -> O + Send + Sync,
) {
    let [(serial, serial_kind), (parallel, parallel_kind)] = [1, 2].map(|threads| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .expect("pool")
            .install(|| {
                let mut frame = noise(format, 3);
                let op = draw(&mut frame);
                (plane(&frame), op.metrics().selected_parallelism)
            })
    });
    assert_eq!(serial_kind, CvParallelismKind::Serial, "{what} serial");
    // Overlays take the bandwidth-bound gate, which AArch64 keeps serial at
    // this size; label maps run on Rayon everywhere. Three-byte frame
    // overlays are copies or saturating adds and stay serial everywhere.
    let three_byte_frame = what.starts_with("frame")
        && matches!(
            format,
            FixtureFormat::Rgb3
                | FixtureFormat::Rgb3FourCc
                | FixtureFormat::Bgr3
                | FixtureFormat::Bg24
        );
    let expected =
        if three_byte_frame || (cfg!(target_arch = "aarch64") && !what.starts_with("labels")) {
            CvParallelismKind::Serial
        } else {
            CvParallelismKind::Rayon
        };
    assert_eq!(parallel_kind, expected, "{what} parallel");
    assert!(serial == parallel, "{what} output differs");
}

#[test]
fn overlay_rayon_rows_match_serial_rows() {
    let mask = MaskFrame::try_from_frame(noise(FixtureFormat::R8, 5)).expect("mask");
    let heat = HeatMapFrame::try_from_frame(noise(FixtureFormat::R8, 7)).expect("heat map");
    let labels: Vec<u32> = (0..WIDTH * HEIGHT)
        .map(|index| {
            if index % 7 == 0 {
                0
            } else {
                index.wrapping_mul(2_654_435_761)
            }
        })
        .collect();
    for format in PACKED {
        let overlay = OverlayFrame::try_from_frame(noise(format, 9)).expect("overlay");
        for blend in BLENDS {
            for color in [
                Rgba8 {
                    r: 250,
                    g: 10,
                    b: 90,
                    a: 128,
                },
                Rgba8 {
                    r: 1,
                    g: 200,
                    b: 3,
                    a: 255,
                },
            ] {
                assert_parallel_matches(format, &format!("mask {format:?} {blend:?}"), |frame| {
                    let mut op = MaskOverlay::new(color, config(blend))
                        .with_metrics_level(CvMetricsLevel::Summary);
                    op.apply(MaskOverlayArgs { frame, mask: &mask })
                        .expect("mask overlay");
                    op
                });
            }
            assert_parallel_matches(format, &format!("frame {format:?} {blend:?}"), |dst| {
                let mut op =
                    FrameOverlay::new(config(blend)).with_metrics_level(CvMetricsLevel::Summary);
                op.apply(FrameOverlayArgs { src: &overlay, dst })
                    .expect("frame overlay");
                op
            });
            for style in [
                HeatMapStyle::default(),
                HeatMapStyle {
                    color_map: HeatMapColorMap::Grayscale,
                    min_value: 30,
                    max_value: 200,
                    alpha: 90,
                },
            ] {
                assert_parallel_matches(format, &format!("heat {format:?} {blend:?}"), |frame| {
                    let mut op = HeatMapDrawer::new(style, config(blend))
                        .with_metrics_level(CvMetricsLevel::Summary);
                    op.apply(HeatMapDrawArgs {
                        frame,
                        heatmap: &heat,
                    })
                    .expect("heat map");
                    op
                });
            }
            for background in [
                None,
                Some(Rgba8 {
                    r: 5,
                    g: 6,
                    b: 7,
                    a: 200,
                }),
            ] {
                let style = LabelMapStyle {
                    background,
                    alpha: 170,
                };
                assert_parallel_matches(format, &format!("labels {format:?} {blend:?}"), |frame| {
                    let mut op = LabelMapDrawer::new(style, config(blend))
                        .with_metrics_level(CvMetricsLevel::Summary);
                    op.apply(LabelMapDrawArgs {
                        frame,
                        labels: LabelMapView {
                            labels: &labels,
                            width: WIDTH,
                            height: HEIGHT,
                        },
                    })
                    .expect("label map");
                    op
                });
            }
        }
    }
}
