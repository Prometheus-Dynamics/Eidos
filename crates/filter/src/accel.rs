//! Conformance evidence for the shared acceleration inventory: the helpers
//! of `eidos-accel-conform`.

#[allow(unused_imports)]
pub(crate) use eidos_accel_conform::*;

/// [`conform_scalar`] for a test whose filter dispatches to the NEON row
/// kernels in a `neon` build: there the same check records each of `ops` on
/// this target's NEON backend (neon64 on aarch64, neon32 on armv7).
#[allow(dead_code)]
pub(crate) fn conform_scalar_and_neon(ops: &[&str], check: impl Fn()) {
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    if !scalar_lane() {
        let backend = if cfg!(target_arch = "aarch64") {
            daedalus_accel::Backend::Neon64
        } else {
            daedalus_accel::Backend::Neon32
        };
        let pairs: std::vec::Vec<(&str, daedalus_accel::Backend)> =
            ops.iter().map(|&op| (op, backend)).collect();
        return conform_pairs(&pairs, &check);
    }
    conform_scalar(ops, check);
}
