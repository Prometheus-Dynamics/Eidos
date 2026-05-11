use crate::{
    EidosResult, GrayscaleArithmetic, GrayscaleArithmeticArgs, GrayscaleArithmeticConfig,
    GrayscaleArithmeticOp, HitOrMiss, HitOrMissArgs, HitOrMissKernel, HitOrMissValue,
    InvertMaskArgs, MaskCombine, MaskCombineArgs, MaskCombineOp, MaskCopy, MaskCopyArgs, MaskFill,
    MaskFillArgs, MaskSparseApply, MaskSparseApplyArgs, MorphologicalReconstruction,
    MorphologicalReconstructionArgs, Morphology, MorphologyArgs, MorphologyConfig,
    MorphologyKernel, MorphologyKernelConfig, MorphologyOp,
};
use eidos_core::{EidosError, MaskFrame};
use eidos_frame::{
    LumaPolicy, LumaSourceKind, PackedChannels, allocate_mask_like, luma_source, validate_mask_dst,
    validate_no_alias_if_required, validate_same_dimensions, validate_writable,
};

mod basic;
mod combine;
mod grayscale_arithmetic;
mod hit_or_miss;
mod kernels;
mod morphology;
mod reconstruction;

pub(crate) use kernels::morphology_erode_rect3x3_single_with_any;

pub use basic::InvertMask;
