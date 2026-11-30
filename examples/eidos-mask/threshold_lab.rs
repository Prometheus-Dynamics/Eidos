#![allow(clippy::print_stdout)]

use std::{path::PathBuf, time::Instant};

use eidos::{FrameLease, MaskFrame, core::FrameLeaseCompat as _, mask};
use eidos_examples::{active_mask_pixels, default_image, load_luma_frame, new_mask};
use image::GrayImage;
use minifb::{Key, KeyRepeat, MouseButton, MouseMode, Window, WindowOptions};

const WIDTH: usize = 1200;
const IMAGE_HEIGHT: usize = 760;
const CONTROL_HEIGHT: usize = 80;
const HEIGHT: usize = IMAGE_HEIGHT + CONTROL_HEIGHT;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Fixed,
    Otsu,
    AdaptiveMean,
    AdaptiveGaussian,
    Hysteresis,
}

struct Lab {
    mode: Mode,
    level: u8,
    radius: usize,
    offset: i16,
    low: u8,
    high: u8,
    operation_ms: f64,
    active_pixels: usize,
}

impl Default for Lab {
    fn default() -> Self {
        Self {
            mode: Mode::Fixed,
            level: 120,
            radius: 12,
            offset: 4,
            low: 80,
            high: 150,
            operation_ms: 0.0,
            active_pixels: 0,
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(default_image);
    let image = load_luma_frame(&input)?;
    let frame = image.frame.as_frame();
    let mut mask_frame = new_mask(frame)?;
    let mut lab = Lab::default();
    run_operation(&mut lab, frame, &mut mask_frame)?;

    println!("threshold_lab");
    println!("input={}", input.display());
    println!("keys=1 fixed, 2 otsu, 3 adaptive mean, 4 adaptive gaussian, 5 hysteresis");
    println!("drag sliders at bottom to update parameters live");

    let mut window = Window::new(
        "Eidos threshold lab",
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    )?;
    window.set_target_fps(60);
    let mut buffer = vec![0u32; WIDTH * HEIGHT];

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let mut dirty = handle_keys(&window, &mut lab);
        dirty |= handle_mouse(&window, &mut lab);
        if dirty {
            run_operation(&mut lab, frame, &mut mask_frame)?;
        }
        draw(&mut buffer, &image.gray, mask_frame.as_frame(), &lab);
        window.update_with_buffer(&buffer, WIDTH, HEIGHT)?;
    }

    Ok(())
}

fn handle_keys(window: &Window, lab: &mut Lab) -> bool {
    let previous = lab.mode;
    if window.is_key_pressed(Key::Key1, KeyRepeat::No) {
        lab.mode = Mode::Fixed;
    } else if window.is_key_pressed(Key::Key2, KeyRepeat::No) {
        lab.mode = Mode::Otsu;
    } else if window.is_key_pressed(Key::Key3, KeyRepeat::No) {
        lab.mode = Mode::AdaptiveMean;
    } else if window.is_key_pressed(Key::Key4, KeyRepeat::No) {
        lab.mode = Mode::AdaptiveGaussian;
    } else if window.is_key_pressed(Key::Key5, KeyRepeat::No) {
        lab.mode = Mode::Hysteresis;
    }
    previous != lab.mode
}

fn handle_mouse(window: &Window, lab: &mut Lab) -> bool {
    if !window.get_mouse_down(MouseButton::Left) {
        return false;
    }
    let Some((x, y)) = window.get_mouse_pos(MouseMode::Clamp) else {
        return false;
    };
    if y < IMAGE_HEIGHT as f32 {
        return false;
    }
    let x = x.clamp(0.0, WIDTH.saturating_sub(1) as f32) as usize;
    let slider = ((y as usize).saturating_sub(IMAGE_HEIGHT) / 24).min(2);
    let value = ((x as f32 / WIDTH.saturating_sub(1) as f32) * 255.0).round() as u8;

    match (lab.mode, slider) {
        (Mode::Fixed, 0) => replace(&mut lab.level, value),
        (Mode::AdaptiveMean | Mode::AdaptiveGaussian, 0) => {
            let radius = ((value as usize * 32) / 255).max(1);
            replace(&mut lab.radius, radius)
        }
        (Mode::AdaptiveMean | Mode::AdaptiveGaussian, 1) => {
            let offset = value as i16 - 128;
            replace(&mut lab.offset, offset)
        }
        (Mode::Hysteresis, 0) => replace(&mut lab.low, value.min(lab.high)),
        (Mode::Hysteresis, 1) => replace(&mut lab.high, value.max(lab.low)),
        _ => false,
    }
}

fn replace<T: PartialEq>(target: &mut T, value: T) -> bool {
    if *target == value {
        false
    } else {
        *target = value;
        true
    }
}

fn run_operation(
    lab: &mut Lab,
    frame: &FrameLease,
    dst: &mut MaskFrame,
) -> Result<(), Box<dyn std::error::Error>> {
    let start = Instant::now();
    match lab.mode {
        Mode::Fixed => mask::ThresholdLuma::new(mask::ThresholdConfig { level: lab.level }).apply(
            mask::ThresholdArgs {
                src: frame.into(),
                dst,
            },
        )?,
        Mode::Otsu => {
            lab.level = mask::OtsuThreshold::new().apply(mask::OtsuThresholdArgs {
                src: frame.into(),
                dst,
            })?;
        }
        Mode::AdaptiveMean => mask::AdaptiveMeanThreshold::new(mask::AdaptiveThresholdConfig {
            radius: lab.radius,
            offset: lab.offset,
        })
        .apply(mask::ThresholdArgs {
            src: frame.into(),
            dst,
        })?,
        Mode::AdaptiveGaussian => {
            mask::AdaptiveGaussianThreshold::new(mask::AdaptiveThresholdConfig {
                radius: lab.radius,
                offset: lab.offset,
            })
            .apply(mask::ThresholdArgs {
                src: frame.into(),
                dst,
            })?
        }
        Mode::Hysteresis => mask::HysteresisThreshold::new(mask::HysteresisThresholdConfig {
            low: lab.low,
            high: lab.high,
        })
        .apply(mask::ThresholdArgs {
            src: frame.into(),
            dst,
        })?,
    }
    lab.operation_ms = start.elapsed().as_secs_f64() * 1_000.0;
    lab.active_pixels = active_mask_pixels(dst.as_frame())?;
    println!(
        "mode={:?} level={} radius={} offset={} low={} high={} operation_ms={:.3} active_pixels={}",
        lab.mode,
        lab.level,
        lab.radius,
        lab.offset,
        lab.low,
        lab.high,
        lab.operation_ms,
        lab.active_pixels
    );
    Ok(())
}

fn draw(buffer: &mut [u32], image: &GrayImage, mask_frame: &FrameLease, lab: &Lab) {
    buffer.fill(0x00181818);
    draw_preview(buffer, image, mask_frame);
    draw_sliders(buffer, lab);
}

fn draw_preview(buffer: &mut [u32], image: &GrayImage, mask_frame: &FrameLease) {
    let panel_width = WIDTH / 2;
    let scale_x = panel_width as f32 / image.width().max(1) as f32;
    let scale_y = IMAGE_HEIGHT as f32 / image.height().max(1) as f32;
    let scale = scale_x.min(scale_y).min(1.0);
    let draw_width = ((image.width() as f32 * scale).round() as usize).max(1);
    let draw_height = ((image.height() as f32 * scale).round() as usize).max(1);
    let y_offset = (IMAGE_HEIGHT - draw_height) / 2;
    let left_x = (panel_width - draw_width) / 2;
    let right_x = panel_width + left_x;
    let rows = mask_frame.visible_rows(0).ok();
    let shape = mask_frame.plane_shape(0).ok();

    for y in 0..draw_height {
        let source_y = y * image.height() as usize / draw_height;
        let mask_row = rows.as_ref().and_then(|rows| rows.row(source_y));
        for x in 0..draw_width {
            let source_x = x * image.width() as usize / draw_width;
            let luma = image.get_pixel(source_x as u32, source_y as u32).0[0] as u32;
            buffer[(y + y_offset) * WIDTH + left_x + x] = 0x00010101 * luma;
            let mask_value = if shape.is_some_and(|shape| source_x < shape.width) {
                mask_row
                    .and_then(|row| row.data().get(source_x))
                    .copied()
                    .unwrap_or_default() as u32
            } else {
                0
            };
            buffer[(y + y_offset) * WIDTH + right_x + x] = 0x00010101 * mask_value;
        }
    }
}

fn draw_sliders(buffer: &mut [u32], lab: &Lab) {
    let values = match lab.mode {
        Mode::Fixed | Mode::Otsu => [lab.level, 0, 0],
        Mode::AdaptiveMean | Mode::AdaptiveGaussian => [
            ((lab.radius.min(32) * 255) / 32) as u8,
            (lab.offset + 128).clamp(0, 255) as u8,
            0,
        ],
        Mode::Hysteresis => [lab.low, lab.high, 0],
    };
    for (index, value) in values.into_iter().enumerate() {
        let y = IMAGE_HEIGHT + 12 + index * 24;
        draw_slider(buffer, y, value);
    }
}

fn draw_slider(buffer: &mut [u32], y: usize, value: u8) {
    let x0 = 32usize;
    let x1 = WIDTH - 32;
    for yy in y..(y + 8).min(HEIGHT) {
        for x in x0..x1 {
            buffer[yy * WIDTH + x] = 0x00404040;
        }
    }
    let knob = x0 + (value as usize * (x1 - x0)) / 255;
    for yy in y.saturating_sub(6)..(y + 14).min(HEIGHT) {
        for x in knob.saturating_sub(5)..(knob + 6).min(WIDTH) {
            buffer[yy * WIDTH + x] = 0x00f0c040;
        }
    }
}
