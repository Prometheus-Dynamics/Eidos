//! Per-call cost of the transform facades on tiny and VGA frames; run with
//! `--release -- --ignored --nocapture`.

use super::*;
use std::time::Instant;

fn best_ns(iterations: u32, mut run: impl FnMut()) -> f64 {
    let mut best = f64::MAX;
    for _ in 0..5 {
        let start = Instant::now();
        for _ in 0..iterations {
            run();
        }
        best = best.min(start.elapsed().as_secs_f64() * 1e9 / f64::from(iterations));
    }
    best
}

#[test]
#[ignore = "timing; run with --ignored --nocapture in release"]
#[allow(clippy::print_stdout)]
fn time_transform_call_overhead() {
    for (format, label) in [
        (FixtureFormat::R8, "R8"),
        (FixtureFormat::Rgb3, "RGB3"),
        (FixtureFormat::Rgba, "RGBA"),
    ] {
        for (width, height) in [(8u32, 8u32), (640, 480)] {
            let src = FrameFixture::new(FixtureSize { width, height })
                .format(format)
                .pattern(FixturePattern::DeterministicNoise {
                    seed: 1,
                    low: 0,
                    high: 255,
                })
                .build()
                .expect("src");
            let fourcc = src.descriptor().fourcc;
            let iterations = if width == 8 { 20_000 } else { 200 };
            let mut half = eidos_frame::allocate(fourcc, width / 2, height / 2).expect("half");
            let mut same = eidos_frame::allocate(fourcc, width, height).expect("same");
            let mut turned = eidos_frame::allocate(fourcc, height, width).expect("turned");
            let mut cropper = FrameCropper::new();
            let crop = best_ns(iterations, || {
                cropper
                    .apply(CropArgs {
                        src: (&src).into(),
                        dst: &mut half,
                        rect: RectI {
                            x: (width / 4) as i32,
                            y: (height / 4) as i32,
                            width: width / 2,
                            height: height / 2,
                        },
                    })
                    .expect("crop");
            });
            let mut flipper = FrameFlipper::new();
            let flip = best_ns(iterations, || {
                flipper
                    .apply(FlipArgs {
                        src: (&src).into(),
                        dst: &mut same,
                        axis: FlipAxis::Vertical,
                    })
                    .expect("flip");
            });
            let mut rotator = FrameRotator::new();
            let rotate = best_ns(iterations, || {
                rotator
                    .apply(RotateArgs {
                        src: (&src).into(),
                        dst: &mut turned,
                        rotation: Rotation::Rotate270,
                    })
                    .expect("rotate");
            });
            let mut resizer = NearestResizer::new();
            let area = best_ns(iterations, || {
                resizer
                    .apply(ResizeArgs {
                        src: (&src).into(),
                        dst: &mut half,
                        interpolation: Interpolation::Area,
                    })
                    .expect("area");
            });
            println!(
                "{label} {width}x{height}: crop {crop:.0} ns, flip-v {flip:.0} ns, rotate-270 {rotate:.0} ns, area-half {area:.0} ns"
            );
        }
    }
}
