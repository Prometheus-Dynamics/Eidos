use crate::helpers::{copy_pixel, validate_compatible_format};
use crate::{EidosResult, Interpolation, NearestResizer, ResizeArgs, ResizeRoiArgs};
use eidos_core::{
    CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvOperationId, CvOperationMetrics,
    CvPathDeclaration, CvPathKind, CvPathPolicy, EidosError, FourCc,
};
use eidos_frame::{validate_no_alias_if_required, validate_readable, validate_writable};

impl NearestResizer {
    pub fn new() -> Self {
        Self {
            metrics: eidos_core::CvMetricsState::new(CvOperationId::GeometryNearestResize),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        NEAREST_RESIZE_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn apply(&mut self, args: ResizeArgs<'_>) -> EidosResult<()> {
        let src_descriptor = args.src.descriptor();
        let dst_descriptor = args.dst.descriptor();
        let timer = self.metrics.begin(
            src_descriptor.fourcc,
            dst_descriptor.fourcc,
            CvDimensions {
                width: src_descriptor.width,
                height: src_descriptor.height,
            },
            None,
        );
        validate_compatible_format(args.src, args.dst)?;
        validate_no_alias_if_required(args.src, args.dst)?;
        let kernel = nearest_resize_kernel(src_descriptor.fourcc, dst_descriptor.fourcc)?;
        validate_readable(args.src)?;
        validate_writable(args.dst)?;
        let bpp = kernel.bytes_per_pixel as usize;
        let src_width = args.src.descriptor().width as usize;
        let src_height = args.src.descriptor().height as usize;
        let dst_width = args.dst.descriptor().width as usize;
        let dst_height = args.dst.descriptor().height as usize;
        if src_width == 0 || src_height == 0 || dst_width == 0 || dst_height == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "resize source and destination dimensions must be non-zero",
            });
        }
        self.metrics.select_path(kernel.path_kind);
        let src_rows = args.src.visible_rows(0)?;
        let mut dst_rows = args.dst.visible_rows_mut(0)?;

        if args.interpolation == Interpolation::Linear {
            let result = resize_linear(
                src_rows,
                &mut dst_rows,
                src_width,
                src_height,
                dst_width,
                bpp,
            );
            self.finish_resize_metrics(timer, result, src_width, src_height, dst_width, dst_height)
        } else if args.interpolation == Interpolation::Area {
            let result = resize_area_downscale(
                src_rows,
                &mut dst_rows,
                src_width,
                src_height,
                dst_width,
                bpp,
            );
            self.finish_resize_metrics(timer, result, src_width, src_height, dst_width, dst_height)
        } else {
            if args.interpolation != Interpolation::Nearest {
                return Err(EidosError::IncompatibleFrames {
                    reason: "unsupported resize interpolation",
                });
            }
            let mut result = Ok(());
            dst_rows.for_each_row_mut(|dy, mut dst_row| {
                if result.is_err() {
                    return;
                }
                let sy = dy.saturating_mul(src_height) / dst_height;
                let Some(src_row) = src_rows.row(sy) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "resize source row is outside frame data",
                    });
                    return;
                };
                for dx in 0..dst_width {
                    let sx = dx.saturating_mul(src_width) / dst_width;
                    if let Err(err) =
                        copy_pixel(src_row.data(), dst_row.data(), sx, dx, bpp, "resize")
                    {
                        result = Err(err);
                        return;
                    }
                }
            });
            self.finish_resize_metrics(timer, result, src_width, src_height, dst_width, dst_height)
        }
    }

    pub fn apply_roi(&mut self, args: ResizeRoiArgs<'_>) -> EidosResult<()> {
        let src_descriptor = args.src.descriptor();
        let dst_descriptor = args.dst.descriptor();
        let timer = self.metrics.begin(
            src_descriptor.fourcc,
            dst_descriptor.fourcc,
            CvDimensions {
                width: src_descriptor.width,
                height: src_descriptor.height,
            },
            Some(CvDimensions {
                width: args.src_roi.width,
                height: args.src_roi.height,
            }),
        );
        validate_compatible_format(args.src, args.dst)?;
        validate_no_alias_if_required(args.src, args.dst)?;
        let kernel = nearest_resize_kernel(src_descriptor.fourcc, dst_descriptor.fourcc)?;
        validate_readable(args.src)?;
        validate_writable(args.dst)?;
        let bpp = kernel.bytes_per_pixel as usize;
        let src_width = args.src.descriptor().width as usize;
        let src_height = args.src.descriptor().height as usize;
        if args.src_roi.x < 0
            || args.src_roi.y < 0
            || args.src_roi.width == 0
            || args.src_roi.height == 0
            || args.src_roi.right() as usize > src_width
            || args.src_roi.bottom() as usize > src_height
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "resize ROI must be inside source bounds",
            });
        }
        let dst_width = args.dst.descriptor().width as usize;
        let dst_height = args.dst.descriptor().height as usize;
        if dst_width == 0 || dst_height == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "resize destination dimensions must be non-zero",
            });
        }
        self.metrics.select_path(kernel.path_kind);
        let src_rows = args.src.visible_rows(0)?;
        let mut dst_rows = args.dst.visible_rows_mut(0)?;
        let result = match args.interpolation {
            Interpolation::Nearest => resize_roi_nearest(
                src_rows,
                &mut dst_rows,
                args.src_roi,
                dst_width,
                dst_height,
                bpp,
            ),
            Interpolation::Linear => resize_roi_linear(
                src_rows,
                &mut dst_rows,
                args.src_roi,
                dst_width,
                dst_height,
                bpp,
            ),
            Interpolation::Area | Interpolation::Cubic | Interpolation::Lanczos3 => {
                Err(EidosError::IncompatibleFrames {
                    reason: "ROI resize supports nearest and linear interpolation",
                })
            }
        };
        self.finish_resize_metrics(
            timer,
            result,
            args.src_roi.width as usize,
            args.src_roi.height as usize,
            dst_width,
            dst_height,
        )
    }

    fn finish_resize_metrics(
        &mut self,
        timer: eidos_core::CvTimer,
        result: EidosResult<()>,
        src_width: usize,
        src_height: usize,
        dst_width: usize,
        dst_height: usize,
    ) -> EidosResult<()> {
        if result.is_ok() {
            self.metrics.record_pixels(
                src_width.saturating_mul(src_height) as u64,
                dst_width.saturating_mul(dst_height) as u64,
            );
        }
        self.metrics.finish(timer);
        result
    }
}

impl Default for NearestResizer {
    fn default() -> Self {
        Self::new()
    }
}

impl CvInstrumentedOp for NearestResizer {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::GeometryNearestResize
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct NearestResizeKernel {
    format: FourCc,
    path_kind: CvPathKind,
    bytes_per_pixel: u8,
}

macro_rules! nearest_resize_kernels {
    ($(($format:expr, $bpp:expr)),+ $(,)?) => {
        const NEAREST_RESIZE_KERNELS: &[NearestResizeKernel] = &[
            $(
                NearestResizeKernel {
                    format: $format,
                    path_kind: CvPathKind::Native,
                    bytes_per_pixel: $bpp,
                },
            )+
        ];

        const NEAREST_RESIZE_PATHS: &[CvPathDeclaration] = &[
            $(
                resize_path($format, $bpp),
            )+
        ];
    };
}

nearest_resize_kernels! {
    (FourCc::R8, 1),
    (FourCc::GREY, 1),
    (FourCc::RG24, 3),
    (FourCc::RGB3, 3),
    (FourCc::BGR3, 3),
    (FourCc::BG24, 3),
    (FourCc::RGBA, 4),
    (FourCc::BGRA, 4),
}

fn nearest_resize_kernel(
    input_format: FourCc,
    output_format: FourCc,
) -> EidosResult<&'static NearestResizeKernel> {
    if input_format != output_format {
        return Err(EidosError::IncompatibleFrames {
            reason: "nearest resize requires matching source and destination formats",
        });
    }
    NEAREST_RESIZE_KERNELS
        .iter()
        .find(|kernel| kernel.format == input_format)
        .ok_or(EidosError::UnsupportedFormat {
            fourcc: input_format,
        })
}

const fn resize_path(fourcc: FourCc, bytes_per_pixel: u8) -> CvPathDeclaration {
    CvPathDeclaration::new(
        CvOperationId::GeometryNearestResize,
        CvPathKind::Native,
        fourcc,
        fourcc,
        bytes_per_pixel,
        bytes_per_pixel,
    )
}

fn resize_roi_nearest(
    src_rows: eidos_core::VisibleRows<'_>,
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
    roi: crate::RectI,
    dst_width: usize,
    dst_height: usize,
    bpp: usize,
) -> EidosResult<()> {
    let roi_w = roi.width as usize;
    let roi_h = roi.height as usize;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() {
            return;
        }
        let sy = roi.y as usize + dy.saturating_mul(roi_h) / dst_height;
        let Some(src_row) = src_rows.row(sy) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "ROI resize source row is outside frame data",
            });
            return;
        };
        for dx in 0..dst_width {
            let sx = roi.x as usize + dx.saturating_mul(roi_w) / dst_width;
            if let Err(err) = copy_pixel(src_row.data(), dst_row.data(), sx, dx, bpp, "resize") {
                result = Err(err);
                return;
            }
        }
    });
    result
}

fn resize_roi_linear(
    src_rows: eidos_core::VisibleRows<'_>,
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
    roi: crate::RectI,
    dst_width: usize,
    dst_height: usize,
    bpp: usize,
) -> EidosResult<()> {
    let roi_w = roi.width as usize;
    let roi_h = roi.height as usize;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() {
            return;
        }
        let fy = if dst_height <= 1 {
            0.0
        } else {
            dy as f32 * (roi_h - 1) as f32 / (dst_height - 1) as f32
        };
        let y0 = roi.y as usize + fy.floor() as usize;
        let y1 = (y0 + 1).min(roi.bottom() as usize - 1);
        let wy = fy - fy.floor();
        let (Some(row0), Some(row1)) = (src_rows.row(y0), src_rows.row(y1)) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "linear ROI resize source row is outside frame data",
            });
            return;
        };
        for dx in 0..dst_width {
            let fx = if dst_width <= 1 {
                0.0
            } else {
                dx as f32 * (roi_w - 1) as f32 / (dst_width - 1) as f32
            };
            let x0 = roi.x as usize + fx.floor() as usize;
            let x1 = (x0 + 1).min(roi.right() as usize - 1);
            let wx = fx - fx.floor();
            for channel in 0..bpp {
                let p00 = row0.data()[x0 * bpp + channel] as f32;
                let p10 = row0.data()[x1 * bpp + channel] as f32;
                let p01 = row1.data()[x0 * bpp + channel] as f32;
                let p11 = row1.data()[x1 * bpp + channel] as f32;
                let top = p00 + (p10 - p00) * wx;
                let bottom = p01 + (p11 - p01) * wx;
                dst_row.data()[dx * bpp + channel] =
                    (top + (bottom - top) * wy).round().clamp(0.0, 255.0) as u8;
            }
        }
    });
    result
}
pub(crate) fn resize_linear(
    src_rows: eidos_core::VisibleRows<'_>,
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    bpp: usize,
) -> EidosResult<()> {
    let dst_height = dst_rows.len();
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() {
            return;
        }
        let fy = if dst_height <= 1 {
            0.0
        } else {
            dy as f32 * (src_height - 1) as f32 / (dst_height - 1) as f32
        };
        let y0 = fy.floor() as usize;
        let y1 = (y0 + 1).min(src_height - 1);
        let wy = fy - y0 as f32;
        let (Some(row0), Some(row1)) = (src_rows.row(y0), src_rows.row(y1)) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "linear resize source row is outside frame data",
            });
            return;
        };
        for dx in 0..dst_width {
            let fx = if dst_width <= 1 {
                0.0
            } else {
                dx as f32 * (src_width - 1) as f32 / (dst_width - 1) as f32
            };
            let x0 = fx.floor() as usize;
            let x1 = (x0 + 1).min(src_width - 1);
            let wx = fx - x0 as f32;
            for channel in 0..bpp {
                let p00 = row0.data()[x0 * bpp + channel] as f32;
                let p10 = row0.data()[x1 * bpp + channel] as f32;
                let p01 = row1.data()[x0 * bpp + channel] as f32;
                let p11 = row1.data()[x1 * bpp + channel] as f32;
                let top = p00 + (p10 - p00) * wx;
                let bottom = p01 + (p11 - p01) * wx;
                dst_row.data()[dx * bpp + channel] =
                    (top + (bottom - top) * wy).round().clamp(0.0, 255.0) as u8;
            }
        }
    });
    result
}

pub(crate) fn resize_area_downscale(
    src_rows: eidos_core::VisibleRows<'_>,
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    bpp: usize,
) -> EidosResult<()> {
    let dst_height = dst_rows.len();
    if !src_width.is_multiple_of(dst_width) || !src_height.is_multiple_of(dst_height) {
        return Err(EidosError::IncompatibleFrames {
            reason: "area resize requires integer downscale ratios",
        });
    }
    let scale_x = src_width / dst_width;
    let scale_y = src_height / dst_height;
    let area = (scale_x * scale_y) as u32;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() {
            return;
        }
        for dx in 0..dst_width {
            let mut sums = [0u32; 4];
            for oy in 0..scale_y {
                let Some(src_row) = src_rows.row(dy * scale_y + oy) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "area resize source row is outside frame data",
                    });
                    return;
                };
                for ox in 0..scale_x {
                    let start = ((dx * scale_x) + ox) * bpp;
                    for (channel, sum) in sums.iter_mut().enumerate().take(bpp) {
                        *sum += src_row.data()[start + channel] as u32;
                    }
                }
            }
            let dst_start = dx * bpp;
            for (channel, sum) in sums.iter().enumerate().take(bpp) {
                dst_row.data()[dst_start + channel] = ((*sum + (area / 2)) / area) as u8;
            }
        }
    });
    result
}
