mod frame_difference;
pub(crate) use frame_difference::*;
mod roi_abs_diff;
pub(crate) use roi_abs_diff::*;
mod hysteresis;
pub(crate) use hysteresis::*;
mod utils;
pub(crate) use crate::{
    DifferenceMode, EidosResult, FrameDifferenceConfig, MotionCleanupConfig,
    ThresholdDifferenceConfig,
};
pub(crate) use eidos_core::{EidosError, FourCc};
pub(crate) use eidos_frame::{
    LumaDifferenceMode, LumaRow, LumaRows, LumaSourceKind, PackedChannels,
};
pub(crate) use utils::*;
