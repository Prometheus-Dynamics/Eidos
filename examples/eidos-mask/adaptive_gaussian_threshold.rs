#![allow(clippy::print_stdout)]

use std::{path::PathBuf, time::Instant};

use eidos::mask;
use eidos_examples::{
    active_mask_pixels, default_image, load_luma_frame, new_mask, output_path,
    preview_luma_and_mask, save_mask_png,
};

const RADIUS: usize = 12;
const OFFSET: i16 = 4;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(default_image);
    let image = load_luma_frame(&input)?;
    let frame = image.frame.as_frame();
    let mut dst = new_mask(frame)?;

    let start = Instant::now();
    mask::AdaptiveGaussianThreshold::new(mask::AdaptiveThresholdConfig {
        radius: RADIUS,
        offset: OFFSET,
    })
    .apply(mask::ThresholdArgs {
        src: frame.into(),
        dst: &mut dst,
    })?;
    let operation_ms = start.elapsed().as_secs_f64() * 1_000.0;

    preview_luma_and_mask(
        "Eidos adaptive_gaussian_threshold",
        &image.gray,
        dst.as_frame(),
    );

    let output = output_path("eidos-mask", "adaptive_gaussian_threshold.png")?;
    save_mask_png(dst.as_frame(), &output)?;

    println!("adaptive_gaussian_threshold");
    println!("input={}", input.display());
    println!("size={}x{}", image.width, image.height);
    println!("radius={RADIUS}");
    println!("offset={OFFSET}");
    println!("operation_ms={operation_ms:.3}");
    println!("active_pixels={}", active_mask_pixels(dst.as_frame())?);
    println!("output={}", output.display());
    Ok(())
}
