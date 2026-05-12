use super::*;
use crate::ops::baseline::{convert_packed_color, convert_packed_color_roi};
impl RgbToHsvFrame {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: ColorConvertArgs<'_>) -> EidosResult<()> {
        convert_packed_color(args, rgb_to_hsv_rows)
    }

    pub fn apply_roi(&mut self, args: ColorConvertRoiArgs<'_>) -> EidosResult<()> {
        convert_packed_color_roi(args, |rgba| {
            let (h, s, v) = crate::rgb_to_hsv(rgba.r, rgba.g, rgba.b);
            Rgba8 {
                r: ((h / 360.0) * 255.0).round().clamp(0.0, 255.0) as u8,
                g: (s * 255.0).round().clamp(0.0, 255.0) as u8,
                b: (v * 255.0).round().clamp(0.0, 255.0) as u8,
                a: rgba.a,
            }
        })
    }
}

impl HsvToRgbFrame {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: ColorConvertArgs<'_>) -> EidosResult<()> {
        convert_packed_color(args, hsv_to_rgb_rows)
    }
}

impl RgbToYcbcrFrame {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: ColorConvertArgs<'_>) -> EidosResult<()> {
        convert_packed_color(args, rgb_to_ycbcr_rows)
    }
}

impl YcbcrToRgbFrame {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: ColorConvertArgs<'_>) -> EidosResult<()> {
        convert_packed_color(args, ycbcr_to_rgb_rows)
    }
}

impl RgbToLabFrame {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: ColorConvertArgs<'_>) -> EidosResult<()> {
        convert_packed_color(args, rgb_to_lab_rows)
    }

    pub fn apply_roi(&mut self, args: ColorConvertRoiArgs<'_>) -> EidosResult<()> {
        convert_packed_color_roi(args, |rgba| {
            let lab = crate::rgb8_to_lab(crate::Rgb8 {
                r: rgba.r,
                g: rgba.g,
                b: rgba.b,
            });
            Rgba8 {
                r: ((lab.l / 100.0) * 255.0).round().clamp(0.0, 255.0) as u8,
                g: (lab.a + 128.0).round().clamp(0.0, 255.0) as u8,
                b: (lab.b + 128.0).round().clamp(0.0, 255.0) as u8,
                a: rgba.a,
            }
        })
    }
}

impl LabToRgbFrame {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: ColorConvertArgs<'_>) -> EidosResult<()> {
        convert_packed_color(args, lab_to_rgb_rows)
    }
}
