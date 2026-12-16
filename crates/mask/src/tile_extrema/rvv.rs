#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! VLEN-agnostic RISC-V Vector 1.0 (`RVV`) kernels for
//! [`super::TileExtremaThreshold`].
//!
//! Every kernel runs inside `.option arch, +v`, strip-mined via `vsetvli` with
//! no VLEN assumption (tested at VLEN=128, 256, and 512 under `qemu-riscv64`),
//! and is gated at runtime by `eidos_frame::rvv::available()`.

use core::arch::asm;

use super::TileCutoffMode;
use crate::types::{CompactRunImage, RowRun, append_bit_runs};

/// Returns whether RVV 1.0 is available at runtime.
#[inline(always)]
pub(super) fn available() -> bool {
    eidos_frame::rvv::available()
}

/// Horizontal 3-tap min/max (+ `[1,2,1]/4` RNU mean when `need_mean`) over
/// interior tiles `1..tw - 1`.
#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn h3_filter_rvv(
    raw_min: &[u8],
    raw_max: &[u8],
    raw_mean: &[u8],
    h_min: &mut [u8],
    h_max: &mut [u8],
    h_mean: &mut [u8],
    tw: usize,
    need_mean: bool,
) -> usize {
    let n = tw.saturating_sub(2);
    if n == 0 {
        return 1;
    }
    h3_minmax_loop(
        raw_min.as_ptr(),
        raw_max.as_ptr(),
        h_min.as_mut_ptr().add(1),
        h_max.as_mut_ptr().add(1),
        n,
    );
    if need_mean {
        h3_mean_loop(raw_mean.as_ptr(), h_mean.as_mut_ptr().add(1), n);
    }
    tw - 1
}

#[inline(never)]
unsafe fn h3_minmax_loop(rmin: *const u8, rmax: *const u8, dmin: *mut u8, dmax: *mut u8, n: usize) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m2, ta, ma",
        "addi {t1}, {rmin}, 1",
        "addi {t2}, {rmin}, 2",
        "vle8.v v0, ({rmin})",
        "vle8.v v2, ({t1})",
        "vle8.v v4, ({t2})",
        "vminu.vv v0, v0, v2",
        "vminu.vv v0, v0, v4",
        "vse8.v v0, ({dmin})",
        "addi {t1}, {rmax}, 1",
        "addi {t2}, {rmax}, 2",
        "vle8.v v0, ({rmax})",
        "vle8.v v2, ({t1})",
        "vle8.v v4, ({t2})",
        "vmaxu.vv v0, v0, v2",
        "vmaxu.vv v0, v0, v4",
        "vse8.v v0, ({dmax})",
        "add {rmin}, {rmin}, {vl}",
        "add {rmax}, {rmax}, {vl}",
        "add {dmin}, {dmin}, {vl}",
        "add {dmax}, {dmax}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t1 = out(reg) _,
        t2 = out(reg) _,
        n = inout(reg) n => _,
        rmin = inout(reg) rmin => _,
        rmax = inout(reg) rmax => _,
        dmin = inout(reg) dmin => _,
        dmax = inout(reg) dmax => _,
        out("v0") _, out("v1") _,
        out("v2") _, out("v3") _,
        out("v4") _, out("v5") _,
        options(nostack),
    );
}

#[inline(never)]
unsafe fn h3_mean_loop(rmean: *const u8, dmean: *mut u8, n: usize) {
    asm!(
        ".option push",
        ".option arch, +v",
        "csrwi vxrm, 0",
        "2:",
        "vsetvli {vl}, {n}, e8, m2, ta, ma",
        "addi {t1}, {rmean}, 1",
        "addi {t2}, {rmean}, 2",
        "vle8.v v0, ({rmean})",
        "vle8.v v2, ({t1})",
        "vle8.v v4, ({t2})",
        "vaaddu.vv v0, v0, v4",
        "vaaddu.vv v0, v0, v2",
        "vse8.v v0, ({dmean})",
        "add {rmean}, {rmean}, {vl}",
        "add {dmean}, {dmean}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t1 = out(reg) _,
        t2 = out(reg) _,
        n = inout(reg) n => _,
        rmean = inout(reg) rmean => _,
        dmean = inout(reg) dmean => _,
        out("v0") _, out("v1") _,
        out("v2") _, out("v3") _,
        out("v4") _, out("v5") _,
        options(nostack),
    );
}

/// Vertical 3-tap min/max + contrast gate + per-tile cutoff across `0..tw`,
/// skipping all `h_mean` loads and cutoff arithmetic whenever an entire strip
/// is below `min_contrast`.
#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn v3_cutoffs_rvv(
    h_min_a: &[u8],
    h_min_b: &[u8],
    h_min_c: &[u8],
    h_max_a: &[u8],
    h_max_b: &[u8],
    h_max_c: &[u8],
    h_mean_a: &[u8],
    h_mean_b: &[u8],
    h_mean_c: &[u8],
    cut: &mut [u8],
    tw: usize,
    min_contrast: u8,
    mode: TileCutoffMode,
) -> (usize, bool) {
    let min_c = usize::from(min_contrast.max(1));
    let any = match mode {
        TileCutoffMode::GaussianMean { offset } => v3_mean_mode_loop::<0>(
            h_min_a.as_ptr(),
            h_min_b.as_ptr(),
            h_min_c.as_ptr(),
            h_max_a.as_ptr(),
            h_max_b.as_ptr(),
            h_max_c.as_ptr(),
            h_mean_a.as_ptr(),
            h_mean_b.as_ptr(),
            h_mean_c.as_ptr(),
            cut.as_mut_ptr(),
            tw,
            min_c,
            usize::from(offset),
            0,
        ),
        TileCutoffMode::AdaptiveMean {
            offset,
            range_shift,
        } => v3_mean_mode_loop::<1>(
            h_min_a.as_ptr(),
            h_min_b.as_ptr(),
            h_min_c.as_ptr(),
            h_max_a.as_ptr(),
            h_max_b.as_ptr(),
            h_max_c.as_ptr(),
            h_mean_a.as_ptr(),
            h_mean_b.as_ptr(),
            h_mean_c.as_ptr(),
            cut.as_mut_ptr(),
            tw,
            min_c,
            usize::from(offset),
            usize::from(range_shift.min(7)),
        ),
        TileCutoffMode::HybridMeanMid {
            offset,
            range_shift,
        } => v3_mean_mode_loop::<2>(
            h_min_a.as_ptr(),
            h_min_b.as_ptr(),
            h_min_c.as_ptr(),
            h_max_a.as_ptr(),
            h_max_b.as_ptr(),
            h_max_c.as_ptr(),
            h_mean_a.as_ptr(),
            h_mean_b.as_ptr(),
            h_mean_c.as_ptr(),
            cut.as_mut_ptr(),
            tw,
            min_c,
            usize::from(offset),
            usize::from(range_shift.min(7)),
        ),
        TileCutoffMode::Extrema { .. } => return (0, false),
    };
    (tw, any != 0)
}

/// `MODE`: `0` = GaussianMean, `1` = AdaptiveMean (`bg >> rs`), `2` = HybridMeanMid (`range >> rs`).
#[inline(never)]
#[allow(clippy::too_many_arguments)]
unsafe fn v3_mean_mode_loop<const MODE: usize>(
    min_a: *const u8,
    min_b: *const u8,
    min_c_ptr: *const u8,
    max_a: *const u8,
    max_b: *const u8,
    max_c: *const u8,
    mean_a: *const u8,
    mean_b: *const u8,
    mean_c: *const u8,
    cut: *mut u8,
    tw: usize,
    min_contrast: usize,
    offset: usize,
    rs: usize,
) -> usize {
    let mut x = 0usize;
    let mut any = 0usize;
    while x < tw {
        let rem = tw - x;
        let vl: usize;
        let active_hit: usize;
        // Phase 1: load min/max triples and test contrast gate.
        asm!(
            ".option push",
            ".option arch, +v",
            "csrwi vxrm, 0",
            "vsetvli {vl}, {rem}, e8, m2, ta, ma",
            "vle8.v v2, ({mina})",
            "vle8.v v4, ({minb})",
            "vle8.v v6, ({minc})",
            "vminu.vv v2, v2, v4",
            "vminu.vv v2, v2, v6",
            "vle8.v v4, ({maxa})",
            "vle8.v v6, ({maxb})",
            "vle8.v v8, ({maxc})",
            "vmaxu.vv v4, v4, v6",
            "vmaxu.vv v4, v4, v8",
            "vsub.vv v6, v4, v2",
            "vmsgeu.vx v0, v6, {minc_v}",
            "vfirst.m {first}, v0",
            "bgez {first}, 2f",
            "vmv.v.i v10, 0",
            "vse8.v v10, ({cut})",
            "li {hit}, 0",
            "j 9f",
            "2:",
            "vle8.v v8, ({meana})",
            "vle8.v v10, ({meanb})",
            "vle8.v v12, ({meanc})",
            "vaaddu.vv v8, v8, v12",
            "vaaddu.vv v8, v8, v10",
            // Mode 2 blends mid = ravg(nmin, nmax) with bg.
            "li {t}, {mode}",
            "li {t2}, 2",
            "bne {t}, {t2}, 3f",
            "vaaddu.vv v10, v2, v4",
            "vaaddu.vv v8, v10, v8",
            "vsrl.vx v10, v6, {rs}",
            "vminu.vx v10, v10, {off}",
            "j 5f",
            "3:",
            "li {t2}, 1",
            "bne {t}, {t2}, 4f",
            "vsrl.vx v10, v8, {rs}",
            "vminu.vx v10, v10, {off}",
            "j 5f",
            "4:",
            "vmv.v.x v10, {off}",
            "5:",
            "vmsgeu.vv v16, v8, v10",
            "vmand.mm v0, v0, v16",
            "vssubu.vv v12, v8, v10",
            "vsaddu.vi v12, v12, 1",
            "vmv.v.i v14, 0",
            "vmerge.vvm v12, v14, v12, v0",
            "vse8.v v12, ({cut})",
            "vfirst.m {first}, v0",
            "slti {hit}, {first}, 0",
            "xori {hit}, {hit}, 1",
            "9:",
            ".option pop",
            vl = out(reg) vl,
            rem = in(reg) rem,
            mina = in(reg) min_a.add(x),
            minb = in(reg) min_b.add(x),
            minc = in(reg) min_c_ptr.add(x),
            maxa = in(reg) max_a.add(x),
            maxb = in(reg) max_b.add(x),
            maxc = in(reg) max_c.add(x),
            meana = in(reg) mean_a.add(x),
            meanb = in(reg) mean_b.add(x),
            meanc = in(reg) mean_c.add(x),
            cut = in(reg) cut.add(x),
            minc_v = in(reg) min_contrast,
            off = in(reg) offset,
            rs = in(reg) rs,
            mode = const MODE,
            first = out(reg) _,
            t = out(reg) _,
            t2 = out(reg) _,
            hit = out(reg) active_hit,
            out("v0") _,
            out("v2") _, out("v3") _,
            out("v4") _, out("v5") _,
            out("v6") _, out("v7") _,
            out("v8") _, out("v9") _,
            out("v10") _, out("v11") _,
            out("v12") _, out("v13") _,
            out("v14") _, out("v15") _,
            out("v16") _,
            options(nostack),
        );
        any |= active_hit;
        x += vl;
    }
    any
}

/// Reduces `TILE` full pixel rows (`TILE ∈ {2, 4, 8}`) into per-tile
/// `(min, max, mean)` using RVV segmented loads `vlseg{2,4,8}e8.v`.
pub(super) unsafe fn reduce_full_tile_rows_stats_rvv<const TILE: usize>(
    rows: &[&[u8]],
    width: usize,
    raw_min: &mut [u8],
    raw_max: &mut [u8],
    raw_mean: &mut [u8],
    need_mean: bool,
) -> (usize, u8, u8) {
    let n_tiles = width / TILE;
    if n_tiles == 0 {
        return (0, u8::MAX, 0);
    }
    let mut rptrs = [core::ptr::null::<u8>(); 8];
    for (i, row) in rows.iter().take(TILE).enumerate() {
        rptrs[i] = row.as_ptr();
    }
    let (rmin, rmax) = match TILE {
        2 => reduce_tile2_loop(
            rptrs[0],
            rptrs[1],
            raw_min.as_mut_ptr(),
            raw_max.as_mut_ptr(),
            raw_mean.as_mut_ptr(),
            n_tiles,
            need_mean,
        ),
        4 => reduce_tile4_loop(
            &rptrs,
            raw_min.as_mut_ptr(),
            raw_max.as_mut_ptr(),
            raw_mean.as_mut_ptr(),
            n_tiles,
            need_mean,
        ),
        _ => reduce_tile8_loop(
            &rptrs,
            raw_min.as_mut_ptr(),
            raw_max.as_mut_ptr(),
            raw_mean.as_mut_ptr(),
            n_tiles,
            need_mean,
        ),
    };
    (n_tiles, rmin, rmax)
}

#[inline(never)]
unsafe fn reduce_tile2_loop(
    r0: *const u8,
    r1: *const u8,
    dmin: *mut u8,
    dmax: *mut u8,
    dmean: *mut u8,
    n_tiles: usize,
    need_mean: bool,
) -> (u8, u8) {
    let mut row_min = u8::MAX;
    let mut row_max = 0u8;
    let mut tx = 0usize;
    let nm = usize::from(need_mean);
    while tx < n_tiles {
        let rem = n_tiles - tx;
        let vl: usize;
        let smin: usize;
        let smax: usize;
        asm!(
            ".option push",
            ".option arch, +v",
            "csrwi vxrm, 0",
            "vsetvli {vl}, {rem}, e8, m1, ta, ma",
            "vlseg2e8.v v8, ({r0})",
            "vlseg2e8.v v10, ({r1})",
            "vminu.vv v12, v8, v9",
            "vminu.vv v13, v10, v11",
            "vminu.vv v12, v12, v13",
            "vse8.v v12, ({dmin})",
            "vmaxu.vv v14, v8, v9",
            "vmaxu.vv v15, v10, v11",
            "vmaxu.vv v14, v14, v15",
            "vse8.v v14, ({dmax})",
            "vmv.v.i v13, -1",
            "vredminu.vs v13, v12, v13",
            "vmv.x.s {smin}, v13",
            "vmv.v.i v15, 0",
            "vredmaxu.vs v15, v14, v15",
            "vmv.x.s {smax}, v15",
            "beqz {nm}, 2f",
            "vwaddu.vv v16, v8, v9",
            "vwaddu.vv v18, v10, v11",
            "vsetvli zero, {vl}, e16, m2, ta, ma",
            "vadd.vv v16, v16, v18",
            "vsetvli zero, {vl}, e8, m1, ta, ma",
            "vnclipu.wi v8, v16, 2",
            "vse8.v v8, ({dmean})",
            "2:",
            ".option pop",
            vl = out(reg) vl,
            rem = in(reg) rem,
            r0 = in(reg) r0.add(tx * 2),
            r1 = in(reg) r1.add(tx * 2),
            dmin = in(reg) dmin.add(tx),
            dmax = in(reg) dmax.add(tx),
            dmean = in(reg) dmean.add(tx),
            nm = in(reg) nm,
            smin = out(reg) smin,
            smax = out(reg) smax,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _,
            out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            out("v16") _, out("v17") _, out("v18") _, out("v19") _,
            options(nostack),
        );
        row_min = row_min.min((smin & 0xFF) as u8);
        row_max = row_max.max((smax & 0xFF) as u8);
        tx += vl;
    }
    (row_min, row_max)
}

#[inline(never)]
unsafe fn reduce_tile4_loop(
    rptrs: &[*const u8; 8],
    dmin: *mut u8,
    dmax: *mut u8,
    dmean: *mut u8,
    n_tiles: usize,
    need_mean: bool,
) -> (u8, u8) {
    let mut row_min = u8::MAX;
    let mut row_max = 0u8;
    let mut tx = 0usize;
    let nm = usize::from(need_mean);
    while tx < n_tiles {
        let rem = n_tiles - tx;
        let vl: usize;
        let smin: usize;
        let smax: usize;
        let off = tx * 4;
        asm!(
            ".option push",
            ".option arch, +v",
            "csrwi vxrm, 0",
            "vsetvli {vl}, {rem}, e8, m1, ta, ma",
            "vmv.v.i v12, -1",
            "vmv.v.i v14, 0",
            "beqz {nm}, 2f",
            "vsetvli zero, {vl}, e16, m2, ta, ma",
            "vmv.v.i v16, 0",
            "vsetvli zero, {vl}, e8, m1, ta, ma",
            "2:",
            // Row 0
            "vlseg4e8.v v8, ({r0})",
            "vminu.vv v12, v12, v8",  "vminu.vv v12, v12, v9",
            "vminu.vv v12, v12, v10", "vminu.vv v12, v12, v11",
            "vmaxu.vv v14, v14, v8",  "vmaxu.vv v14, v14, v9",
            "vmaxu.vv v14, v14, v10", "vmaxu.vv v14, v14, v11",
            "beqz {nm}, 3f",
            "vwaddu.vv v18, v8, v9", "vwaddu.vv v20, v10, v11",
            "vsetvli zero, {vl}, e16, m2, ta, ma",
            "vadd.vv v16, v16, v18", "vadd.vv v16, v16, v20",
            "vsetvli zero, {vl}, e8, m1, ta, ma",
            "3:",
            // Row 1
            "vlseg4e8.v v8, ({r1})",
            "vminu.vv v12, v12, v8",  "vminu.vv v12, v12, v9",
            "vminu.vv v12, v12, v10", "vminu.vv v12, v12, v11",
            "vmaxu.vv v14, v14, v8",  "vmaxu.vv v14, v14, v9",
            "vmaxu.vv v14, v14, v10", "vmaxu.vv v14, v14, v11",
            "beqz {nm}, 4f",
            "vwaddu.vv v18, v8, v9", "vwaddu.vv v20, v10, v11",
            "vsetvli zero, {vl}, e16, m2, ta, ma",
            "vadd.vv v16, v16, v18", "vadd.vv v16, v16, v20",
            "vsetvli zero, {vl}, e8, m1, ta, ma",
            "4:",
            // Row 2
            "vlseg4e8.v v8, ({r2})",
            "vminu.vv v12, v12, v8",  "vminu.vv v12, v12, v9",
            "vminu.vv v12, v12, v10", "vminu.vv v12, v12, v11",
            "vmaxu.vv v14, v14, v8",  "vmaxu.vv v14, v14, v9",
            "vmaxu.vv v14, v14, v10", "vmaxu.vv v14, v14, v11",
            "beqz {nm}, 5f",
            "vwaddu.vv v18, v8, v9", "vwaddu.vv v20, v10, v11",
            "vsetvli zero, {vl}, e16, m2, ta, ma",
            "vadd.vv v16, v16, v18", "vadd.vv v16, v16, v20",
            "vsetvli zero, {vl}, e8, m1, ta, ma",
            "5:",
            // Row 3
            "vlseg4e8.v v8, ({r3})",
            "vminu.vv v12, v12, v8",  "vminu.vv v12, v12, v9",
            "vminu.vv v12, v12, v10", "vminu.vv v12, v12, v11",
            "vmaxu.vv v14, v14, v8",  "vmaxu.vv v14, v14, v9",
            "vmaxu.vv v14, v14, v10", "vmaxu.vv v14, v14, v11",
            "vse8.v v12, ({dmin})",
            "vse8.v v14, ({dmax})",
            "vmv.v.i v13, -1",
            "vredminu.vs v13, v12, v13",
            "vmv.x.s {smin}, v13",
            "vmv.v.i v15, 0",
            "vredmaxu.vs v15, v14, v15",
            "vmv.x.s {smax}, v15",
            "beqz {nm}, 6f",
            "vwaddu.vv v18, v8, v9", "vwaddu.vv v20, v10, v11",
            "vsetvli zero, {vl}, e16, m2, ta, ma",
            "vadd.vv v16, v16, v18", "vadd.vv v16, v16, v20",
            "vsetvli zero, {vl}, e8, m1, ta, ma",
            "vnclipu.wi v8, v16, 4",
            "vse8.v v8, ({dmean})",
            "6:",
            ".option pop",
            vl = out(reg) vl,
            rem = in(reg) rem,
            r0 = in(reg) rptrs[0].add(off),
            r1 = in(reg) rptrs[1].add(off),
            r2 = in(reg) rptrs[2].add(off),
            r3 = in(reg) rptrs[3].add(off),
            dmin = in(reg) dmin.add(tx),
            dmax = in(reg) dmax.add(tx),
            dmean = in(reg) dmean.add(tx),
            nm = in(reg) nm,
            smin = out(reg) smin,
            smax = out(reg) smax,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _,
            out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            out("v16") _, out("v17") _, out("v18") _, out("v19") _,
            out("v20") _, out("v21") _,
            options(nostack),
        );
        row_min = row_min.min((smin & 0xFF) as u8);
        row_max = row_max.max((smax & 0xFF) as u8);
        tx += vl;
    }
    (row_min, row_max)
}

#[inline(never)]
unsafe fn reduce_tile8_loop(
    rptrs: &[*const u8; 8],
    dmin: *mut u8,
    dmax: *mut u8,
    dmean: *mut u8,
    n_tiles: usize,
    need_mean: bool,
) -> (u8, u8) {
    let mut row_min = u8::MAX;
    let mut row_max = 0u8;
    let mut tx = 0usize;
    let nm = usize::from(need_mean);
    while tx < n_tiles {
        let rem = n_tiles - tx;
        let vl: usize;
        let smin: usize;
        let smax: usize;
        let off = tx * 8;
        asm!(
            ".option push",
            ".option arch, +v",
            "csrwi vxrm, 0",
            "vsetvli {vl}, {rem}, e8, m1, ta, ma",
            "vmv.v.i v20, -1",
            "vmv.v.i v21, 0",
            "beqz {nm}, 2f",
            "vsetvli zero, {vl}, e16, m2, ta, ma",
            "vmv.v.i v16, 0",
            "vsetvli zero, {vl}, e8, m1, ta, ma",
            "2:",
            "li {r}, 8",
            "mv {pp}, {pbase}",
            "3:",
            "ld {rp}, 0({pp})",
            "add {rp}, {rp}, {off}",
            "vlseg8e8.v v8, ({rp})",
            "vminu.vv v20, v20, v8",  "vminu.vv v20, v20, v9",
            "vminu.vv v20, v20, v10", "vminu.vv v20, v20, v11",
            "vminu.vv v20, v20, v12", "vminu.vv v20, v20, v13",
            "vminu.vv v20, v20, v14", "vminu.vv v20, v20, v15",
            "vmaxu.vv v21, v21, v8",  "vmaxu.vv v21, v21, v9",
            "vmaxu.vv v21, v21, v10", "vmaxu.vv v21, v21, v11",
            "vmaxu.vv v21, v21, v12", "vmaxu.vv v21, v21, v13",
            "vmaxu.vv v21, v21, v14", "vmaxu.vv v21, v21, v15",
            "beqz {nm}, 4f",
            "vwaddu.vv v18, v8, v9",   "vwaddu.vv v22, v10, v11",
            "vsetvli zero, {vl}, e16, m2, ta, ma",
            "vadd.vv v16, v16, v18",   "vadd.vv v16, v16, v22",
            "vsetvli zero, {vl}, e8, m1, ta, ma",
            "vwaddu.vv v18, v12, v13", "vwaddu.vv v22, v14, v15",
            "vsetvli zero, {vl}, e16, m2, ta, ma",
            "vadd.vv v16, v16, v18",   "vadd.vv v16, v16, v22",
            "vsetvli zero, {vl}, e8, m1, ta, ma",
            "4:",
            "addi {pp}, {pp}, 8",
            "addi {r}, {r}, -1",
            "bnez {r}, 3b",
            "vse8.v v20, ({dmin})",
            "vse8.v v21, ({dmax})",
            "vmv.v.i v22, -1",
            "vredminu.vs v22, v20, v22",
            "vmv.x.s {smin}, v22",
            "vmv.v.i v23, 0",
            "vredmaxu.vs v23, v21, v23",
            "vmv.x.s {smax}, v23",
            "beqz {nm}, 5f",
            "vnclipu.wi v8, v16, 6",
            "vse8.v v8, ({dmean})",
            "5:",
            ".option pop",
            vl = out(reg) vl,
            rem = in(reg) rem,
            pbase = in(reg) rptrs.as_ptr(),
            off = in(reg) off,
            dmin = in(reg) dmin.add(tx),
            dmax = in(reg) dmax.add(tx),
            dmean = in(reg) dmean.add(tx),
            nm = in(reg) nm,
            r = out(reg) _,
            pp = out(reg) _,
            rp = out(reg) _,
            smin = out(reg) smin,
            smax = out(reg) smax,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _,
            out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            out("v16") _, out("v17") _, out("v18") _, out("v19") _,
            out("v20") _, out("v21") _, out("v22") _, out("v23") _,
            options(nostack),
        );
        row_min = row_min.min((smin & 0xFF) as u8);
        row_max = row_max.max((smax & 0xFF) as u8);
        tx += vl;
    }
    (row_min, row_max)
}

/// Thresholds `row` against per-tile `cut` (`BinaryInv`, `px < cut[x / TILE]`)
/// into `runs`, extracting up to 64 mask bits per strip via `vrgather.vv` +
/// `vmsltu.vv` + `vmv.x.s` and skipping pixel loads on all-zero cutoff blocks.
pub(super) unsafe fn threshold_row_inv_rvv<const TILE: usize>(
    row: &[u8],
    cut: &[u8],
    width: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    const NO_RUN: usize = usize::MAX;
    let shift: usize = match TILE {
        2 => 1,
        4 => 2,
        _ => 3,
    };
    let aligned_width = (width / TILE) * TILE;
    let mut x = 0usize;
    let mut tx = 0usize;
    while x < aligned_width {
        let rem_px = (aligned_width - x).min(64);
        let vl: usize;
        let bits: u64;
        let all_zero: usize;
        asm!(
            ".option push",
            ".option arch, +v",
            "vsetvli {vl}, {rem_px}, e8, m1, ta, ma",
            // Round `vl` down to a multiple of `TILE` (for full strips VLEN/8 >= 16
            // is already a power-of-2 multiple of 2, 4, and 8; only final tail may round).
            "srl {vl_tiles}, {vl}, {shift}",
            "beqz {vl_tiles}, 9f",
            "sll {vl}, {vl_tiles}, {shift}",
            "vsetvli zero, {vl_tiles}, e8, m1, ta, ma",
            "vle8.v v10, ({cut_p})",
            "vmsne.vi v0, v10, 0",
            "vfirst.m {first}, v0",
            "bgez {first}, 2f",
            "li {all_zero}, 1",
            "li {bits}, 0",
            "j 8f",
            "2:",
            "li {all_zero}, 0",
            "vsetvli zero, {vl}, e8, m1, ta, ma",
            "vid.v v24",
            "vsrl.vx v24, v24, {shift}",
            "vrgather.vv v12, v10, v24",
            "vle8.v v14, ({row_p})",
            "vmsltu.vv v0, v14, v12",
            "vsetivli zero, 1, e64, m1, ta, ma",
            "vmv.x.s {bits}, v0",
            "j 8f",
            "9:",
            "li {vl}, 0",
            "li {all_zero}, 1",
            "li {bits}, 0",
            "8:",
            ".option pop",
            vl = out(reg) vl,
            vl_tiles = out(reg) _,
            rem_px = in(reg) rem_px,
            shift = in(reg) shift,
            cut_p = in(reg) cut.as_ptr().add(tx),
            row_p = in(reg) row.as_ptr().add(x),
            first = out(reg) _,
            all_zero = out(reg) all_zero,
            bits = out(reg) bits,
            out("v0") _,
            out("v10") _,
            out("v12") _,
            out("v14") _,
            out("v24") _,
            options(nostack),
        );
        if vl == 0 {
            break;
        }
        if all_zero != 0 {
            if *run_start != NO_RUN {
                runs.push_run_reserved(RowRun {
                    start_x: *run_start as u16,
                    end_x: x as u16,
                });
                *run_start = NO_RUN;
            }
        } else {
            append_bit_runs(bits, vl, x, run_start, runs);
        }
        x += vl;
        tx += vl >> shift;
    }
    x
}
