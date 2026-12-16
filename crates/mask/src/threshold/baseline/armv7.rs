#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! 32-bit ARM NEON kernels for the radius-3 adaptive mean: the column-sum
//! updates of the radius-3 box, the interior threshold bytes of a radius-3
//! row and the packing of those bytes into words. The scalar references are
//! `packed_luma_rows.rs` (sums) and `radius3_radius5_row_runs.rs` (threshold
//! and pack); the aarch64 NEON kernels compute the same values per pixel.
//!
//! Each kernel is one inline asm block (`.fpu neon`) holding its whole row
//! loop, with the NEON registers it uses declared as clobbers. Stride 1 is
//! native or NV12 luma and stride 2 is YUYV luma (`vld2.8` keeps the even
//! bytes). A kernel returns `0` or `false` without NEON, and the scalar loop
//! runs.

use core::arch::asm;
use eidos_frame::armv7::available;

/// `column_sums[x] += data[x * stride]` (wrapping) over the first multiple of
/// 16 columns, for stride 1 or 2. Returns the number of columns it updated;
/// the caller's scalar loop does the rest.
pub(crate) fn add_u8_to_u16_row(data: &[u8], stride: usize, column_sums: &mut [u16]) -> usize {
    if !matches!(stride, 1 | 2) || !available() {
        return 0;
    }
    let n = column_sums.len().min(data.len() / stride) & !15;
    if n == 0 {
        return 0;
    }
    unsafe {
        if stride == 1 {
            add_u8_loop_s1(data.as_ptr(), column_sums.as_mut_ptr(), n);
        } else {
            add_u8_loop_s2(data.as_ptr(), column_sums.as_mut_ptr(), n);
        }
    }
    n
}

/// `column_sums[x] += add[x * stride] - sub[x * stride]` (wrapping, as the
/// scalar loop on in-range sums) over the first multiple of 16 columns.
pub(crate) fn add_sub_u8_rows_to_u16_row(
    add: &[u8],
    sub: &[u8],
    stride: usize,
    column_sums: &mut [u16],
) -> usize {
    if !matches!(stride, 1 | 2) || !available() {
        return 0;
    }
    let n = column_sums
        .len()
        .min(add.len() / stride)
        .min(sub.len() / stride)
        & !15;
    if n == 0 {
        return 0;
    }
    unsafe {
        if stride == 1 {
            add_sub_u8_loop_s1(add.as_ptr(), sub.as_ptr(), column_sums.as_mut_ptr(), n);
        } else {
            add_sub_u8_loop_s2(add.as_ptr(), sub.as_ptr(), column_sums.as_mut_ptr(), n);
        }
    }
    n
}

/// `column_sums[x] -= data[x * stride]` (wrapping) over the first multiple of
/// 16 columns.
pub(crate) fn subtract_u8_from_u16_row(
    data: &[u8],
    stride: usize,
    column_sums: &mut [u16],
) -> usize {
    if !matches!(stride, 1 | 2) || !available() {
        return 0;
    }
    let n = column_sums.len().min(data.len() / stride) & !15;
    if n == 0 {
        return 0;
    }
    unsafe {
        if stride == 1 {
            subtract_u8_loop_s1(data.as_ptr(), column_sums.as_mut_ptr(), n);
        } else {
            subtract_u8_loop_s2(data.as_ptr(), column_sums.as_mut_ptr(), n);
        }
    }
    n
}

/// Interior threshold bytes of a radius-3 row: for each `k < out.len()`,
/// `out[k] = (window < threshold) ^ invert` with `window = sum of
/// window_sums[k..k + 7] + half` and `threshold = (src[k * stride] * count)
/// .saturating_add(raise).saturating_sub(lower)`, all in `u16`. `src` holds
/// at least `out.len()` pixels at `stride` (1 or 2) and `window_sums` at least
/// `out.len() + 6` entries. The kernel covers the first multiple of 8 pixels
/// and returns how many; the caller's scalar loop does the rest. Returns 0
/// without NEON, and then `out` is untouched.
#[allow(clippy::too_many_arguments)]
pub(crate) fn radius3_interior_bytes(
    src: &[u8],
    stride: usize,
    window_sums: &[u16],
    count: u16,
    half: u16,
    raise: u16,
    lower: u16,
    invert: u8,
    out: &mut [u8],
) -> usize {
    let n = out.len() & !7;
    if n == 0 || !matches!(stride, 1 | 2) || !available() {
        return 0;
    }
    // The stride-2 load reads 16 bytes per 8 pixels, one past the last
    // pixel's byte: the YUYV chroma byte after it.
    assert!(src.len() >= n * stride && window_sums.len() >= n + 6);
    let params: [u16; 8] = [count, half, raise, lower, u16::from(invert & 1), 0, 0, 0];
    unsafe {
        if stride == 1 {
            radius3_interior_loop_s1(
                src.as_ptr(),
                window_sums.as_ptr(),
                out.as_mut_ptr(),
                n,
                params.as_ptr(),
            );
        } else {
            radius3_interior_loop_s2(
                src.as_ptr(),
                window_sums.as_ptr(),
                out.as_mut_ptr(),
                n,
                params.as_ptr(),
            );
        }
    }
    n
}

/// Packs `bytes` into `words`, 64 bytes per word: bit `i` of word `k` is the
/// low bit of byte `64 * k + i`, the layout of the scalar `pack_bytes_to_bits`
/// on each 64-byte group. `bytes` holds `words.len() * 64` bytes. Each byte's
/// low bit is shifted to its bit position within its byte lane and three
/// pairwise-add levels fold eight lanes into one byte. Returns false without
/// NEON, and then `words` is untouched.
pub(crate) fn pack_bytes_to_words(bytes: &[u8], words: &mut [u64]) -> bool {
    let groups = words.len();
    if groups == 0 || !available() {
        return groups == 0;
    }
    assert!(bytes.len() >= groups * 64);
    unsafe { pack_bits_loop(bytes.as_ptr(), words.as_mut_ptr().cast::<u8>(), groups) };
    true
}

#[inline(never)]
unsafe fn add_u8_loop_s1(src: *const u8, sums: *mut u16, n: usize) {
    asm!(
        ".fpu neon",
        "2:",
        "vld1.8 {{d0, d1}}, [{src}]!",
        "vld1.16 {{d4, d5, d6, d7}}, [{sums}]",
        "vaddw.u8 q2, q2, d0",
        "vaddw.u8 q3, q3, d1",
        "vst1.16 {{d4, d5, d6, d7}}, [{sums}]!",
        "subs {n}, {n}, #16",
        "bne 2b",
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        sums = inout(reg) sums => _,
        out("d0") _, out("d1") _, out("d4") _, out("d5") _, out("d6") _, out("d7") _,
        options(nostack),
    );
}

#[inline(never)]
unsafe fn add_u8_loop_s2(src: *const u8, sums: *mut u16, n: usize) {
    asm!(
        ".fpu neon",
        "2:",
        "vld2.8 {{d0, d1, d2, d3}}, [{src}]!",
        "vld1.16 {{d4, d5, d6, d7}}, [{sums}]",
        "vaddw.u8 q2, q2, d0",
        "vaddw.u8 q3, q3, d1",
        "vst1.16 {{d4, d5, d6, d7}}, [{sums}]!",
        "subs {n}, {n}, #16",
        "bne 2b",
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        sums = inout(reg) sums => _,
        out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d4") _, out("d5") _, out("d6") _, out("d7") _,
        options(nostack),
    );
}

#[inline(never)]
unsafe fn add_sub_u8_loop_s1(add: *const u8, sub: *const u8, sums: *mut u16, n: usize) {
    asm!(
        ".fpu neon",
        "2:",
        "vld1.8 {{d0, d1}}, [{add}]!",
        "vld1.8 {{d2, d3}}, [{sub}]!",
        "vld1.16 {{d4, d5, d6, d7}}, [{sums}]",
        "vsubl.u8 q8, d0, d2",
        "vsubl.u8 q9, d1, d3",
        "vadd.i16 q2, q2, q8",
        "vadd.i16 q3, q3, q9",
        "vst1.16 {{d4, d5, d6, d7}}, [{sums}]!",
        "subs {n}, {n}, #16",
        "bne 2b",
        n = inout(reg) n => _,
        add = inout(reg) add => _,
        sub = inout(reg) sub => _,
        sums = inout(reg) sums => _,
        out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d4") _, out("d5") _, out("d6") _, out("d7") _, out("d16") _, out("d17") _, out("d18") _, out("d19") _,
        options(nostack),
    );
}

#[inline(never)]
unsafe fn add_sub_u8_loop_s2(add: *const u8, sub: *const u8, sums: *mut u16, n: usize) {
    asm!(
        ".fpu neon",
        "2:",
        "vld2.8 {{d0, d1, d2, d3}}, [{add}]!",
        "vld2.8 {{d16, d17, d18, d19}}, [{sub}]!",
        "vld1.16 {{d4, d5, d6, d7}}, [{sums}]",
        "vsubl.u8 q10, d0, d16",
        "vsubl.u8 q11, d1, d17",
        "vadd.i16 q2, q2, q10",
        "vadd.i16 q3, q3, q11",
        "vst1.16 {{d4, d5, d6, d7}}, [{sums}]!",
        "subs {n}, {n}, #16",
        "bne 2b",
        n = inout(reg) n => _,
        add = inout(reg) add => _,
        sub = inout(reg) sub => _,
        sums = inout(reg) sums => _,
        out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d4") _, out("d5") _, out("d6") _, out("d7") _,
        out("d16") _, out("d17") _, out("d18") _, out("d19") _, out("d20") _, out("d21") _, out("d22") _, out("d23") _,
        options(nostack),
    );
}

#[inline(never)]
unsafe fn subtract_u8_loop_s1(src: *const u8, sums: *mut u16, n: usize) {
    asm!(
        ".fpu neon",
        "2:",
        "vld1.8 {{d0, d1}}, [{src}]!",
        "vld1.16 {{d4, d5, d6, d7}}, [{sums}]",
        "vsubw.u8 q2, q2, d0",
        "vsubw.u8 q3, q3, d1",
        "vst1.16 {{d4, d5, d6, d7}}, [{sums}]!",
        "subs {n}, {n}, #16",
        "bne 2b",
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        sums = inout(reg) sums => _,
        out("d0") _, out("d1") _, out("d4") _, out("d5") _, out("d6") _, out("d7") _,
        options(nostack),
    );
}

#[inline(never)]
unsafe fn subtract_u8_loop_s2(src: *const u8, sums: *mut u16, n: usize) {
    asm!(
        ".fpu neon",
        "2:",
        "vld2.8 {{d0, d1, d2, d3}}, [{src}]!",
        "vld1.16 {{d4, d5, d6, d7}}, [{sums}]",
        "vsubw.u8 q2, q2, d0",
        "vsubw.u8 q3, q3, d1",
        "vst1.16 {{d4, d5, d6, d7}}, [{sums}]!",
        "subs {n}, {n}, #16",
        "bne 2b",
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        sums = inout(reg) sums => _,
        out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d4") _, out("d5") _, out("d6") _, out("d7") _,
        options(nostack),
    );
}

/// The radius-3 interior bytes of a steady-state row with its column-sum
/// update fused in, 8 pixels per step (stride 1). `sums` starts at the
/// column 3 left of pixel 0, whose first 8 entries are already updated;
/// entries `8..` get `+= new[k] - old[k]` (wrapping) as the steps reach
/// them (`new` and `old` start at the column of entry 8). The window
/// registers come from the updated columns kept in registers: `R_a`
/// (columns `-3..5` of the step) and `R_b` (`5..13`), pair sums
/// `P = R + (R shifted one lane)` and `vext` shifts, instead of seven loads.
/// `params` is `[count, half, raise, invert, 0, 0, 0, 0]`; the threshold
/// `src * count + raise` has no lower clamp (callers keep `raise >= 0`).
/// Returns the pixels done, the leading multiple of 8 of `out.len()`;
/// columns past entry `done + 8` are not updated.
#[allow(clippy::too_many_arguments)]
pub(crate) fn radius3_fused_interior_bytes(
    src: &[u8],
    new: &[u8],
    old: &[u8],
    sums: &mut [u16],
    count: u16,
    half: u16,
    raise: u16,
    invert: u8,
    out: &mut [u8],
) -> usize {
    let n = out.len() & !7;
    if n == 0 || !available() {
        return 0;
    }
    assert!(src.len() >= n && new.len() >= n && old.len() >= n && sums.len() >= n + 8);
    let params = [count, half, raise, u16::from(invert), 0, 0, 0, 0];
    // SAFETY: NEON is present; the step at pixel `k` reads `src[k..k + 8]`,
    // `new`/`old[k..k + 8]` and reads and writes `sums[k + 8..k + 16]`, all
    // inside the lengths checked above (`k + 8 <= n`).
    unsafe {
        radius3_fused_interior_loop(
            src.as_ptr(),
            new.as_ptr(),
            old.as_ptr(),
            sums.as_mut_ptr(),
            out.as_mut_ptr(),
            n,
            params.as_ptr(),
        )
    };
    n
}

#[inline(never)]
unsafe fn radius3_fused_interior_loop(
    src: *const u8,
    new: *const u8,
    old: *const u8,
    sums: *mut u16,
    out: *mut u8,
    n: usize,
    params: *const u16,
) {
    asm!(
        ".fpu neon",
        "vld1.16 {{d24, d25}}, [{params}]",
        "vdup.16 q13, d24[1]",
        "vdup.16 q14, d24[2]",
        "vdup.8 d30, d24[6]",
        "vdup.16 q12, d24[0]",
        "vld1.16 {{d4, d5}}, [{sums}]!",
        "2:",
        "vld1.8 {{d0}}, [{new}]!",
        "vld1.8 {{d1}}, [{old}]!",
        "vld1.16 {{d6, d7}}, [{sums}]",
        "vsubl.u8 q1, d0, d1",
        "vadd.i16 q3, q3, q1",
        "vst1.16 {{d6, d7}}, [{sums}]!",
        "vext.16 q11, q2, q3, #1",
        "vadd.i16 q8, q2, q11",
        "vext.16 q11, q3, q3, #1",
        "vadd.i16 q9, q3, q11",
        "vext.16 q10, q8, q9, #2",
        "vadd.i16 q10, q10, q8",
        "vext.16 q11, q8, q9, #4",
        "vadd.i16 q10, q10, q11",
        "vext.16 q11, q2, q3, #6",
        "vadd.i16 q10, q10, q11",
        "vadd.i16 q10, q10, q13",
        "vld1.8 {{d0}}, [{src}]!",
        "vmovl.u8 q1, d0",
        "vmul.i16 q1, q1, q12",
        "vqadd.u16 q1, q1, q14",
        "vcgt.u16 q10, q1, q10",
        "vmovn.i16 d20, q10",
        "vshr.u8 d20, d20, #7",
        "veor d20, d20, d30",
        "vst1.8 {{d20}}, [{out}]!",
        "vmov q2, q3",
        "subs {n}, {n}, #8",
        "bne 2b",
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        new = inout(reg) new => _,
        old = inout(reg) old => _,
        sums = inout(reg) sums => _,
        out = inout(reg) out => _,
        params = in(reg) params,
        out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d4") _, out("d5") _, out("d6") _, out("d7") _,
        out("d16") _, out("d17") _, out("d18") _, out("d19") _, out("d20") _, out("d21") _, out("d22") _, out("d23") _,
        out("d24") _, out("d25") _, out("d26") _, out("d27") _, out("d28") _, out("d29") _, out("d30") _,
        options(nostack),
    );
}

/// The radius-3 interior loop, 8 pixels per step. `params` is `[count,
/// half, raise, lower, invert, 0, 0, 0]`. The seven column sums of a window
/// are seven unaligned loads one column apart (post-increment by 2 bytes),
/// so a step reads `sums[k..k + 14]`, inside the `n + 6` entries.
macro_rules! radius3_interior_loop {
    ($name:ident, $load:literal) => {
        #[inline(never)]
        unsafe fn $name(src: *const u8, sums: *const u16, out: *mut u8, n: usize, params: *const u16) {
            asm!(
                ".fpu neon",
                "vld1.16 {{d24, d25}}, [{params}]",
                "vdup.16 q13, d24[1]",
                "vdup.16 q14, d24[2]",
                "vdup.16 q15, d24[3]",
                "vdup.8 d23, d25[0]",
                "vdup.16 q12, d24[0]",
                "vmov.i8 d22, #1",
                "2:",
                $load,
                "vmovl.u8 q1, d0",
                "vmul.i16 q1, q1, q12",
                "vqadd.u16 q1, q1, q14",
                "vqsub.u16 q1, q1, q15",
                "mov {t}, {sums}",
                "vld1.16 {{d4, d5}}, [{t}], {two}",
                "vld1.16 {{d6, d7}}, [{t}], {two}",
                "vld1.16 {{d16, d17}}, [{t}], {two}",
                "vld1.16 {{d18, d19}}, [{t}], {two}",
                "vadd.i16 q2, q2, q3",
                "vld1.16 {{d6, d7}}, [{t}], {two}",
                "vadd.i16 q8, q8, q9",
                "vld1.16 {{d18, d19}}, [{t}], {two}",
                "vadd.i16 q2, q2, q3",
                "vld1.16 {{d6, d7}}, [{t}]",
                "vadd.i16 q8, q8, q9",
                "vadd.i16 q2, q2, q3",
                "vadd.i16 q8, q8, q13",
                "vadd.i16 q2, q2, q8",
                "vcgt.u16 q2, q1, q2",
                "vmovn.i16 d4, q2",
                "vand d4, d4, d22",
                "veor d4, d4, d23",
                "vst1.8 {{d4}}, [{out}]!",
                "add {sums}, {sums}, #16",
                "subs {n}, {n}, #8",
                "bne 2b",
                n = inout(reg) n => _,
                src = inout(reg) src => _,
                sums = inout(reg) sums => _,
                out = inout(reg) out => _,
                t = out(reg) _,
                two = in(reg) 2usize,
                params = in(reg) params,
                out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d4") _, out("d5") _, out("d6") _, out("d7") _,
                out("d16") _, out("d17") _, out("d18") _, out("d19") _, out("d22") _, out("d23") _, out("d24") _, out("d25") _,
                out("d26") _, out("d27") _, out("d28") _, out("d29") _, out("d30") _, out("d31") _,
                options(nostack),
            );
        }
    };
}

radius3_interior_loop!(radius3_interior_loop_s1, "vld1.8 {{d0}}, [{src}]!");
radius3_interior_loop!(radius3_interior_loop_s2, "vld2.8 {{d0, d1}}, [{src}]!");

#[inline(never)]
unsafe fn pack_bits_loop(src: *const u8, dst: *mut u8, groups: usize) {
    const SHIFTS: [u8; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
    asm!(
        ".fpu neon",
        "vld1.8 {{d30}}, [{shifts}]",
        "vmov d31, d30",
        "vmov.i8 q14, #1",
        "2:",
        "vld1.8 {{d0, d1, d2, d3}}, [{src}]!",
        "vld1.8 {{d4, d5, d6, d7}}, [{src}]!",
        "vand q0, q0, q14",
        "vand q1, q1, q14",
        "vand q2, q2, q14",
        "vand q3, q3, q14",
        "vshl.u8 q0, q0, q15",
        "vshl.u8 q1, q1, q15",
        "vshl.u8 q2, q2, q15",
        "vshl.u8 q3, q3, q15",
        "vpadd.i8 d0, d0, d1",
        "vpadd.i8 d1, d2, d3",
        "vpadd.i8 d2, d4, d5",
        "vpadd.i8 d3, d6, d7",
        "vpadd.i8 d0, d0, d1",
        "vpadd.i8 d1, d2, d3",
        "vpadd.i8 d0, d0, d1",
        "vst1.8 {{d0}}, [{dst}]!",
        "subs {n}, {n}, #1",
        "bne 2b",
        n = inout(reg) groups => _,
        src = inout(reg) src => _,
        dst = inout(reg) dst => _,
        shifts = in(reg) SHIFTS.as_ptr(),
        out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d4") _, out("d5") _, out("d6") _, out("d7") _, out("d28") _, out("d29") _, out("d30") _, out("d31") _,
        options(nostack),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One pixel, short tails, and sizes that are not multiples of 8 or 16.
    const LENGTHS: [usize; 17] = [
        1, 2, 3, 6, 7, 8, 9, 15, 16, 17, 24, 31, 33, 100, 257, 1000, 1280,
    ];

    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }

        fn below(&mut self, n: u64) -> u64 {
            self.next() % n
        }

        fn bytes(&mut self, n: usize) -> Vec<u8> {
            (0..n).map(|_| self.next() as u8).collect()
        }
    }

    /// The lane says whether NEON is on (`ARM_EXPECT_NEON`, set by the qemu
    /// lanes), so the kernel tests below cannot pass by skipping.
    #[test]
    fn lane_neon_state_is_the_expected_one() {
        extern crate std;
        let Ok(expect) = std::env::var("ARM_EXPECT_NEON") else {
            return;
        };
        assert_eq!(available(), expect == "1");
    }

    /// Runs `kernel` on a copy of `base`, finishes the columns it left with
    /// `scalar`, and checks the whole row against `scalar` alone.
    fn check_sums(
        base: &[u16],
        n: usize,
        kernel: impl Fn(&mut [u16]) -> usize,
        scalar: impl Fn(usize, u16) -> u16,
        what: &str,
    ) {
        let mut got = base.to_vec();
        let done = kernel(&mut got);
        assert_eq!(done, if available() { n & !15 } else { 0 }, "{what} n={n}");
        for x in done..n {
            got[x] = scalar(x, got[x]);
        }
        let want: Vec<u16> = base
            .iter()
            .enumerate()
            .map(|(x, &s)| scalar(x, s))
            .collect();
        assert_eq!(got, want, "{what} n={n}");
    }

    #[test]
    fn column_sum_updates_match_scalar() {
        crate::accel::conform(
            "eidos.mask.threshold_adaptive_mean",
            daedalus_accel::Backend::Neon32,
            || {
                let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
                for stride in [1usize, 2] {
                    for &n in &LENGTHS {
                        for _ in 0..4 {
                            let add = rng.bytes(n * stride + 3);
                            let sub = rng.bytes(n * stride + 3);
                            let base: Vec<u16> = (0..n).map(|_| rng.next() as u16).collect();
                            check_sums(
                                &base,
                                n,
                                |s| add_u8_to_u16_row(&add, stride, s),
                                |x, s| s.wrapping_add(u16::from(add[x * stride])),
                                "add",
                            );
                            check_sums(
                                &base,
                                n,
                                |s| add_sub_u8_rows_to_u16_row(&add, &sub, stride, s),
                                |x, s| {
                                    s.wrapping_add(u16::from(add[x * stride]))
                                        .wrapping_sub(u16::from(sub[x * stride]))
                                },
                                "add_sub",
                            );
                            check_sums(
                                &base,
                                n,
                                |s| subtract_u8_from_u16_row(&sub, stride, s),
                                |x, s| s.wrapping_sub(u16::from(sub[x * stride])),
                                "subtract",
                            );
                        }
                    }
                }
            },
        );
    }

    #[test]
    fn column_sum_updates_leave_other_strides_to_scalar() {
        let data = [7u8; 64];
        let mut sums = [1u16; 20];
        assert_eq!(add_u8_to_u16_row(&data, 3, &mut sums), 0);
        assert_eq!(subtract_u8_from_u16_row(&data, 3, &mut sums), 0);
        assert_eq!(add_sub_u8_rows_to_u16_row(&data, &data, 3, &mut sums), 0);
        assert_eq!(sums, [1u16; 20]);
    }

    #[test]
    fn interior_bytes_match_scalar_window_rule() {
        crate::accel::conform(
            "eidos.mask.threshold_adaptive_mean",
            daedalus_accel::Backend::Neon32,
            || {
                let mut rng = Rng(0x2545_f491_4f6c_dd1d);
                for stride in [1usize, 2] {
                    for &n in &LENGTHS {
                        for _ in 0..8 {
                            // A radius-3 window is seven columns over `vertical` rows,
                            // so `count` is 7..=49 and each column sum at most 255 * 7.
                            let vertical = 1 + rng.below(7);
                            let count = (7 * vertical) as u16;
                            let half = count / 2;
                            let src = rng.bytes(n * stride);
                            let sums: Vec<u16> = (0..n + 6)
                                .map(|_| rng.below(vertical * 255 + 1) as u16)
                                .collect();
                            let shift = (rng.below(40) as i32 - 20) * i32::from(count);
                            let (raise, lower) = if shift >= 0 {
                                (shift as u16, 0)
                            } else {
                                (0, (-shift) as u16)
                            };
                            for invert in [0u8, 1] {
                                let want: Vec<u8> = (0..n)
                                    .map(|k| {
                                        let window = sums[k..k + 7].iter().sum::<u16>() + half;
                                        let threshold = (u16::from(src[k * stride]) * count)
                                            .saturating_add(raise)
                                            .saturating_sub(lower);
                                        u8::from(window < threshold) ^ invert
                                    })
                                    .collect();
                                let mut got = vec![0xAAu8; n];
                                let done = radius3_interior_bytes(
                                    &src, stride, &sums, count, half, raise, lower, invert,
                                    &mut got,
                                );
                                assert_eq!(done, if available() { n & !7 } else { 0 });
                                assert_eq!(&got[..done], &want[..done], "n={n} stride={stride}");
                                assert!(
                                    got[done..].iter().all(|&b| b == 0xAA),
                                    "wrote past {done}"
                                );
                            }
                        }
                    }
                }
            },
        );
    }

    #[test]
    fn pack_matches_scalar_bit_layout() {
        crate::accel::conform(
            "eidos.mask.threshold_adaptive_mean",
            daedalus_accel::Backend::Neon32,
            || {
                let mut rng = Rng(0x1234_5678_9abc_def1);
                for groups in 0..5usize {
                    for _ in 0..16 {
                        // 0/1 bytes as the threshold writes them, and arbitrary bytes
                        // (only the low bit counts).
                        for arbitrary in [false, true] {
                            let bytes: Vec<u8> = (0..groups * 64)
                                .map(|_| {
                                    let b = rng.next() as u8;
                                    if arbitrary { b } else { b & 1 }
                                })
                                .collect();
                            let want: Vec<u64> = bytes
                                .chunks_exact(64)
                                .map(|g| {
                                    g.iter()
                                        .enumerate()
                                        .fold(0u64, |w, (i, &b)| w | (u64::from(b & 1) << i))
                                })
                                .collect();
                            let mut got = vec![0x5555_5555_5555_5555u64; groups];
                            let packed = pack_bytes_to_words(&bytes, &mut got);
                            assert_eq!(packed, available() || groups == 0);
                            if packed {
                                assert_eq!(got, want, "groups={groups}");
                            }
                        }
                    }
                }
            },
        );
    }
}
