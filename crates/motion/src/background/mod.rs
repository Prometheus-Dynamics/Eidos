use crate::{
    BackgroundConfidence, BackgroundModelBoundary, BackgroundShadowPolicy, BackgroundUpdatePolicy,
    EidosResult, RunningAverageBackground, RunningAverageBackgroundArgs,
    RunningAverageBackgroundConfig, RunningVarianceBackground, RunningVarianceBackgroundArgs,
    RunningVarianceBackgroundConfig,
};
use eidos_core::EidosError;
use eidos_frame::{
    LumaRows, LumaSourceKind, PackedChannels, luma_source, validate_no_alias_if_required,
    validate_same_dimensions, validate_writable,
};

use crate::validation::validate_motion_dst;

mod baseline;
mod policies;
mod running_average;
mod running_variance;

pub use policies::background_model_boundaries;
