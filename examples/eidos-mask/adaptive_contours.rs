#![allow(clippy::print_stdout)]

use std::path::{Path, PathBuf};

use eidos::{
    FrameLease,
    contour::{ContourFinder, ContourFinderArgs, ContourFinderConfig, ContourTraceAlgorithm},
    core::{
        ColorRange, ColorSpace, EidosError, FourCc, FrameLeaseCompat as _, MediaFormat, Resolution,
        Rgba8, allocate_host_frame,
    },
    draw::{ContourDrawArgs, ContourDrawer, DrawConfig},
    mask,
};
use eidos_examples::{default_image, load_luma_frame, new_mask, output_path, save_mask_png};
use image::{Rgb, RgbImage};

const RADIUS: usize = 12;
const OFFSET: i16 = 4;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(default_image);
    let loaded = load_luma_frame(&input)?;
    let src = loaded.frame.as_frame();

    let mut mask_frame = new_mask(src)?;
    mask::AdaptiveMeanThreshold::new(mask::AdaptiveThresholdConfig {
        radius: RADIUS,
        offset: OFFSET,
    })
    .apply(mask::ThresholdArgs {
        src: src.into(),
        dst: &mut mask_frame,
    })?;

    let threshold_path = output_path("eidos-mask", "myra_adaptive_mean_threshold.png")?;
    save_mask_png(mask_frame.as_frame(), &threshold_path)?;

    let mut finder = ContourFinder::new(ContourFinderConfig {
        algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        ..ContourFinderConfig::default()
    });
    let contours = finder.apply(ContourFinderArgs { mask: &mask_frame })?;
    let contour_count = contours.items.len();
    let point_count: usize = contours
        .items
        .iter()
        .map(|contour| contour.points.len())
        .sum();

    let mut overlay = mask_to_rgb_frame(mask_frame.as_frame())?;
    ContourDrawer::new(
        Rgba8 {
            r: 255,
            g: 0,
            b: 0,
            a: 255,
        },
        DrawConfig::default(),
    )
    .apply(ContourDrawArgs {
        frame: &mut overlay,
        contours,
    })?;

    let contour_path = output_path(
        "eidos-mask",
        "myra_adaptive_mean_suzuki_abe_contours_red.png",
    )?;
    save_rgb_png(&overlay, &contour_path)?;

    println!("input={}", input.display());
    println!("adaptive_threshold={}", threshold_path.display());
    println!("contours_overlay={}", contour_path.display());
    println!("algorithm=adaptive_mean_threshold radius={RADIUS} offset={OFFSET}");
    println!("contour_algorithm=suzuki_abe_ccomp_border_following");
    println!("contours={contour_count} contour_points={point_count}");
    Ok(())
}

fn mask_to_rgb_frame(mask: &FrameLease) -> Result<FrameLease, EidosError> {
    let shape = mask.plane_shape(0)?;
    let resolution = Resolution::new(shape.width as u32, shape.height as u32).ok_or(
        EidosError::InvalidFrameDescriptor {
            reason: "mask dimensions must be non-zero",
        },
    )?;
    let format = MediaFormat::new(
        FourCc::RGB3,
        resolution,
        ColorSpace::Srgb,
        ColorRange::Unknown,
    );
    let mut rgb = allocate_host_frame(format, 0, None, None)?;

    let mask_rows = mask.visible_rows(0)?;
    let mut rgb_rows = rgb.visible_rows_mut(0)?;
    rgb_rows.for_each_row_mut(|y, mut dst_row| {
        let Some(mask_row) = mask_rows.row(y) else {
            return;
        };
        let src = mask_row.data();
        for (pixel, value) in dst_row
            .data()
            .as_chunks_mut::<3>()
            .0
            .iter_mut()
            .take(shape.width)
            .zip(src.iter().copied())
        {
            pixel.fill(value);
        }
    });

    Ok(rgb)
}

fn save_rgb_png(frame: &FrameLease, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let shape = frame.plane_shape(0)?;
    let mut image = RgbImage::new(shape.width as u32, shape.height as u32);
    for (y, row) in frame.visible_rows(0)?.iter().take(shape.height).enumerate() {
        for (x, pixel) in row
            .data()
            .as_chunks::<3>()
            .0
            .iter()
            .take(shape.width)
            .enumerate()
        {
            image.put_pixel(x as u32, y as u32, Rgb([pixel[0], pixel[1], pixel[2]]));
        }
    }
    image.save(path)?;
    Ok(())
}
