//! Stage 2, candidate quads: outer contours of the foreground reduced to
//! convex quads, from a byte mask or from foreground runs, rescaled to the
//! full-resolution frame.

use std::sync::Arc;

use daedalus::macros::node;
use daedalus::runtime::{ExecutionContext, NodeError};
use daedalus::{DaedalusToValue, NodeConfig};
use eidos_aruco::{
    ArucoQuads, CandidateQuadFinder, CandidateQuadFinderArgs, CandidateQuadFinderConfig,
    RefinedCorners, SUBPIXEL_QUAD_EDGE_OFFSET, rescale_quads_subpixel, scale_coord_between_levels,
};

use super::telemetry::{NodeTelemetry, StageReport};
use crate::support::{CachedStage, OutputPool, node_error};
use crate::types::{Mask, PyramidPlacement, Quads, Runs};
use eidos_aruco::{ArucoQuad, RefinedQuad, StageBytes, StageSub};

/// Candidate quad search (`CandidateQuadFinder`). Sizes are in pixels of
/// the plane the mask or runs were computed on.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig, DaedalusToValue)]
pub struct QuadConfig {
    #[port(
        default = 4,
        min = 1,
        max = 4096,
        description = "Smallest bounding-box width of a candidate."
    )]
    pub min_width: u32,
    #[port(
        default = 4,
        min = 1,
        max = 4096,
        description = "Smallest bounding-box height of a candidate."
    )]
    pub min_height: u32,
    #[port(
        default = 4,
        min = 4,
        max = 100000,
        description = "Fewest contour points of a candidate."
    )]
    pub min_points: usize,
    #[port(
        default = 50,
        min = 1,
        max = 500,
        description = "Douglas-Peucker tolerance as a fraction of the contour perimeter, in thousandths."
    )]
    pub dp_fraction_x1000: u32,
    #[port(
        default = 100,
        min = 0,
        max = 10000,
        description = "Smallest Douglas-Peucker tolerance, in hundredths of a pixel."
    )]
    pub dp_min_x100: u32,
    #[port(
        default = 12,
        min = 0,
        max = 65535,
        description = "Runs route: skip components without a hole whose larger bounding-box side reaches this; 0 traces all, like the mask route."
    )]
    pub solid_max_side: u32,
    #[port(
        default = 12,
        min = 0,
        max = 65535,
        description = "Contours from this bounding-box side on that Douglas-Peucker leaves with 5 to 8 vertices are retried on the hull of those vertices (below 16 px only when the contour encloses at least 88% of that quad); 0 turns it off."
    )]
    pub hull_fallback_min_side: u32,
    #[port(
        default = 0,
        min = 0,
        max = 65535,
        description = "Runs route: skip components whose larger bounding-box side is under this; 0 keeps every component. The tracked groups fix it on their level searches, as the tracked detector does."
    )]
    pub min_side: u32,
}

/// Sub-pixel corners are always output (pixel-edge outline, centre-correct
/// rescale): decode samples at them (not a port).
const SUBPIXEL: bool = true;

impl Default for QuadConfig {
    fn default() -> Self {
        Self {
            min_width: 4,
            min_height: 4,
            min_points: 4,
            dp_fraction_x1000: 50,
            dp_min_x100: 100,
            solid_max_side: 12,
            hull_fallback_min_side: 12,
            min_side: 0,
        }
    }
}

impl QuadConfig {
    /// The stage configuration.
    pub fn stage_config(&self) -> CandidateQuadFinderConfig {
        CandidateQuadFinderConfig {
            min_width: self.min_width,
            min_height: self.min_height,
            min_points: self.min_points,
            douglas_peucker_fraction_x1000: self.dp_fraction_x1000,
            douglas_peucker_min_x100: self.dp_min_x100,
            solid_max_side: self.solid_max_side,
            dp_hull_fallback_min_side: self.hull_fallback_min_side,
            min_side: self.min_side,
            ..CandidateQuadFinderConfig::default()
        }
    }
}

/// Fills `subpixel` from quads found on `placement`'s plane
/// (`rescale_quads_subpixel` with `SUBPIXEL_QUAD_EDGE_OFFSET`), or clears it
/// when `enabled` is false.
pub fn subpixel_quads_to_frame(
    level_quads: &ArucoQuads,
    placement: &PyramidPlacement,
    enabled: bool,
    subpixel: &mut RefinedCorners,
) {
    if !enabled {
        subpixel.items.clear();
        return;
    }
    rescale_quads_subpixel(
        level_quads,
        (placement.width as usize, placement.height as usize),
        (
            placement.frame_width as usize,
            placement.frame_height as usize,
        ),
        SUBPIXEL_QUAD_EDGE_OFFSET,
        subpixel,
    );
}

/// Rescales quads found on `placement`'s plane to full-frame pixels with
/// `scale_coord_between_levels`, in place.
pub fn rescale_quads_to_frame(quads: &mut ArucoQuads, placement: &PyramidPlacement) {
    if placement.width == placement.frame_width && placement.height == placement.frame_height {
        return;
    }
    let (frame_width, frame_height) = (
        placement.frame_width as usize,
        placement.frame_height as usize,
    );
    let (width, height) = (placement.width as usize, placement.height as usize);
    for quad in &mut quads.items {
        for corner in &mut quad.corners {
            corner.x = scale_coord_between_levels(corner.x, frame_width, width);
            corner.y = scale_coord_between_levels(corner.y, frame_height, height);
        }
    }
}

#[derive(Default)]
pub struct QuadsState {
    stage: CachedStage<QuadConfig, CandidateQuadFinder>,
    outputs: OutputPool<Quads>,
    telemetry: NodeTelemetry,
}

/// Output bytes and capacity of `quads`.
#[cfg_attr(not(feature = "stage-timing"), allow(dead_code))]
fn quads_bytes(quads: &Quads) -> (u64, usize) {
    let written = quads.quads.items.len() * size_of::<ArucoQuad>()
        + quads.subpixel.items.len() * size_of::<RefinedQuad>();
    let capacity = quads.quads.items.capacity() * size_of::<ArucoQuad>()
        + quads.subpixel.items.capacity() * size_of::<RefinedQuad>();
    (written as u64, capacity)
}

/// Candidate quads of a byte mask (`eidos:mask` to `eidos:quads`).
#[node(
    id = "aruco.quads",
    summary = "ArUco candidate quads from a byte mask",
    inputs("mask", config = QuadConfig),
    outputs("quads"),
    state(QuadsState),
    shareable
)]
pub fn quads(
    mask: &Mask,
    config: QuadConfig,
    state: &mut QuadsState,
    ctx: &ExecutionContext,
) -> Result<Arc<Quads>, NodeError> {
    let QuadsState {
        stage,
        outputs,
        telemetry,
    } = state;
    let start = telemetry.start();
    let finder = stage.get(config, |config| {
        CandidateQuadFinder::new(config.stage_config())
    });
    let (found, _) = finder
        .apply(CandidateQuadFinderArgs { mask: &mask.mask })
        .map_err(node_error)?;
    let placement = mask.placement;
    let out = outputs.fill::<NodeError>(
        || Ok(Quads::default()),
        |out| {
            out.quads.items.clear();
            out.quads.items.extend_from_slice(&found.items);
            subpixel_quads_to_frame(&out.quads, &placement, SUBPIXEL, &mut out.subpixel);
            rescale_quads_to_frame(&mut out.quads, &placement);
            out.frame_width = placement.frame_width;
            out.frame_height = placement.frame_height;
            Ok(())
        },
    )?;
    telemetry.record(ctx, start, "quads", None, || {
        let (written, capacity) = quads_bytes(&out);
        StageReport::new(
            StageSub::None,
            StageBytes {
                read: u64::from(placement.width) * u64::from(placement.height),
                written,
                scratch_in_use: 0,
            },
            capacity,
        )
    });
    Ok(out)
}

#[derive(Default)]
pub struct QuadsFromRunsState {
    stage: CachedStage<QuadConfig, CandidateQuadFinder>,
    outputs: OutputPool<Quads>,
    telemetry: NodeTelemetry,
}

/// Candidate quads of foreground runs (`eidos:runs` to `eidos:quads`): the
/// same quads, in the same order, as `aruco.quads` on the mask holding the
/// same foreground.
#[node(
    id = "aruco.quads_from_runs",
    summary = "ArUco candidate quads from foreground runs",
    inputs("runs", config = QuadConfig),
    outputs("quads"),
    state(QuadsFromRunsState),
    shareable
)]
pub fn quads_from_runs(
    runs: &Runs,
    config: QuadConfig,
    state: &mut QuadsFromRunsState,
    ctx: &ExecutionContext,
) -> Result<Arc<Quads>, NodeError> {
    let QuadsFromRunsState {
        stage,
        outputs,
        telemetry,
    } = state;
    let start = telemetry.start();
    let finder = stage.get(config, |config| {
        CandidateQuadFinder::new(config.stage_config())
    });
    let placement = runs.placement;
    let mut phases = eidos_contour::RunQuadsSubstageNs::default();
    let out = outputs
        .fill(
            || Ok(Quads::default()),
            |out| {
                phases = finder
                    .apply_runs_into(&runs.runs, &mut out.quads)?
                    .substage_ns;
                subpixel_quads_to_frame(&out.quads, &placement, SUBPIXEL, &mut out.subpixel);
                rescale_quads_to_frame(&mut out.quads, &placement);
                out.frame_width = placement.frame_width;
                out.frame_height = placement.frame_height;
                Ok(())
            },
        )
        .map_err(node_error)?;
    telemetry.record(ctx, start, "quads", None, || {
        let (written, capacity) = quads_bytes(&out);
        StageReport::new(
            StageSub::Quads(phases),
            StageBytes {
                read: runs.runs.used_bytes() as u64,
                written,
                scratch_in_use: 0,
            },
            capacity + finder.runs_scratch_capacity_bytes(),
        )
    });
    Ok(out)
}
