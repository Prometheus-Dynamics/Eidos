//! The fault a node gives for an Eidos error: a stable code per
//! [`EidosError`] variant and a fixed reason, so a host can act on which
//! failure it was (`FaultReport::code`) or show it (`FaultReport::reason`)
//! without the node allocating.
//!
//! The codes are a stable contract: a code keeps its meaning, and a new
//! variant gets a new code. They start at 101 so they never meet the
//! node-specific faults (code 1, a reason of the node's own). A variant
//! that carries a fixed reason (`IncompatibleFrames`, `InvalidFrameDescriptor`,
//! `InvalidOperationPort`) gives that reason; the others give a fixed
//! headline for the variant, and the node's own text, when it has one, goes
//! to the fault detail.

use daedalus_cpu_author::Fault;
use eidos_core::EidosError;

/// `EidosError::InvalidId`.
pub const INVALID_ID: u32 = 101;
/// `EidosError::UnsupportedFormat`.
pub const UNSUPPORTED_FORMAT: u32 = 102;
/// `EidosError::FrameNotReadable`.
pub const FRAME_NOT_READABLE: u32 = 103;
/// `EidosError::FrameNotWritable`.
pub const FRAME_NOT_WRITABLE: u32 = 104;
/// `EidosError::IncompatibleFrames`.
pub const INCOMPATIBLE_FRAMES: u32 = 105;
/// `EidosError::InvalidRasterRole`.
pub const INVALID_RASTER_ROLE: u32 = 106;
/// `EidosError::InvalidFrameDescriptor`.
pub const INVALID_FRAME_DESCRIPTOR: u32 = 107;
/// `EidosError::InvalidFrameLayout`.
pub const INVALID_FRAME_LAYOUT: u32 = 108;
/// `EidosError::InvalidOperationPort`.
pub const INVALID_OPERATION_PORT: u32 = 109;
/// `EidosError::OperationFailed`.
pub const OPERATION_FAILED: u32 = 110;
/// `EidosError::AllocationFailed`.
pub const ALLOCATION_FAILED: u32 = 111;
/// `EidosError::Io`.
pub const IO: u32 = 112;

/// The node fault for `error`: its variant's code and reason.
pub fn fault_of(error: &EidosError) -> Fault {
    let (code, reason) = match error {
        EidosError::InvalidId => (INVALID_ID, "invalid Eidos id"),
        EidosError::UnsupportedFormat { .. } => (UNSUPPORTED_FORMAT, "unsupported frame format"),
        EidosError::FrameNotReadable { .. } => (FRAME_NOT_READABLE, "frame is not host-readable"),
        EidosError::FrameNotWritable { .. } => (FRAME_NOT_WRITABLE, "frame is not writable"),
        EidosError::IncompatibleFrames { reason } => (INCOMPATIBLE_FRAMES, *reason),
        EidosError::InvalidRasterRole { .. } => {
            (INVALID_RASTER_ROLE, "invalid raster role for the format")
        }
        EidosError::InvalidFrameDescriptor { reason } => (INVALID_FRAME_DESCRIPTOR, *reason),
        EidosError::InvalidFrameLayout { .. } => (INVALID_FRAME_LAYOUT, "invalid frame layout"),
        EidosError::InvalidOperationPort { reason } => (INVALID_OPERATION_PORT, *reason),
        EidosError::OperationFailed { .. } => (OPERATION_FAILED, "operation failed"),
        EidosError::AllocationFailed { .. } => (ALLOCATION_FAILED, "allocation failed"),
        EidosError::Io(_) => (IO, "IO error"),
    };
    Fault { code, reason }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eidos_core::{FourCc, FrameMutability, FrameResidency, RasterRole};

    fn every_variant() -> Vec<EidosError> {
        vec![
            EidosError::InvalidId,
            EidosError::UnsupportedFormat {
                fourcc: FourCc::GREY,
            },
            EidosError::FrameNotReadable {
                residency: FrameResidency::Gpu,
            },
            EidosError::FrameNotWritable {
                mutability: FrameMutability::ReadOnly,
            },
            EidosError::IncompatibleFrames {
                reason: "sizes differ",
            },
            EidosError::InvalidRasterRole {
                role: RasterRole::Luma,
                fourcc: FourCc::GREY,
            },
            EidosError::InvalidFrameDescriptor { reason: "no plane" },
            EidosError::InvalidFrameLayout {
                reason: "stride".into(),
            },
            EidosError::InvalidOperationPort { reason: "port 3" },
            EidosError::OperationFailed {
                context: "op".into(),
                reason: "why".into(),
            },
            EidosError::AllocationFailed {
                owner: "o".into(),
                name: "n".into(),
                element_type: "u8".into(),
                elements: 1,
                bytes: 1,
            },
            EidosError::Io(std::io::Error::other("disk")),
        ]
    }

    #[test]
    fn every_variant_has_its_own_code_and_a_reason() {
        let faults: Vec<Fault> = every_variant().iter().map(fault_of).collect();
        let mut codes: Vec<u32> = faults.iter().map(|fault| fault.code).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), faults.len(), "one code per variant");
        assert!(codes.iter().all(|&code| code > 100), "clear of node codes");
        assert!(faults.iter().all(|fault| !fault.reason.is_empty()));
    }

    #[test]
    fn a_fixed_reason_is_passed_through() {
        let fault = fault_of(&EidosError::InvalidFrameDescriptor { reason: "no plane" });
        assert_eq!(
            (fault.code, fault.reason),
            (INVALID_FRAME_DESCRIPTOR, "no plane")
        );
        let other = fault_of(&EidosError::InvalidFrameDescriptor { reason: "odd" });
        assert_ne!(fault.reason, other.reason, "two reasons stay two");
    }
}
