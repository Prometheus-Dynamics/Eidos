use super::*;
use eidos_core::{
    CvBackendKind, CvEventKind, CvInstrumentedOp, CvMetricsLevel, CvOperationId, CvParallelismKind,
    CvPathKind, FourCc, FrameLease, FrameLeaseCompat as _, cv_path_declaration,
};
use eidos_sampling::{BorderMode, border_coord};
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};
mod affine;
mod call_overhead;
mod edge_routes;
mod fast_paths;
mod kernel_interp;
mod linear_fixed;
mod parallel_warp;
mod perspective;
mod remap_apply;
mod remap_plan;
mod resize_crop;
mod undistort;
mod vector_routes;

fn luma_frame(width: u32, height: u32, stride_padding: usize, pixels: &[u8]) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize { width, height })
        .stride_padding(stride_padding)
        .build()
        .expect("frame");
    {
        let mut write = frame.write().expect("write");
        let plane = write.plane(0).expect("plane");
        let stride = plane.stride;
        let width = width as usize;
        for (index, value) in pixels.iter().enumerate() {
            let y = index / width;
            let x = index % width;
            plane.data[y * stride + x] = *value;
        }
    }
    frame
}

fn visible_luma_bytes(frame: &FrameLease, width: usize, height: usize) -> Vec<u8> {
    visible_plane_bytes(frame, width, height)
}

fn visible_plane_bytes(frame: &FrameLease, row_bytes: usize, height: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(row_bytes * height);
    let plane = frame.planes().pop().expect("plane");
    let stride = plane.stride();
    for y in 0..height {
        let start = y * stride;
        out.extend_from_slice(&plane.data()[start..start + row_bytes]);
    }
    out
}

fn assert_padding_bytes(
    frame: &FrameLease,
    visible_row_bytes: usize,
    height: usize,
    padding: usize,
) {
    let plane = frame.planes().pop().expect("plane");
    let stride = plane.stride();
    for y in 0..height {
        let start = y * stride + visible_row_bytes;
        assert_eq!(
            &plane.data()[start..start + padding],
            vec![0xA5; padding].as_slice(),
            "padding row {y}"
        );
    }
}

fn resize_nearest_oracle(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dst_height: usize,
) -> Vec<u8> {
    let mut out = vec![0; dst_width * dst_height];
    for dy in 0..dst_height {
        let sy = dy * src_height / dst_height;
        for dx in 0..dst_width {
            let sx = dx * src_width / dst_width;
            out[dy * dst_width + dx] = src[sy * src_width + sx];
        }
    }
    out
}

fn resize_linear_oracle(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dst_height: usize,
) -> Vec<u8> {
    let mut out = vec![0; dst_width * dst_height];
    for dy in 0..dst_height {
        let fy = ((dy as f64 + 0.5) * src_height as f64 / dst_height as f64 - 0.5)
            .clamp(0.0, (src_height - 1) as f64);
        let y0 = fy.floor() as usize;
        let y1 = (y0 + 1).min(src_height - 1);
        let wy = fy - y0 as f64;
        for dx in 0..dst_width {
            let fx = ((dx as f64 + 0.5) * src_width as f64 / dst_width as f64 - 0.5)
                .clamp(0.0, (src_width - 1) as f64);
            let x0 = fx.floor() as usize;
            let x1 = (x0 + 1).min(src_width - 1);
            let wx = fx - x0 as f64;
            let p00 = src[y0 * src_width + x0] as f64;
            let p10 = src[y0 * src_width + x1] as f64;
            let p01 = src[y1 * src_width + x0] as f64;
            let p11 = src[y1 * src_width + x1] as f64;
            let top = p00 * (1.0 - wx) + p10 * wx;
            let bottom = p01 * (1.0 - wx) + p11 * wx;
            out[dy * dst_width + dx] = (top * (1.0 - wy) + bottom * wy).round() as u8;
        }
    }
    out
}

fn resize_area_oracle(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dst_height: usize,
) -> Vec<u8> {
    let scale_x = src_width / dst_width;
    let scale_y = src_height / dst_height;
    let area = (scale_x * scale_y) as u32;
    let mut out = vec![0; dst_width * dst_height];
    for dy in 0..dst_height {
        for dx in 0..dst_width {
            let mut sum = 0u32;
            for oy in 0..scale_y {
                for ox in 0..scale_x {
                    sum += u32::from(src[(dy * scale_y + oy) * src_width + (dx * scale_x + ox)]);
                }
            }
            out[dy * dst_width + dx] = ((sum + area / 2) / area) as u8;
        }
    }
    out
}

fn rotate_luma_oracle(src: &[u8], width: usize, height: usize, rotation: Rotation) -> Vec<u8> {
    let (dst_width, dst_height) = match rotation {
        Rotation::Rotate90 | Rotation::Rotate270 => (height, width),
        Rotation::Rotate180 => (width, height),
    };
    let mut out = vec![0; dst_width * dst_height];
    for dy in 0..dst_height {
        for dx in 0..dst_width {
            let (sx, sy) = match rotation {
                Rotation::Rotate90 => (dy, height - 1 - dx),
                Rotation::Rotate180 => (width - 1 - dx, height - 1 - dy),
                Rotation::Rotate270 => (width - 1 - dy, dx),
            };
            out[dy * dst_width + dx] = src[sy * width + sx];
        }
    }
    out
}

fn flip_luma_oracle(src: &[u8], width: usize, height: usize, axis: FlipAxis) -> Vec<u8> {
    let mut out = vec![0; width * height];
    for dy in 0..height {
        for dx in 0..width {
            let sx = match axis {
                FlipAxis::Horizontal | FlipAxis::Both => width - 1 - dx,
                FlipAxis::Vertical => dx,
            };
            let sy = match axis {
                FlipAxis::Vertical | FlipAxis::Both => height - 1 - dy,
                FlipAxis::Horizontal => dy,
            };
            out[dy * width + dx] = src[sy * width + sx];
        }
    }
    out
}

fn crop_luma_oracle(src: &[u8], src_width: usize, rect: RectI) -> Vec<u8> {
    let mut out = Vec::with_capacity((rect.width * rect.height) as usize);
    for y in rect.y..rect.y + rect.height as i32 {
        let start = y as usize * src_width + rect.x as usize;
        out.extend_from_slice(&src[start..start + rect.width as usize]);
    }
    out
}

fn remap_linear_constant_oracle(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    map: &[PointF],
    border_value: u8,
) -> Vec<u8> {
    map.iter()
        .map(|point| {
            if !point.x.is_finite() || !point.y.is_finite() {
                return border_value;
            }
            let x0 = point.x.floor();
            let y0 = point.y.floor();
            let wx = point.x - x0;
            let wy = point.y - y0;
            let x0 = x0 as i32;
            let y0 = y0 as i32;
            let p00 = sample_constant(src, src_width, src_height, x0, y0, border_value) as f32;
            let p10 = sample_constant(src, src_width, src_height, x0 + 1, y0, border_value) as f32;
            let p01 = sample_constant(src, src_width, src_height, x0, y0 + 1, border_value) as f32;
            let p11 =
                sample_constant(src, src_width, src_height, x0 + 1, y0 + 1, border_value) as f32;
            let top = p00 * (1.0 - wx) + p10 * wx;
            let bottom = p01 * (1.0 - wx) + p11 * wx;
            (top * (1.0 - wy) + bottom * wy).round().clamp(0.0, 255.0) as u8
        })
        .collect()
}

fn remap_nearest_luma_oracle(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    map: &[PointF],
    border: BorderMode,
) -> Vec<u8> {
    map.iter()
        .map(|point| {
            if !point.x.is_finite() || !point.y.is_finite() {
                return border_fallback(border);
            }
            sample_border(
                src,
                src_width,
                src_height,
                point.x.round() as i32,
                point.y.round() as i32,
                border,
            )
        })
        .collect()
}

fn remap_linear_luma_oracle(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    map: &[PointF],
    border: BorderMode,
) -> Vec<u8> {
    map.iter()
        .map(|point| {
            if !point.x.is_finite() || !point.y.is_finite() {
                return border_fallback(border);
            }
            let x0 = point.x.floor();
            let y0 = point.y.floor();
            let wx = point.x - x0;
            let wy = point.y - y0;
            let x0 = x0 as i32;
            let y0 = y0 as i32;
            let p00 = sample_border(src, src_width, src_height, x0, y0, border) as f32;
            let p10 = sample_border(src, src_width, src_height, x0 + 1, y0, border) as f32;
            let p01 = sample_border(src, src_width, src_height, x0, y0 + 1, border) as f32;
            let p11 = sample_border(src, src_width, src_height, x0 + 1, y0 + 1, border) as f32;
            let top = p00 * (1.0 - wx) + p10 * wx;
            let bottom = p01 * (1.0 - wx) + p11 * wx;
            (top * (1.0 - wy) + bottom * wy).round().clamp(0.0, 255.0) as u8
        })
        .collect()
}

fn packed4_linear_clamp_oracle(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dst_height: usize,
    tx: f32,
    ty: f32,
) -> Vec<u8> {
    let mut out = vec![0; dst_width * dst_height * 4];
    for y in 0..dst_height {
        for x in 0..dst_width {
            let sx = x as f32 + tx;
            let sy = y as f32 + ty;
            let x0 = sx.floor() as i32;
            let y0 = sy.floor() as i32;
            let wx = sx - x0 as f32;
            let wy = sy - y0 as f32;
            for channel in 0..4 {
                let p00 = packed4_clamp_sample(src, src_width, src_height, x0, y0, channel) as f32;
                let p10 =
                    packed4_clamp_sample(src, src_width, src_height, x0 + 1, y0, channel) as f32;
                let p01 =
                    packed4_clamp_sample(src, src_width, src_height, x0, y0 + 1, channel) as f32;
                let p11 = packed4_clamp_sample(src, src_width, src_height, x0 + 1, y0 + 1, channel)
                    as f32;
                let top = p00 * (1.0 - wx) + p10 * wx;
                let bottom = p01 * (1.0 - wx) + p11 * wx;
                out[(y * dst_width + x) * 4 + channel] =
                    (top * (1.0 - wy) + bottom * wy).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

fn packed4_linear_map_clamp_oracle(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    map: &[PointF],
) -> Vec<u8> {
    let mut out = vec![0; map.len() * 4];
    for (index, point) in map.iter().enumerate() {
        let x0 = point.x.floor() as i32;
        let y0 = point.y.floor() as i32;
        let wx = point.x - x0 as f32;
        let wy = point.y - y0 as f32;
        for channel in 0..4 {
            let p00 = packed4_clamp_sample(src, src_width, src_height, x0, y0, channel) as f32;
            let p10 = packed4_clamp_sample(src, src_width, src_height, x0 + 1, y0, channel) as f32;
            let p01 = packed4_clamp_sample(src, src_width, src_height, x0, y0 + 1, channel) as f32;
            let p11 =
                packed4_clamp_sample(src, src_width, src_height, x0 + 1, y0 + 1, channel) as f32;
            let top = p00 * (1.0 - wx) + p10 * wx;
            let bottom = p01 * (1.0 - wx) + p11 * wx;
            out[index * 4 + channel] =
                (top * (1.0 - wy) + bottom * wy).round().clamp(0.0, 255.0) as u8;
        }
    }
    out
}

fn packed3_linear_clamp_oracle(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dst_height: usize,
    tx: f32,
    ty: f32,
) -> Vec<u8> {
    let mut out = vec![0; dst_width * dst_height * 3];
    for y in 0..dst_height {
        for x in 0..dst_width {
            let sx = x as f32 + tx;
            let sy = y as f32 + ty;
            let x0 = sx.floor() as i32;
            let y0 = sy.floor() as i32;
            let wx = sx - x0 as f32;
            let wy = sy - y0 as f32;
            for channel in 0..3 {
                let p00 = packed3_clamp_sample(src, src_width, src_height, x0, y0, channel) as f32;
                let p10 =
                    packed3_clamp_sample(src, src_width, src_height, x0 + 1, y0, channel) as f32;
                let p01 =
                    packed3_clamp_sample(src, src_width, src_height, x0, y0 + 1, channel) as f32;
                let p11 = packed3_clamp_sample(src, src_width, src_height, x0 + 1, y0 + 1, channel)
                    as f32;
                let top = p00 * (1.0 - wx) + p10 * wx;
                let bottom = p01 * (1.0 - wx) + p11 * wx;
                out[(y * dst_width + x) * 3 + channel] =
                    (top * (1.0 - wy) + bottom * wy).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

fn packed3_linear_map_clamp_oracle(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    map: &[PointF],
) -> Vec<u8> {
    let mut out = vec![0; map.len() * 3];
    for (index, point) in map.iter().enumerate() {
        let x0 = point.x.floor() as i32;
        let y0 = point.y.floor() as i32;
        let wx = point.x - x0 as f32;
        let wy = point.y - y0 as f32;
        for channel in 0..3 {
            let p00 = packed3_clamp_sample(src, src_width, src_height, x0, y0, channel) as f32;
            let p10 = packed3_clamp_sample(src, src_width, src_height, x0 + 1, y0, channel) as f32;
            let p01 = packed3_clamp_sample(src, src_width, src_height, x0, y0 + 1, channel) as f32;
            let p11 =
                packed3_clamp_sample(src, src_width, src_height, x0 + 1, y0 + 1, channel) as f32;
            let top = p00 * (1.0 - wx) + p10 * wx;
            let bottom = p01 * (1.0 - wx) + p11 * wx;
            out[index * 3 + channel] =
                (top * (1.0 - wy) + bottom * wy).round().clamp(0.0, 255.0) as u8;
        }
    }
    out
}

fn packed3_clamp_sample(
    src: &[u8],
    width: usize,
    height: usize,
    x: i32,
    y: i32,
    channel: usize,
) -> u8 {
    let x = x.clamp(0, width.saturating_sub(1) as i32) as usize;
    let y = y.clamp(0, height.saturating_sub(1) as i32) as usize;
    src[(y * width + x) * 3 + channel]
}

fn packed4_clamp_sample(
    src: &[u8],
    width: usize,
    height: usize,
    x: i32,
    y: i32,
    channel: usize,
) -> u8 {
    let x = x.clamp(0, width.saturating_sub(1) as i32) as usize;
    let y = y.clamp(0, height.saturating_sub(1) as i32) as usize;
    src[(y * width + x) * 4 + channel]
}

fn sample_border(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    x: i32,
    y: i32,
    border: BorderMode,
) -> u8 {
    let Some((x, y)) = border_coord(border, src_width, src_height, x, y) else {
        return border_fallback(border);
    };
    src[y * src_width + x]
}

fn border_fallback(border: BorderMode) -> u8 {
    match border {
        BorderMode::Constant(value) => value,
        BorderMode::Transparent => 0,
        BorderMode::Skip => panic!("skip border is an error path, not a pixel fallback"),
        BorderMode::Clamp | BorderMode::Mirror | BorderMode::Repeat | BorderMode::Reflect101 => 0,
    }
}

fn sample_constant(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    x: i32,
    y: i32,
    border_value: u8,
) -> u8 {
    if x < 0 || y < 0 || x as usize >= src_width || y as usize >= src_height {
        border_value
    } else {
        src[y as usize * src_width + x as usize]
    }
}

#[test]
fn allocate_output_sizes_rotations_and_round_trips_through_bytes() {
    let (width, height) = (6u32, 4u32);
    let source: Vec<u8> = (0..width * height).map(|value| value as u8).collect();
    let mut src = eidos_frame::from_bytes(FourCc::R8, width, height, &source).expect("source");
    let mut entry = *src.entry();
    entry.timestamp_ns = 9;
    src.set_entry(entry).expect("set entry");

    for rotation in [Rotation::Rotate90, Rotation::Rotate180, Rotation::Rotate270] {
        let mut dst = FrameRotator::allocate_output(&src, rotation).expect("rotation output");
        let descriptor = dst.descriptor();
        assert_eq!(
            (descriptor.width, descriptor.height),
            rotation.output_size(width, height)
        );
        assert_eq!(dst.timestamp_ns(), 9);

        FrameRotator::new()
            .apply(RotateArgs {
                src: (&src).into(),
                dst: &mut dst,
                rotation,
            })
            .expect("rotate");
        assert_eq!(
            dst.to_visible_vec().expect("rotated bytes"),
            rotate_luma_oracle(&source, width as usize, height as usize, rotation),
            "{rotation:?}"
        );
    }

    let mut wrong = eidos_frame::allocate(FourCc::R8, width, height).expect("unrotated size");
    assert!(matches!(
        FrameRotator::new().apply(RotateArgs {
            src: (&src).into(),
            dst: &mut wrong,
            rotation: Rotation::Rotate90,
        }),
        Err(EidosError::IncompatibleFrames { .. })
    ));
}
