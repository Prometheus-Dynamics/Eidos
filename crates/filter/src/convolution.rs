use crate::{
    ConvolutionConfig, ConvolveLuma, ConvolveLumaF32, EidosResult, F32KernelConfig, F32KernelPlan,
    FrameToFrameArgs, KernelNormalization,
};
use eidos_core::EidosError;
use eidos_frame::{
    LumaPolicy, LumaRow, LumaRows, LumaSourceKind, PackedChannels, luma_source,
    validate_no_alias_if_required, validate_same_dimensions, validate_writable,
};

use crate::validation::validate_luma_dst;
use eidos_sampling::sample_luma;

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
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if config.border == crate::BorderMode::Clamp {
        return convolve_rows_clamp(config, src, dst, width, height, luma_ring, luma_tags);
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
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if config.border == crate::BorderMode::Clamp {
        return convolve_f32_rows_clamp(config, src, dst, width, height, luma_ring, luma_tags);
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
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    let divisor = if config.normalization == KernelNormalization::Sum {
        config.kernel.iter().map(|value| *value as i32).sum()
    } else {
        config.divisor
    };
    let radius_x = config.width / 2;
    let radius_y = config.height / 2;
    if config.width == 3 && config.height == 3 && radius_x == 1 && radius_y == 1 {
        if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
            if is_i16_cross_sharpen(config) {
                return convolve_cross_sharpen_rows_3x3_clamp_native(
                    config, src, dst, width, height,
                );
            }
            return convolve_rows_3x3_clamp_native(config, src, dst, width, height, divisor);
        }
        if matches!(
            src.kind(),
            LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_)
        ) {
            if is_i16_cross_sharpen(config) {
                return convolve_cross_sharpen_rows_3x3_clamp_luma_ring(
                    config, src, dst, width, height, luma_ring, luma_tags,
                );
            }
            return convolve_rows_3x3_clamp_luma_ring(
                config, src, dst, width, height, divisor, luma_ring, luma_tags,
            );
        }
        if is_i16_cross_sharpen(config) {
            return convolve_cross_sharpen_rows_3x3_clamp(config, src, dst, width, height);
        }
        return convolve_rows_3x3_clamp(config, src, dst, width, height, divisor);
    }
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

fn convolve_cross_sharpen_rows_3x3_clamp(
    config: ConvolutionConfig,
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
        let [row0, row1, row2] = match clamp_three_rows(src, y, height) {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let dst_data = dst_row.data();
        if width == 0 {
            return;
        }
        dst_data[0] = cross_sharpen_pixel_clamp_edge([row0, row1, row2], 0, width, config.offset);
        for (x, dst) in dst_data
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *dst = cross_sharpen_pixel_interior([row0, row1, row2], x, config.offset);
        }
        if width > 1 {
            let x = width - 1;
            dst_data[x] =
                cross_sharpen_pixel_clamp_edge([row0, row1, row2], x, width, config.offset);
        }
    });
    result
}

fn convolve_cross_sharpen_rows_3x3_clamp_native(
    config: ConvolutionConfig,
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
        let [row0, row1, row2] = match clamp_three_rows(src, y, height) {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let a = row0.data();
        let b = row1.data();
        let c = row2.data();
        let dst_data = dst_row.data();
        if width == 0 {
            return;
        }
        dst_data[0] = cross_sharpen_luma_slices(a, b, c, 0, 0, width.min(2) - 1, config.offset);
        for (x, dst) in dst_data
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *dst = cross_sharpen_luma_slices(a, b, c, x - 1, x, x + 1, config.offset);
        }
        if width > 1 {
            let x = width - 1;
            dst_data[x] = cross_sharpen_luma_slices(a, b, c, x - 1, x, x, config.offset);
        }
    });
    result
}

fn convolve_rows_3x3_clamp(
    config: ConvolutionConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    divisor: i32,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let [row0, row1, row2] = match clamp_three_rows(src, y, height) {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let kernel = config.kernel;
        let dst_data = dst_row.data();
        if width == 0 {
            return;
        }
        dst_data[0] = convolve_3x3_pixel_clamp_edge(
            [row0, row1, row2],
            0,
            width,
            kernel,
            divisor,
            config.offset,
        );
        for (x, dst) in dst_data
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *dst =
                convolve_3x3_pixel_interior([row0, row1, row2], x, kernel, divisor, config.offset);
        }
        if width > 1 {
            let x = width - 1;
            dst_data[x] = convolve_3x3_pixel_clamp_edge(
                [row0, row1, row2],
                x,
                width,
                kernel,
                divisor,
                config.offset,
            );
        }
    });
    result
}

fn convolve_rows_3x3_clamp_native(
    config: ConvolutionConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    divisor: i32,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let [row0, row1, row2] = match clamp_three_rows(src, y, height) {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let a = row0.data();
        let b = row1.data();
        let c = row2.data();
        let dst_data = dst_row.data();
        if width == 0 {
            return;
        }
        dst_data[0] =
            convolve_3x3_luma_slices_edge(a, b, c, 0, width, config.kernel, divisor, config.offset);
        for (x, dst) in dst_data
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *dst = convolve_3x3_luma_slices_interior(
                a,
                b,
                c,
                x,
                config.kernel,
                divisor,
                config.offset,
            );
        }
        if width > 1 {
            let x = width - 1;
            dst_data[x] = convolve_3x3_luma_slices_edge(
                a,
                b,
                c,
                x,
                width,
                config.kernel,
                divisor,
                config.offset,
            );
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
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    if config.width == 3 && config.height == 3 && config.anchor_x == 1 && config.anchor_y == 1 {
        if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
            if is_f32_cross_sharpen(config) {
                return convolve_f32_cross_sharpen_rows_3x3_clamp_native(
                    config, src, dst, width, height,
                );
            }
            return convolve_f32_rows_3x3_clamp_native(config, src, dst, width, height);
        }
        if matches!(
            src.kind(),
            LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_)
        ) {
            if is_f32_cross_sharpen(config) {
                return convolve_f32_cross_sharpen_rows_3x3_clamp_luma_ring(
                    config, src, dst, width, height, luma_ring, luma_tags,
                );
            }
            return convolve_f32_rows_3x3_clamp_luma_ring(
                config, src, dst, width, height, luma_ring, luma_tags,
            );
        }
        if is_f32_cross_sharpen(config) {
            return convolve_f32_cross_sharpen_rows_3x3_clamp(config, src, dst, width, height);
        }
        return convolve_f32_rows_3x3_clamp(config, src, dst, width, height);
    }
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

fn convolve_cross_sharpen_rows_3x3_clamp_luma_ring(
    config: ConvolutionConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    convolve_cross_sharpen_luma_ring(src, dst, width, height, config.offset, luma_ring, luma_tags)
}

fn convolve_f32_cross_sharpen_rows_3x3_clamp_luma_ring(
    config: &F32KernelConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    convolve_cross_sharpen_luma_ring(
        src,
        dst,
        width,
        height,
        config.offset as i32,
        luma_ring,
        luma_tags,
    )
}

fn convolve_cross_sharpen_luma_ring(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    offset: i32,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    prepare_luma_ring(width, 3, luma_ring, luma_tags);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = y.saturating_add(1).min(height.saturating_sub(1));
        let slot0 = match ensure_luma_ring_row(src, width, y0, luma_ring, luma_tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let slot1 = match ensure_luma_ring_row(src, width, y1, luma_ring, luma_tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let slot2 = match ensure_luma_ring_row(src, width, y2, luma_ring, luma_tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let a = &luma_ring[slot0 * width..(slot0 + 1) * width];
        let b = &luma_ring[slot1 * width..(slot1 + 1) * width];
        let c = &luma_ring[slot2 * width..(slot2 + 1) * width];
        let dst_data = dst_row.data();
        if width == 0 {
            return;
        }
        dst_data[0] = cross_sharpen_luma_slices(a, b, c, 0, 0, width.min(2) - 1, offset);
        for (x, dst) in dst_data
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *dst = cross_sharpen_luma_slices(a, b, c, x - 1, x, x + 1, offset);
        }
        if width > 1 {
            let x = width - 1;
            dst_data[x] = cross_sharpen_luma_slices(a, b, c, x - 1, x, x, offset);
        }
    });
    result
}

fn convolve_rows_3x3_clamp_luma_ring(
    config: ConvolutionConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    divisor: i32,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    prepare_luma_ring(width, 3, luma_ring, luma_tags);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = y.saturating_add(1).min(height.saturating_sub(1));
        let slot0 = match ensure_luma_ring_row(src, width, y0, luma_ring, luma_tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let slot1 = match ensure_luma_ring_row(src, width, y1, luma_ring, luma_tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let slot2 = match ensure_luma_ring_row(src, width, y2, luma_ring, luma_tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let a = &luma_ring[slot0 * width..(slot0 + 1) * width];
        let b = &luma_ring[slot1 * width..(slot1 + 1) * width];
        let c = &luma_ring[slot2 * width..(slot2 + 1) * width];
        let dst_data = dst_row.data();
        if width == 0 {
            return;
        }
        dst_data[0] =
            convolve_3x3_luma_slices_edge(a, b, c, 0, width, config.kernel, divisor, config.offset);
        for (x, dst) in dst_data
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *dst = convolve_3x3_luma_slices_interior(
                a,
                b,
                c,
                x,
                config.kernel,
                divisor,
                config.offset,
            );
        }
        if width > 1 {
            let x = width - 1;
            dst_data[x] = convolve_3x3_luma_slices_edge(
                a,
                b,
                c,
                x,
                width,
                config.kernel,
                divisor,
                config.offset,
            );
        }
    });
    result
}

fn convolve_f32_rows_3x3_clamp_luma_ring(
    config: &F32KernelConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    prepare_luma_ring(width, 3, luma_ring, luma_tags);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = y.saturating_add(1).min(height.saturating_sub(1));
        let slot0 = match ensure_luma_ring_row(src, width, y0, luma_ring, luma_tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let slot1 = match ensure_luma_ring_row(src, width, y1, luma_ring, luma_tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let slot2 = match ensure_luma_ring_row(src, width, y2, luma_ring, luma_tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let a = &luma_ring[slot0 * width..(slot0 + 1) * width];
        let b = &luma_ring[slot1 * width..(slot1 + 1) * width];
        let c = &luma_ring[slot2 * width..(slot2 + 1) * width];
        let dst_data = dst_row.data();
        if width == 0 {
            return;
        }
        dst_data[0] = convolve_f32_3x3_luma_slices_edge(a, b, c, 0, width, config);
        for (x, dst) in dst_data
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *dst = convolve_f32_3x3_luma_slices_interior(a, b, c, x, config);
        }
        if width > 1 {
            let x = width - 1;
            dst_data[x] = convolve_f32_3x3_luma_slices_edge(a, b, c, x, width, config);
        }
    });
    result
}

fn convolve_f32_cross_sharpen_rows_3x3_clamp(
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
        let [row0, row1, row2] = match clamp_three_rows(src, y, height) {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let dst_data = dst_row.data();
        if width == 0 {
            return;
        }
        dst_data[0] =
            cross_sharpen_pixel_clamp_edge([row0, row1, row2], 0, width, config.offset as i32);
        for (x, dst) in dst_data
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *dst = cross_sharpen_pixel_interior([row0, row1, row2], x, config.offset as i32);
        }
        if width > 1 {
            let x = width - 1;
            dst_data[x] =
                cross_sharpen_pixel_clamp_edge([row0, row1, row2], x, width, config.offset as i32);
        }
    });
    result
}

fn convolve_f32_cross_sharpen_rows_3x3_clamp_native(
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
        let [row0, row1, row2] = match clamp_three_rows(src, y, height) {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let a = row0.data();
        let b = row1.data();
        let c = row2.data();
        let dst_data = dst_row.data();
        if width == 0 {
            return;
        }
        let offset = config.offset as i32;
        dst_data[0] = cross_sharpen_luma_slices(a, b, c, 0, 0, width.min(2) - 1, offset);
        for (x, dst) in dst_data
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *dst = cross_sharpen_luma_slices(a, b, c, x - 1, x, x + 1, offset);
        }
        if width > 1 {
            let x = width - 1;
            dst_data[x] = cross_sharpen_luma_slices(a, b, c, x - 1, x, x, offset);
        }
    });
    result
}

fn convolve_f32_rows_3x3_clamp(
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
        let [row0, row1, row2] = match clamp_three_rows(src, y, height) {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let dst_data = dst_row.data();
        if width == 0 {
            return;
        }
        dst_data[0] = convolve_f32_3x3_pixel_clamp_edge([row0, row1, row2], 0, width, config);
        for (x, dst) in dst_data
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *dst = convolve_f32_3x3_pixel_interior([row0, row1, row2], x, config);
        }
        if width > 1 {
            let x = width - 1;
            dst_data[x] = convolve_f32_3x3_pixel_clamp_edge([row0, row1, row2], x, width, config);
        }
    });
    result
}

fn convolve_f32_rows_3x3_clamp_native(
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
        let [row0, row1, row2] = match clamp_three_rows(src, y, height) {
            Ok(rows) => rows,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let a = row0.data();
        let b = row1.data();
        let c = row2.data();
        let dst_data = dst_row.data();
        if width == 0 {
            return;
        }
        dst_data[0] = convolve_f32_3x3_luma_slices_edge(a, b, c, 0, width, config);
        for (x, dst) in dst_data
            .iter_mut()
            .enumerate()
            .take(width.saturating_sub(1))
            .skip(1)
        {
            *dst = convolve_f32_3x3_luma_slices_interior(a, b, c, x, config);
        }
        if width > 1 {
            let x = width - 1;
            dst_data[x] = convolve_f32_3x3_luma_slices_edge(a, b, c, x, width, config);
        }
    });
    result
}

fn clamp_three_rows<'a>(
    src: LumaRows<'a>,
    y: usize,
    height: usize,
) -> EidosResult<[LumaRow<'a>; 3]> {
    let y0 = y.saturating_sub(1);
    let y2 = y.saturating_add(1).min(height.saturating_sub(1));
    Ok([src.row(y0)?, src.row(y)?, src.row(y2)?])
}

fn convolve_3x3_pixel_clamp_edge(
    rows: [LumaRow<'_>; 3],
    x: usize,
    width: usize,
    kernel: &[i16],
    divisor: i32,
    offset: i32,
) -> u8 {
    let x0 = x.saturating_sub(1);
    let x1 = x;
    let x2 = x.saturating_add(1).min(width.saturating_sub(1));
    convolve_3x3_samples(
        [
            fast_luma(rows[0], x0),
            fast_luma(rows[0], x1),
            fast_luma(rows[0], x2),
            fast_luma(rows[1], x0),
            fast_luma(rows[1], x1),
            fast_luma(rows[1], x2),
            fast_luma(rows[2], x0),
            fast_luma(rows[2], x1),
            fast_luma(rows[2], x2),
        ],
        kernel,
        divisor,
        offset,
    )
}

fn convolve_3x3_pixel_interior(
    rows: [LumaRow<'_>; 3],
    x: usize,
    kernel: &[i16],
    divisor: i32,
    offset: i32,
) -> u8 {
    convolve_3x3_samples(
        [
            fast_luma(rows[0], x - 1),
            fast_luma(rows[0], x),
            fast_luma(rows[0], x + 1),
            fast_luma(rows[1], x - 1),
            fast_luma(rows[1], x),
            fast_luma(rows[1], x + 1),
            fast_luma(rows[2], x - 1),
            fast_luma(rows[2], x),
            fast_luma(rows[2], x + 1),
        ],
        kernel,
        divisor,
        offset,
    )
}

fn convolve_3x3_samples(samples: [u8; 9], kernel: &[i16], divisor: i32, offset: i32) -> u8 {
    let mut sum = 0i32;
    for (sample, weight) in samples.into_iter().zip(kernel.iter().copied()) {
        sum += i32::from(sample) * i32::from(weight);
    }
    ((sum / divisor) + offset).clamp(0, 255) as u8
}

fn convolve_3x3_luma_slices_edge(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    x: usize,
    width: usize,
    kernel: &[i16],
    divisor: i32,
    offset: i32,
) -> u8 {
    let x0 = x.saturating_sub(1);
    let x1 = x;
    let x2 = x.saturating_add(1).min(width.saturating_sub(1));
    convolve_3x3_luma_slices_samples(a, b, c, x0, x1, x2, kernel, divisor, offset)
}

fn convolve_3x3_luma_slices_interior(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    x: usize,
    kernel: &[i16],
    divisor: i32,
    offset: i32,
) -> u8 {
    convolve_3x3_luma_slices_samples(a, b, c, x - 1, x, x + 1, kernel, divisor, offset)
}

fn convolve_3x3_luma_slices_samples(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    x0: usize,
    x1: usize,
    x2: usize,
    kernel: &[i16],
    divisor: i32,
    offset: i32,
) -> u8 {
    let sum = i32::from(a[x0]) * i32::from(kernel[0])
        + i32::from(a[x1]) * i32::from(kernel[1])
        + i32::from(a[x2]) * i32::from(kernel[2])
        + i32::from(b[x0]) * i32::from(kernel[3])
        + i32::from(b[x1]) * i32::from(kernel[4])
        + i32::from(b[x2]) * i32::from(kernel[5])
        + i32::from(c[x0]) * i32::from(kernel[6])
        + i32::from(c[x1]) * i32::from(kernel[7])
        + i32::from(c[x2]) * i32::from(kernel[8]);
    ((sum / divisor) + offset).clamp(0, 255) as u8
}

fn convolve_f32_3x3_pixel_clamp_edge(
    rows: [LumaRow<'_>; 3],
    x: usize,
    width: usize,
    config: &F32KernelConfig,
) -> u8 {
    let x0 = x.saturating_sub(1);
    let x1 = x;
    let x2 = x.saturating_add(1).min(width.saturating_sub(1));
    convolve_f32_3x3_samples(
        [
            fast_luma(rows[0], x0),
            fast_luma(rows[0], x1),
            fast_luma(rows[0], x2),
            fast_luma(rows[1], x0),
            fast_luma(rows[1], x1),
            fast_luma(rows[1], x2),
            fast_luma(rows[2], x0),
            fast_luma(rows[2], x1),
            fast_luma(rows[2], x2),
        ],
        config,
    )
}

fn convolve_f32_3x3_pixel_interior(
    rows: [LumaRow<'_>; 3],
    x: usize,
    config: &F32KernelConfig,
) -> u8 {
    convolve_f32_3x3_samples(
        [
            fast_luma(rows[0], x - 1),
            fast_luma(rows[0], x),
            fast_luma(rows[0], x + 1),
            fast_luma(rows[1], x - 1),
            fast_luma(rows[1], x),
            fast_luma(rows[1], x + 1),
            fast_luma(rows[2], x - 1),
            fast_luma(rows[2], x),
            fast_luma(rows[2], x + 1),
        ],
        config,
    )
}

fn convolve_f32_3x3_samples(samples: [u8; 9], config: &F32KernelConfig) -> u8 {
    let mut sum = 0.0f32;
    for (sample, weight) in samples.into_iter().zip(config.kernel.iter().copied()) {
        sum += f32::from(sample) * weight;
    }
    sum.mul_add(config.scale, config.offset)
        .round()
        .clamp(0.0, 255.0) as u8
}

fn convolve_f32_3x3_luma_slices_edge(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    x: usize,
    width: usize,
    config: &F32KernelConfig,
) -> u8 {
    let x0 = x.saturating_sub(1);
    let x1 = x;
    let x2 = x.saturating_add(1).min(width.saturating_sub(1));
    convolve_f32_3x3_luma_slices_samples(a, b, c, x0, x1, x2, config)
}

fn convolve_f32_3x3_luma_slices_interior(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    x: usize,
    config: &F32KernelConfig,
) -> u8 {
    convolve_f32_3x3_luma_slices_samples(a, b, c, x - 1, x, x + 1, config)
}

fn convolve_f32_3x3_luma_slices_samples(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    x0: usize,
    x1: usize,
    x2: usize,
    config: &F32KernelConfig,
) -> u8 {
    let sum = f32::from(a[x0]) * config.kernel[0]
        + f32::from(a[x1]) * config.kernel[1]
        + f32::from(a[x2]) * config.kernel[2]
        + f32::from(b[x0]) * config.kernel[3]
        + f32::from(b[x1]) * config.kernel[4]
        + f32::from(b[x2]) * config.kernel[5]
        + f32::from(c[x0]) * config.kernel[6]
        + f32::from(c[x1]) * config.kernel[7]
        + f32::from(c[x2]) * config.kernel[8];
    sum.mul_add(config.scale, config.offset)
        .round()
        .clamp(0.0, 255.0) as u8
}

fn cross_sharpen_pixel_clamp_edge(
    rows: [LumaRow<'_>; 3],
    x: usize,
    width: usize,
    offset: i32,
) -> u8 {
    let x0 = x.saturating_sub(1);
    let x1 = x;
    let x2 = x.saturating_add(1).min(width.saturating_sub(1));
    let [top, left, center, right, bottom] = cross_sharpen_samples_clamp(rows, x0, x1, x2);
    cross_sharpen_samples(top, left, center, right, bottom, offset)
}

fn cross_sharpen_pixel_interior(rows: [LumaRow<'_>; 3], x: usize, offset: i32) -> u8 {
    let [top, left, center, right, bottom] = cross_sharpen_samples_clamp(rows, x - 1, x, x + 1);
    cross_sharpen_samples(top, left, center, right, bottom, offset)
}

fn cross_sharpen_samples_clamp(
    rows: [LumaRow<'_>; 3],
    left: usize,
    center_x: usize,
    right: usize,
) -> [u8; 5] {
    match rows[0].kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            cross_sharpen_samples_strided(rows, left, center_x, right, 1)
        }
        LumaSourceKind::Yuyv => cross_sharpen_samples_strided(rows, left, center_x, right, 2),
        LumaSourceKind::PackedColor(channels) => {
            let stride = channels.bytes_per_pixel();
            match channels {
                PackedChannels::Rgb | PackedChannels::Rgba => {
                    cross_sharpen_samples_packed_rgb(rows, left, center_x, right, stride)
                }
                PackedChannels::Bgr | PackedChannels::Bgra => {
                    cross_sharpen_samples_packed_bgr(rows, left, center_x, right, stride)
                }
            }
        }
    }
}

fn cross_sharpen_samples_strided(
    rows: [LumaRow<'_>; 3],
    left: usize,
    center_x: usize,
    right: usize,
    stride: usize,
) -> [u8; 5] {
    let a = rows[0].data();
    let b = rows[1].data();
    let c = rows[2].data();
    [
        a[center_x * stride],
        b[left * stride],
        b[center_x * stride],
        b[right * stride],
        c[center_x * stride],
    ]
}

fn cross_sharpen_samples_packed_rgb(
    rows: [LumaRow<'_>; 3],
    left: usize,
    center_x: usize,
    right: usize,
    stride: usize,
) -> [u8; 5] {
    let a = rows[0].data();
    let b = rows[1].data();
    let c = rows[2].data();
    [
        packed_rgb_luma(a, center_x * stride),
        packed_rgb_luma(b, left * stride),
        packed_rgb_luma(b, center_x * stride),
        packed_rgb_luma(b, right * stride),
        packed_rgb_luma(c, center_x * stride),
    ]
}

fn cross_sharpen_samples_packed_bgr(
    rows: [LumaRow<'_>; 3],
    left: usize,
    center_x: usize,
    right: usize,
    stride: usize,
) -> [u8; 5] {
    let a = rows[0].data();
    let b = rows[1].data();
    let c = rows[2].data();
    [
        packed_bgr_luma(a, center_x * stride),
        packed_bgr_luma(b, left * stride),
        packed_bgr_luma(b, center_x * stride),
        packed_bgr_luma(b, right * stride),
        packed_bgr_luma(c, center_x * stride),
    ]
}

fn packed_rgb_luma(data: &[u8], start: usize) -> u8 {
    rgb_luma(data[start], data[start + 1], data[start + 2])
}

fn packed_bgr_luma(data: &[u8], start: usize) -> u8 {
    rgb_luma(data[start + 2], data[start + 1], data[start])
}

fn cross_sharpen_samples(top: u8, left: u8, center: u8, right: u8, bottom: u8, offset: i32) -> u8 {
    (i32::from(center) * 5
        - i32::from(top)
        - i32::from(left)
        - i32::from(right)
        - i32::from(bottom)
        + offset)
        .clamp(0, 255) as u8
}

#[inline(always)]
fn cross_sharpen_luma_slices(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    left: usize,
    center: usize,
    right: usize,
    offset: i32,
) -> u8 {
    (i32::from(b[center]) * 5
        - i32::from(a[center])
        - i32::from(b[left])
        - i32::from(b[right])
        - i32::from(c[center])
        + offset)
        .clamp(0, 255) as u8
}

fn is_i16_cross_sharpen(config: ConvolutionConfig) -> bool {
    config.divisor == 1
        && config.offset == 0
        && config.normalization == KernelNormalization::None
        && config.kernel == [0, -1, 0, -1, 5, -1, 0, -1, 0]
}

fn is_f32_cross_sharpen(config: &F32KernelConfig) -> bool {
    config.scale == 1.0
        && config.offset == 0.0
        && config.kernel == [0.0, -1.0, 0.0, -1.0, 5.0, -1.0, 0.0, -1.0, 0.0]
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

fn prepare_luma_ring(
    width: usize,
    rows: usize,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) {
    luma_ring.resize(width.saturating_mul(rows), 0);
    luma_tags.clear();
    luma_tags.resize(rows, usize::MAX);
}

fn ensure_luma_ring_row(
    src: LumaRows<'_>,
    width: usize,
    y: usize,
    luma_ring: &mut [u8],
    luma_tags: &mut [usize],
) -> EidosResult<usize> {
    let slot = y % luma_tags.len();
    if luma_tags[slot] == y {
        return Ok(slot);
    }
    let row = src.row(y)?;
    let out = &mut luma_ring[slot * width..(slot + 1) * width];
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            let src = row
                .data()
                .get(..width)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "native luma row is shorter than visible width",
                })?;
            out.copy_from_slice(src);
        }
        LumaSourceKind::Yuyv => {
            let row_bytes = width.saturating_mul(2);
            let src = row
                .data()
                .get(..row_bytes)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "YUYV luma row is shorter than visible width",
                })?;
            for (dst, pixel) in out.iter_mut().zip(src.chunks_exact(2)) {
                *dst = pixel[0];
            }
        }
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let row_bytes = width.saturating_mul(bpp);
            let src = row
                .data()
                .get(..row_bytes)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "packed color row is shorter than visible width",
                })?;
            match channels {
                PackedChannels::Rgb | PackedChannels::Rgba => {
                    for (dst, pixel) in out.iter_mut().zip(src.chunks_exact(bpp)) {
                        *dst = rgb_luma(pixel[0], pixel[1], pixel[2]);
                    }
                }
                PackedChannels::Bgr | PackedChannels::Bgra => {
                    for (dst, pixel) in out.iter_mut().zip(src.chunks_exact(bpp)) {
                        *dst = rgb_luma(pixel[2], pixel[1], pixel[0]);
                    }
                }
            }
        }
    }
    luma_tags[slot] = y;
    Ok(slot)
}

fn fast_luma(row: LumaRow<'_>, x: usize) -> u8 {
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => row.data()[x],
        LumaSourceKind::Yuyv => row.data()[x * 2],
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let start = x * bpp;
            match channels {
                PackedChannels::Rgb | PackedChannels::Rgba => rgb_luma(
                    row.data()[start],
                    row.data()[start + 1],
                    row.data()[start + 2],
                ),
                PackedChannels::Bgr | PackedChannels::Bgra => rgb_luma(
                    row.data()[start + 2],
                    row.data()[start + 1],
                    row.data()[start],
                ),
            }
        }
    }
}

fn rgb_luma(r: u8, g: u8, b: u8) -> u8 {
    ((77u16 * r as u16 + 150u16 * g as u16 + 29u16 * b as u16) >> 8) as u8
}
