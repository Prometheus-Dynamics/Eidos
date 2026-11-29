//! Stage 1, mask prep: adaptive-mean threshold into a byte mask or into
//! foreground runs, on a pyramid level of the frame.

use std::sync::{Arc, Mutex, Weak};

use daedalus::prelude::{NodeConfig, node};
use daedalus_cpu_author::Fault;
use eidos_aruco::{ArucoMaskPrep, ArucoMaskPrepArgs, ArucoMaskPrepConfig};
use eidos_core::{EidosError, FrameLease};
use eidos_frame::pyramid::{box_downscale_luma, box_downscale_luma_into};
use eidos_mask::AdaptiveThresholdConfig;

use crate::support::{CachedStage, OutputPool, frame_size, node_error};
use crate::types::{Mask, PyramidPlacement, Runs};
use eidos_core::stage_timing::CopyStats;

/// Row alignment of the levels the node downscales itself.
const LEVEL_STRIDE_ALIGNMENT: usize = 64;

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
/// The frame is read in place; a downscaled level reads its source once.
#[derive(Default)]
pub(crate) struct LevelSource {
    /// The levels below the requested one this call built, then the
    /// requested level (shared with the graph's other stages).
    levels: Vec<FrameLease>,
    shared: Option<Arc<FrameLease>>,
    /// The levels the last call downscaled itself (the software pyramid):
    /// count and bytes (their time is not taken: `ns` stays 0).
    pub(crate) copies: CopyStats,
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
    /// Level `Arc`s no entry uses, to fill again (their buffers belong to
    /// the stages' pools, so only a level replaces them).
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

    /// Downscales `src` by 2x into a free spare of matching size when one is
    /// available (zero allocations in steady state), and records it as `level`
    /// of `frame`.
    fn downscale_into(
        &mut self,
        frame: &Arc<FrameLease>,
        level: u8,
        src: &FrameLease,
    ) -> Result<Arc<FrameLease>, EidosError> {
        self.make_room();
        let (src_w, src_h) = frame_size(src);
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
                        box_downscale_luma_into(src, slot)?;
                        spare
                    }
                    None => Arc::new(box_downscale_luma(src, LEVEL_STRIDE_ALIGNMENT)?),
                }
            }
            None => Arc::new(box_downscale_luma(src, LEVEL_STRIDE_ALIGNMENT)?),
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
    fn push(
        &mut self,
        frame: &Arc<FrameLease>,
        level: u8,
        plane: Arc<FrameLease>,
    ) -> Arc<FrameLease> {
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
pub(crate) fn shared_level(frame: &Arc<FrameLease>, level: u8) -> Option<Arc<FrameLease>> {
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
        if level == 0 || !downscale_missing {
            return Ok((&**frame, placement(0, frame)));
        }
        let start: &FrameLease = frame;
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
        for step in 0..level {
            let prev = self.levels.last().unwrap_or(start);
            if step + 1 == level {
                let plane = shared.downscale_into(frame, level, prev)?;
                self.copies.add(plane_pixels(&plane) as usize, 0);
                drop(shared);
                let plane: &'a FrameLease = self.shared.insert(plane);
                return Ok((plane, placement(level, plane)));
            }
            let next = box_downscale_luma(prev, LEVEL_STRIDE_ALIGNMENT)?;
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
#[node(
    id = "eidos:aruco.mask_prep",
    summary = "ArUco mask prep: adaptive-mean threshold into a byte mask",
    inputs(port(name = frame, type_key = "styx:framelease"), config = MaskPrepConfig),
    outputs("mask"),
    state(MaskPrepState),
    shareable
)]
pub fn mask_prep(
    frame: Arc<FrameLease>,
    config: MaskPrepConfig,
    state: &mut MaskPrepState,
) -> Result<Arc<Mask>, Fault> {
    let MaskPrepState {
        stage,
        source,
        outputs,
    } = state;
    let prep = stage.get(config, |config| ArucoMaskPrep::new(config.stage_config()));
    let (plane, placement) = source
        .select(&frame, config.pyramid_level, config.downscale_missing)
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
                    src: plane.into(),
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
/// mask `aruco.mask_prep` writes.
#[node(
    id = "eidos:aruco.mask_prep_runs",
    summary = "ArUco mask prep: adaptive-mean threshold into foreground runs",
    inputs(port(name = frame, type_key = "styx:framelease"), config = MaskPrepConfig),
    outputs("runs"),
    state(MaskPrepRunsState),
    shareable
)]
pub fn mask_prep_runs(
    frame: Arc<FrameLease>,
    config: MaskPrepConfig,
    state: &mut MaskPrepRunsState,
) -> Result<Arc<Runs>, Fault> {
    let MaskPrepRunsState {
        stage,
        source,
        outputs,
    } = state;
    let prep = stage.get(config, |config| ArucoMaskPrep::new(config.stage_config()));
    let (plane, placement) = source
        .select(&frame, config.pyramid_level, config.downscale_missing)
        .map_err(node_error)?;
    let runs = outputs
        .fill(
            || Ok(Runs::default()),
            |runs| {
                runs.placement = placement;
                prep.apply_runs_into(plane.into(), &mut runs.runs)
            },
        )
        .map_err(node_error)?;
    Ok(runs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use eidos_core::{FourCc, FrameLeaseCompat};

    fn grey(width: u32, height: u32, seed: u8) -> Arc<FrameLease> {
        let mut host = eidos_frame::allocate(FourCc::GREY, width, height).expect("frame");
        paint(&mut host, seed);
        Arc::new(host)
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
    /// address, same buffer, and (as from a fixture or a source without
    /// clocks) the same timestamp and sequence. A stage must never get the
    /// level of the frame that was there before.
    #[test]
    fn a_reused_frame_allocation_never_gets_the_old_frames_level() {
        let mut frame = grey(64, 40, 1);
        let mut first = LevelSource::default();
        let (old, _) = first.select(&frame, 1, true).expect("level");
        let old = pixels(old);
        drop(first);
        if let Some(reused) = Arc::get_mut(&mut frame) {
            paint(reused, 101);
        }
        let mut second = LevelSource::default();
        let (got, _) = second.select(&frame, 1, true).expect("level");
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
        let (a, pa) = first.select(&frame, 1, true).expect("level");
        let (b, pb) = second.select(&frame, 1, true).expect("level");
        assert!(core::ptr::eq(a, b), "one level for both stages");
        assert_eq!(pa, pb);
        assert_eq!((pa.width, pa.height), (32, 20));
        assert_eq!(first.copies.count + second.copies.count, 1);
    }

    #[test]
    fn full_frame_is_read_in_place() {
        let frame = grey(64, 40, 3);
        let mut source = LevelSource::default();
        let (read, _) = source.select(&frame, 0, true).expect("frame");
        assert!(core::ptr::eq(read, &*frame));
        let (read, _) = source.select(&frame, 2, false).expect("frame");
        assert!(core::ptr::eq(read, &*frame));
        assert_eq!(source.copies.count, 0);
    }
}
