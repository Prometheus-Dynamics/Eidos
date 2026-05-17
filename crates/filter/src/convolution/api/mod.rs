pub(crate) use super::*;
pub(crate) use crate::{
    ConvolutionConfig, ConvolveLuma, ConvolveLumaF32, EidosResult, F32KernelConfig, F32KernelPlan,
    FrameToFrameArgs, KernelNormalization,
};
pub(crate) use eidos_core::EidosError;
pub(crate) use eidos_frame::{
    LumaPolicy, LumaRow, LumaRows, LumaSourceKind, PackedChannels, luma_source,
    validate_no_alias_if_required, validate_same_dimensions, validate_writable,
};

pub(crate) use crate::validation::validate_luma_dst;
pub(crate) use eidos_sampling::sample_luma;

impl ConvolveLuma {
    pub fn new(config: ConvolutionConfig) -> Self {
        Self {
            config,
            luma_ring: Vec::new(),
            luma_tags: Vec::new(),
        }
    }

    pub fn config(&self) -> ConvolutionConfig {
        self.config
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.luma_ring
            .capacity()
            .saturating_add(self.luma_tags.capacity() * std::mem::size_of::<usize>())
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn apply(&mut self, args: FrameToFrameArgs<'_>) -> EidosResult<()> {
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_luma_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        validate_kernel(self.config)?;

        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if src_rows.len() != dst_rows.len() || src_rows.width() != dst_rows.row_bytes() {
            return Err(EidosError::IncompatibleFrames {
                reason: "convolution source luma shape and destination luma shape differ",
            });
        }
        convolve_rows(
            self.config,
            src_rows,
            &mut dst_rows,
            &mut self.luma_ring,
            &mut self.luma_tags,
        )
    }
}

impl F32KernelPlan {
    pub fn new(config: F32KernelConfig) -> EidosResult<Self> {
        validate_f32_kernel(&config)?;
        Ok(Self { config })
    }

    pub fn config(&self) -> &F32KernelConfig {
        &self.config
    }
}

impl ConvolveLumaF32 {
    pub fn new(plan: F32KernelPlan) -> Self {
        Self {
            plan,
            luma_ring: Vec::new(),
            luma_tags: Vec::new(),
        }
    }

    pub fn plan(&self) -> &F32KernelPlan {
        &self.plan
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.luma_ring
            .capacity()
            .saturating_add(self.luma_tags.capacity() * std::mem::size_of::<usize>())
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn apply(&mut self, args: FrameToFrameArgs<'_>) -> EidosResult<()> {
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_luma_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if src_rows.len() != dst_rows.len() || src_rows.width() != dst_rows.row_bytes() {
            return Err(EidosError::IncompatibleFrames {
                reason: "f32 convolution source luma shape and destination luma shape differ",
            });
        }
        convolve_f32_rows(
            &self.plan.config,
            src_rows,
            &mut dst_rows,
            &mut self.luma_ring,
            &mut self.luma_tags,
        )
    }
}

pub(crate) fn validate_kernel(config: ConvolutionConfig) -> EidosResult<()> {
    if config.width == 0
        || config.height == 0
        || config.kernel.len() != config.width * config.height
    {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "convolution kernel dimensions must match kernel data",
        });
    }
    if config.width.is_multiple_of(2) || config.height.is_multiple_of(2) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "convolution kernel dimensions must be odd",
        });
    }
    if config.normalization == KernelNormalization::Sum {
        let sum: i32 = config.kernel.iter().map(|value| *value as i32).sum();
        if sum == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "sum-normalized convolution kernel must have non-zero sum",
            });
        }
    } else if config.divisor == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "convolution divisor must be non-zero",
        });
    }
    Ok(())
}

pub(crate) fn validate_f32_kernel(config: &F32KernelConfig) -> EidosResult<()> {
    if config.width == 0
        || config.height == 0
        || config.anchor_x >= config.width
        || config.anchor_y >= config.height
        || config.kernel.len() != config.width.saturating_mul(config.height)
    {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "f32 convolution kernel dimensions must match kernel data and anchor",
        });
    }
    if !config.scale.is_finite() || !config.offset.is_finite() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "f32 convolution scale and offset must be finite",
        });
    }
    if config.kernel.iter().any(|value| !value.is_finite()) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "f32 convolution kernel values must be finite",
        });
    }
    Ok(())
}
