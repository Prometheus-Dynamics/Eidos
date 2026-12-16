use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl ConnectedComponents {
    pub fn new() -> Self {
        Self {
            labels: Vec::new(),
            queue: Vec::new(),
            runs: Vec::new(),
            previous_runs: Vec::new(),
            current_runs: Vec::new(),
            compact_previous_runs: Vec::new(),
            compact_current_runs: Vec::new(),
            parent_labels: Vec::new(),
            compact_parent_labels: Vec::new(),
            final_labels: Vec::new(),
            filter_label_marks: Vec::new(),
            top_component_scratch: Vec::new(),
            provisional_components: Vec::new(),
            filter_generation: 0,
            components: Components::default(),
            width: 0,
            height: 0,
            origin_x: 0,
            origin_y: 0,
            connectivity: Connectivity::Four,
            algorithm: ConnectedComponentsAlgorithm::RunLength,
            diagnostics: ConnectedComponentsDiagnostics::default(),
            scan_backend: eidos_core::CvBackendKind::ScalarSpecialized,
            metrics: eidos_core::CvMetricsState::new(
                eidos_core::CvOperationId::MaskConnectedComponents,
            ),
        }
    }

    pub fn supported_paths() -> &'static [eidos_core::CvPathDeclaration] {
        CONNECTED_COMPONENTS_PATHS
    }

    /// Times one labeling call over a `region` of `mask` and records its
    /// backend: the row run-scan's when a RunLength scan ran, otherwise the
    /// scalar Block2x2, decision-tree or flood-fill kernel.
    pub(in crate::components) fn measure_labeling(
        &mut self,
        mask: &eidos_core::MaskFrame,
        region: Option<eidos_frame::FrameRoi>,
        label: impl FnOnce(&mut Self) -> EidosResult<()>,
    ) -> EidosResult<&Components> {
        let descriptor = mask.as_frame().descriptor();
        let roi_dimensions = region.map(|roi| eidos_core::CvDimensions {
            width: roi.width,
            height: roi.height,
        });
        let timer = self.metrics.begin(
            descriptor.fourcc,
            descriptor.fourcc,
            eidos_core::CvDimensions::from(&descriptor),
            roi_dimensions,
        );
        self.scan_backend = eidos_core::CvBackendKind::ScalarSpecialized;
        let result = label(self);
        if result.is_ok() {
            let (width, height) = region.map_or((descriptor.width, descriptor.height), |roi| {
                (roi.width, roi.height)
            });
            let pixels = crate::telemetry::pixel_count(width, height);
            self.metrics
                .record_run(crate::telemetry::mask_run(self.scan_backend, pixels, 0));
        }
        self.metrics.finish(timer);
        result.map(|()| &self.components)
    }

    /// Labels a full mask with the configured algorithm, writing the label
    /// image where the algorithm produces one.
    fn label_mask(&mut self, mask: &eidos_core::MaskFrame) -> EidosResult<()> {
        let (rows, width, height) = full_mask_rows(mask)?;
        match self.algorithm {
            ConnectedComponentsAlgorithm::RunLength => {
                self.apply_run_length_rows(&rows, width, height, 0, 0)?
            }
            ConnectedComponentsAlgorithm::Block2x2RunLength => {
                self.apply_block2x2_run_length_rows(&rows, width, height, 0, 0)?
            }
            ConnectedComponentsAlgorithm::BlockDecisionTree => {
                self.apply_block_decision_tree_rows(&rows, width, height, 0, 0)?
            }
            ConnectedComponentsAlgorithm::FloodFill => {
                self.apply_flood_fill_rows(&rows, width, height, 0, 0)?
            }
        };
        Ok(())
    }

    /// Labels a full mask with the configured algorithm without a label image.
    fn label_mask_without_label_image(&mut self, mask: &eidos_core::MaskFrame) -> EidosResult<()> {
        // The read bracket stays open here; the labelling passes run out of
        // line on the rows' `Copy` view, so the bracket's guard (dropped on
        // every return) is not live in their loops.
        let (guard, width, height) = full_mask_rows(mask)?;
        self.label_rows_without_label_image(guard.slice(), width, height)
    }

    /// [`Self::label_mask_without_label_image`] over the mask's rows.
    #[inline(never)]
    fn label_rows_without_label_image(
        &mut self,
        rows: eidos_core::RowSlice<'_>,
        width: usize,
        height: usize,
    ) -> EidosResult<()> {
        match self.algorithm {
            ConnectedComponentsAlgorithm::RunLength => {
                self.apply_run_length_rows_without_label_image_online(&rows, width, height, 0, 0)?
            }
            ConnectedComponentsAlgorithm::Block2x2RunLength => self
                .apply_block2x2_run_length_rows_with_label_policy(
                    &rows, width, height, 0, 0, false,
                )?,
            ConnectedComponentsAlgorithm::BlockDecisionTree => {
                self.apply_block_decision_tree_rows(&rows, width, height, 0, 0)?
            }
            ConnectedComponentsAlgorithm::FloodFill => {
                self.apply_flood_fill_rows(&rows, width, height, 0, 0)?
            }
        };
        Ok(())
    }

    pub fn with_connectivity(connectivity: Connectivity) -> Self {
        Self {
            connectivity,
            ..Self::new()
        }
    }

    pub fn with_algorithm(algorithm: ConnectedComponentsAlgorithm) -> Self {
        Self {
            algorithm,
            ..Self::new()
        }
    }

    pub fn with_algorithm_and_connectivity(
        algorithm: ConnectedComponentsAlgorithm,
        connectivity: Connectivity,
    ) -> Self {
        Self {
            algorithm,
            connectivity,
            ..Self::new()
        }
    }

    pub fn algorithm(&self) -> ConnectedComponentsAlgorithm {
        self.algorithm
    }

    pub fn connectivity(&self) -> Connectivity {
        self.connectivity
    }

    pub fn set_connectivity(&mut self, connectivity: Connectivity) {
        self.connectivity = connectivity;
    }

    pub fn label_image_format(&self) -> LabelImageFormat {
        LabelImageFormat {
            storage: LabelStorage::U32,
        }
    }

    pub fn label_image(&self) -> LabelImage {
        let mut image = LabelImage::default();
        self.label_image_into(&mut image);
        image
    }

    pub fn label_image_into(&self, image: &mut LabelImage) {
        image.width = self.width as u32;
        image.height = self.height as u32;
        image.labels.clear();
        if image.labels.capacity() < self.labels.len() {
            image.labels.reserve(self.labels.len());
        }
        image.labels.extend_from_slice(&self.labels);
    }

    pub fn diagnostics(&self) -> ConnectedComponentsDiagnostics {
        self.diagnostics
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.label_capacity_bytes()
            .saturating_add(self.retained_workspace_capacity_bytes())
    }

    pub fn label_capacity_bytes(&self) -> usize {
        self.labels.capacity().saturating_mul(size_of::<u32>())
    }

    pub fn retained_workspace_capacity_bytes(&self) -> usize {
        self.queue
            .capacity()
            .saturating_mul(size_of::<usize>())
            .saturating_add(
                self.runs
                    .capacity()
                    .saturating_mul(size_of::<ComponentRun>()),
            )
            .saturating_add(
                self.previous_runs
                    .capacity()
                    .saturating_mul(size_of::<ComponentRun>()),
            )
            .saturating_add(
                self.current_runs
                    .capacity()
                    .saturating_mul(size_of::<ComponentRun>()),
            )
            .saturating_add(
                self.compact_previous_runs
                    .capacity()
                    .saturating_mul(size_of::<CompactComponentRun>()),
            )
            .saturating_add(
                self.compact_current_runs
                    .capacity()
                    .saturating_mul(size_of::<CompactComponentRun>()),
            )
            .saturating_add(
                self.parent_labels
                    .capacity()
                    .saturating_mul(size_of::<u32>()),
            )
            .saturating_add(
                self.compact_parent_labels
                    .capacity()
                    .saturating_mul(size_of::<u16>()),
            )
            .saturating_add(
                self.final_labels
                    .capacity()
                    .saturating_mul(size_of::<u32>()),
            )
            .saturating_add(
                self.filter_label_marks
                    .capacity()
                    .saturating_mul(size_of::<u32>()),
            )
            .saturating_add(
                self.top_component_scratch
                    .capacity()
                    .saturating_mul(size_of::<Component>()),
            )
            .saturating_add(
                self.provisional_components
                    .capacity()
                    .saturating_mul(size_of::<ProvisionalComponent>()),
            )
            .saturating_add(
                self.components
                    .items
                    .capacity()
                    .saturating_mul(size_of::<Component>()),
            )
    }

    /// Drop reusable internal workspace while keeping the current component output.
    ///
    /// This is intended for memory-sensitive pipelines that prefer returning
    /// capacity to the allocator after a pass over avoiding allocation on the
    /// next pass.
    pub fn release_retained_workspace(&mut self) {
        self.labels = Vec::new();
        self.queue = Vec::new();
        self.runs = Vec::new();
        self.previous_runs = Vec::new();
        self.current_runs = Vec::new();
        self.compact_previous_runs = Vec::new();
        self.compact_current_runs = Vec::new();
        self.parent_labels = Vec::new();
        self.compact_parent_labels = Vec::new();
        self.final_labels = Vec::new();
        self.filter_label_marks = Vec::new();
        self.top_component_scratch = Vec::new();
        self.provisional_components = Vec::new();
    }

    /// Move the current component output out of the workspace.
    pub fn take_components(&mut self) -> Components {
        core::mem::take(&mut self.components)
    }

    /// Move component output out, then drop all retained reusable workspace.
    pub fn take_components_and_release_retained_workspace(&mut self) -> Components {
        let components = self.take_components();
        self.release_retained_workspace();
        components
    }

    pub fn components(&self) -> &Components {
        &self.components
    }

    pub fn run_spans(&self) -> impl Iterator<Item = ComponentRunSpan> + '_ {
        self.runs.iter().filter_map(|run| {
            let y = run.y as usize;
            let start_x = run.start_x as usize;
            let label = self
                .labels
                .get(y.checked_mul(self.width)?.checked_add(start_x)?)
                .copied()?;
            if label == 0 {
                return None;
            }
            Some(ComponentRunSpan {
                y: self.origin_y.saturating_add(run.y as u32),
                start_x: self.origin_x.saturating_add(run.start_x as u32),
                end_x: self.origin_x.saturating_add(run.end_x as u32),
                label,
            })
        })
    }

    pub fn apply(&mut self, args: ConnectedComponentsArgs<'_>) -> EidosResult<&Components> {
        self.measure_labeling(args.mask, None, |this| this.label_mask(args.mask))
    }

    pub fn apply_roi(&mut self, args: ConnectedComponentsRoiArgs<'_>) -> EidosResult<&Components> {
        self.measure_labeling(args.mask, Some(args.roi), |this| {
            let (mask_rows, width, height, x_offset, y_offset) =
                component_roi_rows(args.mask, args.roi)?;
            match this.algorithm {
                ConnectedComponentsAlgorithm::RunLength => {
                    this.apply_run_length_rows(&mask_rows, width, height, x_offset, y_offset)?
                }
                ConnectedComponentsAlgorithm::Block2x2RunLength => this
                    .apply_block2x2_run_length_rows(
                        &mask_rows, width, height, x_offset, y_offset,
                    )?,
                ConnectedComponentsAlgorithm::BlockDecisionTree => this
                    .apply_block_decision_tree_rows(
                        &mask_rows, width, height, x_offset, y_offset,
                    )?,
                ConnectedComponentsAlgorithm::FloodFill => {
                    this.apply_flood_fill_rows(&mask_rows, width, height, x_offset, y_offset)?
                }
            };
            Ok(())
        })
    }

    pub fn apply_run_length(
        &mut self,
        args: ConnectedComponentsArgs<'_>,
    ) -> EidosResult<&Components> {
        self.measure_labeling(args.mask, None, |this| {
            let (rows, width, height) = full_mask_rows(args.mask)?;
            this.apply_run_length_rows(&rows, width, height, 0, 0)?;
            Ok(())
        })
    }

    pub fn apply_run_image(&mut self, runs: &RunImage) -> EidosResult<&Components> {
        self.apply_run_image_with_label_policy(runs, true)
    }

    pub fn apply_run_image_without_label_image(
        &mut self,
        runs: &RunImage,
    ) -> EidosResult<&Components> {
        self.apply_run_image_with_label_policy(runs, false)
    }

    pub fn apply_run_image_without_label_image_with_component_filter(
        &mut self,
        runs: &RunImage,
        filter: ComponentFilterConfig,
    ) -> EidosResult<&Components> {
        self.apply_run_image_without_label_image_online_with_filter(runs, Some(filter))
    }

    pub fn apply_sorted_binary_runs_without_label_image_with_component_filter<I>(
        &mut self,
        width: u32,
        height: u32,
        runs: I,
        run_count_hint: usize,
        filter: ComponentFilterConfig,
    ) -> EidosResult<&Components>
    where
        I: IntoIterator<Item = BinaryRun>,
    {
        self.apply_sorted_binary_runs_without_label_image_online_with_filter(
            width as usize,
            height as usize,
            runs,
            run_count_hint,
            Some(filter),
        )
    }

    pub fn apply_compact_run_image_without_label_image_with_component_filter(
        &mut self,
        runs: &CompactRunImage,
        filter: ComponentFilterConfig,
    ) -> EidosResult<&Components> {
        self.apply_compact_run_image_without_label_image_online_with_filter(runs, Some(filter))
    }

    pub fn apply_compact_run_bands_without_label_image_with_component_filter<'a, I>(
        &mut self,
        width: u32,
        height: u32,
        bands: I,
        run_count_hint: usize,
        filter: ComponentFilterConfig,
    ) -> EidosResult<&Components>
    where
        I: IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        self.apply_compact_run_bands_without_label_image_online_with_filter(
            width as usize,
            height as usize,
            bands,
            run_count_hint,
            Some(filter),
        )
    }

    #[cfg(feature = "rayon")]
    pub fn apply_compact_run_bands_parallel_without_label_image_with_component_filter<'a, I>(
        &mut self,
        width: u32,
        height: u32,
        bands: I,
        run_count_hint: usize,
        filter: ComponentFilterConfig,
        workers: &mut [ConnectedComponents],
    ) -> EidosResult<&Components>
    where
        I: IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        self.apply_compact_run_bands_parallel_without_label_image_online_with_filter(
            width as usize,
            height as usize,
            bands,
            run_count_hint,
            Some(filter),
            workers,
        )
    }

    pub fn apply_bitmask_without_label_image_with_component_filter(
        &mut self,
        bitmask: &BitMaskImage,
        filter: ComponentFilterConfig,
    ) -> EidosResult<&Components> {
        self.apply_bitmask_without_label_image_online_with_filter::<false, true, false, false, false>(
            bitmask,
            Some(filter),
            0,
            0,
            None,
            None,
            None,
            None,
        )
    }

    pub fn apply_bitmask_without_label_image_with_component_filter_and_run_merge_gap(
        &mut self,
        bitmask: &BitMaskImage,
        filter: ComponentFilterConfig,
        run_merge_gap: usize,
    ) -> EidosResult<&Components> {
        self.apply_bitmask_without_label_image_online_with_filter::<false, true, false, false, false>(
            bitmask,
            Some(filter),
            run_merge_gap,
            0,
            None,
            None,
            None,
            None,
        )
    }

    pub fn apply_bitmask_without_label_image_with_component_filter_run_merge_gap_and_runs(
        &mut self,
        bitmask: &BitMaskImage,
        filter: ComponentFilterConfig,
        run_merge_gap: usize,
        runs: &mut Vec<crate::ComponentRunRecord>,
        row_offsets: &mut Vec<usize>,
        parent: &mut Vec<usize>,
    ) -> EidosResult<&Components> {
        self.apply_bitmask_without_label_image_online_with_filter::<true, true, false, false, false>(
            bitmask,
            Some(filter),
            run_merge_gap,
            0,
            Some(runs),
            Some(row_offsets),
            Some(parent),
            None,
        )
    }

    pub fn apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only(
        &mut self,
        bitmask: &BitMaskImage,
        run_merge_gap: usize,
        runs: &mut Vec<crate::ComponentRunRecord>,
        row_offsets: &mut Vec<usize>,
        parent: &mut Vec<usize>,
    ) -> EidosResult<&Components> {
        self.apply_bitmask_without_label_image_online_with_filter::<true, false, false, false, false>(
            bitmask,
            None,
            run_merge_gap,
            0,
            Some(runs),
            Some(row_offsets),
            Some(parent),
            None,
        )
    }

    pub fn apply_bitmask_with_y_offset_run_merge_gap_and_runs_labels_only(
        &mut self,
        bitmask: &BitMaskImage,
        output_y_offset: usize,
        run_merge_gap: usize,
        runs: &mut Vec<crate::ComponentRunRecord>,
        row_offsets: &mut Vec<usize>,
        parent: &mut Vec<usize>,
    ) -> EidosResult<&Components> {
        self.apply_bitmask_without_label_image_online_with_filter::<true, false, false, false, false>(
            bitmask,
            None,
            run_merge_gap,
            output_y_offset,
            Some(runs),
            Some(row_offsets),
            Some(parent),
            None,
        )
    }

    pub fn apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only_with_root_areas(
        &mut self,
        bitmask: &BitMaskImage,
        run_merge_gap: usize,
        runs: &mut Vec<crate::ComponentRunRecord>,
        row_offsets: &mut Vec<usize>,
        parent: &mut Vec<usize>,
        root_areas: &mut Vec<usize>,
    ) -> EidosResult<&Components> {
        self.apply_bitmask_without_label_image_online_with_filter::<true, false, true, false, false>(
            bitmask,
            None,
            run_merge_gap,
            0,
            Some(runs),
            Some(row_offsets),
            Some(parent),
            Some(root_areas),
        )
    }

    pub fn apply_bitmask_with_y_offset_run_merge_gap_and_runs_labels_only_with_root_areas(
        &mut self,
        bitmask: &BitMaskImage,
        output_y_offset: usize,
        run_merge_gap: usize,
        runs: &mut Vec<crate::ComponentRunRecord>,
        row_offsets: &mut Vec<usize>,
        parent: &mut Vec<usize>,
        root_areas: &mut Vec<usize>,
    ) -> EidosResult<&Components> {
        self.apply_bitmask_without_label_image_online_with_filter::<true, false, true, false, false>(
            bitmask,
            None,
            run_merge_gap,
            output_y_offset,
            Some(runs),
            Some(row_offsets),
            Some(parent),
            Some(root_areas),
        )
    }

    pub fn apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only_with_birth_area_slots(
        &mut self,
        bitmask: &BitMaskImage,
        run_merge_gap: usize,
        runs: &mut Vec<crate::ComponentRunRecord>,
        row_offsets: &mut Vec<usize>,
        parent: &mut Vec<usize>,
        root_areas: &mut Vec<usize>,
    ) -> EidosResult<&Components> {
        self.apply_bitmask_without_label_image_online_with_filter::<true, false, true, false, true>(
            bitmask,
            None,
            run_merge_gap,
            0,
            Some(runs),
            Some(row_offsets),
            Some(parent),
            Some(root_areas),
        )
    }

    pub fn apply_bitmask_with_y_offset_run_merge_gap_and_runs_labels_only_with_birth_area_slots(
        &mut self,
        bitmask: &BitMaskImage,
        output_y_offset: usize,
        run_merge_gap: usize,
        runs: &mut Vec<crate::ComponentRunRecord>,
        row_offsets: &mut Vec<usize>,
        parent: &mut Vec<usize>,
        root_areas: &mut Vec<usize>,
    ) -> EidosResult<&Components> {
        self.apply_bitmask_without_label_image_online_with_filter::<true, false, true, false, true>(
            bitmask,
            None,
            run_merge_gap,
            output_y_offset,
            Some(runs),
            Some(row_offsets),
            Some(parent),
            Some(root_areas),
        )
    }

    pub fn apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only_with_union_aware_root_areas(
        &mut self,
        bitmask: &BitMaskImage,
        run_merge_gap: usize,
        runs: &mut Vec<crate::ComponentRunRecord>,
        row_offsets: &mut Vec<usize>,
        parent: &mut Vec<usize>,
        root_areas: &mut Vec<usize>,
    ) -> EidosResult<&Components> {
        self.apply_bitmask_without_label_image_online_with_filter::<true, false, true, true, false>(
            bitmask,
            None,
            run_merge_gap,
            0,
            Some(runs),
            Some(row_offsets),
            Some(parent),
            Some(root_areas),
        )
    }

    pub fn apply_bitmask_with_y_offset_run_merge_gap_and_runs_labels_only_with_union_aware_root_areas(
        &mut self,
        bitmask: &BitMaskImage,
        output_y_offset: usize,
        run_merge_gap: usize,
        runs: &mut Vec<crate::ComponentRunRecord>,
        row_offsets: &mut Vec<usize>,
        parent: &mut Vec<usize>,
        root_areas: &mut Vec<usize>,
    ) -> EidosResult<&Components> {
        self.apply_bitmask_without_label_image_online_with_filter::<true, false, true, true, false>(
            bitmask,
            None,
            run_merge_gap,
            output_y_offset,
            Some(runs),
            Some(row_offsets),
            Some(parent),
            Some(root_areas),
        )
    }

    /// Labels a local packed-mask band and retires closed roots below `min_area`
    /// before publishing its run/label tables.
    ///
    /// Roots touching `pinned_boundary` are retained regardless of local area so
    /// a later range join can account for components crossing the split.
    pub fn apply_bitmask_with_y_offset_run_merge_gap_and_runs_labels_only_with_early_retirement(
        &mut self,
        bitmask: &BitMaskImage,
        output_y_offset: usize,
        run_merge_gap: usize,
        min_area: usize,
        pinned_boundary: BitmaskCclRetireBoundary,
        runs: &mut Vec<crate::ComponentRunRecord>,
        row_offsets: &mut Vec<usize>,
        parent: &mut Vec<usize>,
        root_areas: &mut Vec<usize>,
    ) -> EidosResult<&Components> {
        self.apply_bitmask_without_label_image_online_with_filter::<true, false, true, true, false>(
            bitmask,
            None,
            run_merge_gap,
            output_y_offset,
            Some(runs),
            Some(row_offsets),
            Some(parent),
            Some(root_areas),
        )?;
        compact_early_retired_bitmask_band_export(
            runs,
            row_offsets,
            parent,
            root_areas,
            min_area,
            pinned_boundary,
        );
        Ok(&self.components)
    }

    #[cfg(test)]
    pub(crate) fn apply_run_length_without_label_image(
        &mut self,
        args: ConnectedComponentsArgs<'_>,
    ) -> EidosResult<&Components> {
        self.apply_without_label_image(args)
    }

    pub(crate) fn apply_run_length_retained_runs_without_label_image(
        &mut self,
        args: ConnectedComponentsArgs<'_>,
    ) -> EidosResult<&Components> {
        validate_mask_dst(args.mask)?;
        // The read bracket stays open here; the labelling runs out of line on
        // the rows' `Copy` view (see `label_rows_without_label_image`).
        let guard = args.mask.as_frame().visible_rows(0)?;
        self.label_retained_runs(guard.slice())
    }

    /// [`Self::apply_run_length_retained_runs_without_label_image`] over the mask's rows.
    #[inline(never)]
    fn label_retained_runs(&mut self, rows: eidos_core::RowSlice<'_>) -> EidosResult<&Components> {
        let (width, height) = (rows.row_bytes(), rows.len());
        self.apply_run_length_rows_with_label_policy(&rows, width, height, 0, 0, false)
    }

    pub fn apply_block2x2_run_length(
        &mut self,
        args: ConnectedComponentsArgs<'_>,
    ) -> EidosResult<&Components> {
        self.measure_labeling(args.mask, None, |this| {
            let (rows, width, height) = full_mask_rows(args.mask)?;
            this.apply_block2x2_run_length_rows(&rows, width, height, 0, 0)?;
            Ok(())
        })
    }

    pub fn apply_block2x2_run_length_without_label_image(
        &mut self,
        args: ConnectedComponentsArgs<'_>,
    ) -> EidosResult<&Components> {
        self.measure_labeling(args.mask, None, |this| {
            let (rows, width, height) = full_mask_rows(args.mask)?;
            this.apply_block2x2_run_length_rows_with_label_policy(
                &rows, width, height, 0, 0, false,
            )?;
            Ok(())
        })
    }

    pub fn apply_block_decision_tree(
        &mut self,
        args: ConnectedComponentsArgs<'_>,
    ) -> EidosResult<&Components> {
        self.measure_labeling(args.mask, None, |this| {
            let (rows, width, height) = full_mask_rows(args.mask)?;
            this.apply_block_decision_tree_rows(&rows, width, height, 0, 0)?;
            Ok(())
        })
    }

    pub fn apply_without_label_image(
        &mut self,
        args: ConnectedComponentsArgs<'_>,
    ) -> EidosResult<&Components> {
        self.measure_labeling(args.mask, None, |this| {
            this.label_mask_without_label_image(args.mask)
        })
    }

    pub fn apply_without_label_image_with_component_filter(
        &mut self,
        args: ConnectedComponentsArgs<'_>,
        filter: ComponentFilterConfig,
    ) -> EidosResult<&Components> {
        self.measure_labeling(args.mask, None, |this| {
            if this.algorithm == ConnectedComponentsAlgorithm::RunLength {
                let (rows, width, height) = full_mask_rows(args.mask)?;
                this.apply_run_length_rows_without_label_image_online_with_filter(
                    &rows,
                    width,
                    height,
                    0,
                    0,
                    Some(filter),
                )?;
                return Ok(());
            }
            this.label_mask_without_label_image(args.mask)?;
            this.components
                .items
                .retain(|component| component_matches_filter(*component, filter));
            Ok(())
        })
    }

    pub fn apply_run_length_banded_without_label_image(
        &mut self,
        args: ConnectedComponentsArgs<'_>,
        requested_bands: usize,
    ) -> EidosResult<&Components> {
        self.apply_run_length_banded_without_label_image_with_component_filter(
            args,
            requested_bands,
            None,
        )
    }

    pub fn labels(&self) -> &[u32] {
        &self.labels
    }

    pub fn filter_mask(
        &mut self,
        config: ComponentFilterConfig,
        args: ComponentFilterArgs<'_>,
    ) -> EidosResult<()> {
        validate_mask_dst(args.mask)?;
        validate_writable(args.mask.as_frame_mut())?;

        let mut rows = args.mask.as_frame_mut().visible_rows_mut(0)?;
        let width = rows.row_bytes();
        let height = rows.len();
        let pixels = width
            .checked_mul(height)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "component filter label buffer size overflowed",
            })?;
        if self.labels.len() != pixels {
            return Err(EidosError::IncompatibleFrames {
                reason: "component labels do not match mask shape",
            });
        }

        let max_label = self.max_component_label();
        self.prepare_filter_marks(max_label);
        let generation = self.filter_generation;
        for component in self.components.items.iter().copied() {
            if component_matches_filter(component, config)
                && let Some(mark) = self.filter_label_marks.get_mut(component.label as usize)
            {
                *mark = generation;
            }
        }

        rows.for_each_row_mut(|y, mut row| {
            for (x, pixel) in row.data().iter_mut().enumerate().take(width) {
                let label = self.labels[y * width + x] as usize;
                if label == 0 || self.filter_label_marks.get(label).copied() != Some(generation) {
                    *pixel = 0;
                }
            }
        });
        Ok(())
    }

    pub fn keep_labels(
        &mut self,
        labels: &[u32],
        args: ComponentFilterArgs<'_>,
    ) -> EidosResult<()> {
        self.filter_mask_by_label_set(labels, true, args)
    }

    pub fn remove_labels(
        &mut self,
        labels: &[u32],
        args: ComponentFilterArgs<'_>,
    ) -> EidosResult<()> {
        self.filter_mask_by_label_set(labels, false, args)
    }

    pub(crate) fn remove_run_spans_by_area_at_most(
        &mut self,
        max_area: u32,
        args: ComponentFilterArgs<'_>,
    ) -> EidosResult<()> {
        validate_mask_dst(args.mask)?;
        validate_writable(args.mask.as_frame_mut())?;
        let shape = args.mask.as_frame().plane_shape(0)?;
        if self.width != shape.width || self.height != shape.height {
            return Err(EidosError::IncompatibleFrames {
                reason: "component runs do not match mask shape",
            });
        }
        let mutability = args.mask.as_frame().mutability();
        let mut write = args
            .mask
            .as_frame_mut()
            .write()
            .ok_or(EidosError::FrameNotWritable { mutability })?;
        let plane = write.plane(0).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "component run area filter mask has no writable plane",
        })?;
        let stride = plane.stride;
        let data = plane.data;
        for run in self.runs.iter().copied() {
            let root = find_label(&mut self.parent_labels, run.label) as usize;
            let label = self.final_labels.get(root).copied().unwrap_or(0);
            let remove = label == 0
                || self
                    .components
                    .items
                    .get(label.saturating_sub(1) as usize)
                    .map(|component| component.area <= max_area)
                    .unwrap_or(false);
            if remove {
                let row_start = run.y as usize * stride;
                data[row_start + run.start_x as usize..=row_start + run.end_x as usize].fill(0);
            }
        }
        Ok(())
    }

    pub fn keep_top_n_by_area(
        &mut self,
        n: usize,
        args: ComponentFilterArgs<'_>,
    ) -> EidosResult<()> {
        validate_mask_dst(args.mask)?;
        validate_writable(args.mask.as_frame_mut())?;
        let rows = args.mask.as_frame_mut().visible_rows_mut(0)?;
        let width = rows.row_bytes();
        let height = rows.len();
        self.ensure_label_shape(width, height)?;
        self.mark_top_n_labels(n);
        let generation = self.filter_generation;
        self.apply_filter_marks_to_rows(rows, width, true, generation);
        Ok(())
    }

    pub fn label_at(&self, width: usize, x: usize, y: usize) -> Option<u32> {
        self.labels
            .get(y.checked_mul(width)?.checked_add(x)?)
            .copied()
    }

    fn filter_mask_by_label_set(
        &mut self,
        labels: &[u32],
        keep_selected: bool,
        args: ComponentFilterArgs<'_>,
    ) -> EidosResult<()> {
        validate_mask_dst(args.mask)?;
        validate_writable(args.mask.as_frame_mut())?;
        let rows = args.mask.as_frame_mut().visible_rows_mut(0)?;
        let width = rows.row_bytes();
        let height = rows.len();
        self.ensure_label_shape(width, height)?;
        self.mark_selected_labels(labels);
        let generation = self.filter_generation;
        self.apply_filter_marks_to_rows(rows, width, keep_selected, generation);
        Ok(())
    }

    fn apply_filter_marks_to_rows(
        &self,
        mut rows: eidos_core::VisibleRowsMut<'_>,
        width: usize,
        keep_selected: bool,
        generation: u32,
    ) {
        rows.for_each_row_mut(|y, mut row| {
            for (x, pixel) in row.data().iter_mut().enumerate().take(width) {
                let label = self.labels[y * width + x];
                let is_selected = self
                    .filter_label_marks
                    .get(label as usize)
                    .copied()
                    .unwrap_or(0)
                    == generation;
                let keep = if keep_selected {
                    is_selected
                } else {
                    !is_selected
                };
                if label == 0 || !keep {
                    *pixel = 0;
                }
            }
        });
    }

    fn ensure_label_shape(&self, width: usize, height: usize) -> EidosResult<()> {
        let pixels = width
            .checked_mul(height)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "component label shape overflowed",
            })?;
        if self.labels.len() == pixels {
            Ok(())
        } else {
            Err(EidosError::IncompatibleFrames {
                reason: "component labels do not match mask shape",
            })
        }
    }

    fn max_component_label(&self) -> usize {
        self.components
            .items
            .iter()
            .map(|component| component.label as usize)
            .max()
            .unwrap_or(0)
    }

    fn prepare_filter_marks(&mut self, max_label: usize) {
        self.filter_label_marks
            .resize(max_label.saturating_add(1), 0);
        self.filter_generation = self.filter_generation.wrapping_add(1);
        if self.filter_generation == 0 {
            self.filter_label_marks.fill(0);
            self.filter_generation = 1;
        }
    }

    fn mark_selected_labels(&mut self, labels: &[u32]) {
        let max_label = labels
            .iter()
            .copied()
            .map(|label| label as usize)
            .max()
            .unwrap_or(0)
            .max(self.max_component_label());
        self.prepare_filter_marks(max_label);
        let generation = self.filter_generation;
        for label in labels.iter().copied().filter(|label| *label != 0) {
            if let Some(mark) = self.filter_label_marks.get_mut(label as usize) {
                *mark = generation;
            }
        }
    }

    fn mark_top_n_labels(&mut self, n: usize) {
        let max_label = self.max_component_label();
        self.prepare_filter_marks(max_label);
        if n == 0 {
            return;
        }
        self.top_component_scratch.clear();
        self.top_component_scratch
            .extend(self.components.items.iter().copied());
        self.top_component_scratch
            .sort_by(|a, b| b.area.cmp(&a.area).then_with(|| a.label.cmp(&b.label)));
        let generation = self.filter_generation;
        for component in self.top_component_scratch.iter().take(n) {
            if let Some(mark) = self.filter_label_marks.get_mut(component.label as usize) {
                *mark = generation;
            }
        }
    }
}

eidos_core::impl_cv_instrumented_op!(
    ConnectedComponents,
    eidos_core::CvOperationId::MaskConnectedComponents
);

const CONNECTED_COMPONENTS_PATHS: &[eidos_core::CvPathDeclaration] =
    &eidos_core::CvPathDeclaration::native_for(
        eidos_core::CvOperationId::MaskConnectedComponents,
        crate::MASK_FORMATS,
        1,
        0,
    );
