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

/// [`conform`] for every (op, backend) pair a test covers: `check` runs once,
/// inside each pair's record.
#[allow(dead_code)]
pub(crate) fn conform_all(pairs: &[(&str, daedalus_accel::Backend)], check: impl Fn()) {
    conform_pairs(pairs, &check);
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
