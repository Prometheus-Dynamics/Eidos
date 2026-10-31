//! Conformance evidence for the shared acceleration inventory.

/// Runs `check` (a test comparing a backend kernel with its scalar
/// reference) and, when this process runs `backend`, records the result for
/// `op` through `daedalus_accel::conform` (with `ACCEL_RESULTS_DIR` set, as
/// in `scripts/ci-accel.sh`). Otherwise `check` runs as a plain test.
#[allow(dead_code)] // only the backend kernel tests call it, and not in every build
pub(crate) fn conform(op: &str, backend: daedalus_accel::Backend, check: impl Fn()) {
    let recorded = daedalus_accel::conform(op, backend, || {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(&check)).is_ok()
    });
    if !recorded {
        check();
    }
}
