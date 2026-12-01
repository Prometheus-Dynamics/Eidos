use crate::luma_pair::{luma_pair_path, luma_pair_paths, luma_pair_rows, luma_pair_rows_ref};
pub(crate) use crate::{
    DENSE_BLOCK_MATCHING_MAX_BLOCK_RADIUS, DenseBlockMatchingConfig, DenseBlockMatchingPlan,
    DenseBlockMatchingPlanner, DenseBlockMatchingStep, EidosResult, FlowMagnitudeOrientation,
    FlowVector, MotionPoint, PyramidalFlowBoundary, SparseLucasKanadeArgs, SparseLucasKanadeConfig,
    SparseLucasKanadePlan, SparseLucasKanadePlanner, SparseLucasKanadeStep,
};
pub(crate) use eidos_core::EidosError;
use eidos_core::FrameRef;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{
    CvBackendKind, CvDimensions, CvMetricsState, CvOperationId, CvPathKind, CvRun, FourCc,
};

pub fn plan_sparse_lucas_kanade(
    args: SparseLucasKanadeArgs<'_>,
    config: SparseLucasKanadeConfig,
) -> EidosResult<SparseLucasKanadePlan> {
    SparseLucasKanadePlanner::new(config).plan(args)
}

pub fn plan_dense_block_matching(
    prev: &eidos_core::FrameLease,
    current: &eidos_core::FrameLease,
    config: DenseBlockMatchingConfig,
) -> EidosResult<DenseBlockMatchingPlan> {
    DenseBlockMatchingPlanner::new(config).plan(prev, current)
}

impl SparseLucasKanadePlanner {
    pub fn new(config: SparseLucasKanadeConfig) -> Self {
        Self {
            config,
            metrics: CvMetricsState::new(CvOperationId::MotionSparseLucasKanade),
        }
    }

    pub fn config(&self) -> SparseLucasKanadeConfig {
        self.config
    }

    pub fn plan(&mut self, args: SparseLucasKanadeArgs<'_>) -> EidosResult<SparseLucasKanadePlan> {
        let config = self.config;
        measure_flow_plan(&mut self.metrics, args.prev, || {
            validate_sparse_lucas_kanade_config(config)?;
            let (prev_rows, current_rows) = luma_pair_rows_ref(
                args.prev,
                args.current,
                config.luma_policy,
                "sparse Lucas-Kanade luma source shapes differ",
            )?;
            validate_flow_points(args.points, prev_rows.width(), prev_rows.len())?;
            let plan = SparseLucasKanadePlan {
                width: prev_rows.width(),
                height: prev_rows.len(),
                point_count: args.points.len(),
                config,
                steps: vec![
                    SparseLucasKanadeStep::ValidateInputs,
                    SparseLucasKanadeStep::BuildImagePyramids,
                    SparseLucasKanadeStep::TrackCoarseToFine,
                    SparseLucasKanadeStep::RejectWeakOrDivergedTracks,
                    SparseLucasKanadeStep::EmitFlowVectors,
                ],
            };
            Ok((plan, luma_pair_path(prev_rows.kind(), current_rows.kind())))
        })
    }
}

impl DenseBlockMatchingPlanner {
    pub fn new(config: DenseBlockMatchingConfig) -> Self {
        Self {
            config,
            metrics: CvMetricsState::new(CvOperationId::MotionDenseBlockMatching),
        }
    }

    pub fn config(&self) -> DenseBlockMatchingConfig {
        self.config
    }

    pub fn plan(
        &mut self,
        prev: &eidos_core::FrameLease,
        current: &eidos_core::FrameLease,
    ) -> EidosResult<DenseBlockMatchingPlan> {
        let config = self.config;
        measure_flow_plan(&mut self.metrics, prev.into(), || {
            validate_dense_block_matching_config(config)?;
            let (prev_rows, current_rows) = luma_pair_rows(
                prev,
                current,
                config.luma_policy,
                "dense block-matching luma source shapes differ",
            )?;
            let stride = config.stride as usize;
            let plan = DenseBlockMatchingPlan {
                width: prev_rows.width(),
                height: prev_rows.len(),
                grid_width: prev_rows.width().div_ceil(stride),
                grid_height: prev_rows.len().div_ceil(stride),
                config,
                steps: vec![
                    DenseBlockMatchingStep::ValidateInputs,
                    DenseBlockMatchingStep::BuildSearchGrid,
                    DenseBlockMatchingStep::CompareCandidateBlocks,
                    DenseBlockMatchingStep::EmitDenseFlowField,
                ],
            };
            Ok((plan, luma_pair_path(prev_rows.kind(), current_rows.kind())))
        })
    }
}

/// Times one flow-planning call. Planning validates inputs and sizes the
/// work but reads no pixels, so no kernel backend is reported.
fn measure_flow_plan<T>(
    metrics: &mut CvMetricsState,
    prev: FrameRef<'_>,
    work: impl FnOnce() -> EidosResult<(T, CvPathKind)>,
) -> EidosResult<T> {
    let descriptor = prev.descriptor();
    metrics.measure(
        descriptor.fourcc,
        FourCc::R8,
        CvDimensions::from(&descriptor),
        || {
            let (plan, path) = work()?;
            Ok((plan, CvRun::new(path, CvBackendKind::Unknown)))
        },
    )
}

eidos_core::impl_cv_instrumented_op!(
    SparseLucasKanadePlanner,
    CvOperationId::MotionSparseLucasKanade,
    paths = SPARSE_LUCAS_KANADE_PATHS
);

eidos_core::impl_cv_instrumented_op!(
    DenseBlockMatchingPlanner,
    CvOperationId::MotionDenseBlockMatching,
    paths = DENSE_BLOCK_MATCHING_PATHS
);

luma_pair_paths!(
    SPARSE_LUCAS_KANADE_PATHS,
    CvOperationId::MotionSparseLucasKanade
);
luma_pair_paths!(
    DENSE_BLOCK_MATCHING_PATHS,
    CvOperationId::MotionDenseBlockMatching
);

pub fn flow_magnitude_orientation(flow: FlowVector) -> FlowMagnitudeOrientation {
    let magnitude = (flow.dx * flow.dx + flow.dy * flow.dy).sqrt();
    FlowMagnitudeOrientation {
        magnitude,
        orientation_radians: flow.dy.atan2(flow.dx),
    }
}

pub fn pyramidal_flow_boundary() -> PyramidalFlowBoundary {
    PyramidalFlowBoundary::ComposeSparseAndDensePlans
}

pub(crate) fn validate_sparse_lucas_kanade_config(
    config: SparseLucasKanadeConfig,
) -> EidosResult<()> {
    if config.window_radius == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "sparse Lucas-Kanade window radius must be greater than zero",
        });
    }
    if config.pyramid_levels == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "sparse Lucas-Kanade pyramid levels must be greater than zero",
        });
    }
    if config.max_iterations == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "sparse Lucas-Kanade max iterations must be greater than zero",
        });
    }
    if !config.epsilon.is_finite() || config.epsilon <= 0.0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "sparse Lucas-Kanade epsilon must be finite and positive",
        });
    }
    if !config.min_eigenvalue.is_finite() || config.min_eigenvalue < 0.0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "sparse Lucas-Kanade minimum eigenvalue must be finite and non-negative",
        });
    }
    Ok(())
}

pub(crate) fn validate_dense_block_matching_config(
    config: DenseBlockMatchingConfig,
) -> EidosResult<()> {
    if config.block_radius == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "dense block-matching block radius must be greater than zero",
        });
    }
    if config.block_radius > DENSE_BLOCK_MATCHING_MAX_BLOCK_RADIUS {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "dense block-matching block radius is above 2047",
        });
    }
    if config.search_radius == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "dense block-matching search radius must be greater than zero",
        });
    }
    if config.stride == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "dense block-matching stride must be greater than zero",
        });
    }
    Ok(())
}

pub(crate) fn validate_flow_points(
    points: &[MotionPoint],
    width: usize,
    height: usize,
) -> EidosResult<()> {
    let max_x = width as f32;
    let max_y = height as f32;
    for point in points {
        if !point.x.is_finite() || !point.y.is_finite() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "sparse Lucas-Kanade points must be finite",
            });
        }
        if point.x < 0.0 || point.y < 0.0 || point.x >= max_x || point.y >= max_y {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "sparse Lucas-Kanade point is outside frame bounds",
            });
        }
    }
    Ok(())
}
