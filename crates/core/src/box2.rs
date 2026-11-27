//! 2×2 box downscale row kernel with a safe 32-bit SWAR fast path for MCU targets.

use styx_simd::SimdBackend;

/// Safe 32-bit SWAR 2×2 box average: computes `dst[x] = ((top[2x] + top[2x+1] +
/// bottom[2x] + bottom[2x+1] + 2) >> 2) as u8` for `0..width`.
///
/// Processes 4 output pixels (8 input bytes from each row) per iteration using
/// four `u32` loads and one `u32` store, cutting memory traffic 4× compared to
/// byte-by-byte scalar loops on 32-bit MCUs (`riscv32`, `xtensa`, `thumbv7em`)
/// with zero `unsafe` and bit-exact agreement with `styx_simd::box2_row`.
#[inline]
pub fn box2_row_swar32(top: &[u8], bottom: &[u8], dst: &mut [u8], width: usize) {
    let top = &top[..width * 2];
    let bottom = &bottom[..width * 2];
    let dst = &mut dst[..width];

    let mut d_chunks = dst.chunks_exact_mut(4);
    let mut t_chunks = top.chunks_exact(8);
    let mut b_chunks = bottom.chunks_exact(8);

    #[inline(always)]
    fn avg2(t: u32, b: u32) -> u32 {
        let lo = (t & 0x00FF_00FF) + (b & 0x00FF_00FF);
        let hi = ((t >> 8) & 0x00FF_00FF) + ((b >> 8) & 0x00FF_00FF);
        let sum = lo + hi + 0x0002_0002;
        (sum >> 2) & 0x00FF_00FF
    }

    for ((d, t), b) in d_chunks
        .by_ref()
        .zip(t_chunks.by_ref())
        .zip(b_chunks.by_ref())
    {
        let t0 = u32::from_le_bytes([t[0], t[1], t[2], t[3]]);
        let b0 = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        let a0 = avg2(t0, b0);

        let t1 = u32::from_le_bytes([t[4], t[5], t[6], t[7]]);
        let b1 = u32::from_le_bytes([b[4], b[5], b[6], b[7]]);
        let a1 = avg2(t1, b1);

        let packed =
            (a0 & 0xFF) | ((a0 >> 8) & 0xFF00) | ((a1 & 0xFF) << 16) | ((a1 & 0x00FF_0000) << 8);
        d.copy_from_slice(&packed.to_le_bytes());
    }

    let d_rem = d_chunks.into_remainder();
    let t_rem = t_chunks.remainder();
    let b_rem = b_chunks.remainder();
    for (i, d) in d_rem.iter_mut().enumerate() {
        let x = i * 2;
        let sum = u16::from(t_rem[x])
            + u16::from(t_rem[x + 1])
            + u16::from(b_rem[x])
            + u16::from(b_rem[x + 1]);
        *d = ((sum + 2) >> 2) as u8;
    }
}

/// One row of 2×2 box downscale: delegates to `styx_simd::box2_row` on targets
/// with SIMD backends (x86/AArch64/RV64/ARMv7-Linux) and uses [`box2_row_swar32`]
/// on 32-bit bare-metal / scalar targets.
#[inline]
pub fn box2_row(top: &[u8], bottom: &[u8], dst: &mut [u8], width: usize) -> SimdBackend {
    #[cfg(all(
        target_pointer_width = "32",
        not(all(target_arch = "arm", target_os = "linux"))
    ))]
    {
        box2_row_swar32(top, bottom, dst, width);
        SimdBackend::Scalar
    }
    #[cfg(not(all(
        target_pointer_width = "32",
        not(all(target_arch = "arm", target_os = "linux"))
    )))]
    {
        styx_simd::box2_row(top, bottom, dst, width)
    }
}

/// Safe 32-bit SWAR 4×4 box average: computes `dst[x] = ((sum of 4×4 block at
/// 4x..4x+4 across r0..r3) + 8) >> 4` for `0..width`.
///
/// Reads four 32-bit words per output pixel (16 input bytes in 4 loads) with
/// zero `unsafe` and zero intermediate 2× buffer, ideal for 4× quarter-res
/// acquisition on 720p/1080p frames.
#[inline]
pub fn box4_row(r0: &[u8], r1: &[u8], r2: &[u8], r3: &[u8], dst: &mut [u8], width: usize) {
    let span = width * 4;
    let r0 = &r0[..span];
    let r1 = &r1[..span];
    let r2 = &r2[..span];
    let r3 = &r3[..span];
    let dst = &mut dst[..width];

    for ((((d, c0), c1), c2), c3) in dst
        .iter_mut()
        .zip(r0.chunks_exact(4))
        .zip(r1.chunks_exact(4))
        .zip(r2.chunks_exact(4))
        .zip(r3.chunks_exact(4))
    {
        let w0 = u32::from_le_bytes([c0[0], c0[1], c0[2], c0[3]]);
        let w1 = u32::from_le_bytes([c1[0], c1[1], c1[2], c1[3]]);
        let w2 = u32::from_le_bytes([c2[0], c2[1], c2[2], c2[3]]);
        let w3 = u32::from_le_bytes([c3[0], c3[1], c3[2], c3[3]]);
        // Each 16-bit half accumulates 4 bytes (<= 1020), then `lo + hi`
        // accumulates 8 bytes (<= 2040 < 65536) with zero cross-lane carry.
        let lo = (w0 & 0x00FF_00FF) + (w1 & 0x00FF_00FF) + (w2 & 0x00FF_00FF) + (w3 & 0x00FF_00FF);
        let hi = ((w0 >> 8) & 0x00FF_00FF)
            + ((w1 >> 8) & 0x00FF_00FF)
            + ((w2 >> 8) & 0x00FF_00FF)
            + ((w3 >> 8) & 0x00FF_00FF);
        let pairs = lo + hi;
        let total = (pairs & 0xFFFF) + (pairs >> 16);
        *d = ((total + 8) >> 4) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use alloc::vec::Vec;

    #[test]
    fn box2_row_swar32_matches_styx_scalar_for_all_widths_and_extremes() {
        let patterns: &[&[u8]] = &[
            &[0, 0, 0, 0, 255, 255, 255, 255],
            &[0, 1, 2, 3, 252, 253, 254, 255],
            &[127, 128, 129, 130, 63, 64, 191, 192],
        ];
        for width in [0usize, 1, 2, 3, 4, 5, 7, 8, 15, 16, 31, 63, 64, 67] {
            for (p_idx, pat) in patterns.iter().enumerate() {
                let top: Vec<u8> = (0..width * 2)
                    .map(|i| pat[(i + p_idx) % pat.len()].wrapping_add((i * 13) as u8))
                    .collect();
                let bot: Vec<u8> = (0..width * 2)
                    .map(|i| pat[(i + p_idx + 3) % pat.len()].wrapping_add((i * 29) as u8))
                    .collect();
                let mut want = vec![0xAAu8; width];
                let mut got = vec![0xAAu8; width];
                styx_simd::box2_row(&top, &bot, &mut want, width);
                box2_row_swar32(&top, &bot, &mut got, width);
                assert_eq!(got, want, "width={width} pattern={p_idx}");
            }
        }
        // Exhaustive check of all 256*256 pairs for top/bottom boundary rounding.
        let mut top = [0u8; 512];
        let mut bot = [0u8; 512];
        let mut want = [0u8; 256];
        let mut got = [0u8; 256];
        for a in [0u8, 1, 2, 3, 127, 128, 253, 254, 255] {
            for b in [0u8, 1, 2, 3, 127, 128, 253, 254, 255] {
                for x in 0..256 {
                    top[x * 2] = a;
                    top[x * 2 + 1] = x as u8;
                    bot[x * 2] = b;
                    bot[x * 2 + 1] = 255 - x as u8;
                }
                styx_simd::box2_row(&top, &bot, &mut want, 256);
                box2_row_swar32(&top, &bot, &mut got, 256);
                assert_eq!(got, want, "a={a} b={b}");
            }
        }
    }

    #[test]
    fn box4_row_matches_exact_4x4_average() {
        for width in [0usize, 1, 2, 3, 4, 7, 15, 33, 64] {
            let make_row = |seed: usize| -> Vec<u8> {
                (0..width * 4)
                    .map(|i| ((i.wrapping_mul(37 + seed * 13) + seed * 53) & 0xff) as u8)
                    .collect()
            };
            let (r0, r1, r2, r3) = (make_row(0), make_row(1), make_row(2), make_row(3));
            let mut got = vec![0x55u8; width];
            box4_row(&r0, &r1, &r2, &r3, &mut got, width);
            for x in 0..width {
                let mut sum = 0u32;
                for dx in 0..4 {
                    sum += u32::from(r0[x * 4 + dx])
                        + u32::from(r1[x * 4 + dx])
                        + u32::from(r2[x * 4 + dx])
                        + u32::from(r3[x * 4 + dx]);
                }
                assert_eq!(got[x], ((sum + 8) >> 4) as u8, "width={width} x={x}");
            }
        }
        // Extreme 0 and 255 boundaries.
        let zeros = [0u8; 16];
        let maxes = [255u8; 16];
        let mut out = [0u8; 4];
        box4_row(&zeros, &zeros, &zeros, &zeros, &mut out, 4);
        assert_eq!(out, [0; 4]);
        box4_row(&maxes, &maxes, &maxes, &maxes, &mut out, 4);
        assert_eq!(out, [255; 4]);
    }
}
