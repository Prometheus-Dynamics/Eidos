mod frame_difference;
pub(crate) use frame_difference::*;
mod pair_rows;
pub(crate) use pair_rows::*;
mod hysteresis;
pub(crate) use hysteresis::*;
mod utils;
pub(crate) use crate::{
    DifferenceMode, EidosResult, FrameDifferenceConfig, MotionCleanupConfig,
    ThresholdDifferenceConfig,
};
pub(crate) use eidos_core::{EidosError, FourCc};
pub(crate) use eidos_frame::{LumaRow, LumaRows, LumaSourceKind};
pub(crate) use utils::*;
