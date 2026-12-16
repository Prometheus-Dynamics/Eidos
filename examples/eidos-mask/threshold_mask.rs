#![allow(clippy::print_stdout)]

use std::time::Instant;

use eidos::{MaskFrame, core::FrameLeaseCompat as _, mask};
use eidos_examples::{output_path, save_mask_png};
use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()?;
    let mut dst: MaskFrame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .build_mask()?;

    let mut threshold = mask::ThresholdLuma::new(mask::ThresholdConfig { level: 2 });
    let start = Instant::now();
    threshold.apply(mask::ThresholdArgs {
        src: (&frame).into(),
        dst: &mut dst,
    })?;
    let operation_ms = start.elapsed().as_secs_f64() * 1_000.0;

    let plane = dst.as_frame().planes().pop().expect("mask plane");
    let active = plane
        .data()
        .iter()
        .take(8)
        .filter(|value| **value != 0)
        .count();
    let output = output_path("eidos-mask", "threshold_mask.png")?;
    save_mask_png(dst.as_frame(), &output)?;
    println!("active mask pixels: {active}");
    println!("operation_ms={operation_ms:.3}");
    println!("output={}", output.display());
    Ok(())
}
