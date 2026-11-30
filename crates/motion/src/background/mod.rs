use crate::{
    BackgroundConfidence, BackgroundModelBoundary, RunningAverageBackground,
    RunningAverageBackgroundArgs, RunningAverageBackgroundConfig, RunningVarianceBackground,
    RunningVarianceBackgroundArgs, RunningVarianceBackgroundConfig,
};
use eidos_frame::{
    luma_source_ref, validate_no_alias_if_required_ref, validate_same_dimensions_ref,
    validate_writable,
};

use crate::validation::validate_motion_dst;

mod baseline;
mod policies;
mod running_average;
mod running_variance;

pub use policies::background_model_boundaries;
pub(crate) use running_average::background_path;
