#![allow(clippy::print_stdout)]

use std::{path::PathBuf, time::Instant};

use eidos::mask;
use eidos_examples::{
    active_mask_pixels, default_image, load_luma_frame, new_mask_dims, output_path,
    preview_luma_and_mask, save_mask_png, threshold_mask,
};

const THRESHOLD_LEVEL: u8 = 120;
const FACTOR: u32 = 4;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(default_image);
    let image = load_luma_frame(&input)?;
    let src = threshold_mask(image.frame.as_frame(), THRESHOLD_LEVEL)?;
    let mut dst = new_mask_dims(
        (image.width / FACTOR).max(1),
        (image.height / FACTOR).max(1),
    )?;

    let start = Instant::now();
    mask::MaskDownscale::new(mask::MaskDownscaleConfig { factor: FACTOR }).apply(
        mask::MaskDownscaleArgs {
            src: &src,
            dst: &mut dst,
        },
    )?;
    let operation_ms = start.elapsed().as_secs_f64() * 1_000.0;

    preview_luma_and_mask("Eidos mask_downscale", &image.gray, dst.as_frame());
    let output = output_path("eidos-mask", "mask_downscale.png")?;
    save_mask_png(dst.as_frame(), &output)?;

    println!("mask_downscale");
    println!("input={}", input.display());
    println!("source_threshold={THRESHOLD_LEVEL}");
    println!("factor={FACTOR}");
    println!("operation_ms={operation_ms:.3}");
    println!("active_pixels={}", active_mask_pixels(dst.as_frame())?);
    println!("output={}", output.display());
    Ok(())
}
