pub(crate) use super::*;
use eidos_core::CvBackendKind;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::row_execution;
#[cfg(feature = "rayon")]
use rayon::prelude::*;

#[derive(Clone, Copy)]
#[cfg_attr(not(feature = "rayon"), allow(dead_code))]
pub(crate) enum GaussianBlendPlan<'a> {
    Linear(GaussianBlendLinearMode),
    Table(&'a [u8]),
}

/// Full-horizontal-scratch route for a large native in-place 3x3 Gaussian
/// blend. The original frame is not modified until every horizontal row has
/// been captured, so the output rows are independent and can safely use the
/// shared row executor.
pub(crate) fn try_blend_gaussian_3x3_clamp_parallel_in_place(
    frame: &mut crate::LumaFrame,
    horizontal_sums: &mut Vec<u16>,
    plan: GaussianBlendPlan<'_>,
) -> EidosResult<Option<(row_execution::RowExecutionReport, CvBackendKind)>> {
    #[cfg(feature = "rayon")]
    {
        let shape = frame.as_frame().plane_shape(0)?;
        let width = shape.width;
        let height = shape.height;
        let visible_bytes = width.saturating_mul(height);
        if width == 0 || height == 0 || !row_execution::auto_prefers_rayon(height, visible_bytes) {
            return Ok(None);
        }

        let scratch_len = width
            .checked_mul(height)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "parallel Gaussian blend scratch size overflowed",
            })?;
        horizontal_sums.resize(scratch_len, 0);
        {
            let source = luma_source(frame.as_frame(), LumaPolicy::PreferNative)?;
            let rows = source.rows()?;
            if !matches!(rows.kind(), LumaSourceKind::Native) {
                return Ok(None);
            }
            horizontal_sums
                .par_chunks_mut(width)
                .enumerate()
                .try_for_each(|(y, out)| {
                    let row = rows.row(y)?;
                    horizontal_3tap_native_row_u16(row.data(), width, out);
                    Ok::<(), EidosError>(())
                })?;
        }

        let horizontal_sums = horizontal_sums.as_slice();
        let (report, backend) =
            eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
                row_execution::for_each_visible_row_mut(frame.as_frame_mut(), 0, |y, row| {
                    let y0 = y.saturating_sub(1);
                    let y2 = (y + 1).min(height - 1);
                    let row0 = &horizontal_sums[y0 * width..(y0 + 1) * width];
                    let row1 = &horizontal_sums[y * width..(y + 1) * width];
                    let row2 = &horizontal_sums[y2 * width..(y2 + 1) * width];
                    let row_backend = match plan {
                        GaussianBlendPlan::Linear(mode) => {
                            blend_gaussian_3x3_linear_row(row, row0, row1, row2, mode)
                        }
                        GaussianBlendPlan::Table(table) => {
                            blend_gaussian_3x3_table_row(row, row0, row1, row2, table);
                            CvBackendKind::ScalarSpecialized
                        }
                    };
                    eidos_frame::backend_tally::note(row_backend, width);
                    Ok(())
                })
            });
        let report = report?;
        debug_assert!(report.used_rayon());
        Ok(Some((report, backend)))
    }

    #[cfg(not(feature = "rayon"))]
    {
        let _ = (frame, horizontal_sums, plan);
        Ok(None)
    }
}
pub(crate) fn gaussian_blur_into_scratch(
    frame: &crate::LumaFrame,
    radius: u32,
    border: crate::BorderMode,
    blurred: &mut Vec<u8>,
    kernel: &mut Vec<u32>,
) -> EidosResult<usize> {
    let source = luma_source(frame.as_frame(), LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let width = rows.width();
    let height = rows.len();
    blurred.resize(width.saturating_mul(height), 0);
    prepare_gaussian_integer_kernel(radius as usize, kernel);
    if border == crate::BorderMode::Clamp && radius == 1 {
        kernel.resize(width.saturating_mul(3), 0);
        return gaussian_blur_3x3_separable_clamp(rows, blurred, kernel).map(|()| width);
    }
    let kernel_sum = kernel.iter().map(|&w| u128::from(w)).sum::<u128>().max(1);
    let area = kernel_sum * kernel_sum;
    // Every sum is at most 255 * area: the narrowest accumulator that holds
    // it, so short radii keep their u32 loop.
    let window = GaussianWindow {
        rows,
        border,
        width,
        height,
        radius: radius as i32,
        kernel,
    };
    if area * 255 <= u128::from(u32::MAX) {
        window.blur::<u32>(area as u32, blurred)?;
    } else if area * 255 <= u128::from(u64::MAX) {
        window.blur::<u64>(area as u64, blurred)?;
    } else {
        window.blur::<u128>(area, blurred)?;
    }
    Ok(width)
}

struct GaussianWindow<'a, 'r> {
    rows: eidos_frame::LumaRows<'a>,
    border: crate::BorderMode,
    width: usize,
    height: usize,
    radius: i32,
    kernel: &'r [u32],
}

impl GaussianWindow<'_, '_> {
    /// The 2D binomial sum of each pixel in `T`, which must hold
    /// `255 * area`, rounded by the area.
    fn blur<T>(&self, area: T, blurred: &mut [u8]) -> EidosResult<()>
    where
        T: Copy
            + From<u8>
            + From<u32>
            + core::ops::Add<Output = T>
            + core::ops::Mul<Output = T>
            + core::ops::Div<Output = T>
            + Ord
            + TryInto<u8>,
    {
        let Self {
            rows,
            border,
            width,
            height,
            radius,
            kernel,
        } = *self;
        let half = area / T::from(2u32);
        for y in 0..height {
            for x in 0..width {
                let mut sum = T::from(0u32);
                for yy in y as i32 - radius..=y as i32 + radius {
                    let wy = T::from(kernel[(yy - (y as i32 - radius)) as usize]);
                    for xx in x as i32 - radius..=x as i32 + radius {
                        let wx = T::from(kernel[(xx - (x as i32 - radius)) as usize]);
                        let value = sample_luma(border, rows, width, height, xx, yy)?;
                        sum = sum + T::from(value) * wx * wy;
                    }
                }
                let value = ((sum + half) / area).min(T::from(255u32));
                blurred[y * width + x] = value.try_into().unwrap_or(u8::MAX);
            }
        }
        Ok(())
    }
}

pub(crate) fn blend_gaussian_3x3_clamp_in_place(
    frame: &mut crate::LumaFrame,
    horizontal_sums: &mut Vec<u16>,
    blend_table: &[u8],
) -> EidosResult<usize> {
    let shape = frame.as_frame().plane_shape(0)?;
    let width = shape.width;
    let height = shape.height;
    horizontal_sums.resize(width.saturating_mul(3), 0);
    let mut tags = [usize::MAX; 3];
    let mut planes = frame.as_frame_mut().planes_mut();
    let plane = planes
        .get_mut(0)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "luma plane is missing",
        })?;
    let stride = plane.stride();
    let data = plane.data();
    for y in 0..height {
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        for yy in [y0, y1, y2] {
            ensure_native_horizontal_3tap_plane_row_u16(
                data,
                stride,
                width,
                yy,
                horizontal_sums,
                &mut tags,
            )?;
        }
        let row0 = horizontal_ring_row_u16(horizontal_sums, width, y0);
        let row1 = horizontal_ring_row_u16(horizontal_sums, width, y1);
        let row2 = horizontal_ring_row_u16(horizontal_sums, width, y2);
        let start = y
            .checked_mul(stride)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "luma row offset overflowed",
            })?;
        let end = start
            .checked_add(width)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "luma row end offset overflowed",
            })?;
        let row = data
            .get_mut(start..end)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "luma row is outside plane data",
            })?;
        eidos_frame::backend_tally::note(CvBackendKind::ScalarSpecialized, width);
        let mut x = 0usize;
        while x + 4 <= width {
            blend_gaussian_3x3_pixel(row, row0, row1, row2, blend_table, x);
            blend_gaussian_3x3_pixel(row, row0, row1, row2, blend_table, x + 1);
            blend_gaussian_3x3_pixel(row, row0, row1, row2, blend_table, x + 2);
            blend_gaussian_3x3_pixel(row, row0, row1, row2, blend_table, x + 3);
            x += 4;
        }
        while x < width {
            blend_gaussian_3x3_pixel(row, row0, row1, row2, blend_table, x);
            x += 1;
        }
    }
    Ok(width)
}

pub(crate) fn blend_gaussian_3x3_clamp_linear_in_place(
    frame: &mut crate::LumaFrame,
    horizontal_sums: &mut Vec<u16>,
    mode: GaussianBlendLinearMode,
) -> EidosResult<CvBackendKind> {
    let shape = frame.as_frame().plane_shape(0)?;
    let width = shape.width;
    let height = shape.height;
    let mut backend = CvBackendKind::ScalarSpecialized;
    horizontal_sums.resize(width.saturating_mul(3), 0);
    let mut tags = [usize::MAX; 3];
    let mut planes = frame.as_frame_mut().planes_mut();
    let plane = planes
        .get_mut(0)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "luma plane is missing",
        })?;
    let stride = plane.stride();
    let data = plane.data();
    for y in 0..height {
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        for yy in [y0, y1, y2] {
            ensure_native_horizontal_3tap_plane_row_u16(
                data,
                stride,
                width,
                yy,
                horizontal_sums,
                &mut tags,
            )?;
        }
        let row0 = horizontal_ring_row_u16(horizontal_sums, width, y0);
        let row1 = horizontal_ring_row_u16(horizontal_sums, width, y1);
        let row2 = horizontal_ring_row_u16(horizontal_sums, width, y2);
        let start = y
            .checked_mul(stride)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "luma row offset overflowed",
            })?;
        let end = start
            .checked_add(width)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "luma row end offset overflowed",
            })?;
        let row = data
            .get_mut(start..end)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "luma row is outside plane data",
            })?;
        backend = blend_gaussian_3x3_linear_row(row, row0, row1, row2, mode);
        eidos_frame::backend_tally::note(backend, width);
    }
    Ok(backend)
}

#[derive(Clone, Copy)]
pub(crate) enum GaussianBlendLinearMode {
    UnsharpAmount050,
    UnsharpAmount075,
    UnsharpAmount100,
    HighBoost15,
    HighBoost20,
}

impl GaussianBlendLinearMode {
    pub(crate) fn unsharp_amount(amount: f32) -> Option<Self> {
        if amount == 0.5 {
            Some(Self::UnsharpAmount050)
        } else if amount == 0.75 {
            Some(Self::UnsharpAmount075)
        } else if amount == 1.0 {
            Some(Self::UnsharpAmount100)
        } else {
            None
        }
    }

    pub(crate) fn high_boost(boost: f32) -> Option<Self> {
        if boost == 1.5 {
            Some(Self::HighBoost15)
        } else if boost == 2.0 {
            Some(Self::HighBoost20)
        } else {
            None
        }
    }
}

/// Blends one row on the scalar rows, the route of builds whose lanes do
/// not take [`crate::adjustments::blend_vector`], and returns its backend.
pub(crate) fn blend_gaussian_3x3_linear_row(
    row: &mut [u8],
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    mode: GaussianBlendLinearMode,
) -> CvBackendKind {
    let len = row.len().min(row0.len()).min(row1.len()).min(row2.len());
    match mode {
        GaussianBlendLinearMode::UnsharpAmount050 | GaussianBlendLinearMode::HighBoost15 => {
            blend_gaussian_3x3_linear_row_with(
                &mut row[..len],
                &row0[..len],
                &row1[..len],
                &row2[..len],
                blend_gaussian_linear_ties_even_1,
            );
        }
        GaussianBlendLinearMode::UnsharpAmount075 => {
            blend_gaussian_3x3_linear_row_with(
                &mut row[..len],
                &row0[..len],
                &row1[..len],
                &row2[..len],
                blend_gaussian_linear_ties_even_2,
            );
        }
        GaussianBlendLinearMode::UnsharpAmount100 | GaussianBlendLinearMode::HighBoost20 => {
            blend_gaussian_3x3_linear_row_with(
                &mut row[..len],
                &row0[..len],
                &row1[..len],
                &row2[..len],
                blend_gaussian_linear_integer,
            );
        }
    }
    CvBackendKind::ScalarSpecialized
}

#[inline(always)]
fn blend_gaussian_3x3_linear_row_with<F>(
    row: &mut [u8],
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    blend: F,
) where
    F: Fn(u16, u16) -> u8,
{
    for x in 0..row.len() {
        let original = u16::from(row[x]);
        let blurred = (row0[x] + 2 * row1[x] + row2[x] + 8) >> 4;
        row[x] = blend(original, blurred);
    }
}

#[cfg_attr(not(feature = "rayon"), allow(dead_code))]
pub(crate) fn blend_gaussian_3x3_table_row(
    row: &mut [u8],
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    blend_table: &[u8],
) {
    let len = row.len().min(row0.len()).min(row1.len()).min(row2.len());
    let mut x = 0usize;
    while x + 4 <= len {
        blend_gaussian_3x3_pixel(row, row0, row1, row2, blend_table, x);
        blend_gaussian_3x3_pixel(row, row0, row1, row2, blend_table, x + 1);
        blend_gaussian_3x3_pixel(row, row0, row1, row2, blend_table, x + 2);
        blend_gaussian_3x3_pixel(row, row0, row1, row2, blend_table, x + 3);
        x += 4;
    }
    while x < len {
        blend_gaussian_3x3_pixel(row, row0, row1, row2, blend_table, x);
        x += 1;
    }
}

#[inline(always)]
pub(crate) fn blend_gaussian_linear_value(
    original: u16,
    blurred: u16,
    mode: GaussianBlendLinearMode,
) -> u8 {
    match mode {
        GaussianBlendLinearMode::UnsharpAmount050 | GaussianBlendLinearMode::HighBoost15 => {
            blend_gaussian_linear_ties_even_1(original, blurred)
        }
        GaussianBlendLinearMode::UnsharpAmount075 => {
            blend_gaussian_linear_ties_even_2(original, blurred)
        }
        GaussianBlendLinearMode::UnsharpAmount100 | GaussianBlendLinearMode::HighBoost20 => {
            blend_gaussian_linear_integer(original, blurred)
        }
    }
}

#[inline(always)]
fn blend_gaussian_linear_ties_even_1(original: u16, blurred: u16) -> u8 {
    // original + (original - blurred) * 0.5, nearest-even then clamped.
    let n = 3 * i32::from(original) - i32::from(blurred);
    if n <= 0 {
        0
    } else {
        ((n + ((n >> 1) & 1)) >> 1).min(255) as u8
    }
}

#[inline(always)]
fn blend_gaussian_linear_ties_even_2(original: u16, blurred: u16) -> u8 {
    // original + (original - blurred) * 0.75, nearest-even then clamped.
    let n = 7 * i32::from(original) - 3 * i32::from(blurred);
    if n <= 0 {
        0
    } else {
        ((n + 1 + ((n >> 2) & 1)) >> 2).min(255) as u8
    }
}

#[inline(always)]
fn blend_gaussian_linear_integer(original: u16, blurred: u16) -> u8 {
    // original + (original - blurred), equivalent to high-boost 2.0.
    let n = 2 * i32::from(original) - i32::from(blurred);
    n.clamp(0, 255) as u8
}

#[inline(always)]
pub(crate) fn blend_gaussian_3x3_pixel(
    row: &mut [u8],
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    blend_table: &[u8],
    x: usize,
) {
    let original = row[x] as usize;
    let blurred =
        ((u32::from(row0[x]) + 2 * u32::from(row1[x]) + u32::from(row2[x]) + 8) / 16) as usize;
    row[x] = blend_table[(original << 8) | blurred];
}

pub(crate) fn ensure_native_horizontal_3tap_plane_row_u16(
    data: &mut [u8],
    stride: usize,
    width: usize,
    y: usize,
    horizontal_sums: &mut [u16],
    tags: &mut [usize; 3],
) -> EidosResult<()> {
    let slot = y % tags.len();
    if tags[slot] == y {
        return Ok(());
    }
    let start = y
        .checked_mul(stride)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian source row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian source row end overflowed",
        })?;
    let row = data
        .get(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian source row is outside frame data",
        })?;
    let out = &mut horizontal_sums[slot * width..(slot + 1) * width];
    horizontal_3tap_native_row_u16(row, width, out);
    tags[slot] = y;
    Ok(())
}

pub(crate) fn horizontal_ring_row_u16(horizontal_sums: &[u16], width: usize, y: usize) -> &[u16] {
    let slot = y % 3;
    &horizontal_sums[slot * width..(slot + 1) * width]
}

pub(crate) fn horizontal_3tap_native_row_u16(data: &[u8], width: usize, out: &mut [u16]) {
    eidos_frame::horizontal_3tap_luma_row_u16(data, width, out);
}

pub(crate) fn gaussian_blur_3x3_separable_clamp(
    rows: LumaRows<'_>,
    blurred: &mut [u8],
    horizontal_sums: &mut [u32],
) -> EidosResult<()> {
    let width = rows.width();
    let height = rows.len();
    let mut tags = [usize::MAX; 3];
    for y in 0..height {
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        for yy in [y0, y1, y2] {
            ensure_horizontal_3tap_row(rows, width, yy, horizontal_sums, &mut tags)?;
        }
        let row0 = horizontal_ring_row(horizontal_sums, width, y0);
        let row1 = horizontal_ring_row(horizontal_sums, width, y1);
        let row2 = horizontal_ring_row(horizontal_sums, width, y2);
        let out = &mut blurred[y * width..(y + 1) * width];
        for (x, dst) in out.iter_mut().enumerate() {
            *dst = ((row0[x] + 2 * row1[x] + row2[x] + 8) / 16) as u8;
        }
    }
    Ok(())
}

pub(crate) fn ensure_horizontal_3tap_row(
    rows: LumaRows<'_>,
    width: usize,
    y: usize,
    horizontal_sums: &mut [u32],
    tags: &mut [usize; 3],
) -> EidosResult<()> {
    let slot = y % tags.len();
    if tags[slot] == y {
        return Ok(());
    }
    let row = rows.row(y)?;
    let out = &mut horizontal_sums[slot * width..(slot + 1) * width];
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            horizontal_3tap_native_row(row.data(), width, out);
        }
        LumaSourceKind::Yuyv => {
            horizontal_3tap_strided_row::<2>(row.data(), width, out);
        }
        LumaSourceKind::Uyvy => {
            horizontal_3tap_strided_row::<2>(&row.data()[1..], width, out);
        }
        LumaSourceKind::PackedColor(channels) => {
            horizontal_3tap_packed_row(row.data(), width, channels, out);
        }
    }
    tags[slot] = y;
    Ok(())
}

pub(crate) fn horizontal_ring_row(horizontal_sums: &[u32], width: usize, y: usize) -> &[u32] {
    let slot = y % 3;
    &horizontal_sums[slot * width..(slot + 1) * width]
}

pub(crate) fn horizontal_3tap_native_row(data: &[u8], width: usize, out: &mut [u32]) {
    eidos_frame::horizontal_3tap_luma_row_u32(data, width, out);
}

pub(crate) fn horizontal_3tap_strided_row<const STRIDE: usize>(
    data: &[u8],
    width: usize,
    out: &mut [u32],
) {
    if width == 0 {
        return;
    }
    out[0] = 3 * u32::from(data[0]) + u32::from(data[(width.min(2) - 1) * STRIDE]);
    for x in 1..width.saturating_sub(1) {
        out[x] = u32::from(data[(x - 1) * STRIDE])
            + 2 * u32::from(data[x * STRIDE])
            + u32::from(data[(x + 1) * STRIDE]);
    }
    if width > 1 {
        out[width - 1] =
            u32::from(data[(width - 2) * STRIDE]) + 3 * u32::from(data[(width - 1) * STRIDE]);
    }
}

pub(crate) fn horizontal_3tap_packed_row(
    data: &[u8],
    width: usize,
    channels: eidos_frame::PackedChannels,
    out: &mut [u32],
) {
    if width == 0 {
        return;
    }
    let bpp = channels.bytes_per_pixel();
    out[0] = 3 * u32::from(packed_luma(&data[..bpp], channels))
        + u32::from(packed_luma(
            &data[(width.min(2) - 1) * bpp..width.min(2) * bpp],
            channels,
        ));
    for (x, out_cell) in out
        .iter_mut()
        .enumerate()
        .take(width.saturating_sub(1))
        .skip(1)
    {
        let prev = (x - 1) * bpp;
        let center = x * bpp;
        let next = (x + 1) * bpp;
        *out_cell = u32::from(packed_luma(&data[prev..prev + bpp], channels))
            + 2 * u32::from(packed_luma(&data[center..center + bpp], channels))
            + u32::from(packed_luma(&data[next..next + bpp], channels));
    }
    if width > 1 {
        let prev = (width - 2) * bpp;
        let center = (width - 1) * bpp;
        out[width - 1] = u32::from(packed_luma(&data[prev..prev + bpp], channels))
            + 3 * u32::from(packed_luma(&data[center..center + bpp], channels));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_linear_modes_round_ties_to_even_exhaustively() {
        let modes = [
            GaussianBlendLinearMode::UnsharpAmount050,
            GaussianBlendLinearMode::UnsharpAmount075,
            GaussianBlendLinearMode::UnsharpAmount100,
            GaussianBlendLinearMode::HighBoost15,
            GaussianBlendLinearMode::HighBoost20,
        ];
        for mode in modes {
            for original in 0u16..=255 {
                for blurred in 0u16..=255 {
                    let expected = match mode {
                        GaussianBlendLinearMode::UnsharpAmount050 => {
                            (1.5 * f64::from(original) - 0.5 * f64::from(blurred)).round_ties_even()
                        }
                        GaussianBlendLinearMode::UnsharpAmount075 => (1.75 * f64::from(original)
                            - 0.75 * f64::from(blurred))
                        .round_ties_even(),
                        GaussianBlendLinearMode::UnsharpAmount100
                        | GaussianBlendLinearMode::HighBoost20 => {
                            2.0 * f64::from(original) - f64::from(blurred)
                        }
                        GaussianBlendLinearMode::HighBoost15 => {
                            (1.5 * f64::from(original) - 0.5 * f64::from(blurred)).round_ties_even()
                        }
                    }
                    .clamp(0.0, 255.0) as u8;
                    assert_eq!(
                        blend_gaussian_linear_value(original, blurred, mode),
                        expected
                    );
                }
            }
        }
    }
}
