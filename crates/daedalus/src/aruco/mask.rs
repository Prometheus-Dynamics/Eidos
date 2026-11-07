//! Stage 1, mask prep: adaptive-mean threshold into a byte mask or into
//! foreground runs, on a pyramid level of the frame.

use std::sync::{Arc, Mutex, Weak};

use daedalus::macros::node;
use daedalus::runtime::{ExecutionContext, NodeError};
use daedalus::{DaedalusToValue, NodeConfig};
use eidos_aruco::{ArucoMaskPrep, ArucoMaskPrepArgs, ArucoMaskPrepConfig};
use eidos_core::{BufferPool, EidosError, FrameLease};
use eidos_mask::AdaptiveThresholdConfig;
use styx_core::buffer::box_downscale_luma_in;

use super::telemetry::{NodeTelemetry, StageReport, plane_pixels};
use crate::support::{CachedStage, OutputPool, frame_size, node_error, wait_complete};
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
    /// The levels below the requested one this call built, then the
    /// requested level (shared with the graph's other stages).
    levels: Vec<FrameLease>,
    shared: Option<Arc<FrameLease>>,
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
            shared: None,
            copies: CopyStats::default(),
        }
    }
}

/// The software levels built for the frames in flight, shared by every
/// stage of a graph: the stages of one tick get the same frame (one
/// `Arc`), so the first one to need a missing level builds it and the
/// others reuse it instead of downscaling the frame again. An entry holds a
/// `Weak` to its frame, so the frame's allocation cannot be reused for
/// another frame while the entry stands; entries of dropped frames are
/// recycled. The level `Arc`s are reused once no stage holds them, so after
/// warm-up nothing allocates.
struct SharedLevels {
    entries: Vec<SharedLevel>,
    /// Level `Arc`s no entry uses, to fill again.
    spare: Vec<Arc<FrameLease>>,
}

struct SharedLevel {
    frame: Weak<FrameLease>,
    level: u8,
    plane: Arc<FrameLease>,
}

/// Frames in flight whose levels are kept (several graphs or cameras).
const SHARED_LEVEL_ENTRIES: usize = 8;

static SHARED_LEVELS: Mutex<SharedLevels> = Mutex::new(SharedLevels {
    entries: Vec::new(),
    spare: Vec::new(),
});

impl SharedLevels {
    /// The level `level` of `frame` built by any stage, if one did.
    fn find(&mut self, frame: &Arc<FrameLease>, level: u8) -> Option<Arc<FrameLease>> {
        self.recycle();
        self.entries
            .iter()
            .find(|entry| entry.level == level && Weak::as_ptr(&entry.frame) == Arc::as_ptr(frame))
            .map(|entry| Arc::clone(&entry.plane))
    }

    /// Records `plane` as level `level` of `frame`, in a spare `Arc` when
    /// one is free.
    fn insert(&mut self, frame: &Arc<FrameLease>, level: u8, plane: FrameLease) -> Arc<FrameLease> {
        if self.entries.capacity() == 0 {
            self.entries.reserve_exact(SHARED_LEVEL_ENTRIES);
            self.spare.reserve_exact(2 * SHARED_LEVEL_ENTRIES);
        }
        if self.entries.len() >= SHARED_LEVEL_ENTRIES {
            let oldest = self.entries.remove(0);
            self.park(oldest.plane);
        }
        let free = self
            .spare
            .iter()
            .position(|spare| Arc::strong_count(spare) == 1 && Arc::weak_count(spare) == 0);
        let plane = match free {
            Some(index) => {
                let mut spare = self.spare.swap_remove(index);
                match Arc::get_mut(&mut spare) {
                    Some(slot) => {
                        *slot = plane;
                        spare
                    }
                    None => Arc::new(plane),
                }
            }
            None => Arc::new(plane),
        };
        self.entries.push(SharedLevel {
            frame: Arc::downgrade(frame),
            level,
            plane: Arc::clone(&plane),
        });
        plane
    }

    /// Entries of frames no one holds give their `Arc`s to the spares.
    fn recycle(&mut self) {
        let mut index = 0;
        while index < self.entries.len() {
            if self.entries[index].frame.strong_count() == 0 {
                let entry = self.entries.swap_remove(index);
                self.park(entry.plane);
            } else {
                index += 1;
            }
        }
    }

    fn park(&mut self, plane: Arc<FrameLease>) {
        if self.spare.len() < self.spare.capacity() {
            self.spare.push(plane);
        }
    }
}

/// The level `level` of `frame` a mask stage of this graph has already
/// downscaled (see [`SharedLevels`]), if one did: a reader outside the mask
/// stages takes it rather than building its own copy of the same pixels.
pub(crate) fn shared_level(frame: &Arc<FrameLease>, level: u8) -> Option<Arc<FrameLease>> {
    SHARED_LEVELS.lock().ok()?.find(frame, level)
}

impl LevelSource {
    pub(crate) fn select<'a>(
        &'a mut self,
        frame: &'a Arc<FrameLease>,
        level: u8,
        downscale_missing: bool,
    ) -> Result<(&'a FrameLease, PyramidPlacement), EidosError> {
        // Dropping last frame's levels returns their buffers to the pool.
        self.levels.clear();
        self.shared = None;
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
            .unwrap_or((0, frame.as_ref()));
        if start_level == level {
            return Ok((start, placement(start_level, start)));
        }
        let mut shared = SHARED_LEVELS
            .lock()
            .map_err(|_| EidosError::InvalidFrameDescriptor {
                reason: "shared pyramid levels lock poisoned",
            })?;
        if let Some(plane) = shared.find(frame, level) {
            drop(shared);
            let plane: &'a FrameLease = self.shared.insert(plane);
            return Ok((plane, placement(level, plane)));
        }
        for step in start_level..level {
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
            if step + 1 == level {
                let plane = shared.insert(frame, level, next);
                drop(shared);
                let plane: &'a FrameLease = self.shared.insert(plane);
                return Ok((plane, placement(level, plane)));
            }
            self.levels.push(next);
        }
        Err(EidosError::InvalidFrameDescriptor {
            reason: "pyramid level not built",
        })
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
    frame: Arc<FrameLease>,
    config: MaskPrepConfig,
    state: &mut MaskPrepState,
    ctx: &ExecutionContext,
) -> Result<Arc<Mask>, NodeError> {
    // A sliced frame is read once complete.
    wait_complete(&frame)?;
    // The shared frame, for its level shared across the stages.
    let shared_frame = frame;
    let frame: &FrameLease = &shared_frame;
    let MaskPrepState {
        stage,
        source,
        outputs,
        telemetry,
    } = state;
    let start = telemetry.start();
    let prep = stage.get(config, |config| ArucoMaskPrep::new(config.stage_config()));
    let (plane, placement) = source
        .select(
            &shared_frame,
            config.pyramid_level,
            config.downscale_missing,
        )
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
    frame: Arc<FrameLease>,
    config: MaskPrepConfig,
    state: &mut MaskPrepRunsState,
    ctx: &ExecutionContext,
) -> Result<Arc<Runs>, NodeError> {
    // A sliced frame is read once complete.
    wait_complete(&frame)?;
    // The shared frame, for its level shared across the stages.
    let shared_frame = frame;
    let frame: &FrameLease = &shared_frame;
    let MaskPrepRunsState {
        stage,
        source,
        outputs,
        telemetry,
    } = state;
    let start = telemetry.start();
    let prep = stage.get(config, |config| ArucoMaskPrep::new(config.stage_config()));
    let (plane, placement) = source
        .select(
            &shared_frame,
            config.pyramid_level,
            config.downscale_missing,
        )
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
