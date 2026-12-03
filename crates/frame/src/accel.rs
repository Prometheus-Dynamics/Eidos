//! Conformance evidence for the shared acceleration inventory: the helpers
//! of `eidos-accel-conform`.

#[allow(unused_imports)]
pub(crate) use eidos_accel_conform::*;

/// [`conform_scalar`] for a test whose functions dispatch to the NEON row
/// kernels in a `neon` build: there the same check records each of `ops` on
/// this target's NEON backend (neon64 on aarch64, neon32 on armv7).
#[allow(dead_code)]
pub(crate) fn conform_scalar_and_neon(ops: &[&str], check: impl Fn()) {
    conform_scalar_or_neon(ops, cfg!(feature = "neon"), check);
}
