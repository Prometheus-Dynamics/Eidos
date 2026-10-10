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
    CompactRunImage, RefinedCorners, rescale_quads_subpixel,
};
use eidos_core::{BufferPool, EidosError, FrameLease, box_downscale_luma_in};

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
        self.mask_prep.apply_runs_into(coarse, &mut self.runs)?;
        self.quad_finder
            .apply_runs_into(&self.runs, &mut self.quads)?;
        rescale_quads_subpixel(
            &self.quads,
            (cw as usize, ch as usize),
            (frame_size.0 as usize, frame_size.1 as usize),
            edge_offset,
            subpixel,
        );
        Ok(u64::from(cw) * u64::from(ch))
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
