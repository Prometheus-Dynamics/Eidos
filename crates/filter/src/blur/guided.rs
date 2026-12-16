use super::*;
use crate::blur::guided_output::{guided_output_pixel, guided_output_row};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::time::Instant;
use eidos_frame::row_execution;
#[cfg(feature = "rayon")]
use rayon::prelude::*;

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
            expanded_rows: eidos_frame::worker_scratch::WorkerScratchPool::new(),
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
                    .saturating_mul(core::mem::size_of::<u32>()),
            )
            .saturating_add(
                self.squared_integral
                    .capacity()
                    .saturating_mul(core::mem::size_of::<u64>()),
            )
            .saturating_add(
                self.coeff_a
                    .capacity()
                    .saturating_mul(core::mem::size_of::<f32>()),
            )
            .saturating_add(
                self.coeff_b
                    .capacity()
                    .saturating_mul(core::mem::size_of::<f32>()),
            )
            .saturating_add(
                self.f32_integral
                    .capacity()
                    .saturating_mul(core::mem::size_of::<f32>()),
            )
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        FAST_GUIDED_FILTER_PATHS
    }

    pub fn apply(&mut self, args: FrameToFrameArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let output_format = args.dst.as_frame().descriptor().fourcc;
        let dimensions = CvDimensions::from(&descriptor);
        let timer = self
            .metrics
            .begin(descriptor.fourcc, output_format, dimensions, None);
        validate_same_dimensions_ref(args.src, args.dst.as_frame())?;
        validate_luma_dst(args.dst)?;
        validate_no_alias_if_required_ref(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        if self.config.epsilon < 0.0 || !self.config.epsilon.is_finite() {
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-filter::fast_guided_filter".to_owned(),
                reason: "epsilon must be finite and non-negative".to_owned(),
            });
        }

        let kernel = luma_filter_kernel(descriptor.fourcc, output_format)?;
        if !matches!(
            descriptor.fourcc,
            FourCc::R8
                | FourCc::GREY
                | FourCc::NV12
                | FourCc::NV21
                | FourCc::I420
                | FourCc::YU12
                | FourCc::YV12
        ) {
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
        let src = luma_source_ref(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        self.metrics
            .record_stage_timing(1, luma_start.elapsed().as_nanos());
        let dst_shape = args.dst.as_frame().plane_shape(0)?;
        if src_rows.len() != dst_shape.height || src_rows.width() != dst_shape.row_bytes {
            self.metrics.finish(timer);
            return Err(EidosError::IncompatibleFrames {
                reason: "guided-filter source luma shape and destination luma shape differ",
            });
        }

        let row_start = Instant::now();
        let (result, backend) = crate::backend::tally_route(
            CvBackendKind::ScalarSpecialized,
            u64::from(descriptor.width) * u64::from(descriptor.height),
            || {
                fast_guided_rows(
                    self.config,
                    &src_rows,
                    args.dst.as_frame_mut(),
                    &mut self.integral,
                    &mut self.squared_integral,
                    &mut self.coeff_a,
                    &mut self.coeff_b,
                    &mut self.f32_integral,
                    &mut self.low_luma,
                    &self.expanded_rows,
                )
            },
        );
        let (result, execution) = match result {
            Ok(report) => (Ok(()), Some(report)),
            Err(err) => (Err(err), None),
        };
        self.metrics
            .record_stage_timing(2, row_start.elapsed().as_nanos());
        if result.is_ok() {
            self.metrics.select_backend(backend);
            self.metrics.select_parallelism(
                if execution.is_some_and(|report| report.used_rayon()) {
                    CvParallelismKind::Rayon
                } else {
                    CvParallelismKind::Serial
                },
                execution.map_or(1, |report| report.worker_threads()),
            );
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

eidos_core::impl_cv_instrumented_op!(FastGuidedFilter, CvOperationId::FilterFastGuided);

#[allow(clippy::too_many_arguments)]
fn fast_guided_rows(
    config: FastGuidedFilterConfig,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
    integral: &mut Vec<u32>,
    squared_integral: &mut Vec<u64>,
    coeff_a: &mut Vec<f32>,
    coeff_b: &mut Vec<f32>,
    f32_integral: &mut Vec<f32>,
    low_luma: &mut Vec<u8>,
    expanded_rows: &ExpandedRows,
) -> EidosResult<row_execution::RowExecutionReport> {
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
            expanded_rows,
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
    let use_rayon = row_execution::auto_prefers_rayon(height, pixels);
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

    build_luma_integrals(src, width, height, integral, squared_integral, use_rayon)?;
    let radius = config.radius as usize;
    compute_guided_coefficients(
        integral,
        squared_integral,
        stride,
        width,
        height,
        radius,
        config.epsilon,
        coeff_a,
        coeff_b,
        use_rayon,
    );

    build_f32_integral(coeff_a, width, height, f32_integral, use_rayon);
    box_mean_coefficients(
        f32_integral,
        stride,
        width,
        height,
        radius,
        coeff_a,
        use_rayon,
    );

    build_f32_integral(coeff_b, width, height, f32_integral, use_rayon);
    box_mean_coefficients(
        f32_integral,
        stride,
        width,
        height,
        radius,
        coeff_b,
        use_rayon,
    );
    row_execution::for_each_visible_row_mut(dst, 0, |y, dst_data| {
        let src_row = src.row(y)?;
        let row = y * width..(y + 1) * width;
        guided_output_row_noted(
            output_row_source(src_row.data(), width)?,
            &coeff_a[row.clone()],
            &coeff_b[row],
            output_row_destination(dst_data, width)?,
        );
        Ok(())
    })
}

type ExpandedRows = eidos_frame::worker_scratch::WorkerScratchPool<(Vec<f32>, Vec<f32>)>;

#[allow(clippy::too_many_arguments)]
fn fast_guided_rows_subsampled(
    config: FastGuidedFilterConfig,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
    integral: &mut Vec<u32>,
    squared_integral: &mut Vec<u64>,
    coeff_a: &mut Vec<f32>,
    coeff_b: &mut Vec<f32>,
    f32_integral: &mut Vec<f32>,
    low_luma: &mut Vec<u8>,
    expanded_rows: &ExpandedRows,
    width: usize,
    height: usize,
    subsampling: usize,
) -> EidosResult<row_execution::RowExecutionReport> {
    let low_width = width.div_ceil(subsampling);
    let low_height = height.div_ceil(subsampling);
    let low_pixels =
        low_width
            .checked_mul(low_height)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "guided-filter low-resolution dimensions overflow",
            })?;
    let use_rayon = row_execution::auto_prefers_rayon(height, width.saturating_mul(height));
    low_luma.resize(low_pixels, 0);
    downsample_luma_nearest(
        src,
        width,
        height,
        subsampling,
        low_width,
        low_luma,
        use_rayon,
    )?;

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
    build_luma_integrals_from_slice(
        low_luma,
        low_width,
        low_height,
        integral,
        squared_integral,
        use_rayon,
    );

    let radius = (config.radius as usize).div_ceil(subsampling).max(1);
    compute_guided_coefficients(
        integral,
        squared_integral,
        low_stride,
        low_width,
        low_height,
        radius,
        config.epsilon,
        coeff_a,
        coeff_b,
        use_rayon,
    );

    build_f32_integral(coeff_a, low_width, low_height, f32_integral, use_rayon);
    box_mean_coefficients(
        f32_integral,
        low_stride,
        low_width,
        low_height,
        radius,
        coeff_a,
        use_rayon,
    );

    build_f32_integral(coeff_b, low_width, low_height, f32_integral, use_rayon);
    box_mean_coefficients(
        f32_integral,
        low_stride,
        low_width,
        low_height,
        radius,
        coeff_b,
        use_rayon,
    );
    // Each output row expands its low-resolution coefficient rows to full
    // width once, then runs the full-resolution output pass.
    row_execution::for_each_visible_row_mut_with_state(
        dst,
        0,
        || {
            expanded_rows.take_for_task(
                || (vec![0.0f32; width], vec![0.0f32; width]),
                |(a_row, b_row)| {
                    a_row.resize(width, 0.0);
                    b_row.resize(width, 0.0);
                    true
                },
            )
        },
        |rows, y, dst_data| {
            let (a_row, b_row) = &mut **rows;
            let src_row = src.row(y)?;
            let low_row = (y / subsampling).min(low_height - 1) * low_width;
            let low_a = &coeff_a[low_row..low_row + low_width];
            let low_b = &coeff_b[low_row..low_row + low_width];
            for (x, (a, b)) in a_row.iter_mut().zip(b_row.iter_mut()).enumerate() {
                let low_x = (x / subsampling).min(low_width - 1);
                *a = low_a[low_x];
                *b = low_b[low_x];
            }
            guided_output_row_noted(
                output_row_source(src_row.data(), width)?,
                a_row,
                b_row,
                output_row_destination(dst_data, width)?,
            );
            Ok(())
        },
    )
}

/// Writes one output row and notes the backend of its pixels. The default
/// build keeps the scalar pass: the portable arrays measured level with it
/// (1.00-1.02x at 1080p, re-measured with the half-away rounding primitive).
fn guided_output_row_noted(src: &[u8], a: &[f32], b: &[f32], dst: &mut [u8]) {
    if cfg!(any(feature = "simd", feature = "x86", feature = "neon")) {
        let (vector, backend) = guided_output_row(src, a, b, dst);
        crate::backend::note_vector_row(backend, dst.len(), vector);
        return;
    }
    for (((dst, &src), &a), &b) in dst.iter_mut().zip(src).zip(a).zip(b) {
        *dst = guided_output_pixel(src, a, b);
    }
    eidos_frame::backend_tally::note(CvBackendKind::ScalarSpecialized, dst.len());
}

fn output_row_source(row: &[u8], width: usize) -> EidosResult<&[u8]> {
    row.get(..width).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "guided-filter source row is shorter than visible width",
    })
}

fn output_row_destination(row: &mut [u8], width: usize) -> EidosResult<&mut [u8]> {
    row.get_mut(..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "guided-filter destination row is shorter than visible width",
        })
}

fn downsample_luma_nearest(
    src: &LumaRows<'_>,
    width: usize,
    height: usize,
    subsampling: usize,
    low_width: usize,
    low_luma: &mut [u8],
    use_rayon: bool,
) -> EidosResult<()> {
    #[cfg(feature = "rayon")]
    if use_rayon {
        return low_luma
            .par_chunks_mut(low_width)
            .enumerate()
            .try_for_each(|(low_y, out)| {
                let src_y = (low_y * subsampling).min(height - 1);
                let row = src.row(src_y)?;
                let data = row.data();
                for (low_x, dst) in out.iter_mut().enumerate() {
                    let src_x = (low_x * subsampling).min(width - 1);
                    *dst = data[src_x];
                }
                Ok(())
            });
    }
    let _ = use_rayon;
    for (low_y, out) in low_luma.chunks_mut(low_width).enumerate() {
        let src_y = (low_y * subsampling).min(height - 1);
        let row = src.row(src_y)?;
        let data = row.data();
        for (low_x, dst) in out.iter_mut().enumerate() {
            let src_x = (low_x * subsampling).min(width - 1);
            *dst = data[src_x];
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn compute_guided_coefficients(
    integral: &[u32],
    squared_integral: &[u64],
    stride: usize,
    width: usize,
    height: usize,
    radius: usize,
    epsilon: f32,
    coeff_a: &mut [f32],
    coeff_b: &mut [f32],
    use_rayon: bool,
) {
    let row_fn = |y: usize, a_row: &mut [f32], b_row: &mut [f32]| {
        for x in 0..width {
            let (x0, y0, x1, y1, area) = clamp_window(width, height, radius, x, y);
            let sum = integral_sum_u32(integral, stride, x0, y0, x1, y1) as f32;
            let sq_sum = integral_sum_u64(squared_integral, stride, x0, y0, x1, y1) as f32;
            let inv_area = 1.0 / area as f32;
            let mean = sum * inv_area;
            let corr = sq_sum * inv_area;
            let variance = (corr - mean * mean).max(0.0);
            let a = variance / (variance + epsilon);
            a_row[x] = a;
            b_row[x] = mean - a * mean;
        }
    };
    #[cfg(feature = "rayon")]
    if use_rayon {
        coeff_a
            .par_chunks_mut(width)
            .zip(coeff_b.par_chunks_mut(width))
            .enumerate()
            .for_each(|(y, (a_row, b_row))| row_fn(y, a_row, b_row));
        return;
    }
    let _ = use_rayon;
    for (y, (a_row, b_row)) in coeff_a
        .chunks_mut(width)
        .zip(coeff_b.chunks_mut(width))
        .enumerate()
    {
        row_fn(y, a_row, b_row);
    }
}

#[allow(clippy::too_many_arguments)]
fn box_mean_coefficients(
    integral: &[f32],
    stride: usize,
    width: usize,
    height: usize,
    radius: usize,
    coefficients: &mut [f32],
    use_rayon: bool,
) {
    let row_fn = |y: usize, row: &mut [f32]| {
        for (x, coefficient) in row.iter_mut().enumerate() {
            let (x0, y0, x1, y1, area) = clamp_window(width, height, radius, x, y);
            *coefficient = integral_sum_f32(integral, stride, x0, y0, x1, y1) / area as f32;
        }
    };
    #[cfg(feature = "rayon")]
    if use_rayon {
        coefficients
            .par_chunks_mut(width)
            .enumerate()
            .for_each(|(y, row)| row_fn(y, row));
        return;
    }
    let _ = use_rayon;
    for (y, row) in coefficients.chunks_mut(width).enumerate() {
        row_fn(y, row);
    }
}

fn build_luma_integrals(
    src: &LumaRows<'_>,
    width: usize,
    height: usize,
    integral: &mut [u32],
    squared_integral: &mut [u64],
    use_rayon: bool,
) -> EidosResult<()> {
    let stride = width + 1;
    integral.fill(0);
    squared_integral.fill(0);
    if !use_rayon {
        for y in 0..height {
            let row = src.row(y)?;
            let data = row
                .data()
                .get(..width)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "guided-filter source row is shorter than visible width",
                })?;
            let mut row_sum = 0u32;
            let mut row_sq_sum = 0u64;
            for (x, &sample) in data.iter().enumerate() {
                let value = sample as u32;
                row_sum += value;
                row_sq_sum += u64::from(value * value);
                let index = (y + 1) * stride + x + 1;
                integral[index] = integral[y * stride + x + 1] + row_sum;
                squared_integral[index] = squared_integral[y * stride + x + 1] + row_sq_sum;
            }
        }
        return Ok(());
    }

    #[cfg(feature = "rayon")]
    {
        let horizontal =
            |y: usize, integral_row: &mut [u32], squared_row: &mut [u64]| -> EidosResult<()> {
                let row = src.row(y)?;
                let data = row
                    .data()
                    .get(..width)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "guided-filter source row is shorter than visible width",
                    })?;
                let mut row_sum = 0u32;
                let mut row_sq_sum = 0u64;
                for (x, &sample) in data.iter().enumerate() {
                    let value = sample as u32;
                    row_sum += value;
                    row_sq_sum += u64::from(value * value);
                    integral_row[x + 1] = row_sum;
                    squared_row[x + 1] = row_sq_sum;
                }
                Ok(())
            };
        integral[stride..]
            .par_chunks_mut(stride)
            .zip(squared_integral[stride..].par_chunks_mut(stride))
            .enumerate()
            .try_for_each(|(y, (sum_row, square_row))| horizontal(y, sum_row, square_row))?;
        for y in 0..height {
            for x in 1..=width {
                let above = integral[y * stride + x];
                let index = (y + 1) * stride + x;
                integral[index] += above;
                let above_squared = squared_integral[y * stride + x];
                squared_integral[index] += above_squared;
            }
        }
        Ok(())
    }

    #[cfg(not(feature = "rayon"))]
    unreachable!("the row scheduler cannot select Rayon without the feature");
}

fn build_luma_integrals_from_slice(
    src: &[u8],
    width: usize,
    height: usize,
    integral: &mut [u32],
    squared_integral: &mut [u64],
    use_rayon: bool,
) {
    let stride = width + 1;
    integral.fill(0);
    squared_integral.fill(0);
    if !use_rayon {
        for y in 0..height {
            let mut row_sum = 0u32;
            let mut row_sq_sum = 0u64;
            for x in 0..width {
                let value = src[y * width + x] as u32;
                row_sum += value;
                row_sq_sum += u64::from(value * value);
                let index = (y + 1) * stride + x + 1;
                integral[index] = integral[y * stride + x + 1] + row_sum;
                squared_integral[index] = squared_integral[y * stride + x + 1] + row_sq_sum;
            }
        }
        return;
    }

    #[cfg(feature = "rayon")]
    {
        let horizontal = |y: usize, integral_row: &mut [u32], squared_row: &mut [u64]| {
            let mut row_sum = 0u32;
            let mut row_sq_sum = 0u64;
            for x in 0..width {
                let value = src[y * width + x] as u32;
                row_sum += value;
                row_sq_sum += u64::from(value * value);
                integral_row[x + 1] = row_sum;
                squared_row[x + 1] = row_sq_sum;
            }
        };
        integral[stride..]
            .par_chunks_mut(stride)
            .zip(squared_integral[stride..].par_chunks_mut(stride))
            .enumerate()
            .for_each(|(y, (sum_row, square_row))| horizontal(y, sum_row, square_row));
        for y in 0..height {
            for x in 1..=width {
                let above = integral[y * stride + x];
                let index = (y + 1) * stride + x;
                integral[index] += above;
                let above_squared = squared_integral[y * stride + x];
                squared_integral[index] += above_squared;
            }
        }
    }

    #[cfg(not(feature = "rayon"))]
    unreachable!("the row scheduler cannot select Rayon without the feature");
}

fn build_f32_integral(
    src: &[f32],
    width: usize,
    height: usize,
    integral: &mut [f32],
    use_rayon: bool,
) {
    let stride = width + 1;
    integral.fill(0.0);
    if !use_rayon {
        for y in 0..height {
            let mut row_sum = 0.0f32;
            for x in 0..width {
                row_sum += src[y * width + x];
                integral[(y + 1) * stride + x + 1] =
                    vertical_f32_sum(integral[y * stride + x + 1], row_sum);
            }
        }
        return;
    }

    #[cfg(feature = "rayon")]
    {
        let horizontal = |y: usize, integral_row: &mut [f32]| {
            let mut row_sum = 0.0f32;
            for x in 0..width {
                row_sum += src[y * width + x];
                integral_row[x + 1] = row_sum;
            }
        };
        integral[stride..]
            .par_chunks_mut(stride)
            .enumerate()
            .for_each(|(y, row)| horizontal(y, row));
        for y in 0..height {
            for x in 1..=width {
                let above = integral[y * stride + x];
                let index = (y + 1) * stride + x;
                // Preserve the legacy integral builder's operand order exactly;
                // this matters for bit-identical floating-point output.
                integral[index] = vertical_f32_sum(above, integral[index]);
            }
        }
    }

    #[cfg(not(feature = "rayon"))]
    unreachable!("the row scheduler cannot select Rayon without the feature");
}

#[inline(always)]
fn vertical_f32_sum(above: f32, row_prefix: f32) -> f32 {
    above + row_prefix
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
