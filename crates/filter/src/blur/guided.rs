use super::*;
use std::time::Instant;

const FAST_GUIDED_FILTER_PATHS: &[CvPathDeclaration] = &[
    fast_guided_filter_path(FourCc::R8, FourCc::R8),
    fast_guided_filter_path(FourCc::R8, FourCc::GREY),
    fast_guided_filter_path(FourCc::GREY, FourCc::R8),
    fast_guided_filter_path(FourCc::GREY, FourCc::GREY),
    fast_guided_filter_path(FourCc::NV12, FourCc::R8),
    fast_guided_filter_path(FourCc::NV12, FourCc::GREY),
];

const fn fast_guided_filter_path(input_format: FourCc, output_format: FourCc) -> CvPathDeclaration {
    luma_filter_path(
        CvOperationId::FilterFastGuided,
        input_format,
        output_format,
        CvPathKind::Native,
        1,
    )
}

impl FastGuidedFilter {
    pub fn new(config: FastGuidedFilterConfig) -> Self {
        Self {
            config,
            low_luma: Vec::new(),
            integral: Vec::new(),
            squared_integral: Vec::new(),
            coeff_a: Vec::new(),
            coeff_b: Vec::new(),
            f32_integral: Vec::new(),
            metrics: CvMetricsState::new(CvOperationId::FilterFastGuided),
        }
    }

    pub fn config(&self) -> FastGuidedFilterConfig {
        self.config
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.low_luma
            .capacity()
            .saturating_add(
                self.integral
                    .capacity()
                    .saturating_mul(std::mem::size_of::<u32>()),
            )
            .saturating_add(
                self.squared_integral
                    .capacity()
                    .saturating_mul(std::mem::size_of::<u64>()),
            )
            .saturating_add(
                self.coeff_a
                    .capacity()
                    .saturating_mul(std::mem::size_of::<f32>()),
            )
            .saturating_add(
                self.coeff_b
                    .capacity()
                    .saturating_mul(std::mem::size_of::<f32>()),
            )
            .saturating_add(
                self.f32_integral
                    .capacity()
                    .saturating_mul(std::mem::size_of::<f32>()),
            )
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        FAST_GUIDED_FILTER_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn apply(&mut self, args: FrameToFrameArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let output_format = args.dst.as_frame().descriptor().fourcc;
        let dimensions = CvDimensions {
            width: descriptor.width,
            height: descriptor.height,
        };
        let timer = self
            .metrics
            .begin(descriptor.fourcc, output_format, dimensions, None);
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_luma_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        if self.config.epsilon < 0.0 || !self.config.epsilon.is_finite() {
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-filter::fast_guided_filter".to_owned(),
                reason: "epsilon must be finite and non-negative".to_owned(),
            });
        }

        let kernel = luma_filter_kernel(descriptor.fourcc, output_format)?;
        if !matches!(descriptor.fourcc, FourCc::R8 | FourCc::GREY | FourCc::NV12) {
            self.metrics.finish(timer);
            return Err(EidosError::UnsupportedFormat {
                fourcc: descriptor.fourcc,
            });
        }
        if self.path_policy() == CvPathPolicy::RequireNative && !kernel.path_kind.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, kernel.path_kind);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-filter::fast_guided_filter".to_owned(),
                reason: "selected guided-filter path is not native".to_owned(),
            });
        }
        self.metrics.select_path(kernel.path_kind);

        let luma_start = Instant::now();
        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        self.metrics
            .record_stage_timing(1, luma_start.elapsed().as_nanos());
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if src_rows.len() != dst_rows.len() || src_rows.width() != dst_rows.row_bytes() {
            self.metrics.finish(timer);
            return Err(EidosError::IncompatibleFrames {
                reason: "guided-filter source luma shape and destination luma shape differ",
            });
        }

        let row_start = Instant::now();
        let result = fast_guided_rows(
            self.config,
            src_rows,
            &mut dst_rows,
            &mut self.integral,
            &mut self.squared_integral,
            &mut self.coeff_a,
            &mut self.coeff_b,
            &mut self.f32_integral,
            &mut self.low_luma,
        );
        self.metrics
            .record_stage_timing(2, row_start.elapsed().as_nanos());
        if result.is_ok() {
            let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(
                luma_filter_input_bytes(kernel.input_format, descriptor.width, descriptor.height),
                luma_filter_output_bytes(descriptor.width, descriptor.height),
            );
            self.metrics
                .record_scratch_high_water(self.scratch_capacity_bytes());
        }
        self.metrics.finish(timer);
        result
    }
}

impl CvInstrumentedOp for FastGuidedFilter {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::FilterFastGuided
    }

    fn supported_paths(&self) -> &'static [CvPathDeclaration] {
        Self::supported_paths()
    }

    fn metrics_level(&self) -> CvMetricsLevel {
        self.metrics.level()
    }

    fn set_metrics_level(&mut self, level: CvMetricsLevel) {
        self.metrics.set_level(level);
    }

    fn path_policy(&self) -> CvPathPolicy {
        self.metrics.path_policy()
    }

    fn set_path_policy(&mut self, policy: CvPathPolicy) {
        self.metrics.set_path_policy(policy);
    }

    fn metrics(&self) -> &CvOperationMetrics {
        self.metrics.metrics()
    }

    fn reset_metrics(&mut self) {
        self.metrics.reset();
    }
}

#[allow(clippy::too_many_arguments)]
fn fast_guided_rows(
    config: FastGuidedFilterConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    integral: &mut Vec<u32>,
    squared_integral: &mut Vec<u64>,
    coeff_a: &mut Vec<f32>,
    coeff_b: &mut Vec<f32>,
    f32_integral: &mut Vec<f32>,
    low_luma: &mut Vec<u8>,
) -> EidosResult<()> {
    if !matches!(config.border, BorderMode::Clamp) {
        return Err(EidosError::OperationFailed {
            context: "eidos-filter::fast_guided_filter".to_owned(),
            reason: format!("unsupported border mode {:?}", config.border),
        });
    }
    let width = src.width();
    let height = src.len();
    let subsampling = config.subsampling.max(1) as usize;
    if subsampling > 1 {
        return fast_guided_rows_subsampled(
            config,
            src,
            dst,
            integral,
            squared_integral,
            coeff_a,
            coeff_b,
            f32_integral,
            low_luma,
            width,
            height,
            subsampling,
        );
    }
    let pixels = width
        .checked_mul(height)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "guided-filter dimensions overflow",
        })?;
    let stride = width + 1;
    let integral_len =
        stride
            .checked_mul(height + 1)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "guided-filter integral dimensions overflow",
            })?;
    integral.resize(integral_len, 0);
    squared_integral.resize(integral_len, 0);
    coeff_a.resize(pixels, 0.0);
    coeff_b.resize(pixels, 0.0);
    f32_integral.resize(integral_len, 0.0);

    build_luma_integrals(src, width, height, integral, squared_integral)?;
    let radius = config.radius as usize;
    for y in 0..height {
        for x in 0..width {
            let (x0, y0, x1, y1, area) = clamp_window(width, height, radius, x, y);
            let sum = integral_sum_u32(integral, stride, x0, y0, x1, y1) as f32;
            let sq_sum = integral_sum_u64(squared_integral, stride, x0, y0, x1, y1) as f32;
            let inv_area = 1.0 / area as f32;
            let mean = sum * inv_area;
            let corr = sq_sum * inv_area;
            let variance = (corr - mean * mean).max(0.0);
            let a = variance / (variance + config.epsilon);
            let b = mean - a * mean;
            let index = y * width + x;
            coeff_a[index] = a;
            coeff_b[index] = b;
        }
    }

    build_f32_integral(coeff_a, width, height, f32_integral);
    for y in 0..height {
        for x in 0..width {
            let (x0, y0, x1, y1, area) = clamp_window(width, height, radius, x, y);
            coeff_a[y * width + x] =
                integral_sum_f32(f32_integral, stride, x0, y0, x1, y1) / area as f32;
        }
    }

    build_f32_integral(coeff_b, width, height, f32_integral);
    for y in 0..height {
        for x in 0..width {
            let (x0, y0, x1, y1, area) = clamp_window(width, height, radius, x, y);
            coeff_b[y * width + x] =
                integral_sum_f32(f32_integral, stride, x0, y0, x1, y1) / area as f32;
        }
    }
    dst.for_each_row_mut(|y, mut row| {
        if let Ok(src_row) = src.row(y) {
            let src_data = src_row.data();
            let dst_data = row.data();
            for x in 0..width {
                let index = y * width + x;
                let q = coeff_a[index] * src_data[x] as f32 + coeff_b[index];
                dst_data[x] = q.round().clamp(0.0, 255.0) as u8;
            }
        }
    });
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn fast_guided_rows_subsampled(
    config: FastGuidedFilterConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    integral: &mut Vec<u32>,
    squared_integral: &mut Vec<u64>,
    coeff_a: &mut Vec<f32>,
    coeff_b: &mut Vec<f32>,
    f32_integral: &mut Vec<f32>,
    low_luma: &mut Vec<u8>,
    width: usize,
    height: usize,
    subsampling: usize,
) -> EidosResult<()> {
    let low_width = width.div_ceil(subsampling);
    let low_height = height.div_ceil(subsampling);
    let low_pixels =
        low_width
            .checked_mul(low_height)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "guided-filter low-resolution dimensions overflow",
            })?;
    low_luma.resize(low_pixels, 0);
    for low_y in 0..low_height {
        let src_y = (low_y * subsampling).min(height - 1);
        let row = src.row(src_y)?;
        let data = row.data();
        for low_x in 0..low_width {
            let src_x = (low_x * subsampling).min(width - 1);
            low_luma[low_y * low_width + low_x] = data[src_x];
        }
    }

    let low_stride = low_width + 1;
    let low_integral_len =
        low_stride
            .checked_mul(low_height + 1)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "guided-filter low-resolution integral dimensions overflow",
            })?;
    integral.resize(low_integral_len, 0);
    squared_integral.resize(low_integral_len, 0);
    coeff_a.resize(low_pixels, 0.0);
    coeff_b.resize(low_pixels, 0.0);
    f32_integral.resize(low_integral_len, 0.0);
    build_luma_integrals_from_slice(low_luma, low_width, low_height, integral, squared_integral);

    let radius = (config.radius as usize).div_ceil(subsampling).max(1);
    for y in 0..low_height {
        for x in 0..low_width {
            let (x0, y0, x1, y1, area) = clamp_window(low_width, low_height, radius, x, y);
            let sum = integral_sum_u32(integral, low_stride, x0, y0, x1, y1) as f32;
            let sq_sum = integral_sum_u64(squared_integral, low_stride, x0, y0, x1, y1) as f32;
            let inv_area = 1.0 / area as f32;
            let mean = sum * inv_area;
            let corr = sq_sum * inv_area;
            let variance = (corr - mean * mean).max(0.0);
            let a = variance / (variance + config.epsilon);
            let b = mean - a * mean;
            let index = y * low_width + x;
            coeff_a[index] = a;
            coeff_b[index] = b;
        }
    }

    build_f32_integral(coeff_a, low_width, low_height, f32_integral);
    for y in 0..low_height {
        for x in 0..low_width {
            let (x0, y0, x1, y1, area) = clamp_window(low_width, low_height, radius, x, y);
            coeff_a[y * low_width + x] =
                integral_sum_f32(f32_integral, low_stride, x0, y0, x1, y1) / area as f32;
        }
    }

    build_f32_integral(coeff_b, low_width, low_height, f32_integral);
    for y in 0..low_height {
        for x in 0..low_width {
            let (x0, y0, x1, y1, area) = clamp_window(low_width, low_height, radius, x, y);
            coeff_b[y * low_width + x] =
                integral_sum_f32(f32_integral, low_stride, x0, y0, x1, y1) / area as f32;
        }
    }
    dst.for_each_row_mut(|y, mut row| {
        if let Ok(src_row) = src.row(y) {
            let src_data = src_row.data();
            let dst_data = row.data();
            let low_y = (y / subsampling).min(low_height - 1);
            for x in 0..width {
                let low_x = (x / subsampling).min(low_width - 1);
                let low_index = low_y * low_width + low_x;
                let q = coeff_a[low_index] * src_data[x] as f32 + coeff_b[low_index];
                dst_data[x] = q.round().clamp(0.0, 255.0) as u8;
            }
        }
    });
    Ok(())
}

fn build_luma_integrals(
    src: LumaRows<'_>,
    width: usize,
    height: usize,
    integral: &mut [u32],
    squared_integral: &mut [u64],
) -> EidosResult<()> {
    let stride = width + 1;
    integral.fill(0);
    squared_integral.fill(0);
    for y in 0..height {
        let row = src.row(y)?;
        let data = row.data();
        let mut row_sum = 0u32;
        let mut row_sq_sum = 0u64;
        for x in 0..width {
            let value = data[x] as u32;
            row_sum += value;
            row_sq_sum += u64::from(value * value);
            let dst_index = (y + 1) * stride + x + 1;
            integral[dst_index] = integral[y * stride + x + 1] + row_sum;
            squared_integral[dst_index] = squared_integral[y * stride + x + 1] + row_sq_sum;
        }
    }
    Ok(())
}

fn build_luma_integrals_from_slice(
    src: &[u8],
    width: usize,
    height: usize,
    integral: &mut [u32],
    squared_integral: &mut [u64],
) {
    let stride = width + 1;
    integral.fill(0);
    squared_integral.fill(0);
    for y in 0..height {
        let mut row_sum = 0u32;
        let mut row_sq_sum = 0u64;
        for x in 0..width {
            let value = src[y * width + x] as u32;
            row_sum += value;
            row_sq_sum += u64::from(value * value);
            let dst_index = (y + 1) * stride + x + 1;
            integral[dst_index] = integral[y * stride + x + 1] + row_sum;
            squared_integral[dst_index] = squared_integral[y * stride + x + 1] + row_sq_sum;
        }
    }
}

fn build_f32_integral(src: &[f32], width: usize, height: usize, integral: &mut [f32]) {
    let stride = width + 1;
    integral.fill(0.0);
    for y in 0..height {
        let mut row_sum = 0.0f32;
        for x in 0..width {
            row_sum += src[y * width + x];
            integral[(y + 1) * stride + x + 1] = integral[y * stride + x + 1] + row_sum;
        }
    }
}

#[inline(always)]
fn clamp_window(
    width: usize,
    height: usize,
    radius: usize,
    x: usize,
    y: usize,
) -> (usize, usize, usize, usize, usize) {
    let x0 = x.saturating_sub(radius);
    let y0 = y.saturating_sub(radius);
    let x1 = x.saturating_add(radius + 1).min(width);
    let y1 = y.saturating_add(radius + 1).min(height);
    let area = (x1 - x0) * (y1 - y0);
    (x0, y0, x1, y1, area)
}

#[inline(always)]
fn integral_sum_u32(
    integral: &[u32],
    stride: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
) -> u32 {
    integral[y1 * stride + x1] + integral[y0 * stride + x0]
        - integral[y0 * stride + x1]
        - integral[y1 * stride + x0]
}

#[inline(always)]
fn integral_sum_u64(
    integral: &[u64],
    stride: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
) -> u64 {
    integral[y1 * stride + x1] + integral[y0 * stride + x0]
        - integral[y0 * stride + x1]
        - integral[y1 * stride + x0]
}

#[inline(always)]
fn integral_sum_f32(
    integral: &[f32],
    stride: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
) -> f32 {
    integral[y1 * stride + x1] + integral[y0 * stride + x0]
        - integral[y0 * stride + x1]
        - integral[y1 * stride + x0]
}
