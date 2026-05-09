#![allow(clippy::print_stdout)]

use std::{path::PathBuf, time::Instant};

use eidos::mask;
use eidos_examples::{
    active_mask_pixels, default_image, load_luma_frame, output_path, preview_luma_and_mask,
    save_mask_png, threshold_mask,
};

const THRESHOLD_LEVEL: u8 = 120;
const MIN_AREA: u32 = 500;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(default_image);
    let image = load_luma_frame(&input)?;
    let mut mask_frame = threshold_mask(image.frame.as_frame(), THRESHOLD_LEVEL)?;
    let mut components = mask::ConnectedComponents::new();
    components.apply(mask::ConnectedComponentsArgs { mask: &mask_frame })?;

    let start = Instant::now();
    components.filter_mask(
        mask::ComponentFilterConfig {
            min_area: Some(MIN_AREA),
            ..mask::ComponentFilterConfig::default()
        },
        mask::ComponentFilterArgs {
            mask: &mut mask_frame,
        },
    )?;
    let operation_ms = start.elapsed().as_secs_f64() * 1_000.0;

    preview_luma_and_mask("Eidos component_filter", &image.gray, mask_frame.as_frame());
    let output = output_path("eidos-mask", "component_filter.png")?;
    save_mask_png(mask_frame.as_frame(), &output)?;

    println!("component_filter");
    println!("input={}", input.display());
    println!("source_threshold={THRESHOLD_LEVEL}");
    println!("min_area={MIN_AREA}");
    println!("operation_ms={operation_ms:.3}");
    println!(
        "active_pixels={}",
        active_mask_pixels(mask_frame.as_frame())?
    );
    println!("output={}", output.display());
    Ok(())
}
