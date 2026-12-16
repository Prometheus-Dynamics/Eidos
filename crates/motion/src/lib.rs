//! Frame difference and motion operations for Eidos.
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
mod background;
pub mod catalog;
mod difference;
mod flow;
mod highlight;
mod lanes;
mod luma_pair;
mod scene;
mod summary;
mod types;
mod validation;

pub use background::background_model_boundaries;
pub use flow::{
    dense_block_matching, flow_magnitude_orientation, plan_dense_block_matching,
    plan_sparse_lucas_kanade, pyramidal_flow_boundary, track_sparse_lucas_kanade,
};
pub use highlight::draw_blend_alignment;
pub use scene::{report_scene_change, score_scene_change};
pub use summary::{
    merge_motion_regions, merge_motion_regions_into, motion_region_lifecycle_defaults,
    motion_regions, motion_regions_into, summarize_motion_energy, update_motion_region_lifecycle,
    update_motion_region_lifecycle_with_workspace,
};
pub use types::*;

#[cfg(test)]
mod tests;
