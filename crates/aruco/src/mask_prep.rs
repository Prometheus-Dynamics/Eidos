use crate::EidosResult;
use eidos_core::{FrameLease, MaskFrame};
use eidos_frame::FrameRoi;
use eidos_mask::{
    AdaptiveMeanThreshold, AdaptiveMeanThresholdDiagnostics, AdaptiveThresholdConfig,
    CompactRunImage, CompactRunSlices, ThresholdArgs, ThresholdPolarity,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct ArucoMaskPrepConfig {
    #[param(flatten)]
    pub adaptive: AdaptiveThresholdConfig,
    /// Mark pixels darker than the local mean (marker borders) as foreground.
    #[param(default = true)]
    pub invert: bool,
}

impl Default for ArucoMaskPrepConfig {
    fn default() -> Self {
        Self {
            adaptive: AdaptiveThresholdConfig {
                radius: 3,
                offset: 7,
            },
            invert: true,
        }
    }
}

pub struct ArucoMaskPrepArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut MaskFrame,
}

pub struct ArucoMaskPrep {
    threshold: AdaptiveMeanThreshold,
    invert: bool,
}

impl ArucoMaskPrep {
    pub fn new(config: ArucoMaskPrepConfig) -> Self {
        Self {
            threshold: AdaptiveMeanThreshold::new(config.adaptive),
            invert: config.invert,
        }
    }

    pub fn apply(&mut self, args: ArucoMaskPrepArgs<'_>) -> EidosResult<()> {
        if self.invert {
            self.threshold.apply_with_polarity(
                ThresholdArgs {
                    src: args.src,
                    dst: args.dst,
                },
                ThresholdPolarity::BinaryInv,
            )?;
        } else {
            self.threshold.apply(ThresholdArgs {
                src: args.src,
                dst: args.dst,
            })?;
        }
        Ok(())
    }

    /// Runs [`Self::apply`] dispatching disjoint row bands through `exec`.
    pub fn apply_with_executor(
        &mut self,
        args: ArucoMaskPrepArgs<'_>,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        self.threshold.apply_with_polarity_and_executor(
            ThresholdArgs {
                src: args.src,
                dst: args.dst,
            },
            self.polarity(),
            exec,
        )
    }

    /// Thresholds `src` straight into per-row foreground runs, without
    /// writing a byte mask.
    ///
    /// `dst` holds exactly the runs of the nonzero pixels that
    /// [`ArucoMaskPrep::apply`] would write for the same source, and is the
    /// input of [`crate::CandidateQuadFinder::apply_runs_into`]. It is
    /// resized to the source dimensions and reused across calls, so steady
    /// state makes no heap allocations.
    pub fn apply_runs_into(
        &mut self,
        src: &FrameLease,
        dst: &mut CompactRunImage,
    ) -> EidosResult<()> {
        self.threshold
            .apply_compact_runs_with_polarity(src, dst, self.polarity())
    }

    /// Runs [`Self::apply_runs_into`] dispatching disjoint row bands through `exec`.
    pub fn apply_runs_with_executor(
        &mut self,
        src: &FrameLease,
        dst: &mut CompactRunImage,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        self.threshold
            .apply_compact_runs_with_executor(src, dst, self.polarity(), exec)
    }

    /// Fuses 2x2 (`shift == 1`) or 4x4 (`shift == 2`) box downscaling of a luma
    /// or raw Bayer8 `src` frame with radius-3 adaptive-mean compact-run
    /// extraction across `exec`, eliminating intermediate downscaled frame
    /// traffic and one multi-core barrier.
    pub fn apply_box_downscaled_runs_with_executor(
        &mut self,
        src: &FrameLease,
        shift: u32,
        dst: &mut CompactRunImage,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        self.threshold
            .apply_box_downscaled_compact_runs_with_executor(src, shift, dst, self.polarity(), exec)
    }

    /// Fuses 2x2 (`shift == 1`) or 4x4 (`shift == 2`) box downscaling of a
    /// direct-luma `src` frame with radius-3 adaptive-mean compact-run
    /// extraction over the downscaled row range `row_start..row_end` across
    /// `exec`.
    pub fn apply_box_downscaled_runs_row_range_with_executor(
        &mut self,
        src: &FrameLease,
        shift: u32,
        row_start: usize,
        row_end: usize,
        dst: &mut CompactRunImage,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        self.threshold
            .apply_box_downscaled_compact_runs_row_range_with_executor(
                src,
                shift,
                row_start,
                row_end,
                dst,
                self.polarity(),
                exec,
            )
    }

    /// Bandwidth-reduced variant of
    /// [`Self::apply_box_downscaled_runs_row_range_with_executor`] using
    /// strided row reads (`1-in-4` for 2-bpp / `2-in-4` for 1-bpp at
    /// `shift == 2`, and `1-in-8` / `2-in-8` at `shift == 3`) to cut external
    /// RAM bandwidth on discovery strips and dense-board fallback passes.
    pub fn apply_coarse_downscaled_runs_row_range_with_executor(
        &mut self,
        src: &FrameLease,
        shift: u32,
        row_start: usize,
        row_end: usize,
        dst: &mut CompactRunImage,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        self.threshold
            .apply_coarse_downscaled_compact_runs_row_range_with_executor(
                src,
                shift,
                row_start,
                row_end,
                dst,
                self.polarity(),
                exec,
            )
    }

    /// Starts [`ArucoMaskPrep::apply_runs_into`] over a frame whose rows
    /// arrive top to bottom: resets `dst` to the frame size and `slices` to
    /// the frame. Reads no pixels.
    pub fn begin_runs_slices(
        &mut self,
        src: &FrameLease,
        dst: &mut CompactRunImage,
        slices: &mut CompactRunSlices,
    ) -> EidosResult<()> {
        let polarity = self.polarity();
        self.threshold
            .begin_compact_runs_slices(src, dst, polarity, slices)
    }

    /// Thresholds the rows of `src` that rows `0..rows_ready` complete into
    /// `dst` and returns the rows of `dst` finished. A row needs the
    /// threshold radius of rows below it, so the finished rows trail
    /// `rows_ready` until it reaches the height; rows at or past
    /// `rows_ready` are never read. Once every row is ready, `dst` holds
    /// exactly the runs of [`ArucoMaskPrep::apply_runs_into`], however the
    /// rows were split.
    pub fn advance_runs_slices(
        &mut self,
        src: &FrameLease,
        rows_ready: usize,
        dst: &mut CompactRunImage,
        slices: &mut CompactRunSlices,
    ) -> EidosResult<usize> {
        self.threshold
            .advance_compact_runs_slices(src, rows_ready, dst, slices)
    }

    /// Thresholds the `roi` window of `src` into the window's foreground
    /// runs, in window coordinates (`dst` is `roi.width` x `roi.height`).
    ///
    /// The runs are those [`ArucoMaskPrep::apply_runs_into`] writes for a
    /// frame holding only the window's pixels: a pixel at least the
    /// threshold radius from every window edge that is not also a frame
    /// edge has the value it has in the full-frame runs. The tracked
    /// detector (`eidos_detectors::aruco::TrackedTagDetector`) searches
    /// these windows around predicted tags. Reads the pixels in place;
    /// steady state makes no heap allocations.
    pub fn apply_runs_roi_into(
        &mut self,
        src: &FrameLease,
        roi: FrameRoi,
        dst: &mut CompactRunImage,
    ) -> EidosResult<()> {
        self.threshold
            .apply_compact_runs_roi_with_polarity(src, roi, dst, self.polarity())
    }

    /// Runs [`Self::apply_runs_roi_into`] dispatching disjoint row bands of
    /// `roi` through `exec`.
    pub fn apply_runs_roi_with_executor(
        &mut self,
        src: &FrameLease,
        roi: FrameRoi,
        dst: &mut CompactRunImage,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        self.threshold
            .apply_compact_runs_roi_with_executor(src, roi, dst, self.polarity(), exec)
    }

    /// The threshold settings and polarity (a GPU route's).
    #[doc(hidden)]
    pub fn config(&self) -> ArucoMaskPrepConfig {
        ArucoMaskPrepConfig {
            adaptive: self.threshold.config(),
            invert: self.invert,
        }
    }

    /// The threshold window radius in pixels: how far the window edge
    /// reaches into [`ArucoMaskPrep::apply_runs_roi_into`]'s output.
    pub fn radius(&self) -> usize {
        self.threshold.config().radius
    }

    fn polarity(&self) -> ThresholdPolarity {
        if self.invert {
            ThresholdPolarity::BinaryInv
        } else {
            ThresholdPolarity::Binary
        }
    }

    pub fn apply_row_range(
        &mut self,
        args: ArucoMaskPrepArgs<'_>,
        row_start: usize,
        row_end: usize,
    ) -> EidosResult<()> {
        let polarity = self.polarity();
        self.threshold.apply_row_range_with_polarity(
            ThresholdArgs {
                src: args.src,
                dst: args.dst,
            },
            row_start,
            row_end,
            polarity,
        )
    }

    pub fn diagnostics(&self) -> AdaptiveMeanThresholdDiagnostics {
        self.threshold.diagnostics()
    }

    /// Sub-step times of the last call (zero without `stage-timing`).
    pub fn last_substage_ns(&self) -> crate::MaskSubstageNs {
        crate::MaskSubstageNs::from_diagnostics(self.threshold.diagnostics())
    }

    /// Scratch bytes `(in use, capacity)` of the threshold. No allocation.
    pub fn scratch_bytes(&self) -> (usize, usize) {
        self.threshold.scratch_bytes()
    }
}
