use super::window_normalize::NormalizeRule;
use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::row_execution::ExecutionSummary;
use eidos_frame::window_stats::{
    IntegralRows, ParallelWindowStats, WindowStatsBuffers, integral_fits, window_fits,
};

impl IntegralMeanStddevNormalize {
    pub fn new(config: IntegralMeanStddevNormalizeConfig) -> Self {
        Self {
            config,
            integral: Vec::new(),
            wide_integral: Vec::new(),
            squared_integral: Vec::new(),
            window: WindowStatsBuffers::new(),
            parallel: ParallelWindowStats::new(),
            metrics: CvMetricsState::new(CvOperationId::FilterIntegralMeanStddevNormalize),
        }
    }

    pub fn config(&self) -> IntegralMeanStddevNormalizeConfig {
        self.config
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.integral
            .capacity()
            .saturating_mul(core::mem::size_of::<u32>())
            .saturating_add(
                self.wide_integral
                    .capacity()
                    .saturating_mul(core::mem::size_of::<u64>()),
            )
            .saturating_add(
                self.squared_integral
                    .capacity()
                    .saturating_mul(core::mem::size_of::<u64>()),
            )
            .saturating_add(self.window.capacity_bytes())
            .saturating_add(self.parallel.capacity_bytes())
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        let descriptor = args.frame.as_frame().descriptor();
        let Self {
            config,
            integral,
            wide_integral,
            squared_integral,
            window,
            parallel,
            metrics,
        } = self;
        metrics.measure(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            || {
                let (executor, backend) = tallied(|| {
                    integral_normalize(
                        *config,
                        IntegralScratch {
                            integral,
                            wide_integral,
                            squared_integral,
                        },
                        window,
                        parallel,
                        args.frame,
                    )
                })?;
                Ok(((), executor.on(in_place_luma_run(&descriptor, 2, backend))))
            },
        )
    }
}

/// The scalar route's integrals, kept across calls.
struct IntegralScratch<'a> {
    integral: &'a mut Vec<u32>,
    wide_integral: &'a mut Vec<u64>,
    squared_integral: &'a mut Vec<u64>,
}

fn integral_normalize(
    config: IntegralMeanStddevNormalizeConfig,
    scratch: IntegralScratch<'_>,
    window: &mut WindowStatsBuffers,
    parallel: &mut ParallelWindowStats,
    frame: &mut eidos_core::LumaFrame,
) -> EidosResult<ExecutionSummary> {
    validate_luma_dst(frame)?;
    validate_writable(frame.as_frame_mut())?;
    if config.target_stddev == 0 || config.min_stddev == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "integral mean/stddev normalization stddev values must be non-zero",
        });
    }

    let shape = frame.as_frame().plane_shape(0)?;
    let width = shape.width;
    let height = shape.height;
    let rule = NormalizeRule::new(config.target_mean, config.target_stddev, config.min_stddev);
    if window_fits(config.radius, width, height) && integral_fits(width, height) {
        // Under Rayon the rows run from a copy of the frame over sliding box
        // sums, which equal the wrapping integral sums while both fit.
        if let Some(executor) = parallel.run_in_place(rule, config.radius, frame.as_frame_mut())? {
            return Ok(executor);
        }
        return integral_normalize_rows(rule, config.radius, window, frame, width, height)
            .map(|()| ExecutionSummary::serial());
    }
    let mutability = frame.as_frame().mutability();
    let mut write = frame
        .as_frame_mut()
        .write()
        .ok_or(EidosError::FrameNotWritable { mutability })?;
    let Some(plane) = write.plane(0) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "integral mean/stddev normalize frame has no luma plane",
        });
    };
    let stride = plane.stride;
    let data = plane.data;
    let planes = IntegralPlanes {
        data,
        stride,
        width,
        height,
    };
    // A wrapping u32 integral gives every window's exact sum while no window
    // sums past u32 (2^32 / 255 pixels), however large the frame.
    let side = config.radius.saturating_mul(2).saturating_add(1);
    let largest_window = side.min(width.max(1)) as u64 * side.min(height.max(1)) as u64;
    if largest_window.saturating_mul(255) <= u64::from(u32::MAX) {
        planes.normalize(
            rule,
            config.radius,
            scratch.integral,
            scratch.squared_integral,
        )
    } else {
        planes.normalize(
            rule,
            config.radius,
            scratch.wide_integral,
            scratch.squared_integral,
        )
    }
    .map(|()| ExecutionSummary::serial())
}

/// A cell of the scalar route's integral image: wrapping, so window sums
/// are exact while they fit the cell.
trait IntegralCell: Copy + Default {
    fn wrapping_add_value(self, value: Self) -> Self;
    fn from_row_sum(sum: u64) -> Self;
    fn window_sum(bottom_right: Self, top_left: Self, top_right: Self, bottom_left: Self) -> u64;
}

impl IntegralCell for u32 {
    #[inline(always)]
    fn wrapping_add_value(self, value: Self) -> Self {
        self.wrapping_add(value)
    }

    #[inline(always)]
    fn from_row_sum(sum: u64) -> Self {
        sum as u32
    }

    #[inline(always)]
    fn window_sum(bottom_right: Self, top_left: Self, top_right: Self, bottom_left: Self) -> u64 {
        u64::from(
            bottom_right
                .wrapping_add(top_left)
                .wrapping_sub(top_right)
                .wrapping_sub(bottom_left),
        )
    }
}

impl IntegralCell for u64 {
    #[inline(always)]
    fn wrapping_add_value(self, value: Self) -> Self {
        self.wrapping_add(value)
    }

    #[inline(always)]
    fn from_row_sum(sum: u64) -> Self {
        sum
    }

    #[inline(always)]
    fn window_sum(bottom_right: Self, top_left: Self, top_right: Self, bottom_left: Self) -> u64 {
        bottom_right
            .wrapping_add(top_left)
            .wrapping_sub(top_right)
            .wrapping_sub(bottom_left)
    }
}

struct IntegralPlanes<'a> {
    data: &'a mut [u8],
    stride: usize,
    width: usize,
    height: usize,
}

impl IntegralPlanes<'_> {
    fn normalize<T: IntegralCell>(
        self,
        rule: NormalizeRule,
        radius: usize,
        integral: &mut Vec<T>,
        squared_integral: &mut Vec<u64>,
    ) -> EidosResult<()> {
        let Self {
            data,
            stride,
            width,
            height,
        } = self;
        let integral_stride = width.saturating_add(1);
        let integral_len = integral_stride.saturating_mul(height.saturating_add(1));
        integral.clear();
        squared_integral.clear();
        integral.resize(integral_len, T::default());
        squared_integral.resize(integral_len, 0);

        for y in 0..height {
            let row = integral_normalize_row(data, stride, y, "source")?;
            let mut row_sum = 0u64;
            let mut row_squared_sum = 0u64;
            for (x, &sample) in row.iter().enumerate().take(width) {
                let value = u64::from(sample);
                row_sum += value;
                row_squared_sum += value * value;
                integral[(y + 1) * integral_stride + x + 1] = integral[y * integral_stride + x + 1]
                    .wrapping_add_value(T::from_row_sum(row_sum));
                squared_integral[(y + 1) * integral_stride + x + 1] =
                    squared_integral[y * integral_stride + x + 1].saturating_add(row_squared_sum);
            }
        }

        for y in 0..height {
            let y0 = y.saturating_sub(radius);
            let y1 = y.saturating_add(radius).saturating_add(1).min(height);
            let row = integral_normalize_row_mut(data, stride, y, "destination")?;
            for (x, pixel) in row.iter_mut().enumerate().take(width) {
                let x0 = x.saturating_sub(radius);
                let x1 = x.saturating_add(radius).saturating_add(1).min(width);
                let sum = T::window_sum(
                    integral[y1 * integral_stride + x1],
                    integral[y0 * integral_stride + x0],
                    integral[y0 * integral_stride + x1],
                    integral[y1 * integral_stride + x0],
                );
                let squared_sum =
                    integral_sum_u64(squared_integral, integral_stride, x0, y0, x1, y1);
                let count = (x1 - x0).saturating_mul(y1 - y0).max(1) as f32;
                *pixel = rule.value(*pixel, sum, squared_sum, count);
            }
        }
        Ok(())
    }
}

/// The window route: a wrapping integral image, then every row normalized
/// in place on the vector layer.
fn integral_normalize_rows(
    rule: NormalizeRule,
    radius: usize,
    window: &mut WindowStatsBuffers,
    frame: &mut eidos_core::LumaFrame,
    width: usize,
    height: usize,
) -> EidosResult<()> {
    let (mut integral, values) = IntegralRows::new(window, width, height);
    let mutability = frame.as_frame().mutability();
    let mut write = frame
        .as_frame_mut()
        .write()
        .ok_or(EidosError::FrameNotWritable { mutability })?;
    let Some(plane) = write.plane(0) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "integral mean/stddev normalize frame has no luma plane",
        });
    };
    let stride = plane.stride;
    let data = plane.data;
    for y in 0..height {
        integral.push_row(y, integral_normalize_row(data, stride, y, "source")?);
    }
    for y in 0..height {
        let row = &mut integral_normalize_row_mut(data, stride, y, "destination")?[..width];
        values.copy_from_slice(row);
        integral.window_row(rule, radius, y, values, row);
    }
    Ok(())
}

eidos_core::impl_cv_instrumented_op!(
    IntegralMeanStddevNormalize,
    CvOperationId::FilterIntegralMeanStddevNormalize,
    paths = &INTEGRAL_NORMALIZE_PATHS
);

const INTEGRAL_NORMALIZE_PATHS: [CvPathDeclaration; 2] =
    in_place_luma_paths(CvOperationId::FilterIntegralMeanStddevNormalize, 2, true);

fn integral_normalize_row<'a>(
    data: &'a [u8],
    stride: usize,
    y: usize,
    phase: &'static str,
) -> EidosResult<&'a [u8]> {
    let row_start = y.saturating_mul(stride);
    data.get(row_start..row_start.saturating_add(stride)).ok_or(
        EidosError::InvalidFrameDescriptor {
            reason: if phase == "source" {
                "integral mean/stddev normalize source row is outside frame data"
            } else {
                "integral mean/stddev normalize row is outside frame data"
            },
        },
    )
}

fn integral_normalize_row_mut<'a>(
    data: &'a mut [u8],
    stride: usize,
    y: usize,
    phase: &'static str,
) -> EidosResult<&'a mut [u8]> {
    let row_start = y.saturating_mul(stride);
    data.get_mut(row_start..row_start.saturating_add(stride))
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: if phase == "destination" {
                "integral mean/stddev normalize destination row is outside frame data"
            } else {
                "integral mean/stddev normalize row is outside frame data"
            },
        })
}

fn integral_sum_u64(
    integral: &[u64],
    stride: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
) -> u64 {
    integral[y1 * stride + x1]
        .saturating_add(integral[y0 * stride + x0])
        .saturating_sub(integral[y0 * stride + x1])
        .saturating_sub(integral[y1 * stride + x0])
}
