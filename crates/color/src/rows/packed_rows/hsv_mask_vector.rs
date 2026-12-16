//! HSV range masks on the shared vector lanes.
//!
//! [`hsv_range_mask_row`] recomputes `rgb_to_hsv` in `f32` lanes with the
//! scalar function's operations in the same order, so hue, saturation and
//! value are IEEE-identical to the scalar values, then runs the range test
//! on those lanes. Divisions by a zero delta or maximum use a tiny positive
//! floor instead of a select: the floored quotient is zero where the scalar
//! returns zero, and the hue of a zero delta is replaced by zero.

use super::vector_pixels::{PixelBlocks, load_rgb, packed_lanes, run_pixel_blocks};
use crate::HsvRange;
use eidos_core::{CvBackendKind, EidosError, EidosResult};
use eidos_frame::PackedChannels;
use eidos_frame::vector::{F32Of, F32x, I16x, I32Of, I32x, U8x};

/// Smallest divisor used in place of zero. Every nonzero channel difference
/// or maximum is at least 1/255, far above this, so only zero is affected.
const DIVISOR_FLOOR: f32 = 1.0e-30;

/// Whether HSV range masks run on the vector lanes: only where the lanes
/// split packed channels natively (AVX2, NEON), like the other packed
/// colour kernels. The portable arrays and SSE2 keep the scalar rows.
pub(crate) fn hsv_range_mask_on_lanes() -> bool {
    packed_lanes(false)
}

/// Writes the HSV range mask of one packed row (`255` inside the range, `0`
/// outside), returning the backend that ran.
pub(crate) fn hsv_range_mask_row(
    range: HsvRange,
    channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<CvBackendKind> {
    if src.len() < width * channels.bytes_per_pixel() || dst.len() < width {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "HSV mask row is shorter than its width",
        });
    }
    Ok(run_pixel_blocks(
        HsvMaskRow {
            range,
            channels,
            src,
            dst,
        },
        width,
    ))
}

struct HsvMaskRow<'a> {
    range: HsvRange,
    channels: PackedChannels,
    src: &'a [u8],
    dst: &'a mut [u8],
}

impl PixelBlocks for HsvMaskRow<'_> {
    #[inline(always)]
    fn block<V: U8x>(&mut self, pixel: usize) {
        let ([r, g, b], _alpha) = load_rgb::<V>(
            self.channels,
            &self.src[pixel * self.channels.bytes_per_pixel()..],
        );
        let (r, g, b) = (quarters::<V>(r), quarters::<V>(g), quarters::<V>(b));
        let mut halves = [V::I16::splat(0); 2];
        for (half, out) in halves.iter_mut().enumerate() {
            let low = hsv_mask_quarter::<V>([r[half][0], g[half][0], b[half][0]], self.range);
            let high = hsv_mask_quarter::<V>([r[half][1], g[half][1], b[half][1]], self.range);
            *out = I16x::narrow_sat([low, high]);
        }
        V::narrow_sat(halves).store(&mut self.dst[pixel..]);
    }
}

/// Zero-extends one byte register into four 32-bit quarters, in order.
#[inline(always)]
fn quarters<V: U8x>(bytes: V) -> [[I32Of<V>; 2]; 2] {
    let halves = bytes.widen();
    [halves[0].widen(), halves[1].widen()]
}

/// The 0/255 mask of one quarter register of pixels.
#[inline(always)]
fn hsv_mask_quarter<V: U8x>([r, g, b]: [I32Of<V>; 3], range: HsvRange) -> I32Of<V> {
    let k = I32Of::<V>::splat;
    let f = F32Of::<V>::splat;
    let zero = f(0.0);
    let floor = f(DIVISOR_FLOOR);
    let r = r.to_f32().div(f(255.0));
    let g = g.to_f32().div(f(255.0));
    let b = b.to_f32().div(f(255.0));

    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max.sub(min);
    let safe_delta = delta.max(floor);
    // Red: 60 * rem_euclid((g - b) / delta, 6). The quotient lies in
    // [-1, 1], where the remainder is the quotient itself.
    let red = g.sub(b).div(safe_delta);
    let red = F32x::select(zero.gt_mask(red), red.add(f(6.0)), red).mul(f(60.0));
    let green = b.sub(r).div(safe_delta).add(f(2.0)).mul(f(60.0));
    let blue = r.sub(g).div(safe_delta).add(f(4.0)).mul(f(60.0));
    let hue = F32x::select(
        max.eq_mask(r),
        red,
        F32x::select(max.eq_mask(g), green, blue),
    );
    let hue = F32x::select(delta.eq_mask(zero), zero, hue);
    let saturation = delta.div(max.max(floor));
    let value = max;

    let hue_in = if range.min_h <= range.max_h {
        hue.ge_mask(f(range.min_h)).and(f(range.max_h).ge_mask(hue))
    } else {
        hue.ge_mask(f(range.min_h)).or(f(range.max_h).ge_mask(hue))
    };
    let inside = hue_in
        .and(saturation.ge_mask(f(range.min_s)))
        .and(f(range.max_s).ge_mask(saturation))
        .and(value.ge_mask(f(range.min_v)))
        .and(f(range.max_v).ge_mask(value));
    I32x::select(inside, k(255), k(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ColorMaskConfig;
    use crate::rows::mask_rows::color_matches;
    use eidos_frame::read_rgba8;

    const LAYOUTS: [PackedChannels; 4] = [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ];

    /// Hue wraps, exact boundaries, narrow windows and the full range.
    fn ranges() -> [HsvRange; 7] {
        [
            HsvRange {
                min_h: 0.0,
                max_h: 360.0,
                min_s: 0.0,
                max_s: 1.0,
                min_v: 0.0,
                max_v: 1.0,
            },
            HsvRange {
                min_h: 300.0,
                max_h: 60.0,
                min_s: 0.2,
                max_s: 1.0,
                min_v: 0.1,
                max_v: 0.9,
            },
            HsvRange {
                min_h: 100.0,
                max_h: 140.0,
                min_s: 0.25,
                max_s: 0.75,
                min_v: 0.0,
                max_v: 1.0,
            },
            HsvRange {
                min_h: 60.0,
                max_h: 60.0,
                min_s: 0.0,
                max_s: 1.0,
                min_v: 0.5,
                max_v: 0.5,
            },
            HsvRange {
                min_h: 0.0,
                max_h: 0.0,
                min_s: 0.5,
                max_s: 0.5,
                min_v: 0.0,
                max_v: 1.0,
            },
            HsvRange {
                min_h: 180.0,
                max_h: 240.0,
                min_s: 0.0,
                max_s: 0.0,
                min_v: 0.3,
                max_v: 0.7,
            },
            HsvRange {
                min_h: 10.0,
                max_h: 350.0,
                min_s: 0.1,
                max_s: 0.9,
                min_v: 0.2,
                max_v: 0.8,
            },
        ]
    }

    /// Bytes from a seeded generator, with edge values mixed in often.
    fn pattern(len: usize, seed: u32) -> Vec<u8> {
        let mut state = seed.wrapping_mul(2_654_435_761).wrapping_add(1);
        (0..len)
            .map(|_| {
                state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                let v = (state >> 16) as u8;
                match v % 9 {
                    0 => 0,
                    1 => 255,
                    2 => 1,
                    3 => 254,
                    4 => 128,
                    _ => v,
                }
            })
            .collect()
    }

    #[test]
    fn hsv_range_rows_match_the_scalar_test_for_every_layout_width_and_range() {
        crate::accel::conform_all(
            &[
                ("eidos.color.apply_mask", daedalus_accel::Backend::Neon32),
                ("eidos.color.apply_mask", daedalus_accel::Backend::Rvv),
                ("eidos.color.apply_mask", daedalus_accel::Backend::Neon64),
                ("eidos.color.apply_mask", daedalus_accel::Backend::X86Avx2),
                ("eidos.color.apply_mask", daedalus_accel::Backend::X86Sse2),
            ],
            || {
                for channels in LAYOUTS {
                    let bpp = channels.bytes_per_pixel();
                    for width in [
                        1usize, 2, 3, 5, 7, 8, 15, 16, 17, 31, 32, 33, 63, 64, 65, 100,
                    ] {
                        for (index, range) in ranges().into_iter().enumerate() {
                            let seed = (width as u32) * 31 + index as u32;
                            let src = pattern(width * bpp, seed);
                            let mut dst = vec![0xA5; width + 3];
                            hsv_range_mask_row(range, channels, width, &src, &mut dst)
                                .expect("HSV mask row");
                            for x in 0..width {
                                let rgba = read_rgba8(&src[x * bpp..(x + 1) * bpp], channels);
                                let expected =
                                    if color_matches(&ColorMaskConfig::HsvRange(range), rgba) {
                                        255
                                    } else {
                                        0
                                    };
                                assert_eq!(
                                    dst[x], expected,
                                    "{channels:?} width {width} range {index} pixel {x} {rgba:?}"
                                );
                            }
                            assert_eq!(&dst[width..], &[0xA5; 3], "{channels:?} width {width}");
                        }
                    }
                }
            },
        );
    }

    #[test]
    fn hsv_range_rows_reject_a_short_source_row() {
        let mut dst = vec![0u8; 4];
        assert!(
            hsv_range_mask_row(ranges()[0], PackedChannels::Rgb, 4, &[0u8; 8], &mut dst).is_err()
        );
    }
}
