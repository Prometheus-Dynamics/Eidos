#![allow(clippy::print_stdout)]

use std::{path::PathBuf, time::Instant};

use eidos::mask;
use eidos_examples::{
    active_mask_pixels, default_image, load_luma_frame, new_mask, output_path,
    preview_luma_and_mask, save_mask_png, threshold_mask,
};

const LOW_THRESHOLD: u8 = 90;
const HIGH_THRESHOLD: u8 = 160;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(default_image);
    let image = load_luma_frame(&input)?;
    let frame = image.frame.as_frame();
    let lhs = threshold_mask(frame, LOW_THRESHOLD)?;
    let rhs = threshold_mask(frame, HIGH_THRESHOLD)?;
    let mut dst = new_mask(frame)?;

    let start = Instant::now();
    mask::MaskCombine::new(mask::MaskCombineOp::Subtract).apply(mask::MaskCombineArgs {
        lhs: &lhs,
        rhs: &rhs,
        dst: &mut dst,
    })?;
    let operation_ms = start.elapsed().as_secs_f64() * 1_000.0;

    preview_luma_and_mask("Eidos mask_combine_subtract", &image.gray, dst.as_frame());
    let output = output_path("eidos-mask", "mask_combine_subtract.png")?;
    save_mask_png(dst.as_frame(), &output)?;

    println!("mask_combine_subtract");
    println!("input={}", input.display());
    println!("size={}x{}", image.width, image.height);
    println!("lhs_threshold={LOW_THRESHOLD}");
    println!("rhs_threshold={HIGH_THRESHOLD}");
    println!("operation_ms={operation_ms:.3}");
    println!("active_pixels={}", active_mask_pixels(dst.as_frame())?);
    println!("output={}", output.display());
    Ok(())
}
