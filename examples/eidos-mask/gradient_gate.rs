#![allow(clippy::print_stdout)]

use std::{path::PathBuf, time::Instant};

use eidos::mask;
use eidos_examples::{
    active_mask_pixels, default_image, load_luma_frame, output_path, preview_luma_and_mask,
    save_mask_png, threshold_mask,
};

const THRESHOLD_LEVEL: u8 = 120;
const RADIUS: usize = 1;
const MIN_GRADIENT: u8 = 255;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(default_image);
    let image = load_luma_frame(&input)?;
    let gray = image.frame.as_frame();
    let mut mask_frame = threshold_mask(gray, THRESHOLD_LEVEL)?;

    let start = Instant::now();
    mask::GradientGate::new(mask::GradientGateConfig {
        radius: RADIUS,
        min_gradient: MIN_GRADIENT,
    })
    .apply(mask::GradientGateArgs {
        mask: &mut mask_frame,
        gray: gray.into(),
    })?;
    let operation_ms = start.elapsed().as_secs_f64() * 1_000.0;

    preview_luma_and_mask("Eidos gradient_gate", &image.gray, mask_frame.as_frame());
    let output = output_path("eidos-mask", "gradient_gate.png")?;
    save_mask_png(mask_frame.as_frame(), &output)?;

    println!("gradient_gate");
    println!("input={}", input.display());
    println!("source_threshold={THRESHOLD_LEVEL}");
    println!("radius={RADIUS}");
    println!("min_gradient={MIN_GRADIENT}");
    println!("operation_ms={operation_ms:.3}");
    println!(
        "active_pixels={}",
        active_mask_pixels(mask_frame.as_frame())?
    );
    println!("output={}", output.display());
    Ok(())
}
