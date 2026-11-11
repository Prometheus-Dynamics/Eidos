//! Conformance evidence for the shared acceleration inventory: the helpers
//! of `eidos-accel-conform`.

#[allow(unused_imports)]
pub(crate) use eidos_accel_conform::*;

/// Runs `check` with the core class forced in order on this thread (dot
/// products shown when `dotprod` and the CPU has them;
/// `eidos_frame::arm_core::with_core_class`) and, in an aarch64 `neon` build where the
/// variant runs (the CPU has the dot products asked for), records it as the
/// in-order variant of `op` on NEON64 (`neon64[inorder]`, or
/// `neon64+dotprod[inorder]`). Elsewhere it runs as a plain test.
#[allow(dead_code)]
pub(crate) fn conform_in_order(op: &str, dotprod: bool, check: impl Fn()) {
    use daedalus_accel::{Backend, Ext};
    let runs = cfg!(all(feature = "neon", target_arch = "aarch64"))
        && (!dotprod || eidos_frame::arm_core::dotprod());
    let extensions: &[Ext] = if dotprod { &[Ext::Dotprod] } else { &[] };
    let record = || conform_variant(op, Backend::Neon64, IN_ORDER, extensions, runs, &check);
    #[cfg(feature = "std")]
    {
        eidos_frame::arm_core::with_core_class(
            eidos_frame::arm_core::CoreClass::InOrder,
            dotprod,
            record,
        )
    }
    #[cfg(not(feature = "std"))]
    record()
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
