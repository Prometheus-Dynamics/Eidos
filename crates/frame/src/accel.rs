//! Conformance evidence for the shared acceleration inventory.

/// Runs `check` (a test comparing a backend kernel with its scalar
/// reference) and, when this process runs `backend`, records the result for
/// `op` through `daedalus_accel::conform` (with `ACCEL_RESULTS_DIR` set, as
/// in `scripts/ci-accel.sh`). Otherwise `check` runs as a plain test.
///
/// In the scalar lane (`ACCEL_SCALAR_LANE` set by `scripts/ci-accel.sh`, a
/// build with no backend feature) every backend kernel route falls back to
/// scalar, so the check records `op` on the scalar backend instead: the
/// scalar route against the test's oracle.
#[allow(dead_code)] // only the backend kernel tests call it, and not in every build
pub(crate) fn conform(op: &str, backend: daedalus_accel::Backend, check: impl Fn()) {
    let backend = if scalar_lane() {
        daedalus_accel::Backend::Scalar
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
/// inside each pair's record.
#[allow(dead_code)]
pub(crate) fn conform_all(pairs: &[(&str, daedalus_accel::Backend)], check: impl Fn()) {
    if scalar_lane() {
        // One scalar record per op.
        let mut ops: std::vec::Vec<(&str, daedalus_accel::Backend)> = std::vec::Vec::new();
        for &(op, _) in pairs {
            if !ops.iter().any(|&(seen, _)| seen == op) {
                ops.push((op, daedalus_accel::Backend::Scalar));
            }
        }
        return conform_pairs(&ops, &check);
    }
    conform_pairs(pairs, &check);
}

/// Runs `check` (a test comparing ops with an oracle) and, in the scalar
/// lane, records it as the scalar evidence of each of `ops`. Elsewhere it
/// runs as a plain test: the backend kernels record through their own tests.
#[allow(dead_code)]
pub(crate) fn conform_scalar(ops: &[&str], check: impl Fn()) {
    if !scalar_lane() {
        return check();
    }
    let pairs: std::vec::Vec<(&str, daedalus_accel::Backend)> = ops
        .iter()
        .map(|&op| (op, daedalus_accel::Backend::Scalar))
        .collect();
    conform_pairs(&pairs, &check);
}

/// [`conform_scalar`] for a test whose functions dispatch to the NEON row
/// kernels in a `neon` build: there the same check records each of `ops` on
/// this target's NEON backend (neon64 on aarch64, neon32 on armv7).
#[allow(dead_code)]
pub(crate) fn conform_scalar_and_neon(ops: &[&str], check: impl Fn()) {
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    if !scalar_lane() {
        let pairs: std::vec::Vec<(&str, daedalus_accel::Backend)> =
            ops.iter().map(|&op| (op, neon_backend())).collect();
        return conform_pairs(&pairs, &check);
    }
    conform_scalar(ops, check);
}

/// This target's NEON backend.
#[allow(dead_code)]
pub(crate) fn neon_backend() -> daedalus_accel::Backend {
    if cfg!(target_arch = "aarch64") {
        daedalus_accel::Backend::Neon64
    } else {
        daedalus_accel::Backend::Neon32
    }
}

/// Whether this process is the scalar lane of `scripts/ci-accel.sh`.
#[allow(dead_code)]
fn scalar_lane() -> bool {
    std::env::var_os("ACCEL_SCALAR_LANE").is_some()
}

fn conform_pairs(pairs: &[(&str, daedalus_accel::Backend)], check: &dyn Fn()) {
    match pairs.split_first() {
        None => check(),
        Some((&(op, backend), rest)) => conform(op, backend, || conform_pairs(rest, check)),
    }
}
