//! The coarse quad search: candidate quads on the level below the one full
//! search thresholds (the quarter-size level by default), for tags the
//! threshold's window hollows out at the finer level.
//!
//! At the half-size level the adaptive mean's window (radius 3) is small
//! against a tag tens of pixels across: inside a large dark cell the mean
//! falls to the cell's own darkness, so the cell reads light and the tag's
//! outline breaks up. The level below sees the same tag at half the size,
//! where the same window spans its cells, and gives it a clean outline. On
//! the webcam stills that recovers 117 of 426 lost tags (31 to 152 px wide,
//! median 47), and on the recorded test video 17, with no false positives.
//!
//! The coarse level costs about a third of the finer level's mask and quad
//! stages, too much to add to every full search on a 1 ms budget, so the
//! tracked detector runs it on the first tracked frame after each full
//! search, and `TrackedTagDetector::apply_still_into` after the full search
//! of a single image.

use crate::EidosResult;
use eidos_aruco::{
    ArucoMaskPrep, ArucoMaskPrepConfig, ArucoQuads, CandidateQuadFinder, CandidateQuadFinderConfig,
    CompactRunImage, CompactRunSlices, RefinedCorners, RunQuadSlices, rescale_quads_subpixel,
};
use eidos_core::stage_probe::StageScope;
use eidos_core::{BufferPool, EidosError, FrameLease, box_downscale_luma_in, box2_row};

/// A coarse search of a level whose rows arrive top to bottom
/// ([`CoarseSearch::begin_slices`]): the coarse rows built so far and the
/// sliced mask and quad passes over them.
#[derive(Clone, Debug, Default)]
pub struct CoarseSlices {
    active: bool,
    /// Coarse rows built from the level so far.
    rows_built: usize,
    /// The quads are found once, whole, when the search finishes; the rows
    /// only build and threshold ([`CoarseSearch::defer_quads`]).
    quads_at_end: bool,
    runs: CompactRunImage,
    mask: CompactRunSlices,
    quads: RunQuadSlices,
}

/// The coarse quad search; see the module docs. Scratch lives in the stage;
/// after warm-up no call allocates.
pub struct CoarseSearch {
    mask_prep: ArucoMaskPrep,
    quad_finder: CandidateQuadFinder,
    runs: CompactRunImage,
    /// Coarse quads of the last search, coarse-level pixels.
    quads: ArucoQuads,
    pool: BufferPool,
    /// The coarse level built from the caller's level, when the frame does
    /// not carry one.
    built: Option<FrameLease>,
}

impl CoarseSearch {
    /// `mask` and `quads`: the full search's mask prep and quad finder
    /// configuration, applied unchanged to the coarse level.
    pub fn new(mask: ArucoMaskPrepConfig, quads: CandidateQuadFinderConfig) -> Self {
        Self {
            mask_prep: ArucoMaskPrep::new(mask),
            quad_finder: CandidateQuadFinder::new(quads),
            runs: CompactRunImage::default(),
            quads: ArucoQuads::default(),
            pool: BufferPool::lazy(0, 1),
            built: None,
        }
    }

    /// Searches the coarse level of `level` (a pyramid level of `frame`, or
    /// `frame` itself) and writes its quads as sub-pixel quads of `frame`
    /// into `subpixel`, with `edge_offset` as the full search uses. The
    /// coarse level is the frame's pyramid level of half `level`'s size when
    /// the frame carries one, else `level` box-downscaled 2x2 into the
    /// stage's pool. Returns the coarse-level pixels thresholded.
    pub fn apply_into(
        &mut self,
        frame: &FrameLease,
        level: &FrameLease,
        edge_offset: f32,
        subpixel: &mut RefinedCorners,
    ) -> EidosResult<u64> {
        let frame_size = size_of(frame);
        let (lw, lh) = size_of(level);
        let want = (lw / 2, lh / 2);
        let provided =
            (1..=4u8).find_map(|k| frame.pyramid_level(k).filter(|l| size_of(l) == want));
        if provided.is_none() {
            let _stage = StageScope::enter("tag.coarse level");
            let built = box_downscale_luma_in(level, 1, &self.pool).map_err(|_| {
                EidosError::InvalidFrameDescriptor {
                    reason: "coarse level could not be built from the level",
                }
            })?;
            self.built = Some(built);
        }
        let coarse = match provided {
            Some(provided) => provided,
            None => self
                .built
                .as_ref()
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "coarse level missing",
                })?,
        };
        let (cw, ch) = size_of(coarse);
        let stage = StageScope::enter("tag.mask");
        self.mask_prep.apply_runs_into(coarse, &mut self.runs)?;
        drop(stage);
        let stage = StageScope::enter("tag.quads");
        self.quad_finder
            .apply_runs_into(&self.runs, &mut self.quads)?;
        drop(stage);
        rescale_quads_subpixel(
            &self.quads,
            (cw as usize, ch as usize),
            (frame_size.0 as usize, frame_size.1 as usize),
            edge_offset,
            subpixel,
        );
        Ok(u64::from(cw) * u64::from(ch))
    }

    /// Starts [`Self::apply_into`] on a `level` whose rows arrive top to
    /// bottom: the coarse level is built from `level` row by row as its
    /// rows land ([`Self::advance_slices`]) and searched as it fills.
    /// Returns `false`, starting nothing, when `frame` carries its own
    /// coarse level, which the search then reads whole.
    pub fn begin_slices(
        &mut self,
        frame: &FrameLease,
        level: &FrameLease,
        slices: &mut CoarseSlices,
    ) -> EidosResult<bool> {
        slices.active = false;
        let (lw, lh) = size_of(level);
        let want = (lw / 2, lh / 2);
        if (1..=4u8).any(|k| frame.pyramid_level(k).is_some_and(|l| size_of(l) == want)) {
            return Ok(false);
        }
        // The buffer and frame description of the coarse level; its rows
        // are rewritten from the level's as they land. The last frame's
        // coarse level serves when it has this one's size and the level is
        // uncropped (the search reads only its size and pixels).
        let reuse = level.meta().crop.is_none()
            && self
                .built
                .as_ref()
                .is_some_and(|built| size_of(built) == want && built.meta().crop.is_none());
        if !reuse {
            let built = box_downscale_luma_in(level, 1, &self.pool).map_err(|_| {
                EidosError::InvalidFrameDescriptor {
                    reason: "coarse level could not be built from the level",
                }
            })?;
            self.built = Some(built);
        }
        let built = self
            .built
            .as_ref()
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "coarse level missing",
            })?;
        self.mask_prep
            .begin_runs_slices(built, &mut slices.runs, &mut slices.mask)?;
        self.quad_finder.begin_runs_slices(&mut slices.quads);
        slices.rows_built = 0;
        slices.quads_at_end = false;
        slices.active = true;
        Ok(true)
    }

    /// Builds the coarse rows that level rows `0..level_rows` complete
    /// (coarse row `y` reads level rows `2y` and `2y + 1`) and searches the
    /// coarse rows they finish.
    pub fn advance_slices(
        &mut self,
        level: &FrameLease,
        level_rows: usize,
        slices: &mut CoarseSlices,
    ) -> EidosResult<()> {
        if !slices.active {
            return Ok(());
        }
        let built = self
            .built
            .as_mut()
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "coarse level missing",
            })?;
        let (cw, ch) = size_of(built);
        let ready = (level_rows / 2).min(ch as usize);
        if ready > slices.rows_built {
            let source = level
                .luma_rows()
                .map_err(|_| EidosError::InvalidFrameDescriptor {
                    reason: "coarse level source has no luma rows",
                })?;
            let mut planes = built.planes_mut();
            let stride = planes[0].stride();
            let data = planes[0].data();
            for y in slices.rows_built..ready {
                let (Some(top), Some(bottom)) = (source.row(2 * y), source.row(2 * y + 1)) else {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "coarse level source rows missing",
                    });
                };
                let row = &mut data[y * stride..y * stride + cw as usize];
                box2_row(top.data(), bottom.data(), row, cw as usize);
            }
            slices.rows_built = ready;
        }
        let built = self
            .built
            .as_ref()
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "coarse level missing",
            })?;
        let done = self.mask_prep.advance_runs_slices(
            built,
            slices.rows_built,
            &mut slices.runs,
            &mut slices.mask,
        )?;
        if slices.quads_at_end {
            return Ok(());
        }
        self.quad_finder
            .advance_runs_slices(&slices.runs, done, &mut slices.quads)
    }

    /// A sliced search from here on only builds and thresholds its rows;
    /// [`Self::finish_slices_into`] finds the quads of the finished runs
    /// whole.
    pub(crate) fn defer_quads(slices: &mut CoarseSlices) {
        slices.quads_at_end = true;
    }

    /// [`Self::apply_into`] on the complete `level` of a sliced search:
    /// the same sub-pixel quads and return value, with the coarse level
    /// built and searched as its rows arrived. Runs [`Self::apply_into`]
    /// when the search was not sliced.
    pub fn finish_slices_into(
        &mut self,
        frame: &FrameLease,
        level: &FrameLease,
        edge_offset: f32,
        subpixel: &mut RefinedCorners,
        slices: &mut CoarseSlices,
    ) -> EidosResult<u64> {
        if !slices.active {
            return self.apply_into(frame, level, edge_offset, subpixel);
        }
        let (_, lh) = size_of(level);
        self.advance_slices(level, lh as usize, slices)?;
        slices.active = false;
        let frame_size = size_of(frame);
        let built = self
            .built
            .as_ref()
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "coarse level missing",
            })?;
        let (cw, ch) = size_of(built);
        if slices.quads_at_end {
            self.quad_finder
                .apply_runs_into(&slices.runs, &mut self.quads)?;
        } else {
            self.quad_finder.finish_runs_slices(
                &slices.runs,
                &mut slices.quads,
                &mut self.quads,
            )?;
        }
        rescale_quads_subpixel(
            &self.quads,
            (cw as usize, ch as usize),
            (frame_size.0 as usize, frame_size.1 as usize),
            edge_offset,
            subpixel,
        );
        Ok(u64::from(cw) * u64::from(ch))
    }

    /// Drops a sliced search: the next [`Self::finish_slices_into`] runs
    /// [`Self::apply_into`].
    pub fn stop_slices(slices: &mut CoarseSlices) {
        slices.active = false;
    }

    /// Coarse quads of the last [`Self::apply_into`], coarse-level pixels.
    pub fn quads(&self) -> &ArucoQuads {
        &self.quads
    }
}

fn size_of(frame: &FrameLease) -> (u32, u32) {
    let resolution = frame.meta().format.resolution;
    (resolution.width.get(), resolution.height.get())
}
