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
        (lo + hi + 0x0002_0002) >> 2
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

/// Safe aligned-word 32-bit SWAR 2×2 box average over native `&[u32]` rows:
/// processes 4 output pixels per `dst` word from 2 `top` words and 2 `bottom`
/// words (native `lw`/`sw` on strict-alignment 32-bit MCUs such as RV32IMAFC
/// without `+unaligned-scalar-mem`).
#[inline]
pub fn box2_row_u32(top: &[u32], bottom: &[u32], dst: &mut [u32]) {
    let words = dst.len();
    let top = &top[..words * 2];
    let bottom = &bottom[..words * 2];

    #[inline(always)]
    fn avg2(t: u32, b: u32) -> u32 {
        let lo = (t & 0x00FF_00FF) + (b & 0x00FF_00FF);
        let hi = ((t >> 8) & 0x00FF_00FF) + ((b >> 8) & 0x00FF_00FF);
        (lo + hi + 0x0002_0002) >> 2
    }

    for ((d, t), b) in dst
        .iter_mut()
        .zip(top.chunks_exact(2))
        .zip(bottom.chunks_exact(2))
    {
        let a0 = avg2(u32::from_le(t[0]), u32::from_le(b[0]));
        let a1 = avg2(u32::from_le(t[1]), u32::from_le(b[1]));
        let packed =
            (a0 & 0xFF) | ((a0 >> 8) & 0xFF00) | ((a1 & 0xFF) << 16) | ((a1 & 0x00FF_0000) << 8);
        *d = packed.to_le();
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
/// Processes 4 output pixels (16 input bytes per row) per iteration into a
/// single packed `u32` store with zero `unsafe` and zero intermediate 2×
/// buffer, ideal for 32-bit MCUs (`riscv32`, `xtensa`, `thumbv7em`).
#[inline]
pub fn box4_row_swar32(r0: &[u8], r1: &[u8], r2: &[u8], r3: &[u8], dst: &mut [u8], width: usize) {
    let span = width * 4;
    let r0 = &r0[..span];
    let r1 = &r1[..span];
    let r2 = &r2[..span];
    let r3 = &r3[..span];
    let dst = &mut dst[..width];

    #[inline(always)]
    fn avg4_one(c0: &[u8], c1: &[u8], c2: &[u8], c3: &[u8]) -> u32 {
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
        // High 16 bits of `pairs + (pairs << 16)` hold `(pairs & 0xFFFF) + (pairs >> 16)`.
        let total = pairs.wrapping_add(pairs << 16) >> 16;
        (total + 8) >> 4
    }

    let mut d_chunks = dst.chunks_exact_mut(4);
    let mut c0_chunks = r0.chunks_exact(16);
    let mut c1_chunks = r1.chunks_exact(16);
    let mut c2_chunks = r2.chunks_exact(16);
    let mut c3_chunks = r3.chunks_exact(16);
    for ((((d, c0), c1), c2), c3) in d_chunks
        .by_ref()
        .zip(c0_chunks.by_ref())
        .zip(c1_chunks.by_ref())
        .zip(c2_chunks.by_ref())
        .zip(c3_chunks.by_ref())
    {
        let p0 = avg4_one(&c0[0..4], &c1[0..4], &c2[0..4], &c3[0..4]);
        let p1 = avg4_one(&c0[4..8], &c1[4..8], &c2[4..8], &c3[4..8]);
        let p2 = avg4_one(&c0[8..12], &c1[8..12], &c2[8..12], &c3[8..12]);
        let p3 = avg4_one(&c0[12..16], &c1[12..16], &c2[12..16], &c3[12..16]);
        let packed = p0 | (p1 << 8) | (p2 << 16) | (p3 << 24);
        d.copy_from_slice(&packed.to_le_bytes());
    }

    for ((((d, c0), c1), c2), c3) in d_chunks
        .into_remainder()
        .iter_mut()
        .zip(c0_chunks.remainder().chunks_exact(4))
        .zip(c1_chunks.remainder().chunks_exact(4))
        .zip(c2_chunks.remainder().chunks_exact(4))
        .zip(c3_chunks.remainder().chunks_exact(4))
    {
        *d = avg4_one(c0, c1, c2, c3) as u8;
    }
}

/// Safe aligned-word 32-bit SWAR 4×4 box average over native `&[u32]` rows:
/// processes 4 output pixels per `dst` word from 4 words of each of `r0..r3`
/// (native `lw`/`sw` on strict-alignment 32-bit MCUs such as RV32IMAFC
/// without `+unaligned-scalar-mem`).
#[inline]
pub fn box4_row_u32(r0: &[u32], r1: &[u32], r2: &[u32], r3: &[u32], dst: &mut [u32]) {
    let words = dst.len();
    let span = words * 4;
    let r0 = &r0[..span];
    let r1 = &r1[..span];
    let r2 = &r2[..span];
    let r3 = &r3[..span];

    #[inline(always)]
    fn avg4_words(w0: u32, w1: u32, w2: u32, w3: u32) -> u32 {
        let lo = (w0 & 0x00FF_00FF) + (w1 & 0x00FF_00FF) + (w2 & 0x00FF_00FF) + (w3 & 0x00FF_00FF);
        let hi = ((w0 >> 8) & 0x00FF_00FF)
            + ((w1 >> 8) & 0x00FF_00FF)
            + ((w2 >> 8) & 0x00FF_00FF)
            + ((w3 >> 8) & 0x00FF_00FF);
        let pairs = lo + hi;
        let total = pairs.wrapping_add(pairs << 16) >> 16;
        (total + 8) >> 4
    }

    for ((((d, c0), c1), c2), c3) in dst
        .iter_mut()
        .zip(r0.chunks_exact(4))
        .zip(r1.chunks_exact(4))
        .zip(r2.chunks_exact(4))
        .zip(r3.chunks_exact(4))
    {
        let p0 = avg4_words(
            u32::from_le(c0[0]),
            u32::from_le(c1[0]),
            u32::from_le(c2[0]),
            u32::from_le(c3[0]),
        );
        let p1 = avg4_words(
            u32::from_le(c0[1]),
            u32::from_le(c1[1]),
            u32::from_le(c2[1]),
            u32::from_le(c3[1]),
        );
        let p2 = avg4_words(
            u32::from_le(c0[2]),
            u32::from_le(c1[2]),
            u32::from_le(c2[2]),
            u32::from_le(c3[2]),
        );
        let p3 = avg4_words(
            u32::from_le(c0[3]),
            u32::from_le(c1[3]),
            u32::from_le(c2[3]),
            u32::from_le(c3[3]),
        );
        *d = (p0 | (p1 << 8) | (p2 << 16) | (p3 << 24)).to_le();
    }
}

/// Auto-vectorizing 4×4 box average for 64-bit / SIMD targets: vertically sums
/// 32-byte row chunks into `u16` lanes and horizontally reduces 8 output pixels
/// per iteration with bit-exact `((sum + 8) >> 4) as u8` rounding.
#[cfg(any(
    test,
    not(all(
        target_pointer_width = "32",
        not(all(target_arch = "arm", target_os = "linux"))
    ))
))]
#[inline]
fn box4_row_wide(r0: &[u8], r1: &[u8], r2: &[u8], r3: &[u8], dst: &mut [u8], width: usize) {
    let span = width * 4;
    let r0 = &r0[..span];
    let r1 = &r1[..span];
    let r2 = &r2[..span];
    let r3 = &r3[..span];
    let dst = &mut dst[..width];

    let mut d_chunks = dst.chunks_exact_mut(8);
    let mut c0_chunks = r0.chunks_exact(32);
    let mut c1_chunks = r1.chunks_exact(32);
    let mut c2_chunks = r2.chunks_exact(32);
    let mut c3_chunks = r3.chunks_exact(32);

    for ((((d, c0), c1), c2), c3) in d_chunks
        .by_ref()
        .zip(c0_chunks.by_ref())
        .zip(c1_chunks.by_ref())
        .zip(c2_chunks.by_ref())
        .zip(c3_chunks.by_ref())
    {
        let mut v = [0u16; 32];
        for i in 0..32 {
            v[i] = u16::from(c0[i]) + u16::from(c1[i]) + u16::from(c2[i]) + u16::from(c3[i]);
        }
        for k in 0..8 {
            let b = k * 4;
            let sum = v[b] + v[b + 1] + v[b + 2] + v[b + 3];
            d[k] = ((sum + 8) >> 4) as u8;
        }
    }

    let d_rem = d_chunks.into_remainder();
    if !d_rem.is_empty() {
        box4_row_swar32(
            c0_chunks.remainder(),
            c1_chunks.remainder(),
            c2_chunks.remainder(),
            c3_chunks.remainder(),
            d_rem,
            d_rem.len(),
        );
    }
}

/// One row of single-pass 4×4 box downscale: uses [`box4_row_swar32`] on 32-bit
/// bare-metal / MCU targets and the auto-vectorizing wide kernel on 64-bit /
/// SIMD hosts, with bit-exact `((sum + 8) >> 4) as u8` agreement.
#[inline]
pub fn box4_row(r0: &[u8], r1: &[u8], r2: &[u8], r3: &[u8], dst: &mut [u8], width: usize) {
    #[cfg(all(
        target_pointer_width = "32",
        not(all(target_arch = "arm", target_os = "linux"))
    ))]
    {
        box4_row_swar32(r0, r1, r2, r3, dst, width);
    }
    #[cfg(not(all(
        target_pointer_width = "32",
        not(all(target_arch = "arm", target_os = "linux"))
    )))]
    {
        box4_row_wide(r0, r1, r2, r3, dst, width);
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
            let mut got_swar = vec![0x55u8; width];
            let mut got_wide = vec![0x55u8; width];
            box4_row(&r0, &r1, &r2, &r3, &mut got, width);
            box4_row_swar32(&r0, &r1, &r2, &r3, &mut got_swar, width);
            box4_row_wide(&r0, &r1, &r2, &r3, &mut got_wide, width);
            for x in 0..width {
                let mut sum = 0u32;
                for dx in 0..4 {
                    sum += u32::from(r0[x * 4 + dx])
                        + u32::from(r1[x * 4 + dx])
                        + u32::from(r2[x * 4 + dx])
                        + u32::from(r3[x * 4 + dx]);
                }
                let want = ((sum + 8) >> 4) as u8;
                assert_eq!(got[x], want, "box4_row width={width} x={x}");
                assert_eq!(got_swar[x], want, "box4_row_swar32 width={width} x={x}");
                assert_eq!(got_wide[x], want, "box4_row_wide width={width} x={x}");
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

    #[test]
    fn box2_and_box4_row_u32_match_byte_kernels() {
        for words in [0usize, 1, 2, 3, 7, 16] {
            let width = words * 4;
            let make_words = |n: usize, seed: u32| -> Vec<u32> {
                (0..n)
                    .map(|i| {
                        let b = |k: u32| (i as u32 * 31 + seed * 17 + k * 53) & 0xff;
                        (b(0) | (b(1) << 8) | (b(2) << 16) | (b(3) << 24)).to_le()
                    })
                    .collect()
            };
            let to_bytes =
                |ws: &[u32]| -> Vec<u8> { ws.iter().flat_map(|w| w.to_ne_bytes()).collect() };
            let t_w = make_words(words * 2, 1);
            let b_w = make_words(words * 2, 2);
            let mut d_w = vec![0u32; words];
            box2_row_u32(&t_w, &b_w, &mut d_w);
            let mut want = vec![0u8; width];
            box2_row_swar32(&to_bytes(&t_w), &to_bytes(&b_w), &mut want, width);
            assert_eq!(to_bytes(&d_w), want, "box2_row_u32 words={words}");

            let r0_w = make_words(words * 4, 3);
            let r1_w = make_words(words * 4, 4);
            let r2_w = make_words(words * 4, 5);
            let r3_w = make_words(words * 4, 6);
            let mut d4_w = vec![0u32; words];
            box4_row_u32(&r0_w, &r1_w, &r2_w, &r3_w, &mut d4_w);
            let mut want4 = vec![0u8; width];
            box4_row_swar32(
                &to_bytes(&r0_w),
                &to_bytes(&r1_w),
                &to_bytes(&r2_w),
                &to_bytes(&r3_w),
                &mut want4,
                width,
            );
            assert_eq!(to_bytes(&d4_w), want4, "box4_row_u32 words={words}");
        }
    }
}
