//! Stage 2, candidate quads: outer contours of the foreground reduced to
//! convex quads, from a byte mask or from foreground runs, rescaled to the
//! full-resolution frame.

use std::sync::Arc;

use daedalus::prelude::{NodeConfig, node};
use daedalus_cpu_author::Fault;
use eidos_aruco::{
    ArucoQuads, CandidateQuadFinder, CandidateQuadFinderArgs, CandidateQuadFinderConfig,
    RefinedCorners, SUBPIXEL_QUAD_EDGE_OFFSET, rescale_quads_subpixel, scale_coord_between_levels,
};

use crate::frames::StyxFrame;
use crate::support::{
    CachedStage, OutputPool, SizedFramePool, draw_rgb24_cross, draw_rgb24_line, node_error,
};
use crate::types::{Mask, PyramidPlacement, Quads, Runs};
use eidos_core::FourCc;

/// Candidate quad search (`CandidateQuadFinder`). Sizes are in pixels of
/// the plane the mask or runs were computed on.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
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
    #[port(
        default = false,
        description = "Emit an annotated RGB24 preview frame with detected candidate quad polygons drawn (disabled by default for zero overhead)."
    )]
    pub preview: bool,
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
            preview: false,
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
}

/// Candidate quads of a byte mask (`eidos:mask` to `eidos:quads`).
#[node(
    id = "eidos:aruco.quads",
    summary = "ArUco candidate quads from a byte mask",
    inputs("mask", config = QuadConfig),
    outputs("quads"),
    state(QuadsState),
    shareable
)]
pub fn quads(mask: &Mask, config: QuadConfig, state: &mut QuadsState) -> Result<Arc<Quads>, Fault> {
    let stamp = mask.placement.stamp;
    let QuadsState { stage, outputs } = state;
    let finder = stage.get(config, |config| {
        CandidateQuadFinder::new(config.stage_config())
    });
    let (found, _) = finder
        .apply(CandidateQuadFinderArgs { mask: &mask.mask })
        .map_err(node_error)?;
    let placement = mask.placement;
    let out = outputs.fill::<Fault>(
        || Ok(Quads::default()),
        |out| {
            out.stamp = stamp;
            out.quads.items.clear();
            out.quads.items.extend_from_slice(&found.items);
            subpixel_quads_to_frame(&out.quads, &placement, SUBPIXEL, &mut out.subpixel);
            rescale_quads_to_frame(&mut out.quads, &placement);
            out.frame_width = placement.frame_width;
            out.frame_height = placement.frame_height;
            Ok(())
        },
    )?;
    Ok(out)
}

#[derive(Default)]
pub struct QuadsFromRunsState {
    stage: CachedStage<CandidateQuadFinderConfig, CandidateQuadFinder>,
    outputs: OutputPool<Quads>,
    preview_pool: SizedFramePool,
}

/// Candidate quads of foreground runs (`eidos:runs` to `eidos:quads`): the
/// same quads, in the same order, as `aruco.quads` on the mask holding the
/// same foreground, plus an optional RGB24 candidate-quad preview frame.
#[node(
    id = "eidos:aruco.quads_from_runs",
    summary = "ArUco candidate quads from foreground runs with optional candidate-quad preview",
    inputs("runs", config = QuadConfig),
    outputs("quads", "preview"),
    state(QuadsFromRunsState),
    shareable
)]
pub fn quads_from_runs(
    runs: &Runs,
    config: QuadConfig,
    state: &mut QuadsFromRunsState,
) -> Result<(Arc<Quads>, Option<StyxFrame>), Fault> {
    let stamp = runs.placement.stamp;
    let QuadsFromRunsState {
        stage,
        outputs,
        preview_pool,
    } = state;
    let finder = stage.get(config.stage_config(), |cfg| CandidateQuadFinder::new(*cfg));
    let placement = runs.placement;
    let exec = super::stage_band_executor();
    let mut phases = eidos_contour::RunQuadsSubstageNs::default();
    let out = outputs
        .fill(
            || Ok(Quads::default()),
            |out| {
                out.stamp = stamp;
                phases = finder
                    .apply_runs_into_with_executor(&runs.runs, &mut out.quads, &exec)?
                    .substage_ns;
                subpixel_quads_to_frame(&out.quads, &placement, SUBPIXEL, &mut out.subpixel);
                rescale_quads_to_frame(&mut out.quads, &placement);
                out.frame_width = placement.frame_width;
                out.frame_height = placement.frame_height;
                Ok(())
            },
        )
        .map_err(node_error)?;

    let preview = if config.preview && placement.frame_width > 0 && placement.frame_height > 0 {
        let mut lease = preview_pool
            .acquire(
                FourCc::RG24,
                placement.frame_width,
                placement.frame_height,
                stamp,
            )
            .map_err(node_error)?;
        {
            let mut planes = lease.write().ok_or(Fault {
                code: 1,
                reason: "aruco.quads_from_runs preview frame is not writable",
            })?;
            let plane = planes.plane(0).ok_or(Fault {
                code: 1,
                reason: "aruco.quads_from_runs preview missing plane 0",
            })?;
            let stride = plane.stride;
            let (w, h) = (
                placement.frame_width as usize,
                placement.frame_height as usize,
            );
            for y in 0..h {
                let row = &mut plane.data[y * stride..y * stride + w * 3];
                for px in row.as_chunks_mut::<3>().0 {
                    px[0] = 16;
                    px[1] = 20;
                    px[2] = 28;
                }
            }
            for quad in &out.quads.items {
                let c = quad.corners;
                for i in 0..4 {
                    let next = (i + 1) % 4;
                    let color = if i == 0 {
                        [40, 235, 90]
                    } else {
                        [40, 220, 255]
                    };
                    draw_rgb24_line(
                        plane.data, stride, w, h, c[i].x, c[i].y, c[next].x, c[next].y, color,
                    );
                }
                for corner in &c {
                    draw_rgb24_cross(
                        plane.data,
                        stride,
                        w,
                        h,
                        corner.x,
                        corner.y,
                        2,
                        [255, 70, 70],
                    );
                }
            }
        }
        Some(SizedFramePool::wrap_styx(lease)?)
    } else {
        None
    };

    Ok((out, preview))
}
