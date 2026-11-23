#![allow(clippy::print_stdout)]

use std::{path::PathBuf, time::Instant};

use eidos::{FrameLease, MaskFrame, core::FrameLeaseCompat as _, mask};
use eidos_examples::{
    active_mask_pixels, default_image, load_luma_frame, new_mask, threshold_mask,
};
use font8x8::UnicodeFonts;
use image::GrayImage;
use minifb::{Key, MouseButton, MouseMode, Window, WindowOptions};

const WIDTH: usize = 1200;
const HEIGHT: usize = 860;
const CONTROL_HEIGHT: usize = 132;
const PREVIEW_Y: usize = CONTROL_HEIGHT;
const PREVIEW_HEIGHT: usize = HEIGHT - CONTROL_HEIGHT;
const THRESHOLD_LEVEL: u8 = 120;

const OPS: &[(&str, mask::MorphologyOp)] = &[
    ("Erode", mask::MorphologyOp::Erode),
    ("Dilate", mask::MorphologyOp::Dilate),
    ("Open", mask::MorphologyOp::Open),
    ("Close", mask::MorphologyOp::Close),
    ("Gradient", mask::MorphologyOp::Gradient),
    ("Top Hat", mask::MorphologyOp::TopHat),
    ("Black Hat", mask::MorphologyOp::BlackHat),
];

#[derive(Debug)]
struct Lab {
    op_index: usize,
    radius: usize,
    operation_ms: f64,
    active_pixels: usize,
    dropdown_open: bool,
}

impl Default for Lab {
    fn default() -> Self {
        Self {
            op_index: 0,
            radius: 1,
            operation_ms: 0.0,
            active_pixels: 0,
            dropdown_open: false,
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
    let src = threshold_mask(frame, THRESHOLD_LEVEL)?;
    let mut dst = new_mask(frame)?;
    let mut lab = Lab::default();
    run_operation(&mut lab, &src, &mut dst)?;

    println!("morphology_lab");
    println!("input={}", input.display());
    println!("click operation selector or drag radius slider");

    let mut window = Window::new(
        "Eidos morphology lab",
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    )?;
    window.set_target_fps(60);
    let mut buffer = vec![0u32; WIDTH * HEIGHT];
    let mut was_mouse_down = false;

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let mouse_down = window.get_mouse_down(MouseButton::Left);
        let mut dirty = false;
        if let Some((x, y)) = window.get_mouse_pos(MouseMode::Clamp) {
            dirty |= handle_mouse(&mut lab, x as usize, y as usize, mouse_down, was_mouse_down);
        }
        was_mouse_down = mouse_down;

        if dirty {
            run_operation(&mut lab, &src, &mut dst)?;
        }

        draw(
            &mut buffer,
            &image.gray,
            src.as_frame(),
            dst.as_frame(),
            &lab,
        );
        window.update_with_buffer(&buffer, WIDTH, HEIGHT)?;
    }

    Ok(())
}

fn handle_mouse(lab: &mut Lab, x: usize, y: usize, down: bool, was_down: bool) -> bool {
    let click = down && !was_down;
    let mut dirty = false;

    if click && in_rect(x, y, 136, 20, 260, 30) {
        lab.dropdown_open = !lab.dropdown_open;
        return false;
    }

    if lab.dropdown_open && click {
        for index in 0..OPS.len() {
            let option_y = 54 + index * 28;
            if in_rect(x, y, 136, option_y, 260, 26) {
                lab.dropdown_open = false;
                if lab.op_index != index {
                    lab.op_index = index;
                    dirty = true;
                }
                return dirty;
            }
        }
        lab.dropdown_open = false;
    }

    if down && in_rect(x, y, 136, 86, 420, 24) {
        let relative = x.saturating_sub(136).min(420);
        let radius = ((relative * 8) / 420).max(1);
        if lab.radius != radius {
            lab.radius = radius;
            dirty = true;
        }
    }

    dirty
}

fn run_operation(
    lab: &mut Lab,
    src: &MaskFrame,
    dst: &mut MaskFrame,
) -> Result<(), Box<dyn std::error::Error>> {
    let start = Instant::now();
    mask::Morphology::new(mask::MorphologyConfig {
        op: OPS[lab.op_index].1,
        radius: lab.radius,
    })
    .apply(mask::MorphologyArgs { src, dst })?;
    lab.operation_ms = start.elapsed().as_secs_f64() * 1_000.0;
    lab.active_pixels = active_mask_pixels(dst.as_frame())?;
    println!(
        "operation={} radius={} operation_ms={:.3} active_pixels={}",
        OPS[lab.op_index].0, lab.radius, lab.operation_ms, lab.active_pixels
    );
    Ok(())
}

fn draw(buffer: &mut [u32], image: &GrayImage, src: &FrameLease, dst: &FrameLease, lab: &Lab) {
    buffer.fill(0x00151515);
    draw_preview(buffer, image, src, dst);
    draw_rect(buffer, 0, 0, WIDTH, CONTROL_HEIGHT, 0x00151515);
    draw_text(buffer, 24, 22, "Operation", 0x00d8d8d8, 2);
    draw_text(buffer, 24, 90, "Radius", 0x00d8d8d8, 2);
    draw_slider(buffer, 136, 90, 420, lab.radius, 1, 8);
    draw_text(
        buffer,
        608,
        22,
        &format!("operation_ms {:.3}", lab.operation_ms),
        0x00f0c040,
        2,
    );
    draw_text(
        buffer,
        608,
        54,
        &format!("active_pixels {}", lab.active_pixels),
        0x00f0c040,
        2,
    );
    draw_text(buffer, 608, 86, "ESC closes", 0x00909090, 2);
    draw_text(buffer, 220, 116, "Input threshold mask", 0x00c8c8c8, 1);
    draw_text(buffer, 820, 116, "Morphology output", 0x00c8c8c8, 1);
    draw_dropdown(buffer, lab);
}

fn draw_dropdown(buffer: &mut [u32], lab: &Lab) {
    draw_rect(buffer, 136, 20, 260, 30, 0x00303030);
    draw_rect_outline(buffer, 136, 20, 260, 30, 0x00c0c0c0);
    draw_text(buffer, 148, 27, OPS[lab.op_index].0, 0x00ffffff, 2);
    draw_text(buffer, 366, 27, "v", 0x00ffffff, 2);

    if lab.dropdown_open {
        for (index, (name, _)) in OPS.iter().enumerate() {
            let y = 54 + index * 28;
            let color = if index == lab.op_index {
                0x00505020
            } else {
                0x00282828
            };
            draw_rect(buffer, 136, y, 260, 26, color);
            draw_rect_outline(buffer, 136, y, 260, 26, 0x00686868);
            draw_text(buffer, 148, y + 6, name, 0x00ffffff, 2);
        }
    }
}

fn draw_slider(
    buffer: &mut [u32],
    x: usize,
    y: usize,
    width: usize,
    value: usize,
    min: usize,
    max: usize,
) {
    draw_rect(buffer, x, y + 8, width, 6, 0x00404040);
    let span = max.saturating_sub(min).max(1);
    let knob_x = x + ((value.saturating_sub(min).min(span) * width) / span);
    draw_rect(buffer, knob_x.saturating_sub(6), y, 12, 22, 0x00f0c040);
    draw_text(
        buffer,
        x + width + 18,
        y + 3,
        &value.to_string(),
        0x00ffffff,
        2,
    );
}

fn draw_preview(buffer: &mut [u32], image: &GrayImage, src: &FrameLease, dst: &FrameLease) {
    draw_mask_panel(buffer, image, src, 0);
    draw_mask_panel(buffer, image, dst, WIDTH / 2);
}

fn draw_mask_panel(buffer: &mut [u32], image: &GrayImage, mask_frame: &FrameLease, panel_x: usize) {
    let panel_width = WIDTH / 2;
    let scale_x = panel_width as f32 / image.width().max(1) as f32;
    let scale_y = PREVIEW_HEIGHT as f32 / image.height().max(1) as f32;
    let scale = scale_x.min(scale_y).min(1.0);
    let draw_width = ((image.width() as f32 * scale).round() as usize).max(1);
    let draw_height = ((image.height() as f32 * scale).round() as usize).max(1);
    let x_offset = panel_x + (panel_width - draw_width) / 2;
    let y_offset = PREVIEW_Y + (PREVIEW_HEIGHT - draw_height) / 2;
    let rows = mask_frame.visible_rows(0).ok();
    let shape = mask_frame.plane_shape(0).ok();

    for y in 0..draw_height {
        let source_y = y * image.height() as usize / draw_height;
        let mask_row = rows.as_ref().and_then(|rows| rows.row(source_y));
        for x in 0..draw_width {
            let source_x = x * image.width() as usize / draw_width;
            let value = if shape.is_some_and(|shape| source_x < shape.width) {
                mask_row
                    .and_then(|row| row.data().get(source_x))
                    .copied()
                    .unwrap_or_default() as u32
            } else {
                0
            };
            buffer[(y + y_offset) * WIDTH + x_offset + x] = 0x00010101 * value;
        }
    }
}

fn draw_text(buffer: &mut [u32], x: usize, y: usize, text: &str, color: u32, scale: usize) {
    let mut cursor = x;
    for ch in text.chars() {
        draw_char(buffer, cursor, y, ch, color, scale);
        cursor += 8 * scale + scale;
    }
}

fn draw_char(buffer: &mut [u32], x: usize, y: usize, ch: char, color: u32, scale: usize) {
    let Some(glyph) = font8x8::BASIC_FONTS.get(ch) else {
        return;
    };
    for (row, bits) in glyph.iter().enumerate() {
        for col in 0..8 {
            if bits & (1 << col) == 0 {
                continue;
            }
            draw_rect(
                buffer,
                x + col * scale,
                y + row * scale,
                scale,
                scale,
                color,
            );
        }
    }
}

fn draw_rect(buffer: &mut [u32], x: usize, y: usize, width: usize, height: usize, color: u32) {
    for yy in y..(y + height).min(HEIGHT) {
        for xx in x..(x + width).min(WIDTH) {
            buffer[yy * WIDTH + xx] = color;
        }
    }
}

fn draw_rect_outline(
    buffer: &mut [u32],
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    color: u32,
) {
    draw_rect(buffer, x, y, width, 1, color);
    draw_rect(buffer, x, y + height.saturating_sub(1), width, 1, color);
    draw_rect(buffer, x, y, 1, height, color);
    draw_rect(buffer, x + width.saturating_sub(1), y, 1, height, color);
}

fn in_rect(x: usize, y: usize, rect_x: usize, rect_y: usize, width: usize, height: usize) -> bool {
    x >= rect_x && x < rect_x + width && y >= rect_y && y < rect_y + height
}
