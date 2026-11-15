#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! RVV 1.0 kernels for the adaptive mean: the stride-1 column-sum updates
//! and the radius-3 and radius-5 interior threshold bytes. The scalar references are
//! `packed_luma_rows.rs` (sums) and `radius3_radius5_row_runs.rs` (threshold).
//! Also the hysteresis classification of a native or YUYV luma row
//! (`hysteresis/mod.rs`: 2 at or above `high`, 1 at or above `low`, else 0).
//!
//! Each kernel is one inline asm block inside `.option arch, +v`, strip-mined
//! with `vsetvli` at e16/m2 so a strip holds `VLEN / 8` lanes. The e8 loads and
//! the narrowing store run at e8/m1 with the same `vl`, which is legal because
//! VLMAX(e8, m1) equals VLMAX(e16, m2) at every VLEN. Nothing depends on VLEN.
//! A kernel returns `0` or `false` without V, and the scalar loop runs.

use core::arch::asm;
use eidos_frame::rvv::available;

/// Stride-1 `column_sums[x] += data[x]` over the first columns. Returns the
/// number of columns it updated; the caller's scalar loop does the rest.
pub(crate) fn add_u8_to_u16_row(data: &[u8], stride: usize, column_sums: &mut [u16]) -> usize {
    let len = column_sums.len().min(data.len());
    if stride != 1 || len == 0 || !available() {
        return 0;
    }
    unsafe { add_u8_loop(data.as_ptr(), column_sums.as_mut_ptr(), len) };
    len
}

/// Stride-1 `column_sums[x] += add[x] - sub[x]` (wrapping, as the scalar loop
/// on in-range sums).
pub(crate) fn add_sub_u8_rows_to_u16_row(
    add: &[u8],
    sub: &[u8],
    stride: usize,
    column_sums: &mut [u16],
) -> usize {
    let len = column_sums.len().min(add.len()).min(sub.len());
    if stride != 1 || len == 0 || !available() {
        return 0;
    }
    unsafe { add_sub_u8_loop(add.as_ptr(), sub.as_ptr(), column_sums.as_mut_ptr(), len) };
    len
}

/// Stride-1 `column_sums[x] -= data[x]` over the first columns.
pub(crate) fn subtract_u8_from_u16_row(
    data: &[u8],
    stride: usize,
    column_sums: &mut [u16],
) -> usize {
    let len = column_sums.len().min(data.len());
    if stride != 1 || len == 0 || !available() {
        return 0;
    }
    unsafe { subtract_u8_loop(data.as_ptr(), column_sums.as_mut_ptr(), len) };
    len
}

/// Interior threshold bytes of a radius-3 row: for each `k < out.len()`,
/// `out[k] = (window < threshold) ^ invert` with `window = sum of
/// window_sums[k..k + 7] + half` and `threshold = (src[k] * count)
/// .saturating_add(raise).saturating_sub(lower)`, all in `u16`. `src` and
/// `window_sums` hold at least `out.len()` and `out.len() + 6` entries.
/// Returns false without V, and then `out` is untouched.
#[allow(clippy::too_many_arguments)]
pub(crate) fn radius3_interior_bytes(
    src: &[u8],
    window_sums: &[u16],
    count: u16,
    half: u16,
    raise: u16,
    lower: u16,
    invert: u8,
    out: &mut [u8],
) -> bool {
    let n = out.len();
    if n == 0 || !available() {
        return n == 0;
    }
    assert!(src.len() >= n && window_sums.len() >= n + 6);
    unsafe {
        radius3_interior_loop(
            src.as_ptr(),
            window_sums.as_ptr(),
            out.as_mut_ptr(),
            n,
            count,
            half,
            raise,
            lower,
            invert,
        )
    };
    true
}

#[inline(never)]
unsafe fn add_u8_loop(src: *const u8, sums: *mut u16, n: usize) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e16, m2, ta, ma",
        "vsetvli zero, {vl}, e8, m1, ta, ma",
        "vle8.v v10, ({src})",
        "vsetvli zero, {vl}, e16, m2, ta, ma",
        "vzext.vf2 v8, v10",
        "vle16.v v12, ({sums})",
        "vadd.vv v12, v12, v8",
        "vse16.v v12, ({sums})",
        "add {src}, {src}, {vl}",
        "slli {t}, {vl}, 1",
        "add {sums}, {sums}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        sums = inout(reg) sums => _,
        options(nostack),
    );
}

#[inline(never)]
unsafe fn add_sub_u8_loop(add: *const u8, sub: *const u8, sums: *mut u16, n: usize) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e16, m2, ta, ma",
        "vsetvli zero, {vl}, e8, m1, ta, ma",
        "vle8.v v10, ({add})",
        "vle8.v v11, ({sub})",
        "vsetvli zero, {vl}, e16, m2, ta, ma",
        "vzext.vf2 v8, v10",
        "vzext.vf2 v14, v11",
        "vle16.v v12, ({sums})",
        "vadd.vv v12, v12, v8",
        "vsub.vv v12, v12, v14",
        "vse16.v v12, ({sums})",
        "add {add}, {add}, {vl}",
        "add {sub}, {sub}, {vl}",
        "slli {t}, {vl}, 1",
        "add {sums}, {sums}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        add = inout(reg) add => _,
        sub = inout(reg) sub => _,
        sums = inout(reg) sums => _,
        options(nostack),
    );
}

#[inline(never)]
unsafe fn subtract_u8_loop(src: *const u8, sums: *mut u16, n: usize) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e16, m2, ta, ma",
        "vsetvli zero, {vl}, e8, m1, ta, ma",
        "vle8.v v10, ({src})",
        "vsetvli zero, {vl}, e16, m2, ta, ma",
        "vzext.vf2 v8, v10",
        "vle16.v v12, ({sums})",
        "vsub.vv v12, v12, v8",
        "vse16.v v12, ({sums})",
        "add {src}, {src}, {vl}",
        "slli {t}, {vl}, 1",
        "add {sums}, {sums}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        sums = inout(reg) sums => _,
        options(nostack),
    );
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
unsafe fn radius3_interior_loop(
    src: *const u8,
    sums: *const u16,
    out: *mut u8,
    n: usize,
    count: u16,
    half: u16,
    raise: u16,
    lower: u16,
    invert: u8,
) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e16, m2, ta, ma",
        "vsetvli zero, {vl}, e8, m1, ta, ma",
        "vle8.v v10, ({src})",
        "vsetvli zero, {vl}, e16, m2, ta, ma",
        "vzext.vf2 v8, v10",
        "vmul.vx v28, v8, {count}",
        "vsaddu.vx v28, v28, {raise}",
        "vssubu.vx v28, v28, {lower}",
        "vle16.v v24, ({sums})",
        "addi {t}, {sums}, 2",
        "vle16.v v26, ({t})",
        "vadd.vv v24, v24, v26",
        "addi {t}, {sums}, 4",
        "vle16.v v26, ({t})",
        "vadd.vv v24, v24, v26",
        "addi {t}, {sums}, 6",
        "vle16.v v26, ({t})",
        "vadd.vv v24, v24, v26",
        "addi {t}, {sums}, 8",
        "vle16.v v26, ({t})",
        "vadd.vv v24, v24, v26",
        "addi {t}, {sums}, 10",
        "vle16.v v26, ({t})",
        "vadd.vv v24, v24, v26",
        "addi {t}, {sums}, 12",
        "vle16.v v26, ({t})",
        "vadd.vv v24, v24, v26",
        "vadd.vx v24, v24, {half}",
        "vmsltu.vv v0, v24, v28",
        "vmv.v.i v12, 0",
        "vmerge.vim v12, v12, 1, v0",
        "vxor.vx v12, v12, {inv}",
        "vsetvli zero, {vl}, e8, m1, ta, ma",
        "vnsrl.wi v20, v12, 0",
        "vse8.v v20, ({out})",
        "add {src}, {src}, {vl}",
        "add {out}, {out}, {vl}",
        "slli {t}, {vl}, 1",
        "add {sums}, {sums}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        sums = inout(reg) sums => _,
        out = inout(reg) out => _,
        count = in(reg) u64::from(count),
        half = in(reg) u64::from(half),
        raise = in(reg) u64::from(raise),
        lower = in(reg) u64::from(lower),
        inv = in(reg) u64::from(invert),
        options(nostack),
    );
}

/// [`radius3_interior_bytes`] for a steady-state row with its column-sum
/// update fused in: `sums` starts at the column 3 left of pixel 0, its
/// first 6 entries are already updated, and entries `6..n + 6` get
/// `+= new[k] - old[k]` (wrapping) as the strips reach them. Each updated
/// strip `U` stays in the register group after the previous strip `U'`, so
/// the e16/m4 group `U' U` holds the seven columns of every window: pair
/// sums `Q = c + (c slid by 1)`, then `Q` slid by `a`, `a + 2`, `a + 4`
/// and `U` itself (`a = VLMAX(e16, m2) - 6`), instead of seven loads.
/// Returns false without V, and then nothing is touched.
#[allow(clippy::too_many_arguments)]
pub(crate) fn radius3_fused_interior_bytes(
    src: &[u8],
    new: &[u8],
    old: &[u8],
    sums: &mut [u16],
    count: u16,
    half: u16,
    raise: u16,
    lower: u16,
    invert: u8,
    out: &mut [u8],
) -> bool {
    let n = out.len();
    if n == 0 || !available() {
        return n == 0;
    }
    assert!(src.len() >= n && new.len() >= n && old.len() >= n && sums.len() >= n + 6);
    // SAFETY: V is present; every pointer covers the `n` (or `n + 6`)
    // entries the loop reads and writes, checked above.
    unsafe {
        radius3_fused_interior_loop(
            src.as_ptr(),
            new.as_ptr(),
            old.as_ptr(),
            sums.as_mut_ptr(),
            out.as_mut_ptr(),
            n,
            count,
            half,
            raise,
            lower,
            invert,
        )
    };
    true
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
unsafe fn radius3_fused_interior_loop(
    src: *const u8,
    new: *const u8,
    old: *const u8,
    sums: *mut u16,
    out: *mut u8,
    n: usize,
    count: u16,
    half: u16,
    raise: u16,
    lower: u16,
    invert: u8,
) {
    asm!(
        ".option push",
        ".option arch, +v",
        // VLMAX(e16, m2) is vlenb; U' gets the six updated columns in its
        // top lanes.
        "csrr {vm}, vlenb",
        "addi {a}, {vm}, -6",
        "vsetivli zero, 6, e16, m2, ta, ma",
        "vle16.v v20, ({sums})",
        "vsetvli zero, {vm}, e16, m2, ta, ma",
        "vslideup.vx v8, v20, {a}",
        "addi {sums}, {sums}, 12",
        // Every strip but the last is a whole VLMAX, so U' always ends at
        // lane VLMAX - 1 (an AVL at most VLMAX sets vl to it exactly).
        "2:",
        "mv {vl}, {n}",
        "bleu {n}, {vm}, 3f",
        "mv {vl}, {vm}",
        "3:",
        "vsetvli zero, {vl}, e8, m1, ta, ma",
        "vle8.v v4, ({new})",
        "vle8.v v5, ({old})",
        "vwsubu.vv v6, v4, v5",
        "vle8.v v4, ({src})",
        "vsetvli zero, {vl}, e16, m2, ta, ma",
        "vle16.v v10, ({sums})",
        "vadd.vv v10, v10, v6",
        "vse16.v v10, ({sums})",
        // Pair sums over U' U.
        "add {t}, {vm}, {vl}",
        "vsetvli zero, {t}, e16, m4, ta, ma",
        "vslidedown.vi v12, v8, 1",
        "vadd.vv v12, v12, v8",
        "vsetvli zero, {vl}, e16, m4, ta, ma",
        "vslidedown.vx v16, v12, {a}",
        "addi {t}, {a}, 2",
        "vslidedown.vx v20, v12, {t}",
        "vadd.vv v16, v16, v20",
        "addi {t}, {a}, 4",
        "vslidedown.vx v20, v12, {t}",
        "vadd.vv v16, v16, v20",
        "vsetvli zero, {vl}, e16, m2, ta, ma",
        "vadd.vv v16, v16, v10",
        "vadd.vx v16, v16, {half}",
        "vzext.vf2 v6, v4",
        "vmul.vx v6, v6, {count}",
        "vsaddu.vx v6, v6, {raise}",
        "vssubu.vx v6, v6, {lower}",
        "vmsltu.vv v0, v16, v6",
        "vmv.v.i v18, 0",
        "vmerge.vim v18, v18, 1, v0",
        "vxor.vx v18, v18, {inv}",
        "vsetvli zero, {vl}, e8, m1, ta, ma",
        "vnsrl.wi v4, v18, 0",
        "vse8.v v4, ({out})",
        "vmv2r.v v8, v10",
        "add {src}, {src}, {vl}",
        "add {new}, {new}, {vl}",
        "add {old}, {old}, {vl}",
        "add {out}, {out}, {vl}",
        "slli {t}, {vl}, 1",
        "add {sums}, {sums}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        vm = out(reg) _,
        a = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        new = inout(reg) new => _,
        old = inout(reg) old => _,
        sums = inout(reg) sums => _,
        out = inout(reg) out => _,
        count = in(reg) u64::from(count),
        half = in(reg) u64::from(half),
        raise = in(reg) u64::from(raise),
        lower = in(reg) u64::from(lower),
        inv = in(reg) u64::from(invert),
        options(nostack),
    );
}

/// Interior threshold bytes of a radius-5 row: [`radius3_interior_bytes`]
/// over an 11-column window, `window = sum of window_sums[k..k + 11] + half`.
/// `window_sums` holds at least `out.len() + 10` entries; every window sum
/// plus `half` and every `src[k] * count` must fit a `u16` (`count <= 121`
/// with 8-bit column sums of at most 11 rows). Returns false without V, and
/// then `out` is untouched.
#[allow(clippy::too_many_arguments)]
pub(crate) fn radius5_interior_bytes(
    src: &[u8],
    window_sums: &[u16],
    count: u16,
    half: u16,
    raise: u16,
    lower: u16,
    invert: u8,
    out: &mut [u8],
) -> bool {
    let n = out.len();
    if n == 0 || !available() {
        return n == 0;
    }
    assert!(src.len() >= n && window_sums.len() >= n + 10);
    unsafe {
        radius5_interior_loop(
            src.as_ptr(),
            window_sums.as_ptr(),
            out.as_mut_ptr(),
            n,
            count,
            half,
            raise,
            lower,
            invert,
        )
    };
    true
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
unsafe fn radius5_interior_loop(
    src: *const u8,
    sums: *const u16,
    out: *mut u8,
    n: usize,
    count: u16,
    half: u16,
    raise: u16,
    lower: u16,
    invert: u8,
) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e16, m2, ta, ma",
        "vsetvli zero, {vl}, e8, m1, ta, ma",
        "vle8.v v10, ({src})",
        "vsetvli zero, {vl}, e16, m2, ta, ma",
        "vzext.vf2 v8, v10",
        "vmul.vx v28, v8, {count}",
        "vsaddu.vx v28, v28, {raise}",
        "vssubu.vx v28, v28, {lower}",
        "vle16.v v24, ({sums})",
        "addi {t}, {sums}, 2",
        "vle16.v v26, ({t})",
        "vadd.vv v24, v24, v26",
        "addi {t}, {sums}, 4",
        "vle16.v v26, ({t})",
        "vadd.vv v24, v24, v26",
        "addi {t}, {sums}, 6",
        "vle16.v v26, ({t})",
        "vadd.vv v24, v24, v26",
        "addi {t}, {sums}, 8",
        "vle16.v v26, ({t})",
        "vadd.vv v24, v24, v26",
        "addi {t}, {sums}, 10",
        "vle16.v v26, ({t})",
        "vadd.vv v24, v24, v26",
        "addi {t}, {sums}, 12",
        "vle16.v v26, ({t})",
        "vadd.vv v24, v24, v26",
        "addi {t}, {sums}, 14",
        "vle16.v v26, ({t})",
        "vadd.vv v24, v24, v26",
        "addi {t}, {sums}, 16",
        "vle16.v v26, ({t})",
        "vadd.vv v24, v24, v26",
        "addi {t}, {sums}, 18",
        "vle16.v v26, ({t})",
        "vadd.vv v24, v24, v26",
        "addi {t}, {sums}, 20",
        "vle16.v v26, ({t})",
        "vadd.vv v24, v24, v26",
        "vadd.vx v24, v24, {half}",
        "vmsltu.vv v0, v24, v28",
        "vmv.v.i v12, 0",
        "vmerge.vim v12, v12, 1, v0",
        "vxor.vx v12, v12, {inv}",
        "vsetvli zero, {vl}, e8, m1, ta, ma",
        "vnsrl.wi v20, v12, 0",
        "vse8.v v20, ({out})",
        "add {src}, {src}, {vl}",
        "add {out}, {out}, {vl}",
        "slli {t}, {vl}, 1",
        "add {sums}, {sums}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        sums = inout(reg) sums => _,
        out = inout(reg) out => _,
        count = in(reg) u64::from(count),
        half = in(reg) u64::from(half),
        raise = in(reg) u64::from(raise),
        lower = in(reg) u64::from(lower),
        inv = in(reg) u64::from(invert),
        out("v0") _, out("v8") _, out("v9") _, out("v10") _, out("v11") _, out("v12") _, out("v13") _,
        out("v20") _, out("v24") _, out("v25") _, out("v26") _, out("v27") _, out("v28") _, out("v29") _,
        options(nostack),
    );
}

/// Packs `bytes` into `words`, 64 bytes per word: bit `i` of word `k` is the
/// low bit of byte `64 * k + i`, the layout of the scalar `pack_bytes_to_bits`
/// on each 64-byte group. `bytes` holds `words.len() * 64` bytes. The store
/// is `vsm.v`, which writes each strip's mask bits packed, LSB first; a
/// strip is a multiple of 8 lanes because VLMAX at e8/m8 is `VLEN`. Returns
/// false without V, and then `words` is untouched.
pub(crate) fn pack_bytes_to_words(bytes: &[u8], words: &mut [u64]) -> bool {
    let n = words.len() * 64;
    if n == 0 || !available() {
        return n == 0;
    }
    assert!(bytes.len() >= n);
    unsafe { pack_bits_loop(bytes.as_ptr(), words.as_mut_ptr().cast::<u8>(), n) };
    true
}

#[inline(never)]
unsafe fn pack_bits_loop(src: *const u8, dst: *mut u8, n: usize) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m8, ta, ma",
        "vle8.v v8, ({src})",
        "vand.vi v8, v8, 1",
        "vmsne.vi v0, v8, 0",
        "vsm.v v0, ({dst})",
        "add {src}, {src}, {vl}",
        "srli {t}, {vl}, 3",
        "add {dst}, {dst}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        dst = inout(reg) dst => _,
        options(nostack),
    );
}

/// Hysteresis classes of `data[x * stride]` for every `x < state.len()`
/// (`stride` 1 or 2); returns how many it wrote (0 without V).
pub(crate) fn classify_hysteresis_row(
    data: &[u8],
    stride: usize,
    low: u8,
    high: u8,
    state: &mut [u8],
) -> usize {
    let n = state.len();
    if n == 0 || !available() {
        return 0;
    }
    assert!(stride >= 1 && data.len() > (n - 1) * stride);
    unsafe { classify_hysteresis_loop(data.as_ptr(), stride, state.as_mut_ptr(), n, low, high) };
    n
}

/// A strided byte load (`vlse8`, stride 1 or 2), two compares and two
/// masked merges: 0, then 1 where `>= low`, then 2 where `>= high`.
#[inline(never)]
unsafe fn classify_hysteresis_loop(
    src: *const u8,
    stride: usize,
    dst: *mut u8,
    n: usize,
    low: u8,
    high: u8,
) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m8, ta, ma",
        "vlse8.v v8, ({src}), {stride}",
        "vmv.v.i v16, 0",
        "vmsgeu.vx v0, v8, {low}",
        "vmerge.vim v16, v16, 1, v0",
        "vmsgeu.vx v0, v8, {high}",
        "vmerge.vim v16, v16, 2, v0",
        "vse8.v v16, ({dst})",
        "mul {t}, {vl}, {stride}",
        "add {src}, {src}, {t}",
        "add {dst}, {dst}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        dst = inout(reg) dst => _,
        stride = in(reg) stride,
        low = in(reg) usize::from(low),
        high = in(reg) usize::from(high),
        options(nostack),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lengths around the strip sizes (VLMAX is `VLEN / 8` lanes at e16/m2):
    /// one pixel, short tails, and sizes that are not multiples of 8, 16 or 32.
    const LENGTHS: [usize; 15] = [1, 2, 3, 6, 7, 8, 9, 15, 16, 17, 31, 33, 100, 257, 1000];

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

    /// The lane says whether V is present (`RVV_EXPECT_V`, set by the qemu
    /// lanes), so the kernel tests below cannot pass by skipping.
    #[test]
    fn lane_v_state_is_the_expected_one() {
        extern crate std;
        let Ok(expect) = std::env::var("RVV_EXPECT_V") else {
            return;
        };
        assert_eq!(available(), expect == "1");
    }

    #[test]
    fn column_sum_updates_match_scalar() {
        crate::accel::conform(
            "eidos.mask.threshold_adaptive_mean",
            daedalus_accel::Backend::Rvv,
            || {
                let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
                for &n in &LENGTHS {
                    for _ in 0..8 {
                        let add = rng.bytes(n + 3);
                        let sub = rng.bytes(n + 3);
                        let base: Vec<u16> = (0..n).map(|_| rng.next() as u16).collect();

                        let mut got = base.clone();
                        let done = add_u8_to_u16_row(&add, 1, &mut got);
                        let mut want = base.clone();
                        for x in 0..n {
                            want[x] = want[x].wrapping_add(u16::from(add[x]));
                        }
                        if available() {
                            assert_eq!(done, n);
                            assert_eq!(got, want, "add n={n}");
                        } else {
                            assert_eq!(done, 0);
                            assert_eq!(got, base);
                        }

                        let mut got = base.clone();
                        let done = add_sub_u8_rows_to_u16_row(&add, &sub, 1, &mut got);
                        let mut want = base.clone();
                        for x in 0..n {
                            want[x] = want[x]
                                .wrapping_add(u16::from(add[x]))
                                .wrapping_sub(u16::from(sub[x]));
                        }
                        if available() {
                            assert_eq!(done, n);
                            assert_eq!(got, want, "add_sub n={n}");
                        } else {
                            assert_eq!(done, 0);
                            assert_eq!(got, base);
                        }

                        let mut got = base.clone();
                        let done = subtract_u8_from_u16_row(&sub, 1, &mut got);
                        let mut want = base.clone();
                        for x in 0..n {
                            want[x] = want[x].wrapping_sub(u16::from(sub[x]));
                        }
                        if available() {
                            assert_eq!(done, n);
                            assert_eq!(got, want, "subtract n={n}");
                        } else {
                            assert_eq!(done, 0);
                            assert_eq!(got, base);
                        }
                    }
                }
            },
        );
    }

    #[test]
    fn column_sum_updates_leave_other_strides_to_scalar() {
        let data = [7u8; 40];
        let mut sums = [1u16; 10];
        assert_eq!(add_u8_to_u16_row(&data, 2, &mut sums), 0);
        assert_eq!(subtract_u8_from_u16_row(&data, 2, &mut sums), 0);
        assert_eq!(add_sub_u8_rows_to_u16_row(&data, &data, 2, &mut sums), 0);
        assert_eq!(sums, [1u16; 10]);
    }

    #[test]
    fn interior_bytes_match_scalar_window_rule() {
        crate::accel::conform(
            "eidos.mask.threshold_adaptive_mean",
            daedalus_accel::Backend::Rvv,
            || {
                let mut rng = Rng(0x2545_f491_4f6c_dd1d);
                for &n in &LENGTHS {
                    for _ in 0..16 {
                        // A radius-3 window is seven columns over `vertical` rows, so
                        // `count` is 7..=49 and each column sum is at most 255 * 7.
                        let vertical = 1 + rng.below(7);
                        let count = (7 * vertical) as u16;
                        let half = count / 2;
                        let src = rng.bytes(n);
                        let sums: Vec<u16> = (0..n + 6)
                            .map(|_| rng.below(vertical * 255) as u16)
                            .collect();
                        let (raise, lower) = if rng.below(2) == 0 {
                            (rng.next() as u16, 0)
                        } else {
                            (0, rng.next() as u16)
                        };
                        let invert = rng.below(2) as u8;

                        let mut got = vec![0xa5u8; n];
                        let handled = radius3_interior_bytes(
                            &src, &sums, count, half, raise, lower, invert, &mut got,
                        );
                        if !available() {
                            assert!(!handled);
                            assert!(got.iter().all(|&b| b == 0xa5));
                            continue;
                        }
                        assert!(handled);
                        for k in 0..n {
                            let window: u16 = sums[k..k + 7].iter().sum::<u16>() + half;
                            let threshold = (u16::from(src[k]) * count)
                                .saturating_add(raise)
                                .saturating_sub(lower);
                            let want = u8::from(window < threshold) ^ invert;
                            assert_eq!(got[k], want, "n={n} k={k} count={count}");
                        }
                    }
                }
            },
        );
    }

    #[test]
    fn radius5_interior_bytes_match_scalar_window_rule() {
        crate::accel::conform(
            "eidos.mask.threshold_adaptive_mean_radius5",
            daedalus_accel::Backend::Rvv,
            || {
                let mut rng = Rng(0x0005_f491_4f6c_dd1d);
                for &n in &LENGTHS {
                    for _ in 0..16 {
                        // A radius-5 window is eleven columns over `vertical` rows, so
                        // `count` is 11..=121 and each column sum is at most 255 * 11.
                        let vertical = 1 + rng.below(11);
                        let count = (11 * vertical) as u16;
                        let half = count / 2;
                        let src = rng.bytes(n);
                        let sums: Vec<u16> = (0..n + 10)
                            .map(|_| rng.below(vertical * 255 + 1) as u16)
                            .collect();
                        let (raise, lower) = if rng.below(2) == 0 {
                            (rng.next() as u16, 0)
                        } else {
                            (0, rng.next() as u16)
                        };
                        let invert = rng.below(2) as u8;

                        let mut got = vec![0xa5u8; n];
                        let handled = radius5_interior_bytes(
                            &src, &sums, count, half, raise, lower, invert, &mut got,
                        );
                        if !available() {
                            assert!(!handled);
                            assert!(got.iter().all(|&b| b == 0xa5));
                            continue;
                        }
                        assert!(handled);
                        for k in 0..n {
                            let window: u16 = sums[k..k + 11].iter().sum::<u16>() + half;
                            let threshold = (u16::from(src[k]) * count)
                                .saturating_add(raise)
                                .saturating_sub(lower);
                            let want = u8::from(window < threshold) ^ invert;
                            assert_eq!(got[k], want, "n={n} k={k} count={count}");
                        }
                    }
                }
            },
        );
    }

    /// The scalar `pack_bytes_to_bits` rule on each 64-byte group: bit `i` is
    /// the low bit of byte `i`.
    fn pack_reference(bytes: &[u8]) -> Vec<u64> {
        bytes
            .chunks_exact(64)
            .map(|group| {
                group
                    .iter()
                    .enumerate()
                    .fold(0u64, |acc, (i, &b)| acc | (u64::from(b & 1) << i))
            })
            .collect()
    }

    #[test]
    fn pack_words_match_scalar_bit_pack() {
        crate::accel::conform(
            "eidos.mask.threshold_adaptive_mean",
            daedalus_accel::Backend::Rvv,
            || {
                let mut rng = Rng(0x2545_f491_4f6c_dd1d);
                for groups in 0..=4usize {
                    for round in 0..24 {
                        // Half the rounds are 0/1 bytes as the threshold writes them,
                        // the rest arbitrary bytes (only the low bit counts).
                        let bytes: Vec<u8> = if round % 2 == 0 {
                            (0..groups * 64).map(|_| rng.below(2) as u8).collect()
                        } else {
                            rng.bytes(groups * 64)
                        };
                        let mut words = vec![0xdead_beef_u64; groups];
                        let handled = pack_bytes_to_words(&bytes, &mut words);
                        if !available() {
                            assert!(!handled || groups == 0);
                            assert!(words.iter().all(|&w| w == 0xdead_beef) || groups == 0);
                            continue;
                        }
                        assert!(handled);
                        assert_eq!(
                            words,
                            pack_reference(&bytes),
                            "groups={groups} round={round}"
                        );
                    }
                }
            },
        );
    }

    #[test]
    fn hysteresis_classes_match_scalar() {
        crate::accel::conform(
            "eidos.mask.threshold_hysteresis",
            daedalus_accel::Backend::Rvv,
            || {
                let mut rng = Rng(0x2545_f491_4f6c_dd1d);
                for &n in LENGTHS.iter().chain(&[0usize, 64, 129, 513]) {
                    for stride in [1usize, 2] {
                        let data = rng.bytes(n * stride + 1);
                        for (low, high) in [
                            (73u8, 151u8),
                            (0, 0),
                            (0, 255),
                            (1, 2),
                            (200, 100),
                            (255, 255),
                        ] {
                            let mut got = vec![0x7f; n];
                            let done = classify_hysteresis_row(&data, stride, low, high, &mut got);
                            assert_eq!(done, if available() { n } else { 0 });
                            let mut want = vec![0x7f; n];
                            for x in 0..done {
                                want[x] = super::super::hysteresis::classify_hysteresis_value(
                                    data[x * stride],
                                    low,
                                    high,
                                );
                            }
                            assert_eq!(got, want, "n={n} stride={stride} low={low} high={high}");
                        }
                    }
                }
            },
        );
    }
}
