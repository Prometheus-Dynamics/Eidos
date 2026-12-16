//! Conformance evidence for the shared acceleration inventory: the test
//! helpers every Eidos crate's backend kernel tests record through. A crate
//! uses them as `crate::accel` (`pub(crate) use eidos_accel_conform::*;`),
//! a dev-dependency only.
//!
//! A check is a test comparing a backend kernel with its scalar reference
//! (or ops with an oracle). With `ACCEL_RESULTS_DIR` set, as in
//! `scripts/ci-accel.sh`, its result is recorded through
//! `daedalus_accel::conform`; otherwise it runs as a plain test. In the
//! scalar lane (`ACCEL_SCALAR_LANE`, a build with no backend feature) every
//! backend kernel route falls back to scalar, so a check records on the
//! scalar backend instead: the scalar route against the test's oracle.

use daedalus_accel::{Backend, Evidence, Ext};

/// Runs `check` and, when this process runs `backend`, records the result
/// for `op` (on the scalar backend in the scalar lane).
pub fn conform(op: &str, backend: Backend, check: impl Fn()) {
    if backend == Backend::Neon64
        && !scalar_lane()
        && let Some(extensions) = in_order_lane()
    {
        return record_variant(op, backend, IN_ORDER, extensions, check);
    }
    let backend = if scalar_lane() {
        Backend::Scalar
    } else {
        backend
    };
    let recorded = daedalus_accel::conform(op, backend, || {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(&check)).is_ok()
    });
    if !recorded {
        check();
    }
}

/// [`conform`] for every (op, backend) pair a test covers: `check` runs once,
/// inside each pair's record. The scalar lane records each op once.
pub fn conform_all(pairs: &[(&str, Backend)], check: impl Fn()) {
    if scalar_lane() {
        let mut ops: Vec<(&str, Backend)> = Vec::new();
        for &(op, _) in pairs {
            if !ops.iter().any(|&(seen, _)| seen == op) {
                ops.push((op, Backend::Scalar));
            }
        }
        return conform_pairs(&ops, &check);
    }
    conform_pairs(pairs, &check);
}

/// Runs `check` and, in the scalar lane, records it as the scalar evidence
/// of each of `ops`. Elsewhere it runs as a plain test: the backend kernels
/// record through their own tests.
pub fn conform_scalar(ops: &[&str], check: impl Fn()) {
    if !scalar_lane() {
        return check();
    }
    let pairs: Vec<(&str, Backend)> = ops.iter().map(|&op| (op, Backend::Scalar)).collect();
    conform_pairs(&pairs, &check);
}

/// Runs `check` (an RVV kernel against the scalar code) as the RVV evidence
/// of each of `ops` (scalar in the scalar lane).
pub fn conform_rvv(ops: &[&str], check: impl Fn()) {
    let pairs: Vec<(&str, Backend)> = ops.iter().map(|&op| (op, Backend::Rvv)).collect();
    conform_pairs(&pairs, &check);
}

/// Runs `check` (a NEON kernel against the scalar code) as the NEON64
/// evidence of each of `ops` (scalar in the scalar lane).
pub fn conform_neon(ops: &[&str], check: impl Fn()) {
    let pairs: Vec<(&str, Backend)> = ops.iter().map(|&op| (op, Backend::Neon64)).collect();
    conform_pairs(&pairs, &check);
}

/// This target's NEON backend (`Neon64` on aarch64, `Neon32` on 32-bit arm).
pub fn neon_backend() -> Backend {
    if cfg!(target_arch = "aarch64") {
        Backend::Neon64
    } else {
        Backend::Neon32
    }
}

/// [`conform_scalar`] when `neon_enabled` is false (or outside NEON targets /
/// in the scalar lane), otherwise records each of `ops` on [`neon_backend`].
pub fn conform_scalar_or_neon(ops: &[&str], neon_enabled: bool, check: impl Fn()) {
    if neon_enabled
        && cfg!(any(
            target_arch = "aarch64",
            all(target_arch = "arm", target_os = "linux")
        ))
        && !scalar_lane()
    {
        let backend = neon_backend();
        let pairs: Vec<(&str, Backend)> = ops.iter().map(|&op| (op, backend)).collect();
        return conform_pairs(&pairs, &check);
    }
    conform_scalar(ops, check);
}

/// Runs `check` (an x86 AVX2 kernel against the scalar code) as the AVX2
/// evidence of each of `ops` (scalar in the scalar lane).
pub fn conform_x86(ops: &[&str], check: impl Fn()) {
    let pairs: Vec<(&str, Backend)> = ops.iter().map(|&op| (op, Backend::X86Avx2)).collect();
    conform_pairs(&pairs, &check);
}

/// The registry variant of the in-order core class's kernels (their own
/// matrix column, `neon64[inorder]`; `eidos_frame::arm_core::CoreClass`).
pub const IN_ORDER: &str = "inorder";

/// The in-order lanes of `scripts/ci-accel.sh` (qemu `-cpu cortex-a53` /
/// `cortex-a55`) set `ACCEL_CORE_CLASS` to `inorder` (`inorder+dotprod` on
/// the A55, whose core has dot products): there every NEON kernel that runs
/// is the in-order class's kernel, so [`conform`] records its NEON64 checks
/// as that variant, `neon64[inorder]`. The dot products are not added to the
/// record: the shared default kernels do not use them, and a variant that
/// does names them itself (`conform_variant`). `None` elsewhere.
fn in_order_lane() -> Option<&'static [Ext]> {
    match std::env::var("ACCEL_CORE_CLASS").ok()?.as_str() {
        "inorder" | "inorder+dotprod" => Some(&[]),
        _ => None,
    }
}

/// Runs `check` (a runtime-picked variant against the scalar code) and,
/// where the variant runs in this process (`runs`), records it as the
/// evidence of `op` on `backend` with `variant` and `extensions`. Elsewhere
/// (or in the scalar lane) it runs as a plain test.
pub fn conform_variant(
    op: &str,
    backend: Backend,
    variant: &str,
    extensions: &[Ext],
    runs: bool,
    check: impl Fn(),
) {
    if !runs || scalar_lane() {
        return check();
    }
    record_variant(op, backend, variant, extensions, check);
}

fn record_variant(op: &str, backend: Backend, variant: &str, extensions: &[Ext], check: impl Fn()) {
    let recorded = daedalus_accel::conform_with(
        Evidence::new(op, backend)
            .variant(variant)
            .extensions(extensions),
        || {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(&check))
                .map_err(|_| String::from("output differs from scalar"))
        },
    );
    if !recorded {
        check();
    }
}

/// Whether this process is the scalar lane of `scripts/ci-accel.sh`.
pub fn scalar_lane() -> bool {
    std::env::var_os("ACCEL_SCALAR_LANE").is_some()
}

/// Records `check` under each pair in turn, nested, so it runs once.
pub fn conform_pairs(pairs: &[(&str, Backend)], check: &dyn Fn()) {
    match pairs.split_first() {
        None => check(),
        Some((&(op, backend), rest)) => conform(op, backend, || conform_pairs(rest, check)),
    }
}

/// Whether the host CPU has AVX2, detected at run time (this crate always
/// has `std`). A crate built without `std` sees only the target's
/// compile-time x86 features (`eidos_core::x86_feature_detected!`, see
/// docs/portability.md), so its x86 kernel tests would never reach the AVX2
/// kernels on a plain `x86_64` target; their test builds ask the host
/// through this instead. With `std` both give the same answer.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub fn host_x86_avx2() -> bool {
    std::is_x86_feature_detected!("avx2")
}

/// [`host_x86_avx2`] for SSSE3.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub fn host_x86_ssse3() -> bool {
    std::is_x86_feature_detected!("ssse3")
}

/// [`host_x86_avx2`] for SSE4.1.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub fn host_x86_sse41() -> bool {
    std::is_x86_feature_detected!("sse4.1")
}
