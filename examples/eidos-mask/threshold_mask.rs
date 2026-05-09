#![allow(clippy::print_stdout)]

use std::path::{Path, PathBuf};
use std::time::Instant;

use eidos::{FrameLease, MaskFrame, mask};
use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture};
use image::GrayImage;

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
        src: &frame,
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
    let output = output_path("threshold_mask.png")?;
    save_mask_png(dst.as_frame(), &output)?;
    println!("active mask pixels: {active}");
    println!("operation_ms={operation_ms:.3}");
    println!("output={}", output.display());
    Ok(())
}

fn output_path(name: &str) -> Result<PathBuf, std::io::Error> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("output")
        .join("eidos-mask")
        .join(name);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    Ok(path)
}

fn save_mask_png(frame: &FrameLease, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let shape = frame.plane_shape(0)?;
    let mut image = GrayImage::new(shape.width as u32, shape.height as u32);
    for (y, row) in frame.visible_rows(0)?.iter().take(shape.height).enumerate() {
        for (x, value) in row.data().iter().take(shape.width).enumerate() {
            image.put_pixel(x as u32, y as u32, image::Luma([*value]));
        }
    }
    image.save(path)?;
    Ok(())
}
