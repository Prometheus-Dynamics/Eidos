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

/// Runs `check` (an x86 AVX2 kernel against the scalar code) as the AVX2
/// evidence of each of `ops` (scalar in the scalar lane).
pub fn conform_x86(ops: &[&str], check: impl Fn()) {
    let pairs: Vec<(&str, Backend)> = ops.iter().map(|&op| (op, Backend::X86Avx2)).collect();
    conform_pairs(&pairs, &check);
}

/// An in-order Arm core whose tuned variants record their own evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InOrderCore {
    A53,
    A55,
}

/// [`conform`] for an in-order Cortex-A53 or A55 variant: on `core` (the core
/// this process's arm core detection found; `None` for any other) the check
/// records variant `a53`, or `a55` with `a55_extensions`, on NEON64. The
/// kernels run on any aarch64 core, so the records come from the `-cpu`
/// lanes; on every other core it runs as a plain test.
pub fn conform_in_order(
    op: &str,
    core: Option<InOrderCore>,
    a55_extensions: &[Ext],
    check: impl Fn(),
) {
    let (variant, extensions) = match core {
        Some(InOrderCore::A53) => ("a53", &[][..]),
        Some(InOrderCore::A55) => ("a55", a55_extensions),
        None => return check(),
    };
    record_variant(op, Backend::Neon64, variant, extensions, check);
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
