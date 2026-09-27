use super::*;
use crate::edges::baseline::{
    SobelLikeKernel, edge_3x3_clamp_rows_vector, edge_3x3_ring_bytes, edge_luma_row,
    gradient_materialized_luma_clamp_row, gradient_yuyv_luma_ring_clamp_rows,
    laplacian_packed_luma_ring_clamp_rows, materialize_yuyv_luma_plane_parallel,
    prewitt_packed_luma_ring_clamp_rows, roberts_packed_luma_ring_clamp_rows,
    scharr_packed_luma_ring_clamp_rows, sobel_packed_luma_ring_clamp_rows,
};

edge_filter_paths!(
    EDGE_LUMA_PATHS,
    edge_luma_path,
    CvOperationId::FilterEdgeLuma
);

impl EdgeLuma {
    pub fn new(config: EdgeConfig) -> Self {
        Self::new_with_operation_id(config, CvOperationId::FilterEdgeLuma)
    }

    pub(crate) fn new_with_operation_id(config: EdgeConfig, operation_id: CvOperationId) -> Self {
        Self {
            config,
            luma_scratch: Vec::new(),
            metrics: CvMetricsState::new(operation_id),
        }
    }

    pub fn config(&self) -> EdgeConfig {
        self.config
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.luma_scratch.capacity()
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        EDGE_LUMA_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn apply(&mut self, args: EdgeArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let output_format = args.dst.as_frame().descriptor().fourcc;
        let dimensions = CvDimensions::from(&descriptor);
        let timer = self
            .metrics
            .begin(descriptor.fourcc, output_format, dimensions, None);
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_edge_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let kernel = luma_filter_kernel(descriptor.fourcc, output_format)?;
        if self.path_policy() == CvPathPolicy::RequireNative && !kernel.path_kind.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, kernel.path_kind);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-filter::edge_luma".to_owned(),
                reason: "selected edge path is not native".to_owned(),
            });
        }
        self.metrics.select_path(kernel.path_kind);

        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        let dst_shape = args.dst.as_frame().plane_shape(0)?;
        if src_rows.len() != dst_shape.height || src_rows.width() != dst_shape.row_bytes {
            return Err(EidosError::IncompatibleFrames {
                reason: "edge source luma shape and destination edge shape differ",
            });
        }

        let vector_route = edge_3x3_vector_route_applies(self.config);
        let mut tallied_backend = None;
        let mut transient_scratch = 0usize;
        let packed_ring = !vector_route
            && self.config.border == BorderMode::Clamp
            && matches!(src_rows.kind(), LumaSourceKind::PackedColor(_));
        let yuyv_gradient = yuyv_gradient_kernel(self.config, src_rows.kind());
        let yuyv_gradient_rayon = if yuyv_gradient.is_some() {
            let visible_bytes = src_rows.width().checked_mul(src_rows.len()).ok_or(
                EidosError::InvalidFrameDescriptor {
                    reason: "YUYV gradient visible byte count overflowed",
                },
            )?;
            row_execution::auto_prefers_rayon(src_rows.len(), visible_bytes)
        } else {
            false
        };
        let (result, execution) = if vector_route {
            match edge_3x3_clamp_rows_vector(self.config.kernel, src_rows, args.dst.as_frame_mut())
            {
                Ok((report, backend)) => {
                    tallied_backend = Some(backend);
                    transient_scratch =
                        edge_3x3_ring_bytes(src_rows).saturating_mul(report.worker_threads());
                    (Ok(()), Some(report))
                }
                Err(err) => (Err(err), None),
            }
        } else if packed_ring {
            let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
            let result = match self.config.kernel {
                EdgeKernel::Sobel => sobel_packed_luma_ring_clamp_rows(
                    src_rows,
                    &mut dst_rows,
                    &mut self.luma_scratch,
                ),
                EdgeKernel::Laplacian => laplacian_packed_luma_ring_clamp_rows(
                    src_rows,
                    &mut dst_rows,
                    &mut self.luma_scratch,
                ),
                EdgeKernel::Scharr => scharr_packed_luma_ring_clamp_rows(
                    src_rows,
                    &mut dst_rows,
                    &mut self.luma_scratch,
                ),
                EdgeKernel::Prewitt => prewitt_packed_luma_ring_clamp_rows(
                    src_rows,
                    &mut dst_rows,
                    &mut self.luma_scratch,
                ),
                EdgeKernel::Roberts => roberts_packed_luma_ring_clamp_rows(
                    src_rows,
                    &mut dst_rows,
                    &mut self.luma_scratch,
                ),
            };
            (result, None)
        } else if let Some(gradient) = yuyv_gradient {
            if yuyv_gradient_rayon {
                match materialize_yuyv_luma_plane_parallel(src_rows, &mut self.luma_scratch) {
                    Ok(()) => {
                        let width = src_rows.width();
                        let height = src_rows.len();
                        let luma = self.luma_scratch.as_slice();
                        match row_execution::for_each_visible_row_mut(
                            args.dst.as_frame_mut(),
                            0,
                            |y, dst| {
                                gradient_materialized_luma_clamp_row(
                                    luma, width, height, y, gradient, dst,
                                )
                            },
                        ) {
                            Ok(report) => (Ok(()), Some(report)),
                            Err(err) => (Err(err), None),
                        }
                    }
                    Err(err) => (Err(err), None),
                }
            } else {
                let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
                (
                    gradient_yuyv_luma_ring_clamp_rows(
                        src_rows,
                        &mut dst_rows,
                        &mut self.luma_scratch,
                        gradient,
                    ),
                    None,
                )
            }
        } else {
            match row_execution::for_each_visible_row_mut(args.dst.as_frame_mut(), 0, |y, dst| {
                edge_luma_row(self.config, src_rows, y, dst)
            }) {
                Ok(report) => (Ok(()), Some(report)),
                Err(err) => (Err(err), None),
            }
        };

        if result.is_ok() {
            self.metrics
                .select_backend(tallied_backend.unwrap_or_else(|| {
                    edge_luma_backend(
                        self.config,
                        src_rows.kind(),
                        src_rows.width(),
                        yuyv_gradient.is_some(),
                    )
                }));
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
                .record_scratch_high_water(self.scratch_capacity_bytes() + transient_scratch);
        }
        self.metrics.finish(timer);
        result
    }
}

/// Whether the vector-layer 3x3 route writes this configuration, chosen by
/// measurement against the retained routes:
///
/// - Laplacian, every vector build: faster than the retained SSE2 native
///   kernel and the scalar derived-luma routes.
/// - Sobel and Scharr on `wide` only: level with its scalar-backed routes.
///   The x86 and NEON builds keep their hand-written gradient kernels.
/// - Prewitt never: its exact 16-bit division by three is slower than every
///   retained route.
fn edge_3x3_vector_route_applies(config: EdgeConfig) -> bool {
    const HAND_GRADIENTS: bool = cfg!(any(
        all(
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        ),
        all(feature = "neon", target_arch = "aarch64")
    ));
    config.border == BorderMode::Clamp
        && match config.kernel {
            EdgeKernel::Laplacian => cfg!(any(feature = "simd", feature = "x86", feature = "neon")),
            EdgeKernel::Sobel | EdgeKernel::Scharr => cfg!(feature = "simd") && !HAND_GRADIENTS,
            EdgeKernel::Prewitt | EdgeKernel::Roberts => false,
        }
}

fn yuyv_gradient_kernel(config: EdgeConfig, source: LumaSourceKind) -> Option<SobelLikeKernel> {
    if config.border != BorderMode::Clamp || !matches!(source, LumaSourceKind::Yuyv) {
        return None;
    }
    match config.kernel {
        EdgeKernel::Sobel => Some(SobelLikeKernel::Sobel),
        EdgeKernel::Prewitt => Some(SobelLikeKernel::Prewitt),
        EdgeKernel::Scharr => Some(SobelLikeKernel::Scharr),
        EdgeKernel::Laplacian | EdgeKernel::Roberts => None,
    }
}

fn edge_luma_backend(
    config: EdgeConfig,
    source: LumaSourceKind,
    width: usize,
    materialized_yuyv_gradient: bool,
) -> CvBackendKind {
    if config.border != BorderMode::Clamp || config.kernel == EdgeKernel::Roberts {
        return CvBackendKind::ScalarSpecialized;
    }
    let vectorized = match config.kernel {
        EdgeKernel::Sobel | EdgeKernel::Prewitt | EdgeKernel::Scharr => {
            !matches!(source, LumaSourceKind::Yuyv) || materialized_yuyv_gradient
        }
        // Vector builds run Laplacian on the vector-layer route.
        EdgeKernel::Laplacian => false,
        EdgeKernel::Roberts => false,
    };
    if !vectorized {
        return CvBackendKind::ScalarSpecialized;
    }
    edge_vector_backend(config, source, width)
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
fn edge_vector_backend(
    _config: EdgeConfig,
    _source: LumaSourceKind,
    width: usize,
) -> CvBackendKind {
    if width >= 18 {
        CvBackendKind::Neon
    } else {
        CvBackendKind::ScalarSpecialized
    }
}

#[cfg(all(
    not(all(feature = "neon", target_arch = "aarch64")),
    feature = "x86",
    any(target_arch = "x86", target_arch = "x86_64")
))]
fn edge_vector_backend(config: EdgeConfig, source: LumaSourceKind, width: usize) -> CvBackendKind {
    let features = eidos_core::detected_x86_features();
    if matches!(
        config.kernel,
        EdgeKernel::Sobel | EdgeKernel::Prewitt | EdgeKernel::Scharr
    ) && width >= 18
        && matches!(source, LumaSourceKind::Native | LumaSourceKind::Nv12)
        && features.supports(eidos_core::X86Feature::Avx2)
    {
        return CvBackendKind::X86Avx2;
    }
    if matches!(
        source,
        LumaSourceKind::PackedColor(PackedChannels::Rgba | PackedChannels::Bgra)
    ) && width >= 18
        && features.supports(eidos_core::X86Feature::Avx2)
    {
        return CvBackendKind::X86Avx2;
    }
    if width >= 10
        && matches!(source, LumaSourceKind::PackedColor(_))
        && features.supports(eidos_core::X86Feature::Ssse3)
    {
        return CvBackendKind::X86Ssse3;
    }
    if width >= 10 && features.supports(eidos_core::X86Feature::Sse2) {
        return CvBackendKind::X86Sse2;
    }
    CvBackendKind::ScalarSpecialized
}

#[cfg(all(
    feature = "simd",
    not(any(
        all(feature = "neon", target_arch = "aarch64"),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    ))
))]
fn edge_vector_backend(config: EdgeConfig, _source: LumaSourceKind, width: usize) -> CvBackendKind {
    if matches!(
        config.kernel,
        EdgeKernel::Sobel | EdgeKernel::Prewitt | EdgeKernel::Scharr
    ) && width >= 18
        && eidos_frame::row_kernels::simd::gradient_is_preferred()
    {
        CvBackendKind::PortableSimd
    } else {
        CvBackendKind::ScalarSpecialized
    }
}

#[cfg(not(any(
    feature = "simd",
    all(feature = "neon", target_arch = "aarch64"),
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
)))]
fn edge_vector_backend(
    _config: EdgeConfig,
    _source: LumaSourceKind,
    _width: usize,
) -> CvBackendKind {
    CvBackendKind::ScalarSpecialized
}

impl CvInstrumentedOp for EdgeLuma {
    fn operation_id(&self) -> CvOperationId {
        self.metrics.metrics().operation_id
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
