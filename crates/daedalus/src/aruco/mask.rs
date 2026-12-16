//! Stage 1, mask prep: adaptive-mean threshold into a byte mask or into
//! foreground runs, on a pyramid level of the frame.

use std::sync::Arc;

use daedalus::prelude::{NodeConfig, node};
use daedalus_cpu_author::Fault;
use eidos_aruco::{ArucoMaskPrep, ArucoMaskPrepArgs, ArucoMaskPrepConfig};
use eidos_core::{EidosError, FrameLease, FrameRef};
#[cfg(test)]
use eidos_frame::pyramid::box_downscale_luma;
use eidos_frame::pyramid::{box_downscale_luma_into_ref, box_downscale_luma_ref};
use eidos_mask::AdaptiveThresholdConfig;

use crate::frames::{FrameRead, StyxFrame, read_frame};
use crate::pyramid::{FramePyramid, LEVEL_STRIDE_ALIGNMENT, Level1Source};
use crate::support::{CachedStage, OutputPool, SizedFramePool, frame_size, node_error};
use crate::types::{FrameStamp, Mask, PyramidPlacement, Runs};
use eidos_core::FourCc;
use eidos_core::stage_timing::CopyStats;

/// The fault reason of a mask stage fed a `level` that is not the frame's
/// half-size level (code [`crate::faults::INVALID_FRAME_DESCRIPTOR`]).
pub const WRONG_LEVEL_SIZE: &str = "level input is not the half-size level of the frame";

/// Adaptive-mean threshold of the ArUco mask stage (`ArucoMaskPrep`)
/// and the pyramid level it runs on.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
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
        description = "When the requested level is not wired in (`level` gives the half-size one): true box-downscales it in the node (from `level` when given, else from the frame), false thresholds the closest level there is (`level`, else the full frame)."
    )]
    pub downscale_missing: bool,
    #[port(
        default = false,
        description = "Emit a binary thresholded GREY preview frame of the foreground runs on the preview output (disabled by default for zero overhead)."
    )]
    pub preview: bool,
}

impl Default for MaskPrepConfig {
    fn default() -> Self {
        Self {
            radius: 3,
            offset: 7,
            invert: true,
            pyramid_level: 1,
            downscale_missing: true,
            preview: false,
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

/// Picks the plane a mask stage thresholds: an explicitly wired half-size
/// `level` override, else the shared level 1 carried on [`FramePyramid`]
/// (`PYRAMID-ONCE`, built once from a fixed pool), else a coarser level built
/// in `own` from level 1, else the full frame.
#[derive(Default)]
pub(crate) struct LevelSource {
    /// Intermediate levels when `level >= 2` is built from level 1.
    levels: Vec<FrameLease>,
    /// Final locally built level (refilled in place frame after frame: zero
    /// allocations once warm), used when `level >= 2` or when a direct caller
    /// wraps a frame with [`FramePyramid::from_frame`] without running
    /// `eidos:pyramid.build`.
    own: Option<FrameLease>,
    /// Levels this stage downscaled itself (zero when level 1 comes from
    /// [`FramePyramid`]).
    pub(crate) copies: CopyStats,
}

/// Pixels of `frame`'s visible plane (one byte each for luma).
fn plane_pixels(frame: &FrameLease) -> u64 {
    let (width, height) = frame_size(frame);
    u64::from(width) * u64::from(height)
}

/// The plane [`LevelSource::pick`] chose.
enum Picked {
    Frame,
    Half,
    PyramidLevel1,
    Own,
}

impl LevelSource {
    /// The plane to threshold for `frame` (test helper over raw leases).
    #[cfg(test)]
    pub(crate) fn select<'a>(
        &'a mut self,
        frame: &'a FrameLease,
        half: Option<&'a FrameLease>,
        level: u8,
        downscale_missing: bool,
    ) -> Result<(&'a FrameLease, PyramidPlacement), EidosError> {
        let (plane, placement) = self.pick(
            frame.into(),
            None,
            Level1Source::None,
            half.map(FrameRef::from),
            level,
            downscale_missing,
        )?;
        let plane = plane.as_lease().ok_or(EidosError::InvalidFrameDescriptor {
            reason: "pyramid level of a lease is not a lease",
        })?;
        Ok((plane, placement))
    }

    /// Selects the requested pyramid level from a [`FramePyramid`]'s opened
    /// level 0 (`frame`) and optional shared level 1 (`level1`), honoring an
    /// explicit `half_override` when wired.
    ///
    /// On [`Level1Source::PoolExhausted`] (counted skip from an empty fixed
    /// pool), never allocates: falls back to level 0 directly.
    pub(crate) fn select_pyramid<'a>(
        &'a mut self,
        frame: &'a FrameRead<'_>,
        level1: Option<&'a FrameRead<'_>>,
        level1_source: Level1Source,
        half_override: Option<FrameRef<'a>>,
        level: u8,
        downscale_missing: bool,
    ) -> Result<(FrameRef<'a>, PyramidPlacement), EidosError> {
        self.pick(
            frame.frame_ref(),
            level1.map(FrameRead::frame_ref),
            level1_source,
            half_override,
            level,
            downscale_missing,
        )
    }

    fn pick<'a>(
        &'a mut self,
        frame: FrameRef<'a>,
        pyramid_level1: Option<FrameRef<'a>>,
        level1_source: Level1Source,
        half_override: Option<FrameRef<'a>>,
        level: u8,
        downscale_missing: bool,
    ) -> Result<(FrameRef<'a>, PyramidPlacement), EidosError> {
        let (picked, placement) = self.build(
            frame,
            pyramid_level1,
            level1_source,
            half_override,
            level,
            downscale_missing,
        )?;
        let plane = match picked {
            Picked::Frame => frame,
            Picked::Half => half_override.unwrap_or(frame),
            Picked::PyramidLevel1 => pyramid_level1.unwrap_or(frame),
            Picked::Own => self.own.as_ref().map_or(frame, FrameRef::from),
        };
        Ok((plane, placement))
    }

    fn build(
        &mut self,
        frame: FrameRef<'_>,
        pyramid_level1: Option<FrameRef<'_>>,
        level1_source: Level1Source,
        half_override: Option<FrameRef<'_>>,
        level: u8,
        downscale_missing: bool,
    ) -> Result<(Picked, PyramidPlacement), EidosError> {
        self.levels.clear();
        self.copies = CopyStats::default();
        let (frame_width, frame_height) = frame_size(&frame);
        let placement = |level: u8, (width, height): (u32, u32)| PyramidPlacement {
            level,
            width,
            height,
            frame_width,
            frame_height,
            ..PyramidPlacement::default()
        };
        if level == 0 {
            return Ok((Picked::Frame, placement(0, (frame_width, frame_height))));
        }
        if let Some(half) = half_override {
            let (width, height) = frame_size(&half);
            let halves = |full: u32, got: u32| got == full / 2 || got == full.div_ceil(2);
            if !halves(frame_width, width) || !halves(frame_height, height) {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: WRONG_LEVEL_SIZE,
                });
            }
            if level == 1 || !downscale_missing {
                return Ok((Picked::Half, placement(1, (width, height))));
            }
            return self.build_own(half, 1, level, placement);
        }
        if let Some(l1) = pyramid_level1 {
            let (width, height) = frame_size(&l1);
            if level == 1 || !downscale_missing {
                return Ok((Picked::PyramidLevel1, placement(1, (width, height))));
            }
            return self.build_own(l1, 1, level, placement);
        }
        // On a fixed-pool miss (counted skip) or when downscaling is disabled,
        // read level 0 directly without allocating.
        if !downscale_missing || level1_source == Level1Source::PoolExhausted {
            return Ok((Picked::Frame, placement(0, (frame_width, frame_height))));
        }
        self.build_own(frame, 0, level, placement)
    }

    /// Builds `level` from `start` (at level `first`) into [`LevelSource::own`],
    /// refilling `own` in place when its size matches.
    fn build_own(
        &mut self,
        start: FrameRef<'_>,
        first: u8,
        level: u8,
        placement: impl Fn(u8, (u32, u32)) -> PyramidPlacement,
    ) -> Result<(Picked, PyramidPlacement), EidosError> {
        for step in first..level {
            let prev = self.levels.last().map_or(start, FrameRef::from);
            if step + 1 == level {
                let (width, height) = frame_size(&prev);
                let target = (width / 2, height / 2);
                match self.own.as_mut() {
                    Some(own) if frame_size(own) == target => {
                        box_downscale_luma_into_ref(prev, own)?;
                    }
                    _ => {
                        self.own = Some(box_downscale_luma_ref(prev, LEVEL_STRIDE_ALIGNMENT)?);
                    }
                }
                let own = self
                    .own
                    .as_ref()
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "pyramid level not built",
                    })?;
                self.copies.add(plane_pixels(own) as usize, 0);
                return Ok((Picked::Own, placement(level, frame_size(own))));
            }
            let next = box_downscale_luma_ref(prev, LEVEL_STRIDE_ALIGNMENT)?;
            self.copies.add(plane_pixels(&next) as usize, 0);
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
}

/// Thresholds a pyramid level of `frame` into a byte mask (`eidos:mask`).
/// `frame` is a [`FramePyramid`] (planner-converted once from `styx:frame` by
/// `eidos:pyramid.build`); `level`, when wired explicitly, overrides level 1.
#[node(
    id = "eidos:aruco.mask_prep",
    summary = "ArUco mask prep: adaptive-mean threshold into a byte mask",
    inputs(
        "frame",
        "level",
        config = MaskPrepConfig
    ),
    outputs("mask"),
    state(MaskPrepState),
    shareable
)]
pub fn mask_prep(
    frame: &FramePyramid,
    level: Option<&StyxFrame>,
    config: MaskPrepConfig,
    state: &mut MaskPrepState,
) -> Result<Arc<Mask>, Fault> {
    let MaskPrepState {
        stage,
        source,
        outputs,
    } = state;
    let prep = stage.get(config, |config| ArucoMaskPrep::new(config.stage_config()));
    let frame_read = read_frame(frame.frame()).map_err(node_error)?;
    let level1_read = frame.read_level1().map_err(node_error)?;
    let level = level.map(read_frame).transpose().map_err(node_error)?;
    let (plane, placement) = source
        .select_pyramid(
            &frame_read,
            level1_read.as_ref(),
            frame.level1_source(),
            level.as_ref().map(FrameRead::frame_ref),
            config.pyramid_level,
            config.downscale_missing,
        )
        .map_err(node_error)?;
    // The frame's own stamp, whichever plane the stage reads.
    let placement = PyramidPlacement {
        stamp: FrameStamp::of(frame.frame()),
        ..placement
    };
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
    Ok(mask)
}

#[derive(Default)]
pub struct MaskPrepRunsState {
    stage: CachedStage<(usize, i16, bool), ArucoMaskPrep>,
    source: LevelSource,
    outputs: OutputPool<Runs>,
    preview_pool: SizedFramePool,
}

/// Thresholds a pyramid level of `frame` straight into foreground runs
/// (`eidos:runs`); no mask is written unless `preview` is enabled. The runs
/// are exactly the runs of the mask `aruco.mask_prep` writes; `level` is as
/// there.
#[node(
    id = "eidos:aruco.mask_prep_runs",
    summary = "ArUco mask prep: adaptive-mean threshold into foreground runs with optional binary mask preview",
    inputs(
        "frame",
        "level",
        config = MaskPrepConfig
    ),
    outputs("runs", "preview"),
    state(MaskPrepRunsState),
    shareable
)]
pub fn mask_prep_runs(
    frame: &FramePyramid,
    level: Option<&StyxFrame>,
    config: MaskPrepConfig,
    state: &mut MaskPrepRunsState,
) -> Result<(Arc<Runs>, Option<StyxFrame>), Fault> {
    let MaskPrepRunsState {
        stage,
        source,
        outputs,
        preview_pool,
    } = state;
    let prep_key = (config.radius, config.offset, config.invert);
    let prep = stage.get(prep_key, |_| ArucoMaskPrep::new(config.stage_config()));
    let frame_read = read_frame(frame.frame()).map_err(node_error)?;
    let frame_ref = frame_read.frame_ref();
    let (fw, fh) = frame_size(&frame_ref);
    let stamp = FrameStamp::of(frame.frame());
    let exec = super::stage_band_executor();

    // Fast path: fuse 2x2 or 4x4 box downscale directly with radius-3 adaptive-mean
    // compact-run extraction when no prebuilt pyramid level is supplied, avoiding an
    // intermediate downscaled frame buffer and parallelizing across bands.
    let shift = config.pyramid_level;
    let try_fused = level.is_none()
        && matches!(
            frame.level1_source(),
            Level1Source::None | Level1Source::PoolExhausted
        )
        && config.downscale_missing
        && (shift == 1 || shift == 2)
        && config.radius == 3
        && fw >= (1u32 << shift)
        && fh >= (1u32 << shift);

    let mut fused_placement: Option<PyramidPlacement> = None;
    let runs = if try_fused {
        let mut fused_ok = false;
        let candidate = outputs.fill(
            || Ok(Runs::default()),
            |runs| {
                if prep
                    .apply_box_downscaled_runs_with_executor(
                        frame_ref,
                        u32::from(shift),
                        &mut runs.runs,
                        &exec,
                    )
                    .is_ok()
                {
                    let p = PyramidPlacement {
                        stamp,
                        level: shift,
                        width: runs.runs.width(),
                        height: runs.runs.height(),
                        frame_width: fw,
                        frame_height: fh,
                    };
                    runs.placement = p;
                    fused_placement = Some(p);
                    fused_ok = true;
                }
                Ok::<_, eidos_core::EidosError>(())
            },
        );
        if fused_ok {
            Some(candidate.map_err(node_error)?)
        } else {
            None
        }
    } else {
        None
    };

    let (runs, placement) = if let (Some(runs), Some(placement)) = (runs, fused_placement) {
        (runs, placement)
    } else {
        let level1_read = frame.read_level1().map_err(node_error)?;
        let level = level.map(read_frame).transpose().map_err(node_error)?;
        let (plane, placement) = source
            .select_pyramid(
                &frame_read,
                level1_read.as_ref(),
                frame.level1_source(),
                level.as_ref().map(FrameRead::frame_ref),
                config.pyramid_level,
                config.downscale_missing,
            )
            .map_err(node_error)?;
        // The frame's own stamp, whichever plane the stage reads.
        let placement = PyramidPlacement { stamp, ..placement };
        let runs = outputs
            .fill(
                || Ok(Runs::default()),
                |runs| {
                    runs.placement = placement;
                    prep.apply_runs_with_executor(plane, &mut runs.runs, &exec)
                },
            )
            .map_err(node_error)?;
        (runs, placement)
    };

    let preview = if config.preview && placement.width > 0 && placement.height > 0 {
        let mut lease = preview_pool
            .acquire(
                FourCc::GREY,
                placement.width,
                placement.height,
                placement.stamp,
            )
            .map_err(node_error)?;
        {
            let mut planes = lease.write().ok_or(Fault {
                code: 1,
                reason: "aruco.mask_prep_runs preview frame is not writable",
            })?;
            let plane = planes.plane(0).ok_or(Fault {
                code: 1,
                reason: "aruco.mask_prep_runs preview missing plane 0",
            })?;
            let stride = plane.stride;
            let (w, h) = (placement.width as usize, placement.height as usize);
            for y in 0..h {
                let row = &mut plane.data[y * stride..y * stride + w];
                row.fill(0);
                for run in runs.runs.row_runs(y as u32) {
                    let x0 = usize::from(run.start_x).min(w);
                    let x1 = usize::from(run.end_x).min(w);
                    if x0 < x1 {
                        row[x0..x1].fill(255);
                    }
                }
            }
        }
        Some(SizedFramePool::wrap_styx(lease)?)
    } else {
        None
    };

    Ok((runs, preview))
}

#[cfg(test)]
mod tests {
    use super::*;
    use eidos_core::{FourCc, FrameLeaseCompat};

    fn grey(width: u32, height: u32, seed: u8) -> FrameLease {
        let mut host = eidos_frame::allocate(FourCc::GREY, width, height).expect("frame");
        paint(&mut host, seed);
        host
    }

    fn paint(frame: &mut FrameLease, seed: u8) {
        let mut rows = frame.visible_rows_mut(0).expect("plane");
        let mut at = 0usize;
        rows.for_each_row_mut(|_, mut row| {
            for value in row.data() {
                *value = (at as u8).wrapping_mul(13).wrapping_add(seed);
                at += 1;
            }
        });
    }

    fn pixels(frame: &FrameLease) -> Vec<u8> {
        let (width, _) = frame_size(frame);
        let rows = frame.visible_rows(0).expect("plane");
        (0..rows.len())
            .flat_map(|y| rows.row(y).expect("row").data()[..width as usize].to_vec())
            .collect()
    }

    /// A frame pool reuses a frame's allocation for the next frame: same
    /// pool, same buffer, and (as from a fixture or a source without
    /// clocks) the same timestamp and sequence. A stage must never get the
    /// level of the frame that was there before, which the shared table
    /// still holds.
    #[test]
    fn a_reused_frame_allocation_never_gets_the_old_frames_level() {
        let frame = grey(64, 40, 1);
        let mut first = LevelSource::default();
        let (old, _) = first.select(&frame, None, 1, true).expect("level");
        let old = pixels(old);
        drop(first);
        let (pool, entry, buffer, generation) = (
            frame.pool(),
            *frame.entry(),
            frame.buffer_index(),
            frame.generation(),
        );
        // The pool's one buffer goes back and is acquired for the next frame.
        drop(frame);
        let mut frame = pool.acquire(entry).expect("the buffer again");
        assert_eq!(frame.buffer_index(), buffer, "the same buffer");
        assert_ne!(frame.generation(), generation, "another frame of it");
        paint(&mut frame, 101);
        let mut second = LevelSource::default();
        let (got, _) = second.select(&frame, None, 1, true).expect("level");
        let want = box_downscale_luma(&frame, LEVEL_STRIDE_ALIGNMENT).expect("level");
        assert_eq!(
            pixels(got),
            pixels(&want),
            "the level of the frame's current pixels"
        );
        if pixels(&want) != old {
            assert_ne!(
                pixels(got),
                old,
                "not the level of the frame that was there before"
            );
        }
    }

    #[test]
    fn stages_share_downscaled_level_per_frame() {
        let frame = grey(64, 40, 1);
        let styx = crate::frames::styx_frame(frame).expect("styx");
        let mut builder = crate::pyramid::PyramidBuilderState::default();
        let pyramid = builder.build(&styx).expect("pyramid");
        assert_eq!(builder.frames_built(), 1);
        let frame_read = read_frame(pyramid.frame()).expect("frame read");
        let level1_read = pyramid.read_level1().expect("level1 read");
        let (mut first, mut second) = (LevelSource::default(), LevelSource::default());
        let (a, pa) = first
            .select_pyramid(
                &frame_read,
                level1_read.as_ref(),
                pyramid.level1_source(),
                None,
                1,
                true,
            )
            .expect("level a");
        let (b, pb) = second
            .select_pyramid(
                &frame_read,
                level1_read.as_ref(),
                pyramid.level1_source(),
                None,
                1,
                true,
            )
            .expect("level b");
        assert_eq!(pa, pb);
        assert_eq!((pa.width, pa.height), (32, 20));
        let a_ptr = a.luma_rows().unwrap().row(0).unwrap().data().as_ptr();
        let b_ptr = b.luma_rows().unwrap().row(0).unwrap().data().as_ptr();
        assert_eq!(a_ptr, b_ptr, "one shared level buffer for both stages");
        assert_eq!(first.copies.count + second.copies.count, 0);
    }

    #[test]
    fn a_given_half_level_is_read_in_place() {
        let frame = grey(64, 40, 5);
        let half = grey(32, 20, 9);
        let mut source = LevelSource::default();
        let (read, at) = source.select(&frame, Some(&half), 1, true).expect("level");
        assert!(core::ptr::eq(read, &half), "the given level, not a copy");
        assert_eq!((at.level, at.width, at.height), (1, 32, 20));
        assert_eq!((at.frame_width, at.frame_height), (64, 40));
        assert_eq!(source.copies.count, 0);
        // Without downscaling, a coarser request thresholds the given level.
        let (read, at) = source.select(&frame, Some(&half), 2, false).expect("level");
        assert!(core::ptr::eq(read, &half));
        assert_eq!(at.level, 1);
        // Level 0 is the frame whatever is given.
        let (read, _) = source.select(&frame, Some(&half), 0, true).expect("frame");
        assert!(core::ptr::eq(read, &frame));
    }

    #[test]
    fn a_coarser_level_is_built_from_the_given_half_level() {
        let frame = grey(64, 40, 5);
        let half = grey(32, 20, 77);
        let mut source = LevelSource::default();
        let (read, at) = source.select(&frame, Some(&half), 2, true).expect("level");
        let want = box_downscale_luma(&half, LEVEL_STRIDE_ALIGNMENT).expect("level");
        assert_eq!(
            pixels(read),
            pixels(&want),
            "level 2 from the given level 1"
        );
        assert_eq!((at.level, at.width, at.height), (2, 16, 10));
        assert_eq!(source.copies.count, 1);
    }

    #[test]
    fn a_given_level_of_the_wrong_size_is_refused() {
        let frame = grey(64, 40, 5);
        for (w, h) in [(64, 40), (31, 20), (32, 19), (16, 10)] {
            let wrong = grey(w, h, 0);
            let mut source = LevelSource::default();
            let Err(error) = source.select(&frame, Some(&wrong), 1, true) else {
                panic!("{w}x{h} is not the half level of 64x40");
            };
            assert_eq!(node_error(error).reason, WRONG_LEVEL_SIZE);
        }
        let odd = grey(65, 41, 5);
        for (w, h) in [(32, 20), (33, 21)] {
            let mut source = LevelSource::default();
            assert!(source.select(&odd, Some(&grey(w, h, 0)), 1, true).is_ok());
        }
    }

    #[test]
    fn full_frame_is_read_in_place() {
        let frame = grey(64, 40, 3);
        let mut source = LevelSource::default();
        let (read, _) = source.select(&frame, None, 0, true).expect("frame");
        assert!(core::ptr::eq(read, &frame));
        let (read, _) = source.select(&frame, None, 2, false).expect("frame");
        assert!(core::ptr::eq(read, &frame));
        assert_eq!(source.copies.count, 0);
    }
}
