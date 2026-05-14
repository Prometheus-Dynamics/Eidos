use super::color_math::{
    encoded_hsv_to_rgb, encoded_lab_tables, encoded_lab_to_rgb8_with_tables, hsv_to_rgb,
    linear_to_srgb_unit_table, rgb_to_encoded_hsv, rgb_to_encoded_lab_fixed_tables,
    rgb_to_encoded_lab_fixed_with_tables, rgb_to_hsv, rgb_to_ycbcr, ycbcr_to_rgb,
};
use crate::{ColorAdjustConfig, EidosResult, Rgb8};
use eidos_core::{EidosError, LumaFrame};
use eidos_frame::{
    FrameFormatClass, PackedChannels, packed_luma_row, read_rgb8, rgb_to_ycbcr_packed_row,
    swap_rgb_bgr_packed_row, write_rgb8, ycbcr_to_rgb_packed_row,
};

pub(crate) fn adjust_rows(
    config: ColorAdjustConfig,
    channels: PackedChannels,
    width: usize,
    rows: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    if config.saturation == 1.0 && config.hue_degrees == 0.0 {
        let lut = adjustment_lut(config);
        return adjust_rows_with_lut(channels, width, rows, &lut);
    }
    let bpp = channels.bytes_per_pixel();
    rows.for_each_row_mut(|_, mut row| {
        for pixel in row.data().chunks_exact_mut(bpp).take(width) {
            adjust_pixel(config, channels, pixel);
        }
    });
    Ok(())
}

fn adjust_rows_with_lut(
    channels: PackedChannels,
    width: usize,
    rows: &mut eidos_core::VisibleRowsMut<'_>,
    lut: &[u8; 256],
) -> EidosResult<()> {
    let bpp = channels.bytes_per_pixel();
    let offsets = rgba_offsets(channels);
    rows.for_each_row_mut(|_, mut row| {
        for pixel in row.data().chunks_exact_mut(bpp).take(width) {
            pixel[offsets.r] = lut[pixel[offsets.r] as usize];
            pixel[offsets.g] = lut[pixel[offsets.g] as usize];
            pixel[offsets.b] = lut[pixel[offsets.b] as usize];
        }
    });
    Ok(())
}

fn adjustment_lut(config: ColorAdjustConfig) -> [u8; 256] {
    let mut lut = [0; 256];
    for (value, adjusted) in lut.iter_mut().enumerate() {
        *adjusted = adjust_channel(value as u8, config);
    }
    lut
}

fn adjust_pixel(config: ColorAdjustConfig, channels: PackedChannels, pixel: &mut [u8]) {
    let rgb = read_rgb8(pixel, channels);
    let mut adjusted = Rgb8 {
        r: adjust_channel(rgb.r, config),
        g: adjust_channel(rgb.g, config),
        b: adjust_channel(rgb.b, config),
    };
    if config.saturation != 1.0 || config.hue_degrees != 0.0 {
        let (mut h, mut s, v) = rgb_to_hsv(adjusted.r, adjusted.g, adjusted.b);
        h = (h + config.hue_degrees).rem_euclid(360.0);
        s = (s * config.saturation).clamp(0.0, 1.0);
        adjusted = hsv_to_rgb(h, s, v);
    }
    write_rgb8(pixel, channels, adjusted);
}

fn adjust_channel(value: u8, config: ColorAdjustConfig) -> u8 {
    let adjusted = ((value as f32 - 128.0) * config.contrast) + 128.0 + config.brightness;
    adjusted.round().clamp(0.0, 255.0) as u8
}

pub(crate) fn validate_luma_dst(dst: &LumaFrame) -> EidosResult<()> {
    let descriptor = dst.as_frame().descriptor();
    if matches!(
        FrameFormatClass::from_fourcc(descriptor.fourcc),
        FrameFormatClass::Luma8
    ) {
        Ok(())
    } else {
        Err(EidosError::InvalidRasterRole {
            role: dst.role(),
            fourcc: descriptor.fourcc,
        })
    }
}

pub(crate) fn luma_rows(
    channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "luma source row is outside frame data",
            });
            return;
        };
        match channels {
            PackedChannels::Rgb => {
                packed_luma_row(channels, width, src_row.data(), dst_row.data());
            }
            PackedChannels::Bgr => {
                packed_luma_row(channels, width, src_row.data(), dst_row.data());
            }
            PackedChannels::Rgba => {
                packed_luma_row(channels, width, src_row.data(), dst_row.data());
            }
            PackedChannels::Bgra => {
                packed_luma_row(channels, width, src_row.data(), dst_row.data());
            }
        }
    });
    result
}

pub(crate) fn channel_swap_rows(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    copy_packed_channel_order_rows(src_channels, dst_channels, width, src, dst)
}

pub(crate) fn rgb_to_hsv_rows(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    transform_packed_rgb_rows(
        src_channels,
        dst_channels,
        width,
        src,
        dst,
        rgb_to_encoded_hsv,
    )
}

pub(crate) fn hsv_to_rgb_rows(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    transform_packed_rgb_rows(src_channels, dst_channels, width, src, dst, |rgb| {
        encoded_hsv_to_rgb(rgb.r, rgb.g, rgb.b)
    })
}

pub(crate) fn rgb_to_ycbcr_rows(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    if transform_bpp4_rows_x86(
        src_channels,
        dst_channels,
        width,
        src,
        dst,
        rgb_to_ycbcr_packed_row,
    ) {
        return Ok(());
    }
    transform_packed_rgb_rows(src_channels, dst_channels, width, src, dst, rgb_to_ycbcr)
}

pub(crate) fn ycbcr_to_rgb_rows(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    if transform_bpp4_rows_x86(
        src_channels,
        dst_channels,
        width,
        src,
        dst,
        ycbcr_to_rgb_packed_row,
    ) {
        return Ok(());
    }
    transform_packed_rgb_rows(src_channels, dst_channels, width, src, dst, ycbcr_to_rgb)
}

fn transform_bpp4_rows_x86(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    transform: fn(PackedChannels, PackedChannels, usize, &[u8], &mut [u8]) -> bool,
) -> bool {
    if !matches!(
        (src_channels, dst_channels),
        (
            PackedChannels::Rgba | PackedChannels::Bgra,
            PackedChannels::Rgba | PackedChannels::Bgra
        )
    ) {
        return false;
    }
    let mut ok = true;
    dst.for_each_row_mut(|y, mut dst_row| {
        if !ok {
            return;
        }
        let Some(src_row) = src.row(y) else {
            ok = false;
            return;
        };
        ok = transform(
            src_channels,
            dst_channels,
            width,
            src_row.data(),
            dst_row.data(),
        );
    });
    ok
}

pub(crate) fn rgb_to_lab_rows(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let (lab_f, xyz, encode) = rgb_to_encoded_lab_fixed_tables();
    if src_channels == dst_channels {
        return transform_packed_rgb_rows_same_layout_indexed(
            src_channels,
            width,
            src,
            dst,
            |rgb| rgb_to_encoded_lab_fixed_with_tables(rgb, lab_f, xyz, encode),
        );
    }
    transform_packed_rgb_rows(src_channels, dst_channels, width, src, dst, |rgb| {
        rgb_to_encoded_lab_fixed_with_tables(rgb, lab_f, xyz, encode)
    })
}

pub(crate) fn lab_to_rgb_rows(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let lab = encoded_lab_tables();
    let srgb = linear_to_srgb_unit_table();
    if src_channels == dst_channels {
        return lab_to_rgb_rows_same_layout(src_channels, width, src, dst, lab, srgb);
    }
    transform_packed_rgb_rows(src_channels, dst_channels, width, src, dst, |rgb| {
        encoded_lab_to_rgb8_with_tables(rgb.r, rgb.g, rgb.b, lab, srgb)
    })
}

fn lab_to_rgb_rows_same_layout(
    channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    lab: &super::color_math::EncodedLabTables,
    srgb: &[u8; 8_192],
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "packed color conversion source row is outside frame data",
            });
            return;
        };
        match channels {
            PackedChannels::Rgb => {
                let len = width * 3;
                let src_data = &src_row.data()[..len];
                let dst_data = &mut dst_row.data()[..len];
                let mut index = 0;
                while index < len {
                    let converted = encoded_lab_to_rgb8_with_tables(
                        src_data[index],
                        src_data[index + 1],
                        src_data[index + 2],
                        lab,
                        srgb,
                    );
                    dst_data[index] = converted.r;
                    dst_data[index + 1] = converted.g;
                    dst_data[index + 2] = converted.b;
                    index += 3;
                }
            }
            PackedChannels::Bgr => {
                let len = width * 3;
                let src_data = &src_row.data()[..len];
                let dst_data = &mut dst_row.data()[..len];
                let mut index = 0;
                while index < len {
                    let converted = encoded_lab_to_rgb8_with_tables(
                        src_data[index + 2],
                        src_data[index + 1],
                        src_data[index],
                        lab,
                        srgb,
                    );
                    dst_data[index + 2] = converted.r;
                    dst_data[index + 1] = converted.g;
                    dst_data[index] = converted.b;
                    index += 3;
                }
            }
            PackedChannels::Rgba => {
                let len = width * 4;
                let src_data = &src_row.data()[..len];
                let dst_data = &mut dst_row.data()[..len];
                let mut index = 0;
                while index < len {
                    let converted = encoded_lab_to_rgb8_with_tables(
                        src_data[index],
                        src_data[index + 1],
                        src_data[index + 2],
                        lab,
                        srgb,
                    );
                    dst_data[index] = converted.r;
                    dst_data[index + 1] = converted.g;
                    dst_data[index + 2] = converted.b;
                    dst_data[index + 3] = src_data[index + 3];
                    index += 4;
                }
            }
            PackedChannels::Bgra => {
                let len = width * 4;
                let src_data = &src_row.data()[..len];
                let dst_data = &mut dst_row.data()[..len];
                let mut index = 0;
                while index < len {
                    let converted = encoded_lab_to_rgb8_with_tables(
                        src_data[index + 2],
                        src_data[index + 1],
                        src_data[index],
                        lab,
                        srgb,
                    );
                    dst_data[index + 2] = converted.r;
                    dst_data[index + 1] = converted.g;
                    dst_data[index] = converted.b;
                    dst_data[index + 3] = src_data[index + 3];
                    index += 4;
                }
            }
        }
    });
    result
}

fn transform_packed_rgb_rows<F>(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    mut convert: F,
) -> EidosResult<()>
where
    F: FnMut(Rgb8) -> Rgb8,
{
    let plan = PackedColorConversionPlan::new(src_channels, dst_channels);
    if plan.mode == PackedConversionMode::SameLayout {
        return transform_packed_rgb_rows_same_layout(src_channels, width, src, dst, convert);
    }
    if plan.mode == PackedConversionMode::AlphaChange {
        return transform_packed_rgb_rows_alpha_change(src_channels, width, src, dst, convert);
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "packed color conversion source row is outside frame data",
            });
            return;
        };
        for (src_pixel, dst_pixel) in src_row
            .data()
            .chunks_exact(plan.src_bpp)
            .zip(dst_row.data().chunks_exact_mut(plan.dst_bpp))
            .take(width)
        {
            let converted = convert(Rgb8 {
                r: src_pixel[plan.src_offsets.r],
                g: src_pixel[plan.src_offsets.g],
                b: src_pixel[plan.src_offsets.b],
            });
            dst_pixel[plan.dst_offsets.r] = converted.r;
            dst_pixel[plan.dst_offsets.g] = converted.g;
            dst_pixel[plan.dst_offsets.b] = converted.b;
            if let Some(dst_a) = plan.dst_offsets.a {
                dst_pixel[dst_a] = plan
                    .src_offsets
                    .a
                    .map(|src_a| src_pixel[src_a])
                    .unwrap_or(255);
            }
        }
    });
    result
}

fn transform_packed_rgb_rows_alpha_change<F>(
    src_channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    mut convert: F,
) -> EidosResult<()>
where
    F: FnMut(Rgb8) -> Rgb8,
{
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "packed color conversion source row is outside frame data",
            });
            return;
        };
        match src_channels {
            PackedChannels::Rgb => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(3)
                    .zip(dst_row.data().chunks_exact_mut(4))
                    .take(width)
                {
                    let converted = convert(Rgb8 {
                        r: src_pixel[0],
                        g: src_pixel[1],
                        b: src_pixel[2],
                    });
                    dst_pixel[0] = converted.r;
                    dst_pixel[1] = converted.g;
                    dst_pixel[2] = converted.b;
                    dst_pixel[3] = 255;
                }
            }
            PackedChannels::Rgba => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(4)
                    .zip(dst_row.data().chunks_exact_mut(3))
                    .take(width)
                {
                    let converted = convert(Rgb8 {
                        r: src_pixel[0],
                        g: src_pixel[1],
                        b: src_pixel[2],
                    });
                    dst_pixel[0] = converted.r;
                    dst_pixel[1] = converted.g;
                    dst_pixel[2] = converted.b;
                }
            }
            PackedChannels::Bgr => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(3)
                    .zip(dst_row.data().chunks_exact_mut(4))
                    .take(width)
                {
                    let converted = convert(Rgb8 {
                        r: src_pixel[2],
                        g: src_pixel[1],
                        b: src_pixel[0],
                    });
                    dst_pixel[0] = converted.b;
                    dst_pixel[1] = converted.g;
                    dst_pixel[2] = converted.r;
                    dst_pixel[3] = 255;
                }
            }
            PackedChannels::Bgra => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(4)
                    .zip(dst_row.data().chunks_exact_mut(3))
                    .take(width)
                {
                    let converted = convert(Rgb8 {
                        r: src_pixel[2],
                        g: src_pixel[1],
                        b: src_pixel[0],
                    });
                    dst_pixel[0] = converted.b;
                    dst_pixel[1] = converted.g;
                    dst_pixel[2] = converted.r;
                }
            }
        }
    });
    result
}

fn transform_packed_rgb_rows_same_layout<F>(
    channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    mut convert: F,
) -> EidosResult<()>
where
    F: FnMut(Rgb8) -> Rgb8,
{
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "packed color conversion source row is outside frame data",
            });
            return;
        };
        match channels {
            PackedChannels::Rgb => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(3)
                    .zip(dst_row.data().chunks_exact_mut(3))
                    .take(width)
                {
                    let converted = convert(Rgb8 {
                        r: src_pixel[0],
                        g: src_pixel[1],
                        b: src_pixel[2],
                    });
                    dst_pixel[0] = converted.r;
                    dst_pixel[1] = converted.g;
                    dst_pixel[2] = converted.b;
                }
            }
            PackedChannels::Bgr => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(3)
                    .zip(dst_row.data().chunks_exact_mut(3))
                    .take(width)
                {
                    let converted = convert(Rgb8 {
                        r: src_pixel[2],
                        g: src_pixel[1],
                        b: src_pixel[0],
                    });
                    dst_pixel[2] = converted.r;
                    dst_pixel[1] = converted.g;
                    dst_pixel[0] = converted.b;
                }
            }
            PackedChannels::Rgba => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(4)
                    .zip(dst_row.data().chunks_exact_mut(4))
                    .take(width)
                {
                    let converted = convert(Rgb8 {
                        r: src_pixel[0],
                        g: src_pixel[1],
                        b: src_pixel[2],
                    });
                    dst_pixel[0] = converted.r;
                    dst_pixel[1] = converted.g;
                    dst_pixel[2] = converted.b;
                    dst_pixel[3] = src_pixel[3];
                }
            }
            PackedChannels::Bgra => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(4)
                    .zip(dst_row.data().chunks_exact_mut(4))
                    .take(width)
                {
                    let converted = convert(Rgb8 {
                        r: src_pixel[2],
                        g: src_pixel[1],
                        b: src_pixel[0],
                    });
                    dst_pixel[2] = converted.r;
                    dst_pixel[1] = converted.g;
                    dst_pixel[0] = converted.b;
                    dst_pixel[3] = src_pixel[3];
                }
            }
        }
    });
    result
}

fn transform_packed_rgb_rows_same_layout_indexed<F>(
    channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    mut convert: F,
) -> EidosResult<()>
where
    F: FnMut(Rgb8) -> Rgb8,
{
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "packed color conversion source row is outside frame data",
            });
            return;
        };
        match channels {
            PackedChannels::Rgb => {
                let len = width * 3;
                let src_data = &src_row.data()[..len];
                let dst_data = &mut dst_row.data()[..len];
                let mut index = 0;
                while index < len {
                    let converted = convert(Rgb8 {
                        r: src_data[index],
                        g: src_data[index + 1],
                        b: src_data[index + 2],
                    });
                    dst_data[index] = converted.r;
                    dst_data[index + 1] = converted.g;
                    dst_data[index + 2] = converted.b;
                    index += 3;
                }
            }
            PackedChannels::Bgr => {
                let len = width * 3;
                let src_data = &src_row.data()[..len];
                let dst_data = &mut dst_row.data()[..len];
                let mut index = 0;
                while index < len {
                    let converted = convert(Rgb8 {
                        r: src_data[index + 2],
                        g: src_data[index + 1],
                        b: src_data[index],
                    });
                    dst_data[index + 2] = converted.r;
                    dst_data[index + 1] = converted.g;
                    dst_data[index] = converted.b;
                    index += 3;
                }
            }
            PackedChannels::Rgba => {
                let len = width * 4;
                let src_data = &src_row.data()[..len];
                let dst_data = &mut dst_row.data()[..len];
                let mut index = 0;
                while index < len {
                    let converted = convert(Rgb8 {
                        r: src_data[index],
                        g: src_data[index + 1],
                        b: src_data[index + 2],
                    });
                    dst_data[index] = converted.r;
                    dst_data[index + 1] = converted.g;
                    dst_data[index + 2] = converted.b;
                    dst_data[index + 3] = src_data[index + 3];
                    index += 4;
                }
            }
            PackedChannels::Bgra => {
                let len = width * 4;
                let src_data = &src_row.data()[..len];
                let dst_data = &mut dst_row.data()[..len];
                let mut index = 0;
                while index < len {
                    let converted = convert(Rgb8 {
                        r: src_data[index + 2],
                        g: src_data[index + 1],
                        b: src_data[index],
                    });
                    dst_data[index + 2] = converted.r;
                    dst_data[index + 1] = converted.g;
                    dst_data[index] = converted.b;
                    dst_data[index + 3] = src_data[index + 3];
                    index += 4;
                }
            }
        }
    });
    result
}

fn copy_packed_channel_order_rows(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let plan = PackedColorConversionPlan::new(src_channels, dst_channels);
    if plan.mode == PackedConversionMode::AlphaChange {
        return copy_packed_alpha_change_rows(src_channels, width, src, dst);
    }
    if plan.mode == PackedConversionMode::RgbBgrSwap {
        return copy_packed_rgb_bgr_swap_rows(src_channels, width, src, dst);
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "packed color conversion source row is outside frame data",
            });
            return;
        };
        for (src_pixel, dst_pixel) in src_row
            .data()
            .chunks_exact(plan.src_bpp)
            .zip(dst_row.data().chunks_exact_mut(plan.dst_bpp))
            .take(width)
        {
            dst_pixel[plan.dst_offsets.r] = src_pixel[plan.src_offsets.r];
            dst_pixel[plan.dst_offsets.g] = src_pixel[plan.src_offsets.g];
            dst_pixel[plan.dst_offsets.b] = src_pixel[plan.src_offsets.b];
            if let Some(dst_a) = plan.dst_offsets.a {
                dst_pixel[dst_a] = plan
                    .src_offsets
                    .a
                    .map(|src_a| src_pixel[src_a])
                    .unwrap_or(255);
            }
        }
    });
    result
}

fn copy_packed_alpha_change_rows(
    src_channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "packed color conversion source row is outside frame data",
            });
            return;
        };
        match src_channels {
            PackedChannels::Rgb => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(3)
                    .zip(dst_row.data().chunks_exact_mut(4))
                    .take(width)
                {
                    dst_pixel[0] = src_pixel[0];
                    dst_pixel[1] = src_pixel[1];
                    dst_pixel[2] = src_pixel[2];
                    dst_pixel[3] = 255;
                }
            }
            PackedChannels::Rgba => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(4)
                    .zip(dst_row.data().chunks_exact_mut(3))
                    .take(width)
                {
                    dst_pixel[0] = src_pixel[0];
                    dst_pixel[1] = src_pixel[1];
                    dst_pixel[2] = src_pixel[2];
                }
            }
            PackedChannels::Bgr => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(3)
                    .zip(dst_row.data().chunks_exact_mut(4))
                    .take(width)
                {
                    dst_pixel[0] = src_pixel[0];
                    dst_pixel[1] = src_pixel[1];
                    dst_pixel[2] = src_pixel[2];
                    dst_pixel[3] = 255;
                }
            }
            PackedChannels::Bgra => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(4)
                    .zip(dst_row.data().chunks_exact_mut(3))
                    .take(width)
                {
                    dst_pixel[0] = src_pixel[0];
                    dst_pixel[1] = src_pixel[1];
                    dst_pixel[2] = src_pixel[2];
                }
            }
        }
    });
    result
}

fn copy_packed_rgb_bgr_swap_rows(
    src_channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "packed color conversion source row is outside frame data",
            });
            return;
        };
        match src_channels {
            PackedChannels::Rgb | PackedChannels::Bgr => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(3)
                    .zip(dst_row.data().chunks_exact_mut(3))
                    .take(width)
                {
                    dst_pixel[0] = src_pixel[2];
                    dst_pixel[1] = src_pixel[1];
                    dst_pixel[2] = src_pixel[0];
                }
            }
            PackedChannels::Rgba | PackedChannels::Bgra => {
                swap_rgb_bgr_packed_row(src_channels, width, src_row.data(), dst_row.data());
            }
        }
    });
    result
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PackedConversionMode {
    SameLayout,
    AlphaChange,
    RgbBgrSwap,
    MixedLayout,
}

#[derive(Clone, Copy, Debug)]
struct PackedColorConversionPlan {
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    src_bpp: usize,
    dst_bpp: usize,
    src_offsets: RgbaOffsets,
    dst_offsets: RgbaOffsets,
    mode: PackedConversionMode,
}

impl PackedColorConversionPlan {
    fn new(src_channels: PackedChannels, dst_channels: PackedChannels) -> Self {
        let mode = if src_channels == dst_channels {
            PackedConversionMode::SameLayout
        } else if matches!(
            (src_channels, dst_channels),
            (PackedChannels::Rgb, PackedChannels::Rgba)
                | (PackedChannels::Rgba, PackedChannels::Rgb)
                | (PackedChannels::Bgr, PackedChannels::Bgra)
                | (PackedChannels::Bgra, PackedChannels::Bgr)
        ) {
            PackedConversionMode::AlphaChange
        } else if matches!(
            (src_channels, dst_channels),
            (PackedChannels::Rgb, PackedChannels::Bgr)
                | (PackedChannels::Bgr, PackedChannels::Rgb)
                | (PackedChannels::Rgba, PackedChannels::Bgra)
                | (PackedChannels::Bgra, PackedChannels::Rgba)
        ) {
            PackedConversionMode::RgbBgrSwap
        } else {
            PackedConversionMode::MixedLayout
        };
        Self {
            src_channels,
            dst_channels,
            src_bpp: src_channels.bytes_per_pixel(),
            dst_bpp: dst_channels.bytes_per_pixel(),
            src_offsets: rgba_offsets(src_channels),
            dst_offsets: rgba_offsets(dst_channels),
            mode,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct RgbaOffsets {
    r: usize,
    g: usize,
    b: usize,
    a: Option<usize>,
}

fn rgba_offsets(channels: PackedChannels) -> RgbaOffsets {
    match channels {
        PackedChannels::Rgb => RgbaOffsets {
            r: 0,
            g: 1,
            b: 2,
            a: None,
        },
        PackedChannels::Bgr => RgbaOffsets {
            r: 2,
            g: 1,
            b: 0,
            a: None,
        },
        PackedChannels::Rgba => RgbaOffsets {
            r: 0,
            g: 1,
            b: 2,
            a: Some(3),
        },
        PackedChannels::Bgra => RgbaOffsets {
            r: 2,
            g: 1,
            b: 0,
            a: Some(3),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_conversion_plan_classifies_layout_modes() {
        let cases = [
            (
                PackedChannels::Rgb,
                PackedChannels::Rgb,
                PackedConversionMode::SameLayout,
            ),
            (
                PackedChannels::Rgb,
                PackedChannels::Rgba,
                PackedConversionMode::AlphaChange,
            ),
            (
                PackedChannels::Bgra,
                PackedChannels::Bgr,
                PackedConversionMode::AlphaChange,
            ),
            (
                PackedChannels::Rgb,
                PackedChannels::Bgr,
                PackedConversionMode::RgbBgrSwap,
            ),
            (
                PackedChannels::Rgba,
                PackedChannels::Bgra,
                PackedConversionMode::RgbBgrSwap,
            ),
            (
                PackedChannels::Rgb,
                PackedChannels::Bgra,
                PackedConversionMode::MixedLayout,
            ),
            (
                PackedChannels::Bgra,
                PackedChannels::Rgb,
                PackedConversionMode::MixedLayout,
            ),
        ];

        for (src, dst, expected) in cases {
            let plan = PackedColorConversionPlan::new(src, dst);
            assert_eq!(plan.src_channels, src);
            assert_eq!(plan.dst_channels, dst);
            assert_eq!(plan.src_bpp, src.bytes_per_pixel());
            assert_eq!(plan.dst_bpp, dst.bytes_per_pixel());
            assert_eq!(plan.mode, expected, "{src:?}->{dst:?}");
        }
    }
}
