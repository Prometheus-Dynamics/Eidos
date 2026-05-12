pub(crate) use super::*;
pub(crate) fn clamp_three_rows<'a>(
    src: LumaRows<'a>,
    y: usize,
    height: usize,
) -> EidosResult<[LumaRow<'a>; 3]> {
    let y0 = y.saturating_sub(1);
    let y2 = y.saturating_add(1).min(height.saturating_sub(1));
    Ok([src.row(y0)?, src.row(y)?, src.row(y2)?])
}

pub(crate) fn convolve_3x3_pixel_clamp_edge(
    rows: [LumaRow<'_>; 3],
    x: usize,
    width: usize,
    kernel: &[i16],
    divisor: i32,
    offset: i32,
) -> u8 {
    let x0 = x.saturating_sub(1);
    let x1 = x;
    let x2 = x.saturating_add(1).min(width.saturating_sub(1));
    convolve_3x3_samples(
        [
            fast_luma(rows[0], x0),
            fast_luma(rows[0], x1),
            fast_luma(rows[0], x2),
            fast_luma(rows[1], x0),
            fast_luma(rows[1], x1),
            fast_luma(rows[1], x2),
            fast_luma(rows[2], x0),
            fast_luma(rows[2], x1),
            fast_luma(rows[2], x2),
        ],
        kernel,
        divisor,
        offset,
    )
}

pub(crate) fn convolve_3x3_pixel_interior(
    rows: [LumaRow<'_>; 3],
    x: usize,
    kernel: &[i16],
    divisor: i32,
    offset: i32,
) -> u8 {
    convolve_3x3_samples(
        [
            fast_luma(rows[0], x - 1),
            fast_luma(rows[0], x),
            fast_luma(rows[0], x + 1),
            fast_luma(rows[1], x - 1),
            fast_luma(rows[1], x),
            fast_luma(rows[1], x + 1),
            fast_luma(rows[2], x - 1),
            fast_luma(rows[2], x),
            fast_luma(rows[2], x + 1),
        ],
        kernel,
        divisor,
        offset,
    )
}

pub(crate) fn convolve_3x3_samples(
    samples: [u8; 9],
    kernel: &[i16],
    divisor: i32,
    offset: i32,
) -> u8 {
    let mut sum = 0i32;
    for (sample, weight) in samples.into_iter().zip(kernel.iter().copied()) {
        sum += i32::from(sample) * i32::from(weight);
    }
    ((sum / divisor) + offset).clamp(0, 255) as u8
}

pub(crate) fn convolve_3x3_luma_slices_edge(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    x: usize,
    width: usize,
    kernel: &[i16],
    divisor: i32,
    offset: i32,
) -> u8 {
    let x0 = x.saturating_sub(1);
    let x1 = x;
    let x2 = x.saturating_add(1).min(width.saturating_sub(1));
    convolve_3x3_luma_slices_samples(a, b, c, x0, x1, x2, kernel, divisor, offset)
}

pub(crate) fn convolve_3x3_luma_slices_interior(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    x: usize,
    kernel: &[i16],
    divisor: i32,
    offset: i32,
) -> u8 {
    convolve_3x3_luma_slices_samples(a, b, c, x - 1, x, x + 1, kernel, divisor, offset)
}

pub(crate) fn convolve_3x3_luma_slices_samples(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    x0: usize,
    x1: usize,
    x2: usize,
    kernel: &[i16],
    divisor: i32,
    offset: i32,
) -> u8 {
    let sum = i32::from(a[x0]) * i32::from(kernel[0])
        + i32::from(a[x1]) * i32::from(kernel[1])
        + i32::from(a[x2]) * i32::from(kernel[2])
        + i32::from(b[x0]) * i32::from(kernel[3])
        + i32::from(b[x1]) * i32::from(kernel[4])
        + i32::from(b[x2]) * i32::from(kernel[5])
        + i32::from(c[x0]) * i32::from(kernel[6])
        + i32::from(c[x1]) * i32::from(kernel[7])
        + i32::from(c[x2]) * i32::from(kernel[8]);
    ((sum / divisor) + offset).clamp(0, 255) as u8
}

pub(crate) fn convolve_f32_3x3_pixel_clamp_edge(
    rows: [LumaRow<'_>; 3],
    x: usize,
    width: usize,
    config: &F32KernelConfig,
) -> u8 {
    let x0 = x.saturating_sub(1);
    let x1 = x;
    let x2 = x.saturating_add(1).min(width.saturating_sub(1));
    convolve_f32_3x3_samples(
        [
            fast_luma(rows[0], x0),
            fast_luma(rows[0], x1),
            fast_luma(rows[0], x2),
            fast_luma(rows[1], x0),
            fast_luma(rows[1], x1),
            fast_luma(rows[1], x2),
            fast_luma(rows[2], x0),
            fast_luma(rows[2], x1),
            fast_luma(rows[2], x2),
        ],
        config,
    )
}

pub(crate) fn convolve_f32_3x3_pixel_interior(
    rows: [LumaRow<'_>; 3],
    x: usize,
    config: &F32KernelConfig,
) -> u8 {
    convolve_f32_3x3_samples(
        [
            fast_luma(rows[0], x - 1),
            fast_luma(rows[0], x),
            fast_luma(rows[0], x + 1),
            fast_luma(rows[1], x - 1),
            fast_luma(rows[1], x),
            fast_luma(rows[1], x + 1),
            fast_luma(rows[2], x - 1),
            fast_luma(rows[2], x),
            fast_luma(rows[2], x + 1),
        ],
        config,
    )
}

pub(crate) fn convolve_f32_3x3_samples(samples: [u8; 9], config: &F32KernelConfig) -> u8 {
    let mut sum = 0.0f32;
    for (sample, weight) in samples.into_iter().zip(config.kernel.iter().copied()) {
        sum += f32::from(sample) * weight;
    }
    sum.mul_add(config.scale, config.offset)
        .round()
        .clamp(0.0, 255.0) as u8
}

pub(crate) fn convolve_f32_3x3_luma_slices_edge(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    x: usize,
    width: usize,
    config: &F32KernelConfig,
) -> u8 {
    let x0 = x.saturating_sub(1);
    let x1 = x;
    let x2 = x.saturating_add(1).min(width.saturating_sub(1));
    convolve_f32_3x3_luma_slices_samples(a, b, c, x0, x1, x2, config)
}

pub(crate) fn convolve_f32_3x3_luma_slices_interior(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    x: usize,
    config: &F32KernelConfig,
) -> u8 {
    convolve_f32_3x3_luma_slices_samples(a, b, c, x - 1, x, x + 1, config)
}

pub(crate) fn convolve_f32_3x3_luma_slices_samples(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    x0: usize,
    x1: usize,
    x2: usize,
    config: &F32KernelConfig,
) -> u8 {
    let sum = f32::from(a[x0]) * config.kernel[0]
        + f32::from(a[x1]) * config.kernel[1]
        + f32::from(a[x2]) * config.kernel[2]
        + f32::from(b[x0]) * config.kernel[3]
        + f32::from(b[x1]) * config.kernel[4]
        + f32::from(b[x2]) * config.kernel[5]
        + f32::from(c[x0]) * config.kernel[6]
        + f32::from(c[x1]) * config.kernel[7]
        + f32::from(c[x2]) * config.kernel[8];
    sum.mul_add(config.scale, config.offset)
        .round()
        .clamp(0.0, 255.0) as u8
}

pub(crate) fn cross_sharpen_pixel_clamp_edge(
    rows: [LumaRow<'_>; 3],
    x: usize,
    width: usize,
    offset: i32,
) -> u8 {
    let x0 = x.saturating_sub(1);
    let x1 = x;
    let x2 = x.saturating_add(1).min(width.saturating_sub(1));
    let [top, left, center, right, bottom] = cross_sharpen_samples_clamp(rows, x0, x1, x2);
    cross_sharpen_samples(top, left, center, right, bottom, offset)
}

pub(crate) fn cross_sharpen_pixel_interior(rows: [LumaRow<'_>; 3], x: usize, offset: i32) -> u8 {
    let [top, left, center, right, bottom] = cross_sharpen_samples_clamp(rows, x - 1, x, x + 1);
    cross_sharpen_samples(top, left, center, right, bottom, offset)
}

pub(crate) fn cross_sharpen_samples_clamp(
    rows: [LumaRow<'_>; 3],
    left: usize,
    center_x: usize,
    right: usize,
) -> [u8; 5] {
    match rows[0].kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            cross_sharpen_samples_strided(rows, left, center_x, right, 1)
        }
        LumaSourceKind::Yuyv => cross_sharpen_samples_strided(rows, left, center_x, right, 2),
        LumaSourceKind::PackedColor(channels) => {
            let stride = channels.bytes_per_pixel();
            match channels {
                PackedChannels::Rgb | PackedChannels::Rgba => {
                    cross_sharpen_samples_packed_rgb(rows, left, center_x, right, stride)
                }
                PackedChannels::Bgr | PackedChannels::Bgra => {
                    cross_sharpen_samples_packed_bgr(rows, left, center_x, right, stride)
                }
            }
        }
    }
}

pub(crate) fn cross_sharpen_samples_strided(
    rows: [LumaRow<'_>; 3],
    left: usize,
    center_x: usize,
    right: usize,
    stride: usize,
) -> [u8; 5] {
    let a = rows[0].data();
    let b = rows[1].data();
    let c = rows[2].data();
    [
        a[center_x * stride],
        b[left * stride],
        b[center_x * stride],
        b[right * stride],
        c[center_x * stride],
    ]
}

pub(crate) fn cross_sharpen_samples_packed_rgb(
    rows: [LumaRow<'_>; 3],
    left: usize,
    center_x: usize,
    right: usize,
    stride: usize,
) -> [u8; 5] {
    let a = rows[0].data();
    let b = rows[1].data();
    let c = rows[2].data();
    [
        packed_rgb_luma(a, center_x * stride),
        packed_rgb_luma(b, left * stride),
        packed_rgb_luma(b, center_x * stride),
        packed_rgb_luma(b, right * stride),
        packed_rgb_luma(c, center_x * stride),
    ]
}

pub(crate) fn cross_sharpen_samples_packed_bgr(
    rows: [LumaRow<'_>; 3],
    left: usize,
    center_x: usize,
    right: usize,
    stride: usize,
) -> [u8; 5] {
    let a = rows[0].data();
    let b = rows[1].data();
    let c = rows[2].data();
    [
        packed_bgr_luma(a, center_x * stride),
        packed_bgr_luma(b, left * stride),
        packed_bgr_luma(b, center_x * stride),
        packed_bgr_luma(b, right * stride),
        packed_bgr_luma(c, center_x * stride),
    ]
}

pub(crate) fn packed_rgb_luma(data: &[u8], start: usize) -> u8 {
    rgb_luma(data[start], data[start + 1], data[start + 2])
}

pub(crate) fn packed_bgr_luma(data: &[u8], start: usize) -> u8 {
    rgb_luma(data[start + 2], data[start + 1], data[start])
}

pub(crate) fn cross_sharpen_samples(
    top: u8,
    left: u8,
    center: u8,
    right: u8,
    bottom: u8,
    offset: i32,
) -> u8 {
    (i32::from(center) * 5
        - i32::from(top)
        - i32::from(left)
        - i32::from(right)
        - i32::from(bottom)
        + offset)
        .clamp(0, 255) as u8
}

#[inline(always)]
pub(crate) fn cross_sharpen_luma_slices(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    left: usize,
    center: usize,
    right: usize,
    offset: i32,
) -> u8 {
    (i32::from(b[center]) * 5
        - i32::from(a[center])
        - i32::from(b[left])
        - i32::from(b[right])
        - i32::from(c[center])
        + offset)
        .clamp(0, 255) as u8
}

#[inline]
pub(crate) fn write_cross_sharpen_luma_row(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    dst: &mut [u8],
    offset: i32,
) {
    let width = dst.len();
    if width == 0 {
        return;
    }
    dst[0] = cross_sharpen_luma_slices(a, b, c, 0, 0, width.min(2) - 1, offset);
    let end = width.saturating_sub(1);
    let mut x = 1usize;
    while x + 4 <= end {
        dst[x] = cross_sharpen_luma_slices(a, b, c, x - 1, x, x + 1, offset);
        dst[x + 1] = cross_sharpen_luma_slices(a, b, c, x, x + 1, x + 2, offset);
        dst[x + 2] = cross_sharpen_luma_slices(a, b, c, x + 1, x + 2, x + 3, offset);
        dst[x + 3] = cross_sharpen_luma_slices(a, b, c, x + 2, x + 3, x + 4, offset);
        x += 4;
    }
    while x < end {
        dst[x] = cross_sharpen_luma_slices(a, b, c, x - 1, x, x + 1, offset);
        x += 1;
    }
    if width > 1 {
        let x = width - 1;
        dst[x] = cross_sharpen_luma_slices(a, b, c, x - 1, x, x, offset);
    }
}
