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

/// [`conform_scalar`] for ops whose NEON kernel is the scalar code as the
/// compiler vectorizes it (`neon_compiler` in `docs/accel/eidos-ops.toml`):
/// in an aarch64 `neon` build the same check records each of `ops` on the
/// neon64 backend (the asm check of `scripts/ci-accel.sh` confirms the
/// vector code).
#[allow(dead_code)]
pub(crate) fn conform_scalar_and_compiler_neon(ops: &[&str], check: impl Fn()) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if !scalar_lane() {
        let pairs: std::vec::Vec<(&str, daedalus_accel::Backend)> = ops
            .iter()
            .map(|&op| (op, daedalus_accel::Backend::Neon64))
            .collect();
        return conform_pairs(&pairs, &check);
    }
    conform_scalar(ops, check);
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

/// [`conform`] for an in-order Cortex-A53 or A55 variant. The check records
/// the variant this process's arm core selects (`a53` or `a55`, with the
/// extensions `a55_extensions` for A55; the kernels run on any aarch64 core,
/// so the records come from the `-cpu` lanes), and runs as a plain test on
/// every other core.
#[allow(dead_code)]
pub(crate) fn conform_in_order(op: &str, a55_extensions: &[daedalus_accel::Ext], check: impl Fn()) {
    let (variant, extensions) = match eidos_frame::arm_core::arm_core() {
        eidos_frame::arm_core::ArmCore::A53 => ("a53", &[][..]),
        eidos_frame::arm_core::ArmCore::A55 => ("a55", a55_extensions),
        _ => return check(),
    };
    let recorded = daedalus_accel::conform_with(
        daedalus_accel::Evidence::new(op, daedalus_accel::Backend::Neon64)
            .variant(variant)
            .extensions(extensions),
        || {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(&check))
                .map_err(|_| "output differs from scalar".to_string())
        },
    );
    if !recorded {
        check();
    }
}

/// Runs `check` (a test comparing a runtime-picked variant with the scalar
/// code) and, where the variant runs in this process (`runs`), records it
/// as the evidence of `op` on `backend` with `variant` and `extensions`.
/// Elsewhere (or in the scalar lane) it runs as a plain test.
#[allow(dead_code)]
pub(crate) fn conform_variant(
    op: &str,
    backend: daedalus_accel::Backend,
    variant: &str,
    extensions: &[daedalus_accel::Ext],
    runs: bool,
    check: impl Fn(),
) {
    if !runs || scalar_lane() {
        return check();
    }
    let recorded = daedalus_accel::conform_with(
        daedalus_accel::Evidence::new(op, backend)
            .variant(variant)
            .extensions(extensions),
        || {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(&check))
                .map_err(|_| std::string::String::from("output differs from scalar"))
        },
    );
    if !recorded {
        check();
    }
}
