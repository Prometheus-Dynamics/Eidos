//! Conformance evidence for the shared acceleration inventory: the helpers
//! of `eidos-accel-conform`.

#[allow(unused_imports)]
pub(crate) use eidos_accel_conform::*;

/// [`eidos_accel_conform::conform_in_order`] on the core this process runs.
#[allow(dead_code)]
pub(crate) fn conform_in_order(op: &str, a55_extensions: &[daedalus_accel::Ext], check: impl Fn()) {
    let core = match eidos_frame::arm_core::arm_core() {
        eidos_frame::arm_core::ArmCore::A53 => Some(InOrderCore::A53),
        eidos_frame::arm_core::ArmCore::A55 => Some(InOrderCore::A55),
        _ => None,
    };
    eidos_accel_conform::conform_in_order(op, core, a55_extensions, check);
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
