//! Stage 1, mask prep: adaptive-mean threshold into a byte mask or into
//! foreground runs, on a pyramid level of the frame.

use std::sync::{Arc, Mutex};

use daedalus::prelude::{NodeConfig, node};
use daedalus_cpu_author::Fault;
use eidos_aruco::{ArucoMaskPrep, ArucoMaskPrepArgs, ArucoMaskPrepConfig};
use eidos_core::{EidosError, FrameLease, FrameRef};
#[cfg(test)]
use eidos_frame::pyramid::box_downscale_luma;
use eidos_frame::pyramid::{box_downscale_luma_into_ref, box_downscale_luma_ref};
use eidos_mask::AdaptiveThresholdConfig;

use crate::frames::{FrameIdentity, FrameRead, StyxFrame, read_frame};
use crate::support::{CachedStage, OutputPool, frame_size, node_error};
use crate::types::{Mask, PyramidPlacement, Runs};
use eidos_core::stage_timing::CopyStats;

/// Row alignment of the levels the node downscales itself.
const LEVEL_STRIDE_ALIGNMENT: usize = 64;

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

/// Picks the plane a mask stage thresholds: the half-size level the caller
/// wired in (paired with the frame by the host, e.g. an ISP output of the
/// same job), else a level downscaled here, else the frame. The frame and a
/// given level are read in place; a downscaled level reads its source once.
#[derive(Default)]
pub(crate) struct LevelSource {
    /// The levels below the requested one this call built, then the
    /// requested level (shared with the graph's other stages).
    levels: Vec<FrameLease>,
    shared: Option<Arc<FrameLease>>,
    /// The requested level, built by this stage for a frame whose levels are
    /// not shared (refilled in place frame after frame: no allocation once
    /// warm).
    own: Option<FrameLease>,
    /// Why the last frame's levels were not shared between stages
    /// ([`crate::frames::LEVELS_NOT_SHARED_METADATA`] and the like), when
    /// they were not and a level had to be built.
    pub(crate) not_shared: Option<&'static str>,
    /// The levels the last call downscaled itself (the software pyramid):
    /// count and bytes (their time is not taken: `ns` stays 0).
    pub(crate) copies: CopyStats,
}

/// The software levels built for the frames in flight, shared by every
/// stage of a graph: the stages of one tick get the same frame, so the
/// first one to need a missing level builds it and the others reuse it
/// instead of downscaling the frame again. An entry names its frame by
/// [`FrameIdentity`] (pool, buffer, generation), not by its address: a
/// buffer refilled with another frame has a new generation, so a reused
/// buffer never gets the old frame's level, and the entry holds no lease,
/// so the buffer goes back to its pool as soon as the graph lets the frame
/// go. An entry of an older frame of the same buffer is recycled when the
/// buffer's next frame comes. The level `Arc`s are reused once no stage
/// holds them, so after warm-up nothing allocates.
struct SharedLevels {
    entries: Vec<SharedLevel>,
    /// Level `Arc`s no entry uses, to fill again (their buffers belong to
    /// the stages' pools, so only a level replaces them).
    spare: Vec<Arc<FrameLease>>,
}

struct SharedLevel {
    frame: FrameIdentity,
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
    fn find(&mut self, frame: &FrameLease, level: u8) -> Option<Arc<FrameLease>> {
        self.recycle(frame);
        self.entries
            .iter()
            .find(|entry| entry.level == level && entry.frame.is(frame))
            .map(|entry| Arc::clone(&entry.plane))
    }

    /// Downscales `src` by 2x into a free spare of matching size when one is
    /// available (zero allocations in steady state), and records it as `level`
    /// of `frame`.
    fn downscale_into(
        &mut self,
        frame: &FrameLease,
        level: u8,
        src: FrameRef<'_>,
    ) -> Result<Arc<FrameLease>, EidosError> {
        self.make_room();
        let (src_w, src_h) = frame_size(&src);
        let target = (src_w / 2, src_h / 2);
        let free = self
            .spare
            .iter()
            .position(|spare| unique(spare) && frame_size(spare) == target);
        let plane = match free {
            Some(index) => {
                let mut spare = self.spare.swap_remove(index);
                match Arc::get_mut(&mut spare) {
                    Some(slot) => {
                        box_downscale_luma_into_ref(src, slot)?;
                        spare
                    }
                    None => Arc::new(box_downscale_luma_ref(src, LEVEL_STRIDE_ALIGNMENT)?),
                }
            }
            None => Arc::new(box_downscale_luma_ref(src, LEVEL_STRIDE_ALIGNMENT)?),
        };
        Ok(self.push(frame, level, plane))
    }

    /// Reserves the lists once, and frees an entry when they are full,
    /// before a new level is made, so its spare can hold it: the oldest one
    /// no stage holds (the stages of a frame in flight still find theirs),
    /// else the oldest.
    fn make_room(&mut self) {
        if self.entries.capacity() == 0 {
            self.entries.reserve_exact(SHARED_LEVEL_ENTRIES);
            self.spare.reserve_exact(2 * SHARED_LEVEL_ENTRIES);
        }
        if self.entries.len() >= SHARED_LEVEL_ENTRIES {
            let index = self
                .entries
                .iter()
                .position(|entry| Arc::strong_count(&entry.plane) == 1)
                .unwrap_or(0);
            let entry = self.entries.remove(index);
            self.park(entry);
        }
    }

    /// Records `plane` as level `level` of `frame` (after
    /// [`SharedLevels::make_room`]).
    fn push(&mut self, frame: &FrameLease, level: u8, plane: Arc<FrameLease>) -> Arc<FrameLease> {
        self.entries.push(SharedLevel {
            frame: FrameIdentity::of(frame),
            level,
            plane: Arc::clone(&plane),
        });
        plane
    }

    /// Entries of older frames of `frame`'s buffer (refilled since) give
    /// their `Arc`s to the spares.
    fn recycle(&mut self, frame: &FrameLease) {
        let mut index = 0;
        while index < self.entries.len() {
            if self.entries[index].frame.is_older_frame_of(frame) {
                let entry = self.entries.swap_remove(index);
                self.park(entry);
            } else {
                index += 1;
            }
        }
    }

    /// Keeps `entry`'s `Arc` with the spares, while there is room.
    fn park(&mut self, entry: SharedLevel) {
        if self.spare.len() < self.spare.capacity() {
            self.spare.push(entry.plane);
        }
    }
}

/// The level `level` of `frame` a mask stage of this graph has already
/// downscaled (see [`SharedLevels`]), if one did: a reader outside the mask
/// stages takes it rather than building its own copy of the same pixels.
pub(crate) fn shared_level(frame: &FrameLease, level: u8) -> Option<Arc<FrameLease>> {
    SHARED_LEVELS.lock().ok()?.find(frame, level)
}

/// No stage holds `plane`: a spare free to fill again.
fn unique(plane: &Arc<FrameLease>) -> bool {
    Arc::strong_count(plane) == 1 && Arc::weak_count(plane) == 0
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
    Shared,
    Own,
}

impl LevelSource {
    /// The plane to threshold for `frame` (see [`LevelSource`]); `half` is
    /// the half-size level wired in, if any.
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
            Ok(frame),
            half.map(FrameRef::from),
            level,
            downscale_missing,
        )?;
        let plane = plane.as_lease().ok_or(EidosError::InvalidFrameDescriptor {
            reason: "pyramid level of a lease is not a lease",
        })?;
        Ok((plane, placement))
    }

    /// [`LevelSource::select`] for a frame read by [`read_frame`], whatever
    /// made it. A frame whose levels cannot be named safely between stages
    /// ([`FrameRead`]'s refusals) never meets the shared levels: its level is
    /// built here, and [`LevelSource::not_shared`] says why.
    pub(crate) fn select_read<'a>(
        &'a mut self,
        frame: &'a FrameRead<'_>,
        half: Option<FrameRef<'a>>,
        level: u8,
        downscale_missing: bool,
    ) -> Result<(FrameRef<'a>, PyramidPlacement), EidosError> {
        self.pick(
            frame.frame_ref(),
            frame.level_key(),
            half,
            level,
            downscale_missing,
        )
    }

    /// `key` is the lease the shared levels name `frame` by, or why they may
    /// not.
    fn pick<'a>(
        &'a mut self,
        frame: FrameRef<'a>,
        key: Result<&FrameLease, &'static str>,
        half: Option<FrameRef<'a>>,
        level: u8,
        downscale_missing: bool,
    ) -> Result<(FrameRef<'a>, PyramidPlacement), EidosError> {
        let (picked, placement) = self.build(frame, key, half, level, downscale_missing)?;
        let plane = match picked {
            Picked::Frame => frame,
            Picked::Half => half.unwrap_or(frame),
            Picked::Shared => self.shared.as_deref().map_or(frame, FrameRef::from),
            Picked::Own => self.own.as_ref().map_or(frame, FrameRef::from),
        };
        Ok((plane, placement))
    }

    fn build(
        &mut self,
        frame: FrameRef<'_>,
        key: Result<&FrameLease, &'static str>,
        half: Option<FrameRef<'_>>,
        level: u8,
        downscale_missing: bool,
    ) -> Result<(Picked, PyramidPlacement), EidosError> {
        // Dropping last frame's levels returns their buffers to the pool.
        self.levels.clear();
        self.shared = None;
        self.not_shared = None;
        self.copies = CopyStats::default();
        let (frame_width, frame_height) = frame_size(&frame);
        let placement = |level: u8, (width, height): (u32, u32)| PyramidPlacement {
            level,
            width,
            height,
            frame_width,
            frame_height,
        };
        if level == 0 {
            return Ok((Picked::Frame, placement(0, (frame_width, frame_height))));
        }
        if let Some(half) = half {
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
        } else if !downscale_missing {
            return Ok((Picked::Frame, placement(0, (frame_width, frame_height))));
        }
        // The chain starts at the given half-size level when there is one.
        let (start, first) = match half {
            Some(half) => (half, 1),
            None => (frame, 0),
        };
        let key = match key {
            Ok(key) => key,
            Err(reason) => {
                self.not_shared = Some(reason);
                return self.build_own(start, first, level, placement);
            }
        };
        let mut shared = SHARED_LEVELS
            .lock()
            .map_err(|_| EidosError::InvalidFrameDescriptor {
                reason: "shared pyramid levels lock poisoned",
            })?;
        if let Some(plane) = shared.find(key, level) {
            drop(shared);
            let size = frame_size(&*plane);
            self.shared = Some(plane);
            return Ok((Picked::Shared, placement(level, size)));
        }
        for step in first..level {
            let prev = self.levels.last().map_or(start, FrameRef::from);
            if step + 1 == level {
                let plane = shared.downscale_into(key, level, prev)?;
                self.copies.add(plane_pixels(&plane) as usize, 0);
                drop(shared);
                let size = frame_size(&*plane);
                self.shared = Some(plane);
                return Ok((Picked::Shared, placement(level, size)));
            }
            let next = box_downscale_luma_ref(prev, LEVEL_STRIDE_ALIGNMENT)?;
            self.copies.add(plane_pixels(&next) as usize, 0);
            self.levels.push(next);
        }
        Err(EidosError::InvalidFrameDescriptor {
            reason: "pyramid level not built",
        })
    }

    /// Builds the level of a frame whose levels are not shared from `start`
    /// (level `first`), the requested level into [`LevelSource::own`].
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
/// `level`, when wired, is the frame's half-size level (the host pairs it,
/// e.g. by entry id); without it the node builds the level from the frame.
#[node(
    id = "eidos:aruco.mask_prep",
    summary = "ArUco mask prep: adaptive-mean threshold into a byte mask",
    inputs(
        port(name = frame, type_key = "styx:frame"),
        port(name = level, type_key = "styx:frame"),
        config = MaskPrepConfig
    ),
    outputs("mask"),
    state(MaskPrepState),
    shareable
)]
pub fn mask_prep(
    frame: &StyxFrame,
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
    let frame = read_frame(frame).map_err(node_error)?;
    let level = level.map(read_frame).transpose().map_err(node_error)?;
    let (plane, placement) = source
        .select_read(
            &frame,
            level.as_ref().map(FrameRead::frame_ref),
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
    Ok(mask)
}

#[derive(Default)]
pub struct MaskPrepRunsState {
    stage: CachedStage<MaskPrepConfig, ArucoMaskPrep>,
    source: LevelSource,
    outputs: OutputPool<Runs>,
}

/// Thresholds a pyramid level of `frame` straight into foreground runs
/// (`eidos:runs`); no mask is written. The runs are exactly the runs of the
/// mask `aruco.mask_prep` writes; `level` is as there.
#[node(
    id = "eidos:aruco.mask_prep_runs",
    summary = "ArUco mask prep: adaptive-mean threshold into foreground runs",
    inputs(
        port(name = frame, type_key = "styx:frame"),
        port(name = level, type_key = "styx:frame"),
        config = MaskPrepConfig
    ),
    outputs("runs"),
    state(MaskPrepRunsState),
    shareable
)]
pub fn mask_prep_runs(
    frame: &StyxFrame,
    level: Option<&StyxFrame>,
    config: MaskPrepConfig,
    state: &mut MaskPrepRunsState,
) -> Result<Arc<Runs>, Fault> {
    let MaskPrepRunsState {
        stage,
        source,
        outputs,
    } = state;
    let prep = stage.get(config, |config| ArucoMaskPrep::new(config.stage_config()));
    let frame = read_frame(frame).map_err(node_error)?;
    let level = level.map(read_frame).transpose().map_err(node_error)?;
    let (plane, placement) = source
        .select_read(
            &frame,
            level.as_ref().map(FrameRead::frame_ref),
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
    Ok(runs)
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
        let (mut first, mut second) = (LevelSource::default(), LevelSource::default());
        let (a, pa) = first.select(&frame, None, 1, true).expect("level");
        let (b, pb) = second.select(&frame, None, 1, true).expect("level");
        assert!(core::ptr::eq(a, b), "one level for both stages");
        assert_eq!(pa, pb);
        assert_eq!((pa.width, pa.height), (32, 20));
        assert_eq!(first.copies.count + second.copies.count, 1);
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
