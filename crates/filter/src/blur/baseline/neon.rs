#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

#[cfg(target_arch = "aarch64")]
use core::arch::aarch64 as neon_arch;
#[cfg(target_arch = "arm")]
use eidos_frame::armv7::neon as neon_arch;
use neon_arch::{
    uint16x8_t, vaddq_u16, vcombine_u16, vdupq_n_u16, vget_high_u8, vget_high_u16, vget_low_u8,
    vget_low_u16, vld1q_u8, vld1q_u16, vld2q_u8, vmovl_u8, vmull_n_u16, vqmovn_u16, vshlq_n_u16,
    vshrn_n_u32, vshrq_n_u16, vst1_u8, vst1q_u16,
};

pub(crate) fn horizontal_3tap_native_row(data: &[u8], width: usize, out: &mut [u16]) -> bool {
    if !eidos_frame::neon_ready() {
        return false;
    }
    let len = width.min(data.len()).min(out.len());
    unsafe { horizontal_3tap_native_row_neon(&data[..len], out) };
    true
}

pub(crate) fn box_3tap_horizontal_row_u16(data: &[u8], width: usize, out: &mut [u16]) -> bool {
    if !eidos_frame::neon_ready() {
        return false;
    }
    let len = width.min(data.len()).min(out.len());
    unsafe { box_3tap_horizontal_row_u16_neon(&data[..len], out) };
    true
}

pub(crate) fn horizontal_3tap_yuyv_row(data: &[u8], width: usize, out: &mut [u16]) -> bool {
    if !eidos_frame::neon_ready() {
        return false;
    }
    let len = width.min(data.len() / 2).min(out.len());
    unsafe { horizontal_3tap_yuyv_row_neon(&data[..len * 2], &mut out[..len]) };
    true
}

pub(crate) fn gaussian_3tap_vertical_row_u16(
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    dst: &mut [u8],
    width: usize,
) -> bool {
    if !eidos_frame::neon_ready() {
        return false;
    }
    let len = width
        .min(row0.len())
        .min(row1.len())
        .min(row2.len())
        .min(dst.len());
    unsafe { gaussian_3tap_vertical_row_u16_neon(row0, row1, row2, &mut dst[..len]) };
    true
}

pub(crate) fn box_3tap_vertical_row_u16(
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    dst: &mut [u8],
    width: usize,
) -> bool {
    if !eidos_frame::neon_ready() {
        return false;
    }
    let len = width
        .min(row0.len())
        .min(row1.len())
        .min(row2.len())
        .min(dst.len());
    unsafe { box_3tap_vertical_row_u16_neon(row0, row1, row2, &mut dst[..len]) };
    true
}

unsafe fn horizontal_3tap_native_row_neon(data: &[u8], out: &mut [u16]) {
    let width = data.len();
    if width == 0 {
        return;
    }
    if width == 1 {
        out[0] = 4 * u16::from(data[0]);
        return;
    }

    out[0] = 3 * u16::from(data[0]) + u16::from(data[1]);
    let end = width - 1;
    each_register(1, end, 16, |x| {
        let left = vld1q_u8(data.as_ptr().add(x - 1));
        let center = vld1q_u8(data.as_ptr().add(x));
        let right = vld1q_u8(data.as_ptr().add(x + 1));
        store_horizontal_3tap_u8x16(left, center, right, out, x);
    });
    // Narrower than a register the interior runs scalar.
    let mut x = if registers_cover(1, end, 16) { end } else { 1 };
    while x < end {
        out[x] = u16::from(data[x - 1]) + 2 * u16::from(data[x]) + u16::from(data[x + 1]);
        x += 1;
    }
    out[width - 1] = u16::from(data[width - 2]) + 3 * u16::from(data[width - 1]);
}

unsafe fn box_3tap_horizontal_row_u16_neon(data: &[u8], out: &mut [u16]) {
    let width = data.len();
    if width == 0 {
        return;
    }
    if width == 1 {
        out[0] = 3 * u16::from(data[0]);
        return;
    }

    out[0] = 2 * u16::from(data[0]) + u16::from(data[1]);
    let end = width - 1;
    each_register(1, end, 16, |x| {
        let left = vld1q_u8(data.as_ptr().add(x - 1));
        let center = vld1q_u8(data.as_ptr().add(x));
        let right = vld1q_u8(data.as_ptr().add(x + 1));
        store_box_3tap_u8x16(left, center, right, out, x);
    });
    // Narrower than a register the interior runs scalar.
    let mut x = if registers_cover(1, end, 16) { end } else { 1 };
    while x < end {
        out[x] = u16::from(data[x - 1]) + u16::from(data[x]) + u16::from(data[x + 1]);
        x += 1;
    }
    out[width - 1] = u16::from(data[width - 2]) + 2 * u16::from(data[width - 1]);
}

unsafe fn horizontal_3tap_yuyv_row_neon(data: &[u8], out: &mut [u16]) {
    let width = out.len();
    if width == 0 {
        return;
    }
    if width == 1 {
        out[0] = 4 * u16::from(data[0]);
        return;
    }

    out[0] = 3 * u16::from(data[0]) + u16::from(data[2]);
    let end = width - 1;
    each_register(1, end, 16, |x| {
        let left = vld2q_u8(data.as_ptr().add((x - 1) * 2)).0;
        let center = vld2q_u8(data.as_ptr().add(x * 2)).0;
        let right = vld2q_u8(data.as_ptr().add((x + 1) * 2)).0;
        store_horizontal_3tap_u8x16(left, center, right, out, x);
    });
    // Narrower than a register the interior runs scalar.
    let mut x = if registers_cover(1, end, 16) { end } else { 1 };
    while x < end {
        let offset = x * 2;
        out[x] =
            u16::from(data[offset - 2]) + 2 * u16::from(data[offset]) + u16::from(data[offset + 2]);
        x += 1;
    }
    let last = (width - 1) * 2;
    out[width - 1] = u16::from(data[last - 2]) + 3 * u16::from(data[last]);
}

unsafe fn gaussian_3tap_vertical_row_u16_neon(
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    dst: &mut [u8],
) {
    let len = dst.len();
    let round = vdupq_n_u16(8);
    each_register(0, len, 8, |x| {
        let sum = vaddq_u16(
            vaddq_u16(
                vld1q_u16(row0.as_ptr().add(x)),
                vld1q_u16(row2.as_ptr().add(x)),
            ),
            vaddq_u16(vshlq_n_u16::<1>(vld1q_u16(row1.as_ptr().add(x))), round),
        );
        vst1_u8(dst.as_mut_ptr().add(x), vqmovn_u16(vshrq_n_u16::<4>(sum)));
    });
    // Narrower than a register the row runs scalar.
    let mut x = if registers_cover(0, len, 8) { len } else { 0 };
    while x < len {
        let sum = row0[x] + 2 * row1[x] + row2[x];
        dst[x] = ((sum + 8) >> 4) as u8;
        x += 1;
    }
}

unsafe fn box_3tap_vertical_row_u16_neon(row0: &[u16], row1: &[u16], row2: &[u16], dst: &mut [u8]) {
    let len = dst.len();
    let round = vdupq_n_u16(4);
    each_register(0, len, 8, |x| {
        let sum = vaddq_u16(
            vaddq_u16(
                vld1q_u16(row0.as_ptr().add(x)),
                vld1q_u16(row1.as_ptr().add(x)),
            ),
            vaddq_u16(vld1q_u16(row2.as_ptr().add(x)), round),
        );
        // ceil(2^16 / 9) is exact for every possible rounded 3x3
        // box sum (0..=2299), avoiding scalar integer division.
        let lo = vshrn_n_u32::<16>(vmull_n_u16(vget_low_u16(sum), 7_282));
        let hi = vshrn_n_u32::<16>(vmull_n_u16(vget_high_u16(sum), 7_282));
        vst1_u8(dst.as_mut_ptr().add(x), vqmovn_u16(vcombine_u16(lo, hi)));
    });
    // Narrower than a register the row runs scalar.
    let mut x = if registers_cover(0, len, 8) { len } else { 0 };
    while x < len {
        dst[x] = ((row0[x] + row1[x] + row2[x] + 4) / 9) as u8;
        x += 1;
    }
}

#[inline(always)]
unsafe fn store_horizontal_3tap_u8x16(
    left: neon_arch::uint8x16_t,
    center: neon_arch::uint8x16_t,
    right: neon_arch::uint8x16_t,
    out: &mut [u16],
    x: usize,
) {
    let lo = horizontal_3tap_half(
        vmovl_u8(vget_low_u8(left)),
        vmovl_u8(vget_low_u8(center)),
        vmovl_u8(vget_low_u8(right)),
    );
    let hi = horizontal_3tap_half(
        vmovl_u8(vget_high_u8(left)),
        vmovl_u8(vget_high_u8(center)),
        vmovl_u8(vget_high_u8(right)),
    );
    vst1q_u16(out.as_mut_ptr().add(x), lo);
    vst1q_u16(out.as_mut_ptr().add(x + 8), hi);
}

#[inline(always)]
unsafe fn store_box_3tap_u8x16(
    left: neon_arch::uint8x16_t,
    center: neon_arch::uint8x16_t,
    right: neon_arch::uint8x16_t,
    out: &mut [u16],
    x: usize,
) {
    let lo = vaddq_u16(
        vaddq_u16(vmovl_u8(vget_low_u8(left)), vmovl_u8(vget_low_u8(center))),
        vmovl_u8(vget_low_u8(right)),
    );
    let hi = vaddq_u16(
        vaddq_u16(vmovl_u8(vget_high_u8(left)), vmovl_u8(vget_high_u8(center))),
        vmovl_u8(vget_high_u8(right)),
    );
    vst1q_u16(out.as_mut_ptr().add(x), lo);
    vst1q_u16(out.as_mut_ptr().add(x + 8), hi);
}

#[inline(always)]
unsafe fn horizontal_3tap_half(
    left: uint16x8_t,
    center: uint16x8_t,
    right: uint16x8_t,
) -> uint16x8_t {
    vaddq_u16(vaddq_u16(left, right), vshlq_n_u16::<1>(center))
}

/// Runs `step` on the `lanes`-wide registers covering `start..end`: full
/// steps, then one register ending at `end` that overlaps its predecessor,
/// so no column is left to a scalar tail. Every kernel here writes a pure
/// function of its inputs, so the overlap rewrites columns with the values
/// they already hold. Runs nothing when the span is narrower than one
/// register.
#[inline(always)]
fn each_register(start: usize, end: usize, lanes: usize, mut step: impl FnMut(usize)) {
    if !registers_cover(start, end, lanes) {
        return;
    }
    let mut x = start;
    while x + lanes <= end {
        step(x);
        x += lanes;
    }
    if x < end {
        step(end - lanes);
    }
}

/// Whether [`each_register`] covers `start..end` (at least one register
/// fits); otherwise the span runs scalar.
#[inline(always)]
fn registers_cover(start: usize, end: usize, lanes: usize) -> bool {
    end.saturating_sub(start) >= lanes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(width: usize) -> Vec<u8> {
        (0..width)
            .map(|x| ((x * 37 + x / 3 * 11 + 5) & 0xff) as u8)
            .collect()
    }

    fn horizontal_oracle(row: &[u8]) -> Vec<u16> {
        let width = row.len();
        let mut out = vec![0; width];
        if width == 0 {
            return out;
        }
        if width == 1 {
            out[0] = 4 * u16::from(row[0]);
            return out;
        }
        out[0] = 3 * u16::from(row[0]) + u16::from(row[1]);
        for x in 1..width - 1 {
            out[x] = u16::from(row[x - 1]) + 2 * u16::from(row[x]) + u16::from(row[x + 1]);
        }
        out[width - 1] = u16::from(row[width - 2]) + 3 * u16::from(row[width - 1]);
        out
    }

    fn box_horizontal_oracle(row: &[u8]) -> Vec<u16> {
        let width = row.len();
        let mut out = vec![0; width];
        if width == 0 {
            return out;
        }
        if width == 1 {
            out[0] = 3 * u16::from(row[0]);
            return out;
        }
        out[0] = 2 * u16::from(row[0]) + u16::from(row[1]);
        for x in 1..width - 1 {
            out[x] = u16::from(row[x - 1]) + u16::from(row[x]) + u16::from(row[x + 1]);
        }
        out[width - 1] = u16::from(row[width - 2]) + 2 * u16::from(row[width - 1]);
        out
    }

    #[test]
    fn neon_horizontal_3tap_native_row_matches_scalar_tail_widths() {
        if !eidos_frame::neon_ready() {
            return;
        }
        for width in (0..=70).chain([1918, 1920]) {
            let row = data(width);
            let mut actual = vec![0; width];
            assert!(horizontal_3tap_native_row(&row, width, &mut actual));
            assert_eq!(actual, horizontal_oracle(&row), "width {width}");
        }
    }

    #[test]
    fn neon_box_3tap_horizontal_row_matches_scalar_tail_widths() {
        if !eidos_frame::neon_ready() {
            return;
        }
        crate::accel::conform_all(
            &[
                ("eidos.filter.blur_box", daedalus_accel::Backend::Neon32),
                ("eidos.filter.blur_box", daedalus_accel::Backend::Neon64),
            ],
            || {
                for width in (0..=70).chain([1918, 1920]) {
                    let row = data(width);
                    let mut actual = vec![0; width];
                    assert!(box_3tap_horizontal_row_u16(&row, width, &mut actual));
                    assert_eq!(actual, box_horizontal_oracle(&row), "width {width}");
                }
            },
        );
    }

    #[test]
    fn neon_horizontal_3tap_yuyv_row_matches_scalar_tail_widths() {
        if !eidos_frame::neon_ready() {
            return;
        }
        for width in (0..=70).chain([1918, 1920]) {
            let luma = data(width);
            let mut row = vec![0u8; width * 2];
            for x in 0..width {
                row[x * 2] = luma[x];
                row[x * 2 + 1] = ((x * 19 + 7) & 0xff) as u8;
            }
            let mut actual = vec![0; width];
            assert!(horizontal_3tap_yuyv_row(&row, width, &mut actual));
            assert_eq!(actual, horizontal_oracle(&luma), "width {width}");
        }
    }

    #[test]
    fn neon_gaussian_3tap_vertical_row_matches_scalar_tail_widths() {
        if !eidos_frame::neon_ready() {
            return;
        }
        crate::accel::conform_all(
            &[
                (
                    "eidos.filter.blur_gaussian",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.filter.blur_gaussian",
                    daedalus_accel::Backend::Neon64,
                ),
            ],
            || {
                for width in (0..=70).chain([1918, 1920]) {
                    let row0: Vec<u16> = (0..width).map(|x| ((x * 3 + 7) & 0xff) as u16).collect();
                    let row1: Vec<u16> = (0..width).map(|x| ((x * 5 + 11) & 0xff) as u16).collect();
                    let row2: Vec<u16> =
                        (0..width).map(|x| ((x * 13 + 17) & 0xff) as u16).collect();
                    let mut actual = vec![0; width];
                    assert!(gaussian_3tap_vertical_row_u16(
                        &row0,
                        &row1,
                        &row2,
                        &mut actual,
                        width
                    ));
                    let expected: Vec<u8> = (0..width)
                        .map(|x| ((row0[x] + 2 * row1[x] + row2[x] + 8) >> 4) as u8)
                        .collect();
                    assert_eq!(actual, expected, "width {width}");
                }
            },
        );
    }

    #[test]
    fn neon_box_3tap_vertical_row_matches_scalar_tail_widths() {
        if !eidos_frame::neon_ready() {
            return;
        }
        for width in (0..=70).chain([1918, 1920]) {
            let row0: Vec<u16> = (0..width).map(|x| ((x * 53 + 7) % 766) as u16).collect();
            let row1: Vec<u16> = (0..width).map(|x| ((x * 97 + 11) % 766) as u16).collect();
            let row2: Vec<u16> = (0..width).map(|x| ((x * 193 + 17) % 766) as u16).collect();
            let mut actual = vec![0; width];
            assert!(box_3tap_vertical_row_u16(
                &row0,
                &row1,
                &row2,
                &mut actual,
                width
            ));
            let expected: Vec<u8> = (0..width)
                .map(|x| ((row0[x] + row1[x] + row2[x] + 4) / 9) as u8)
                .collect();
            assert_eq!(actual, expected, "width {width}");
        }
    }
}
