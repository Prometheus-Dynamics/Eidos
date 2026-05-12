pub(crate) use super::*;
pub(crate) fn laplacian_rows_clamp(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    match src.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            return laplacian_rows_clamp_strided(src, dst, 1);
        }
        LumaSourceKind::Yuyv => return laplacian_rows_clamp_strided(src, dst, 2),
        LumaSourceKind::PackedColor(_) => {}
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let rows = match clamp_triplet(src, y, height) {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let dst_data = &mut dst_row.data()[..width];
        for (x, dst) in dst_data.iter_mut().enumerate() {
            let left = x.saturating_sub(1);
            let right = x.saturating_add(1).min(width.saturating_sub(1));
            let center = fast_luma(rows[1], x) as i16;
            let up = fast_luma(rows[0], x) as i16;
            let down = fast_luma(rows[2], x) as i16;
            let left = fast_luma(rows[1], left) as i16;
            let right = fast_luma(rows[1], right) as i16;
            *dst = (4 * center - up - down - left - right)
                .unsigned_abs()
                .min(255) as u8;
        }
    });
    result
}

pub(crate) fn laplacian_packed_luma_ring_clamp_rows(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    luma_ring: &mut Vec<u8>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    luma_ring.resize(width.saturating_mul(3), 0);
    let mut tags = [usize::MAX; 3];
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = y.saturating_add(1).min(height.saturating_sub(1));
        let slot0 = match ensure_packed_luma_ring_row(src, width, y0, luma_ring, &mut tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let slot1 = match ensure_packed_luma_ring_row(src, width, y1, luma_ring, &mut tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let slot2 = match ensure_packed_luma_ring_row(src, width, y2, luma_ring, &mut tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let a = &luma_ring[slot0 * width..(slot0 + 1) * width];
        let b = &luma_ring[slot1 * width..(slot1 + 1) * width];
        let c = &luma_ring[slot2 * width..(slot2 + 1) * width];
        let dst_data = &mut dst_row.data()[..width];
        if width == 0 {
            return;
        }
        dst_data[0] = laplacian_luma_slices(a, b, c, 0, 0, width.min(2) - 1);
        for (x, out) in dst_data
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *out = laplacian_luma_slices(a, b, c, x - 1, x, x + 1);
        }
        if width > 1 {
            let x = width - 1;
            dst_data[x] = laplacian_luma_slices(a, b, c, x - 1, x, x);
        }
    });
    result
}

pub(crate) fn sobel_packed_luma_ring_clamp_rows(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    luma_ring: &mut Vec<u8>,
) -> EidosResult<()> {
    gradient_packed_luma_ring_clamp_rows(src, dst, luma_ring, SobelLikeKernel::Sobel)
}

pub(crate) fn prewitt_packed_luma_ring_clamp_rows(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    luma_ring: &mut Vec<u8>,
) -> EidosResult<()> {
    gradient_packed_luma_ring_clamp_rows(src, dst, luma_ring, SobelLikeKernel::Prewitt)
}

pub(crate) fn scharr_packed_luma_ring_clamp_rows(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    luma_ring: &mut Vec<u8>,
) -> EidosResult<()> {
    gradient_packed_luma_ring_clamp_rows(src, dst, luma_ring, SobelLikeKernel::Scharr)
}

pub(crate) fn gradient_packed_luma_ring_clamp_rows(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    luma_ring: &mut Vec<u8>,
    kernel: SobelLikeKernel,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    luma_ring.resize(width.saturating_mul(3), 0);
    let mut tags = [usize::MAX; 3];
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = y.saturating_add(1).min(height.saturating_sub(1));
        let slot0 = match ensure_packed_luma_ring_row(src, width, y0, luma_ring, &mut tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let slot1 = match ensure_packed_luma_ring_row(src, width, y1, luma_ring, &mut tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let slot2 = match ensure_packed_luma_ring_row(src, width, y2, luma_ring, &mut tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let a = &luma_ring[slot0 * width..(slot0 + 1) * width];
        let b = &luma_ring[slot1 * width..(slot1 + 1) * width];
        let c = &luma_ring[slot2 * width..(slot2 + 1) * width];
        write_gradient_magnitude_luma_row(a, b, c, width, kernel, &mut dst_row.data()[..width]);
    });
    result
}

pub(crate) fn write_gradient_magnitude_luma_row(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    width: usize,
    kernel: SobelLikeKernel,
    dst: &mut [u8],
) {
    if width == 0 {
        return;
    }
    dst[0] = gradient_magnitude_luma_slices(a, b, c, 0, 0, width.min(2) - 1, kernel);
    for x in 1..width.saturating_sub(1) {
        dst[x] = gradient_magnitude_luma_slices(a, b, c, x - 1, x, x + 1, kernel);
    }
    if width > 1 {
        let x = width - 1;
        dst[x] = gradient_magnitude_luma_slices(a, b, c, x - 1, x, x, kernel);
    }
}

#[inline(always)]
pub(crate) fn gradient_magnitude_luma_slices(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    left: usize,
    center: usize,
    right: usize,
    kernel: SobelLikeKernel,
) -> u8 {
    match kernel {
        SobelLikeKernel::Sobel => sobel_strided(a, b, c, left, center, right, 1),
        SobelLikeKernel::Prewitt => prewitt_strided(a, b, c, left, center, right, 1),
        SobelLikeKernel::Scharr => scharr_strided(a, b, c, left, center, right, 1),
    }
}

pub(crate) fn laplacian_rows_clamp_strided(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    stride: usize,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let rows = match clamp_triplet(src, y, height) {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let a = rows[0].data();
        let b = rows[1].data();
        let c = rows[2].data();
        if !rows_have_strided_width([a, b, c], width, stride) {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "Laplacian source row is shorter than visible width",
            });
            return;
        }
        let dst_data = &mut dst_row.data()[..width];
        if width == 0 {
            return;
        }
        dst_data[0] = laplacian_strided(a, b, c, 0, 0, width.min(2) - 1, stride);
        for (x, out) in dst_data
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *out = laplacian_strided(a, b, c, x - 1, x, x + 1, stride);
        }
        if width > 1 {
            let x = width - 1;
            dst_data[x] = laplacian_strided(a, b, c, x - 1, x, x, stride);
        }
    });
    result
}

pub(crate) fn gradient_components_clamp(
    rows: [LumaRow<'_>; 3],
    x: usize,
    width: usize,
    plan: GradientKernelPlan,
) -> (i16, i16) {
    let left = x.saturating_sub(1);
    let right = x.saturating_add(1).min(width.saturating_sub(1));
    if plan.x == &SOBEL_X && plan.y == &SOBEL_Y {
        return sobel_components_clamp(rows, left, x, right);
    }
    if plan.x == &PREWITT_X && plan.y == &PREWITT_Y {
        return prewitt_components_clamp(rows, left, x, right);
    }
    if plan.x == &SCHARR_X && plan.y == &SCHARR_Y {
        return scharr_components_clamp(rows, left, x, right);
    }
    let xs = [left, x, right];
    let mut gx = 0i16;
    let mut gy = 0i16;
    let mut index = 0usize;
    for row in rows {
        for xx in xs {
            let value = fast_luma(row, xx) as i16;
            gx += plan.x[index] * value;
            gy += plan.y[index] * value;
            index += 1;
        }
    }
    (gx, gy)
}

pub(crate) fn sobel_components_clamp(
    rows: [LumaRow<'_>; 3],
    left: usize,
    center_x: usize,
    right: usize,
) -> (i16, i16) {
    let samples = gradient_samples_clamp(rows, left, center_x, right);
    sobel_components_from_samples(samples)
}

pub(crate) fn prewitt_components_clamp(
    rows: [LumaRow<'_>; 3],
    left: usize,
    center_x: usize,
    right: usize,
) -> (i16, i16) {
    let [tl, tc, tr, ml, _, mr, bl, bc, br] = gradient_samples_clamp(rows, left, center_x, right);
    (
        (tr + mr + br) - (tl + ml + bl),
        (bl + bc + br) - (tl + tc + tr),
    )
}

pub(crate) fn scharr_components_clamp(
    rows: [LumaRow<'_>; 3],
    left: usize,
    center_x: usize,
    right: usize,
) -> (i16, i16) {
    let [tl, tc, tr, ml, _, mr, bl, bc, br] = gradient_samples_clamp(rows, left, center_x, right);
    (
        (3 * tr + 10 * mr + 3 * br) - (3 * tl + 10 * ml + 3 * bl),
        (3 * bl + 10 * bc + 3 * br) - (3 * tl + 10 * tc + 3 * tr),
    )
}

pub(crate) fn gradient_samples_clamp(
    rows: [LumaRow<'_>; 3],
    left: usize,
    center_x: usize,
    right: usize,
) -> [i16; 9] {
    match rows[0].kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            gradient_samples_strided(rows, left, center_x, right, 1)
        }
        LumaSourceKind::Yuyv => gradient_samples_strided(rows, left, center_x, right, 2),
        LumaSourceKind::PackedColor(channels) => {
            let stride = channels.bytes_per_pixel();
            match channels {
                PackedChannels::Rgb | PackedChannels::Rgba => {
                    gradient_samples_packed_rgb(rows, left, center_x, right, stride)
                }
                PackedChannels::Bgr | PackedChannels::Bgra => {
                    gradient_samples_packed_bgr(rows, left, center_x, right, stride)
                }
            }
        }
    }
}

pub(crate) fn gradient_samples_strided(
    rows: [LumaRow<'_>; 3],
    left: usize,
    center_x: usize,
    right: usize,
    stride: usize,
) -> [i16; 9] {
    let a = rows[0].data();
    let b = rows[1].data();
    let c = rows[2].data();
    [
        i16::from(a[left * stride]),
        i16::from(a[center_x * stride]),
        i16::from(a[right * stride]),
        i16::from(b[left * stride]),
        i16::from(b[center_x * stride]),
        i16::from(b[right * stride]),
        i16::from(c[left * stride]),
        i16::from(c[center_x * stride]),
        i16::from(c[right * stride]),
    ]
}

pub(crate) fn gradient_samples_packed_rgb(
    rows: [LumaRow<'_>; 3],
    left: usize,
    center_x: usize,
    right: usize,
    stride: usize,
) -> [i16; 9] {
    let a = rows[0].data();
    let b = rows[1].data();
    let c = rows[2].data();
    [
        packed_rgb_luma_i16(a, left * stride),
        packed_rgb_luma_i16(a, center_x * stride),
        packed_rgb_luma_i16(a, right * stride),
        packed_rgb_luma_i16(b, left * stride),
        packed_rgb_luma_i16(b, center_x * stride),
        packed_rgb_luma_i16(b, right * stride),
        packed_rgb_luma_i16(c, left * stride),
        packed_rgb_luma_i16(c, center_x * stride),
        packed_rgb_luma_i16(c, right * stride),
    ]
}

pub(crate) fn gradient_samples_packed_bgr(
    rows: [LumaRow<'_>; 3],
    left: usize,
    center_x: usize,
    right: usize,
    stride: usize,
) -> [i16; 9] {
    let a = rows[0].data();
    let b = rows[1].data();
    let c = rows[2].data();
    [
        packed_bgr_luma_i16(a, left * stride),
        packed_bgr_luma_i16(a, center_x * stride),
        packed_bgr_luma_i16(a, right * stride),
        packed_bgr_luma_i16(b, left * stride),
        packed_bgr_luma_i16(b, center_x * stride),
        packed_bgr_luma_i16(b, right * stride),
        packed_bgr_luma_i16(c, left * stride),
        packed_bgr_luma_i16(c, center_x * stride),
        packed_bgr_luma_i16(c, right * stride),
    ]
}

pub(crate) fn packed_rgb_luma_i16(data: &[u8], start: usize) -> i16 {
    i16::from(rgb_luma(data[start], data[start + 1], data[start + 2]))
}

pub(crate) fn packed_bgr_luma_i16(data: &[u8], start: usize) -> i16 {
    i16::from(rgb_luma(data[start + 2], data[start + 1], data[start]))
}

pub(crate) fn sobel_components_from_samples(samples: [i16; 9]) -> (i16, i16) {
    let [tl, tc, tr, ml, _, mr, bl, bc, br] = samples;
    (
        (tr + 2 * mr + br) - (tl + 2 * ml + bl),
        (bl + 2 * bc + br) - (tl + 2 * tc + tr),
    )
}

pub(crate) fn clamp_triplet(
    src: LumaRows<'_>,
    y: usize,
    height: usize,
) -> EidosResult<[LumaRow<'_>; 3]> {
    let up = y.saturating_sub(1);
    let down = y.saturating_add(1).min(height.saturating_sub(1));
    Ok([src.row(up)?, src.row(y)?, src.row(down)?])
}

pub(crate) fn fast_luma(row: LumaRow<'_>, x: usize) -> u8 {
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => row.data()[x],
        LumaSourceKind::Yuyv => row.data()[x * 2],
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let start = x * bpp;
            match channels {
                PackedChannels::Rgb | PackedChannels::Rgba => rgb_luma(
                    row.data()[start],
                    row.data()[start + 1],
                    row.data()[start + 2],
                ),
                PackedChannels::Bgr | PackedChannels::Bgra => rgb_luma(
                    row.data()[start + 2],
                    row.data()[start + 1],
                    row.data()[start],
                ),
            }
        }
    }
}

pub(crate) fn rgb_luma(r: u8, g: u8, b: u8) -> u8 {
    ((77u16 * r as u16 + 150u16 * g as u16 + 29u16 * b as u16) >> 8) as u8
}

pub(crate) fn ensure_packed_luma_ring_row(
    src: LumaRows<'_>,
    width: usize,
    y: usize,
    luma_ring: &mut [u8],
    tags: &mut [usize; 3],
) -> EidosResult<usize> {
    let slot = y % tags.len();
    if tags[slot] == y {
        return Ok(slot);
    }
    let row = src.row(y)?;
    let out = &mut luma_ring[slot * width..(slot + 1) * width];
    let LumaSourceKind::PackedColor(channels) = row.kind() else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "packed luma ring requires packed color rows",
        });
    };
    let bpp = channels.bytes_per_pixel();
    if row.data().len() < width.saturating_mul(bpp) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "packed color row is shorter than visible width",
        });
    }
    match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => {
            for (dst, pixel) in out.iter_mut().zip(row.data().chunks_exact(bpp)) {
                *dst = rgb_luma(pixel[0], pixel[1], pixel[2]);
            }
        }
        PackedChannels::Bgr | PackedChannels::Bgra => {
            for (dst, pixel) in out.iter_mut().zip(row.data().chunks_exact(bpp)) {
                *dst = rgb_luma(pixel[2], pixel[1], pixel[0]);
            }
        }
    }
    tags[slot] = y;
    Ok(slot)
}

#[inline(always)]
pub(crate) fn laplacian_luma_slices(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    left: usize,
    center: usize,
    right: usize,
) -> u8 {
    (4 * i16::from(b[center])
        - i16::from(a[center])
        - i16::from(c[center])
        - i16::from(b[left])
        - i16::from(b[right]))
    .unsigned_abs()
    .min(255) as u8
}

pub(crate) fn rows_have_strided_width(rows: [&[u8]; 3], width: usize, stride: usize) -> bool {
    let required = width.saturating_sub(1).saturating_mul(stride) + usize::from(width > 0);
    rows.into_iter().all(|row| row.len() >= required)
}

#[inline(always)]
pub(crate) fn sample_strided(row: &[u8], x: usize, stride: usize) -> i16 {
    i16::from(row[x * stride])
}

#[inline(always)]
pub(crate) fn sobel_strided(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    left: usize,
    center: usize,
    right: usize,
    stride: usize,
) -> u8 {
    let (gx, gy) = sobel_components_strided(a, b, c, left, center, right, stride);
    gradient_magnitude(gx, gy, SOBEL_PLAN.divisor)
}

#[inline(always)]
pub(crate) fn sobel_components_strided(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    left: usize,
    center: usize,
    right: usize,
    stride: usize,
) -> (i16, i16) {
    let tl = sample_strided(a, left, stride);
    let tc = sample_strided(a, center, stride);
    let tr = sample_strided(a, right, stride);
    let ml = sample_strided(b, left, stride);
    let mr = sample_strided(b, right, stride);
    let bl = sample_strided(c, left, stride);
    let bc = sample_strided(c, center, stride);
    let br = sample_strided(c, right, stride);
    let gx = (tr + 2 * mr + br) - (tl + 2 * ml + bl);
    let gy = (bl + 2 * bc + br) - (tl + 2 * tc + tr);
    (gx, gy)
}

#[inline(always)]
pub(crate) fn prewitt_strided(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    left: usize,
    center: usize,
    right: usize,
    stride: usize,
) -> u8 {
    let (gx, gy) = prewitt_components_strided(a, b, c, left, center, right, stride);
    gradient_magnitude(gx, gy, PREWITT_PLAN.divisor)
}

#[inline(always)]
pub(crate) fn prewitt_components_strided(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    left: usize,
    center: usize,
    right: usize,
    stride: usize,
) -> (i16, i16) {
    let tl = sample_strided(a, left, stride);
    let tc = sample_strided(a, center, stride);
    let tr = sample_strided(a, right, stride);
    let ml = sample_strided(b, left, stride);
    let mr = sample_strided(b, right, stride);
    let bl = sample_strided(c, left, stride);
    let bc = sample_strided(c, center, stride);
    let br = sample_strided(c, right, stride);
    let gx = (tr + mr + br) - (tl + ml + bl);
    let gy = (bl + bc + br) - (tl + tc + tr);
    (gx, gy)
}

#[inline(always)]
pub(crate) fn scharr_strided(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    left: usize,
    center: usize,
    right: usize,
    stride: usize,
) -> u8 {
    let (gx, gy) = scharr_components_strided(a, b, c, left, center, right, stride);
    gradient_magnitude(gx, gy, SCHARR_PLAN.divisor)
}

#[inline(always)]
pub(crate) fn scharr_components_strided(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    left: usize,
    center: usize,
    right: usize,
    stride: usize,
) -> (i16, i16) {
    let tl = sample_strided(a, left, stride);
    let tc = sample_strided(a, center, stride);
    let tr = sample_strided(a, right, stride);
    let ml = sample_strided(b, left, stride);
    let mr = sample_strided(b, right, stride);
    let bl = sample_strided(c, left, stride);
    let bc = sample_strided(c, center, stride);
    let br = sample_strided(c, right, stride);
    let gx = (3 * tr + 10 * mr + 3 * br) - (3 * tl + 10 * ml + 3 * bl);
    let gy = (3 * bl + 10 * bc + 3 * br) - (3 * tl + 10 * tc + 3 * tr);
    (gx, gy)
}

#[derive(Clone, Copy)]
pub(crate) enum SobelLikeKernel {
    Sobel,
    Prewitt,
    Scharr,
}

#[inline(always)]
pub(crate) fn write_gradient_output_strided_pixel(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    xs: (usize, usize, usize),
    stride: usize,
    kernel: SobelLikeKernel,
    magnitude: &mut u8,
    orientation_values: Option<&mut [u8]>,
    offset: usize,
) {
    let (left, center, right) = xs;
    let (gx, gy, divisor) = match kernel {
        SobelLikeKernel::Sobel => {
            let (gx, gy) = sobel_components_strided(a, b, c, left, center, right, stride);
            (gx, gy, SOBEL_PLAN.divisor)
        }
        SobelLikeKernel::Prewitt => {
            let (gx, gy) = prewitt_components_strided(a, b, c, left, center, right, stride);
            (gx, gy, PREWITT_PLAN.divisor)
        }
        SobelLikeKernel::Scharr => {
            let (gx, gy) = scharr_components_strided(a, b, c, left, center, right, stride);
            (gx, gy, SCHARR_PLAN.divisor)
        }
    };
    *magnitude = gradient_magnitude(gx, gy, divisor);
    if let Some(values) = orientation_values {
        values[offset] = gradient_orientation(gx, gy);
    }
}

#[inline(always)]
pub(crate) fn laplacian_strided(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    left: usize,
    center: usize,
    right: usize,
    stride: usize,
) -> u8 {
    let center_value = sample_strided(b, center, stride);
    let up = sample_strided(a, center, stride);
    let down = sample_strided(c, center, stride);
    let left = sample_strided(b, left, stride);
    let right = sample_strided(b, right, stride);
    (4 * center_value - up - down - left - right)
        .unsigned_abs()
        .min(255) as u8
}

pub(crate) fn gradient_magnitude(gx: i16, gy: i16, divisor: u16) -> u8 {
    ((gx.unsigned_abs() + gy.unsigned_abs()) / divisor).min(255) as u8
}

pub(crate) fn gradient_orientation(gx: i16, gy: i16) -> u8 {
    if gy == 0 {
        return if gx == 0 {
            0
        } else if gx > 0 {
            128
        } else {
            255
        };
    }
    if gx == 0 {
        return if gy > 0 { 191 } else { 64 };
    }
    const LUT_RADIUS: i16 = 1020;
    if gx.unsigned_abs() <= LUT_RADIUS as u16 && gy.unsigned_abs() <= LUT_RADIUS as u16 {
        let width = usize::from(LUT_RADIUS as u16) * 2 + 1;
        let gx_index = (gx + LUT_RADIUS) as usize;
        let gy_index = (gy + LUT_RADIUS) as usize;
        return gradient_orientation_lut()[gy_index * width + gx_index];
    }
    gradient_orientation_atan2(gx, gy)
}

pub(crate) fn gradient_orientation_lut() -> &'static [u8] {
    const LUT_RADIUS: i16 = 1020;
    static LUT: OnceLock<Box<[u8]>> = OnceLock::new();
    LUT.get_or_init(|| {
        let width = usize::from(LUT_RADIUS as u16) * 2 + 1;
        let mut values = vec![0u8; width * width].into_boxed_slice();
        let scale = 255.0 / (std::f32::consts::PI * 2.0);
        // atan2 is quadrant-symmetric; build one quadrant and mirror it to
        // avoid millions of equivalent transcendental calls on first use.
        for ay in 1..=LUT_RADIUS {
            for ax in 1..=LUT_RADIUS {
                let theta = (ay as f32).atan2(ax as f32);
                let positive_positive = ((theta + std::f32::consts::PI) * scale).round() as u8;
                let positive_negative = ((std::f32::consts::PI - theta) * scale).round() as u8;
                let negative_positive =
                    ((std::f32::consts::PI * 2.0 - theta) * scale).round() as u8;
                let negative_negative = (theta * scale).round() as u8;
                let px = (ax + LUT_RADIUS) as usize;
                let nx = (LUT_RADIUS - ax) as usize;
                let py = (ay + LUT_RADIUS) as usize;
                let ny = (LUT_RADIUS - ay) as usize;
                values[py * width + px] = positive_positive;
                values[ny * width + px] = positive_negative;
                values[py * width + nx] = negative_positive;
                values[ny * width + nx] = negative_negative;
            }
        }
        for value in -LUT_RADIUS..=LUT_RADIUS {
            let index = (value + LUT_RADIUS) as usize;
            values[LUT_RADIUS as usize * width + index] = gradient_orientation_atan2(value, 0);
            values[index * width + LUT_RADIUS as usize] = gradient_orientation_atan2(0, value);
        }
        values
    })
}

pub(crate) fn gradient_orientation_atan2(gx: i16, gy: i16) -> u8 {
    if gx == 0 && gy == 0 {
        return 0;
    }
    let angle = (gy as f32).atan2(gx as f32);
    ((angle + std::f32::consts::PI) * (255.0 / (std::f32::consts::PI * 2.0))).round() as u8
}

pub(crate) fn laplacian_pixel(
    border: BorderMode,
    src: LumaRows<'_>,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
) -> EidosResult<u8> {
    let center = sample_luma(border, src, width, height, x as i32, y as i32)? as i16;
    let up = sample_luma(border, src, width, height, x as i32, y as i32 - 1)? as i16;
    let down = sample_luma(border, src, width, height, x as i32, y as i32 + 1)? as i16;
    let left = sample_luma(border, src, width, height, x as i32 - 1, y as i32)? as i16;
    let right = sample_luma(border, src, width, height, x as i32 + 1, y as i32)? as i16;
    Ok((4 * center - up - down - left - right)
        .unsigned_abs()
        .min(255) as u8)
}

pub(crate) fn roberts_pixel(
    border: BorderMode,
    src: LumaRows<'_>,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
) -> EidosResult<u8> {
    let center = sample_luma(border, src, width, height, x as i32, y as i32)? as i16;
    let right = sample_luma(border, src, width, height, x as i32 + 1, y as i32)? as i16;
    let down = sample_luma(border, src, width, height, x as i32, y as i32 + 1)? as i16;
    let diagonal = sample_luma(border, src, width, height, x as i32 + 1, y as i32 + 1)? as i16;
    let gx = center - diagonal;
    let gy = right - down;
    Ok((gx.unsigned_abs() + gy.unsigned_abs()).min(255) as u8)
}
