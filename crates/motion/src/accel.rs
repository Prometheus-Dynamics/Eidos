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
