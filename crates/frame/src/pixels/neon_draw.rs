#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The draw crate's byte work on AArch64 NEON (opt-in `neon` feature): the
//! one-pixel stroke runs and the layout-converting replace overlay. Written,
//! untested on board.

use super::PackedChannels;
use core::arch::aarch64::*;

const LANE: usize = 16;

/// One stroke's colour rule over the `n` pixels of `pixels` (`bpp` of 1, 3 or
/// 4 bytes each), for the draw crate's run writer. `mode` 0 sets each channel
/// to `k`; 2 adds `k` with saturation; any other value blends
/// `(d * inv + k) / 255`, the division exact for `d * inv + k <= 255 * 255 +
/// 127`. Alpha (the fourth byte) becomes `alpha`.
pub fn paint_run(
    pixels: &mut [u8],
    n: usize,
    bpp: usize,
    mode: usize,
    k: [usize; 3],
    inv: usize,
    alpha: usize,
) -> bool {
    assert!(matches!(bpp, 1 | 3 | 4), "one, three or four bytes a pixel");
    assert!(pixels.len() / bpp >= n, "run inside the row");
    // SAFETY: NEON is baseline on AArch64; `n` pixels of `bpp` bytes lie
    // inside `pixels`.
    unsafe { paint_lanes(pixels, n, bpp, mode, k, inv, alpha) };
    true
}

#[inline(always)]
unsafe fn paint_channel(d: uint8x16_t, mode: usize, k: usize, inv: usize) -> uint8x16_t {
    match mode {
        0 => vdupq_n_u8(k as u8),
        2 => vqaddq_u8(d, vdupq_n_u8(k as u8)),
        _ => {
            let (kw, invw) = (vdupq_n_u16(k as u16), vdup_n_u8(inv as u8));
            let divide = |x: uint16x8_t| {
                // `(x + (x >> 8) + 1) >> 8`: exact for x <= 255 * 255 + 127.
                vshrn_n_u16::<8>(vaddq_u16(vaddq_u16(x, vshrq_n_u16::<8>(x)), vdupq_n_u16(1)))
            };
            let low = divide(vaddq_u16(vmull_u8(vget_low_u8(d), invw), kw));
            let high = divide(vaddq_u16(vmull_u8(vget_high_u8(d), invw), kw));
            vcombine_u8(low, high)
        }
    }
}

#[inline(always)]
fn paint_byte(d: u8, mode: usize, k: usize, inv: usize) -> u8 {
    match mode {
        0 => k as u8,
        2 => d.saturating_add(k as u8),
        _ => ((usize::from(d) * inv + k) / 255) as u8,
    }
}

#[target_feature(enable = "neon")]
unsafe fn paint_lanes(
    pixels: &mut [u8],
    n: usize,
    bpp: usize,
    mode: usize,
    k: [usize; 3],
    inv: usize,
    alpha: usize,
) {
    let p = pixels.as_mut_ptr();
    let mut x = 0usize;
    while x + LANE <= n {
        let at = p.add(x * bpp);
        match bpp {
            1 => vst1q_u8(at, paint_channel(vld1q_u8(at), mode, k[0], inv)),
            3 => {
                let mut v = vld3q_u8(at);
                v.0 = paint_channel(v.0, mode, k[0], inv);
                v.1 = paint_channel(v.1, mode, k[1], inv);
                v.2 = paint_channel(v.2, mode, k[2], inv);
                vst3q_u8(at, v);
            }
            _ => {
                let mut v = vld4q_u8(at);
                v.0 = paint_channel(v.0, mode, k[0], inv);
                v.1 = paint_channel(v.1, mode, k[1], inv);
                v.2 = paint_channel(v.2, mode, k[2], inv);
                v.3 = vdupq_n_u8(alpha as u8);
                vst4q_u8(at, v);
            }
        }
        x += LANE;
    }
    for pixel in pixels[x * bpp..n * bpp].chunks_exact_mut(bpp) {
        for (channel, value) in pixel.iter_mut().take(3).enumerate() {
            *value = paint_byte(*value, mode, k[channel], inv);
        }
        if bpp == 4 {
            pixel[3] = alpha as u8;
        }
    }
}

/// The layout-converting replace overlay (`replace_overlay_row`): each pixel's
/// red, green and blue moved to the destination layout, and alpha copied or,
/// from a three-byte source, set to 255. False for a same-layout pair (the
/// caller's copy).
pub(super) fn replace_packed_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    if src_channels == dst_channels {
        return false;
    }
    let (sbpp, dbpp) = (
        src_channels.bytes_per_pixel(),
        dst_channels.bytes_per_pixel(),
    );
    let red_first = |c| matches!(c, PackedChannels::Rgb | PackedChannels::Rgba);
    let swap = red_first(src_channels) != red_first(dst_channels);
    let n = width.min(src.len() / sbpp).min(dst.len() / dbpp);
    // SAFETY: NEON is baseline on AArch64; `n` pixels of each layout lie
    // inside the rows.
    unsafe { replace_lanes(src, dst, n, sbpp, dbpp, swap) };
    true
}

#[target_feature(enable = "neon")]
unsafe fn replace_lanes(
    src: &[u8],
    dst: &mut [u8],
    n: usize,
    sbpp: usize,
    dbpp: usize,
    swap: bool,
) {
    let mut x = 0usize;
    while x + LANE <= n {
        let from = src.as_ptr().add(x * sbpp);
        let (a, b, c, alpha) = if sbpp == 4 {
            let v = vld4q_u8(from);
            (v.0, v.1, v.2, v.3)
        } else {
            let v = vld3q_u8(from);
            (v.0, v.1, v.2, vdupq_n_u8(255))
        };
        let (a, c) = if swap { (c, a) } else { (a, c) };
        let to = dst.as_mut_ptr().add(x * dbpp);
        if dbpp == 4 {
            vst4q_u8(to, uint8x16x4_t(a, b, c, alpha));
        } else {
            vst3q_u8(to, uint8x16x3_t(a, b, c));
        }
        x += LANE;
    }
    while x < n {
        let (from, to) = (
            &src[x * sbpp..(x + 1) * sbpp],
            &mut dst[x * dbpp..(x + 1) * dbpp],
        );
        let (r0, r2) = if swap {
            (from[2], from[0])
        } else {
            (from[0], from[2])
        };
        to[0] = r0;
        to[1] = from[1];
        to[2] = r2;
        if dbpp == 4 {
            to[3] = if sbpp == 4 { from[3] } else { 255 };
        }
        x += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    fn bytes(seed: u64, n: usize) -> Vec<u8> {
        let mut state = seed | 1;
        (0..n)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state as u8
            })
            .collect()
    }

    #[test]
    fn neon_replace_overlay_rows_match_scalar() {
        crate::accel::conform(
            "eidos.draw.overlay_frame_replace",
            daedalus_accel::Backend::Neon64,
            || {
                let all = [
                    PackedChannels::Rgb,
                    PackedChannels::Bgr,
                    PackedChannels::Rgba,
                    PackedChannels::Bgra,
                ];
                // The channel index of red, green, blue and alpha.
                let order = |c: PackedChannels| match c {
                    PackedChannels::Rgb | PackedChannels::Rgba => [0, 1, 2, 3],
                    PackedChannels::Bgr | PackedChannels::Bgra => [2, 1, 0, 3],
                };
                let widths = (0..=70).chain([95, 127, 128, 129, 257, 1000, 1283]);
                for n in widths {
                    for &from in &all {
                        for &to in &all {
                            let (sb, db) = (from.bytes_per_pixel(), to.bytes_per_pixel());
                            let src = bytes(0x63 + n as u64 * 7 + sb as u64, n * sb);
                            let base = bytes(0x74 + n as u64, n * db + 3);
                            let mut want = base.clone();
                            for x in 0..n {
                                let (so, d) = (order(from), order(to));
                                for c in 0..3 {
                                    want[x * db + d[c]] = src[x * sb + so[c]];
                                }
                                if db == 4 {
                                    want[x * db + 3] = if sb == 4 { src[x * sb + 3] } else { 255 };
                                }
                            }
                            let mut got = base.clone();
                            let ran = replace_packed_row(from, to, n, &src, &mut got);
                            assert_eq!(ran, from != to);
                            if ran {
                                assert_eq!(got, want, "{from:?} -> {to:?} n={n}");
                            }
                        }
                    }
                }
            },
        );
    }
}
