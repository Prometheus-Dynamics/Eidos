pub(crate) use super::*;
pub(crate) fn validate_warp_frames(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
) -> EidosResult<()> {
    validate_compatible_format(src, dst)?;
    validate_no_alias_if_required(src, dst)?;
    let readable = validate_readable(src)?;
    validate_writable(dst)?;
    match readable.format_class() {
        FrameFormatClass::Luma8 | FrameFormatClass::PackedColor(_) => Ok(()),
        _ => Err(EidosError::UnsupportedFormat {
            fourcc: src.descriptor().fourcc,
        }),
    }
}

pub(crate) fn remap_rows<F>(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    interpolation: Interpolation,
    border: BorderMode,
    mut map: F,
) -> EidosResult<()>
where
    F: FnMut(usize, usize) -> PointF,
{
    let format_class = validate_readable(src)?.format_class();
    let bpp = first_plane_bytes_per_pixel(format_class)?;
    let src_width = src.descriptor().width as usize;
    let src_height = src.descriptor().height as usize;
    let dst_width = dst.descriptor().width as usize;
    let src_rows = src.visible_rows(0)?;
    let mut dst_rows = dst.visible_rows_mut(0)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() {
            return;
        }
        if interpolation == Interpolation::Linear && border == BorderMode::Clamp && bpp == 1 {
            match try_fill_linear_luma_translation_remap_row(
                src_rows,
                src_width,
                src_height,
                dst_width,
                dy,
                dst_row.data(),
                &mut map,
            ) {
                Ok(true) => return,
                Ok(false) => {}
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
            for dx in 0..dst_width {
                let point = map(dx, dy);
                let sample = match sample_linear_luma_clamp(src_rows, src_width, src_height, point)
                {
                    Ok(sample) => sample,
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                };
                dst_row.data()[dx] = sample;
            }
            return;
        }
        if interpolation == Interpolation::Linear && border == BorderMode::Clamp && bpp == 4 {
            match try_fill_linear_packed4_translation_remap_row(
                src_rows,
                src_width,
                src_height,
                dst_width,
                dy,
                dst_row.data(),
                &mut map,
            ) {
                Ok(true) => return,
                Ok(false) => {}
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
        }
        if interpolation == Interpolation::Linear && border == BorderMode::Clamp && bpp == 3 {
            match try_fill_linear_packed3_translation_remap_row(
                src_rows,
                src_width,
                src_height,
                dst_width,
                dy,
                dst_row.data(),
                &mut map,
            ) {
                Ok(true) => return,
                Ok(false) => {}
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
        }
        for dx in 0..dst_width {
            let point = map(dx, dy);
            let sample = match interpolation {
                Interpolation::Nearest => {
                    sample_nearest(src_rows, src_width, src_height, bpp, border, point)
                }
                Interpolation::Linear => {
                    sample_linear(src_rows, src_width, src_height, bpp, border, point)
                }
                Interpolation::Area | Interpolation::Cubic | Interpolation::Lanczos3 => {
                    Err(EidosError::IncompatibleFrames {
                        reason: "warp/remap supports nearest and linear interpolation",
                    })
                }
            };
            let sample = match sample {
                Ok(sample) => sample,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            let dst_start = dx * bpp;
            let Some(dst_pixel) = dst_row.data().get_mut(dst_start..dst_start + bpp) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "warp destination pixel is outside row data",
                });
                return;
            };
            dst_pixel.copy_from_slice(&sample[..bpp]);
        }
    });
    result
}

pub(crate) fn remap_rows_window<F>(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    dst_window: RectI,
    interpolation: Interpolation,
    border: BorderMode,
    map: F,
) -> EidosResult<()>
where
    F: FnMut(usize, usize) -> PointF,
{
    let dst_width = dst.descriptor().width as usize;
    let dst_height = dst.descriptor().height as usize;
    let window = validate_dst_window(dst_window, dst_width, dst_height)?;
    remap_rows_validated_window(src, dst, window, interpolation, border, map)
}

pub(crate) fn remap_rows_validated_window<F>(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    window: RectI,
    interpolation: Interpolation,
    border: BorderMode,
    mut map: F,
) -> EidosResult<()>
where
    F: FnMut(usize, usize) -> PointF,
{
    let format_class = validate_readable(src)?.format_class();
    let bpp = first_plane_bytes_per_pixel(format_class)?;
    let src_width = src.descriptor().width as usize;
    let src_height = src.descriptor().height as usize;
    let src_rows = src.visible_rows(0)?;
    let mut dst_rows = dst.visible_rows_mut(0)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() || dy < window.y as usize || dy >= window.bottom() as usize {
            return;
        }
        for dx in window.x as usize..window.right() as usize {
            let point = map(dx, dy);
            let sample = match interpolation {
                Interpolation::Nearest => {
                    sample_nearest(src_rows, src_width, src_height, bpp, border, point)
                }
                Interpolation::Linear => {
                    sample_linear(src_rows, src_width, src_height, bpp, border, point)
                }
                Interpolation::Area | Interpolation::Cubic | Interpolation::Lanczos3 => {
                    Err(EidosError::IncompatibleFrames {
                        reason: "warp/remap supports nearest and linear interpolation",
                    })
                }
            };
            let sample = match sample {
                Ok(sample) => sample,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            let dst_start = dx * bpp;
            let Some(dst_pixel) = dst_row.data().get_mut(dst_start..dst_start + bpp) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "warp destination pixel is outside row data",
                });
                return;
            };
            dst_pixel.copy_from_slice(&sample[..bpp]);
        }
    });
    result
}

pub(crate) fn validate_dst_window(
    window: RectI,
    dst_width: usize,
    dst_height: usize,
) -> EidosResult<RectI> {
    if window.x < 0
        || window.y < 0
        || window.width == 0
        || window.height == 0
        || window.right() as usize > dst_width
        || window.bottom() as usize > dst_height
    {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp destination window is outside destination bounds",
        });
    }
    Ok(window)
}

fn try_fill_linear_luma_translation_remap_row<F>(
    src_rows: eidos_core::VisibleRows<'_>,
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dy: usize,
    dst: &mut [u8],
    map: &mut F,
) -> EidosResult<bool>
where
    F: FnMut(usize, usize) -> PointF,
{
    if dst_width == 0 || src_width == 0 || src_height == 0 {
        return Ok(dst_width == 0);
    }
    let first = map(0, dy);
    if !first.x.is_finite() || !first.y.is_finite() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp source coordinate is outside a sampleable frame",
        });
    }
    let tx = first.x;
    let y0f = first.y.floor();
    let wy = first.y - y0f;
    for dx in 1..dst_width {
        let point = map(dx, dy);
        if !point.x.is_finite() || !point.y.is_finite() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "warp source coordinate is outside a sampleable frame",
            });
        }
        if point.y != first.y || point.x != dx as f32 + tx {
            return Ok(false);
        }
    }
    let y0 = clamp_i32_to_index(y0f as i32, src_height);
    let y1 = clamp_i32_to_index((y0f as i32).saturating_add(1), src_height);
    let row0 = src_rows.row(y0).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "warp source row is outside frame data",
    })?;
    let row1 = src_rows.row(y1).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "warp source row is outside frame data",
    })?;
    let Some(row0) = row0.data().get(..src_width) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp linear source row is shorter than visible width",
        });
    };
    let Some(row1) = row1.data().get(..src_width) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp linear source row is shorter than visible width",
        });
    };
    let Some(dst) = dst.get_mut(..dst_width) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp linear destination row is shorter than visible width",
        });
    };
    fill_linear_translation_luma_row(row0, row1, dst, src_width, tx, wy);
    Ok(true)
}

fn try_fill_linear_packed4_translation_remap_row<F>(
    src_rows: eidos_core::VisibleRows<'_>,
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dy: usize,
    dst: &mut [u8],
    map: &mut F,
) -> EidosResult<bool>
where
    F: FnMut(usize, usize) -> PointF,
{
    if dst_width == 0 || src_width == 0 || src_height == 0 {
        return Ok(dst_width == 0);
    }
    let first = map(0, dy);
    if !first.x.is_finite() || !first.y.is_finite() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp source coordinate is outside a sampleable frame",
        });
    }
    let tx = first.x;
    let y0f = first.y.floor();
    let wy = first.y - y0f;
    for dx in 1..dst_width {
        let point = map(dx, dy);
        if !point.x.is_finite() || !point.y.is_finite() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "warp source coordinate is outside a sampleable frame",
            });
        }
        if point.y != first.y || point.x != dx as f32 + tx {
            return Ok(false);
        }
    }
    let y0 = clamp_i32_to_index(y0f as i32, src_height);
    let y1 = clamp_i32_to_index((y0f as i32).saturating_add(1), src_height);
    let row0 = src_rows.row(y0).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "warp source row is outside frame data",
    })?;
    let row1 = src_rows.row(y1).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "warp source row is outside frame data",
    })?;
    let src_len = src_width.saturating_mul(4);
    let dst_len = dst_width.saturating_mul(4);
    let Some(row0) = row0.data().get(..src_len) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp linear source row is shorter than visible width",
        });
    };
    let Some(row1) = row1.data().get(..src_len) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp linear source row is shorter than visible width",
        });
    };
    let Some(dst) = dst.get_mut(..dst_len) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp linear destination row is shorter than visible width",
        });
    };
    fill_linear_translation_packed4_row(row0, row1, dst, src_width, tx, wy);
    Ok(true)
}

fn try_fill_linear_packed3_translation_remap_row<F>(
    src_rows: eidos_core::VisibleRows<'_>,
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dy: usize,
    dst: &mut [u8],
    map: &mut F,
) -> EidosResult<bool>
where
    F: FnMut(usize, usize) -> PointF,
{
    if dst_width == 0 || src_width == 0 || src_height == 0 {
        return Ok(dst_width == 0);
    }
    let first = map(0, dy);
    if !first.x.is_finite() || !first.y.is_finite() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp source coordinate is outside a sampleable frame",
        });
    }
    let tx = first.x;
    let y0f = first.y.floor();
    let wy = first.y - y0f;
    for dx in 1..dst_width {
        let point = map(dx, dy);
        if !point.x.is_finite() || !point.y.is_finite() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "warp source coordinate is outside a sampleable frame",
            });
        }
        if point.y != first.y || point.x != dx as f32 + tx {
            return Ok(false);
        }
    }
    let y0 = clamp_i32_to_index(y0f as i32, src_height);
    let y1 = clamp_i32_to_index((y0f as i32).saturating_add(1), src_height);
    let row0 = src_rows.row(y0).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "warp source row is outside frame data",
    })?;
    let row1 = src_rows.row(y1).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "warp source row is outside frame data",
    })?;
    let src_len = src_width.saturating_mul(3);
    let dst_len = dst_width.saturating_mul(3);
    let Some(row0) = row0.data().get(..src_len) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp linear source row is shorter than visible width",
        });
    };
    let Some(row1) = row1.data().get(..src_len) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp linear source row is shorter than visible width",
        });
    };
    let Some(dst) = dst.get_mut(..dst_len) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp linear destination row is shorter than visible width",
        });
    };
    fill_linear_translation_packed_row(row0, row1, dst, src_width, 3, tx, wy);
    Ok(true)
}

#[inline(always)]
pub(crate) fn sample_linear_luma_clamp(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    point: PointF,
) -> EidosResult<u8> {
    if !point.x.is_finite() || !point.y.is_finite() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp source coordinate is outside a sampleable frame",
        });
    }
    if width == 0 || height == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp source coordinate is outside a sampleable frame",
        });
    }
    let x0f = point.x.floor();
    let y0f = point.y.floor();
    let wx = point.x - x0f;
    let wy = point.y - y0f;
    let x0 = clamp_i32_to_index(x0f as i32, width);
    let y0 = clamp_i32_to_index(y0f as i32, height);
    let x1 = clamp_i32_to_index((x0f as i32).saturating_add(1), width);
    let y1 = clamp_i32_to_index((y0f as i32).saturating_add(1), height);
    let row0 = rows.row(y0).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "warp source row is outside frame data",
    })?;
    let row1 = rows.row(y1).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "warp source row is outside frame data",
    })?;
    let p00 = row0.data()[x0] as f32;
    let p10 = row0.data()[x1] as f32;
    let p01 = row1.data()[x0] as f32;
    let p11 = row1.data()[x1] as f32;
    let top = p00.mul_add(1.0 - wx, p10 * wx);
    let bottom = p01.mul_add(1.0 - wx, p11 * wx);
    Ok(top.mul_add(1.0 - wy, bottom * wy).round().clamp(0.0, 255.0) as u8)
}

#[inline(always)]
fn clamp_i32_to_index(value: i32, len: usize) -> usize {
    if value <= 0 {
        0
    } else {
        (value as usize).min(len - 1)
    }
}

pub(crate) fn sample_nearest(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    bpp: usize,
    border: BorderMode,
    point: PointF,
) -> EidosResult<[u8; 4]> {
    if !point.x.is_finite() || !point.y.is_finite() {
        return constant_or_invalid(border);
    }
    sample_integer(
        rows,
        width,
        height,
        bpp,
        border,
        point.x.round() as i32,
        point.y.round() as i32,
    )
}

pub(crate) fn sample_linear(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    bpp: usize,
    border: BorderMode,
    point: PointF,
) -> EidosResult<[u8; 4]> {
    if !point.x.is_finite() || !point.y.is_finite() {
        return constant_or_invalid(border);
    }
    let x0 = point.x.floor();
    let y0 = point.y.floor();
    let wx = point.x - x0;
    let wy = point.y - y0;
    let x0 = x0 as i32;
    let y0 = y0 as i32;
    let p00 = sample_integer(rows, width, height, bpp, border, x0, y0)?;
    let p10 = sample_integer(rows, width, height, bpp, border, x0.saturating_add(1), y0)?;
    let p01 = sample_integer(rows, width, height, bpp, border, x0, y0.saturating_add(1))?;
    let p11 = sample_integer(
        rows,
        width,
        height,
        bpp,
        border,
        x0.saturating_add(1),
        y0.saturating_add(1),
    )?;
    let mut out = [0u8; 4];
    for channel in 0..bpp {
        let top = (p00[channel] as f32).mul_add(1.0 - wx, p10[channel] as f32 * wx);
        let bottom = (p01[channel] as f32).mul_add(1.0 - wx, p11[channel] as f32 * wx);
        out[channel] = top.mul_add(1.0 - wy, bottom * wy).round().clamp(0.0, 255.0) as u8;
    }
    Ok(out)
}

pub(crate) fn sample_integer(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    bpp: usize,
    border: BorderMode,
    x: i32,
    y: i32,
) -> EidosResult<[u8; 4]> {
    let Some((x, y)) = border_coord(border, width, height, x, y) else {
        return constant_or_invalid(border);
    };
    let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "warp source row is outside frame data",
    })?;
    let start = x
        .checked_mul(bpp)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "warp source pixel byte offset overflowed",
        })?;
    let pixel = row
        .data()
        .get(start..start + bpp)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "warp source pixel is outside row data",
        })?;
    let mut out = [0u8; 4];
    out[..bpp].copy_from_slice(pixel);
    Ok(out)
}

pub(crate) fn constant_or_invalid(border: BorderMode) -> EidosResult<[u8; 4]> {
    match border {
        BorderMode::Constant(value) => Ok([value; 4]),
        BorderMode::Transparent => Ok([0; 4]),
        BorderMode::Skip => Err(EidosError::InvalidFrameDescriptor {
            reason: "warp source coordinate skipped by border policy",
        }),
        BorderMode::Clamp | BorderMode::Mirror | BorderMode::Repeat | BorderMode::Reflect101 => {
            Err(EidosError::InvalidFrameDescriptor {
                reason: "warp source coordinate is outside a sampleable frame",
            })
        }
    }
}
