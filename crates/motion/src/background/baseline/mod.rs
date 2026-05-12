mod model;
pub(crate) use model::*;
mod average_variance;
pub(crate) use average_variance::*;
mod policies;
pub(crate) use crate::{
    BackgroundShadowPolicy, BackgroundUpdatePolicy, EidosResult, RunningAverageBackgroundConfig,
    RunningVarianceBackgroundConfig,
};
pub(crate) use eidos_core::EidosError;
pub(crate) use eidos_frame::{LumaRows, LumaSourceKind, PackedChannels};
pub(crate) use policies::*;
