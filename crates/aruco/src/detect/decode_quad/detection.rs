use super::border::decode_masked_border;
use super::grid::{
    CellPlacement, GridSource, MAX_GRID_CELLS, PERSPECTIVE_POINT_MAX_CELL_PX,
    POINT_SAMPLE_MAX_CELL_PX, border_bright_count, cell_pitch_ge, cell_pitch_lt,
    grid_border_payload_extrema, key_bit_for_index, off_frame_cells, otsu_dark_level,
    payload_key_above, projective_weights, quad_corners_f32, sample_full_grid_mean3x3_at,
    sample_full_grid_nearest_at, sample_full_grid_point_at,
};
use super::*;
use crate::decode::luma_plane::{LinearTable, StridedLumaGuard};
use crate::decode::validate::{
    allowed_correction_bits, drop_repeated_and_nested_indexed, is_border_quad, off_frame_usable,
    validate_marker,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// One locked track's prediction for direct corner-relock
/// ([`QuadDetectionDecoder::relock_subpixel_into_with_executor`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RelockCandidate {
    /// Expected dictionary marker ID of this track.
    pub expected_id: u32,
    /// Predicted full-frame sub-pixel corners in marker order.
    pub corners: [PointF; 4],
    /// Maximum allowed corner displacement from `corners`, in pixels.
    pub max_corner_jump: f32,
}

impl QuadDetectionDecoder {
    /// Decoder with the default per-quad adaptive policy,
    /// [`QuadDecodePolicy::default`]: 3x3-mean cells thresholded per quad
    /// with Otsu over the whole grid, then [`MarkerValidationConfig`].
    ///
    /// This default changed: it used to sample one pixel per cell against a
    /// global threshold of 128. Use [`Self::new_with_policy`] with
    /// [`QuadDecodePolicy::POINT_128`] to keep that behaviour.
    pub fn new(dictionary: &'static ArucoDictionary, max_correction_bits: u8) -> Self {
        Self::new_with_policy(dictionary, max_correction_bits, QuadDecodePolicy::default())
    }

    /// Decoder for `dictionary` with one border cell and `policy`.
    pub fn new_with_policy(
        dictionary: &'static ArucoDictionary,
        max_correction_bits: u8,
        policy: QuadDecodePolicy,
    ) -> Self {
        Self::new_with_config(
            dictionary,
            QuadDetectionDecoderConfig {
                max_correction_bits,
                sampler: BitGridSamplerConfig {
                    marker_size: dictionary.marker_size,
                    threshold: policy.threshold,
                    border_bits: 1,
                    sample_mode: policy.sample_mode,
                },
            },
        )
        .with_validation(policy.validation)
        .with_weak_decode_refine(
            policy
                .refine_weak
                .then_some(crate::CornerRefinerConfig::DEFAULT),
        )
        .with_dark_border_required(policy.require_dark_border)
    }

    /// Cells across the marker's black square: the payload and the border
    /// on both sides.
    pub fn marker_cells(&self) -> u8 {
        let config = self.sampler.config();
        config.marker_size + 2 * config.border_bits
    }

    /// See [`QuadDecodePolicy::require_dark_border`].
    pub fn with_dark_border_required(mut self, required: bool) -> Self {
        self.require_dark_border = required;
        self
    }

    pub fn dark_border_required(&self) -> bool {
        self.require_dark_border
    }

    /// Decoder with an explicit sampler configuration and no validation;
    /// add it with [`Self::with_validation`].
    pub fn new_with_config(
        dictionary: &'static ArucoDictionary,
        config: QuadDetectionDecoderConfig,
    ) -> Self {
        debug_assert_eq!(
            config.sampler.marker_size, dictionary.marker_size,
            "sampler marker size must match dictionary marker size"
        );
        Self {
            decoder: QuadDecoder::new(dictionary).max_correction_bits(config.max_correction_bits),
            sampler: BitGridSampler::new(config.sampler),
            validation: None,
            weak_refine: None,
            require_dark_border: false,
            detections: ArucoDetections::default(),
            last_report: DecodeQuadsReport::default(),
            band_workers: Vec::new(),
        }
    }

    /// Checks every decode against its sampled grid (see
    /// [`MarkerValidationConfig`]); `None` turns the check off. With
    /// validation on, decode always runs on the calling thread.
    pub fn with_validation(mut self, validation: Option<MarkerValidationConfig>) -> Self {
        self.validation = validation;
        self
    }

    pub fn validation(&self) -> Option<MarkerValidationConfig> {
        self.validation
    }

    /// Refines the corners of a quad that decodes with more corrections than
    /// validation allows, or misses the dictionary by one bit more than the
    /// decoder corrects, with `config` and decodes it again, keeping the
    /// better decode, when its sampled border is mostly dark (see
    /// [`WEAK_REFINE_MAX_BRIGHT_BORDER_PERCENT`]); `None` turns the retry
    /// off. Needs [`BitGridSampleMode::Mean3x3Otsu`] and a one-byte luma
    /// frame; otherwise it does nothing.
    pub fn with_weak_decode_refine(mut self, config: Option<crate::CornerRefinerConfig>) -> Self {
        self.weak_refine = config;
        self
    }

    pub fn weak_decode_refine(&self) -> Option<crate::CornerRefinerConfig> {
        self.weak_refine
    }

    /// Decodes every quad and keeps the ones that decode (and validate, when
    /// validation is on).
    ///
    /// The quads may start at any corner and come in either winding. Each
    /// detection reports its corners in marker order: corner 0 is the
    /// marker's own top-left corner, then clockwise on screen (`y` down),
    /// whatever the marker's rotation in the image, and its `rotation` is
    /// relative to those corners, so always 0 (`crate::marker_order`
    /// explains the convention). Earlier releases reported the input quad's
    /// corner order with the decoded rotation instead.
    pub fn apply(&mut self, args: DecodeQuadsArgs<'_>) -> EidosResult<&ArucoDetections> {
        self.last_report = decode_quads_into(
            &self.decoder,
            &mut self.sampler,
            self.validation,
            self.weak_refine,
            self.require_dark_border,
            args.frame,
            QuadInputs::Integer(&args.quads.items),
            &mut self.detections,
            None,
            None,
        )?;
        Ok(&self.detections)
    }

    pub fn apply_into(
        &mut self,
        args: DecodeQuadsArgs<'_>,
        detections: &mut ArucoDetections,
    ) -> EidosResult<()> {
        self.last_report = decode_quads_into(
            &self.decoder,
            &mut self.sampler,
            self.validation,
            self.weak_refine,
            self.require_dark_border,
            args.frame,
            QuadInputs::Integer(&args.quads.items),
            detections,
            None,
            None,
        )?;
        Ok(())
    }

    /// Runs [`Self::apply_into`] dispatching disjoint quad ranges through
    /// `exec`, reassembling detections in exact input quad order.
    pub fn apply_into_with_executor(
        &mut self,
        args: DecodeQuadsArgs<'_>,
        detections: &mut ArucoDetections,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        if exec.worker_count() <= 1 || args.quads.items.len() <= 1 {
            return self.apply_into(args, detections);
        }
        self.last_report = decode_quads_into_with_executor(
            &self.decoder,
            self.sampler.config(),
            self.validation,
            self.weak_refine,
            self.require_dark_border,
            args.frame,
            QuadInputs::Integer(&args.quads.items),
            detections,
            None,
            &mut self.band_workers,
            exec,
        )?;
        Ok(())
    }

    /// Decodes quads with sub-pixel corners. `detections.items[k].quad` holds
    /// the rounded corners of the `k`-th decode and `corners.items[k]` its
    /// sub-pixel corners (marked `refined` as they were in the input), both
    /// in marker order like every decoder output (see [`Self::apply`]).
    ///
    /// [`BitGridSampleMode::Mean3x3Otsu`] (the default) and the built-in
    /// validation sample the bit grid at the sub-pixel corners; the other
    /// sample modes read the rounded corners. Always runs on the calling
    /// thread. No heap allocation once both outputs have grown to the input
    /// count.
    pub fn apply_subpixel_into(
        &mut self,
        args: DecodeSubpixelQuadsArgs<'_>,
        detections: &mut ArucoDetections,
        corners: &mut RefinedCorners,
    ) -> EidosResult<()> {
        self.last_report = decode_quads_into(
            &self.decoder,
            &mut self.sampler,
            self.validation,
            self.weak_refine,
            self.require_dark_border,
            args.frame,
            QuadInputs::Subpixel(&args.quads.items),
            detections,
            Some(corners),
            None,
        )?;
        Ok(())
    }

    /// Runs [`Self::apply_subpixel_into`] dispatching disjoint quad ranges
    /// through `exec`, reassembling detections and sub-pixel corners in exact
    /// input quad order.
    pub fn apply_subpixel_into_with_executor(
        &mut self,
        args: DecodeSubpixelQuadsArgs<'_>,
        detections: &mut ArucoDetections,
        corners: &mut RefinedCorners,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        if exec.worker_count() <= 1 || args.quads.items.len() <= 1 {
            return self.apply_subpixel_into(args, detections, corners);
        }
        self.last_report = decode_quads_into_with_executor(
            &self.decoder,
            self.sampler.config(),
            self.validation,
            self.weak_refine,
            self.require_dark_border,
            args.frame,
            QuadInputs::Subpixel(&args.quads.items),
            detections,
            Some(corners),
            &mut self.band_workers,
            exec,
        )?;
        Ok(())
    }

    /// Read-only (`&self`), single-threaded sub-pixel quad decode for
    /// concurrent multi-core pipelines where one worker runs
    /// [`Self::relock_subpixel_inline`] while another worker simultaneously
    /// decodes discovery-slice candidate quads sharing `&QuadDetectionDecoder`
    /// with zero `unsafe` and zero heap allocation once outputs have grown.
    pub fn decode_subpixel_inline(
        &self,
        args: DecodeSubpixelQuadsArgs<'_>,
        detections: &mut ArucoDetections,
        corners: &mut RefinedCorners,
    ) -> EidosResult<DecodeQuadsReport> {
        let mut local_sampler = BitGridSampler::new(self.sampler.config());
        decode_quads_into(
            &self.decoder,
            &mut local_sampler,
            self.validation,
            self.weak_refine,
            self.require_dark_border,
            args.frame,
            QuadInputs::Subpixel(&args.quads.items),
            detections,
            Some(corners),
            None,
        )
    }

    /// Read-only (`&self`), single-threaded direct corner-relock + validated
    /// decode for concurrent multi-core pipelines sharing
    /// `&QuadDetectionDecoder` across workers inside a single `run_bands`
    /// barrier.
    #[allow(clippy::too_many_arguments)]
    pub fn relock_subpixel_inline<'a>(
        &self,
        frame: impl Into<FrameRef<'a>>,
        candidates: &[RelockCandidate],
        refiner_config: crate::CornerRefinerConfig,
        marker_cells: u8,
        validation: MarkerValidationConfig,
        detections: &mut ArucoDetections,
        corners: &mut RefinedCorners,
        matched_indices: &mut Vec<usize>,
    ) -> EidosResult<()> {
        let frame: FrameRef<'a> = frame.into();
        detections.items.clear();
        corners.items.clear();
        matched_indices.clear();
        if candidates.is_empty() {
            return Ok(());
        }
        let plane_guard =
            StridedLumaGuard::from_frame(frame)?.ok_or(EidosError::InvalidFrameDescriptor {
                reason: "direct corner-relock needs a one-byte luma or Bayer8 plane",
            })?;
        let descriptor = frame.descriptor();
        let frame_size = (descriptor.width, descriptor.height);
        let grid_source = GridSource::Plane(plane_guard);
        // The refiner reads the plane in the light of its input transfer;
        // the grid is decoded from the codes.
        let light = refiner_config.input_transfer.table(*frame.format());
        relock_range_into(
            &self.decoder,
            self.sampler.config().border_bits,
            self.require_dark_border,
            &grid_source,
            frame_size,
            candidates,
            0..candidates.len(),
            None,
            refiner_config,
            light,
            marker_cells,
            validation,
            detections,
            corners,
            matched_indices,
        )?;
        drop_repeated_and_nested_indexed(
            &mut detections.items,
            &mut corners.items,
            matched_indices,
        );
        Ok(())
    }

    /// Direct corner-relock + decode + validation fast path for locked tracks.
    ///
    /// For each candidate in `candidates`, refines its predicted corners
    /// directly on `frame` using `refiner_config` (with optional `marker_cells`
    /// clipping correction), checks strict lock/displacement/side-ratio bounds,
    /// decodes the bit grid with dark-border + Hamming checks, validates every
    /// gate of `validation` reusing the presampled grid (no second grid read),
    /// and accepts the detection only when `id == candidate.expected_id` and
    /// every final marker-ordered corner stays within `candidate.max_corner_jump`
    /// of `candidate.corners`.
    ///
    /// Clears and populates `detections`, `corners`, and `matched_indices`
    /// (parallel, in exact input candidate order), dispatching across `exec` in
    /// a single `run_bands` pass.
    #[allow(clippy::too_many_arguments)]
    pub fn relock_subpixel_into_with_executor<'a>(
        &mut self,
        frame: impl Into<FrameRef<'a>>,
        candidates: &[RelockCandidate],
        refiner_config: crate::CornerRefinerConfig,
        marker_cells: u8,
        validation: MarkerValidationConfig,
        detections: &mut ArucoDetections,
        corners: &mut RefinedCorners,
        matched_indices: &mut Vec<usize>,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        let frame: FrameRef<'a> = frame.into();
        detections.items.clear();
        corners.items.clear();
        matched_indices.clear();
        if candidates.is_empty() {
            return Ok(());
        }
        let plane_guard =
            StridedLumaGuard::from_frame(frame)?.ok_or(EidosError::InvalidFrameDescriptor {
                reason: "direct corner-relock needs a one-byte luma or Bayer8 plane",
            })?;
        let descriptor = frame.descriptor();
        let frame_size = (descriptor.width, descriptor.height);
        let grid_source = GridSource::Plane(plane_guard);
        // The refiner reads the plane in the light of its input transfer;
        // the grid is decoded from the codes.
        let light = refiner_config.input_transfer.table(*frame.format());
        let worker_count = exec.worker_count();
        // When `N` is not divisible by `worker_count` (e.g. 1, 3, or 5 tags on
        // 2 cores) and single-pass `FAST` refinement (`polish_radius == 0.0`) is
        // active, split the `4 * N` independent quad sides evenly across cores
        // (e.g. 10 + 10 instead of 12 + 8 for 5 tags) so no core sits idle on
        // the extra tag, then verify the already-refined quads.
        const MAX_SIDE_BALANCED_TAGS: usize = 16;
        let use_side_balance = worker_count > 1
            && refiner_config.polish_radius == 0.0
            && candidates.len() <= MAX_SIDE_BALANCED_TAGS
            && !candidates.len().is_multiple_of(worker_count);

        if worker_count <= 1 || (candidates.len() <= 1 && !use_side_balance) {
            relock_range_into(
                &self.decoder,
                self.sampler.config().border_bits,
                self.require_dark_border,
                &grid_source,
                frame_size,
                candidates,
                0..candidates.len(),
                None,
                refiner_config,
                light,
                marker_cells,
                validation,
                detections,
                corners,
                matched_indices,
            )?;
            drop_repeated_and_nested_indexed(
                &mut detections.items,
                &mut corners.items,
                matched_indices,
            );
            return Ok(());
        }

        self.relock_subpixel_parallel(
            &grid_source,
            frame_size,
            candidates,
            use_side_balance,
            refiner_config,
            light,
            marker_cells,
            validation,
            detections,
            corners,
            matched_indices,
            exec,
        )
    }

    #[allow(clippy::too_many_arguments)]
    #[inline(never)]
    fn relock_subpixel_parallel(
        &mut self,
        grid_source: &GridSource<'_>,
        frame_size: (u32, u32),
        candidates: &[RelockCandidate],
        use_side_balance: bool,
        refiner_config: crate::CornerRefinerConfig,
        light: Option<&LinearTable>,
        marker_cells: u8,
        validation: MarkerValidationConfig,
        detections: &mut ArucoDetections,
        corners: &mut RefinedCorners,
        matched_indices: &mut Vec<usize>,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        const MAX_SIDE_BALANCED_TAGS: usize = 16;
        let needed_workers = exec.worker_count();
        if self.band_workers.len() < needed_workers {
            self.band_workers.resize_with(needed_workers, || {
                eidos_core::sync::Mutex::new(DecodeBandWorker::default())
            });
        }

        let mut pre_refined_buf = [RefinedQuad {
            corners: [PointF::default(); 4],
            refined: false,
        }; MAX_SIDE_BALANCED_TAGS];
        let pre_refined: Option<&[RefinedQuad]> = if use_side_balance {
            let n_tags = candidates.len();
            let total_sides = n_tags * 4;
            for slot in self.band_workers.iter_mut() {
                let worker = match slot.get_mut() {
                    Ok(w) => w,
                    Err(p) => p.into_inner(),
                };
                worker.side_lines.clear();
            }
            let plane = grid_source
                .plane()
                .expect("GridSource::Plane has plane")
                .with_linear(light);
            let workers = &self.band_workers;
            let side_overflow = eidos_core::sync::Mutex::new(Vec::<(
                usize,
                Option<(crate::decode::corner_refine::Line, f32)>,
            )>::new());

            exec.run_bands(total_sides, |band_idx, side_range| {
                let eval_side = |s: usize| -> Option<(crate::decode::corner_refine::Line, f32)> {
                    let cand = &candidates[s >> 2];
                    let pred_side_sq_sum = relock_side_sq_sum(&cand.corners);
                    let max_jump_sq = cand.max_corner_jump * cand.max_corner_jump;
                    if !pred_side_sq_sum.is_finite()
                        || pred_side_sq_sum < 4.0 * 64.0
                        || !max_jump_sq.is_finite()
                    {
                        return None;
                    }
                    crate::decode::corner_refine::refine_wide_side_plane_relock(
                        plane,
                        cand.corners,
                        s & 3,
                        refiner_config,
                    )
                };
                if let Some(slot) = workers.get(band_idx) {
                    let mut worker = match slot.lock() {
                        Ok(g) => g,
                        Err(p) => p.into_inner(),
                    };
                    for s in side_range {
                        worker.side_lines.push((s, eval_side(s)));
                    }
                } else {
                    let mut guard = match side_overflow.lock() {
                        Ok(g) => g,
                        Err(p) => p.into_inner(),
                    };
                    for s in side_range {
                        guard.push((s, eval_side(s)));
                    }
                }
            });

            let mut all_sides = [None; MAX_SIDE_BALANCED_TAGS * 4];
            for slot in self.band_workers.iter_mut() {
                let worker = match slot.get_mut() {
                    Ok(w) => w,
                    Err(p) => p.into_inner(),
                };
                for &(s, line) in &worker.side_lines {
                    if s < total_sides {
                        all_sides[s] = line;
                    }
                }
            }
            for &(s, line) in &match side_overflow.into_inner() {
                Ok(v) => v,
                Err(p) => p.into_inner(),
            } {
                if s < total_sides {
                    all_sides[s] = line;
                }
            }
            for i in 0..n_tags {
                let base = i * 4;
                let sides = [
                    all_sides[base],
                    all_sides[base + 1],
                    all_sides[base + 2],
                    all_sides[base + 3],
                ];
                if let Some(refined) =
                    crate::decode::corner_refine::intersect_wide_sides(candidates[i].corners, sides)
                {
                    pre_refined_buf[i] = RefinedQuad {
                        corners: refined,
                        refined: true,
                    };
                } else {
                    pre_refined_buf[i] = RefinedQuad {
                        corners: candidates[i].corners,
                        refined: false,
                    };
                }
            }
            Some(&pre_refined_buf[..n_tags])
        } else {
            None
        };

        if candidates.len() <= 1 {
            relock_range_into(
                &self.decoder,
                self.sampler.config().border_bits,
                self.require_dark_border,
                grid_source,
                frame_size,
                candidates,
                0..candidates.len(),
                pre_refined,
                refiner_config,
                light,
                marker_cells,
                validation,
                detections,
                corners,
                matched_indices,
            )?;
            drop_repeated_and_nested_indexed(
                &mut detections.items,
                &mut corners.items,
                matched_indices,
            );
            return Ok(());
        }

        for slot in self.band_workers.iter_mut() {
            let worker = match slot.get_mut() {
                Ok(w) => w,
                Err(p) => p.into_inner(),
            };
            worker.active = false;
        }
        let decoder = &self.decoder;
        let border_bits = self.sampler.config().border_bits;
        let require_dark_border = self.require_dark_border;
        let grid_source_ref = grid_source;
        let workers = &self.band_workers;
        let overflow =
            eidos_core::sync::Mutex::new(
                Vec::<(usize, ArucoDetections, RefinedCorners, Vec<usize>)>::new(),
            );
        let first_err = eidos_core::sync::Mutex::new(None::<EidosError>);

        exec.run_bands(candidates.len(), |band_idx, range| {
            if let Some(slot) = workers.get(band_idx) {
                let mut worker = match slot.lock() {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
                let DecodeBandWorker {
                    detections: local_det,
                    corners: local_corners,
                    matched: local_matched,
                    active,
                    ..
                } = &mut *worker;
                match relock_range_into(
                    decoder,
                    border_bits,
                    require_dark_border,
                    grid_source_ref,
                    frame_size,
                    candidates,
                    range,
                    pre_refined,
                    refiner_config,
                    light,
                    marker_cells,
                    validation,
                    local_det,
                    local_corners,
                    local_matched,
                ) {
                    Ok(()) => *active = true,
                    Err(err) => {
                        let mut guard = match first_err.lock() {
                            Ok(g) => g,
                            Err(p) => p.into_inner(),
                        };
                        if guard.is_none() {
                            *guard = Some(err);
                        }
                    }
                }
            } else {
                let mut local_det = ArucoDetections::default();
                let mut local_corners = RefinedCorners::default();
                let mut local_matched = Vec::new();
                match relock_range_into(
                    decoder,
                    border_bits,
                    require_dark_border,
                    grid_source_ref,
                    frame_size,
                    candidates,
                    range,
                    pre_refined,
                    refiner_config,
                    light,
                    marker_cells,
                    validation,
                    &mut local_det,
                    &mut local_corners,
                    &mut local_matched,
                ) {
                    Ok(()) => {
                        let mut guard = match overflow.lock() {
                            Ok(g) => g,
                            Err(p) => p.into_inner(),
                        };
                        guard.push((band_idx, local_det, local_corners, local_matched));
                    }
                    Err(err) => {
                        let mut guard = match first_err.lock() {
                            Ok(g) => g,
                            Err(p) => p.into_inner(),
                        };
                        if guard.is_none() {
                            *guard = Some(err);
                        }
                    }
                }
            }
        });

        if let Some(err) = match first_err.into_inner() {
            Ok(e) => e,
            Err(p) => p.into_inner(),
        } {
            return Err(err);
        }

        let mut extra = match overflow.into_inner() {
            Ok(v) => v,
            Err(p) => p.into_inner(),
        };
        if !extra.is_empty() {
            extra.sort_unstable_by_key(|(idx, ..)| *idx);
        }
        for slot in self.band_workers.iter_mut() {
            let worker = match slot.get_mut() {
                Ok(w) => w,
                Err(p) => p.into_inner(),
            };
            if worker.active {
                detections.items.extend_from_slice(&worker.detections.items);
                corners.items.extend_from_slice(&worker.corners.items);
                matched_indices.extend_from_slice(&worker.matched);
            }
        }
        for (_, det, cor, mat) in &extra {
            detections.items.extend_from_slice(&det.items);
            corners.items.extend_from_slice(&cor.items);
            matched_indices.extend_from_slice(mat);
        }
        drop_repeated_and_nested_indexed(
            &mut detections.items,
            &mut corners.items,
            matched_indices,
        );
        Ok(())
    }

    pub fn last_report(&self) -> DecodeQuadsReport {
        self.last_report
    }
}

/// Candidate quads of one decode call: integer corners, or sub-pixel ones
/// (decoded at their own corners and reported with the rounded ones).
#[derive(Clone, Copy)]
enum QuadInputs<'a> {
    Integer(&'a [ArucoQuad]),
    Subpixel(&'a [RefinedQuad]),
}

impl QuadInputs<'_> {
    fn len(self) -> usize {
        match self {
            Self::Integer(quads) => quads.len(),
            Self::Subpixel(quads) => quads.len(),
        }
    }

    /// The `index`-th quad: its integer corners, its sampling corners and
    /// whether those are refined.
    #[inline(always)]
    fn get(self, index: usize) -> (ArucoQuad, [PointF; 4], bool) {
        match self {
            Self::Integer(quads) => {
                let quad = quads[index];
                (quad, quad_corners_f32(&quad), false)
            }
            Self::Subpixel(quads) => {
                let quad = quads[index];
                (round_corners(quad.corners), quad.corners, quad.refined)
            }
        }
    }

    fn slice(self, range: core::ops::Range<usize>) -> Self {
        match self {
            Self::Integer(quads) => Self::Integer(&quads[range]),
            Self::Subpixel(quads) => Self::Subpixel(&quads[range]),
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn decode_quads_into_with_executor(
    decoder: &QuadDecoder,
    sampler_config: BitGridSamplerConfig,
    validation: Option<MarkerValidationConfig>,
    weak_refine: Option<crate::CornerRefinerConfig>,
    require_dark_border: bool,
    frame: FrameRef<'_>,
    quads: QuadInputs<'_>,
    detections: &mut ArucoDetections,
    mut corners: Option<&mut RefinedCorners>,
    band_workers: &mut Vec<eidos_core::sync::Mutex<DecodeBandWorker>>,
    exec: &impl eidos_core::BandExecutor,
) -> EidosResult<DecodeQuadsReport> {
    let total = quads.len();
    let emit_corners = corners.is_some();
    let needed_workers = exec.worker_count();
    if band_workers.len() < needed_workers {
        band_workers.resize_with(needed_workers, || {
            eidos_core::sync::Mutex::new(DecodeBandWorker::default())
        });
    }
    for slot in band_workers.iter_mut() {
        let worker = match slot.get_mut() {
            Ok(w) => w,
            Err(p) => p.into_inner(),
        };
        worker.active = false;
    }
    let workers = &*band_workers;
    let overflow = eidos_core::sync::Mutex::new(Vec::<(
        usize,
        ArucoDetections,
        RefinedCorners,
        DecodeQuadsReport,
    )>::new());
    let first_err = eidos_core::sync::Mutex::new(None::<EidosError>);

    exec.run_bands(total, |band_idx, range| {
        let mut local_sampler = BitGridSampler::new(sampler_config);
        if let Some(slot) = workers.get(band_idx) {
            let mut worker = match slot.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            let DecodeBandWorker {
                detections: local_det,
                corners: local_corners,
                report: local_rep,
                active,
                ..
            } = &mut *worker;
            match decode_quads_into(
                decoder,
                &mut local_sampler,
                validation,
                weak_refine,
                require_dark_border,
                frame,
                quads.slice(range),
                local_det,
                emit_corners.then_some(local_corners),
                None,
            ) {
                Ok(report) => {
                    *local_rep = report;
                    *active = true;
                }
                Err(err) => {
                    let mut guard = match first_err.lock() {
                        Ok(g) => g,
                        Err(p) => p.into_inner(),
                    };
                    if guard.is_none() {
                        *guard = Some(err);
                    }
                }
            }
        } else {
            let mut local_det = ArucoDetections::default();
            let mut local_corners = RefinedCorners::default();
            match decode_quads_into(
                decoder,
                &mut local_sampler,
                validation,
                weak_refine,
                require_dark_border,
                frame,
                quads.slice(range),
                &mut local_det,
                emit_corners.then_some(&mut local_corners),
                None,
            ) {
                Ok(report) => {
                    let mut guard = match overflow.lock() {
                        Ok(g) => g,
                        Err(p) => p.into_inner(),
                    };
                    guard.push((band_idx, local_det, local_corners, report));
                }
                Err(err) => {
                    let mut guard = match first_err.lock() {
                        Ok(g) => g,
                        Err(p) => p.into_inner(),
                    };
                    if guard.is_none() {
                        *guard = Some(err);
                    }
                }
            }
        }
    });

    if let Some(err) = match first_err.into_inner() {
        Ok(e) => e,
        Err(p) => p.into_inner(),
    } {
        return Err(err);
    }

    let mut extra = match overflow.into_inner() {
        Ok(v) => v,
        Err(p) => p.into_inner(),
    };
    if !extra.is_empty() {
        extra.sort_unstable_by_key(|(idx, ..)| *idx);
    }

    detections.items.clear();
    if let Some(out_corners) = corners.as_deref_mut() {
        out_corners.items.clear();
    }
    let mut merged = DecodeQuadsReport {
        input_count: total,
        packed_marker_scratch_bytes: core::mem::size_of::<[u8; 7]>(),
        ..DecodeQuadsReport::default()
    };
    let mut merge_part = |det: &ArucoDetections, cor: &RefinedCorners, rep: DecodeQuadsReport| {
        detections.items.extend_from_slice(&det.items);
        if let Some(out_corners) = corners.as_deref_mut() {
            out_corners.items.extend_from_slice(&cor.items);
        }
        merged.decoded_count += rep.decoded_count;
        merged.rejected_count += rep.rejected_count;
        merged.sampler_out_of_bounds_count += rep.sampler_out_of_bounds_count;
        merged.correction_reject_count += rep.correction_reject_count;
        merged.empty_dictionary_reject_count += rep.empty_dictionary_reject_count;
        merged.wrong_size_reject_count += rep.wrong_size_reject_count;
        merged.validation_reject_count += rep.validation_reject_count;
        merged.weak_refine_count += rep.weak_refine_count;
        merged.weak_refine_improved_count += rep.weak_refine_improved_count;
        merged.border_reject_count += rep.border_reject_count;
    };
    for slot in band_workers.iter_mut() {
        let worker = match slot.get_mut() {
            Ok(w) => w,
            Err(p) => p.into_inner(),
        };
        if worker.active {
            merge_part(&worker.detections, &worker.corners, worker.report);
        }
    }
    for (_, det, cor, rep) in &extra {
        merge_part(det, cor, *rep);
    }
    merged.output_capacity = detections.items.capacity();
    merged.output_capacity_bytes =
        detections.items.capacity() * core::mem::size_of::<ArucoDetection2d>();
    Ok(merged)
}

/// `corners` rounded to the nearest pixel centre.
pub(crate) fn round_corners(corners: [PointF; 4]) -> ArucoQuad {
    ArucoQuad {
        corners: corners.map(|point| crate::PointI {
            x: point.x.round() as i32,
            y: point.y.round() as i32,
        }),
    }
}

/// Largest share of a failed quad's border cells, in percent, that may read
/// bright at the grid's Otsu level for [`QuadDetectionDecoder::with_weak_decode_refine`]
/// to retry it: background blobs rarely have a dark ring, markers whose
/// corners are off by a pixel or two still do.
pub const WEAK_REFINE_MAX_BRIGHT_BORDER_PERCENT: u32 = 50;

/// A failed quad of a dictionary that corrects fewer than two bits is
/// retried when its nearest code is within this many bits beyond the
/// allowed corrections. The retry still decodes within those corrections,
/// so it accepts nothing a first read of the refined corners would not.
const LOW_CORRECTION_RETRY_SLACK: u32 = 3;

/// A grid the bilinear read rejects is read again with perspective cells
/// ([`CellPlacement::Perspective`]) only when it was a near miss: it decoded
/// and the validator turned it away, or its nearest code is within this many
/// bits beyond the allowed corrections. Background blobs miss by far more,
/// so they skip the second read.
const PERSPECTIVE_RETRY_SLACK_BITS: u8 = 3;

/// Exact `(v.round() as i32).clamp(0, max)` for finite `v` and `max >= 0`,
/// avoiding `libm::roundf` on soft-float targets.
#[inline(always)]
fn round_clamped_nonneg(v: f32, max: i32) -> i32 {
    if v <= 0.0 {
        return 0;
    }
    let max_f = max as f32;
    if v >= max_f {
        return max;
    }
    let floor = v as i32;
    floor + i32::from(v - floor as f32 >= 0.5)
}

#[allow(clippy::too_many_arguments)]
#[inline(never)]
fn relock_range_into(
    decoder: &QuadDecoder,
    border_bits: u8,
    require_dark_border: bool,
    grid_source: &GridSource<'_>,
    frame_size: (u32, u32),
    candidates: &[RelockCandidate],
    range: core::ops::Range<usize>,
    pre_refined: Option<&[RefinedQuad]>,
    refiner_config: crate::CornerRefinerConfig,
    light: Option<&LinearTable>,
    marker_cells: u8,
    validation: MarkerValidationConfig,
    detections: &mut ArucoDetections,
    corners: &mut RefinedCorners,
    matched_indices: &mut Vec<usize>,
) -> EidosResult<()> {
    detections.items.clear();
    corners.items.clear();
    matched_indices.clear();
    if range.is_empty() {
        return Ok(());
    }

    let width_i32 = frame_size.0 as i32;
    let height_i32 = frame_size.1 as i32;
    let frame_w = frame_size.0 as f32;
    let frame_h = frame_size.1 as f32;
    let border_touch_margin = f32::from(validation.min_distance_to_border.max(2)) + 1.0;
    let marker_size = usize::from(decoder.dictionary.marker_size);
    let border_usize = usize::from(border_bits);
    let sample_size = marker_size + border_usize * 2;
    let allowed = crate::decode::validate::allowed_correction_bits(decoder.dictionary, validation);
    let plane = grid_source.plane().expect("GridSource::Plane has plane");
    let mut grid = [0u8; MAX_GRID_CELLS];

    for (local_idx, cand) in candidates[range.clone()].iter().enumerate() {
        // Gate 0: reject degenerate predicted quad without calling `sqrtf`.
        let pred_side_sq_sum = relock_side_sq_sum(&cand.corners);
        let max_jump_sq = cand.max_corner_jump * cand.max_corner_jump;
        if !pred_side_sq_sum.is_finite()
            || pred_side_sq_sum < 4.0 * 64.0
            || !max_jump_sq.is_finite()
        {
            continue;
        }
        // Gate 1: sub-pixel edge refinement on the single-lock luma/Bayer8 plane
        // (reuses side-balanced pre-refined corners when provided). When a track
        // touches the frame edge (no quiet zone on the clipped side), allow an
        // unrefined zero-bit-error live-pixel verification at `cand.corners`
        // before falling back to ROI search.
        let refined = if let Some(pre) = pre_refined {
            pre[range.start + local_idx]
        } else {
            crate::decode::corner_refine::refine_one_plane_relock(
                plane.with_linear(light),
                RefinedQuad {
                    corners: cand.corners,
                    refined: false,
                },
                refiner_config,
                marker_cells,
            )
        };
        let was_refined = refined.refined;
        let active_corners = if was_refined {
            refined.corners
        } else {
            let touches_border = cand.corners.iter().any(|p| {
                p.x <= border_touch_margin
                    || p.y <= border_touch_margin
                    || p.x >= frame_w - 1.0 - border_touch_margin
                    || p.y >= frame_h - 1.0 - border_touch_margin
            });
            if !touches_border {
                continue;
            }
            cand.corners
        };
        let max_hamming = if was_refined { allowed } else { 0 };
        // Gate 2: displacement, per-side scale consistency (0.75^2..1.30^2 per
        // individual side, blocking asymmetric trapezoid warps), and strict
        // convexity — all zero `sqrtf`.
        if was_refined && !corners_within_jump(&active_corners, &cand.corners, max_jump_sq) {
            continue;
        }
        let mut side_and_convex_ok = true;
        let mut winding_sign = 0.0f32;
        for k in 0..4 {
            let a_p = cand.corners[k];
            let b_p = cand.corners[(k + 1) & 3];
            let pred_s2 = (b_p.x - a_p.x) * (b_p.x - a_p.x) + (b_p.y - a_p.y) * (b_p.y - a_p.y);

            let a_r = active_corners[k];
            let b_r = active_corners[(k + 1) & 3];
            let rx = b_r.x - a_r.x;
            let ry = b_r.y - a_r.y;
            let ref_s2 = rx * rx + ry * ry;
            if !ref_s2.is_finite()
                || ref_s2 < 64.0
                || ref_s2 < pred_s2 * 0.5625
                || ref_s2 > pred_s2 * 1.69
            {
                side_and_convex_ok = false;
                break;
            }
            let c_r = active_corners[(k + 2) & 3];
            let cross = rx * (c_r.y - b_r.y) - ry * (c_r.x - b_r.x);
            if !cross.is_finite() || cross == 0.0 {
                side_and_convex_ok = false;
                break;
            }
            if winding_sign == 0.0 {
                winding_sign = cross;
            } else if (cross > 0.0) != (winding_sign > 0.0) {
                side_and_convex_ok = false;
                break;
            }
        }
        if !side_and_convex_ok {
            continue;
        }

        let mut sample_corners = active_corners;
        if sample_corners
            .iter()
            .any(|p| !p.x.is_finite() || !p.y.is_finite())
        {
            continue;
        }
        if crate::corner_order::is_counter_clockwise(sample_corners) {
            sample_corners = crate::corner_order::reverse_winding(sample_corners);
        }
        // Clamp integer display corners to `[0, width-1] x [0, height-1]` so
        // sub-pixel edges refined to e.g. `1279.52` on a 1280-wide frame do not
        // round to `1280` and spuriously fail Pass 1 relock. Genuine off-frame
        // corners are validated via `off_frame_cells` + `off_frame_usable`.
        let quad_value = ArucoQuad {
            corners: sample_corners.map(|p| crate::PointI {
                x: round_clamped_nonneg(p.x, width_i32 - 1),
                y: round_clamped_nonneg(p.y, height_i32 - 1),
            }),
        };
        let corner_off_frame = sample_corners
            .iter()
            .any(|p| p.x < 0.0 || p.y < 0.0 || p.x >= frame_w || p.y >= frame_h);

        // Gates 3 & 4: try bandwidth-reduced 1-tap center-pixel decode first
        // (1 cache line per cell instead of 3×3 neighborhood = up to 9× fewer
        // external-RAM reads on locked tracks), falling back immediately to
        // full 3×3-mean Otsu (and tiny-cell point / perspective retry) on any
        // decode or validation miss so recall is strictly preserved.
        let mut near_miss = true;
        for placement in [CellPlacement::Bilinear, CellPlacement::Perspective] {
            if placement == CellPlacement::Perspective {
                let perspective_differs = match projective_weights(sample_corners) {
                    None => false,
                    Some([w1, w2, w3]) => {
                        (w1 - 1.0).abs().max((w2 - 1.0).abs()).max((w3 - 1.0).abs()) >= 1.0e-3
                            || cell_pitch_lt(
                                sample_corners,
                                sample_size,
                                PERSPECTIVE_POINT_MAX_CELL_PX,
                            )
                    }
                };
                if !near_miss || !perspective_differs {
                    break;
                }
            }
            if corner_off_frame {
                match relock_verify_off_frame_candidate(
                    decoder,
                    border_bits,
                    border_usize,
                    grid_source,
                    frame_size,
                    cand,
                    sample_corners,
                    quad_value,
                    sample_size,
                    placement,
                    max_hamming,
                    max_jump_sq,
                    validation,
                    &mut grid,
                )? {
                    OffFrameOutcome::Matched(decoded, ordered_corners) => {
                        detections
                            .items
                            .push(crate::corner_order::marker_detection(decoded, quad_value));
                        corners.items.push(RefinedQuad {
                            corners: ordered_corners,
                            refined: was_refined,
                        });
                        matched_indices.push(range.start + local_idx);
                        break;
                    }
                    OffFrameOutcome::RetryNextPlacement => continue,
                    OffFrameOutcome::AbortCandidate => break,
                }
            }
            if placement == CellPlacement::Bilinear {
                let fast_count = sample_full_grid_nearest_at(
                    plane,
                    sample_corners,
                    sample_size,
                    placement,
                    &mut grid,
                )?;
                let mut fast_near = false;
                if let Some(decoded) = relock_verify_grid(
                    decoder,
                    &grid[..fast_count],
                    sample_size,
                    border_usize,
                    marker_size,
                    require_dark_border,
                    validation,
                    cand.expected_id,
                    max_hamming,
                    &mut fast_near,
                ) {
                    let candidate = ArucoDetection2d {
                        id: decoded.id,
                        rotation: decoded.rotation,
                        hamming_distance: decoded.hamming_distance,
                        quad: quad_value,
                    };
                    let verdict = validate_marker(
                        decoder.dictionary,
                        validation,
                        border_bits,
                        grid_source,
                        frame_size,
                        &candidate,
                        sample_corners,
                        placement,
                        &mut grid,
                        fast_count,
                    )?;
                    if verdict.is_ok() {
                        let ordered_corners =
                            crate::corner_order::marker_order(sample_corners, decoded.rotation);
                        if corners_within_jump(&ordered_corners, &cand.corners, max_jump_sq) {
                            detections
                                .items
                                .push(crate::corner_order::marker_detection(decoded, quad_value));
                            corners.items.push(RefinedQuad {
                                corners: ordered_corners,
                                refined: was_refined,
                            });
                            matched_indices.push(range.start + local_idx);
                            break;
                        }
                    }
                }
            }
            let count = sample_full_grid_mean3x3_at(
                grid_source,
                sample_corners,
                sample_size,
                placement,
                &mut grid,
            )?;
            let mut decoded = relock_verify_grid(
                decoder,
                &grid[..count],
                sample_size,
                border_usize,
                marker_size,
                require_dark_border,
                validation,
                cand.expected_id,
                max_hamming,
                &mut near_miss,
            );
            let mut grid_count = count;
            if decoded.is_none()
                && cell_pitch_lt(sample_corners, sample_size, POINT_SAMPLE_MAX_CELL_PX)
            {
                let pt_count = sample_full_grid_point_at(
                    plane,
                    sample_corners,
                    sample_size,
                    placement,
                    &mut grid,
                )?;
                let mut pt_near = false;
                if let Some(d) = relock_verify_grid(
                    decoder,
                    &grid[..pt_count],
                    sample_size,
                    border_usize,
                    marker_size,
                    require_dark_border,
                    validation,
                    cand.expected_id,
                    max_hamming,
                    &mut pt_near,
                ) {
                    decoded = Some(d);
                    grid_count = pt_count;
                } else {
                    near_miss |= pt_near;
                }
            }
            let Some(decoded) = decoded else {
                continue;
            };
            let candidate = ArucoDetection2d {
                id: decoded.id,
                rotation: decoded.rotation,
                hamming_distance: decoded.hamming_distance,
                quad: quad_value,
            };
            let verdict = validate_marker(
                decoder.dictionary,
                validation,
                border_bits,
                grid_source,
                frame_size,
                &candidate,
                sample_corners,
                placement,
                &mut grid,
                grid_count,
            )?;
            if verdict.is_err() {
                continue;
            }
            // Gate 5: marker-ordered corners must stay within `max_corner_jump`.
            let ordered_corners =
                crate::corner_order::marker_order(sample_corners, decoded.rotation);
            if !corners_within_jump(&ordered_corners, &cand.corners, max_jump_sq) {
                continue;
            }
            detections
                .items
                .push(crate::corner_order::marker_detection(decoded, quad_value));
            corners.items.push(RefinedQuad {
                corners: ordered_corners,
                refined: was_refined,
            });
            matched_indices.push(range.start + local_idx);
            break;
        }
    }
    Ok(())
}

enum OffFrameOutcome {
    Matched(DecodedMarker, [PointF; 4]),
    RetryNextPlacement,
    AbortCandidate,
}

#[allow(clippy::too_many_arguments)]
#[cold]
#[inline(never)]
fn relock_verify_off_frame_candidate(
    decoder: &QuadDecoder,
    border_bits: u8,
    border_usize: usize,
    grid_source: &GridSource<'_>,
    frame_size: (u32, u32),
    cand: &RelockCandidate,
    sample_corners: [PointF; 4],
    quad_value: ArucoQuad,
    sample_size: usize,
    placement: CellPlacement,
    max_hamming: u8,
    max_jump_sq: f32,
    validation: MarkerValidationConfig,
    grid: &mut [u8; MAX_GRID_CELLS],
) -> EidosResult<OffFrameOutcome> {
    let mut unknown = [false; MAX_GRID_CELLS];
    let off = off_frame_cells(
        sample_corners,
        sample_size,
        placement,
        frame_size,
        &mut unknown,
    );
    if !off_frame_usable(off, sample_size * sample_size) {
        return Ok(OffFrameOutcome::AbortCandidate);
    }
    let count =
        sample_full_grid_mean3x3_at(grid_source, sample_corners, sample_size, placement, grid)?;
    let Ok(decoded) = decode_masked_border(
        decoder,
        decoder.dictionary.marker_size,
        &grid[..count],
        &unknown[..count],
        sample_size,
        border_usize,
        max_hamming,
        validation,
    ) else {
        return Ok(OffFrameOutcome::RetryNextPlacement);
    };
    if decoded.id != cand.expected_id || decoded.hamming_distance > max_hamming {
        return Ok(OffFrameOutcome::RetryNextPlacement);
    }
    let candidate = ArucoDetection2d {
        id: decoded.id,
        rotation: decoded.rotation,
        hamming_distance: decoded.hamming_distance,
        quad: quad_value,
    };
    let verdict = validate_marker(
        decoder.dictionary,
        validation,
        border_bits,
        grid_source,
        frame_size,
        &candidate,
        sample_corners,
        placement,
        grid,
        count,
    )?;
    if verdict.is_err() {
        return Ok(OffFrameOutcome::RetryNextPlacement);
    }
    let ordered_corners = crate::corner_order::marker_order(sample_corners, decoded.rotation);
    if !corners_within_jump(&ordered_corners, &cand.corners, max_jump_sq) {
        return Ok(OffFrameOutcome::RetryNextPlacement);
    }
    Ok(OffFrameOutcome::Matched(decoded, ordered_corners))
}

#[allow(clippy::too_many_arguments)]
#[inline]
fn relock_verify_grid(
    decoder: &QuadDecoder,
    grid: &[u8],
    sample_size: usize,
    border_bits: usize,
    marker_size: usize,
    require_dark_border: bool,
    validation: MarkerValidationConfig,
    expected_id: u32,
    allowed: u8,
    near_miss: &mut bool,
) -> Option<DecodedMarker> {
    let (mut min_v, mut max_v) = (u8::MAX, 0u8);
    for &v in grid {
        min_v = min_v.min(v);
        max_v = max_v.max(v);
    }
    if max_v.saturating_sub(min_v) < validation.min_contrast {
        *near_miss = false;
        return None;
    }
    let dark_level = otsu_dark_level(grid)?;
    if require_dark_border
        && border_exceeds_bright_percent(
            grid,
            sample_size,
            border_bits,
            dark_level,
            u32::from(validation.max_border_error_percent),
        )
    {
        *near_miss = false;
        return None;
    }
    let key = payload_key_above(
        grid,
        sample_size,
        border_bits,
        marker_size,
        i16::from(dark_level),
    );
    match decoder.verify_expected_id(key, expected_id, allowed) {
        Ok(decoded) => Some(decoded),
        Err(best_dist) => {
            *near_miss = best_dist <= allowed.saturating_add(PERSPECTIVE_RETRY_SLACK_BITS);
            None
        }
    }
}

#[inline]
fn relock_side_sq_sum(corners: &[PointF; 4]) -> f32 {
    let mut sum = 0.0f32;
    for k in 0..4 {
        let a = corners[k];
        let b = corners[(k + 1) & 3];
        let dx = b.x - a.x;
        let dy = b.y - a.y;
        sum += dx * dx + dy * dy;
    }
    sum
}

#[inline]
fn corners_within_jump(actual: &[PointF; 4], predicted: &[PointF; 4], max_jump_sq: f32) -> bool {
    for k in 0..4 {
        let dx = actual[k].x - predicted[k].x;
        let dy = actual[k].y - predicted[k].y;
        let d2 = dx * dx + dy * dy;
        if !d2.is_finite() || d2 > max_jump_sq {
            return false;
        }
    }
    true
}

#[allow(clippy::too_many_arguments)]
fn decode_quads_into(
    decoder: &QuadDecoder,
    sampler: &mut BitGridSampler,
    validation: Option<MarkerValidationConfig>,
    weak_refine: Option<crate::CornerRefinerConfig>,
    require_dark_border: bool,
    frame: FrameRef<'_>,
    quads: QuadInputs<'_>,
    detections: &mut ArucoDetections,
    mut corners_out: Option<&mut RefinedCorners>,
    mut emitted_indices: Option<&mut Vec<usize>>,
) -> EidosResult<DecodeQuadsReport> {
    detections.items.clear();
    let reserve = quads.len().min(64);
    if detections.items.capacity() < reserve {
        detections.items.reserve(reserve);
    }
    if let Some(out) = corners_out.as_mut() {
        out.items.clear();
        if out.items.capacity() < reserve {
            out.items.reserve(reserve);
        }
    }
    if let Some(indices) = emitted_indices.as_mut() {
        indices.clear();
        if indices.capacity() < reserve {
            indices.reserve(reserve);
        }
    }
    let mut report = DecodeQuadsReport {
        input_count: quads.len(),
        ..DecodeQuadsReport::default()
    };
    let descriptor = frame.descriptor();
    let width = descriptor.width as i32;
    let height = descriptor.height as i32;
    let adaptive_sample_mode = matches!(
        sampler.config.sample_mode,
        BitGridSampleMode::Mean3x3BestHamming
            | BitGridSampleMode::Mean3x3BestHammingPerspective
            | BitGridSampleMode::Mean3x3BorderSweep3
            | BitGridSampleMode::Mean3x3MinMax
            | BitGridSampleMode::Mean3x3ThresholdSweep5
            | BitGridSampleMode::Mean3x3ThresholdSweep7
    );
    let grid_sample_mode = sampler.config.sample_mode == BitGridSampleMode::Mean3x3Otsu;
    let adaptive_rows = if adaptive_sample_mode {
        Some(luma_source_ref(frame, LumaPolicy::PreferNative)?.rows()?)
    } else {
        None
    };
    let grid_source = if grid_sample_mode || validation.is_some() {
        Some(GridSource::from_frame(frame)?)
    } else {
        None
    };
    let marker_size = sampler.config.marker_size as usize;
    let border_bits = sampler.config.border_bits as usize;
    let sample_size = marker_size + border_bits * 2;
    #[cfg(feature = "rayon")]
    let parallel_min_quads = 512usize;
    #[cfg(feature = "rayon")]
    {
        if adaptive_sample_mode
            && validation.is_none()
            && parallel_adaptive_contiguous_supported(sampler.config.sample_mode)
            && let QuadInputs::Integer(integer_quads) = quads
            && integer_quads.len() >= parallel_min_quads
            && let Some(rows) = adaptive_rows.as_ref()
            && let Some(data) = rows.contiguous_data()
        {
            let data_width = rows.width();
            let data_height = rows.len();
            if data_width > 0
                && data_height > 0
                && data.len() >= data_width.saturating_mul(data_height)
            {
                return decode_quads_into_parallel_adaptive_contiguous(
                    decoder,
                    sampler.config,
                    integer_quads,
                    detections,
                    report,
                    width,
                    height,
                    data,
                    data_width,
                    data_height,
                );
            }
        }
    }
    // A decode with more corrections than validation allows is retried too.
    let retry_above = crate::decode::validate::allowed_correction_bits(
        decoder.dictionary,
        validation.unwrap_or_default(),
    );
    let mut grid = [0u8; MAX_GRID_CELLS];
    let mut clock = crate::stage_record::StageClock::start();
    let mut phases = crate::DecodeSubstageNs::default();
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let prefetched = grid_source.as_ref().filter(|_| grid_sample_mode);
    for index in 0..quads.len() {
        // Start the next quad's loads while decoding this one. Walking the
        // current grid just before reading it doubles its address calculations
        // without any intervening work to hide cache latency.
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        if index + 1 < quads.len()
            && let Some(plane) = prefetched.and_then(GridSource::plane)
        {
            let (_, corners, _) = quads.get(index + 1);
            plane.prefetch_grid(corners, sample_size);
        }
        // A grid quad the bilinear grid turns away, at decode or validation, is
        // read again with its cells placed by the view's perspective when it
        // was a near miss (`PERSPECTIVE_RETRY_SLACK_BITS`): on a steep view the
        // bilinear cells sit half a cell or more off. The report counts the
        // last reading.
        let report_before = report;
        let mut near_miss = true;
        // The weak-decode refinement of this quad's corners: both readings
        // refine the same input corners (a reading that improves on them
        // decodes and ends the quad), so the second reuses the first's.
        let mut weak_refined: Option<Option<[PointF; 4]>> = None;
        for placement in [CellPlacement::Bilinear, CellPlacement::Perspective] {
            let (mut quad_value, mut sample_corners, mut refined) = quads.get(index);
            // Sample along clockwise corners (a counter-clockwise reading is the
            // marker's mirror image); the rotation is applied at the end.
            if crate::corner_order::is_counter_clockwise(sample_corners) {
                quad_value.corners = crate::corner_order::reverse_winding(quad_value.corners);
                sample_corners = crate::corner_order::reverse_winding(sample_corners);
            }
            if placement == CellPlacement::Perspective {
                // Only grids read by cells, and only quads with a meaningful
                // perspective shift (a degenerate, non-convex, or near-planar
                // parallelogram quad reads the same cells again unless it is
                // small enough to switch to point sampling).
                let perspective_differs = match projective_weights(sample_corners) {
                    None => false,
                    Some([w1, w2, w3]) => {
                        (w1 - 1.0).abs().max((w2 - 1.0).abs()).max((w3 - 1.0).abs()) >= 1.0e-3
                            || cell_pitch_lt(
                                sample_corners,
                                sample_size,
                                PERSPECTIVE_POINT_MAX_CELL_PX,
                            )
                    }
                };
                if !grid_sample_mode || grid_source.is_none() || !near_miss || !perspective_differs
                {
                    break;
                }
                report = report_before;
            }
            if quad_value
                .corners
                .iter()
                .any(|point| point.x < 0 || point.y < 0 || point.x >= width || point.y >= height)
            {
                report.sampler_out_of_bounds_count =
                    report.sampler_out_of_bounds_count.saturating_add(1);
            }
            let mut grid_count = 0usize;
            // A quad the margin gate turns away is a border candidate: its cells
            // off the frame are unknown, not errors (see `decode_masked_border`).
            let frame_size = (descriptor.width, descriptor.height);
            let border_candidate = grid_sample_mode
                && grid_source.is_some()
                && is_border_quad(&quad_value, frame_size, validation.unwrap_or_default());
            let sampled = if let (true, Some(source)) = (border_candidate, grid_source.as_ref()) {
                decode_border_candidate_quad(
                    decoder,
                    sampler,
                    source,
                    frame_size,
                    quad_value,
                    sample_corners,
                    sample_size,
                    border_bits,
                    placement,
                    validation,
                    retry_above,
                    &mut grid,
                    &mut grid_count,
                    &mut near_miss,
                    &mut clock,
                    &mut phases,
                )?
            } else if let (true, Some(source)) = (grid_sample_mode, grid_source.as_ref()) {
                // Bandwidth-reduced 1-tap center-pixel pre-screen & fast decode on
                // non-Bayer direct planes (`cell_pitch >= 4.0 px`):
                // - Flat patches (`contrast < 6`) and clearly bright-bordered
                //   background clutter (`> 70%` bright border cells) reject
                //   immediately with 9x fewer external-RAM reads and zero
                //   `weak_refine` / `Perspective` retry.
                // - Clean markers decoding within `retry_above` accept on 1-tap
                //   directly without a second 3x3 pass.
                // - Any borderline or noisy candidate falls straight through to
                //   exact 3x3-mean Otsu + `weak_refine` + `Perspective` retry so
                //   recall is strictly preserved.
                let mut fast_result: Option<Result<crate::DecodedMarker, DecodeReject>> = None;
                if placement == CellPlacement::Bilinear
                    && let Some(plane) = source.plane()
                    && plane.format() != eidos_frame::DirectLumaFormat::Bayer8
                    && cell_pitch_ge(sample_corners, sample_size, 2.0)
                {
                    let allow_fast_accept = cell_pitch_ge(sample_corners, sample_size, 4.0);
                    let fast_count = sample_full_grid_nearest_at(
                        plane,
                        sample_corners,
                        sample_size,
                        placement,
                        &mut grid,
                    )?
                    .min(MAX_GRID_CELLS);
                    clock.lap(&mut phases.sample);
                    let (bmin, bmax, pay_min, pay_max) =
                        grid_border_payload_extrema(&grid[..fast_count], sample_size, border_bits);
                    let fmin = bmin.min(pay_min);
                    let fmax = bmax.max(pay_max);
                    let fcontrast = fmax.saturating_sub(fmin);
                    let flat_floor = validation.map_or(6u8, |cfg| (cfg.min_contrast / 2).max(6));
                    let pay_floor = if allow_fast_accept {
                        flat_floor
                    } else {
                        flat_floor.min(4)
                    };
                    let has_border = border_bits > 0 && border_bits * 2 < sample_size;
                    if fcontrast < flat_floor {
                        grid_count = fast_count;
                        near_miss = false;
                        fast_result = Some(Err(DecodeReject::BorderNotDark));
                    } else if require_dark_border && has_border && bmin > pay_max {
                        // Every border cell is strictly brighter than every payload cell:
                        // bright-bordered dark clutter cannot satisfy a dark border.
                        grid_count = fast_count;
                        near_miss = false;
                        fast_result = Some(Err(DecodeReject::BorderNotDark));
                    } else if has_border && pay_max.saturating_sub(pay_min) < pay_floor {
                        // Hollow dark-bordered frame / window / monitor bezel with a
                        // uniform interior cannot match any fiducial code (skip Otsu).
                        grid_count = fast_count;
                        near_miss = false;
                        fast_result = Some(Err(DecodeReject::TooManyCorrections {
                            best_distance: u8::MAX,
                            max: decoder.max_correction_bits,
                        }));
                    } else if let Some(dark_level) = otsu_dark_level(&grid[..fast_count]) {
                        let (total_border, bright_border) = if require_dark_border && has_border {
                            border_bright_count(
                                &grid[..fast_count],
                                sample_size,
                                border_bits,
                                dark_level,
                            )
                        } else {
                            (0, 0)
                        };
                        let reject_pct = if allow_fast_accept { 70 } else { 75 };
                        if require_dark_border
                            && total_border > 0
                            && bright_border * 100 > total_border * reject_pct
                        {
                            grid_count = fast_count;
                            near_miss = false;
                            fast_result = Some(Err(DecodeReject::BorderNotDark));
                        } else if allow_fast_accept
                            && !(require_dark_border
                                && total_border > 0
                                && bright_border * 100 > total_border * MAX_BRIGHT_BORDER_PERCENT)
                        {
                            clock.lap(&mut phases.otsu);
                            let key = payload_key_above(
                                &grid[..fast_count],
                                sample_size,
                                border_bits,
                                marker_size,
                                i16::from(dark_level),
                            );
                            let decoded = decoder.decode_packed_key(key);
                            clock.lap(&mut phases.bit_match);
                            if let Ok(decoded) = decoded
                                && decoded.hamming_distance <= retry_above
                            {
                                let valid_ok = match validation {
                                    None => true,
                                    Some(cfg) => {
                                        let cand = ArucoDetection2d {
                                            id: decoded.id,
                                            rotation: decoded.rotation,
                                            hamming_distance: decoded.hamming_distance,
                                            quad: quad_value,
                                        };
                                        validate_marker(
                                            decoder.dictionary,
                                            cfg,
                                            sampler.config.border_bits,
                                            source,
                                            frame_size,
                                            &cand,
                                            sample_corners,
                                            placement,
                                            &mut grid,
                                            fast_count,
                                        )?
                                        .is_ok()
                                    }
                                };
                                if valid_ok {
                                    grid_count = fast_count;
                                    fast_result = Some(Ok(decoded));
                                }
                            }
                        }
                    } else if require_dark_border {
                        grid_count = fast_count;
                        near_miss = false;
                        fast_result = Some(Err(DecodeReject::BorderNotDark));
                    }
                }
                if let Some(res) = fast_result {
                    res
                } else {
                    // A grid whose cells are narrower than a 3x3 box (< 2.25 px on
                    // bilinear, or < PERSPECTIVE_POINT_MAX_CELL_PX on perspective)
                    // reads their exact centres: a 3x3 window bleeds across
                    // neighbouring bits on tiny 12-16 px tags.
                    let point_cell_limit = if placement == CellPlacement::Perspective {
                        PERSPECTIVE_POINT_MAX_CELL_PX
                    } else {
                        2.25
                    };
                    grid_count = match source.plane() {
                        Some(plane)
                            if cell_pitch_lt(sample_corners, sample_size, point_cell_limit) =>
                        {
                            sample_full_grid_point_at(
                                plane,
                                sample_corners,
                                sample_size,
                                placement,
                                &mut grid,
                            )?
                        }
                        _ => sample_full_grid_mean3x3_at(
                            source,
                            sample_corners,
                            sample_size,
                            placement,
                            &mut grid,
                        )?,
                    }
                    .min(MAX_GRID_CELLS);
                    clock.lap(&mut phases.sample);
                    // The grid's min/max span and Otsu level, read once: uniform
                    // interior cell blobs (`grid_contrast == 0`) skip the 256-bin
                    // Otsu sweep entirely, and flat patches (`grid_contrast < 8`)
                    // skip expensive low-correction nearest-code scans and retries.
                    let mut grid_min = u8::MAX;
                    let mut grid_max = 0u8;
                    for &v in &grid[..grid_count] {
                        grid_min = grid_min.min(v);
                        grid_max = grid_max.max(v);
                    }
                    let grid_contrast = grid_max.saturating_sub(grid_min);
                    let skip_otsu = grid_contrast == 0
                        || validation.is_some_and(|cfg| grid_contrast < cfg.min_contrast);
                    let otsu = if skip_otsu {
                        None
                    } else {
                        otsu_dark_level(&grid[..grid_count])
                    };
                    let first = otsu_level_decode_timed(
                        decoder,
                        &grid[..grid_count],
                        otsu,
                        sample_size,
                        border_bits,
                        marker_size,
                        sampler.config.threshold,
                        require_dark_border,
                        &mut clock,
                        &mut phases,
                    );
                    // Check nearest-code proximity at most once per limit for
                    // dictionaries correcting fewer than two bits (e.g.
                    // AprilTag 16h5, Aruco 4x4_50); skip when `otsu` is `None`
                    // or contrast is flat (`< 8`).
                    let mut low_corr_key: Option<u64> = None;
                    let mut low_corr_cached: Option<(u32, bool)> = None;
                    let mut has_low_corr_within = |limit: u32| -> bool {
                        if grid_contrast < 8 {
                            return false;
                        }
                        if let Some((cached_limit, cached_hit)) = low_corr_cached
                            && (cached_limit == limit
                                || (cached_hit && limit >= cached_limit)
                                || (!cached_hit && limit <= cached_limit))
                        {
                            return cached_hit;
                        }
                        let Some(level) = otsu else {
                            return false;
                        };
                        let key = *low_corr_key.get_or_insert_with(|| {
                            payload_key_above(
                                &grid[..grid_count],
                                sample_size,
                                border_bits,
                                marker_size,
                                i16::from(level),
                            )
                        });
                        let hit = decoder.has_code_within(key, limit);
                        low_corr_cached = Some((limit, hit));
                        hit
                    };
                    // Compact 16-bit zero-correction dictionaries (e.g. AprilTag 16h5)
                    // have >60% random clutter collision inside a Hamming-3 ball; cap
                    // their retry slack to 1 bit (~3% clutter rate) so full/ROI search
                    // does not run expensive corner refinement on background clutter.
                    let compact_zero_corr = marker_size <= 4;
                    if placement == CellPlacement::Bilinear {
                        near_miss = match &first {
                            Ok(_) => true,
                            Err(DecodeReject::TooManyCorrections { best_distance, max }) => {
                                if grid_contrast < 8 {
                                    false
                                } else if *max >= 2 {
                                    *best_distance
                                        <= max.saturating_add(PERSPECTIVE_RETRY_SLACK_BITS)
                                } else {
                                    let slack = if compact_zero_corr && *max == 0 {
                                        1
                                    } else {
                                        u32::from(PERSPECTIVE_RETRY_SLACK_BITS)
                                    };
                                    has_low_corr_within(u32::from(*max) + slack)
                                }
                            }
                            Err(_) => false,
                        };
                    }
                    // `otsu_level_decode_timed` already checked `bright <= 50%`
                    // (identical to `WEAK_REFINE_MAX_BRIGHT_BORDER_PERCENT`) when
                    // `require_dark_border` is true and did not return `BorderNotDark`.
                    let border_dark_enough = if require_dark_border {
                        otsu.is_some() && !matches!(first, Err(DecodeReject::BorderNotDark))
                    } else {
                        border_mostly_dark(otsu, &grid[..grid_count], sample_size, border_bits)
                    };
                    let can_weak_refine =
                        weak_refine.is_some() && source.plane().is_some() && border_dark_enough;
                    let weak = if !can_weak_refine {
                        false
                    } else {
                        match &first {
                            Ok(decoded) => decoded.hamming_distance > retry_above,
                            // Only the full correction search reports a measured best
                            // distance; the exact and one-bit lookups do not, so a
                            // dictionary correcting fewer than two bits (16h5 corrects
                            // none) checks its nearest code here.
                            Err(DecodeReject::TooManyCorrections { best_distance, max }) => {
                                if grid_contrast < 8 {
                                    false
                                } else if *max >= 2 {
                                    *best_distance <= max.saturating_add(1)
                                } else {
                                    let slack = if compact_zero_corr && *max == 0 {
                                        1
                                    } else {
                                        LOW_CORRECTION_RETRY_SLACK
                                    };
                                    has_low_corr_within(u32::from(*max) + slack)
                                }
                            }
                            Err(_) => false,
                        }
                    };
                    let decoded = match (first, weak_refine, source.plane()) {
                        (first, Some(config), Some(plane)) if weak => decode_weak_refine_retry(
                            decoder,
                            sampler.config.threshold,
                            require_dark_border,
                            source,
                            plane,
                            config,
                            first,
                            sample_size,
                            border_bits,
                            marker_size,
                            placement,
                            &mut weak_refined,
                            &mut grid,
                            &mut grid_count,
                            &mut sample_corners,
                            &mut quad_value,
                            &mut refined,
                            &mut report,
                        )?,
                        (first, _, _) => first,
                    };
                    clock.lap(&mut phases.weak_refine);
                    decoded
                }
            } else if adaptive_sample_mode {
                let rows = adaptive_rows
                    .as_ref()
                    .expect("adaptive rows are initialized");
                decode_legacy_adaptive_quad(decoder, sampler, rows, &quad_value)?
            } else {
                decode_legacy_packed_quad(decoder, sampler, frame, &quad_value)?
            };
            if !(grid_sample_mode && grid_source.is_some()) {
                clock.lap(&mut phases.sample);
            }
            let mut read_placement = placement;
            let decoded = match sampled {
                Ok(decoded) => decoded,
                Err(rejection) => {
                    report.rejected_count = report.rejected_count.saturating_add(1);
                    match rejection {
                        DecodeReject::TooManyCorrections { .. } => {
                            report.correction_reject_count =
                                report.correction_reject_count.saturating_add(1);
                        }
                        DecodeReject::EmptyDictionary => {
                            report.empty_dictionary_reject_count =
                                report.empty_dictionary_reject_count.saturating_add(1);
                        }
                        DecodeReject::BorderNotDark => {
                            report.border_reject_count =
                                report.border_reject_count.saturating_add(1);
                        }
                        DecodeReject::WrongSize { .. } => {
                            report.wrong_size_reject_count =
                                report.wrong_size_reject_count.saturating_add(1);
                        }
                    }
                    clock.lap(&mut phases.emit);
                    continue;
                }
            };
            let decoded = match grid_source.as_ref() {
                Some(source)
                    if grid_sample_mode
                        && !border_candidate
                        && u16::from(decoded.hamming_distance) * 2
                            > u16::from(allowed_correction_bits(
                                decoder.dictionary,
                                validation.unwrap_or_default(),
                            )) =>
                {
                    match cross_placement_read(
                        decoder,
                        source,
                        sample_corners,
                        sample_size,
                        border_bits,
                        placement,
                        decoded,
                        allowed_correction_bits(decoder.dictionary, validation.unwrap_or_default()),
                        sampler.config.threshold,
                        &mut grid,
                    )? {
                        CrossRead::Keep => decoded,
                        CrossRead::Replace(read, other, count) => {
                            grid_count = count;
                            read_placement = other;
                            read
                        }
                        CrossRead::Reject => {
                            report.rejected_count = report.rejected_count.saturating_add(1);
                            report.correction_reject_count =
                                report.correction_reject_count.saturating_add(1);
                            clock.lap(&mut phases.emit);
                            break;
                        }
                    }
                }
                _ => decoded,
            };
            if let (Some(config), Some(source)) = (validation, grid_source.as_ref()) {
                let candidate = ArucoDetection2d {
                    id: decoded.id,
                    rotation: decoded.rotation,
                    hamming_distance: decoded.hamming_distance,
                    quad: quad_value,
                };
                let verdict = validate_marker(
                    decoder.dictionary,
                    config,
                    sampler.config.border_bits,
                    source,
                    (descriptor.width, descriptor.height),
                    &candidate,
                    sample_corners,
                    read_placement,
                    &mut grid,
                    grid_count,
                )?;
                if verdict.is_err() {
                    report.rejected_count = report.rejected_count.saturating_add(1);
                    report.validation_reject_count =
                        report.validation_reject_count.saturating_add(1);
                    clock.lap(&mut phases.emit);
                    continue;
                }
            }
            // Corners in marker order (crate::corner_order), rotation 0.
            detections
                .items
                .push(crate::corner_order::marker_detection(decoded, quad_value));
            if let Some(out) = corners_out.as_mut() {
                out.items.push(RefinedQuad {
                    corners: crate::corner_order::marker_order(sample_corners, decoded.rotation),
                    refined,
                });
            }
            if let Some(indices) = emitted_indices.as_mut() {
                indices.push(index);
            }
            report.decoded_count = report.decoded_count.saturating_add(1);
            clock.lap(&mut phases.emit);
            break;
        }
    }
    report.substage_ns = phases;
    report.output_capacity = detections.items.capacity();
    report.output_capacity_bytes =
        detections.items.capacity() * core::mem::size_of::<ArucoDetection2d>();
    report.packed_marker_scratch_bytes = core::mem::size_of::<[u8; 7]>();
    Ok(report)
}

#[allow(clippy::too_many_arguments)]
#[cold]
#[inline(never)]
fn decode_border_candidate_quad(
    decoder: &QuadDecoder,
    sampler: &BitGridSampler,
    source: &GridSource<'_>,
    frame_size: (u32, u32),
    quad_value: ArucoQuad,
    sample_corners: [PointF; 4],
    sample_size: usize,
    border_bits: usize,
    placement: CellPlacement,
    validation: Option<MarkerValidationConfig>,
    retry_above: u8,
    grid: &mut [u8; MAX_GRID_CELLS],
    grid_count: &mut usize,
    near_miss: &mut bool,
    clock: &mut crate::stage_record::StageClock,
    phases: &mut crate::DecodeSubstageNs,
) -> EidosResult<Result<crate::DecodedMarker, DecodeReject>> {
    let config = validation.unwrap_or_default();
    let allowed = allowed_correction_bits(decoder.dictionary, config);
    // The off-frame share is known from the corners alone: a candidate
    // over the cap costs no grid read.
    // The cell centres lie inside the quad, so with every corner in
    // the frame (most border candidates) no cell is off it and the
    // cell map is not needed.
    let (frame_w, frame_h) = (frame_size.0 as f32, frame_size.1 as f32);
    let corner_off_frame = sample_corners
        .iter()
        .any(|c| c.x < 0.0 || c.y < 0.0 || c.x >= frame_w || c.y >= frame_h);
    let mut unknown = [false; MAX_GRID_CELLS];
    let off = if corner_off_frame {
        off_frame_cells(
            sample_corners,
            sample_size,
            placement,
            frame_size,
            &mut unknown,
        )
    } else {
        0
    };
    if !off_frame_usable(off, sample_size * sample_size) {
        return Ok(Err(DecodeReject::TooManyCorrections {
            best_distance: u8::MAX,
            max: allowed,
        }));
    }
    // When every corner is inside the frame (`off == 0`), try the
    // bandwidth-reduced 1-tap center-pixel pre-screen & decode first
    // (9x fewer external-RAM reads on clean border tags and immediate
    // flat-patch rejection), falling straight through to full 3x3-mean
    // on any borderline candidate so recall is strictly preserved.
    let mut fast_border: Option<Result<crate::DecodedMarker, DecodeReject>> = None;
    if !corner_off_frame
        && placement == CellPlacement::Bilinear
        && let Some(plane) = source.plane()
        && plane.format() != eidos_frame::DirectLumaFormat::Bayer8
        && cell_pitch_ge(sample_corners, sample_size, 4.0)
    {
        let fast_count =
            sample_full_grid_nearest_at(plane, sample_corners, sample_size, placement, grid)?;
        clock.lap(&mut phases.sample);
        let mut fmin = u8::MAX;
        let mut fmax = 0u8;
        for &v in &grid[..fast_count] {
            fmin = fmin.min(v);
            fmax = fmax.max(v);
        }
        let flat_floor = (config.min_contrast / 2).max(6);
        if fmax.saturating_sub(fmin) < flat_floor {
            *grid_count = fast_count;
            *near_miss = false;
            fast_border = Some(Err(DecodeReject::BorderNotDark));
        } else if let Ok(decoded) = decode_masked_border(
            decoder,
            decoder.dictionary.marker_size,
            &grid[..fast_count],
            &unknown[..fast_count],
            sample_size,
            border_bits,
            allowed,
            config,
        ) && decoded.hamming_distance <= retry_above
        {
            let valid_ok = match validation {
                None => true,
                Some(cfg) => {
                    let cand = ArucoDetection2d {
                        id: decoded.id,
                        rotation: decoded.rotation,
                        hamming_distance: decoded.hamming_distance,
                        quad: quad_value,
                    };
                    validate_marker(
                        decoder.dictionary,
                        cfg,
                        sampler.config.border_bits,
                        source,
                        frame_size,
                        &cand,
                        sample_corners,
                        placement,
                        grid,
                        fast_count,
                    )?
                    .is_ok()
                }
            };
            if valid_ok {
                *grid_count = fast_count;
                fast_border = Some(Ok(decoded));
            }
        }
    }
    if let Some(res) = fast_border {
        Ok(res)
    } else {
        *grid_count =
            sample_full_grid_mean3x3_at(source, sample_corners, sample_size, placement, grid)?;
        clock.lap(&mut phases.sample);
        Ok(decode_masked_border(
            decoder,
            decoder.dictionary.marker_size,
            &grid[..*grid_count],
            &unknown[..*grid_count],
            sample_size,
            border_bits,
            allowed,
            config,
        ))
    }
}

#[allow(clippy::too_many_arguments)]
#[cold]
#[inline(never)]
fn decode_weak_refine_retry(
    decoder: &QuadDecoder,
    threshold: u8,
    require_dark_border: bool,
    source: &GridSource<'_>,
    plane: crate::decode::luma_plane::StridedLuma<'_>,
    config: crate::CornerRefinerConfig,
    first: Result<crate::DecodedMarker, DecodeReject>,
    sample_size: usize,
    border_bits: usize,
    marker_size: usize,
    placement: CellPlacement,
    weak_refined: &mut Option<Option<[PointF; 4]>>,
    grid: &mut [u8; MAX_GRID_CELLS],
    grid_count: &mut usize,
    sample_corners: &mut [PointF; 4],
    quad_value: &mut ArucoQuad,
    refined: &mut bool,
    report: &mut DecodeQuadsReport,
) -> EidosResult<Result<crate::DecodedMarker, DecodeReject>> {
    report.weak_refine_count = report.weak_refine_count.saturating_add(1);
    let Some(corners) = *weak_refined.get_or_insert_with(|| {
        crate::decode::corner_refine::refine_corners(plane, *sample_corners, config)
    }) else {
        return Ok(first);
    };
    let mut retry = [0u8; MAX_GRID_CELLS];
    let count = sample_full_grid_mean3x3_at(source, corners, sample_size, placement, &mut retry)?;
    let mut second = otsu_grid_decode(
        decoder,
        &retry[..count],
        sample_size,
        border_bits,
        marker_size,
        threshold,
        require_dark_border,
    );
    if second.is_err() && cell_pitch_lt(corners, sample_size, POINT_SAMPLE_MAX_CELL_PX) {
        let mut point = [0u8; MAX_GRID_CELLS];
        let count = sample_full_grid_point_at(plane, corners, sample_size, placement, &mut point)?;
        let third = otsu_grid_decode(
            decoder,
            &point[..count],
            sample_size,
            border_bits,
            marker_size,
            threshold,
            require_dark_border,
        );
        if third.is_ok() {
            retry = point;
            second = third;
        }
    }
    let better = match (&first, &second) {
        (_, Err(_)) => false,
        (Err(_), Ok(_)) => true,
        (Ok(a), Ok(b)) => b.hamming_distance < a.hamming_distance,
    };
    if better {
        report.weak_refine_improved_count = report.weak_refine_improved_count.saturating_add(1);
        *grid = retry;
        *grid_count = count;
        *sample_corners = corners;
        *quad_value = round_corners(corners);
        *refined = true;
        Ok(second)
    } else {
        Ok(first)
    }
}

#[cold]
#[inline(never)]
fn decode_legacy_packed_quad(
    decoder: &QuadDecoder,
    sampler: &mut BitGridSampler,
    frame: FrameRef<'_>,
    quad_value: &ArucoQuad,
) -> EidosResult<Result<crate::DecodedMarker, DecodeReject>> {
    let packed = sampler.sample_packed_bytes(BitGridSamplerArgs {
        frame,
        quad: quad_value,
    })?;
    Ok(decoder.decode_packed_bytes(packed))
}

#[cold]
#[inline(never)]
fn decode_legacy_adaptive_quad(
    decoder: &QuadDecoder,
    sampler: &BitGridSampler,
    rows: &LumaRows<'_>,
    quad_value: &ArucoQuad,
) -> EidosResult<Result<crate::DecodedMarker, DecodeReject>> {
    let mut values = [0u8; 49];
    if sampler.config.sample_mode == BitGridSampleMode::Mean3x3BorderSweep3 {
        let (count, threshold) = sampler.sample_payload_values_with_border_threshold_from_rows(
            rows,
            quad_value,
            &mut values,
        )?;
        let thresholds = [
            threshold.saturating_sub(16),
            threshold,
            threshold.saturating_add(16),
        ];
        Ok(fixed_threshold_decode(
            decoder,
            &values[..count],
            &thresholds,
        ))
    } else {
        let count = sampler.sample_payload_values_from_rows(rows, quad_value, &mut values)?;
        Ok(match sampler.config.sample_mode {
            BitGridSampleMode::Mean3x3MinMax => min_max_threshold_decode(decoder, &values[..count]),
            BitGridSampleMode::Mean3x3ThresholdSweep5 => {
                fixed_threshold_decode(decoder, &values[..count], &[96, 112, 128, 144, 160])
            }
            BitGridSampleMode::Mean3x3ThresholdSweep7 => fixed_threshold_decode(
                decoder,
                &values[..count],
                &[80, 96, 112, 128, 144, 160, 176],
            ),
            BitGridSampleMode::Mean3x3BestHamming => {
                best_threshold_decode(decoder, &values[..count])
            }
            BitGridSampleMode::Mean3x3BestHammingPerspective => {
                best_threshold_decode(decoder, &values[..count])
            }
            _ => unreachable!("sample mode checked above"),
        })
    }
}

/// A decode that spends more than half of the corrections validation
/// allows (and misses them by at most [`PERSPECTIVE_RETRY_SLACK_BITS`]) is
/// read again with its cells placed the other way (bilinear or
/// perspective, [`CellPlacement`]). When that reading names another code
/// with at least [`CROSS_READ_MARGIN_BITS`] fewer corrections, it is the
/// better reading of the quad: on a steep view the bilinear cells sit off,
/// and a grid read half a cell off can land within the corrections of a
/// wrong code. Within half the allowed corrections it replaces the first
/// reading ([`CrossRead::Replace`], its samples in `grid`); beyond that the
/// two readings disagree with neither confident, and the quad is dropped
/// ([`CrossRead::Reject`]). Thresholds scale with the dictionary's allowed
/// corrections, so a code space that corrects nothing never reads twice.
#[allow(clippy::too_many_arguments)]
#[cold]
#[inline(never)]
fn cross_placement_read(
    decoder: &QuadDecoder,
    source: &GridSource<'_>,
    corners: [PointF; 4],
    sample_size: usize,
    border_bits: usize,
    placement: CellPlacement,
    decoded: DecodedMarker,
    allowed: u8,
    threshold: u8,
    grid: &mut [u8; MAX_GRID_CELLS],
) -> EidosResult<CrossRead> {
    // Up to the near-miss reach of the perspective retry: a grid further
    // off is background, which the validator turns away anyway.
    let bits = decoded.hamming_distance;
    if u16::from(bits) * 2 <= u16::from(allowed)
        || bits > allowed.saturating_add(PERSPECTIVE_RETRY_SLACK_BITS)
        || projective_weights(corners).is_none()
    {
        return Ok(CrossRead::Keep);
    }
    let other = match placement {
        CellPlacement::Bilinear => CellPlacement::Perspective,
        _ => CellPlacement::Bilinear,
    };
    let mut cells = [0u8; MAX_GRID_CELLS];
    let count = match source.plane() {
        Some(plane)
            if other == CellPlacement::Perspective
                && cell_pitch_lt(corners, sample_size, PERSPECTIVE_POINT_MAX_CELL_PX) =>
        {
            sample_full_grid_point_at(plane, corners, sample_size, other, &mut cells)?
        }
        _ => sample_full_grid_mean3x3_at(source, corners, sample_size, other, &mut cells)?,
    };
    let marker_size = usize::from(decoder.dictionary.marker_size);
    let Ok(read) = otsu_grid_decode(
        decoder,
        &cells[..count],
        sample_size,
        border_bits,
        marker_size,
        threshold,
        true,
    ) else {
        return Ok(CrossRead::Keep);
    };
    if read.id == decoded.id {
        if read.hamming_distance < decoded.hamming_distance {
            grid[..count].copy_from_slice(&cells[..count]);
            return Ok(CrossRead::Replace(read, other, count));
        }
        return Ok(CrossRead::Keep);
    }
    if u16::from(read.hamming_distance) + u16::from(CROSS_READ_MARGIN_BITS)
        > u16::from(decoded.hamming_distance)
    {
        return Ok(CrossRead::Keep);
    }
    // The two readings name different codes: the quad is ambiguous unless
    // the better one is a confident read on its own, within half the
    // allowed corrections.
    if u16::from(read.hamming_distance) * 2 > u16::from(allowed) {
        return Ok(CrossRead::Reject);
    }
    grid[..count].copy_from_slice(&cells[..count]);
    Ok(CrossRead::Replace(read, other, count))
}

/// What [`cross_placement_read`] makes of a quad's first reading.
enum CrossRead {
    /// The first reading stands.
    Keep,
    /// The other placement's reading (and its cell count) replaces it.
    Replace(DecodedMarker, CellPlacement, usize),
    /// The readings disagree and neither is confident: the quad is dropped.
    Reject,
}

/// How many fewer corrections the other cell placement's reading of a quad
/// needs to replace the first reading ([`cross_placement_read`]): one bit
/// is within the noise of a blurred cell.
const CROSS_READ_MARGIN_BITS: u8 = 2;

/// Per-quad Otsu decode of a full sampled grid. When every cell has the same
/// value there is no split and the fixed `threshold` decides.
fn otsu_grid_decode(
    decoder: &QuadDecoder,
    grid: &[u8],
    sample_size: usize,
    border_bits: usize,
    marker_size: usize,
    threshold: u8,
    require_dark_border: bool,
) -> Result<DecodedMarker, DecodeReject> {
    otsu_level_decode_timed(
        decoder,
        grid,
        otsu_dark_level(grid),
        sample_size,
        border_bits,
        marker_size,
        threshold,
        require_dark_border,
        &mut eidos_core::stage_timing::NoLapClock,
        &mut crate::DecodeSubstageNs::default(),
    )
}

/// [`otsu_grid_decode`] of a grid whose [`otsu_dark_level`] is `otsu`,
/// lapping `clock` into `phases` after the border gate and after the
/// dictionary lookup.
#[allow(clippy::too_many_arguments)]
fn otsu_level_decode_timed<C: eidos_core::stage_timing::StageLap>(
    decoder: &QuadDecoder,
    grid: &[u8],
    otsu: Option<u8>,
    sample_size: usize,
    border_bits: usize,
    marker_size: usize,
    threshold: u8,
    require_dark_border: bool,
    clock: &mut C,
    phases: &mut crate::DecodeSubstageNs,
) -> Result<DecodedMarker, DecodeReject> {
    if require_dark_border
        && let Some(level) = otsu
        && border_exceeds_bright_percent(
            grid,
            sample_size,
            border_bits,
            level,
            MAX_BRIGHT_BORDER_PERCENT,
        )
    {
        clock.lap(&mut phases.otsu);
        return Err(DecodeReject::BorderNotDark);
    }
    let dark_level = match otsu {
        Some(level) => i16::from(level),
        None => i16::from(threshold) - 1,
    };
    clock.lap(&mut phases.otsu);
    let decoded = decoder.decode_packed_key(payload_key_above(
        grid,
        sample_size,
        border_bits,
        marker_size,
        dark_level,
    ));
    clock.lap(&mut phases.bit_match);
    decoded
}

#[cfg(feature = "rayon")]
fn parallel_adaptive_contiguous_supported(mode: BitGridSampleMode) -> bool {
    matches!(
        mode,
        BitGridSampleMode::Mean3x3BestHamming
            | BitGridSampleMode::Mean3x3BestHammingPerspective
            | BitGridSampleMode::Mean3x3MinMax
            | BitGridSampleMode::Mean3x3ThresholdSweep5
            | BitGridSampleMode::Mean3x3ThresholdSweep7
    )
}

#[cfg(feature = "rayon")]
#[allow(clippy::too_many_arguments)]
fn decode_quads_into_parallel_adaptive_contiguous(
    decoder: &QuadDecoder,
    sampler_config: BitGridSamplerConfig,
    quads: &[ArucoQuad],
    detections: &mut ArucoDetections,
    mut report: DecodeQuadsReport,
    frame_width: i32,
    frame_height: i32,
    data: &[u8],
    data_width: usize,
    data_height: usize,
) -> EidosResult<DecodeQuadsReport> {
    let outcomes = quads
        .par_iter()
        .copied()
        .map(|quad| {
            let quad = crate::corner_order::clockwise_quad(quad);
            let out_of_bounds = quad.corners.iter().any(|point| {
                point.x < 0 || point.y < 0 || point.x >= frame_width || point.y >= frame_height
            });
            decode_adaptive_contiguous_quad(
                decoder,
                sampler_config,
                data,
                data_width,
                data_height,
                &quad,
            )
            .map(|sampled| ParallelDecodeOutcome {
                quad,
                out_of_bounds,
                sampled,
            })
        })
        .collect::<Vec<_>>();

    for outcome in outcomes {
        let outcome = outcome?;
        if outcome.out_of_bounds {
            report.sampler_out_of_bounds_count =
                report.sampler_out_of_bounds_count.saturating_add(1);
        }
        let decoded = match outcome.sampled {
            Ok(decoded) => decoded,
            Err(rejection) => {
                report.rejected_count = report.rejected_count.saturating_add(1);
                match rejection {
                    DecodeReject::TooManyCorrections { .. } => {
                        report.correction_reject_count =
                            report.correction_reject_count.saturating_add(1);
                    }
                    DecodeReject::EmptyDictionary => {
                        report.empty_dictionary_reject_count =
                            report.empty_dictionary_reject_count.saturating_add(1);
                    }
                    DecodeReject::BorderNotDark => {
                        report.border_reject_count = report.border_reject_count.saturating_add(1);
                    }
                    DecodeReject::WrongSize { .. } => {
                        report.wrong_size_reject_count =
                            report.wrong_size_reject_count.saturating_add(1);
                    }
                }
                continue;
            }
        };
        detections
            .items
            .push(crate::corner_order::marker_detection(decoded, outcome.quad));
        report.decoded_count = report.decoded_count.saturating_add(1);
    }

    report.output_capacity = detections.items.capacity();
    report.output_capacity_bytes =
        detections.items.capacity() * core::mem::size_of::<ArucoDetection2d>();
    report.packed_marker_scratch_bytes = core::mem::size_of::<[u8; 7]>();
    Ok(report)
}

#[cfg(feature = "rayon")]
fn decode_adaptive_contiguous_quad(
    decoder: &QuadDecoder,
    sampler_config: BitGridSamplerConfig,
    data: &[u8],
    width: usize,
    height: usize,
    quad: &ArucoQuad,
) -> EidosResult<Result<DecodedMarker, DecodeReject>> {
    let sampler = BitGridSampler::new(sampler_config);
    let mut values = [0u8; 49];
    let count = if sampler_config.sample_mode == BitGridSampleMode::Mean3x3BestHammingPerspective {
        sampler.sample_payload_values_mean3x3_perspective_contiguous(
            data,
            width,
            height,
            quad,
            &mut values,
        )?
    } else {
        sampler.sample_payload_values_mean3x3_contiguous(data, width, height, quad, &mut values)?
    };
    let sampled = match sampler_config.sample_mode {
        BitGridSampleMode::Mean3x3MinMax => min_max_threshold_decode(decoder, &values[..count]),
        BitGridSampleMode::Mean3x3ThresholdSweep5 => {
            fixed_threshold_decode(decoder, &values[..count], &[96, 112, 128, 144, 160])
        }
        BitGridSampleMode::Mean3x3ThresholdSweep7 => fixed_threshold_decode(
            decoder,
            &values[..count],
            &[80, 96, 112, 128, 144, 160, 176],
        ),
        BitGridSampleMode::Mean3x3BestHamming
        | BitGridSampleMode::Mean3x3BestHammingPerspective => {
            best_threshold_decode(decoder, &values[..count])
        }
        _ => unreachable!("parallel adaptive contiguous mode checked above"),
    };
    Ok(sampled)
}

fn min_max_threshold_decode(
    decoder: &QuadDecoder,
    values: &[u8],
) -> Result<DecodedMarker, DecodeReject> {
    if values.is_empty() {
        return decoder.decode_packed_bytes([0u8; 7]);
    }
    let mut min_value = u8::MAX;
    let mut max_value = u8::MIN;
    for value in values {
        min_value = min_value.min(*value);
        max_value = max_value.max(*value);
    }
    let threshold = ((u16::from(min_value) + u16::from(max_value)) / 2) as u8;
    decode_with_threshold(decoder, values, threshold)
}

fn fixed_threshold_decode(
    decoder: &QuadDecoder,
    values: &[u8],
    thresholds: &[u8],
) -> Result<DecodedMarker, DecodeReject> {
    let mut best_success = None::<DecodedMarker>;
    let mut best_reject = DecodeReject::TooManyCorrections {
        best_distance: u8::MAX,
        max: decoder.max_correction_bits,
    };
    for threshold in thresholds {
        match decode_with_threshold(decoder, values, *threshold) {
            Ok(decoded) => {
                if decoded.hamming_distance == 0 {
                    return Ok(decoded);
                }
                if best_success
                    .map(|best| decoded.hamming_distance < best.hamming_distance)
                    .unwrap_or(true)
                {
                    best_success = Some(decoded);
                }
            }
            Err(DecodeReject::TooManyCorrections { best_distance, max }) => {
                let replace = match best_reject {
                    DecodeReject::TooManyCorrections {
                        best_distance: current,
                        ..
                    } => best_distance < current,
                    _ => false,
                };
                if replace {
                    best_reject = DecodeReject::TooManyCorrections { best_distance, max };
                }
            }
            Err(rejection) => best_reject = rejection,
        }
    }
    best_success.ok_or(best_reject)
}

fn best_threshold_decode(
    decoder: &QuadDecoder,
    values: &[u8],
) -> Result<DecodedMarker, DecodeReject> {
    if values.is_empty() {
        return decoder.decode_packed_bytes([0u8; 7]);
    }
    if decoder.dictionary.marker_size == 4 && values.len() == 16 {
        if decoder.max_correction_bits == 0 {
            return best_threshold_decode_exact16(decoder, values);
        }
        if decoder.max_correction_bits == 1 {
            return best_threshold_decode_hamming1_exact16(decoder, values);
        }
    }
    let byte_count = packed_marker_bytes(decoder.dictionary.marker_size);
    let mut sorted = [(0u8, 0usize); 49];
    for (index, value) in values.iter().copied().enumerate() {
        sorted[index] = (value, index);
    }
    sort_threshold_values(&mut sorted[..values.len()]);
    let mut key = 0u64;
    for index in 0..values.len() {
        key |= key_bit_for_index(index, byte_count);
    }
    let mut best_success = None::<DecodedMarker>;
    let mut best_reject = DecodeReject::TooManyCorrections {
        best_distance: u8::MAX,
        max: decoder.max_correction_bits,
    };
    let mut unique_start = 0usize;
    let mut off_start = 0usize;
    let mut last_threshold = None::<u8>;
    while unique_start < values.len() {
        let previous = sorted[unique_start].0;
        let mut next_start = unique_start + 1;
        while next_start < values.len() && sorted[next_start].0 == previous {
            next_start += 1;
        }
        if next_start >= values.len() {
            break;
        }
        let current = sorted[next_start].0;
        let threshold = ((u16::from(previous) + u16::from(current)) / 2) as u8;
        unique_start = next_start;
        if last_threshold == Some(threshold) {
            continue;
        }
        while off_start < values.len() && sorted[off_start].0 < threshold {
            key &= !key_bit_for_index(sorted[off_start].1, byte_count);
            off_start += 1;
        }
        match decoder.decode_packed_key(key) {
            Ok(decoded) => {
                if decoded.hamming_distance == 0 {
                    return Ok(decoded);
                }
                if best_success
                    .map(|best| decoded.hamming_distance < best.hamming_distance)
                    .unwrap_or(true)
                {
                    best_success = Some(decoded);
                }
            }
            Err(DecodeReject::TooManyCorrections { best_distance, max }) => {
                let replace = match best_reject {
                    DecodeReject::TooManyCorrections {
                        best_distance: current,
                        ..
                    } => best_distance < current,
                    _ => false,
                };
                if replace {
                    best_reject = DecodeReject::TooManyCorrections { best_distance, max };
                }
            }
            Err(rejection) => best_reject = rejection,
        }
        last_threshold = Some(threshold);
    }
    match decode_with_threshold(decoder, values, 128) {
        Ok(decoded) => {
            if decoded.hamming_distance == 0 {
                return Ok(decoded);
            }
            if best_success
                .map(|best| decoded.hamming_distance < best.hamming_distance)
                .unwrap_or(true)
            {
                best_success = Some(decoded);
            }
        }
        Err(DecodeReject::TooManyCorrections { best_distance, max }) => {
            let replace = match best_reject {
                DecodeReject::TooManyCorrections {
                    best_distance: current,
                    ..
                } => best_distance < current,
                _ => false,
            };
            if replace {
                best_reject = DecodeReject::TooManyCorrections { best_distance, max };
            }
        }
        Err(rejection) => best_reject = rejection,
    }
    best_success.ok_or(best_reject)
}

fn best_threshold_decode_exact16(
    decoder: &QuadDecoder,
    values: &[u8],
) -> Result<DecodedMarker, DecodeReject> {
    if let Some(decoded) = exact16_lookup_fixed_threshold(decoder, values, 128) {
        return Ok(decoded);
    }
    if let Some(decoded) = exact16_lookup_minmax_threshold(decoder, values) {
        return Ok(decoded);
    }

    let mut sorted = [(0u8, 0usize); 16];
    for (index, value) in values.iter().copied().enumerate() {
        sorted[index] = (value, index);
    }
    let mut i = 1usize;
    while i < sorted.len() {
        let current = sorted[i];
        let mut j = i;
        while j > 0 && sorted[j - 1].0 > current.0 {
            sorted[j] = sorted[j - 1];
            j -= 1;
        }
        sorted[j] = current;
        i += 1;
    }

    let mut key = u16::MAX;
    let mut unique_start = 0usize;
    let mut off_start = 0usize;
    let mut last_threshold = None::<u8>;
    while unique_start < sorted.len() {
        let previous = sorted[unique_start].0;
        let mut next_start = unique_start + 1;
        while next_start < sorted.len() && sorted[next_start].0 == previous {
            next_start += 1;
        }
        if next_start >= sorted.len() {
            break;
        }
        let current = sorted[next_start].0;
        let threshold = ((u16::from(previous) + u16::from(current)) / 2) as u8;
        unique_start = next_start;
        if last_threshold == Some(threshold) {
            continue;
        }
        while off_start < sorted.len() && sorted[off_start].0 < threshold {
            key &= !(1u16 << (15 - sorted[off_start].1));
            off_start += 1;
        }
        if let Some(entry) = decoder.tables.lookup_exact(u64::from(key)) {
            return Ok(DecodedMarker {
                id: entry.id,
                rotation: entry.rotation,
                hamming_distance: 0,
            });
        }
        last_threshold = Some(threshold);
    }

    let mut key128 = 0u16;
    for (index, value) in values.iter().copied().enumerate() {
        if value >= 128 {
            key128 |= 1u16 << (15 - index);
        }
    }
    if let Some(entry) = decoder.tables.lookup_exact(u64::from(key128)) {
        return Ok(DecodedMarker {
            id: entry.id,
            rotation: entry.rotation,
            hamming_distance: 0,
        });
    }

    Err(DecodeReject::TooManyCorrections {
        best_distance: 1,
        max: 0,
    })
}

fn best_threshold_decode_hamming1_exact16(
    decoder: &QuadDecoder,
    values: &[u8],
) -> Result<DecodedMarker, DecodeReject> {
    let mut sorted = [(0u8, 0usize); 16];
    for (index, value) in values.iter().copied().enumerate() {
        sorted[index] = (value, index);
    }
    let mut i = 1usize;
    while i < sorted.len() {
        let current = sorted[i];
        let mut j = i;
        while j > 0 && sorted[j - 1].0 > current.0 {
            sorted[j] = sorted[j - 1];
            j -= 1;
        }
        sorted[j] = current;
        i += 1;
    }

    let mut key = u16::MAX;
    let mut unique_start = 0usize;
    let mut off_start = 0usize;
    let mut last_threshold = None::<u8>;
    let mut first_hamming = None::<DecodedMarker>;
    while unique_start < sorted.len() {
        let previous = sorted[unique_start].0;
        let mut next_start = unique_start + 1;
        while next_start < sorted.len() && sorted[next_start].0 == previous {
            next_start += 1;
        }
        if next_start >= sorted.len() {
            break;
        }
        let current = sorted[next_start].0;
        let threshold = ((u16::from(previous) + u16::from(current)) / 2) as u8;
        unique_start = next_start;
        if last_threshold == Some(threshold) {
            continue;
        }
        while off_start < sorted.len() && sorted[off_start].0 < threshold {
            key &= !(1u16 << (15 - sorted[off_start].1));
            off_start += 1;
        }
        if let Some(decoded) = exact16_lookup_key(decoder, key) {
            return Ok(decoded);
        }
        if first_hamming.is_none()
            && let Some(decoded) = decoder.tables.lookup_hamming1(u64::from(key))
        {
            first_hamming = Some(decoded);
        }
        last_threshold = Some(threshold);
    }

    let mut key128 = 0u16;
    for (index, value) in values.iter().copied().enumerate() {
        if value >= 128 {
            key128 |= 1u16 << (15 - index);
        }
    }
    if let Some(decoded) = exact16_lookup_key(decoder, key128) {
        return Ok(decoded);
    }
    if first_hamming.is_none()
        && let Some(decoded) = decoder.tables.lookup_hamming1(u64::from(key128))
    {
        first_hamming = Some(decoded);
    }

    first_hamming.ok_or(DecodeReject::TooManyCorrections {
        best_distance: 2,
        max: 1,
    })
}

/// The exact16 probe route as [`DecodeRoute::exact16_probe`] codes it: the fixed
/// 128 threshold, then the min-max threshold (3).
pub(super) fn exact16_probe_code() -> u8 {
    3
}

#[inline(always)]
fn exact16_lookup_fixed_threshold(
    decoder: &QuadDecoder,
    values: &[u8],
    threshold: u8,
) -> Option<DecodedMarker> {
    let mut key = 0u16;
    for (index, value) in values.iter().copied().enumerate() {
        if value >= threshold {
            key |= 1u16 << (15 - index);
        }
    }
    exact16_lookup_key(decoder, key)
}

#[inline(always)]
fn exact16_lookup_minmax_threshold(decoder: &QuadDecoder, values: &[u8]) -> Option<DecodedMarker> {
    let mut min_value = u8::MAX;
    let mut max_value = u8::MIN;
    for value in values.iter().copied() {
        min_value = min_value.min(value);
        max_value = max_value.max(value);
    }
    let threshold = ((u16::from(min_value) + u16::from(max_value)) / 2) as u8;
    exact16_lookup_fixed_threshold(decoder, values, threshold)
}

#[inline(always)]
fn exact16_lookup_key(decoder: &QuadDecoder, key: u16) -> Option<DecodedMarker> {
    decoder
        .tables
        .lookup_exact(u64::from(key))
        .map(|entry| DecodedMarker {
            id: entry.id,
            rotation: entry.rotation,
            hamming_distance: 0,
        })
}

#[inline]
fn sort_threshold_values(values: &mut [(u8, usize)]) {
    // Payload grids hold at most 7×7 = 49 cells; insertion sort avoids pulling
    // a 6+ KiB pdqsort instantiation into the binary.
    let mut i = 1usize;
    while i < values.len() {
        let current = values[i];
        let mut j = i;
        while j > 0 && values[j - 1].0 > current.0 {
            values[j] = values[j - 1];
            j -= 1;
        }
        values[j] = current;
        i += 1;
    }
}

fn decode_with_threshold(
    decoder: &QuadDecoder,
    values: &[u8],
    threshold: u8,
) -> Result<DecodedMarker, DecodeReject> {
    let byte_count = packed_marker_bytes(decoder.dictionary.marker_size);
    decoder.decode_packed_key(threshold_key_from_values(values, threshold, byte_count))
}

fn threshold_key_from_values(values: &[u8], threshold: u8, byte_count: usize) -> u64 {
    let mut key = 0u64;
    for (index, value) in values.iter().enumerate() {
        if *value >= threshold {
            key |= key_bit_for_index(index, byte_count);
        }
    }
    key
}

/// Largest share of a quad's border cells, in percent, that may read bright
/// at the grid's Otsu level before [`QuadDecodePolicy::require_dark_border`]
/// rejects it without a dictionary lookup.
pub const MAX_BRIGHT_BORDER_PERCENT: u32 = 50;

/// Whether more than `max_percent` of the border ring of a sampled full grid
/// is brighter than `dark_level` (zero hardware division).
#[inline]
fn border_exceeds_bright_percent(
    grid: &[u8],
    sample_size: usize,
    border_bits: usize,
    dark_level: u8,
    max_percent: u32,
) -> bool {
    let (cells, bright) =
        super::grid::border_bright_count(grid, sample_size, border_bits, dark_level);
    cells > 0 && bright * 100 > max_percent * cells
}

/// Whether at most [`WEAK_REFINE_MAX_BRIGHT_BORDER_PERCENT`] of the
/// border ring of a sampled full grid reads bright at the grid's Otsu level.
/// `otsu` is the grid's [`otsu_dark_level`].
fn border_mostly_dark(
    otsu: Option<u8>,
    grid: &[u8],
    sample_size: usize,
    border_bits: usize,
) -> bool {
    let Some(dark_level) = otsu else {
        return false;
    };
    let (cells, bright) =
        super::grid::border_bright_count(grid, sample_size, border_bits, dark_level);
    bright * 100 <= WEAK_REFINE_MAX_BRIGHT_BORDER_PERCENT * cells
}
