#![allow(clippy::print_stdout)]

use std::{path::PathBuf, time::Instant};

use eidos::mask;
use eidos_examples::{
    active_mask_pixels, default_image, load_luma_frame, output_path, preview_luma_and_mask,
    save_mask_png, threshold_mask,
};

const THRESHOLD_LEVEL: u8 = 120;
const FILL: u8 = 0;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(default_image);
    let image = load_luma_frame(&input)?;
    let mut mask_frame = threshold_mask(image.frame.as_frame(), THRESHOLD_LEVEL)?;
    let seed_x = image.width / 2;
    let seed_y = image.height / 2;

    let start = Instant::now();
    let filled = mask::SeededFloodFill::new(mask::SeededFloodFillConfig { fill: FILL }).apply(
        mask::SeededFloodFillArgs {
            mask: &mut mask_frame,
            seed_x,
            seed_y,
        },
    )?;
    let operation_ms = start.elapsed().as_secs_f64() * 1_000.0;

    preview_luma_and_mask(
        "Eidos seeded_flood_fill",
        &image.gray,
        mask_frame.as_frame(),
    );
    let output = output_path("eidos-mask", "seeded_flood_fill.png")?;
    save_mask_png(mask_frame.as_frame(), &output)?;

    println!("seeded_flood_fill");
    println!("input={}", input.display());
    println!("source_threshold={THRESHOLD_LEVEL}");
    println!("seed={seed_x},{seed_y}");
    println!("fill={FILL}");
    println!("filled_pixels={filled}");
    println!("operation_ms={operation_ms:.3}");
    println!(
        "active_pixels={}",
        active_mask_pixels(mask_frame.as_frame())?
    );
    println!("output={}", output.display());
    Ok(())
}
