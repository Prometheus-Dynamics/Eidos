//! Conformance evidence for the shared acceleration inventory.

/// Runs `check` (a test comparing ops with an oracle) and, in the scalar
/// lane (`ACCEL_SCALAR_LANE` set by `scripts/ci-accel.sh`, with
/// `ACCEL_RESULTS_DIR`), records it as the scalar evidence of each of
/// `ops` through `daedalus_accel::conform`. Elsewhere it runs as a plain
/// test.
#[allow(dead_code)]
pub(crate) fn conform_scalar(ops: &[&str], check: impl Fn()) {
    if std::env::var_os("ACCEL_SCALAR_LANE").is_none() {
        return check();
    }
    let pairs: std::vec::Vec<(&str, daedalus_accel::Backend)> = ops
        .iter()
        .map(|&op| (op, daedalus_accel::Backend::Scalar))
        .collect();
    conform_with(&pairs, &check);
}

/// Runs `check` (a test comparing an RVV kernel with the scalar code) and
/// records it as the RVV evidence of each of `ops`; in the scalar lane it
/// records them on the scalar backend.
#[allow(dead_code)]
pub(crate) fn conform_rvv(ops: &[&str], check: impl Fn()) {
    let backend = if std::env::var_os("ACCEL_SCALAR_LANE").is_some() {
        daedalus_accel::Backend::Scalar
    } else {
        daedalus_accel::Backend::Rvv
    };
    let pairs: std::vec::Vec<(&str, daedalus_accel::Backend)> =
        ops.iter().map(|&op| (op, backend)).collect();
    conform_with(&pairs, &check);
}

/// Runs `check` (a test comparing a NEON kernel with the scalar code) and
/// records it as the NEON64 evidence of each of `ops`; in the scalar lane
/// it records them on the scalar backend.
#[allow(dead_code)]
pub(crate) fn conform_neon(ops: &[&str], check: impl Fn()) {
    let backend = if std::env::var_os("ACCEL_SCALAR_LANE").is_some() {
        daedalus_accel::Backend::Scalar
    } else {
        daedalus_accel::Backend::Neon64
    };
    let pairs: std::vec::Vec<(&str, daedalus_accel::Backend)> =
        ops.iter().map(|&op| (op, backend)).collect();
    conform_with(&pairs, &check);
}

/// Runs `check` (a test comparing an x86 AVX2 kernel with the scalar
/// code) and records it as the AVX2 evidence of each of `ops`; in the
/// scalar lane it records them on the scalar backend.
#[cfg(all(feature = "x86", target_arch = "x86_64"))]
#[allow(dead_code)]
pub(crate) fn conform_x86(ops: &[&str], check: impl Fn()) {
    let backend = if std::env::var_os("ACCEL_SCALAR_LANE").is_some() {
        daedalus_accel::Backend::Scalar
    } else {
        daedalus_accel::Backend::X86Avx2
    };
    let pairs: std::vec::Vec<(&str, daedalus_accel::Backend)> =
        ops.iter().map(|&op| (op, backend)).collect();
    conform_with(&pairs, &check);
}

fn conform_with(pairs: &[(&str, daedalus_accel::Backend)], check: &dyn Fn()) {
    match pairs.split_first() {
        None => check(),
        Some((&(op, backend), rest)) => {
            let recorded = daedalus_accel::conform(op, backend, || {
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| conform_with(rest, check)))
                    .is_ok()
            });
            if !recorded {
                conform_with(rest, check);
            }
        }
    }
}
