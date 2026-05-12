use crate::validation::validate_luma_dst;
use crate::{
    ApplyLut, ContrastStretch, ContrastStretchConfig, EidosResult, EqualizeHistogram, GammaConfig,
    GammaCorrection, HighBoostConfig, HighBoostSharpen, LumaInPlaceArgs, LutArgs, MinMaxNormalize,
    UnsharpMask, UnsharpMaskConfig,
};
use eidos_core::EidosError;
use eidos_frame::validate_writable;

mod baseline;
mod contrast;
mod equalize;
mod gamma;
mod high_boost;
mod lut;
mod normalize;
mod unsharp;
