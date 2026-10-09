//! Stage 1, mask prep: adaptive-mean threshold into a byte mask or into
//! foreground runs, on a pyramid level of the frame.

use std::sync::Arc;

use daedalus::macros::node;
use daedalus::runtime::{ExecutionContext, NodeError};
use daedalus::{DaedalusToValue, NodeConfig};
use eidos_aruco::{ArucoMaskPrep, ArucoMaskPrepArgs, ArucoMaskPrepConfig};
use eidos_core::{BufferPool, EidosError, FrameLease};
use eidos_mask::AdaptiveThresholdConfig;
use styx_core::buffer::box_downscale_luma_in;

use super::telemetry::{NodeTelemetry, StageReport, plane_pixels};
use crate::support::{CachedStage, OutputPool, frame_size, node_error};
use crate::types::{Mask, PyramidPlacement, Runs};
use eidos_aruco::{StageBytes, StageSub};
use eidos_core::stage_timing::CopyStats;

/// Row alignment of the levels the node downscales itself.
const LEVEL_STRIDE_ALIGNMENT: usize = 64;

/// Adaptive-mean threshold of the ArUco mask stage (`ArucoMaskPrep`)
/// and the pyramid level it runs on.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig, DaedalusToValue)]
pub struct MaskPrepConfig {
    #[port(
        default = 3,
        min = 1,
        max = 15,
        description = "Window radius in pixels; the mean window is `2 * radius + 1` wide."
    )]
    pub radius: usize,
    #[port(
        default = 7,
        min = -255,
        max = 255,
        description = "Subtracted from the local mean before comparing.",
    )]
    pub offset: i16,
    #[port(
        default = true,
        description = "Mark pixels darker than the local mean (marker borders) as foreground."
    )]
    pub invert: bool,
    #[port(
        default = 1,
        min = 0,
        max = 3,
        description = "Pyramid level to threshold: 0 is the full frame, 1 the half-size level, 2 the quarter-size one."
    )]
    pub pyramid_level: u8,
    #[port(
        default = true,
        description = "When the frame carries no companion at `pyramid_level`: true box-downscales the frame in the node, false thresholds the full frame."
    )]
    pub downscale_missing: bool,
}

impl Default for MaskPrepConfig {
    fn default() -> Self {
        Self {
            radius: 3,
            offset: 7,
            invert: true,
            pyramid_level: 1,
            downscale_missing: true,
        }
    }
}

impl MaskPrepConfig {
    /// The stage configuration.
    pub fn stage_config(&self) -> ArucoMaskPrepConfig {
        ArucoMaskPrepConfig {
            adaptive: AdaptiveThresholdConfig {
                radius: self.radius,
                offset: self.offset,
            },
            invert: self.invert,
        }
    }
}

/// Picks the plane a mask stage thresholds: the frame's pyramid companion
/// at the requested level, else a level downscaled here, else the frame.
pub(crate) struct LevelSource {
    pool: BufferPool,
    levels: Vec<FrameLease>,
    /// The levels the last call downscaled itself (the software pyramid,
    /// when the frame has no companion): count, bytes and, with
    /// `stage-timing`, time.
    pub(crate) copies: CopyStats,
}

impl Default for LevelSource {
    fn default() -> Self {
        Self {
            pool: BufferPool::lazy(0, 4),
            levels: Vec::new(),
            copies: CopyStats::default(),
        }
    }
}

impl LevelSource {
    pub(crate) fn select<'a>(
        &'a mut self,
        frame: &'a FrameLease,
        level: u8,
        downscale_missing: bool,
    ) -> Result<(&'a FrameLease, PyramidPlacement), EidosError> {
        // Dropping last frame's levels returns their buffers to the pool.
        self.levels.clear();
        self.copies = CopyStats::default();
        let (frame_width, frame_height) = frame_size(frame);
        let placement = |level: u8, plane: &FrameLease| {
            let (width, height) = frame_size(plane);
            PyramidPlacement {
                level,
                width,
                height,
                frame_width,
                frame_height,
            }
        };
        if let Some(companion) = frame.pyramid_level(level) {
            return Ok((companion, placement(level, companion)));
        }
        if !downscale_missing {
            return Ok((frame, placement(0, frame)));
        }
        // Start from the deepest level the frame carries below `level`.
        let (start_level, start) = (0..level)
            .rev()
            .find_map(|candidate| {
                frame
                    .pyramid_level(candidate)
                    .map(|plane| (candidate, plane))
            })
            .unwrap_or((0, frame));
        for _ in start_level..level {
            #[cfg(feature = "stage-timing")]
            let copy_start = eidos_core::time::Instant::now();
            let next = match self.levels.last() {
                Some(previous) => {
                    box_downscale_luma_in(previous, LEVEL_STRIDE_ALIGNMENT, &self.pool)?
                }
                None => box_downscale_luma_in(start, LEVEL_STRIDE_ALIGNMENT, &self.pool)?,
            };
            #[cfg(feature = "stage-timing")]
            let copy_ns = copy_start.elapsed().as_nanos().min(u128::from(u64::MAX)) as u64;
            #[cfg(not(feature = "stage-timing"))]
            let copy_ns = 0;
            self.copies.add(plane_pixels(&next) as usize, copy_ns);
            self.levels.push(next);
        }
        match self.levels.last() {
            Some(plane) => Ok((plane, placement(level, plane))),
            None => Ok((start, placement(start_level, start))),
        }
    }
}

#[derive(Default)]
pub struct MaskPrepState {
    stage: CachedStage<MaskPrepConfig, ArucoMaskPrep>,
    source: LevelSource,
    outputs: OutputPool<Mask>,
    telemetry: NodeTelemetry,
}

/// Thresholds a pyramid level of `frame` into a byte mask (`eidos:mask`).
#[node(
    id = "aruco.mask_prep",
    summary = "ArUco mask prep: adaptive-mean threshold into a byte mask",
    inputs("frame", config = MaskPrepConfig),
    outputs("mask"),
    state(MaskPrepState),
    shareable
)]
pub fn mask_prep(
    frame: &FrameLease,
    config: MaskPrepConfig,
    state: &mut MaskPrepState,
    ctx: &ExecutionContext,
) -> Result<Arc<Mask>, NodeError> {
    let MaskPrepState {
        stage,
        source,
        outputs,
        telemetry,
    } = state;
    let start = telemetry.start();
    let prep = stage.get(config, |config| ArucoMaskPrep::new(config.stage_config()));
    let (plane, placement) = source
        .select(frame, config.pyramid_level, config.downscale_missing)
        .map_err(node_error)?;
    let mask = outputs
        .fill(
            || {
                Ok(Mask {
                    mask: eidos_frame::allocate_mask(placement.width, placement.height)?,
                    placement,
                })
            },
            |mask| {
                if frame_size(mask.mask.as_frame()) != (placement.width, placement.height) {
                    mask.mask = eidos_frame::allocate_mask(placement.width, placement.height)?;
                }
                mask.placement = placement;
                prep.apply(ArucoMaskPrepArgs {
                    src: plane,
                    dst: &mut mask.mask,
                })
            },
        )
        .map_err(node_error)?;
    telemetry.record(ctx, start, "mask", Some(frame), || {
        let pixels = u64::from(placement.width) * u64::from(placement.height);
        let (live, capacity) = prep.scratch_bytes();
        let mut report = StageReport::new(
            StageSub::None,
            StageBytes {
                read: pixels,
                written: pixels,
                scratch_in_use: live as u64,
            },
            capacity,
        );
        report.copies = source.copies;
        report
    });
    Ok(mask)
}

#[derive(Default)]
pub struct MaskPrepRunsState {
    stage: CachedStage<MaskPrepConfig, ArucoMaskPrep>,
    source: LevelSource,
    outputs: OutputPool<Runs>,
    telemetry: NodeTelemetry,
}

/// Thresholds a pyramid level of `frame` straight into foreground runs
/// (`eidos:runs`); no mask is written. The runs are exactly the runs of the
/// mask `aruco.mask_prep` writes.
#[node(
    id = "aruco.mask_prep_runs",
    summary = "ArUco mask prep: adaptive-mean threshold into foreground runs",
    inputs("frame", config = MaskPrepConfig),
    outputs("runs"),
    state(MaskPrepRunsState),
    shareable
)]
pub fn mask_prep_runs(
    frame: &FrameLease,
    config: MaskPrepConfig,
    state: &mut MaskPrepRunsState,
    ctx: &ExecutionContext,
) -> Result<Arc<Runs>, NodeError> {
    let MaskPrepRunsState {
        stage,
        source,
        outputs,
        telemetry,
    } = state;
    let start = telemetry.start();
    let prep = stage.get(config, |config| ArucoMaskPrep::new(config.stage_config()));
    let (plane, placement) = source
        .select(frame, config.pyramid_level, config.downscale_missing)
        .map_err(node_error)?;
    let runs = outputs
        .fill(
            || Ok(Runs::default()),
            |runs| {
                runs.placement = placement;
                prep.apply_runs_into(plane, &mut runs.runs)
            },
        )
        .map_err(node_error)?;
    telemetry.record(ctx, start, "mask", Some(frame), || {
        let (live, capacity) = prep.scratch_bytes();
        let mut report = StageReport::new(
            StageSub::Mask(prep.last_substage_ns()),
            StageBytes {
                read: u64::from(placement.width) * u64::from(placement.height),
                written: runs.runs.used_bytes() as u64,
                scratch_in_use: live as u64,
            },
            capacity + runs.runs.retained_bytes(),
        );
        report.copies = source.copies;
        report
    });
    Ok(runs)
}
