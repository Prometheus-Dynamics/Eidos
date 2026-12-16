#![allow(clippy::print_stdout)]

use std::{path::PathBuf, time::Instant};

use eidos::mask;
use eidos_examples::{
    active_mask_pixels, default_image, load_luma_frame, new_mask, output_path,
    preview_luma_and_mask, save_mask_png,
};

const LOW: u8 = 80;
const HIGH: u8 = 150;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(default_image);
    let image = load_luma_frame(&input)?;
    let frame = image.frame.as_frame();
    let mut dst = new_mask(frame)?;

    let start = Instant::now();
    mask::HysteresisThreshold::new(mask::HysteresisThresholdConfig {
        low: LOW,
        high: HIGH,
    })
    .apply(mask::ThresholdArgs {
        src: frame.into(),
        dst: &mut dst,
    })?;
    let operation_ms = start.elapsed().as_secs_f64() * 1_000.0;

    preview_luma_and_mask("Eidos hysteresis_threshold", &image.gray, dst.as_frame());

    let output = output_path("eidos-mask", "hysteresis_threshold.png")?;
    save_mask_png(dst.as_frame(), &output)?;

    println!("hysteresis_threshold");
    println!("input={}", input.display());
    println!("size={}x{}", image.width, image.height);
    println!("low={LOW}");
    println!("high={HIGH}");
    println!("operation_ms={operation_ms:.3}");
    println!("active_pixels={}", active_mask_pixels(dst.as_frame())?);
    println!("output={}", output.display());
    Ok(())
}
