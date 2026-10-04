//! Stage 2, candidate quads: outer contours of the foreground reduced to
//! convex quads, from a byte mask or from foreground runs, rescaled to the
//! full-resolution frame.

use std::sync::Arc;

use daedalus::macros::node;
use daedalus::runtime::NodeError;
use eidos_aruco::{
    ArucoQuads, CandidateQuadFinder, CandidateQuadFinderArgs, CandidateQuadFinderConfig,
    scale_coord_between_levels,
};

use crate::config::node_config;
use crate::support::{CachedStage, OutputPool, node_error};
use crate::types::{Mask, PyramidPlacement, Quads, Runs};

node_config! {
    /// Candidate quad search (`CandidateQuadFinder`). Sizes are in pixels of
    /// the plane the mask or runs were computed on.
    pub struct QuadConfig {
        /// Smallest bounding-box width of a candidate.
        min_width: u32 = 4, range(1, 4096);
        /// Smallest bounding-box height of a candidate.
        min_height: u32 = 4, range(1, 4096);
        /// Fewest contour points of a candidate.
        min_points: usize = 4, range(4, 100000);
        /// Douglas-Peucker tolerance as a fraction of the contour perimeter, in thousandths.
        dp_fraction_x1000: u32 = 50, range(1, 500);
        /// Smallest Douglas-Peucker tolerance, in hundredths of a pixel.
        dp_min_x100: u32 = 100, range(0, 10000);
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
            ..CandidateQuadFinderConfig::default()
        }
    }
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
}

/// Candidate quads of a byte mask (`eidos:mask` to `eidos:quads`).
#[node(
    id = "aruco.quads",
    summary = "ArUco candidate quads from a byte mask",
    inputs("mask", config = QuadConfig),
    outputs("quads"),
    state(QuadsState)
)]
pub fn quads(
    mask: &Mask,
    config: QuadConfig,
    state: &mut QuadsState,
) -> Result<Arc<Quads>, NodeError> {
    let QuadsState { stage, outputs } = state;
    let finder = stage.get(config, |config| {
        CandidateQuadFinder::new(config.stage_config())
    });
    let (found, _) = finder
        .apply(CandidateQuadFinderArgs { mask: &mask.mask })
        .map_err(node_error)?;
    let placement = mask.placement;
    outputs.fill::<NodeError>(
        || Ok(Quads::default()),
        |out| {
            out.quads.items.clear();
            out.quads.items.extend_from_slice(&found.items);
            rescale_quads_to_frame(&mut out.quads, &placement);
            out.frame_width = placement.frame_width;
            out.frame_height = placement.frame_height;
            Ok(())
        },
    )
}

#[derive(Default)]
pub struct QuadsFromRunsState {
    stage: CachedStage<QuadConfig, CandidateQuadFinder>,
    outputs: OutputPool<Quads>,
}

/// Candidate quads of foreground runs (`eidos:runs` to `eidos:quads`): the
/// same quads, in the same order, as `aruco.quads` on the mask holding the
/// same foreground.
#[node(
    id = "aruco.quads_from_runs",
    summary = "ArUco candidate quads from foreground runs",
    inputs("runs", config = QuadConfig),
    outputs("quads"),
    state(QuadsFromRunsState)
)]
pub fn quads_from_runs(
    runs: &Runs,
    config: QuadConfig,
    state: &mut QuadsFromRunsState,
) -> Result<Arc<Quads>, NodeError> {
    let QuadsFromRunsState { stage, outputs } = state;
    let finder = stage.get(config, |config| {
        CandidateQuadFinder::new(config.stage_config())
    });
    let placement = runs.placement;
    outputs
        .fill(
            || Ok(Quads::default()),
            |out| {
                finder.apply_runs_into(&runs.runs, &mut out.quads)?;
                rescale_quads_to_frame(&mut out.quads, &placement);
                out.frame_width = placement.frame_width;
                out.frame_height = placement.frame_height;
                Ok(())
            },
        )
        .map_err(node_error)
}
