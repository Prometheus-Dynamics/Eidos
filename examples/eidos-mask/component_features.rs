#![allow(clippy::print_stdout)]

use std::{path::PathBuf, time::Instant};

use eidos::mask;
use eidos_examples::{default_image, load_luma_frame, preview_luma_and_mask, threshold_mask};

const THRESHOLD_LEVEL: u8 = 120;
const MIN_AREA: u32 = 500;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(default_image);
    let image = load_luma_frame(&input)?;
    let mask_frame = threshold_mask(image.frame.as_frame(), THRESHOLD_LEVEL)?;
    let mut components = mask::ConnectedComponents::new();
    components.apply(mask::ConnectedComponentsArgs { mask: &mask_frame })?;
    let mut features = mask::ComponentFeatures::new();

    let start = Instant::now();
    let found = features.apply(&components, MIN_AREA);
    let operation_ms = start.elapsed().as_secs_f64() * 1_000.0;

    preview_luma_and_mask(
        "Eidos component_features",
        &image.gray,
        mask_frame.as_frame(),
    );
    println!("component_features");
    println!("input={}", input.display());
    println!("source_threshold={THRESHOLD_LEVEL}");
    println!("min_area={MIN_AREA}");
    println!("operation_ms={operation_ms:.3}");
    println!("features={}", found.len());
    if let Some(feature) = found.first() {
        println!("first_area={}", feature.area);
        println!(
            "first_centroid={:.1},{:.1}",
            feature.centroid.0, feature.centroid.1
        );
    }
    Ok(())
}
