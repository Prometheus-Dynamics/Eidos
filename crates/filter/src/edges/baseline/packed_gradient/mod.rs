pub(crate) use super::*;
#[cfg(feature = "rayon")]
use rayon::prelude::*;

pub(crate) fn gradient_yuyv_luma_ring_clamp_rows(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    luma_ring: &mut Vec<u8>,
    kernel: SobelLikeKernel,
) -> EidosResult<()> {
    if !matches!(src.kind(), LumaSourceKind::Yuyv) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "YUYV gradient luma ring requires YUYV rows",
        });
    }
    let width = src.width();
    let height = src.len();
    let required = width
        .checked_mul(3)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "YUYV gradient luma ring byte count overflowed",
        })?;
    luma_ring.resize(required, 0);
    let mut tags = [usize::MAX; 3];
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = y.saturating_add(1).min(height.saturating_sub(1));
        if let Err(err) =
            eidos_frame::ensure_luma_row_ring_row(src, y0, luma_ring.as_mut_slice(), &mut tags)
        {
            result = Err(err);
            return;
        }
        if let Err(err) =
            eidos_frame::ensure_luma_row_ring_row(src, y1, luma_ring.as_mut_slice(), &mut tags)
        {
            result = Err(err);
            return;
        }
        if let Err(err) =
            eidos_frame::ensure_luma_row_ring_row(src, y2, luma_ring.as_mut_slice(), &mut tags)
        {
            result = Err(err);
            return;
        }

        let slot0 = y0 % tags.len();
        let slot1 = y1 % tags.len();
        let slot2 = y2 % tags.len();
        let a = &luma_ring[slot0 * width..(slot0 + 1) * width];
        let b = &luma_ring[slot1 * width..(slot1 + 1) * width];
        let c = &luma_ring[slot2 * width..(slot2 + 1) * width];
        let Some(output) = dst_row.data().get_mut(..width) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "YUYV gradient destination row is shorter than visible width",
            });
            return;
        };
        write_gradient_magnitude_luma_row(a, b, c, width, kernel, output);
    });
    result
}

pub(crate) fn materialize_yuyv_luma_plane_parallel(
    src: LumaRows<'_>,
    luma: &mut Vec<u8>,
) -> EidosResult<()> {
    if !matches!(src.kind(), LumaSourceKind::Yuyv) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "parallel YUYV luma materialization requires YUYV rows",
        });
    }
    let width = src.width();
    let height = src.len();
    let required = width
        .checked_mul(height)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "parallel YUYV luma plane byte count overflowed",
        })?;
    if required == 0 {
        luma.clear();
        return Ok(());
    }

    #[cfg(feature = "rayon")]
    {
        luma.resize(required, 0);
        luma.par_chunks_mut(width)
            .take(height)
            .enumerate()
            .try_for_each(|(y, output)| src.row(y)?.copy_luma_to(output).map(|_| ()))
    }
    #[cfg(not(feature = "rayon"))]
    {
        let _ = (src, luma);
        Err(EidosError::OperationFailed {
            context: "eidos-filter::edge_luma".to_owned(),
            reason: "parallel YUYV luma materialization requires the rayon feature".to_owned(),
        })
    }
}

pub(crate) fn gradient_materialized_luma_clamp_row(
    luma: &[u8],
    width: usize,
    height: usize,
    y: usize,
    kernel: SobelLikeKernel,
    dst: &mut [u8],
) -> EidosResult<()> {
    let required = width
        .checked_mul(height)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "materialized gradient luma plane byte count overflowed",
        })?;
    if luma.len() < required {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "materialized gradient luma plane is shorter than width times height",
        });
    }
    if y >= height {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "materialized gradient row is outside the luma plane",
        });
    }
    let dst = dst
        .get_mut(..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "materialized gradient destination row is shorter than visible width",
        })?;
    let y0 = y.saturating_sub(1);
    let y2 = y.saturating_add(1).min(height - 1);
    let a = &luma[y0 * width..(y0 + 1) * width];
    let b = &luma[y * width..(y + 1) * width];
    let c = &luma[y2 * width..(y2 + 1) * width];
    write_gradient_magnitude_luma_row(a, b, c, width, kernel, dst);
    Ok(())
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
        write_laplacian_luma_clamp_row(a, b, c, width, &mut dst_row.data()[..width]);
    });
    result
}

pub(crate) fn roberts_packed_luma_ring_clamp_rows(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    luma_ring: &mut Vec<u8>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    luma_ring.resize(width.saturating_mul(2), 0);
    let mut tags = [usize::MAX; 2];
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let down_y = (y + 1).min(height.saturating_sub(1));
        let current_slot = match ensure_packed_luma_ring_row(src, width, y, luma_ring, &mut tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let down_slot = match ensure_packed_luma_ring_row(src, width, down_y, luma_ring, &mut tags)
        {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let current = &luma_ring[current_slot * width..(current_slot + 1) * width];
        let down = &luma_ring[down_slot * width..(down_slot + 1) * width];
        write_roberts_strided_row::<1>(current, down, width, dst_row.data());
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
    let mode = match kernel {
        SobelLikeKernel::Sobel => Gradient3x3MagnitudeMode::Sobel,
        SobelLikeKernel::Prewitt => Gradient3x3MagnitudeMode::Prewitt,
        SobelLikeKernel::Scharr => Gradient3x3MagnitudeMode::Scharr,
    };
    gradient_3x3_magnitude_u8_clamp_row(mode, a, b, c, width, dst);
}

pub(crate) fn laplacian_clamp_strided_row(
    src: LumaRows<'_>,
    y: usize,
    stride: usize,
    dst: &mut [u8],
) -> EidosResult<()> {
    let width = src.width();
    let rows = clamp_triplet(src, y, src.len())?;
    let a = rows[0].data();
    let b = rows[1].data();
    let c = rows[2].data();
    if !rows_have_strided_width([a, b, c], width, stride) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "Laplacian source row is shorter than visible width",
        });
    }
    let dst = dst
        .get_mut(..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Laplacian destination row is shorter than visible width",
        })?;
    if width == 0 {
        return Ok(());
    }
    if stride == 1 {
        #[cfg(not(any(
            all(feature = "neon", target_arch = "aarch64"),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
        )))]
        {
            write_laplacian_luma_clamp_row(a, b, c, width, dst);
            return Ok(());
        }
    } else if stride == 2 {
        write_laplacian_yuyv_clamp_row(a, b, c, width, dst);
        return Ok(());
    }
    dst[0] = laplacian_strided(a, b, c, 0, 0, width.min(2) - 1, stride);
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let mut x = if stride == 1 {
        super::super::neon::laplacian_clamp_row(a, b, c, dst)
    } else {
        1
    };
    #[cfg(all(
        not(all(feature = "neon", target_arch = "aarch64")),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    let mut x = if stride == 1 {
        super::super::x86::laplacian_clamp_row(a, b, c, dst)
    } else {
        1
    };
    #[cfg(not(any(
        all(feature = "neon", target_arch = "aarch64"),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    )))]
    let mut x = 1usize;
    while x < width.saturating_sub(1) {
        dst[x] = laplacian_strided(a, b, c, x - 1, x, x + 1, stride);
        x += 1;
    }
    if width > 1 {
        let x = width - 1;
        dst[x] = laplacian_strided(a, b, c, x - 1, x, x, stride);
    }
    Ok(())
}

/// Writes the fixed four-neighbour Laplacian for one materialized luma row.
///
/// The interior processes four pixels as independent `u16` lanes inside a
/// `u64`. This is ordinary portable integer code rather than an architecture
/// SIMD backend, while avoiding five separately checked loads and two clamp
/// branches per pixel. Border and tail pixels remain scalar.
pub(crate) fn write_laplacian_luma_clamp_row(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    width: usize,
    dst: &mut [u8],
) {
    let a = &a[..width];
    let b = &b[..width];
    let c = &c[..width];
    let dst = &mut dst[..width];
    if width == 0 {
        return;
    }

    dst[0] = laplacian_response(b[0], a[0], c[0], b[0], b[width.min(2) - 1]);
    let interior_end = width.saturating_sub(1);
    let bulk_end = 1 + (interior_end.saturating_sub(1) / 4) * 4;
    let mut x = 1usize;
    while x < bulk_end {
        let values = laplacian_four_luma(
            load_four_luma(a, x),
            load_four_luma(b, x),
            load_four_luma(c, x),
            load_four_luma(b, x - 1),
            load_four_luma(b, x + 1),
        );
        dst[x..x + 4].copy_from_slice(&values.to_le_bytes());
        x += 4;
    }
    while x < interior_end {
        dst[x] = laplacian_response(b[x], a[x], c[x], b[x - 1], b[x + 1]);
        x += 1;
    }
    if width > 1 {
        let last = width - 1;
        dst[last] = laplacian_response(b[last], a[last], c[last], b[last - 1], b[last]);
    }
}

#[inline(always)]
fn load_four_luma(row: &[u8], x: usize) -> u32 {
    u32::from_le_bytes(row[x..x + 4].try_into().expect("four luma bytes"))
}

#[inline(always)]
fn spread_four_luma(values: u32) -> u64 {
    let values = u64::from(values);
    let values = (values | (values << 16)) & 0x0000_FFFF_0000_FFFF;
    (values | (values << 8)) & 0x00FF_00FF_00FF_00FF
}

#[inline(always)]
fn laplacian_four_luma(up: u32, center: u32, down: u32, left: u32, right: u32) -> u32 {
    laplacian_four_spread_luma(
        spread_four_luma(up),
        spread_four_luma(center),
        spread_four_luma(down),
        spread_four_luma(left),
        spread_four_luma(right),
    )
}

#[inline(always)]
fn load_four_yuyv_luma(row: &[u8], x: usize) -> u64 {
    const LOW_BYTES: u64 = 0x00FF_00FF_00FF_00FF;
    let offset = x * 2;
    u64::from_le_bytes(
        row[offset..offset + 8]
            .try_into()
            .expect("four YUYV pixels"),
    ) & LOW_BYTES
}

#[inline(always)]
fn laplacian_four_spread_luma(up: u64, center: u64, down: u64, left: u64, right: u64) -> u32 {
    const LANE_ONES: u64 = 0x0001_0001_0001_0001;
    const BIAS: u64 = 0x0400_0400_0400_0400;

    // Adding 1024 before the subtractions keeps every intermediate lane
    // non-negative, so scalar carries and borrows never cross lane borders.
    let biased = center
        .wrapping_mul(4)
        .wrapping_add(BIAS)
        .wrapping_sub(up)
        .wrapping_sub(down)
        .wrapping_sub(left)
        .wrapping_sub(right);
    // XOR converts the 1024-biased lane to an 11-bit two's-complement
    // response. Its bit ten then expands to the mask used for lane-wise abs.
    let signed = biased ^ BIAS;
    let negative = (signed & BIAS) >> 10;
    let sign_mask = negative.wrapping_mul(0x07FF);
    let magnitude = (signed ^ sign_mask).wrapping_add(negative);

    // Any bit above the low byte expands to an all-ones lane, making the low
    // byte exactly 255. Otherwise the exact magnitude is retained.
    let high = (magnitude >> 8) & (3 * LANE_ONES);
    let overflow = (high | (high >> 1)) & LANE_ONES;
    let saturated = magnitude | overflow.wrapping_mul(u64::from(u16::MAX));
    let low_lanes = saturated as u32 & 0x00FF_00FF;
    let high_lanes = (saturated >> 32) as u32 & 0x00FF_00FF;
    ((low_lanes | (low_lanes >> 8)) & 0xFFFF) | (high_lanes | (high_lanes >> 8)) << 16
}

fn write_laplacian_yuyv_clamp_row(a: &[u8], b: &[u8], c: &[u8], width: usize, dst: &mut [u8]) {
    debug_assert!(a.len() >= width.saturating_mul(2).saturating_sub(1));
    debug_assert!(b.len() >= width.saturating_mul(2).saturating_sub(1));
    debug_assert!(c.len() >= width.saturating_mul(2).saturating_sub(1));
    let dst = &mut dst[..width];
    if width == 0 {
        return;
    }

    dst[0] = laplacian_response(b[0], a[0], c[0], b[0], b[2.min((width - 1) * 2)]);
    let interior_end = width.saturating_sub(1);
    let bulk_end = 1 + (interior_end.saturating_sub(1) / 4) * 4;
    let full_row_bytes = width.saturating_mul(2);
    let mut x = 1usize;
    if a.len() >= full_row_bytes && b.len() >= full_row_bytes && c.len() >= full_row_bytes {
        while x < bulk_end {
            let values = laplacian_four_spread_luma(
                load_four_yuyv_luma(a, x),
                load_four_yuyv_luma(b, x),
                load_four_yuyv_luma(c, x),
                load_four_yuyv_luma(b, x - 1),
                load_four_yuyv_luma(b, x + 1),
            );
            dst[x..x + 4].copy_from_slice(&values.to_le_bytes());
            x += 4;
        }
    }
    while x < interior_end {
        let index = x * 2;
        dst[x] = laplacian_response(b[index], a[index], c[index], b[index - 2], b[index + 2]);
        x += 1;
    }
    if width > 1 {
        let last = width - 1;
        let index = last * 2;
        dst[last] = laplacian_response(b[index], a[index], c[index], b[index - 2], b[index]);
    }
}

pub(crate) fn roberts_clamp_strided_row<const STRIDE: usize>(
    src: LumaRows<'_>,
    y: usize,
    dst: &mut [u8],
) -> EidosResult<()> {
    let width = src.width();
    let down_y = (y + 1).min(src.len().saturating_sub(1));
    let current = src.row(y)?.data();
    let down = src.row(down_y)?.data();
    let required = width
        .saturating_sub(1)
        .saturating_mul(STRIDE)
        .saturating_add(usize::from(width > 0));
    if current.len() < required || down.len() < required {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "Roberts source row is shorter than visible width",
        });
    }
    let dst = dst
        .get_mut(..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Roberts destination row is shorter than visible width",
        })?;
    write_roberts_strided_row::<STRIDE>(current, down, width, dst);
    Ok(())
}

fn write_roberts_strided_row<const STRIDE: usize>(
    current: &[u8],
    down: &[u8],
    width: usize,
    dst: &mut [u8],
) {
    let interior_end = width.saturating_sub(1);
    for (x, out) in dst.iter_mut().enumerate().take(interior_end) {
        let center_index = x * STRIDE;
        let right_index = (x + 1) * STRIDE;
        *out = roberts_samples(
            current[center_index],
            current[right_index],
            down[center_index],
            down[right_index],
        );
    }
    if width > 0 {
        let last = width - 1;
        let index = last * STRIDE;
        dst[last] = roberts_samples(current[index], current[index], down[index], down[index]);
    }
}

#[inline(always)]
fn roberts_samples(center: u8, right: u8, down: u8, diagonal: u8) -> u8 {
    (u16::from(center.abs_diff(diagonal)) + u16::from(right.abs_diff(down))).min(255) as u8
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
    eidos_frame::packed_luma_rgb(r, g, b)
}

pub(crate) fn ensure_packed_luma_ring_row(
    src: LumaRows<'_>,
    width: usize,
    y: usize,
    luma_ring: &mut [u8],
    tags: &mut [usize],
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
    eidos_frame::packed_luma_row(channels, width, row.data(), out);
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
    laplacian_response(b[center], a[center], c[center], b[left], b[right])
}

#[inline(always)]
fn laplacian_response(center: u8, up: u8, down: u8, left: u8, right: u8) -> u8 {
    (4 * i16::from(center) - i16::from(up) - i16::from(down) - i16::from(left) - i16::from(right))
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

pub(crate) struct GradientStridedPixel<'a> {
    pub(crate) rows: [&'a [u8]; 3],
    pub(crate) xs: (usize, usize, usize),
    pub(crate) stride: usize,
    pub(crate) kernel: SobelLikeKernel,
    pub(crate) orientation_values: Option<&'a mut [u8]>,
    pub(crate) offset: usize,
}

#[inline(always)]
pub(crate) fn write_gradient_output_strided_pixel(
    mut pixel: GradientStridedPixel<'_>,
    magnitude: &mut u8,
) {
    let [a, b, c] = pixel.rows;
    let (left, center, right) = pixel.xs;
    let (gx, gy, divisor) = match pixel.kernel {
        SobelLikeKernel::Sobel => {
            let (gx, gy) = sobel_components_strided(a, b, c, left, center, right, pixel.stride);
            (gx, gy, SOBEL_PLAN.divisor)
        }
        SobelLikeKernel::Prewitt => {
            let (gx, gy) = prewitt_components_strided(a, b, c, left, center, right, pixel.stride);
            (gx, gy, PREWITT_PLAN.divisor)
        }
        SobelLikeKernel::Scharr => {
            let (gx, gy) = scharr_components_strided(a, b, c, left, center, right, pixel.stride);
            (gx, gy, SCHARR_PLAN.divisor)
        }
    };
    *magnitude = gradient_magnitude(gx, gy, divisor);
    if let Some(values) = pixel.orientation_values.as_deref_mut() {
        values[pixel.offset] = gradient_orientation(gx, gy);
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
    laplacian_response(
        b[center * stride],
        a[center * stride],
        c[center * stride],
        b[left * stride],
        b[right * stride],
    )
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

#[cfg(test)]
mod laplacian_word_tests {
    use super::{laplacian_four_luma, laplacian_response};

    #[test]
    fn four_lane_scalar_kernel_matches_independent_pixel_oracle() {
        let mut state = 0xD1A5_0A4C_7E11_91A3u64;
        for _ in 0..65_536 {
            let mut next = || {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state as u32
            };
            let up = next();
            let center = next();
            let down = next();
            let left = next();
            let right = next();
            let actual = laplacian_four_luma(up, center, down, left, right).to_le_bytes();

            for (lane, out) in actual.into_iter().enumerate() {
                let shift = lane * 8;
                let sample = |values: u32| (values >> shift) as u8;
                assert_eq!(
                    out,
                    laplacian_response(
                        sample(center),
                        sample(up),
                        sample(down),
                        sample(left),
                        sample(right),
                    ),
                    "lane {lane}, up={up:#010x}, center={center:#010x}, down={down:#010x}, left={left:#010x}, right={right:#010x}"
                );
            }
        }
    }
}
