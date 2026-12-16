//! Dense depth for Eidos: per-pixel depth from images of known geometry,
//! the first step of dense reconstruction.
//!
//! - [`PlaneSweep`]: multi-view plane-sweep stereo for one moving camera
//!   with known poses, pinhole or fisheye (no rectification): census costs
//!   averaged over the best neighbour views, semi-global aggregation over
//!   the depth planes, sub-plane refinement, and a confidence (cost margin)
//!   and view count per pixel.
//! - [`ConsistencyFilter`]: the multi-view consistency check of depth maps
//!   against each other (the counterpart of the left-right check).
//! - [`StereoSgbm`] and [`StereoBm`]: two-view stereo on rectified pairs
//!   with OpenCV's `StereoSGBM` and `StereoBM` semantics, and
//!   [`RectifiedStereo`], which rectifies a calibrated pair (Bouguet, from
//!   `eidos-calibration`) and turns disparities into depth.
//!
//! Every operation keeps its scratch memory between calls and writes into
//! caller-owned outputs, so a reused operation does not allocate once its
//! buffers have grown to the frame size.
//!
//! Without the default `std` feature the crate is `no_std` + `alloc`.
// Unit tests link std (the harness) while the code under test takes the
// `no_std` paths.
#![cfg_attr(not(any(feature = "std", test)), no_std)]

extern crate alloc;

use eidos_core::EidosError;

pub type EidosResult<T> = Result<T, EidosError>;

#[cfg(test)]
mod accel;
mod census;
mod consistency;
mod depth_map;
mod image;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod points_rvv;
mod prior;
mod rig_overlap;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod rigid_neon;
mod semidense;
mod sgm;
mod stereo;
mod sweep;
mod temporal;
#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
mod vector;
#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
mod warp;

pub use census::MAX_CENSUS_RADIUS;
pub use consistency::{ConsistencyConfig, ConsistencyFilter, PosedDepth};
pub use depth_map::DepthMap;
pub use image::{downsample_half, downsample_halvings, half_calibration, remap_bilinear};
pub use prior::{Plane, PlanePrior, PlanePriorConfig, RansacConfig, fit_planes};
pub use rig_overlap::{RigCameraSpec, RigOverlapConfig, RigOverlapPair, discover_rig_overlaps};
pub use semidense::{SemiDenseConfig, SemiDenseFilter, UpdateReport};
pub use sgm::SgmPaths;
pub use stereo::{
    BmPreFilter, DISP_SCALE, DISP_SHIFT, RectifiedStereo, SgbmMode, StereoBm, StereoBmConfig,
    StereoSgbm, StereoSgbmConfig, disparity_to_depth_map,
};
pub use sweep::{
    CensusCost, CoarseToFine, FamilyCombine, FillReport, MAX_SWEEP_DIRECTIONS, MAX_SWEEP_VIEWS,
    PlaneFill, PlaneFillConfig, PlaneSweep, PlaneSweepConfig, SweepReport, SweepView, plan,
};
pub use temporal::{DepthFilter, DepthFilterConfig};

#[cfg(test)]
mod tests;
