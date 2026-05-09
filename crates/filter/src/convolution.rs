use crate::{
    ConvolutionConfig, ConvolveLuma, ConvolveLumaF32, EidosResult, F32KernelConfig, F32KernelPlan,
    FrameToFrameArgs, KernelNormalization,
};
use eidos_core::EidosError;
use eidos_frame::{
    LumaPolicy, LumaRow, LumaRows, LumaSourceKind, luma_source, packed_luma,
    validate_no_alias_if_required, validate_same_dimensions, validate_writable,
};

use crate::validation::validate_luma_dst;
use eidos_sampling::sample_luma;

impl ConvolveLuma {
    pub fn new(config: ConvolutionConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ConvolutionConfig {
        self.config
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
        convolve_rows(self.config, src_rows, &mut dst_rows)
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
        Self { plan }
    }

    pub fn plan(&self) -> &F32KernelPlan {
        &self.plan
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
        convolve_f32_rows(&self.plan.config, src_rows, &mut dst_rows)
    }
}

fn validate_kernel(config: ConvolutionConfig) -> EidosResult<()> {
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

fn validate_f32_kernel(config: &F32KernelConfig) -> EidosResult<()> {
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

fn convolve_rows(
    config: ConvolutionConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if config.border == crate::BorderMode::Clamp {
        return convolve_rows_clamp(config, src, dst, width, height);
    }
    let divisor = if config.normalization == KernelNormalization::Sum {
        config.kernel.iter().map(|value| *value as i32).sum()
    } else {
        config.divisor
    };
    let radius_x = (config.width / 2) as i32;
    let radius_y = (config.height / 2) as i32;
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let mut sum = 0i32;
            for ky in 0..config.height {
                for kx in 0..config.width {
                    let sample = match sample_luma(
                        config.border,
                        src,
                        width,
                        height,
                        x as i32 + kx as i32 - radius_x,
                        y as i32 + ky as i32 - radius_y,
                    ) {
                        Ok(value) => value as i32,
                        Err(err) => {
                            result = Err(err);
                            return;
                        }
                    };
                    sum += sample * config.kernel[ky * config.width + kx] as i32;
                }
            }
            *dst = ((sum / divisor) + config.offset).clamp(0, 255) as u8;
        }
    });
    result
}

fn convolve_f32_rows(
    config: &F32KernelConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if config.border == crate::BorderMode::Clamp {
        return convolve_f32_rows_clamp(config, src, dst, width, height);
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let mut sum = 0.0f32;
            for ky in 0..config.height {
                for kx in 0..config.width {
                    let sample = match sample_luma(
                        config.border,
                        src,
                        width,
                        height,
                        x as i32 + kx as i32 - config.anchor_x as i32,
                        y as i32 + ky as i32 - config.anchor_y as i32,
                    ) {
                        Ok(value) => value as f32,
                        Err(err) => {
                            result = Err(err);
                            return;
                        }
                    };
                    sum += sample * config.kernel[ky * config.width + kx];
                }
            }
            *dst = (sum.mul_add(config.scale, config.offset).round()).clamp(0.0, 255.0) as u8;
        }
    });
    result
}

fn convolve_rows_clamp(
    config: ConvolutionConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
) -> EidosResult<()> {
    let divisor = if config.normalization == KernelNormalization::Sum {
        config.kernel.iter().map(|value| *value as i32).sum()
    } else {
        config.divisor
    };
    let radius_x = config.width / 2;
    let radius_y = config.height / 2;
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let rows = match clamp_window_rows(src, y, height, config.height, radius_y) {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        for (x, dst) in dst_row.data()[..width].iter_mut().enumerate() {
            let mut sum = 0i32;
            for ky in 0..config.height {
                let row = rows[ky];
                for kx in 0..config.width {
                    let xx = clamp_kernel_x(x, kx, radius_x, width);
                    sum += fast_luma(row, xx) as i32 * config.kernel[ky * config.width + kx] as i32;
                }
            }
            *dst = ((sum / divisor) + config.offset).clamp(0, 255) as u8;
        }
    });
    result
}

fn convolve_f32_rows_clamp(
    config: &F32KernelConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let rows = match clamp_window_rows(src, y, height, config.height, config.anchor_y) {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        for (x, dst) in dst_row.data()[..width].iter_mut().enumerate() {
            let mut sum = 0.0f32;
            for ky in 0..config.height {
                let row = rows[ky];
                for kx in 0..config.width {
                    let xx = clamp_kernel_x(x, kx, config.anchor_x, width);
                    sum += fast_luma(row, xx) as f32 * config.kernel[ky * config.width + kx];
                }
            }
            *dst = (sum.mul_add(config.scale, config.offset).round()).clamp(0.0, 255.0) as u8;
        }
    });
    result
}

fn clamp_window_rows<'a>(
    src: LumaRows<'a>,
    y: usize,
    height: usize,
    kernel_height: usize,
    anchor_y: usize,
) -> EidosResult<Vec<LumaRow<'a>>> {
    let mut rows = Vec::with_capacity(kernel_height);
    for ky in 0..kernel_height {
        let yy = if ky <= anchor_y {
            y.saturating_sub(anchor_y - ky)
        } else {
            y.saturating_add(ky - anchor_y)
                .min(height.saturating_sub(1))
        };
        rows.push(src.row(yy)?);
    }
    Ok(rows)
}

fn clamp_kernel_x(x: usize, kx: usize, anchor_x: usize, width: usize) -> usize {
    if kx <= anchor_x {
        x.saturating_sub(anchor_x - kx)
    } else {
        x.saturating_add(kx - anchor_x).min(width.saturating_sub(1))
    }
}

fn fast_luma(row: LumaRow<'_>, x: usize) -> u8 {
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => row.data()[x],
        LumaSourceKind::Yuyv => row.data()[x * 2],
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let start = x * bpp;
            packed_luma(&row.data()[start..start + bpp], channels)
        }
    }
}
