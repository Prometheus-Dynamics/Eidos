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
    conform_pairs(ops, &check);
}

fn conform_pairs(ops: &[&str], check: &dyn Fn()) {
    match ops.split_first() {
        None => check(),
        Some((&op, rest)) => {
            let recorded = daedalus_accel::conform(op, daedalus_accel::Backend::Scalar, || {
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    conform_pairs(rest, check)
                }))
                .is_ok()
            });
            if !recorded {
                conform_pairs(rest, check);
            }
        }
    }
}
