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
            let hsv = rgb_to_encoded_hsv(crate::Rgb8 {
                r: rgba.r,
                g: rgba.g,
                b: rgba.b,
            });
            Rgba8 {
                r: hsv.r,
                g: hsv.g,
                b: hsv.b,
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

    pub fn apply_roi(&mut self, args: ColorConvertRoiArgs<'_>) -> EidosResult<()> {
        convert_packed_color_roi(args, |rgba| {
            let rgb = encoded_hsv_to_rgb(rgba.r, rgba.g, rgba.b);
            Rgba8 {
                r: rgb.r,
                g: rgb.g,
                b: rgb.b,
                a: rgba.a,
            }
        })
    }
}

impl RgbToYcbcrFrame {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: ColorConvertArgs<'_>) -> EidosResult<()> {
        convert_packed_color(args, rgb_to_ycbcr_rows)
    }

    pub fn apply_roi(&mut self, args: ColorConvertRoiArgs<'_>) -> EidosResult<()> {
        convert_packed_color_roi(args, |rgba| {
            let ycbcr = crate::rgb_to_ycbcr(crate::Rgb8 {
                r: rgba.r,
                g: rgba.g,
                b: rgba.b,
            });
            Rgba8 {
                r: ycbcr.r,
                g: ycbcr.g,
                b: ycbcr.b,
                a: rgba.a,
            }
        })
    }
}

impl YcbcrToRgbFrame {
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&mut self, args: ColorConvertArgs<'_>) -> EidosResult<()> {
        convert_packed_color(args, ycbcr_to_rgb_rows)
    }

    pub fn apply_roi(&mut self, args: ColorConvertRoiArgs<'_>) -> EidosResult<()> {
        convert_packed_color_roi(args, |rgba| {
            let rgb = crate::ycbcr_to_rgb(crate::Rgb8 {
                r: rgba.r,
                g: rgba.g,
                b: rgba.b,
            });
            Rgba8 {
                r: rgb.r,
                g: rgb.g,
                b: rgb.b,
                a: rgba.a,
            }
        })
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
            let lab = rgb_to_encoded_lab(crate::Rgb8 {
                r: rgba.r,
                g: rgba.g,
                b: rgba.b,
            });
            Rgba8 {
                r: lab.r,
                g: lab.g,
                b: lab.b,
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

    pub fn apply_roi(&mut self, args: ColorConvertRoiArgs<'_>) -> EidosResult<()> {
        convert_packed_color_roi(args, |rgba| {
            let rgb = encoded_lab_to_rgb8(rgba.r, rgba.g, rgba.b);
            Rgba8 {
                r: rgb.r,
                g: rgb.g,
                b: rgb.b,
                a: rgba.a,
            }
        })
    }
}
