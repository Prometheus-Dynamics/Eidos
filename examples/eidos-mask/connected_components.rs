#![allow(clippy::print_stdout)]

use std::{path::PathBuf, time::Instant};

use eidos::mask;
use eidos_examples::{
    active_mask_pixels, default_image, load_luma_frame, output_path, preview_luma_and_mask,
    save_mask_png, threshold_mask,
};

const THRESHOLD_LEVEL: u8 = 120;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(default_image);
    let image = load_luma_frame(&input)?;
    let mask_frame = threshold_mask(image.frame.as_frame(), THRESHOLD_LEVEL)?;
    let mut components = mask::ConnectedComponents::new();

    let start = Instant::now();
    let found = components
        .apply(mask::ConnectedComponentsArgs { mask: &mask_frame })?
        .clone();
    let operation_ms = start.elapsed().as_secs_f64() * 1_000.0;

    preview_luma_and_mask(
        "Eidos connected_components",
        &image.gray,
        mask_frame.as_frame(),
    );
    let output = output_path("eidos-mask", "connected_components.png")?;
    save_mask_png(mask_frame.as_frame(), &output)?;

    println!("connected_components");
    println!("input={}", input.display());
    println!("source_threshold={THRESHOLD_LEVEL}");
    println!("operation_ms={operation_ms:.3}");
    println!("components={}", found.items.len());
    println!(
        "active_pixels={}",
        active_mask_pixels(mask_frame.as_frame())?
    );
    println!("output={}", output.display());
    Ok(())
}
