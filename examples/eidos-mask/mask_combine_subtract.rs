#![allow(clippy::print_stdout)]

use std::{
    path::{Path, PathBuf},
    time::Instant,
};

use eidos::{FrameLease, MaskFrame, core::EidosError, frame, mask};
use eidos_examples::{default_image, load_luma_frame, preview_luma_and_mask};
use image::GrayImage;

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
    let output = output_path("mask_combine_subtract.png")?;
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

fn threshold_mask(src: &FrameLease, level: u8) -> Result<MaskFrame, EidosError> {
    let mut dst = new_mask(src)?;
    mask::ThresholdLuma::new(mask::ThresholdConfig { level })
        .apply(mask::ThresholdArgs { src, dst: &mut dst })?;
    Ok(dst)
}

fn new_mask(src: &FrameLease) -> Result<MaskFrame, EidosError> {
    frame::allocate_mask_like(frame::AllocateMaskLike {
        src,
        timestamp: 0,
        stride_alignment: None,
        plane_alignment: None,
    })
}

fn active_mask_pixels(frame: &FrameLease) -> Result<usize, EidosError> {
    let mut active = 0usize;
    let shape = frame.plane_shape(0)?;
    for row in frame.visible_rows(0)?.iter().take(shape.height) {
        active += row.data().iter().filter(|value| **value != 0).count();
    }
    Ok(active)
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
