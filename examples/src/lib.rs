use std::path::{Path, PathBuf};

use eidos::{
    FrameLease, MaskFrame,
    core::{EidosError, FourCc, FrameLeaseCompat as _, LumaFrame},
    frame, mask,
};
use image::{GrayImage, Luma};

pub struct LoadedLuma {
    pub frame: LumaFrame,
    pub gray: GrayImage,
    pub width: u32,
    pub height: u32,
}

pub fn default_image() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../Myra.jpg")
}

pub fn load_luma_frame(path: &Path) -> Result<LoadedLuma, Box<dyn std::error::Error>> {
    let gray = if path.is_file() {
        image::open(path)?.into_luma8()
    } else {
        generate_gradient_image(320, 180)
    };
    let frame = frame::from_bytes(FourCc::R8, gray.width(), gray.height(), gray.as_raw())?;
    Ok(LoadedLuma {
        width: gray.width(),
        height: gray.height(),
        frame: LumaFrame::try_from_frame(frame)?,
        gray,
    })
}

pub fn new_mask(src: &FrameLease) -> Result<MaskFrame, EidosError> {
    let descriptor = src.descriptor();
    frame::allocate_mask(descriptor.width, descriptor.height)
}

pub fn new_mask_dims(width: u32, height: u32) -> Result<MaskFrame, EidosError> {
    frame::allocate_mask(width, height)
}

pub fn threshold_mask(src: &FrameLease, level: u8) -> Result<MaskFrame, EidosError> {
    let mut dst = new_mask(src)?;
    mask::ThresholdLuma::new(mask::ThresholdConfig { level }).apply(mask::ThresholdArgs {
        src: src.into(),
        dst: &mut dst,
    })?;
    Ok(dst)
}

pub fn active_mask_pixels(frame: &FrameLease) -> Result<usize, EidosError> {
    Ok(frame
        .to_visible_vec()?
        .iter()
        .filter(|value| **value != 0)
        .count())
}

pub fn output_path(crate_name: &str, name: &str) -> Result<PathBuf, std::io::Error> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("output")
        .join(crate_name)
        .join(name);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    Ok(path)
}

pub fn save_mask_png(frame: &FrameLease, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let descriptor = frame.descriptor();
    GrayImage::from_raw(descriptor.width, descriptor.height, frame.to_visible_vec()?)
        .ok_or("mask bytes do not match its dimensions")?
        .save(path)?;
    Ok(())
}

#[cfg(feature = "preview-window")]
pub fn preview_luma_and_mask(title: &str, image: &GrayImage, mask: &FrameLease) {
    use std::time::{Duration, Instant};

    use minifb::{Key, Window, WindowOptions};

    let Some(preview) = preview_buffer(image, mask) else {
        return;
    };
    let Ok(mut window) = Window::new(
        title,
        preview.width,
        preview.height,
        WindowOptions::default(),
    ) else {
        return;
    };
    window.set_target_fps(60);

    let start = Instant::now();
    while window.is_open()
        && !window.is_key_down(Key::Escape)
        && start.elapsed() < Duration::from_secs(3)
    {
        if window
            .update_with_buffer(&preview.pixels, preview.width, preview.height)
            .is_err()
        {
            break;
        }
    }
}

#[cfg(not(feature = "preview-window"))]
pub fn preview_luma_and_mask(_title: &str, _image: &GrayImage, _mask: &FrameLease) {}

#[cfg(feature = "preview-window")]
struct PreviewBuffer {
    pixels: Vec<u32>,
    width: usize,
    height: usize,
}

#[cfg(feature = "preview-window")]
fn preview_buffer(image: &GrayImage, mask: &FrameLease) -> Option<PreviewBuffer> {
    const MAX_WINDOW_WIDTH: usize = 1200;
    const MAX_WINDOW_HEIGHT: usize = 800;

    let source_width = image.width() as usize;
    let source_height = image.height() as usize;
    let scale_x = MAX_WINDOW_WIDTH as f32 / source_width.saturating_mul(2).max(1) as f32;
    let scale_y = MAX_WINDOW_HEIGHT as f32 / source_height.max(1) as f32;
    let scale = scale_x.min(scale_y).clamp(0.01, 1.0);
    let panel_width = ((source_width as f32 * scale).round() as usize).max(1);
    let panel_height = ((source_height as f32 * scale).round() as usize).max(1);
    let preview_width = panel_width.checked_mul(2)?;
    let mut out = vec![0u32; preview_width.checked_mul(panel_height)?];
    let shape = mask.plane_shape(0).ok()?;
    let rows = mask.visible_rows(0).ok()?;

    for y in 0..panel_height {
        let source_y = (y * source_height / panel_height).min(source_height.saturating_sub(1));
        let mask_row = rows.row(source_y.min(shape.height.saturating_sub(1)))?;
        for x in 0..panel_width {
            let source_x = (x * source_width / panel_width).min(source_width.saturating_sub(1));
            let luma = image.get_pixel(source_x as u32, source_y as u32).0[0] as u32;
            out[y * preview_width + x] = 0x00010101 * luma;
            let mask_value = if source_x < shape.width {
                mask_row.data().get(source_x).copied().unwrap_or_default() as u32
            } else {
                0
            };
            out[y * preview_width + panel_width + x] = 0x00010101 * mask_value;
        }
    }
    Some(PreviewBuffer {
        pixels: out,
        width: preview_width,
        height: panel_height,
    })
}

fn generate_gradient_image(width: u32, height: u32) -> GrayImage {
    let mut image = GrayImage::new(width, height);
    for (x, y, pixel) in image.enumerate_pixels_mut() {
        let value = ((x * 255 / width.max(1)) ^ (y * 255 / height.max(1))) as u8;
        *pixel = Luma([value]);
    }
    image
}
