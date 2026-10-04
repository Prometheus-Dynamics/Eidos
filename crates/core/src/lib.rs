//! Shared contracts for Eidos crates.
//!
//! This crate owns cross-crate value types, frame aliases re-exported from
//! Styx, semantic raster wrappers, and common error/report metadata. It should
//! not own image-processing algorithms, detector orchestration, codec loading,
//! or facade policy.

pub use styx_core::{
    buffer::{
        BufferPool, CpuAccess, ExternalBacking, FrameAllocation, FrameLease, FrameLeaseDescriptor,
        FrameMeta, FrameMutability, FramePlaneDescriptor, FramePlaneShape, FrameResidency,
        FrameValidationError, Plane, PlaneLayout, PlaneMut, VisibleRow, VisibleRowMut, VisibleRows,
        VisibleRowsMut, plane_layout_from_dims, plane_layout_with_stride,
    },
    format::{
        BitDepth, Channel, ChromaSubsampling, ColorSpace, FourCc, FrameLayoutInfo,
        FrameStorageKind, MediaFormat, PackedChannelOrder, PackedPixelSchema, PlaneSchema,
        Resolution,
    },
};

mod features;
mod metrics;
mod values;

pub use features::*;
pub use metrics::*;
pub use values::*;

pub type EidosResult<T> = Result<T, EidosError>;

#[cfg(test)]
mod tests;
