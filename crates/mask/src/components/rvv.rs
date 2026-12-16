#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The component run scan on riscv64: RVV 1.0 byte lanes (inline assembly
//! in `.option arch, +v`, the V bit read from `AT_HWCAP` by
//! `eidos_frame::rvv`) and Zbb words (`orc.b` turns each non-zero byte of
//! a 64-bit word into `0xff`, `ctz` finds the first). Integer tests only, so
//! the runs are the scalar runs. Written, untested on board.

use core::arch::asm;

/// The scan forms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scan {
    /// RVV byte lanes (`vmsne` / `vmseq` and `vfirst.m`).
    Lanes,
    /// Zbb `orc.b` and `ctz` over 64-bit words.
    Words,
}

/// The form the scan runs, if any: the lanes where the core has V, else the
/// Zbb words (measured under qemu, see `docs/accel` notes in the manifest).
pub(crate) fn pick() -> Option<Scan> {
    if eidos_frame::rvv::available() {
        Some(Scan::Lanes)
    } else if eidos_frame::rvv::zbb() {
        Some(Scan::Words)
    } else {
        None
    }
}

/// The next run of non-zero bytes of `row[..width]` at or after `x`, as
/// `(start, end)` with `end` exclusive.
pub(crate) fn next_foreground_run(
    scan: Scan,
    row: &[u8],
    x: usize,
    width: usize,
) -> Option<(usize, usize)> {
    let width = width.min(row.len());
    if x >= width {
        return None;
    }
    let row = &row[..width];
    let start = x + first_byte(scan, &row[x..], false)?;
    let end = first_byte(scan, &row[start..], true).map_or(width, |n| start + n);
    Some((start, end))
}

/// The first byte of `values` that is non-zero (`zero`: that is zero).
fn first_byte(scan: Scan, values: &[u8], zero: bool) -> Option<usize> {
    match scan {
        // SAFETY: `pick` returns a form only where its extension is present.
        Scan::Lanes => unsafe { first_byte_lanes(values, zero) },
        Scan::Words => unsafe { first_byte_words(values, zero) },
    }
}

/// # Safety
/// The core implements V.
unsafe fn first_byte_lanes(values: &[u8], zero: bool) -> Option<usize> {
    let n = values.len();
    if n == 0 {
        return None;
    }
    let found: isize;
    if zero {
        asm!(
            ".option push",
            ".option arch, +v",
            "mv {done}, zero",
            "1:",
            "vsetvli {vl}, {rest}, e8, m8, ta, ma",
            "vle8.v v8, ({p})",
            "vmseq.vi v0, v8, 0",
            "vfirst.m {at}, v0",
            "bgez {at}, 2f",
            "add {p}, {p}, {vl}",
            "add {done}, {done}, {vl}",
            "sub {rest}, {rest}, {vl}",
            "bnez {rest}, 1b",
            "li {done}, -1",
            "j 3f",
            "2:",
            "add {done}, {done}, {at}",
            "3:",
            ".option pop",
            vl = out(reg) _,
            at = out(reg) _,
            done = out(reg) found,
            rest = inout(reg) n => _,
            p = inout(reg) values.as_ptr() => _,
            out("v0") _,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _,
            out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            options(nostack, readonly),
        );
    } else {
        asm!(
            ".option push",
            ".option arch, +v",
            "mv {done}, zero",
            "1:",
            "vsetvli {vl}, {rest}, e8, m8, ta, ma",
            "vle8.v v8, ({p})",
            "vmsne.vi v0, v8, 0",
            "vfirst.m {at}, v0",
            "bgez {at}, 2f",
            "add {p}, {p}, {vl}",
            "add {done}, {done}, {vl}",
            "sub {rest}, {rest}, {vl}",
            "bnez {rest}, 1b",
            "li {done}, -1",
            "j 3f",
            "2:",
            "add {done}, {done}, {at}",
            "3:",
            ".option pop",
            vl = out(reg) _,
            at = out(reg) _,
            done = out(reg) found,
            rest = inout(reg) n => _,
            p = inout(reg) values.as_ptr() => _,
            out("v0") _,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _,
            out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            options(nostack, readonly),
        );
    }
    usize::try_from(found).ok()
}

/// `0xff` in each byte of `word` that is non-zero, `0` elsewhere (Zbb
/// `orc.b`).
#[inline(always)]
unsafe fn orc_b(word: u64) -> u64 {
    let out: u64;
    asm!(
        ".option push",
        ".option arch, +zbb",
        "orc.b {out}, {word}",
        ".option pop",
        out = lateout(reg) out,
        word = in(reg) word,
        options(pure, nomem, nostack),
    );
    out
}

/// # Safety
/// The core implements Zbb.
#[target_feature(enable = "zbb")]
unsafe fn first_byte_words(values: &[u8], zero: bool) -> Option<usize> {
    let flip = if zero { u64::MAX } else { 0 };
    let (words, tail) = values.as_chunks::<8>();
    for (index, word) in words.iter().enumerate() {
        let bytes = orc_b(u64::from_le_bytes(*word)) ^ flip;
        if bytes != 0 {
            return Some(index * 8 + (bytes.trailing_zeros() / 8) as usize);
        }
    }
    let start = values.len() - tail.len();
    tail.iter()
        .position(|&byte| (byte == 0) == zero)
        .map(|offset| start + offset)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scalar(row: &[u8], mut x: usize, width: usize) -> Option<(usize, usize)> {
        let width = width.min(row.len());
        while x < width && row[x] == 0 {
            x += 1;
        }
        if x >= width {
            return None;
        }
        let start = x;
        while x < width && row[x] != 0 {
            x += 1;
        }
        Some((start, x))
    }

    fn check(scan: Scan) {
        let mut seed = 0x2468_ace0_1357_9bdfu64;
        for width in (0..140).chain([255, 256, 257, 640, 1281]) {
            for density in 0..5u64 {
                let row: Vec<u8> = (0..width + 3)
                    .map(|_| {
                        seed ^= seed << 13;
                        seed ^= seed >> 7;
                        seed ^= seed << 17;
                        match density {
                            0 => 0,
                            1 => 1 + (seed % 255) as u8,
                            _ => {
                                if seed % 8 < density * 2 {
                                    seed as u8 | 1
                                } else {
                                    0
                                }
                            }
                        }
                    })
                    .collect();
                for x in 0..=width {
                    assert_eq!(
                        next_foreground_run(scan, &row, x, width),
                        scalar(&row, x, width),
                        "width {width} density {density} x {x}"
                    );
                }
            }
        }
    }

    /// The ops whose labelling scan is this run scan (`connected_components`
    /// and `remove_small_noise` label through the run-length rows).
    const OPS: [&str; 6] = [
        "eidos.mask.connected_components",
        "eidos.mask.remove_small_noise",
        "eidos.mask.component_stats_run_length",
        "eidos.mask.component_stats_run_length_release_workspace",
        "eidos.mask.component_stats_block2x2_run_length",
        "eidos.mask.component_stats_quad_like_candidates",
    ];

    fn record(variant: Option<&str>, extensions: &[daedalus_accel::Ext], check: &dyn Fn()) {
        if std::env::var_os("ACCEL_SCALAR_LANE").is_some() {
            return check();
        }
        for op in OPS {
            let mut evidence = daedalus_accel::Evidence::new(op, daedalus_accel::Backend::Rvv)
                .extensions(extensions);
            if let Some(variant) = variant {
                evidence = evidence.variant(variant);
            }
            let recorded = daedalus_accel::conform_with(evidence, || {
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(check))
                    .map_err(|_| std::string::String::from("runs differ from the scalar scan"))
            });
            if !recorded {
                check();
            }
        }
    }

    /// The RVV run scan against the scalar byte walk.
    #[test]
    fn rvv_foreground_runs_match_the_scalar_scan() {
        record(None, &[], &|| {
            if eidos_frame::rvv::available() {
                check(Scan::Lanes);
            }
        });
    }

    /// The Zbb word scan against the scalar byte walk.
    #[test]
    fn zbb_foreground_runs_match_the_scalar_scan() {
        if !eidos_frame::rvv::zbb() {
            return;
        }
        record(Some("zbb"), &[daedalus_accel::Ext::Zbb], &|| {
            check(Scan::Words)
        });
    }
}
