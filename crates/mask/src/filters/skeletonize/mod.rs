use super::baseline::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
impl Skeletonize {
    pub fn new() -> Self {
        Self::with_config(SkeletonizeConfig::default())
    }

    pub fn with_config(config: SkeletonizeConfig) -> Self {
        Self {
            config,
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskSkeletonize),
            eroded: None,
            next: None,
            zhang_suen_current: Vec::new(),
            zhang_suen_deletes: Vec::new(),
            zhang_suen_plane: Vec::new(),
            zhang_suen_row_marks: Vec::new(),
            zhang_suen_scan_c: Vec::new(),
            zhang_suen_active_c: Vec::new(),
            zhang_suen_marks_u16: Vec::new(),
            zhang_suen_marks_u32: Vec::new(),
            zhang_suen_scan_a: Vec::new(),
            zhang_suen_scan_b: Vec::new(),
            zhang_suen_active_a: Vec::new(),
            zhang_suen_active_b: Vec::new(),
        }
    }

    pub fn config(&self) -> SkeletonizeConfig {
        self.config
    }

    pub fn algorithm(&self) -> SkeletonizeAlgorithm {
        self.config.algorithm
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        mask_storage_bytes(self.eroded.as_ref())
            .saturating_add(mask_storage_bytes(self.next.as_ref()))
            .saturating_add(self.zhang_suen_current.capacity())
            .saturating_add(
                self.zhang_suen_marks_u16
                    .capacity()
                    .saturating_mul(core::mem::size_of::<u16>()),
            )
            .saturating_add(
                self.zhang_suen_marks_u32
                    .capacity()
                    .saturating_mul(core::mem::size_of::<u32>()),
            )
            .saturating_add(
                self.zhang_suen_scan_a
                    .capacity()
                    .saturating_mul(core::mem::size_of::<ZhangSuenRowRange>()),
            )
            .saturating_add(
                self.zhang_suen_scan_b
                    .capacity()
                    .saturating_mul(core::mem::size_of::<ZhangSuenRowRange>()),
            )
            .saturating_add(
                self.zhang_suen_active_a
                    .capacity()
                    .saturating_mul(core::mem::size_of::<u32>()),
            )
            .saturating_add(
                self.zhang_suen_active_b
                    .capacity()
                    .saturating_mul(core::mem::size_of::<u32>()),
            )
            .saturating_add(
                self.zhang_suen_scan_c
                    .capacity()
                    .saturating_mul(core::mem::size_of::<ZhangSuenRowRange>()),
            )
            .saturating_add(
                self.zhang_suen_active_c
                    .capacity()
                    .saturating_mul(core::mem::size_of::<u32>()),
            )
            .saturating_add(self.zhang_suen_deletes.capacity())
            .saturating_add(self.zhang_suen_plane.capacity())
            .saturating_add(
                self.zhang_suen_row_marks
                    .capacity()
                    .saturating_mul(core::mem::size_of::<[u32; 3]>()),
            )
    }

    pub fn apply(&mut self, args: MorphologyArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.as_frame().descriptor();
        let dst_descriptor = args.dst.as_frame().descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            dst_descriptor.fourcc,
            CvDimensions::from(&descriptor),
            None,
        );
        self.metrics.select_path(CvPathKind::Native);
        // The iterative skeleton's accumulation rows and the Zhang-Suen
        // delete masks and output pass run on the vector layer.
        let (result, backend) = crate::telemetry::tally_route(
            CvBackendKind::ScalarSpecialized,
            crate::telemetry::pixel_count(descriptor.width, descriptor.height),
            || match self.config.algorithm {
                SkeletonizeAlgorithm::IterativeMorphology => self.apply_iterative_morphology(args),
                SkeletonizeAlgorithm::ZhangSuenThinning => self.apply_zhang_suen(args),
            },
        );
        self.metrics.select_backend(backend);
        if let Ok(stats) = result {
            stats.executor.record_into(&mut self.metrics);
            let pixels = u64::from(descriptor.width).saturating_mul(u64::from(descriptor.height));
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(
                visible_frame_bytes(descriptor.width, descriptor.height, FrameFormatClass::Luma8)
                    .unwrap_or(0) as u64,
                visible_frame_bytes(
                    dst_descriptor.width,
                    dst_descriptor.height,
                    FrameFormatClass::Luma8,
                )
                .unwrap_or(0) as u64,
            );
            self.metrics
                .record_scratch_high_water(self.scratch_capacity_bytes());
            self.metrics.record_iteration_activity(
                stats.iterations,
                stats.active_pixels,
                stats.skipped_rows,
                stats.changed_pixels,
            );
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }

    fn apply_iterative_morphology(
        &mut self,
        args: MorphologyArgs<'_>,
    ) -> EidosResult<SkeletonizeStats> {
        const DEFAULT_BOUNDED_EROSION_START: usize = 8;
        const SPARSE_BOUNDED_EROSION_START: usize = 0;

        validate_mask_dst(args.src)?;
        validate_mask_dst(args.dst)?;
        validate_same_dimensions(args.src.as_frame(), args.dst.as_frame())?;
        validate_no_alias_if_required(args.src.as_frame(), args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        zero_mask(args.dst)?;
        match mask_occupancy(args.src)? {
            MaskOccupancy::Empty => return Ok(SkeletonizeStats::default()),
            MaskOccupancy::Full => {
                write_full_rect_iterative_morphology_skeleton(args.dst)?;
                return Ok(SkeletonizeStats::default());
            }
            MaskOccupancy::Mixed => {}
        }
        ensure_reusable_mask_like(args.src, &mut self.eroded)?;
        copy_mask(args.src, self.eroded.as_mut().expect("eroded"))?;
        ensure_reusable_mask_like(args.src, &mut self.next)?;
        zero_mask(self.next.as_mut().expect("next"))?;
        let mut current_bounds = mask_foreground_bounds(self.eroded.as_ref().expect("eroded"))?;
        let frame_pixels = args
            .src
            .as_frame()
            .descriptor()
            .width
            .saturating_mul(args.src.as_frame().descriptor().height);
        let frame_pixels = usize::try_from(frame_pixels).unwrap_or(usize::MAX);
        let bounded_erosion_start = current_bounds
            .filter(|bounds| bounds.area().saturating_mul(2) < frame_pixels)
            .map(|_| SPARSE_BOUNDED_EROSION_START)
            .unwrap_or(DEFAULT_BOUNDED_EROSION_START);
        let mut next_dirty_bounds = None;
        let mut iteration = 0usize;
        let mut stats = SkeletonizeStats::default();
        let height = args.src.as_frame().plane_shape(0)?.height as u64;
        while let Some(mut bounds) = current_bounds {
            let eroded = self.eroded.as_ref().expect("eroded");
            let next = self.next.as_mut().expect("next");
            if iteration == bounded_erosion_start {
                current_bounds = mask_foreground_bounds(eroded)?;
                let Some(refreshed_bounds) = current_bounds else {
                    break;
                };
                bounds = refreshed_bounds;
            }
            if iteration < bounded_erosion_start {
                stats.active_pixels = stats.active_pixels.saturating_add(frame_pixels as u64);
                current_bounds =
                    skeleton_erode_rect3x3_full_has_any(eroded, next, &mut stats.executor)?
                        .then_some(bounds);
                skeleton_accumulate_eroded_minus_dilated_full(
                    args.dst,
                    eroded,
                    next,
                    &mut stats.executor,
                )?;
            } else {
                stats.active_pixels = stats.active_pixels.saturating_add(bounds.area() as u64);
                stats.skipped_rows = stats
                    .skipped_rows
                    .saturating_add(height.saturating_sub(bounds.height() as u64));
                current_bounds = skeleton_erode_rect3x3_bounded(
                    eroded,
                    next,
                    bounds,
                    next_dirty_bounds,
                    &mut stats.executor,
                )?;
                skeleton_accumulate_eroded_minus_dilated_bounded(
                    args.dst,
                    eroded,
                    next,
                    bounds,
                    &mut stats.executor,
                )?;
            }
            core::mem::swap(&mut self.eroded, &mut self.next);
            next_dirty_bounds = Some(bounds);
            iteration += 1;
            stats.iterations = stats.iterations.saturating_add(1);
        }
        Ok(stats)
    }

    fn apply_zhang_suen(&mut self, args: MorphologyArgs<'_>) -> EidosResult<SkeletonizeStats> {
        validate_mask_dst(args.src)?;
        validate_mask_dst(args.dst)?;
        validate_same_dimensions(args.src.as_frame(), args.dst.as_frame())?;
        validate_no_alias_if_required(args.src.as_frame(), args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        zhang_suen_thinning(
            args.src,
            args.dst,
            ZhangSuenThinningWork {
                current: &mut self.zhang_suen_current,
                marks_u16: &mut self.zhang_suen_marks_u16,
                marks_u32: &mut self.zhang_suen_marks_u32,
                scans: ZhangSuenScanWork {
                    scan_a: &mut self.zhang_suen_scan_a,
                    scan_b: &mut self.zhang_suen_scan_b,
                    active_a: &mut self.zhang_suen_active_a,
                    active_b: &mut self.zhang_suen_active_b,
                    scan_c: &mut self.zhang_suen_scan_c,
                    active_c: &mut self.zhang_suen_active_c,
                    deletes: &mut self.zhang_suen_deletes,
                    plane: &mut self.zhang_suen_plane,
                    row_marks: &mut self.zhang_suen_row_marks,
                },
            },
        )
    }
}

fn mask_storage_bytes(mask: Option<&MaskFrame>) -> usize {
    mask.and_then(|mask| mask.as_frame().planes().pop())
        .map(|plane| plane.data().len())
        .unwrap_or(0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MaskOccupancy {
    Empty,
    Full,
    Mixed,
}

fn mask_occupancy(mask: &MaskFrame) -> EidosResult<MaskOccupancy> {
    let width = mask.as_frame().plane_shape(0)?.width;
    let rows = mask.as_frame().visible_rows(0)?;
    let mut has_foreground = false;
    let mut has_background = false;
    for y in 0..rows.len() {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "skeleton source row is outside mask data",
        })?;
        let data = &row.data()[..width];
        if data.is_empty() {
            continue;
        }
        if data[0] == 0 {
            has_background = true;
            if !has_foreground && !eidos_frame::row_all_zero_u8(data, width) {
                has_foreground = true;
            }
        } else {
            has_foreground = true;
            if !has_background && !eidos_frame::row_all_nonzero_u8(data, width) {
                has_background = true;
            }
        }
        if has_foreground && has_background {
            return Ok(MaskOccupancy::Mixed);
        }
    }
    Ok(if has_foreground {
        MaskOccupancy::Full
    } else {
        MaskOccupancy::Empty
    })
}

fn write_full_rect_iterative_morphology_skeleton(dst: &mut MaskFrame) -> EidosResult<()> {
    let shape = dst.as_frame().plane_shape(0)?;
    let width = shape.width;
    let height = shape.height;
    if width == 0 || height == 0 {
        return Ok(());
    }
    let inset = ((width - 1) / 2).min((height - 1) / 2);
    let x0 = inset;
    let x1 = width - 1 - inset;
    let y0 = inset;
    let y1 = height - 1 - inset;
    let mut rows = dst.as_frame_mut().visible_rows_mut(0)?;
    rows.for_each_row_mut(|y, mut row| {
        if y >= y0 && y <= y1 {
            row.data()[x0..=x1].fill(255);
        }
    });
    Ok(())
}

fn ensure_reusable_mask_like(src: &MaskFrame, slot: &mut Option<MaskFrame>) -> EidosResult<()> {
    let src_descriptor = src.as_frame().descriptor();
    let reuse = slot
        .as_ref()
        .map(|mask| {
            let descriptor = mask.as_frame().descriptor();
            // The slot is always the R8 mask `allocate_mask_like` makes, so
            // only the size can differ; comparing the fourcc too
            // reallocated it on every call for any other mask format.
            descriptor.width == src_descriptor.width && descriptor.height == src_descriptor.height
        })
        .unwrap_or(false);
    if !reuse {
        *slot = Some(allocate_mask_like(eidos_frame::AllocateMaskLike {
            src: src.as_frame().into(),
            timestamp: src.as_frame().timestamp_ns(),
            stride_alignment: None,
            plane_alignment: None,
        })?);
    }
    if let Some(mask) = slot.as_mut() {
        let mut entry = *mask.as_frame().entry();
        entry.timestamp_ns = src.as_frame().timestamp_ns();
        mask.as_frame_mut()
            .set_entry(entry)
            .map_err(|_| EidosError::FrameNotWritable {
                mutability: eidos_core::FrameMutability::ReadOnly,
            })?;
    }
    Ok(())
}

impl Default for Skeletonize {
    fn default() -> Self {
        Self::new()
    }
}

impl CvInstrumentedOp for Skeletonize {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::MaskSkeletonize
    }

    fn metrics_level(&self) -> CvMetricsLevel {
        self.metrics.level()
    }

    fn set_metrics_level(&mut self, level: CvMetricsLevel) {
        self.metrics.set_level(level);
    }

    fn path_policy(&self) -> CvPathPolicy {
        self.metrics.path_policy()
    }

    fn set_path_policy(&mut self, policy: CvPathPolicy) {
        self.metrics.set_path_policy(policy);
    }

    fn metrics(&self) -> &CvOperationMetrics {
        self.metrics.metrics()
    }

    fn reset_metrics(&mut self) {
        self.metrics.reset();
    }
}
