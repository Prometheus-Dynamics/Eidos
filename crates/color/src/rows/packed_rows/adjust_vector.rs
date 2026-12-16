//! Brightness and contrast as fixed-point lane arithmetic.
//!
//! The adjustment's byte table is usually affine: `round((v - 128) * c +
//! 128 + b)`, clamped. When a fixed-point form reproduces the table on all
//! 256 bytes (checked exhaustively when the plan is built), rows run it as
//! a few 16-bit lane operations per register instead of `lookup256`'s 16
//! shuffles, and over raw bytes, so four-byte rows need no channel split:
//! alpha bytes are restored with one select.

use eidos_core::CvBackendKind;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::vector::{I16x, U8Kernel, U8x, dispatch};

/// `clamp((((v << 8) * scale) >> 16) + offset) >> SHIFT, 0, 255)`, the
/// multiply unsigned and the rest in wrapping `i16` lanes, as the kernel
/// computes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct AffineBytes {
    scale: u16,
    offset: i16,
    shift: u8,
}

impl AffineBytes {
    /// A form that reproduces `table` on every byte, searched near `slope`
    /// with the finest shift that keeps the sums in `i16`.
    pub(crate) fn fit(table: &[u8; 256], slope: f32) -> Option<Self> {
        if !(slope.is_finite() && slope > 0.0) {
            return None;
        }
        for shift in (1..=MAX_SHIFT).rev() {
            let ideal = (f64::from(slope) * f64::from(1u32 << (8 + shift))).round() as i64;
            for scale in ideal - 2..=ideal + 2 {
                let Ok(scale) = u16::try_from(scale) else {
                    continue;
                };
                let Some(offset) = fit_offset(table, scale, shift) else {
                    continue;
                };
                let form = Self {
                    scale,
                    offset,
                    shift,
                };
                if (0..=255u8).all(|v| form.apply(v) == table[usize::from(v)]) {
                    return Some(form);
                }
            }
        }
        None
    }

    /// The scalar form of one byte, with the kernel's `i16` wrapping.
    fn apply(self, value: u8) -> u8 {
        let product = ((u32::from(value) << 8) * u32::from(self.scale)) >> 16;
        let sum = (product as u16 as i16).wrapping_add(self.offset);
        (sum >> self.shift).clamp(0, 255) as u8
    }
}

/// Shifts [`AffineBytes::fit`] tries, from 1; the kernel is monomorphized
/// per shift.
const MAX_SHIFT: u8 = 6;

/// The offset interval every byte's target allows, or `None`.
fn fit_offset(table: &[u8; 256], scale: u16, shift: u8) -> Option<i16> {
    let (mut low, mut high) = (i64::MIN, i64::MAX);
    let unit = 1i64 << shift;
    for (value, &target) in table.iter().enumerate() {
        let product = ((value as i64) * i64::from(scale)) >> 8;
        if product > i64::from(i16::MAX) {
            return None;
        }
        let target = i64::from(target);
        // Saturated targets only bound one side: `narrow_sat` clamps.
        if target > 0 {
            low = low.max(target * unit - product);
        }
        if target < 255 {
            high = high.min((target + 1) * unit - 1 - product);
        }
    }
    let offset = low.max(i64::from(i16::MIN));
    (offset <= high)
        .then(|| i16::try_from(offset).ok())
        .flatten()
}

/// Maps every color byte of `row` in place, keeping each fourth byte when
/// `alpha`; returns the bytes the full registers covered (whole pixels) and
/// the backend that ran. The caller maps the rest.
pub(crate) fn affine_bytes_row(
    form: AffineBytes,
    alpha: bool,
    row: &mut [u8],
) -> (usize, CvBackendKind) {
    macro_rules! run {
        ($($shift:literal),+) => {
            match form.shift {
                $($shift => dispatch(AffineRow::<$shift> { form, alpha, row }),)+
                _ => unreachable!("fit keeps the shift in range"),
            }
        };
    }
    run!(1, 2, 3, 4, 5, 6)
}

struct AffineRow<'a, const SHIFT: i32> {
    form: AffineBytes,
    alpha: bool,
    row: &'a mut [u8],
}

impl<const SHIFT: i32> U8Kernel for AffineRow<'_, SHIFT> {
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(self) -> usize {
        let scale = <V::I16 as I16x>::splat(self.form.scale as i16);
        let offset = <V::I16 as I16x>::splat(self.form.offset);
        let mut keep = [0u8; 32];
        if self.alpha {
            for byte in keep.iter_mut().skip(3).step_by(4) {
                *byte = u8::MAX;
            }
        }
        let keep = V::load(&keep);
        let full = self.row.len() / V::LANES * V::LANES;
        for register in self.row[..full].chunks_exact_mut(V::LANES) {
            let bytes = V::load(register);
            let [low, high] = bytes.widen();
            let mapped = V::narrow_sat([
                affine::<_, SHIFT>(low, scale, offset),
                affine::<_, SHIFT>(high, scale, offset),
            ]);
            V::select(keep, bytes, mapped).store(register);
        }
        full
    }
}

#[inline(always)]
fn affine<I: I16x, const SHIFT: i32>(value: I, scale: I, offset: I) -> I {
    value
        .shl::<8>()
        .mul_high_unsigned(scale)
        .wrapping_add(offset)
        .shr::<SHIFT>()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(brightness: f32, contrast: f32) -> [u8; 256] {
        core::array::from_fn(|value| {
            let adjusted = ((value as f32 - 128.0) * contrast) + 128.0 + brightness;
            adjusted.round().clamp(0.0, 255.0) as u8
        })
    }

    #[test]
    fn affine_forms_reproduce_common_adjustment_tables() {
        let mut fitted = 0;
        let mut tried = 0;
        for contrast in [0.25f32, 0.5, 0.9, 1.0, 1.05, 1.1, 1.25, 1.5, 1.9, 2.0] {
            for brightness in [-64.0f32, -8.0, 0.0, 0.5, 8.0, 40.0] {
                let table = table(brightness, contrast);
                tried += 1;
                if let Some(form) = AffineBytes::fit(&table, contrast) {
                    fitted += 1;
                    for value in 0..=255u8 {
                        assert_eq!(form.apply(value), table[usize::from(value)]);
                    }
                }
            }
        }
        // The benchmarked brightness 8, contrast 1.05 table must fit.
        assert!(AffineBytes::fit(&table(8.0, 1.05), 1.05).is_some());
        assert!(fitted * 2 > tried, "{fitted} of {tried}");
    }

    #[test]
    fn affine_rows_match_the_scalar_form_for_every_byte_and_tail() {
        crate::accel::conform_all(
            &[
                ("eidos.color.adjust_color", daedalus_accel::Backend::Neon32),
                ("eidos.color.adjust_color", daedalus_accel::Backend::Rvv),
                ("eidos.color.adjust_color", daedalus_accel::Backend::Neon64),
                ("eidos.color.adjust_color", daedalus_accel::Backend::X86Avx2),
                ("eidos.color.adjust_color", daedalus_accel::Backend::X86Sse2),
            ],
            || {
                let table = table(8.0, 1.05);
                let form = AffineBytes::fit(&table, 1.05).expect("fits");
                for alpha in [false, true] {
                    for len in (0..=130).chain([1920 * 3, 1920 * 4]) {
                        let src: Vec<u8> = (0..len).map(|i| (i * 37 + i / 256) as u8).collect();
                        let mut row = src.clone();
                        let (done, _) = affine_bytes_row(form, alpha, &mut row);
                        assert_eq!(done % 4, 0);
                        for (i, (&out, &value)) in row.iter().zip(&src).enumerate() {
                            let expected = if i >= done || (alpha && i % 4 == 3) {
                                value
                            } else {
                                table[usize::from(value)]
                            };
                            assert_eq!(out, expected, "alpha {alpha} len {len} byte {i}");
                        }
                    }
                }
            },
        );
    }
}
