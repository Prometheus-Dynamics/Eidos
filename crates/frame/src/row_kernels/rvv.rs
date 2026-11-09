#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! RVV 1.0 leaves of the shared row-pair plans: the Speckle 3x3 interior and
//! the Median 5x5 sorted-column schedule.
//!
//! The Speckle leaf is one inline asm block inside `.option arch, +v`,
//! strip-mined with `vsetvli` at e8/m1 over the interior the plan's contract
//! fixes for [`U8_LANES`]-byte vectors, so the output does not depend on
//! VLEN. The Median leaf runs the shared schedule
//! ([`super::median5_backend::row_pair`]) on [`RvvBlock`], 16 bytes in
//! memory whose `min` and `max` are each one asm block at `vl = 16` (VLEN
//! 128 holds them in one register): the toolchain has no vector register
//! operands, so a value cannot stay in a register between blocks. Written,
//! untested on board.

use core::arch::asm;
use core::mem::MaybeUninit;

/// The vector width of the plan's contract: the interior ends where
/// complete 16-byte vectors from `x = 1` end ([`super::speckle`]), as for
/// the NEON and portable leaves. The kernel strips at any `vl`.
pub const U8_LANES: usize = 16;

/// [`super::Speckle3x3RowPairInteriorKernel`] on RVV: for every `x` in the
/// interior, the 3x3 median of rows `0..3` (row 1's output) and `1..4`
/// (row 2's), kept where it differs from the centre by at least `threshold`.
///
/// # Safety
///
/// The caller must have found V ([`crate::rvv::available`]); slice lengths
/// are clipped here.
#[inline(never)]
pub unsafe fn speckle_3x3_row_pair_interior(
    rows: [&[u8]; 4],
    width: usize,
    threshold: u8,
    dst0: &mut [u8],
    dst1: &mut [u8],
) -> usize {
    let width = super::speckle::clipped_width(rows, width, dst0.len(), dst1.len());
    let end = super::speckle::vector_interior_end(width, U8_LANES);
    if end <= 1 {
        return end;
    }
    // Interior `x` in `1..end`: reads `x - 1 ..= x + 1 < width`, writes
    // `x < end <= width - 1`.
    let [r0, r1, r2, r3] = rows.map(<[u8]>::as_ptr);
    speckle_loop(
        [r0, r1, r2, r3],
        dst0.as_mut_ptr().add(1),
        dst1.as_mut_ptr().add(1),
        end - 1,
        threshold,
    );
    end
}

/// Rows are passed at `x - 1`. Each row's three taps sort into low, middle
/// and high (`sort3`); a pair's median is the median of the rows' highest
/// low, middle middle and lowest high, and replaces the centre where they
/// differ by `threshold` or more.
#[inline(never)]
unsafe fn speckle_loop(
    [r0, r1, r2, r3]: [*const u8; 4],
    d0: *mut u8,
    d1: *mut u8,
    n: usize,
    threshold: u8,
) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m1, ta, ma",
        // Row 0: L0 v4, M0 v5, H0 v6.
        "vle8.v v1, ({r0})",
        "addi {t}, {r0}, 1",
        "vle8.v v2, ({t})",
        "addi {t}, {r0}, 2",
        "vle8.v v3, ({t})",
        "vminu.vv v7, v1, v2",
        "vmaxu.vv v8, v1, v2",
        "vminu.vv v4, v7, v3",
        "vminu.vv v9, v8, v3",
        "vmaxu.vv v5, v7, v9",
        "vmaxu.vv v6, v8, v3",
        // Row 1 (centre v10): L1 v11, M1 v12, H1 v13.
        "vle8.v v1, ({r1})",
        "addi {t}, {r1}, 1",
        "vle8.v v10, ({t})",
        "addi {t}, {r1}, 2",
        "vle8.v v3, ({t})",
        "vminu.vv v7, v1, v10",
        "vmaxu.vv v8, v1, v10",
        "vminu.vv v11, v7, v3",
        "vminu.vv v9, v8, v3",
        "vmaxu.vv v12, v7, v9",
        "vmaxu.vv v13, v8, v3",
        // Row 2 (centre v14): L2 v15, M2 v16, H2 v17.
        "vle8.v v1, ({r2})",
        "addi {t}, {r2}, 1",
        "vle8.v v14, ({t})",
        "addi {t}, {r2}, 2",
        "vle8.v v3, ({t})",
        "vminu.vv v7, v1, v14",
        "vmaxu.vv v8, v1, v14",
        "vminu.vv v15, v7, v3",
        "vminu.vv v9, v8, v3",
        "vmaxu.vv v16, v7, v9",
        "vmaxu.vv v17, v8, v3",
        // Row 3: L3 v18, M3 v19, H3 v20.
        "vle8.v v1, ({r3})",
        "addi {t}, {r3}, 1",
        "vle8.v v2, ({t})",
        "addi {t}, {r3}, 2",
        "vle8.v v3, ({t})",
        "vminu.vv v7, v1, v2",
        "vmaxu.vv v8, v1, v2",
        "vminu.vv v18, v7, v3",
        "vminu.vv v9, v8, v3",
        "vmaxu.vv v19, v7, v9",
        "vmaxu.vv v20, v8, v3",
        // Output row 0 from rows 0, 1, 2.
        "vmaxu.vv v21, v4, v11",
        "vmaxu.vv v21, v21, v15",
        "vminu.vv v25, v5, v12",
        "vmaxu.vv v26, v5, v12",
        "vminu.vv v26, v26, v16",
        "vmaxu.vv v22, v25, v26",
        "vminu.vv v23, v6, v13",
        "vminu.vv v23, v23, v17",
        "vminu.vv v25, v21, v22",
        "vmaxu.vv v26, v21, v22",
        "vminu.vv v26, v26, v23",
        "vmaxu.vv v24, v25, v26",
        "vmaxu.vv v25, v10, v24",
        "vminu.vv v26, v10, v24",
        "vsub.vv v25, v25, v26",
        "vmsgeu.vx v0, v25, {th}",
        "vmerge.vvm v27, v10, v24, v0",
        "vse8.v v27, ({d0})",
        // Output row 1 from rows 1, 2, 3.
        "vmaxu.vv v21, v11, v15",
        "vmaxu.vv v21, v21, v18",
        "vminu.vv v25, v12, v16",
        "vmaxu.vv v26, v12, v16",
        "vminu.vv v26, v26, v19",
        "vmaxu.vv v22, v25, v26",
        "vminu.vv v23, v13, v17",
        "vminu.vv v23, v23, v20",
        "vminu.vv v25, v21, v22",
        "vmaxu.vv v26, v21, v22",
        "vminu.vv v26, v26, v23",
        "vmaxu.vv v24, v25, v26",
        "vmaxu.vv v25, v14, v24",
        "vminu.vv v26, v14, v24",
        "vsub.vv v25, v25, v26",
        "vmsgeu.vx v0, v25, {th}",
        "vmerge.vvm v27, v14, v24, v0",
        "vse8.v v27, ({d1})",
        "add {r0}, {r0}, {vl}",
        "add {r1}, {r1}, {vl}",
        "add {r2}, {r2}, {vl}",
        "add {r3}, {r3}, {vl}",
        "add {d0}, {d0}, {vl}",
        "add {d1}, {d1}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        r0 = inout(reg) r0 => _,
        r1 = inout(reg) r1 => _,
        r2 = inout(reg) r2 => _,
        r3 = inout(reg) r3 => _,
        d0 = inout(reg) d0 => _,
        d1 = inout(reg) d1 => _,
        th = in(reg) usize::from(threshold),
        options(nostack),
    );
}

/// Sixteen bytes for the Median 5x5 schedule.
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub struct RvvBlock([u8; U8_LANES]);

/// `vminu` / `vmaxu` of two blocks at `vl = 16`. Inlined into the schedule,
/// so the block names the vector registers it uses as clobbers.
macro_rules! block_op {
    ($op:literal, $a:expr, $b:expr) => {{
        let (a, b): (RvvBlock, RvvBlock) = ($a, $b);
        let mut out = MaybeUninit::<RvvBlock>::uninit();
        // SAFETY: the schedule runs only in the leaf, which the plan selects
        // where V is present; each pointer covers one whole block.
        unsafe {
            asm!(
                ".option push",
                ".option arch, +v",
                "vsetvli zero, {n}, e8, m1, ta, ma",
                "vle8.v v8, ({a})",
                "vle8.v v9, ({b})",
                concat!($op, " v8, v8, v9"),
                "vse8.v v8, ({o})",
                ".option pop",
                n = in(reg) U8_LANES,
                a = in(reg) &a as *const RvvBlock,
                b = in(reg) &b as *const RvvBlock,
                o = in(reg) out.as_mut_ptr(),
                out("v8") _,
                out("v9") _,
                options(nostack),
            );
            out.assume_init()
        }
    }};
}

impl super::median5_backend::Median5Lanes for RvvBlock {
    const LANES: usize = U8_LANES;

    #[inline(always)]
    unsafe fn load(ptr: *const u8) -> Self {
        Self(unsafe { ptr.cast::<[u8; U8_LANES]>().read_unaligned() })
    }

    #[inline(always)]
    unsafe fn store(ptr: *mut u8, value: Self) {
        unsafe { ptr.cast::<[u8; U8_LANES]>().write_unaligned(value.0) };
    }

    #[inline(always)]
    fn min(self, other: Self) -> Self {
        block_op!("vminu.vv", self, other)
    }

    #[inline(always)]
    fn max(self, other: Self) -> Self {
        block_op!("vmaxu.vv", self, other)
    }
}

/// [`super::Median5x5RowPairKernel`] on RVV.
///
/// # Safety
///
/// The caller must have found V ([`crate::rvv::available`]); every extent
/// is validated by the schedule.
#[inline(never)]
pub unsafe fn median_5x5_row_pair(
    rows: [&[u8]; 6],
    width: usize,
    dst0: &mut [u8],
    dst1: &mut [u8],
    scratch: &mut [u8],
) -> bool {
    unsafe { super::median5_backend::row_pair::<RvvBlock>(rows, width, dst0, dst1, scratch) }
}

/// `dst.copy_from_slice(src)` as RVV byte strips (at LMUL 8), for the
/// strided window copies (`crate::row_execution`): the platform `memcpy`
/// (musl's on riscv64) moves a word at a time. `false` without V or for
/// slices of different lengths (the scalar copy reports them).
pub fn copy_bytes(src: &[u8], dst: &mut [u8]) -> bool {
    if !crate::rvv::available() || src.len() != dst.len() {
        return false;
    }
    if !src.is_empty() {
        // SAFETY: V is present; both slices hold `len` bytes and do not overlap
        // (one is shared, one exclusive).
        unsafe { copy_loop(src.as_ptr(), dst.as_mut_ptr(), src.len()) };
    }
    true
}

#[inline(never)]
unsafe fn copy_loop(src: *const u8, dst: *mut u8, n: usize) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m8, ta, ma",
        "vle8.v v8, ({src})",
        "vse8.v v8, ({dst})",
        "add {src}, {src}, {vl}",
        "add {dst}, {dst}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        dst = inout(reg) dst => _,
        options(nostack),
    );
}

/// `copy_window_rows_serial` (in `crate::row_execution`) with every row
/// copied by [`copy_bytes`], in the same order; `false` without V or where
/// the scalar copy would panic.
pub(crate) fn copy_window_rows(
    source: &[u8],
    destination: &mut [u8],
    row_bytes: usize,
    source_stride: usize,
    destination_stride: usize,
) -> bool {
    if !crate::rvv::available() {
        return false;
    }
    if source_stride == row_bytes && destination_stride == row_bytes {
        return copy_bytes(source, destination);
    }
    let source_last_start = source.len() - row_bytes;
    let destination_last_start = destination.len() - row_bytes;
    let (source_rows, source_last) = source.split_at(source_last_start);
    let (destination_rows, destination_last) = destination.split_at_mut(destination_last_start);
    for (source_row, destination_row) in source_rows
        .chunks_exact(source_stride)
        .zip(destination_rows.chunks_exact_mut(destination_stride))
    {
        copy_bytes(&source_row[..row_bytes], &mut destination_row[..row_bytes]);
    }
    copy_bytes(source_last, destination_last);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    #[test]
    fn rvv_byte_copies_match_scalar() {
        crate::accel::conform(
            "eidos.color.bayer_to_luma",
            daedalus_accel::Backend::Rvv,
            || {
                if !crate::rvv::available() {
                    return;
                }
                for n in (0..=70).chain([95, 127, 128, 129, 257, 1283]) {
                    let src: Vec<u8> = (0..n).map(|i| (i * 31 + i / 9) as u8).collect();
                    let mut got: Vec<u8> = (0..n + 3).map(|i| (i * 7) as u8 ^ 0x5a).collect();
                    let mut want = got.clone();
                    want[..n].copy_from_slice(&src);
                    assert!(copy_bytes(&src, &mut got[..n]));
                    assert_eq!(got, want, "n {n}");
                    assert!(!copy_bytes(&src, &mut got[..n + 1]));
                }
            },
        );
    }

    #[test]
    fn rvv_window_copies_match_scalar() {
        crate::accel::conform("eidos.geometry.crop", daedalus_accel::Backend::Rvv, || {
            if !crate::rvv::available() {
                return;
            }
            for row_bytes in (1..=70).chain([95, 127, 128, 129, 257, 1283]) {
                for (pad_src, pad_dst, rows) in [
                    (0usize, 0usize, 3usize),
                    (3, 0, 4),
                    (0, 5, 2),
                    (7, 2, 5),
                    (1, 1, 1),
                ] {
                    let (ss, ds) = (row_bytes + pad_src, row_bytes + pad_dst);
                    let src: Vec<u8> = (0..ss * (rows - 1) + row_bytes)
                        .map(|i| (i * 31 + i / 9) as u8)
                        .collect();
                    let base: Vec<u8> = (0..ds * (rows - 1) + row_bytes)
                        .map(|i| (i * 7) as u8 ^ 0x5a)
                        .collect();
                    let mut want = base.clone();
                    for y in 0..rows {
                        want[y * ds..y * ds + row_bytes]
                            .copy_from_slice(&src[y * ss..y * ss + row_bytes]);
                    }
                    let mut got = base.clone();
                    assert!(copy_window_rows(&src, &mut got, row_bytes, ss, ds));
                    assert_eq!(
                        got, want,
                        "row_bytes {row_bytes} strides {ss} {ds} rows {rows}"
                    );
                }
            }
        });
    }
}
