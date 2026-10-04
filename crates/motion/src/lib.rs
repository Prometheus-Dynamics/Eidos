use eidos_core::EidosError;

pub type EidosResult<T> = Result<T, EidosError>;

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
    flow_magnitude_orientation, plan_dense_block_matching, plan_sparse_lucas_kanade,
    pyramidal_flow_boundary,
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
