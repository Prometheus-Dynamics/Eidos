pub(crate) use super::*;
pub(crate) use crate::{
    DenseBlockMatchingConfig, DenseBlockMatchingPlan, DenseBlockMatchingStep, EidosResult,
    FlowMagnitudeOrientation, FlowVector, MotionPoint, PyramidalFlowBoundary,
    SparseLucasKanadeArgs, SparseLucasKanadeConfig, SparseLucasKanadePlan, SparseLucasKanadeStep,
};
pub(crate) use eidos_core::EidosError;
pub(crate) use eidos_frame::{luma_source, validate_same_dimensions};

pub fn plan_sparse_lucas_kanade(
    args: SparseLucasKanadeArgs<'_>,
    config: SparseLucasKanadeConfig,
) -> EidosResult<SparseLucasKanadePlan> {
    validate_sparse_lucas_kanade_config(config)?;
    validate_same_dimensions(args.prev, args.current)?;
    let prev = luma_source(args.prev, config.luma_policy)?;
    let current = luma_source(args.current, config.luma_policy)?;
    let prev_rows = prev.rows()?;
    let current_rows = current.rows()?;
    if prev_rows.len() != current_rows.len() || prev_rows.width() != current_rows.width() {
        return Err(EidosError::IncompatibleFrames {
            reason: "sparse Lucas-Kanade luma source shapes differ",
        });
    }
    validate_flow_points(args.points, prev_rows.width(), prev_rows.len())?;
    Ok(SparseLucasKanadePlan {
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
    })
}

pub fn plan_dense_block_matching(
    prev: &eidos_core::FrameLease,
    current: &eidos_core::FrameLease,
    config: DenseBlockMatchingConfig,
) -> EidosResult<DenseBlockMatchingPlan> {
    validate_dense_block_matching_config(config)?;
    validate_same_dimensions(prev, current)?;
    let prev = luma_source(prev, config.luma_policy)?;
    let current = luma_source(current, config.luma_policy)?;
    let prev_rows = prev.rows()?;
    let current_rows = current.rows()?;
    if prev_rows.len() != current_rows.len() || prev_rows.width() != current_rows.width() {
        return Err(EidosError::IncompatibleFrames {
            reason: "dense block-matching luma source shapes differ",
        });
    }
    let stride = config.stride as usize;
    Ok(DenseBlockMatchingPlan {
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
    })
}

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
