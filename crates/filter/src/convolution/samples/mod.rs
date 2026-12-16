pub(crate) use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
pub(crate) fn clamp_three_rows<'a>(
    src: &'a LumaRows<'_>,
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
    evaluator: F32KernelEvaluator<'_>,
) -> u8 {
    let x0 = x.saturating_sub(1);
    let x1 = x;
    let x2 = x.saturating_add(1).min(width.saturating_sub(1));
    if let Some(integral) = evaluator.integral_3x3() {
        let columns = [x0, x1, x2];
        return integral.evaluate(|row, column| fast_luma(rows[row], columns[column]));
    }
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
        evaluator.config(),
    )
}

pub(crate) fn convolve_f32_3x3_pixel_interior(
    rows: [LumaRow<'_>; 3],
    x: usize,
    evaluator: F32KernelEvaluator<'_>,
) -> u8 {
    if let Some(integral) = evaluator.integral_3x3() {
        let columns = [x - 1, x, x + 1];
        return integral.evaluate(|row, column| fast_luma(rows[row], columns[column]));
    }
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
        evaluator.config(),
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
    evaluator: F32KernelEvaluator<'_>,
) -> u8 {
    let x0 = x.saturating_sub(1);
    let x1 = x;
    let x2 = x.saturating_add(1).min(width.saturating_sub(1));
    convolve_f32_3x3_luma_slices_samples(a, b, c, x0, x1, x2, evaluator)
}

pub(crate) fn convolve_f32_3x3_luma_slices_interior(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    x: usize,
    evaluator: F32KernelEvaluator<'_>,
) -> u8 {
    convolve_f32_3x3_luma_slices_samples(a, b, c, x - 1, x, x + 1, evaluator)
}

pub(crate) fn convolve_f32_3x3_luma_slices_samples(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    x0: usize,
    x1: usize,
    x2: usize,
    evaluator: F32KernelEvaluator<'_>,
) -> u8 {
    let config = evaluator.config();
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

#[inline(always)]
fn integral_f32_emboss_samples(
    top_left: u8,
    top: u8,
    left: u8,
    right: u8,
    bottom: u8,
    bottom_right: u8,
    offset: i32,
) -> u8 {
    (i32::from(bottom_right) * 2 - i32::from(top_left) * 2 + i32::from(bottom) - i32::from(top)
        + i32::from(right)
        - i32::from(left)
        + offset)
        .clamp(0, 255) as u8
}

#[inline(always)]
fn integral_f32_emboss_luma_slices(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    left: usize,
    center: usize,
    right: usize,
    offset: i32,
) -> u8 {
    integral_f32_emboss_samples(
        a[left], a[center], b[left], b[right], c[center], c[right], offset,
    )
}

#[inline]
pub(crate) fn write_integral_f32_emboss_luma_row(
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
    dst[0] = integral_f32_emboss_luma_slices(a, b, c, 0, 0, width.min(2) - 1, offset);
    let end = width.saturating_sub(1);
    let mut x = 1usize;
    const LANES: usize = 16;
    while x + LANES <= end {
        let top_left: &[u8; LANES] = (&a[x - 1..x - 1 + LANES])
            .try_into()
            .expect("emboss top-left block");
        let top: &[u8; LANES] = (&a[x..x + LANES]).try_into().expect("emboss top block");
        let left: &[u8; LANES] = (&b[x - 1..x - 1 + LANES])
            .try_into()
            .expect("emboss left block");
        let right: &[u8; LANES] = (&b[x + 1..x + 1 + LANES])
            .try_into()
            .expect("emboss right block");
        let bottom: &[u8; LANES] = (&c[x..x + LANES]).try_into().expect("emboss bottom block");
        let bottom_right: &[u8; LANES] = (&c[x + 1..x + 1 + LANES])
            .try_into()
            .expect("emboss bottom-right block");
        let mut output = [0u8; LANES];
        for lane in 0..LANES {
            output[lane] = integral_f32_emboss_samples(
                top_left[lane],
                top[lane],
                left[lane],
                right[lane],
                bottom[lane],
                bottom_right[lane],
                offset,
            );
        }
        dst[x..x + LANES].copy_from_slice(&output);
        x += LANES;
    }
    while x < end {
        dst[x] = integral_f32_emboss_luma_slices(a, b, c, x - 1, x, x + 1, offset);
        x += 1;
    }
    if width > 1 {
        let x = width - 1;
        dst[x] = integral_f32_emboss_luma_slices(a, b, c, x - 1, x, x, offset);
    }
}

#[inline(always)]
fn integral_f32_emboss_strided(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    left: usize,
    center: usize,
    right: usize,
    stride: usize,
    offset: i32,
) -> u8 {
    integral_f32_emboss_samples(
        a[left * stride],
        a[center * stride],
        b[left * stride],
        b[right * stride],
        c[center * stride],
        c[right * stride],
        offset,
    )
}

#[inline]
fn write_integral_f32_emboss_strided_row(
    rows: [LumaRow<'_>; 3],
    dst: &mut [u8],
    stride: usize,
    offset: i32,
) {
    let width = dst.len();
    if width == 0 {
        return;
    }
    let [a, b, c] = rows.map(|row| row.data());
    dst[0] = integral_f32_emboss_strided(a, b, c, 0, 0, width.min(2) - 1, stride, offset);
    let end = width.saturating_sub(1);
    for (x, output) in dst.iter_mut().enumerate().take(end).skip(1) {
        *output = integral_f32_emboss_strided(a, b, c, x - 1, x, x + 1, stride, offset);
    }
    if width > 1 {
        let x = width - 1;
        dst[x] = integral_f32_emboss_strided(a, b, c, x - 1, x, x, stride, offset);
    }
}

#[inline]
pub(crate) fn write_integral_f32_emboss_row(rows: [LumaRow<'_>; 3], dst: &mut [u8], offset: i32) {
    match rows[0].kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            let [a, b, c] = rows.map(|row| row.data());
            write_integral_f32_emboss_luma_row(a, b, c, dst, offset);
        }
        LumaSourceKind::Yuyv => write_integral_f32_emboss_strided_row(rows, dst, 2, offset),
        LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_) => {
            let width = dst.len();
            if width == 0 {
                return;
            }
            let right = width.min(2) - 1;
            dst[0] = integral_f32_emboss_samples(
                fast_luma(rows[0], 0),
                fast_luma(rows[0], 0),
                fast_luma(rows[1], 0),
                fast_luma(rows[1], right),
                fast_luma(rows[2], 0),
                fast_luma(rows[2], right),
                offset,
            );
            let end = width.saturating_sub(1);
            for (x, output) in dst.iter_mut().enumerate().take(end).skip(1) {
                *output = integral_f32_emboss_samples(
                    fast_luma(rows[0], x - 1),
                    fast_luma(rows[0], x),
                    fast_luma(rows[1], x - 1),
                    fast_luma(rows[1], x + 1),
                    fast_luma(rows[2], x),
                    fast_luma(rows[2], x + 1),
                    offset,
                );
            }
            if width > 1 {
                let x = width - 1;
                dst[x] = integral_f32_emboss_samples(
                    fast_luma(rows[0], x - 1),
                    fast_luma(rows[0], x),
                    fast_luma(rows[1], x - 1),
                    fast_luma(rows[1], x),
                    fast_luma(rows[2], x),
                    fast_luma(rows[2], x),
                    offset,
                );
            }
        }
    }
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
        LumaSourceKind::Uyvy => [
            fast_luma(rows[0], center_x),
            fast_luma(rows[1], left),
            fast_luma(rows[1], center_x),
            fast_luma(rows[1], right),
            fast_luma(rows[2], center_x),
        ],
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

/// The backend of the cross-sharpen interior rows this build compiles.
fn cross_sharpen_rows_backend() -> CvBackendKind {
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    return eidos_frame::NEON_BACKEND;
    #[cfg(all(
        not(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        )),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    return CvBackendKind::X86Sse2;
    #[cfg(all(
        feature = "simd",
        not(any(
            all(
                feature = "neon",
                any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
            ),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
        ))
    ))]
    return crate::backend::portable_simd_backend();
    #[allow(unreachable_code)]
    CvBackendKind::ScalarSpecialized
}

/// Writes one clamp-border cross-sharpen row and notes the backend of its
/// interior columns (the hand-written rows) and of its scalar columns.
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
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    let mut x = crate::edges::neon::cross_sharpen_clamp_row(a, b, c, dst, offset);
    #[cfg(all(
        not(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        )),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    let mut x = crate::edges::x86::cross_sharpen_clamp_row(a, b, c, dst, offset);
    #[cfg(all(
        feature = "simd",
        not(any(
            all(
                feature = "neon",
                any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
            ),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
        ))
    ))]
    let mut x =
        eidos_frame::row_kernels::simd::cross_sharpen_3x3_u8_clamp_interior(a, b, c, dst, offset);
    #[cfg(not(any(
        all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        feature = "simd"
    )))]
    let mut x = write_cross_sharpen_scalar_blocks(a, b, c, dst, end, offset);
    crate::backend::note_vector_row(cross_sharpen_rows_backend(), width, x.saturating_sub(1));
    while x < end {
        dst[x] = cross_sharpen_luma_slices(a, b, c, x - 1, x, x + 1, offset);
        x += 1;
    }
    if width > 1 {
        let x = width - 1;
        dst[x] = cross_sharpen_luma_slices(a, b, c, x - 1, x, x, offset);
    }
}

#[cfg(not(any(
    all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ),
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
    feature = "simd"
)))]
#[inline]
fn write_cross_sharpen_scalar_blocks(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    dst: &mut [u8],
    end: usize,
    offset: i32,
) -> usize {
    const LANES: usize = 16;
    let mut x = 1usize;
    if offset == 0 {
        while x + LANES <= end {
            let top: &[u8; LANES] = (&a[x..x + LANES]).try_into().expect("sharpen top block");
            let left: &[u8; LANES] = (&b[x - 1..x - 1 + LANES])
                .try_into()
                .expect("sharpen left block");
            let center: &[u8; LANES] = (&b[x..x + LANES]).try_into().expect("sharpen center block");
            let right: &[u8; LANES] = (&b[x + 1..x + 1 + LANES])
                .try_into()
                .expect("sharpen right block");
            let bottom: &[u8; LANES] = (&c[x..x + LANES]).try_into().expect("sharpen bottom block");
            let mut output = [0u8; LANES];
            for lane in 0..LANES {
                let value = i16::from(center[lane]) * 5
                    - i16::from(top[lane])
                    - i16::from(left[lane])
                    - i16::from(right[lane])
                    - i16::from(bottom[lane]);
                output[lane] = value.clamp(0, 255) as u8;
            }
            dst[x..x + LANES].copy_from_slice(&output);
            x += LANES;
        }
    }
    x
}

#[cfg(test)]
mod integral_f32_emboss_tests {
    use super::*;

    #[test]
    fn fixed_emboss_evaluator_matches_frozen_f32_for_exhaustive_four_value_neighborhoods() {
        const KERNEL: [f32; 9] = [-2.0, -1.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 2.0];
        const ALPHABET: [u8; 4] = [0, 1, 127, 255];
        for encoded in 0usize..4usize.pow(9) {
            let mut code = encoded;
            let mut samples = [0u8; 9];
            for sample in &mut samples {
                *sample = ALPHABET[code & 3];
                code >>= 2;
            }
            for offset in [-4096, 0, 128, 4096] {
                let mut sum = 0.0f32;
                for (sample, weight) in samples.into_iter().zip(KERNEL) {
                    sum += f32::from(sample) * weight;
                }
                let expected = sum.mul_add(1.0, offset as f32).round().clamp(0.0, 255.0) as u8;
                let actual = integral_f32_emboss_samples(
                    samples[0], samples[1], samples[3], samples[5], samples[7], samples[8], offset,
                );
                assert_eq!(
                    actual, expected,
                    "fixed emboss mismatch for encoded neighborhood {encoded}, offset {offset}"
                );
            }
        }
    }
}
