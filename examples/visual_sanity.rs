#![allow(clippy::print_stdout)]

use std::path::Path;

use eidos::{
    FrameLease,
    color::{
        BayerDemosaicAlgorithm, BayerDemosaicToRgb, ColorConvertArgs, HsvToRgbFrame, LabToRgbFrame,
        RgbToHsvFrame, RgbToLabFrame,
    },
    contour::{ContourFinder, ContourFinderArgs, ContourFinderConfig, ContourTraceAlgorithm},
    core::{
        ColorRange, ColorSpace, EidosError, FourCc, FrameLeaseCompat as _, MediaFormat, Resolution,
        Rgba8, allocate_host_frame,
    },
    draw::{ContourDrawArgs, ContourDrawer, DrawArgs, DrawConfig, DrawPrimitive, PrimitiveDrawer},
    geometry::{AffineTransform, FrameWarper, Interpolation, PointI, RectI, WarpAffineArgs},
    mask::{AdaptiveMeanThreshold, AdaptiveThresholdConfig, ThresholdArgs},
    sampling::BorderMode,
};
use eidos_examples::{new_mask, output_path, save_mask_png};
use image::{Rgb, RgbImage};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let threshold_overlay = generate_threshold_contour_fixture()?;
    let warp = generate_warp_fixture()?;
    let draw = generate_draw_overlay_fixture()?;
    let demosaic = generate_demosaic_fixture()?;
    let hsv = generate_hsv_roundtrip_fixture()?;
    let lab = generate_lab_roundtrip_fixture()?;

    for (label, path, checksum) in [
        (
            "threshold_contours",
            threshold_overlay.0,
            threshold_overlay.1,
        ),
        ("warp_affine_linear", warp.0, warp.1),
        ("draw_overlay", draw.0, draw.1),
        ("bayer_bilinear3x3", demosaic.0, demosaic.1),
        ("hsv_roundtrip", hsv.0, hsv.1),
        ("lab_roundtrip", lab.0, lab.1),
    ] {
        println!("{label}={} checksum=0x{checksum:016x}", path.display());
    }

    Ok(())
}

fn generate_threshold_contour_fixture()
-> Result<(std::path::PathBuf, u64), Box<dyn std::error::Error>> {
    let src = synthetic_luma_frame(160, 96)?;
    let mut mask = new_mask(&src)?;
    AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
        radius: 5,
        offset: 3,
    })
    .apply(ThresholdArgs {
        src: (&src).into(),
        dst: &mut mask,
    })?;

    let threshold_path = output_path("visual-sanity", "threshold_adaptive_mean.png")?;
    save_mask_png(mask.as_frame(), &threshold_path)?;

    let mut finder = ContourFinder::new(ContourFinderConfig {
        algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        ..ContourFinderConfig::default()
    });
    let contours = finder.apply(ContourFinderArgs { mask: &mask })?;
    let mut overlay = mask_to_rgb(mask.as_frame())?;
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

    let path = output_path("visual-sanity", "threshold_contours_red.png")?;
    let checksum = checksum_frame(&overlay)?;
    save_rgb_png(&overlay, &path)?;
    Ok((path, checksum))
}

fn generate_warp_fixture() -> Result<(std::path::PathBuf, u64), Box<dyn std::error::Error>> {
    let src = synthetic_luma_frame(160, 96)?;
    let mut dst = allocate_frame(FourCc::R8, 160, 96, ColorSpace::Unknown)?;
    FrameWarper::new().warp_affine(WarpAffineArgs {
        src: (&src).into(),
        dst: &mut dst,
        dst_to_src: AffineTransform::new([[1.0, 0.18, -10.0], [-0.10, 1.0, 8.0]]),
        interpolation: Interpolation::Linear,
        border: BorderMode::Clamp,
    })?;

    let path = output_path("visual-sanity", "warp_affine_linear.png")?;
    let checksum = checksum_frame(&dst)?;
    save_luma_png(&dst, &path)?;
    Ok((path, checksum))
}

fn generate_draw_overlay_fixture() -> Result<(std::path::PathBuf, u64), Box<dyn std::error::Error>>
{
    let mut frame = synthetic_rgb_frame(160, 96)?;
    let primitives = [
        DrawPrimitive::Rect {
            rect: RectI {
                x: 18,
                y: 12,
                width: 52,
                height: 32,
            },
            color: Rgba8 {
                r: 255,
                g: 64,
                b: 32,
                a: 255,
            },
            filled: false,
        },
        DrawPrimitive::Line {
            start: PointI { x: 8, y: 82 },
            end: PointI { x: 150, y: 10 },
            color: Rgba8 {
                r: 20,
                g: 220,
                b: 255,
                a: 255,
            },
        },
        DrawPrimitive::Circle {
            center: PointI { x: 112, y: 62 },
            radius: 18,
            color: Rgba8 {
                r: 255,
                g: 255,
                b: 0,
                a: 192,
            },
            filled: true,
        },
    ];
    PrimitiveDrawer::new(DrawConfig::default()).apply(DrawArgs {
        frame: &mut frame,
        primitives: &primitives,
    })?;

    let path = output_path("visual-sanity", "draw_overlay_primitives.png")?;
    let checksum = checksum_frame(&frame)?;
    save_rgb_png(&frame, &path)?;
    Ok((path, checksum))
}

fn generate_demosaic_fixture() -> Result<(std::path::PathBuf, u64), Box<dyn std::error::Error>> {
    let src = synthetic_bayer_rggb_frame(160, 96)?;
    let mut dst = allocate_frame(FourCc::RGB3, 160, 96, ColorSpace::Srgb)?;
    BayerDemosaicToRgb::new_with_algorithm(BayerDemosaicAlgorithm::Bilinear3x3).apply(
        ColorConvertArgs {
            src: (&src).into(),
            dst: &mut dst,
        },
    )?;

    let path = output_path("visual-sanity", "bayer_rggb_bilinear3x3.png")?;
    let checksum = checksum_frame(&dst)?;
    save_rgb_png(&dst, &path)?;
    Ok((path, checksum))
}

fn generate_hsv_roundtrip_fixture() -> Result<(std::path::PathBuf, u64), Box<dyn std::error::Error>>
{
    let src = synthetic_rgba_frame(160, 96)?;
    let mut hsv = allocate_frame(FourCc::RGBA, 160, 96, ColorSpace::Srgb)?;
    let mut roundtrip = allocate_frame(FourCc::RGBA, 160, 96, ColorSpace::Srgb)?;
    RgbToHsvFrame::new().apply(ColorConvertArgs {
        src: (&src).into(),
        dst: &mut hsv,
    })?;
    HsvToRgbFrame::new().apply(ColorConvertArgs {
        src: (&hsv).into(),
        dst: &mut roundtrip,
    })?;

    let path = output_path("visual-sanity", "hsv_roundtrip_rgba.png")?;
    let checksum = checksum_frame(&roundtrip)?;
    save_rgb_png(&roundtrip, &path)?;
    Ok((path, checksum))
}

fn generate_lab_roundtrip_fixture() -> Result<(std::path::PathBuf, u64), Box<dyn std::error::Error>>
{
    let src = synthetic_rgba_frame(160, 96)?;
    let mut lab = allocate_frame(FourCc::RGBA, 160, 96, ColorSpace::Srgb)?;
    let mut roundtrip = allocate_frame(FourCc::RGBA, 160, 96, ColorSpace::Srgb)?;
    RgbToLabFrame::new().apply(ColorConvertArgs {
        src: (&src).into(),
        dst: &mut lab,
    })?;
    LabToRgbFrame::new().apply(ColorConvertArgs {
        src: (&lab).into(),
        dst: &mut roundtrip,
    })?;

    let path = output_path("visual-sanity", "lab_roundtrip_rgba.png")?;
    let checksum = checksum_frame(&roundtrip)?;
    save_rgb_png(&roundtrip, &path)?;
    Ok((path, checksum))
}

fn allocate_frame(
    fourcc: FourCc,
    width: u32,
    height: u32,
    color_space: ColorSpace,
) -> Result<FrameLease, EidosError> {
    let resolution = Resolution::new(width, height).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "visual sanity dimensions must be non-zero",
    })?;
    allocate_host_frame(
        MediaFormat::new(fourcc, resolution, color_space, ColorRange::Unknown),
        0,
        None,
        None,
    )
}

fn synthetic_luma_frame(width: u32, height: u32) -> Result<FrameLease, EidosError> {
    let mut frame = allocate_frame(FourCc::R8, width, height, ColorSpace::Unknown)?;
    fill_luma_pattern(&mut frame)?;
    Ok(frame)
}

fn synthetic_rgb_frame(width: u32, height: u32) -> Result<FrameLease, EidosError> {
    let mut frame = allocate_frame(FourCc::RGB3, width, height, ColorSpace::Srgb)?;
    fill_rgb_pattern(&mut frame, 3)?;
    Ok(frame)
}

fn synthetic_rgba_frame(width: u32, height: u32) -> Result<FrameLease, EidosError> {
    let mut frame = allocate_frame(FourCc::RGBA, width, height, ColorSpace::Srgb)?;
    fill_rgb_pattern(&mut frame, 4)?;
    Ok(frame)
}

fn synthetic_bayer_rggb_frame(width: u32, height: u32) -> Result<FrameLease, EidosError> {
    let mut frame = allocate_frame(FourCc::RGGB, width, height, ColorSpace::Unknown)?;
    let shape = frame.plane_shape(0)?;
    frame.visible_rows_mut(0)?.for_each_row_mut(|y, mut row| {
        for x in 0..shape.width {
            let red = (x * 255 / shape.width.max(1)) as u8;
            let green = ((x + y) * 255 / (shape.width + shape.height).max(1)) as u8;
            let blue = (y * 255 / shape.height.max(1)) as u8;
            row.data()[x] = match (y % 2, x % 2) {
                (0, 0) => red,
                (1, 1) => blue,
                _ => green,
            };
        }
    });
    Ok(frame)
}

fn fill_luma_pattern(frame: &mut FrameLease) -> Result<(), EidosError> {
    let shape = frame.plane_shape(0)?;
    frame.visible_rows_mut(0)?.for_each_row_mut(|y, mut row| {
        for x in 0..shape.width {
            let gradient = (x * 180 / shape.width.max(1) + y * 75 / shape.height.max(1)) as u8;
            let checker = if ((x / 12) + (y / 12)) % 2 == 0 {
                42
            } else {
                0
            };
            row.data()[x] = gradient.saturating_add(checker);
        }
    });
    Ok(())
}

fn fill_rgb_pattern(frame: &mut FrameLease, bpp: usize) -> Result<(), EidosError> {
    let shape = frame.plane_shape(0)?;
    frame.visible_rows_mut(0)?.for_each_row_mut(|y, mut row| {
        for (x, pixel) in row
            .data()
            .chunks_exact_mut(bpp)
            .take(shape.width)
            .enumerate()
        {
            pixel[0] = (x * 255 / shape.width.max(1)) as u8;
            pixel[1] = (y * 255 / shape.height.max(1)) as u8;
            pixel[2] = ((x + y) * 255 / (shape.width + shape.height).max(1)) as u8;
            if bpp == 4 {
                pixel[3] = 255;
            }
        }
    });
    Ok(())
}

fn mask_to_rgb(mask: &FrameLease) -> Result<FrameLease, EidosError> {
    let shape = mask.plane_shape(0)?;
    let mut rgb = allocate_frame(
        FourCc::RGB3,
        shape.width as u32,
        shape.height as u32,
        ColorSpace::Srgb,
    )?;
    let mask_rows = mask.visible_rows(0)?;
    let mut rgb_rows = rgb.visible_rows_mut(0)?;
    rgb_rows.for_each_row_mut(|y, mut dst_row| {
        let Some(mask_row) = mask_rows.row(y) else {
            return;
        };
        for (pixel, value) in dst_row
            .data()
            .as_chunks_mut::<3>()
            .0
            .iter_mut()
            .take(shape.width)
            .zip(mask_row.data().iter().copied())
        {
            pixel.fill(value);
        }
    });
    Ok(rgb)
}

fn save_luma_png(frame: &FrameLease, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let shape = frame.plane_shape(0)?;
    let mut image = image::GrayImage::new(shape.width as u32, shape.height as u32);
    for (y, row) in frame.visible_rows(0)?.iter().take(shape.height).enumerate() {
        for (x, value) in row.data().iter().take(shape.width).enumerate() {
            image.put_pixel(x as u32, y as u32, image::Luma([*value]));
        }
    }
    image.save(path)?;
    Ok(())
}

fn save_rgb_png(frame: &FrameLease, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let descriptor = frame.descriptor();
    let bpp = match descriptor.fourcc {
        FourCc::RGB3 | FourCc::BGR3 | FourCc::RG24 | FourCc::BG24 => 3,
        FourCc::RGBA | FourCc::BGRA => 4,
        fourcc => {
            return Err(Box::new(EidosError::UnsupportedFormat { fourcc }));
        }
    };
    let shape = frame.plane_shape(0)?;
    let mut image = RgbImage::new(shape.width as u32, shape.height as u32);
    for (y, row) in frame.visible_rows(0)?.iter().take(shape.height).enumerate() {
        for (x, pixel) in row.data().chunks_exact(bpp).take(shape.width).enumerate() {
            let rgb = match descriptor.fourcc {
                FourCc::BGR3 | FourCc::BG24 | FourCc::BGRA => Rgb([pixel[2], pixel[1], pixel[0]]),
                _ => Rgb([pixel[0], pixel[1], pixel[2]]),
            };
            image.put_pixel(x as u32, y as u32, rgb);
        }
    }
    image.save(path)?;
    Ok(())
}

fn checksum_frame(frame: &FrameLease) -> Result<u64, EidosError> {
    let mut hash = 0xcbf29ce484222325u64;
    let shape = frame.plane_shape(0)?;
    for row in frame.visible_rows(0)?.iter().take(shape.height) {
        for byte in row.data() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    Ok(hash)
}
