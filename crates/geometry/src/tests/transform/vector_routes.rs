//! Vector-layer routes against scalar oracles, at every width that reaches a
//! register tail, on whichever backend this build dispatches to.
use super::*;

const PACKED_AND_LUMA: [(FixtureFormat, usize); 8] = [
    (FixtureFormat::R8, 1),
    (FixtureFormat::Grey, 1),
    (FixtureFormat::Rgb3, 3),
    (FixtureFormat::Rgb3FourCc, 3),
    (FixtureFormat::Bgr3, 3),
    (FixtureFormat::Bg24, 3),
    (FixtureFormat::Rgba, 4),
    (FixtureFormat::Bgra, 4),
];

fn vector_widths() -> impl Iterator<Item = u32> {
    (1..=70).chain([95, 96, 97, 255, 256, 257, 1000, 1921])
}

fn patterned_frame(format: FixtureFormat, width: u32, height: u32, padding: usize) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize { width, height })
        .format(format)
        .stride_padding(padding)
        .build()
        .expect("patterned frame");
    frame
        .visible_rows_mut(0)
        .expect("patterned rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data().iter_mut().enumerate() {
                // Spans the edge values 0 and 255 on every row.
                *value = (y * 101 + x * 7 + 3) as u8;
            }
        });
    frame
}

/// The backend flip and rotate-180 report for `bpp`-byte pixels.
pub(super) fn expected_reverse_backend(bpp: usize) -> CvBackendKind {
    if eidos_frame::vector::fast_channel_split() && bpp == 1 {
        vector_backend()
    } else {
        CvBackendKind::ScalarSpecialized
    }
}

pub(super) fn vector_backend() -> CvBackendKind {
    struct Probe;
    impl eidos_frame::vector::U8Kernel for Probe {
        type Output = ();
        fn run<V: eidos_frame::vector::U8x>(self) {}
    }
    eidos_frame::vector::dispatch(Probe).1
}

#[test]
fn horizontal_flip_and_rotate_180_match_pixel_reversal_at_every_register_tail() {
    for (format, bpp) in PACKED_AND_LUMA {
        for width in vector_widths() {
            // Padding 0 exercises the whole-plane span; padding 9 the rows.
            for padding in [0usize, 9] {
                let height = 3u32;
                let row_bytes = width as usize * bpp;
                let src = patterned_frame(format, width, height, padding);
                let source = visible_plane_bytes(&src, row_bytes, height as usize);
                let reversed_rows = source
                    .chunks_exact(row_bytes)
                    .map(|row| row.chunks_exact(bpp).rev().flatten().copied().collect())
                    .collect::<Vec<Vec<u8>>>();
                let context = format!("format={format:?} width={width} padding={padding}");

                let mut flipped = patterned_frame(format, width, height, padding);
                let mut flipper = FrameFlipper::new();
                flipper
                    .apply(FlipArgs {
                        src: &src,
                        dst: &mut flipped,
                        axis: FlipAxis::Horizontal,
                    })
                    .expect("horizontal flip");
                assert_eq!(
                    visible_plane_bytes(&flipped, row_bytes, height as usize),
                    reversed_rows.concat(),
                    "horizontal flip {context}"
                );

                let mut rotated = patterned_frame(format, width, height, padding);
                let mut rotator = FrameRotator::new();
                rotator
                    .apply(RotateArgs {
                        src: &src,
                        dst: &mut rotated,
                        rotation: Rotation::Rotate180,
                    })
                    .expect("rotate 180");
                let expected: Vec<u8> = reversed_rows.iter().rev().flatten().copied().collect();
                assert_eq!(
                    visible_plane_bytes(&rotated, row_bytes, height as usize),
                    expected,
                    "rotate 180 {context}"
                );

                let backend = expected_reverse_backend(bpp);
                assert_eq!(flipper.metrics().selected_backend, backend, "{context}");
                assert_eq!(rotator.metrics().selected_backend, backend, "{context}");
            }
        }
    }
}

/// Prints flip and rotate-180 timings; run with `--ignored --nocapture`.
#[test]
#[ignore]
#[allow(clippy::print_stdout)]
fn time_pixel_reversal() {
    for (width, height, samples) in [(640u32, 480u32, 400), (2160, 2880, 20)] {
        for (format, _) in PACKED_AND_LUMA {
            let src = patterned_frame(format, width, height, 0);
            let mut dst = patterned_frame(format, width, height, 0);
            let mut times = [f64::MAX; 2];
            for _ in 0..5 {
                let start = std::time::Instant::now();
                for _ in 0..samples {
                    FrameFlipper::new()
                        .apply(FlipArgs {
                            src: &src,
                            dst: &mut dst,
                            axis: FlipAxis::Horizontal,
                        })
                        .expect("flip");
                }
                times[0] = times[0].min(start.elapsed().as_secs_f64() / samples as f64);
                let start = std::time::Instant::now();
                for _ in 0..samples {
                    FrameRotator::new()
                        .apply(RotateArgs {
                            src: &src,
                            dst: &mut dst,
                            rotation: Rotation::Rotate180,
                        })
                        .expect("rotate");
                }
                times[1] = times[1].min(start.elapsed().as_secs_f64() / samples as f64);
            }
            println!(
                "{width}x{height} {format:?}: flip {:.1}us rotate180 {:.1}us",
                times[0] * 1e6,
                times[1] * 1e6
            );
        }
    }
}
