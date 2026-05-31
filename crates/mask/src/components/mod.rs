use crate::types::{CompactComponentRun, ComponentRun, ProvisionalComponent};
use crate::{
    BinaryRun, BitMaskImage, CclBandBoundaryRun, CclBandComponent, CclBandPlan, CclBandRange,
    CompactRunImage, Component, ComponentFeature, ComponentFeatures, ComponentFilterArgs,
    ComponentFilterConfig, ComponentMoments, ComponentNormalizedMoments, ComponentRunSpan,
    Components, ConnectedComponents, ConnectedComponentsAlgorithm, ConnectedComponentsArgs,
    ConnectedComponentsDiagnostics, ConnectedComponentsRoiArgs, Connectivity, EidosResult,
    LabelImage, LabelImageFormat, LabelStorage, RunImage,
};
use eidos_core::EidosError;
use eidos_frame::{validate_mask_dst, validate_writable};
#[cfg(feature = "rayon")]
use rayon::prelude::*;
use std::mem::size_of;
use std::time::Instant;

macro_rules! selected_next_foreground_run {
    ($row:expr, $x:expr, $width:expr, $next_run:ident) => {{
        #[cfg(all(
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64"),
            not(all(feature = "neon", target_arch = "aarch64"))
        ))]
        {
            $next_run($row, $x, $width)
        }
        #[cfg(not(all(
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64"),
            not(all(feature = "neon", target_arch = "aarch64"))
        )))]
        {
            next_foreground_run($row, $x, $width)
        }
    }};
}

macro_rules! increment_ccl_counter {
    ($counter:expr) => {{
        #[cfg(feature = "ccl-run-counters")]
        {
            $counter = $counter.saturating_add(1);
        }
        #[cfg(not(feature = "ccl-run-counters"))]
        {
            let _ = &mut $counter;
        }
    }};
}

macro_rules! add_ccl_counter {
    ($counter:expr, $value:expr) => {{
        #[cfg(feature = "ccl-run-counters")]
        {
            $counter = $counter.saturating_add($value);
        }
        #[cfg(not(feature = "ccl-run-counters"))]
        {
            let _ = (&mut $counter, $value);
        }
    }};
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86;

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
        }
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
        std::mem::take(&mut self.components)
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
        match self.algorithm {
            ConnectedComponentsAlgorithm::RunLength => self.apply_run_length(args),
            ConnectedComponentsAlgorithm::Block2x2RunLength => self.apply_block2x2_run_length(args),
            ConnectedComponentsAlgorithm::BlockDecisionTree => self.apply_block_decision_tree(args),
            ConnectedComponentsAlgorithm::FloodFill => self.apply_flood_fill(args),
        }
    }

    pub fn apply_roi(&mut self, args: ConnectedComponentsRoiArgs<'_>) -> EidosResult<&Components> {
        let (mask_rows, width, height, x_offset, y_offset) =
            component_roi_rows(args.mask, args.roi)?;
        match self.algorithm {
            ConnectedComponentsAlgorithm::RunLength => {
                self.apply_run_length_rows(&mask_rows, width, height, x_offset, y_offset)
            }
            ConnectedComponentsAlgorithm::Block2x2RunLength => {
                self.apply_block2x2_run_length_rows(&mask_rows, width, height, x_offset, y_offset)
            }
            ConnectedComponentsAlgorithm::BlockDecisionTree => {
                self.apply_block_decision_tree_rows(&mask_rows, width, height, x_offset, y_offset)
            }
            ConnectedComponentsAlgorithm::FloodFill => {
                self.apply_flood_fill_rows(&mask_rows, width, height, x_offset, y_offset)
            }
        }
    }

    pub fn apply_flood_fill(
        &mut self,
        args: ConnectedComponentsArgs<'_>,
    ) -> EidosResult<&Components> {
        validate_mask_dst(args.mask)?;
        let rows = args.mask.as_frame().visible_rows(0)?;
        let width = rows.row_bytes();
        let height = rows.len();
        self.apply_flood_fill_rows(&rows, width, height, 0, 0)
    }

    fn apply_flood_fill_rows<R: ComponentRowSource + ?Sized>(
        &mut self,
        mask_rows: &R,
        width: usize,
        height: usize,
        x_offset: u32,
        y_offset: u32,
    ) -> EidosResult<&Components> {
        let pixels = width
            .checked_mul(height)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "component label buffer size overflowed",
            })?;
        if width > u16::MAX as usize || height > u16::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run coordinates exceed u16 compact run capacity",
            });
        }
        self.labels.clear();
        self.labels.resize(pixels, 0);
        self.components.items.clear();
        self.width = width;
        self.height = height;
        self.origin_x = x_offset;
        self.origin_y = y_offset;

        let mut next_label = 1u32;
        let mut queue_high_water = 0usize;
        let scan_start = Instant::now();
        for y in 0..height {
            let row = mask_rows.row(y, "component scan row is outside frame data")?;
            let mut next_x = 0usize;
            while let Some(x) = {
                let row_labels = &self.labels[y * width..(y + 1) * width];
                next_unlabeled_foreground(row, row_labels, next_x)
            } {
                let component = self.flood_component(
                    mask_rows, width, height, x, y, next_label, x_offset, y_offset,
                )?;
                queue_high_water = queue_high_water.max(self.queue.len());
                self.components.items.push(component);
                next_label = next_label.saturating_add(1);
                next_x = x.saturating_add(1);
            }
        }
        self.diagnostics = ConnectedComponentsDiagnostics {
            component_count: self.components.items.len(),
            run_count: 0,
            zero_overlap_run_count: 0,
            single_overlap_run_count: 0,
            multi_overlap_run_count: 0,
            union_count: 0,
            previous_index_advance_count: 0,
            overlap_scan_iteration_count: 0,
            root_find_count: 0,
            root_canonical_hit_count: 0,
            root_full_walk_count: 0,
            union_attempt_count: 0,
            parent_rewrite_count: 0,
            queue_high_water,
            label_width_bits: 32,
            label_bytes: self.labels.capacity().saturating_mul(size_of::<u32>()),
            scan_ns: scan_start.elapsed().as_nanos(),
            finalize_ns: 0,
            row_scan_ns: 0,
            run_emit_ns: 0,
            overlap_resolve_ns: 0,
            component_stat_update_ns: 0,
            filter_ns: 0,
            final_compact_ns: 0,
        };
        Ok(&self.components)
    }

    pub fn apply_run_length(
        &mut self,
        args: ConnectedComponentsArgs<'_>,
    ) -> EidosResult<&Components> {
        validate_mask_dst(args.mask)?;
        let rows = args.mask.as_frame().visible_rows(0)?;
        let width = rows.row_bytes();
        let height = rows.len();
        self.apply_run_length_rows(&rows, width, height, 0, 0)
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
        self.apply_bitmask_without_label_image_online_with_filter(bitmask, Some(filter))
    }

    pub(crate) fn apply_run_length_without_label_image(
        &mut self,
        args: ConnectedComponentsArgs<'_>,
    ) -> EidosResult<&Components> {
        self.apply_without_label_image(args)
    }

    pub fn apply_block2x2_run_length(
        &mut self,
        args: ConnectedComponentsArgs<'_>,
    ) -> EidosResult<&Components> {
        validate_mask_dst(args.mask)?;
        let rows = args.mask.as_frame().visible_rows(0)?;
        let width = rows.row_bytes();
        let height = rows.len();
        self.apply_block2x2_run_length_rows(&rows, width, height, 0, 0)
    }

    pub fn apply_block2x2_run_length_without_label_image(
        &mut self,
        args: ConnectedComponentsArgs<'_>,
    ) -> EidosResult<&Components> {
        validate_mask_dst(args.mask)?;
        let rows = args.mask.as_frame().visible_rows(0)?;
        let width = rows.row_bytes();
        let height = rows.len();
        self.apply_block2x2_run_length_rows_with_label_policy(&rows, width, height, 0, 0, false)
    }

    pub fn apply_block_decision_tree(
        &mut self,
        args: ConnectedComponentsArgs<'_>,
    ) -> EidosResult<&Components> {
        validate_mask_dst(args.mask)?;
        let rows = args.mask.as_frame().visible_rows(0)?;
        let width = rows.row_bytes();
        let height = rows.len();
        self.apply_block_decision_tree_rows(&rows, width, height, 0, 0)
    }

    pub fn apply_without_label_image(
        &mut self,
        args: ConnectedComponentsArgs<'_>,
    ) -> EidosResult<&Components> {
        validate_mask_dst(args.mask)?;
        let rows = args.mask.as_frame().visible_rows(0)?;
        let width = rows.row_bytes();
        let height = rows.len();
        match self.algorithm {
            ConnectedComponentsAlgorithm::RunLength => {
                self.apply_run_length_rows_without_label_image_online(&rows, width, height, 0, 0)
            }
            ConnectedComponentsAlgorithm::Block2x2RunLength => self
                .apply_block2x2_run_length_rows_with_label_policy(
                    &rows, width, height, 0, 0, false,
                ),
            ConnectedComponentsAlgorithm::BlockDecisionTree => {
                self.apply_block_decision_tree_rows(&rows, width, height, 0, 0)
            }
            ConnectedComponentsAlgorithm::FloodFill => {
                self.apply_flood_fill_rows(&rows, width, height, 0, 0)
            }
        }
    }

    pub fn apply_without_label_image_with_component_filter(
        &mut self,
        args: ConnectedComponentsArgs<'_>,
        filter: ComponentFilterConfig,
    ) -> EidosResult<&Components> {
        validate_mask_dst(args.mask)?;
        let rows = args.mask.as_frame().visible_rows(0)?;
        let width = rows.row_bytes();
        let height = rows.len();
        match self.algorithm {
            ConnectedComponentsAlgorithm::RunLength => self
                .apply_run_length_rows_without_label_image_online_with_filter(
                    &rows,
                    width,
                    height,
                    0,
                    0,
                    Some(filter),
                ),
            ConnectedComponentsAlgorithm::Block2x2RunLength
            | ConnectedComponentsAlgorithm::BlockDecisionTree
            | ConnectedComponentsAlgorithm::FloodFill => {
                self.apply_without_label_image(args)?;
                self.components
                    .items
                    .retain(|component| component_matches_filter(*component, filter));
                Ok(&self.components)
            }
        }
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

    fn apply_run_image_with_label_policy(
        &mut self,
        run_image: &RunImage,
        write_label_image: bool,
    ) -> EidosResult<&Components> {
        let width = run_image.width() as usize;
        let height = run_image.height() as usize;
        self.prepare_run_length_state(width, height, 0, 0, write_label_image)?;
        self.parent_labels.push(0);
        let mut next_label = 1u32;
        let scan_start = Instant::now();

        for y in 0..height {
            self.current_runs.clear();
            let mut previous_index = 0usize;
            for binary_run in run_image.row_runs(y as u32).iter().copied() {
                debug_assert!(binary_run.end_x <= run_image.width());
                debug_assert!(!binary_run.is_empty());
                let label = next_label;
                next_label = next_label.saturating_add(1);
                self.parent_labels.push(label);
                let run = ComponentRun {
                    y: y as u16,
                    start_x: binary_run.start_x as u16,
                    end_x: binary_run.end_x.saturating_sub(1) as u16,
                    label,
                };
                union_touching_previous_runs(
                    self.connectivity,
                    run,
                    &self.previous_runs,
                    &mut previous_index,
                    &mut self.parent_labels,
                );
                self.current_runs.push(run);
                self.runs.push(run);
            }
            std::mem::swap(&mut self.previous_runs, &mut self.current_runs);
        }
        let scan_ns = scan_start.elapsed().as_nanos();

        self.finalize_run_components(width, next_label, 0, 0, write_label_image, scan_ns)
    }

    fn apply_run_image_without_label_image_online_with_filter(
        &mut self,
        run_image: &RunImage,
        filter: Option<ComponentFilterConfig>,
    ) -> EidosResult<&Components> {
        let width = run_image.width() as usize;
        let height = run_image.height() as usize;
        self.prepare_run_length_state(width, height, 0, 0, false)?;
        self.compact_parent_labels.push(0);
        self.compact_parent_labels.reserve(run_image.runs.len());
        self.compact_previous_runs.reserve(width.div_ceil(2));
        self.compact_current_runs.reserve(width.div_ceil(2));
        self.provisional_components.clear();
        self.provisional_components
            .reserve(run_image.runs.len().min(8192));
        self.provisional_components
            .push(ProvisionalComponent::default());
        let mut next_label = 1u32;
        let mut run_count = 0usize;
        #[cfg_attr(not(feature = "ccl-run-counters"), allow(unused_mut))]
        let mut zero_overlap_run_count = 0usize;
        #[cfg_attr(not(feature = "ccl-run-counters"), allow(unused_mut))]
        let mut single_overlap_run_count = 0usize;
        #[cfg_attr(not(feature = "ccl-run-counters"), allow(unused_mut))]
        let mut multi_overlap_run_count = 0usize;
        #[cfg_attr(not(feature = "ccl-run-counters"), allow(unused_mut))]
        let mut union_count = 0usize;
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let row_scan_ns = 0u128;
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let row_scan_ns = 0u128;
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let mut run_emit_ns = 0u128;
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let run_emit_ns = 0u128;
        let mut scan_timings = CclScanTimings::default();
        let mut scan_counters = CclScanCounters::default();
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let mut filter_ns = 0u128;
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let filter_ns = 0u128;
        let scan_start = Instant::now();
        for y in 0..height {
            self.compact_current_runs.clear();
            let mut previous_index = 0usize;
            for binary_run in run_image.row_runs(y as u32).iter().copied() {
                debug_assert!(binary_run.end_x <= run_image.width());
                debug_assert!(!binary_run.is_empty());
                if next_label > u16::MAX as u32 {
                    self.apply_run_image_with_label_policy(run_image, false)?;
                    if let Some(filter) = filter {
                        self.components
                            .items
                            .retain(|component| component_matches_filter(*component, filter));
                    }
                    return Ok(&self.components);
                }
                let mut run = CompactComponentRun {
                    start_x: binary_run.start_x as u16,
                    end_x: binary_run.end_x.saturating_sub(1) as u16,
                    label: 0,
                };
                #[cfg(not(any(
                    feature = "ccl-run-counters",
                    feature = "ccl-root-hit-diagnostics",
                    all(feature = "metrics", feature = "ccl-substage-timing")
                )))]
                {
                    if self.connectivity == Connectivity::Four {
                        assign_compact_run_label_four_with_components_fast_no_count(
                            &mut run,
                            y as u16,
                            &self.compact_previous_runs,
                            &mut previous_index,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                        );
                    } else {
                        let _ = assign_compact_run_label_with_components(
                            self.connectivity,
                            &mut run,
                            y as u16,
                            &self.compact_previous_runs,
                            &mut previous_index,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                            &mut scan_timings,
                            &mut scan_counters,
                        );
                    }
                }
                #[cfg(any(
                    feature = "ccl-run-counters",
                    feature = "ccl-root-hit-diagnostics",
                    all(feature = "metrics", feature = "ccl-substage-timing")
                ))]
                let overlap = if self.connectivity == Connectivity::Four {
                    assign_compact_run_label_four_with_components(
                        &mut run,
                        y as u16,
                        &self.compact_previous_runs,
                        &mut previous_index,
                        &mut self.compact_parent_labels,
                        &mut self.provisional_components,
                        &mut next_label,
                        &mut scan_timings,
                        &mut scan_counters,
                    )
                } else {
                    assign_compact_run_label_with_components(
                        self.connectivity,
                        &mut run,
                        y as u16,
                        &self.compact_previous_runs,
                        &mut previous_index,
                        &mut self.compact_parent_labels,
                        &mut self.provisional_components,
                        &mut next_label,
                        &mut scan_timings,
                        &mut scan_counters,
                    )
                };
                #[cfg(feature = "ccl-run-counters")]
                match overlap {
                    CompactRunOverlap::Zero => {
                        zero_overlap_run_count = zero_overlap_run_count.saturating_add(1);
                    }
                    CompactRunOverlap::Single => {
                        single_overlap_run_count = single_overlap_run_count.saturating_add(1);
                    }
                    CompactRunOverlap::Multi { unions } => {
                        multi_overlap_run_count = multi_overlap_run_count.saturating_add(1);
                        union_count = union_count.saturating_add(unions);
                    }
                }
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                let run_emit_start = Instant::now();
                push_compact_component_run_reserved(&mut self.compact_current_runs, run);
                run_count = run_count.saturating_add(1);
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                {
                    run_emit_ns = run_emit_ns.saturating_add(run_emit_start.elapsed().as_nanos());
                }
            }
            std::mem::swap(
                &mut self.compact_previous_runs,
                &mut self.compact_current_runs,
            );
        }
        let scan_ns = scan_start.elapsed().as_nanos();

        let finalize_start = Instant::now();
        self.components.items.clear();
        let mut next_final_label = 1u32;
        let mut total_component_count = 0usize;
        for provisional in self.provisional_components.iter().copied().skip(1) {
            if provisional.area == 0 {
                continue;
            }
            total_component_count = total_component_count.saturating_add(1);
            #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
            let filter_start = Instant::now();
            if filter.is_some_and(|filter| {
                !component_stats_match_filter(
                    provisional.area,
                    provisional.min_x as u32,
                    provisional.min_y as u32,
                    provisional.max_x as u32,
                    provisional.max_y as u32,
                    filter,
                )
            }) {
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                {
                    filter_ns = filter_ns.saturating_add(filter_start.elapsed().as_nanos());
                }
                continue;
            }
            #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
            {
                filter_ns = filter_ns.saturating_add(filter_start.elapsed().as_nanos());
            }
            next_final_label = next_final_label.saturating_add(1);
            self.components.items.push(Component {
                label: next_final_label.saturating_sub(1),
                area: provisional.area,
                min_x: provisional.min_x as u32,
                min_y: provisional.min_y as u32,
                max_x: provisional.max_x as u32,
                max_y: provisional.max_y as u32,
            });
        }
        let finalize_ns = finalize_start.elapsed().as_nanos();

        self.diagnostics = ConnectedComponentsDiagnostics {
            component_count: total_component_count,
            run_count,
            zero_overlap_run_count,
            single_overlap_run_count,
            multi_overlap_run_count,
            union_count,
            previous_index_advance_count: scan_counters.previous_index_advance_count,
            overlap_scan_iteration_count: scan_counters.overlap_scan_iteration_count,
            root_find_count: scan_counters.root_find_count,
            root_canonical_hit_count: scan_counters.root_canonical_hit_count,
            root_full_walk_count: scan_counters.root_full_walk_count,
            union_attempt_count: scan_counters.union_attempt_count,
            parent_rewrite_count: scan_counters.parent_rewrite_count,
            queue_high_water: 0,
            label_width_bits: 32,
            label_bytes: 0,
            scan_ns,
            finalize_ns,
            row_scan_ns,
            run_emit_ns,
            overlap_resolve_ns: scan_timings.overlap_resolve_ns,
            component_stat_update_ns: scan_timings.component_stat_update_ns,
            filter_ns,
            final_compact_ns: finalize_ns.saturating_sub(filter_ns),
        };
        Ok(&self.components)
    }

    fn apply_sorted_binary_runs_without_label_image_online_with_filter<I>(
        &mut self,
        width: usize,
        height: usize,
        runs: I,
        run_count_hint: usize,
        filter: Option<ComponentFilterConfig>,
    ) -> EidosResult<&Components>
    where
        I: IntoIterator<Item = BinaryRun>,
    {
        self.prepare_run_length_state(width, height, 0, 0, false)?;
        self.compact_parent_labels.push(0);
        self.compact_parent_labels.reserve(run_count_hint);
        self.compact_previous_runs.reserve(width.div_ceil(2));
        self.compact_current_runs.reserve(width.div_ceil(2));
        self.provisional_components.clear();
        self.provisional_components
            .reserve(run_count_hint.min(8192));
        self.provisional_components
            .push(ProvisionalComponent::default());
        let mut next_label = 1u32;
        let mut run_count = 0usize;
        #[cfg_attr(not(feature = "ccl-run-counters"), allow(unused_mut))]
        let mut zero_overlap_run_count = 0usize;
        #[cfg_attr(not(feature = "ccl-run-counters"), allow(unused_mut))]
        let mut single_overlap_run_count = 0usize;
        #[cfg_attr(not(feature = "ccl-run-counters"), allow(unused_mut))]
        let mut multi_overlap_run_count = 0usize;
        #[cfg_attr(not(feature = "ccl-run-counters"), allow(unused_mut))]
        let mut union_count = 0usize;
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let row_scan_ns = 0u128;
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let row_scan_ns = 0u128;
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let mut run_emit_ns = 0u128;
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let run_emit_ns = 0u128;
        let mut scan_timings = CclScanTimings::default();
        let mut scan_counters = CclScanCounters::default();
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let mut filter_ns = 0u128;
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let filter_ns = 0u128;
        let scan_start = Instant::now();
        let mut runs = runs.into_iter();
        let mut next_binary_run = runs.next();
        for y in 0..height {
            self.compact_current_runs.clear();
            let mut previous_index = 0usize;
            while let Some(binary_run) = next_binary_run {
                if binary_run.y as usize != y {
                    break;
                }
                debug_assert!(binary_run.end_x <= width as u32);
                debug_assert!(!binary_run.is_empty());
                if next_label > u16::MAX as u32 {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "sorted binary run CCL exceeded compact label capacity",
                    });
                }
                let mut run = CompactComponentRun {
                    start_x: binary_run.start_x as u16,
                    end_x: binary_run.end_x.saturating_sub(1) as u16,
                    label: 0,
                };
                #[cfg(not(any(
                    feature = "ccl-run-counters",
                    feature = "ccl-root-hit-diagnostics",
                    all(feature = "metrics", feature = "ccl-substage-timing")
                )))]
                {
                    if self.connectivity == Connectivity::Four {
                        assign_compact_run_label_four_with_components_fast_no_count(
                            &mut run,
                            y as u16,
                            &self.compact_previous_runs,
                            &mut previous_index,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                        );
                    } else {
                        let _ = assign_compact_run_label_with_components(
                            self.connectivity,
                            &mut run,
                            y as u16,
                            &self.compact_previous_runs,
                            &mut previous_index,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                            &mut scan_timings,
                            &mut scan_counters,
                        );
                    }
                }
                #[cfg(any(
                    feature = "ccl-run-counters",
                    feature = "ccl-root-hit-diagnostics",
                    all(feature = "metrics", feature = "ccl-substage-timing")
                ))]
                let overlap = if self.connectivity == Connectivity::Four {
                    assign_compact_run_label_four_with_components(
                        &mut run,
                        y as u16,
                        &self.compact_previous_runs,
                        &mut previous_index,
                        &mut self.compact_parent_labels,
                        &mut self.provisional_components,
                        &mut next_label,
                        &mut scan_timings,
                        &mut scan_counters,
                    )
                } else {
                    assign_compact_run_label_with_components(
                        self.connectivity,
                        &mut run,
                        y as u16,
                        &self.compact_previous_runs,
                        &mut previous_index,
                        &mut self.compact_parent_labels,
                        &mut self.provisional_components,
                        &mut next_label,
                        &mut scan_timings,
                        &mut scan_counters,
                    )
                };
                #[cfg(feature = "ccl-run-counters")]
                match overlap {
                    CompactRunOverlap::Zero => {
                        zero_overlap_run_count = zero_overlap_run_count.saturating_add(1);
                    }
                    CompactRunOverlap::Single => {
                        single_overlap_run_count = single_overlap_run_count.saturating_add(1);
                    }
                    CompactRunOverlap::Multi { unions } => {
                        multi_overlap_run_count = multi_overlap_run_count.saturating_add(1);
                        union_count = union_count.saturating_add(unions);
                    }
                }
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                let run_emit_start = Instant::now();
                self.compact_current_runs.push(run);
                run_count = run_count.saturating_add(1);
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                {
                    run_emit_ns = run_emit_ns.saturating_add(run_emit_start.elapsed().as_nanos());
                }
                next_binary_run = runs.next();
            }
            std::mem::swap(
                &mut self.compact_previous_runs,
                &mut self.compact_current_runs,
            );
        }
        debug_assert!(next_binary_run.is_none());
        let scan_ns = scan_start.elapsed().as_nanos();

        let finalize_start = Instant::now();
        self.components.items.clear();
        let mut next_final_label = 1u32;
        let mut total_component_count = 0usize;
        for provisional in self.provisional_components.iter().copied().skip(1) {
            if provisional.area == 0 {
                continue;
            }
            total_component_count = total_component_count.saturating_add(1);
            #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
            let filter_start = Instant::now();
            if filter.is_some_and(|filter| {
                !component_stats_match_filter(
                    provisional.area,
                    provisional.min_x as u32,
                    provisional.min_y as u32,
                    provisional.max_x as u32,
                    provisional.max_y as u32,
                    filter,
                )
            }) {
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                {
                    filter_ns = filter_ns.saturating_add(filter_start.elapsed().as_nanos());
                }
                continue;
            }
            #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
            {
                filter_ns = filter_ns.saturating_add(filter_start.elapsed().as_nanos());
            }
            next_final_label = next_final_label.saturating_add(1);
            self.components.items.push(Component {
                label: next_final_label.saturating_sub(1),
                area: provisional.area,
                min_x: provisional.min_x as u32,
                min_y: provisional.min_y as u32,
                max_x: provisional.max_x as u32,
                max_y: provisional.max_y as u32,
            });
        }
        let finalize_ns = finalize_start.elapsed().as_nanos();

        self.diagnostics = ConnectedComponentsDiagnostics {
            component_count: total_component_count,
            run_count,
            zero_overlap_run_count,
            single_overlap_run_count,
            multi_overlap_run_count,
            union_count,
            previous_index_advance_count: scan_counters.previous_index_advance_count,
            overlap_scan_iteration_count: scan_counters.overlap_scan_iteration_count,
            root_find_count: scan_counters.root_find_count,
            root_canonical_hit_count: scan_counters.root_canonical_hit_count,
            root_full_walk_count: scan_counters.root_full_walk_count,
            union_attempt_count: scan_counters.union_attempt_count,
            parent_rewrite_count: scan_counters.parent_rewrite_count,
            queue_high_water: 0,
            label_width_bits: 32,
            label_bytes: 0,
            scan_ns,
            finalize_ns,
            row_scan_ns,
            run_emit_ns,
            overlap_resolve_ns: scan_timings.overlap_resolve_ns,
            component_stat_update_ns: scan_timings.component_stat_update_ns,
            filter_ns,
            final_compact_ns: finalize_ns.saturating_sub(filter_ns),
        };
        Ok(&self.components)
    }

    fn apply_compact_run_image_without_label_image_online_with_filter(
        &mut self,
        run_image: &CompactRunImage,
        filter: Option<ComponentFilterConfig>,
    ) -> EidosResult<&Components> {
        let width = run_image.width() as usize;
        let height = run_image.height() as usize;
        self.prepare_run_length_state(width, height, 0, 0, false)?;
        self.compact_parent_labels.push(0);
        self.compact_parent_labels.reserve(run_image.runs.len());
        self.provisional_components.clear();
        self.provisional_components
            .reserve(run_image.runs.len().min(8192));
        self.provisional_components
            .push(ProvisionalComponent::default());
        let mut next_label = 1u32;
        let mut run_count = 0usize;
        #[cfg(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        ))]
        let mut zero_overlap_run_count = 0usize;
        #[cfg(not(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        )))]
        let zero_overlap_run_count = 0usize;
        #[cfg(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        ))]
        let mut single_overlap_run_count = 0usize;
        #[cfg(not(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        )))]
        let single_overlap_run_count = 0usize;
        #[cfg(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        ))]
        let mut multi_overlap_run_count = 0usize;
        #[cfg(not(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        )))]
        let multi_overlap_run_count = 0usize;
        #[cfg(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        ))]
        let mut union_count = 0usize;
        #[cfg(not(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        )))]
        let union_count = 0usize;
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let row_scan_ns = 0u128;
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let row_scan_ns = 0u128;
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let mut run_emit_ns = 0u128;
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let run_emit_ns = 0u128;
        let mut scan_timings = CclScanTimings::default();
        let mut scan_counters = CclScanCounters::default();
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let mut filter_ns = 0u128;
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let filter_ns = 0u128;
        let scan_start = Instant::now();

        for y in 0..height {
            self.compact_current_runs.clear();
            let mut previous_index = 0usize;
            for row_run in run_image.row_runs(y as u32).iter().copied() {
                debug_assert!(u32::from(row_run.end_x) <= run_image.width());
                debug_assert!(!row_run.is_empty());
                if next_label > u16::MAX as u32 {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "compact run CCL exceeded u16 provisional label capacity",
                    });
                }
                let mut run = CompactComponentRun {
                    start_x: row_run.start_x,
                    end_x: row_run.end_x.saturating_sub(1),
                    label: 0,
                };
                #[cfg(not(any(
                    feature = "ccl-run-counters",
                    feature = "ccl-root-hit-diagnostics",
                    all(feature = "metrics", feature = "ccl-substage-timing")
                )))]
                {
                    if self.connectivity == Connectivity::Four {
                        assign_compact_run_label_four_with_components_fast_no_count(
                            &mut run,
                            y as u16,
                            &self.compact_previous_runs,
                            &mut previous_index,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                        );
                    } else {
                        let _ = assign_compact_run_label_with_components(
                            self.connectivity,
                            &mut run,
                            y as u16,
                            &self.compact_previous_runs,
                            &mut previous_index,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                            &mut scan_timings,
                            &mut scan_counters,
                        );
                    }
                }
                #[cfg(any(
                    feature = "ccl-run-counters",
                    feature = "ccl-root-hit-diagnostics",
                    all(feature = "metrics", feature = "ccl-substage-timing")
                ))]
                {
                    let overlap = if self.connectivity == Connectivity::Four {
                        assign_compact_run_label_four_with_components(
                            &mut run,
                            y as u16,
                            &self.compact_previous_runs,
                            &mut previous_index,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                            &mut scan_timings,
                            &mut scan_counters,
                        )
                    } else {
                        assign_compact_run_label_with_components(
                            self.connectivity,
                            &mut run,
                            y as u16,
                            &self.compact_previous_runs,
                            &mut previous_index,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                            &mut scan_timings,
                            &mut scan_counters,
                        )
                    };
                    match overlap {
                        CompactRunOverlap::Zero => {
                            increment_ccl_counter!(zero_overlap_run_count);
                        }
                        CompactRunOverlap::Single => {
                            increment_ccl_counter!(single_overlap_run_count);
                        }
                        CompactRunOverlap::Multi { unions } => {
                            increment_ccl_counter!(multi_overlap_run_count);
                            add_ccl_counter!(union_count, unions);
                        }
                    }
                }
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                let run_emit_start = Instant::now();
                self.compact_current_runs.push(run);
                run_count = run_count.saturating_add(1);
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                {
                    run_emit_ns = run_emit_ns.saturating_add(run_emit_start.elapsed().as_nanos());
                }
            }
            std::mem::swap(
                &mut self.compact_previous_runs,
                &mut self.compact_current_runs,
            );
        }
        let scan_ns = scan_start.elapsed().as_nanos();

        let finalize_start = Instant::now();
        self.components.items.clear();
        let mut next_final_label = 1u32;
        let mut total_component_count = 0usize;
        for provisional in self.provisional_components.iter().copied().skip(1) {
            if provisional.area == 0 {
                continue;
            }
            total_component_count = total_component_count.saturating_add(1);
            #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
            let filter_start = Instant::now();
            if filter.is_some_and(|filter| {
                !component_stats_match_filter(
                    provisional.area,
                    provisional.min_x as u32,
                    provisional.min_y as u32,
                    provisional.max_x as u32,
                    provisional.max_y as u32,
                    filter,
                )
            }) {
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                {
                    filter_ns = filter_ns.saturating_add(filter_start.elapsed().as_nanos());
                }
                continue;
            }
            #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
            {
                filter_ns = filter_ns.saturating_add(filter_start.elapsed().as_nanos());
            }
            next_final_label = next_final_label.saturating_add(1);
            self.components.items.push(Component {
                label: next_final_label.saturating_sub(1),
                area: provisional.area,
                min_x: provisional.min_x as u32,
                min_y: provisional.min_y as u32,
                max_x: provisional.max_x as u32,
                max_y: provisional.max_y as u32,
            });
        }
        let finalize_ns = finalize_start.elapsed().as_nanos();

        self.diagnostics = ConnectedComponentsDiagnostics {
            component_count: total_component_count,
            run_count,
            zero_overlap_run_count,
            single_overlap_run_count,
            multi_overlap_run_count,
            union_count,
            previous_index_advance_count: scan_counters.previous_index_advance_count,
            overlap_scan_iteration_count: scan_counters.overlap_scan_iteration_count,
            root_find_count: scan_counters.root_find_count,
            root_canonical_hit_count: scan_counters.root_canonical_hit_count,
            root_full_walk_count: scan_counters.root_full_walk_count,
            union_attempt_count: scan_counters.union_attempt_count,
            parent_rewrite_count: scan_counters.parent_rewrite_count,
            queue_high_water: 0,
            label_width_bits: 32,
            label_bytes: 0,
            scan_ns,
            finalize_ns,
            row_scan_ns,
            run_emit_ns,
            overlap_resolve_ns: scan_timings.overlap_resolve_ns,
            component_stat_update_ns: scan_timings.component_stat_update_ns,
            filter_ns,
            final_compact_ns: finalize_ns.saturating_sub(filter_ns),
        };
        Ok(&self.components)
    }

    fn apply_compact_run_bands_without_label_image_online_with_filter<'a, I>(
        &mut self,
        width: usize,
        height: usize,
        bands: I,
        run_count_hint: usize,
        filter: Option<ComponentFilterConfig>,
    ) -> EidosResult<&Components>
    where
        I: IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        #[cfg(not(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        )))]
        if self.connectivity == Connectivity::Four && run_count_hint < u16::MAX as usize {
            return self
                .apply_compact_run_bands_four_label_safe_fast_without_label_image_with_filter(
                    width,
                    height,
                    bands,
                    run_count_hint,
                    filter,
                );
        }

        self.prepare_run_length_state(width, height, 0, 0, false)?;
        self.compact_parent_labels.push(0);
        self.compact_parent_labels.reserve(run_count_hint);
        self.provisional_components.clear();
        self.provisional_components
            .reserve(run_count_hint.min(8192));
        self.provisional_components
            .push(ProvisionalComponent::default());
        let mut next_label = 1u32;
        let mut run_count = 0usize;
        #[cfg(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        ))]
        let mut zero_overlap_run_count = 0usize;
        #[cfg(not(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        )))]
        let zero_overlap_run_count = 0usize;
        #[cfg(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        ))]
        let mut single_overlap_run_count = 0usize;
        #[cfg(not(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        )))]
        let single_overlap_run_count = 0usize;
        #[cfg(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        ))]
        let mut multi_overlap_run_count = 0usize;
        #[cfg(not(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        )))]
        let multi_overlap_run_count = 0usize;
        #[cfg(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        ))]
        let mut union_count = 0usize;
        #[cfg(not(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        )))]
        let union_count = 0usize;
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let row_scan_ns = 0u128;
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let row_scan_ns = 0u128;
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let mut run_emit_ns = 0u128;
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let run_emit_ns = 0u128;
        let mut scan_timings = CclScanTimings::default();
        let mut scan_counters = CclScanCounters::default();
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let mut filter_ns = 0u128;
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let filter_ns = 0u128;
        let scan_start = Instant::now();
        let mut previous_row_end = 0usize;
        let connectivity = self.connectivity;
        let four_connected = connectivity == Connectivity::Four;
        let prepared_filter = filter.map(PreparedComponentFilter::new);
        self.compact_previous_runs.reserve(width.div_ceil(2));
        self.compact_current_runs.reserve(width.div_ceil(2));

        for (row_start, run_image) in bands {
            if run_image.width() as usize != width
                || row_start < previous_row_end
                || row_start.saturating_add(run_image.height() as usize) > height
            {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "compact run band dimensions are not compatible",
                });
            }
            if row_start > previous_row_end {
                self.compact_previous_runs.clear();
            }
            let row_offsets = run_image.row_offsets();
            let row_runs = run_image.runs();
            for local_y in 0..run_image.height() as usize {
                let y = row_start + local_y;
                self.compact_current_runs.clear();
                let mut previous_index = 0usize;
                let current_start = row_offsets[local_y];
                let current_end = row_offsets[local_y + 1];
                run_count += current_end - current_start;
                #[cfg(not(any(
                    feature = "ccl-run-counters",
                    feature = "ccl-root-hit-diagnostics",
                    all(feature = "metrics", feature = "ccl-substage-timing")
                )))]
                if four_connected && self.compact_previous_runs.is_empty() {
                    for row_run in row_runs[current_start..current_end].iter().copied() {
                        debug_assert!(u32::from(row_run.end_x) <= run_image.width());
                        debug_assert!(!row_run.is_empty());
                        if next_label > u16::MAX as u32 {
                            return Err(EidosError::InvalidFrameDescriptor {
                                reason: "compact run band CCL exceeded u16 provisional label capacity",
                            });
                        }
                        let start_x = row_run.start_x;
                        let end_x = row_run.end_x.saturating_sub(1);
                        let label = allocate_compact_component_label_fast(
                            start_x,
                            end_x,
                            y as u16,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                        );
                        push_compact_component_run_unchecked(
                            &mut self.compact_current_runs,
                            CompactComponentRun {
                                start_x,
                                end_x,
                                label,
                            },
                        );
                    }
                    std::mem::swap(
                        &mut self.compact_previous_runs,
                        &mut self.compact_current_runs,
                    );
                    continue;
                }
                for row_run in row_runs[current_start..current_end].iter().copied() {
                    debug_assert!(u32::from(row_run.end_x) <= run_image.width());
                    debug_assert!(!row_run.is_empty());
                    let start_x = row_run.start_x;
                    let end_x = row_run.end_x.saturating_sub(1);
                    if next_label > u16::MAX as u32 {
                        return Err(EidosError::InvalidFrameDescriptor {
                            reason: "compact run band CCL exceeded u16 provisional label capacity",
                        });
                    }
                    #[cfg(not(any(
                        feature = "ccl-run-counters",
                        feature = "ccl-root-hit-diagnostics",
                        all(feature = "metrics", feature = "ccl-substage-timing")
                    )))]
                    if four_connected {
                        let label = assign_compact_run_bounds_four_with_components_fast_no_count(
                            start_x,
                            end_x,
                            y as u16,
                            &self.compact_previous_runs,
                            &mut previous_index,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                        );
                        push_compact_component_run_unchecked(
                            &mut self.compact_current_runs,
                            CompactComponentRun {
                                start_x,
                                end_x,
                                label,
                            },
                        );
                        continue;
                    }
                    let mut run = CompactComponentRun {
                        start_x,
                        end_x,
                        label: 0,
                    };
                    #[cfg(not(any(
                        feature = "ccl-run-counters",
                        feature = "ccl-root-hit-diagnostics",
                        all(feature = "metrics", feature = "ccl-substage-timing")
                    )))]
                    {
                        let _ = assign_compact_run_label_with_components(
                            connectivity,
                            &mut run,
                            y as u16,
                            &self.compact_previous_runs,
                            &mut previous_index,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                            &mut scan_timings,
                            &mut scan_counters,
                        );
                    }
                    #[cfg(any(
                        feature = "ccl-run-counters",
                        feature = "ccl-root-hit-diagnostics",
                        all(feature = "metrics", feature = "ccl-substage-timing")
                    ))]
                    {
                        let overlap = if four_connected {
                            assign_compact_run_label_four_with_components(
                                &mut run,
                                y as u16,
                                &self.compact_previous_runs,
                                &mut previous_index,
                                &mut self.compact_parent_labels,
                                &mut self.provisional_components,
                                &mut next_label,
                                &mut scan_timings,
                                &mut scan_counters,
                            )
                        } else {
                            assign_compact_run_label_with_components(
                                connectivity,
                                &mut run,
                                y as u16,
                                &self.compact_previous_runs,
                                &mut previous_index,
                                &mut self.compact_parent_labels,
                                &mut self.provisional_components,
                                &mut next_label,
                                &mut scan_timings,
                                &mut scan_counters,
                            )
                        };
                        match overlap {
                            CompactRunOverlap::Zero => {
                                increment_ccl_counter!(zero_overlap_run_count);
                            }
                            CompactRunOverlap::Single => {
                                increment_ccl_counter!(single_overlap_run_count);
                            }
                            CompactRunOverlap::Multi { unions } => {
                                increment_ccl_counter!(multi_overlap_run_count);
                                add_ccl_counter!(union_count, unions);
                            }
                        }
                    }
                    #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                    let run_emit_start = Instant::now();
                    push_compact_component_run_unchecked(&mut self.compact_current_runs, run);
                    #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                    {
                        run_emit_ns =
                            run_emit_ns.saturating_add(run_emit_start.elapsed().as_nanos());
                    }
                }
                std::mem::swap(
                    &mut self.compact_previous_runs,
                    &mut self.compact_current_runs,
                );
            }
            previous_row_end = row_start + run_image.height() as usize;
        }
        let scan_ns = scan_start.elapsed().as_nanos();

        let finalize_start = Instant::now();
        self.components.items.clear();
        let mut next_final_label = 1u32;
        let mut total_component_count = 0usize;
        for provisional in self.provisional_components.iter().copied().skip(1) {
            if provisional.area == 0 {
                continue;
            }
            total_component_count = total_component_count.saturating_add(1);
            #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
            let filter_start = Instant::now();
            if prepared_filter.is_some_and(|filter| {
                !filter.matches_stats(
                    provisional.area,
                    provisional.min_x as u32,
                    provisional.min_y as u32,
                    provisional.max_x as u32,
                    provisional.max_y as u32,
                )
            }) {
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                {
                    filter_ns = filter_ns.saturating_add(filter_start.elapsed().as_nanos());
                }
                continue;
            }
            #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
            {
                filter_ns = filter_ns.saturating_add(filter_start.elapsed().as_nanos());
            }
            next_final_label = next_final_label.saturating_add(1);
            self.components.items.push(Component {
                label: next_final_label.saturating_sub(1),
                area: provisional.area,
                min_x: provisional.min_x as u32,
                min_y: provisional.min_y as u32,
                max_x: provisional.max_x as u32,
                max_y: provisional.max_y as u32,
            });
        }
        let finalize_ns = finalize_start.elapsed().as_nanos();

        self.diagnostics = ConnectedComponentsDiagnostics {
            component_count: total_component_count,
            run_count,
            zero_overlap_run_count,
            single_overlap_run_count,
            multi_overlap_run_count,
            union_count,
            previous_index_advance_count: scan_counters.previous_index_advance_count,
            overlap_scan_iteration_count: scan_counters.overlap_scan_iteration_count,
            root_find_count: scan_counters.root_find_count,
            root_canonical_hit_count: scan_counters.root_canonical_hit_count,
            root_full_walk_count: scan_counters.root_full_walk_count,
            union_attempt_count: scan_counters.union_attempt_count,
            parent_rewrite_count: scan_counters.parent_rewrite_count,
            queue_high_water: 0,
            label_width_bits: 32,
            label_bytes: 0,
            scan_ns,
            finalize_ns,
            row_scan_ns,
            run_emit_ns,
            overlap_resolve_ns: scan_timings.overlap_resolve_ns,
            component_stat_update_ns: scan_timings.component_stat_update_ns,
            filter_ns,
            final_compact_ns: finalize_ns.saturating_sub(filter_ns),
        };
        Ok(&self.components)
    }

    #[cfg(not(any(
        feature = "ccl-run-counters",
        feature = "ccl-root-hit-diagnostics",
        all(feature = "metrics", feature = "ccl-substage-timing")
    )))]
    fn apply_compact_run_bands_four_label_safe_fast_without_label_image_with_filter<'a, I>(
        &mut self,
        width: usize,
        height: usize,
        bands: I,
        run_count_hint: usize,
        filter: Option<ComponentFilterConfig>,
    ) -> EidosResult<&Components>
    where
        I: IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        debug_assert_eq!(self.connectivity, Connectivity::Four);
        debug_assert!(run_count_hint < u16::MAX as usize);
        self.prepare_run_length_state(width, height, 0, 0, false)?;
        self.compact_parent_labels.push(0);
        self.compact_parent_labels.reserve(run_count_hint);
        self.provisional_components.clear();
        self.provisional_components
            .reserve(run_count_hint.min(8192));
        self.provisional_components
            .push(ProvisionalComponent::default());

        let prepared_filter = filter.map(PreparedComponentFilter::new);
        self.compact_previous_runs.reserve(width.div_ceil(2));
        self.compact_current_runs.reserve(width.div_ceil(2));

        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let scan_start = Instant::now();
        let mut next_label = 1u32;
        let mut run_count = 0usize;
        let mut previous_row_end = 0usize;

        for (row_start, run_image) in bands {
            if run_image.width() as usize != width
                || row_start < previous_row_end
                || row_start.saturating_add(run_image.height() as usize) > height
            {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "compact run band dimensions are not compatible",
                });
            }
            if row_start > previous_row_end {
                self.compact_previous_runs.clear();
            }
            let row_offsets = run_image.row_offsets();
            let row_runs = run_image.runs();
            for local_y in 0..run_image.height() as usize {
                let y = row_start + local_y;
                self.compact_current_runs.clear();
                let current_start = row_offsets[local_y];
                let current_end = row_offsets[local_y + 1];
                run_count += current_end - current_start;
                if current_start == current_end {
                    self.compact_previous_runs.clear();
                    continue;
                }
                if self.compact_previous_runs.is_empty() {
                    for row_run in row_runs[current_start..current_end].iter().copied() {
                        debug_assert!(u32::from(row_run.end_x) <= run_image.width());
                        debug_assert!(!row_run.is_empty());
                        let start_x = row_run.start_x;
                        let end_x = row_run.end_x.saturating_sub(1);
                        let label = allocate_compact_component_label_fast(
                            start_x,
                            end_x,
                            y as u16,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                        );
                        push_compact_component_run_unchecked(
                            &mut self.compact_current_runs,
                            CompactComponentRun {
                                start_x,
                                end_x,
                                label,
                            },
                        );
                    }
                } else {
                    let mut previous_index = 0usize;
                    for row_run in row_runs[current_start..current_end].iter().copied() {
                        debug_assert!(u32::from(row_run.end_x) <= run_image.width());
                        debug_assert!(!row_run.is_empty());
                        let start_x = row_run.start_x;
                        let end_x = row_run.end_x.saturating_sub(1);
                        let label = assign_compact_run_bounds_four_with_components_fast_no_count(
                            start_x,
                            end_x,
                            y as u16,
                            &self.compact_previous_runs,
                            &mut previous_index,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                        );
                        push_compact_component_run_unchecked(
                            &mut self.compact_current_runs,
                            CompactComponentRun {
                                start_x,
                                end_x,
                                label,
                            },
                        );
                    }
                }
                std::mem::swap(
                    &mut self.compact_previous_runs,
                    &mut self.compact_current_runs,
                );
            }
            previous_row_end = row_start + run_image.height() as usize;
        }
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let scan_ns = scan_start.elapsed().as_nanos();
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let scan_ns = 0;

        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let finalize_start = Instant::now();
        let mut total_component_count = 0usize;
        self.components.items.clear();
        if let Some(filter) = prepared_filter {
            let mut next_final_label = 1u32;
            for provisional in self.provisional_components.iter().skip(1) {
                if provisional.area == 0 {
                    continue;
                }
                total_component_count = total_component_count.saturating_add(1);
                if !filter.matches_provisional(*provisional) {
                    continue;
                }
                self.components.items.push(Component {
                    label: next_final_label,
                    area: provisional.area,
                    min_x: provisional.min_x as u32,
                    min_y: provisional.min_y as u32,
                    max_x: provisional.max_x as u32,
                    max_y: provisional.max_y as u32,
                });
                next_final_label += 1;
            }
        } else {
            let mut next_final_label = 1u32;
            for provisional in self.provisional_components.iter().skip(1) {
                if provisional.area == 0 {
                    continue;
                }
                total_component_count = total_component_count.saturating_add(1);
                self.components.items.push(Component {
                    label: next_final_label,
                    area: provisional.area,
                    min_x: provisional.min_x as u32,
                    min_y: provisional.min_y as u32,
                    max_x: provisional.max_x as u32,
                    max_y: provisional.max_y as u32,
                });
                next_final_label += 1;
            }
        }
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let finalize_ns = finalize_start.elapsed().as_nanos();
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let finalize_ns = 0;

        self.diagnostics = ConnectedComponentsDiagnostics {
            component_count: total_component_count,
            run_count,
            zero_overlap_run_count: 0,
            single_overlap_run_count: 0,
            multi_overlap_run_count: 0,
            union_count: 0,
            previous_index_advance_count: 0,
            overlap_scan_iteration_count: 0,
            root_find_count: 0,
            root_canonical_hit_count: 0,
            root_full_walk_count: 0,
            union_attempt_count: 0,
            parent_rewrite_count: 0,
            queue_high_water: 0,
            label_width_bits: 32,
            label_bytes: 0,
            scan_ns,
            finalize_ns,
            row_scan_ns: 0,
            run_emit_ns: 0,
            overlap_resolve_ns: 0,
            component_stat_update_ns: 0,
            filter_ns: 0,
            final_compact_ns: finalize_ns,
        };
        Ok(&self.components)
    }

    #[cfg(feature = "rayon")]
    fn apply_compact_run_bands_parallel_without_label_image_online_with_filter<'a, I>(
        &mut self,
        width: usize,
        height: usize,
        bands: I,
        run_count_hint: usize,
        filter: Option<ComponentFilterConfig>,
        workers: &mut [ConnectedComponents],
    ) -> EidosResult<&Components>
    where
        I: IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        let band_specs = bands.into_iter().collect::<Vec<_>>();
        let group_count = workers.len().min(band_specs.len());
        if band_specs.len() <= 1 || group_count <= 1 {
            return self.apply_compact_run_bands_without_label_image_online_with_filter(
                width,
                height,
                band_specs.iter().copied(),
                run_count_hint,
                filter,
            );
        }

        let mut previous_row_end = 0usize;
        for (row_start, run_image) in band_specs.iter().copied() {
            if run_image.width() as usize != width
                || row_start < previous_row_end
                || row_start.saturating_add(run_image.height() as usize) > height
            {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "parallel compact run band dimensions are not compatible",
                });
            }
            previous_row_end = row_start + run_image.height() as usize;
        }

        let connectivity = self.connectivity;
        let algorithm = self.algorithm;
        let group_size = band_specs.len().div_ceil(group_count);
        let group_ranges = (0..group_count)
            .filter_map(|group_index| {
                let start = group_index.saturating_mul(group_size);
                let end = start.saturating_add(group_size).min(band_specs.len());
                (start < end).then_some((start, end))
            })
            .collect::<Vec<_>>();
        let output_results = workers[..group_ranges.len()]
            .par_iter_mut()
            .zip(group_ranges.par_iter().enumerate())
            .map(|(worker, (group_index, &(start, end)))| {
                worker.connectivity = connectivity;
                worker.algorithm = algorithm;
                worker.collect_compact_run_band_group_without_label_image(
                    &band_specs[start..end],
                    group_index,
                    width,
                    height,
                )
            })
            .collect::<Vec<_>>();

        let mut outputs = Vec::with_capacity(output_results.len());
        let mut total_scan_ns = 0u128;
        let mut total_finalize_ns = 0u128;
        let mut run_count = 0usize;
        let mut zero_overlap_run_count = 0usize;
        let mut single_overlap_run_count = 0usize;
        let mut multi_overlap_run_count = 0usize;
        let mut union_count = 0usize;
        let mut scan_counters = CclScanCounters::default();
        let mut row_scan_ns = 0u128;
        let mut run_emit_ns = 0u128;
        let mut overlap_resolve_ns = 0u128;
        let mut component_stat_update_ns = 0u128;
        let mut component_offset = 0u32;

        for result in output_results {
            let mut output = result?;
            output.component_offset = component_offset;
            component_offset = component_offset.saturating_add(output.components.len() as u32);
            let diagnostics = output.diagnostics;
            total_scan_ns = total_scan_ns.saturating_add(diagnostics.scan_ns);
            total_finalize_ns = total_finalize_ns.saturating_add(diagnostics.finalize_ns);
            run_count = run_count.saturating_add(diagnostics.run_count);
            zero_overlap_run_count =
                zero_overlap_run_count.saturating_add(diagnostics.zero_overlap_run_count);
            single_overlap_run_count =
                single_overlap_run_count.saturating_add(diagnostics.single_overlap_run_count);
            multi_overlap_run_count =
                multi_overlap_run_count.saturating_add(diagnostics.multi_overlap_run_count);
            union_count = union_count.saturating_add(diagnostics.union_count);
            scan_counters.previous_index_advance_count = scan_counters
                .previous_index_advance_count
                .saturating_add(diagnostics.previous_index_advance_count);
            scan_counters.overlap_scan_iteration_count = scan_counters
                .overlap_scan_iteration_count
                .saturating_add(diagnostics.overlap_scan_iteration_count);
            scan_counters.root_find_count = scan_counters
                .root_find_count
                .saturating_add(diagnostics.root_find_count);
            scan_counters.root_canonical_hit_count = scan_counters
                .root_canonical_hit_count
                .saturating_add(diagnostics.root_canonical_hit_count);
            scan_counters.root_full_walk_count = scan_counters
                .root_full_walk_count
                .saturating_add(diagnostics.root_full_walk_count);
            scan_counters.union_attempt_count = scan_counters
                .union_attempt_count
                .saturating_add(diagnostics.union_attempt_count);
            scan_counters.parent_rewrite_count = scan_counters
                .parent_rewrite_count
                .saturating_add(diagnostics.parent_rewrite_count);
            row_scan_ns = row_scan_ns.saturating_add(diagnostics.row_scan_ns);
            run_emit_ns = run_emit_ns.saturating_add(diagnostics.run_emit_ns);
            overlap_resolve_ns = overlap_resolve_ns.saturating_add(diagnostics.overlap_resolve_ns);
            component_stat_update_ns =
                component_stat_update_ns.saturating_add(diagnostics.component_stat_update_ns);
            outputs.push(output);
        }

        let merge_start = Instant::now();
        self.components.items.clear();
        let component_count: usize = outputs.iter().map(|output| output.components.len()).sum();
        self.parent_labels.clear();
        self.parent_labels
            .resize(component_count.saturating_add(1), 0);
        for (label, parent) in self.parent_labels.iter_mut().enumerate() {
            *parent = label as u32;
        }

        for pair in outputs.windows(2) {
            let upper = &pair[0];
            let lower = &pair[1];
            if upper
                .last_boundary_runs
                .first()
                .zip(lower.first_boundary_runs.first())
                .is_some_and(|(upper_run, lower_run)| upper_run.y.saturating_add(1) != lower_run.y)
            {
                continue;
            }
            let upper_offset = upper.component_offset;
            let lower_offset = lower.component_offset;
            let mut lower_index = 0usize;
            for upper_run in &upper.last_boundary_runs {
                let skip_before_x = match self.connectivity {
                    Connectivity::Four => upper_run.start_x,
                    Connectivity::Eight => upper_run.start_x.saturating_sub(1),
                };
                let break_after_x = match self.connectivity {
                    Connectivity::Four => upper_run.end_x,
                    Connectivity::Eight => upper_run.end_x.saturating_add(1),
                };
                while lower
                    .first_boundary_runs
                    .get(lower_index)
                    .is_some_and(|lower_run| lower_run.end_x < skip_before_x)
                {
                    lower_index += 1;
                }
                let mut scan = lower_index;
                while let Some(lower_run) = lower.first_boundary_runs.get(scan).copied() {
                    if lower_run.start_x > break_after_x {
                        break;
                    }
                    if upper_run.overlaps_or_touches(lower_run, self.connectivity) {
                        union_labels(
                            &mut self.parent_labels,
                            upper_offset.saturating_add(upper_run.local_label),
                            lower_offset.saturating_add(lower_run.local_label),
                        );
                        union_count = union_count.saturating_add(1);
                    }
                    scan += 1;
                }
            }
        }

        self.final_labels.clear();
        self.final_labels
            .resize(component_count.saturating_add(1), 0);
        let mut next_final_label = 1u32;
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let mut filter_ns = 0u128;
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let filter_ns = 0u128;
        for output in outputs {
            for local in output.components {
                let flat_label = output.component_offset.saturating_add(local.local_label);
                let root = find_label(&mut self.parent_labels, flat_label) as usize;
                let final_label = if self.final_labels[root] == 0 {
                    let label = next_final_label;
                    next_final_label = next_final_label.saturating_add(1);
                    self.final_labels[root] = label;
                    self.components.items.push(Component {
                        label,
                        area: 0,
                        min_x: u32::MAX,
                        min_y: u32::MAX,
                        max_x: 0,
                        max_y: 0,
                    });
                    label
                } else {
                    self.final_labels[root]
                };
                let output_index = final_label.saturating_sub(1) as usize;
                let component = &mut self.components.items[output_index];
                component.label = final_label;
                component.area = component.area.saturating_add(local.component.area);
                component.min_x = component.min_x.min(local.component.min_x);
                component.min_y = component.min_y.min(local.component.min_y);
                component.max_x = component.max_x.max(local.component.max_x);
                component.max_y = component.max_y.max(local.component.max_y);
            }
        }
        let merged_component_count = self.components.items.len();

        if let Some(filter) = filter {
            #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
            let filter_start = Instant::now();
            self.components
                .items
                .retain(|component| component_matches_filter(*component, filter));
            #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
            {
                filter_ns = filter_start.elapsed().as_nanos();
            }
        }
        let merge_ns = merge_start.elapsed().as_nanos();

        self.width = width;
        self.height = height;
        self.origin_x = 0;
        self.origin_y = 0;
        self.labels.clear();
        self.diagnostics = ConnectedComponentsDiagnostics {
            component_count: merged_component_count,
            run_count,
            zero_overlap_run_count,
            single_overlap_run_count,
            multi_overlap_run_count,
            union_count,
            previous_index_advance_count: scan_counters.previous_index_advance_count,
            overlap_scan_iteration_count: scan_counters.overlap_scan_iteration_count,
            root_find_count: scan_counters.root_find_count,
            root_canonical_hit_count: scan_counters.root_canonical_hit_count,
            root_full_walk_count: scan_counters.root_full_walk_count,
            union_attempt_count: scan_counters.union_attempt_count,
            parent_rewrite_count: scan_counters.parent_rewrite_count,
            queue_high_water: 0,
            label_width_bits: 32,
            label_bytes: 0,
            scan_ns: total_scan_ns,
            finalize_ns: total_finalize_ns.saturating_add(merge_ns),
            row_scan_ns,
            run_emit_ns,
            overlap_resolve_ns,
            component_stat_update_ns,
            filter_ns,
            final_compact_ns: total_finalize_ns
                .saturating_add(merge_ns)
                .saturating_sub(filter_ns),
        };
        Ok(&self.components)
    }

    pub fn apply_run_length_banded_without_label_image_with_component_filter(
        &mut self,
        args: ConnectedComponentsArgs<'_>,
        requested_bands: usize,
        filter: Option<ComponentFilterConfig>,
    ) -> EidosResult<&Components> {
        validate_mask_dst(args.mask)?;
        let rows = args.mask.as_frame().visible_rows(0)?;
        let width = rows.row_bytes();
        let height = rows.len();
        let plan = CclBandPlan::new(width as u32, height as u32, requested_bands);
        if plan.bands.len() <= 1 {
            return self.apply_run_length_rows_without_label_image_online_with_filter(
                &rows, width, height, 0, 0, filter,
            );
        }

        let mut outputs = Vec::with_capacity(plan.bands.len());
        let mut total_scan_ns = 0u128;
        let mut total_finalize_ns = 0u128;
        let mut run_count = 0usize;
        let mut zero_overlap_run_count = 0usize;
        let mut single_overlap_run_count = 0usize;
        let mut multi_overlap_run_count = 0usize;
        let mut union_count = 0usize;
        let mut scan_counters = CclScanCounters::default();
        let mut row_scan_ns = 0u128;
        let mut run_emit_ns = 0u128;
        let mut overlap_resolve_ns = 0u128;
        let mut component_stat_update_ns = 0u128;
        let mut component_offset = 0u32;

        for band in plan.bands.iter().copied() {
            let mut output = self.collect_run_length_band_without_label_image(
                &rows,
                width,
                band,
                0,
                band.start_y,
            )?;
            output.component_offset = component_offset;
            component_offset = component_offset.saturating_add(output.components.len() as u32);
            let diagnostics = output.diagnostics;
            total_scan_ns = total_scan_ns.saturating_add(diagnostics.scan_ns);
            total_finalize_ns = total_finalize_ns.saturating_add(diagnostics.finalize_ns);
            run_count = run_count.saturating_add(diagnostics.run_count);
            zero_overlap_run_count =
                zero_overlap_run_count.saturating_add(diagnostics.zero_overlap_run_count);
            single_overlap_run_count =
                single_overlap_run_count.saturating_add(diagnostics.single_overlap_run_count);
            multi_overlap_run_count =
                multi_overlap_run_count.saturating_add(diagnostics.multi_overlap_run_count);
            union_count = union_count.saturating_add(diagnostics.union_count);
            scan_counters.previous_index_advance_count = scan_counters
                .previous_index_advance_count
                .saturating_add(diagnostics.previous_index_advance_count);
            scan_counters.overlap_scan_iteration_count = scan_counters
                .overlap_scan_iteration_count
                .saturating_add(diagnostics.overlap_scan_iteration_count);
            scan_counters.root_find_count = scan_counters
                .root_find_count
                .saturating_add(diagnostics.root_find_count);
            scan_counters.root_canonical_hit_count = scan_counters
                .root_canonical_hit_count
                .saturating_add(diagnostics.root_canonical_hit_count);
            scan_counters.root_full_walk_count = scan_counters
                .root_full_walk_count
                .saturating_add(diagnostics.root_full_walk_count);
            scan_counters.union_attempt_count = scan_counters
                .union_attempt_count
                .saturating_add(diagnostics.union_attempt_count);
            scan_counters.parent_rewrite_count = scan_counters
                .parent_rewrite_count
                .saturating_add(diagnostics.parent_rewrite_count);
            row_scan_ns = row_scan_ns.saturating_add(diagnostics.row_scan_ns);
            run_emit_ns = run_emit_ns.saturating_add(diagnostics.run_emit_ns);
            overlap_resolve_ns = overlap_resolve_ns.saturating_add(diagnostics.overlap_resolve_ns);
            component_stat_update_ns =
                component_stat_update_ns.saturating_add(diagnostics.component_stat_update_ns);
            outputs.push(output);
        }

        let merge_start = Instant::now();
        self.components.items.clear();
        let component_count: usize = outputs.iter().map(|output| output.components.len()).sum();
        self.parent_labels.clear();
        self.parent_labels
            .resize(component_count.saturating_add(1), 0);
        for (label, parent) in self.parent_labels.iter_mut().enumerate() {
            *parent = label as u32;
        }

        for pair in outputs.windows(2) {
            let upper = &pair[0];
            let lower = &pair[1];
            let upper_offset = upper.component_offset;
            let lower_offset = lower.component_offset;
            let mut lower_index = 0usize;
            for upper_run in &upper.last_boundary_runs {
                let skip_before_x = match self.connectivity {
                    Connectivity::Four => upper_run.start_x,
                    Connectivity::Eight => upper_run.start_x.saturating_sub(1),
                };
                let break_after_x = match self.connectivity {
                    Connectivity::Four => upper_run.end_x,
                    Connectivity::Eight => upper_run.end_x.saturating_add(1),
                };
                while lower
                    .first_boundary_runs
                    .get(lower_index)
                    .is_some_and(|lower_run| lower_run.end_x < skip_before_x)
                {
                    lower_index += 1;
                }
                let mut scan = lower_index;
                while let Some(lower_run) = lower.first_boundary_runs.get(scan).copied() {
                    if lower_run.start_x > break_after_x {
                        break;
                    }
                    if upper_run.overlaps_or_touches(lower_run, self.connectivity) {
                        union_labels(
                            &mut self.parent_labels,
                            upper_offset.saturating_add(upper_run.local_label),
                            lower_offset.saturating_add(lower_run.local_label),
                        );
                        union_count = union_count.saturating_add(1);
                    }
                    scan += 1;
                }
            }
        }

        self.final_labels.clear();
        self.final_labels
            .resize(component_count.saturating_add(1), 0);
        let mut next_final_label = 1u32;
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let mut filter_ns = 0u128;
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let filter_ns = 0u128;
        for output in outputs {
            for local in output.components {
                let flat_label = output.component_offset.saturating_add(local.local_label);
                let root = find_label(&mut self.parent_labels, flat_label) as usize;
                let final_label = if self.final_labels[root] == 0 {
                    let label = next_final_label;
                    next_final_label = next_final_label.saturating_add(1);
                    self.final_labels[root] = label;
                    self.components.items.push(Component {
                        label,
                        area: 0,
                        min_x: u32::MAX,
                        min_y: u32::MAX,
                        max_x: 0,
                        max_y: 0,
                    });
                    label
                } else {
                    self.final_labels[root]
                };
                let output_index = final_label.saturating_sub(1) as usize;
                let component = &mut self.components.items[output_index];
                component.label = final_label;
                component.area = component.area.saturating_add(local.component.area);
                component.min_x = component.min_x.min(local.component.min_x);
                component.min_y = component.min_y.min(local.component.min_y);
                component.max_x = component.max_x.max(local.component.max_x);
                component.max_y = component.max_y.max(local.component.max_y);
            }
        }
        let merged_component_count = self.components.items.len();

        if let Some(filter) = filter {
            #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
            let filter_start = Instant::now();
            self.components
                .items
                .retain(|component| component_matches_filter(*component, filter));
            #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
            {
                filter_ns = filter_start.elapsed().as_nanos();
            }
        }
        let merge_ns = merge_start.elapsed().as_nanos();

        self.width = width;
        self.height = height;
        self.origin_x = 0;
        self.origin_y = 0;
        self.labels.clear();
        self.diagnostics = ConnectedComponentsDiagnostics {
            component_count: merged_component_count,
            run_count,
            zero_overlap_run_count,
            single_overlap_run_count,
            multi_overlap_run_count,
            union_count,
            previous_index_advance_count: scan_counters.previous_index_advance_count,
            overlap_scan_iteration_count: scan_counters.overlap_scan_iteration_count,
            root_find_count: scan_counters.root_find_count,
            root_canonical_hit_count: scan_counters.root_canonical_hit_count,
            root_full_walk_count: scan_counters.root_full_walk_count,
            union_attempt_count: scan_counters.union_attempt_count,
            parent_rewrite_count: scan_counters.parent_rewrite_count,
            queue_high_water: 0,
            label_width_bits: 32,
            label_bytes: 0,
            scan_ns: total_scan_ns,
            finalize_ns: total_finalize_ns.saturating_add(merge_ns),
            row_scan_ns,
            run_emit_ns,
            overlap_resolve_ns,
            component_stat_update_ns,
            filter_ns,
            final_compact_ns: total_finalize_ns
                .saturating_add(merge_ns)
                .saturating_sub(filter_ns),
        };
        Ok(&self.components)
    }

    fn apply_run_length_rows<R: ComponentRowSource + ?Sized>(
        &mut self,
        mask_rows: &R,
        width: usize,
        height: usize,
        x_offset: u32,
        y_offset: u32,
    ) -> EidosResult<&Components> {
        self.apply_run_length_rows_with_label_policy(
            mask_rows, width, height, x_offset, y_offset, true,
        )
    }

    fn apply_run_length_rows_with_label_policy<R: ComponentRowSource + ?Sized>(
        &mut self,
        mask_rows: &R,
        width: usize,
        height: usize,
        x_offset: u32,
        y_offset: u32,
        write_label_image: bool,
    ) -> EidosResult<&Components> {
        self.prepare_run_length_state(width, height, x_offset, y_offset, write_label_image)?;
        self.parent_labels.push(0);
        let mut next_label = 1u32;
        let scan_start = Instant::now();
        #[cfg(all(
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64"),
            not(all(feature = "neon", target_arch = "aarch64"))
        ))]
        let next_run = x86::best_next_foreground_run();
        for y in 0..height {
            let row = mask_rows.row(y, "component RLE scan row is outside frame data")?;
            self.current_runs.clear();
            let mut x = 0usize;
            let mut previous_index = 0usize;
            while let Some((start_x, end_exclusive)) =
                selected_next_foreground_run!(row, x, width, next_run)
            {
                x = end_exclusive;
                let end_x = end_exclusive - 1;
                let label = next_label;
                next_label = next_label.saturating_add(1);
                self.parent_labels.push(label);
                let run = ComponentRun {
                    y: y as u16,
                    start_x: start_x as u16,
                    end_x: end_x as u16,
                    label,
                };
                union_touching_previous_runs(
                    self.connectivity,
                    run,
                    &self.previous_runs,
                    &mut previous_index,
                    &mut self.parent_labels,
                );
                self.current_runs.push(run);
                self.runs.push(run);
            }
            std::mem::swap(&mut self.previous_runs, &mut self.current_runs);
        }
        let scan_ns = scan_start.elapsed().as_nanos();

        self.finalize_run_components(
            width,
            next_label,
            x_offset,
            y_offset,
            write_label_image,
            scan_ns,
        )
    }

    fn prepare_label_image_state(
        &mut self,
        width: usize,
        height: usize,
        x_offset: u32,
        y_offset: u32,
    ) -> EidosResult<()> {
        let pixels = width
            .checked_mul(height)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "component label buffer size overflowed",
            })?;
        if width > u32::MAX as usize || height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component coordinates exceed u32 capacity",
            });
        }
        self.labels.clear();
        self.labels.resize(pixels, 0);
        self.components.items.clear();
        self.width = width;
        self.height = height;
        self.origin_x = x_offset;
        self.origin_y = y_offset;
        self.parent_labels.clear();
        self.final_labels.clear();
        Ok(())
    }

    fn apply_block_decision_tree_rows<R: ComponentRowSource + ?Sized>(
        &mut self,
        mask_rows: &R,
        width: usize,
        height: usize,
        x_offset: u32,
        y_offset: u32,
    ) -> EidosResult<&Components> {
        self.prepare_label_image_state(width, height, x_offset, y_offset)?;
        self.parent_labels.push(0);
        let mut next_label = 1u32;
        let scan_start = Instant::now();

        for block_y in (0..height).step_by(2) {
            let block_height = (height - block_y).min(2);
            for block_x in (0..width).step_by(2) {
                let block_width = (width - block_x).min(2);
                for dy in 0..block_height {
                    let y = block_y + dy;
                    let row = mask_rows
                        .row(y, "component block decision tree row is outside frame data")?;
                    for dx in 0..block_width {
                        let x = block_x + dx;
                        if row[x] == 0 {
                            continue;
                        }
                        let index = y * width + x;
                        let label = block_decision_tree_label(
                            self.connectivity,
                            &mut self.parent_labels,
                            &self.labels,
                            width,
                            height,
                            x,
                            y,
                            block_y,
                            dy,
                            &mut next_label,
                        );
                        self.labels[index] = label;
                    }
                }
            }
        }
        let scan_ns = scan_start.elapsed().as_nanos();
        self.finalize_label_image_components(next_label, x_offset, y_offset, scan_ns, 0, 32)
    }

    fn finalize_label_image_components(
        &mut self,
        next_label: u32,
        x_offset: u32,
        y_offset: u32,
        scan_ns: u128,
        run_count: usize,
        label_width_bits: u8,
    ) -> EidosResult<&Components> {
        let finalize_start = Instant::now();
        self.final_labels.clear();
        self.final_labels.resize(next_label as usize, 0);
        let mut next_final_label = 1u32;

        for y in 0..self.height {
            for x in 0..self.width {
                let index = y * self.width + x;
                let raw_label = self.labels[index];
                if raw_label == 0 {
                    continue;
                }
                let root = find_label(&mut self.parent_labels, raw_label) as usize;
                let final_label = if self.final_labels[root] == 0 {
                    let label = next_final_label;
                    next_final_label = next_final_label.saturating_add(1);
                    self.components.items.push(Component {
                        label,
                        area: 0,
                        min_x: x_offset.saturating_add(x as u32),
                        min_y: y_offset.saturating_add(y as u32),
                        max_x: x_offset.saturating_add(x as u32),
                        max_y: y_offset.saturating_add(y as u32),
                    });
                    self.final_labels[root] = label;
                    label
                } else {
                    self.final_labels[root]
                };
                self.labels[index] = final_label;
                let component = self
                    .components
                    .items
                    .get_mut(final_label.saturating_sub(1) as usize)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "component label image index is outside component table",
                    })?;
                component.area = component.area.saturating_add(1);
                component.min_x = component.min_x.min(x_offset.saturating_add(x as u32));
                component.min_y = component.min_y.min(y_offset.saturating_add(y as u32));
                component.max_x = component.max_x.max(x_offset.saturating_add(x as u32));
                component.max_y = component.max_y.max(y_offset.saturating_add(y as u32));
            }
        }

        self.diagnostics = ConnectedComponentsDiagnostics {
            component_count: self.components.items.len(),
            run_count,
            zero_overlap_run_count: 0,
            single_overlap_run_count: 0,
            multi_overlap_run_count: 0,
            union_count: 0,
            previous_index_advance_count: 0,
            overlap_scan_iteration_count: 0,
            root_find_count: 0,
            root_canonical_hit_count: 0,
            root_full_walk_count: 0,
            union_attempt_count: 0,
            parent_rewrite_count: 0,
            queue_high_water: 0,
            label_width_bits,
            label_bytes: self.labels.capacity().saturating_mul(size_of::<u32>()),
            scan_ns,
            finalize_ns: finalize_start.elapsed().as_nanos(),
            row_scan_ns: 0,
            run_emit_ns: 0,
            overlap_resolve_ns: 0,
            component_stat_update_ns: 0,
            filter_ns: 0,
            final_compact_ns: 0,
        };
        Ok(&self.components)
    }

    fn apply_bitmask_without_label_image_online_with_filter(
        &mut self,
        bitmask: &BitMaskImage,
        filter: Option<ComponentFilterConfig>,
    ) -> EidosResult<&Components> {
        let width = bitmask.width() as usize;
        let height = bitmask.height() as usize;
        self.prepare_run_length_state(width, height, 0, 0, false)?;
        self.compact_parent_labels.push(0);
        let estimated_runs = width.saturating_mul(height).saturating_div(64).min(8192);
        self.compact_parent_labels.reserve(estimated_runs);
        self.compact_previous_runs.reserve(width.div_ceil(2));
        self.compact_current_runs.reserve(width.div_ceil(2));
        self.provisional_components.clear();
        self.provisional_components.reserve(estimated_runs);
        self.provisional_components
            .push(ProvisionalComponent::default());
        let mut next_label = 1u32;
        let mut run_count = 0usize;
        let mut zero_overlap_run_count = 0usize;
        let mut single_overlap_run_count = 0usize;
        let mut multi_overlap_run_count = 0usize;
        let mut union_count = 0usize;
        let mut scan_timings = CclScanTimings::default();
        let mut scan_counters = CclScanCounters::default();
        let row_scan_ns = 0u128;
        let run_emit_ns = 0u128;
        let filter_ns = 0u128;
        let scan_start = Instant::now();
        let full_word_rows = (width & 63) == 0;

        for y in 0..height {
            self.compact_current_runs.clear();
            let mut previous_index = 0usize;
            let mut x = 0usize;
            let words = bitmask.row_words(y as u32);
            while let Some((start_x, end_exclusive)) = if full_word_rows {
                next_bitmask_foreground_run_full_words(words, width, x)
            } else {
                next_bitmask_foreground_run(words, width, x)
            } {
                x = end_exclusive;
                if next_label > u16::MAX as u32 {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "bitmask CCL exceeded u16 provisional label capacity",
                    });
                }
                let mut run = CompactComponentRun {
                    start_x: start_x as u16,
                    end_x: end_exclusive.saturating_sub(1) as u16,
                    label: 0,
                };
                let overlap = if self.connectivity == Connectivity::Four {
                    #[cfg(not(any(
                        feature = "ccl-run-counters",
                        feature = "ccl-root-hit-diagnostics",
                        all(feature = "metrics", feature = "ccl-substage-timing")
                    )))]
                    {
                        assign_compact_run_label_four_with_components_fast(
                            &mut run,
                            y as u16,
                            &self.compact_previous_runs,
                            &mut previous_index,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                        )
                    }
                    #[cfg(any(
                        feature = "ccl-run-counters",
                        feature = "ccl-root-hit-diagnostics",
                        all(feature = "metrics", feature = "ccl-substage-timing")
                    ))]
                    assign_compact_run_label_four_with_components(
                        &mut run,
                        y as u16,
                        &self.compact_previous_runs,
                        &mut previous_index,
                        &mut self.compact_parent_labels,
                        &mut self.provisional_components,
                        &mut next_label,
                        &mut scan_timings,
                        &mut scan_counters,
                    )
                } else {
                    assign_compact_run_label_with_components(
                        self.connectivity,
                        &mut run,
                        y as u16,
                        &self.compact_previous_runs,
                        &mut previous_index,
                        &mut self.compact_parent_labels,
                        &mut self.provisional_components,
                        &mut next_label,
                        &mut scan_timings,
                        &mut scan_counters,
                    )
                };
                match overlap {
                    CompactRunOverlap::Zero => increment_ccl_counter!(zero_overlap_run_count),
                    CompactRunOverlap::Single => increment_ccl_counter!(single_overlap_run_count),
                    CompactRunOverlap::Multi { unions } => {
                        increment_ccl_counter!(multi_overlap_run_count);
                        add_ccl_counter!(union_count, unions);
                    }
                }
                self.compact_current_runs.push(run);
                run_count = run_count.saturating_add(1);
            }
            std::mem::swap(
                &mut self.compact_previous_runs,
                &mut self.compact_current_runs,
            );
        }
        let scan_ns = scan_start.elapsed().as_nanos();

        let finalize_start = Instant::now();
        self.components.items.clear();
        let mut next_final_label = 1u32;
        let mut total_component_count = 0usize;
        for provisional in self.provisional_components.iter().copied().skip(1) {
            if provisional.area == 0 {
                continue;
            }
            total_component_count = total_component_count.saturating_add(1);
            if filter.is_some_and(|filter| {
                !component_stats_match_filter(
                    provisional.area,
                    provisional.min_x as u32,
                    provisional.min_y as u32,
                    provisional.max_x as u32,
                    provisional.max_y as u32,
                    filter,
                )
            }) {
                continue;
            }
            next_final_label = next_final_label.saturating_add(1);
            self.components.items.push(Component {
                label: next_final_label.saturating_sub(1),
                area: provisional.area,
                min_x: provisional.min_x as u32,
                min_y: provisional.min_y as u32,
                max_x: provisional.max_x as u32,
                max_y: provisional.max_y as u32,
            });
        }
        let finalize_ns = finalize_start.elapsed().as_nanos();

        self.diagnostics = ConnectedComponentsDiagnostics {
            component_count: total_component_count,
            run_count,
            zero_overlap_run_count,
            single_overlap_run_count,
            multi_overlap_run_count,
            union_count,
            previous_index_advance_count: scan_counters.previous_index_advance_count,
            overlap_scan_iteration_count: scan_counters.overlap_scan_iteration_count,
            root_find_count: scan_counters.root_find_count,
            root_canonical_hit_count: scan_counters.root_canonical_hit_count,
            root_full_walk_count: scan_counters.root_full_walk_count,
            union_attempt_count: scan_counters.union_attempt_count,
            parent_rewrite_count: scan_counters.parent_rewrite_count,
            queue_high_water: 0,
            label_width_bits: 32,
            label_bytes: 0,
            scan_ns,
            finalize_ns,
            row_scan_ns,
            run_emit_ns,
            overlap_resolve_ns: scan_timings.overlap_resolve_ns,
            component_stat_update_ns: scan_timings.component_stat_update_ns,
            filter_ns,
            final_compact_ns: finalize_ns.saturating_sub(filter_ns),
        };
        Ok(&self.components)
    }

    fn apply_run_length_rows_without_label_image_online<R: ComponentRowSource + ?Sized>(
        &mut self,
        mask_rows: &R,
        width: usize,
        height: usize,
        x_offset: u32,
        y_offset: u32,
    ) -> EidosResult<&Components> {
        self.apply_run_length_rows_without_label_image_online_with_filter(
            mask_rows, width, height, x_offset, y_offset, None,
        )
    }

    fn apply_run_length_rows_without_label_image_online_with_filter<
        R: ComponentRowSource + ?Sized,
    >(
        &mut self,
        mask_rows: &R,
        width: usize,
        height: usize,
        x_offset: u32,
        y_offset: u32,
        filter: Option<ComponentFilterConfig>,
    ) -> EidosResult<&Components> {
        self.prepare_run_length_state(width, height, x_offset, y_offset, false)?;
        self.compact_parent_labels.push(0);
        self.provisional_components.clear();
        self.provisional_components
            .push(ProvisionalComponent::default());
        let mut next_label = 1u32;
        let mut run_count = 0usize;
        let mut zero_overlap_run_count = 0usize;
        let mut single_overlap_run_count = 0usize;
        let mut multi_overlap_run_count = 0usize;
        let mut union_count = 0usize;
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let mut row_scan_ns = 0u128;
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let row_scan_ns = 0u128;
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let mut run_emit_ns = 0u128;
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let run_emit_ns = 0u128;
        let mut scan_timings = CclScanTimings::default();
        let mut scan_counters = CclScanCounters::default();
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let mut filter_ns = 0u128;
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let filter_ns = 0u128;
        let scan_start = Instant::now();
        #[cfg(all(
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64"),
            not(all(feature = "neon", target_arch = "aarch64"))
        ))]
        let next_run = x86::best_next_foreground_run();
        for y in 0..height {
            let row = mask_rows.row(y, "component RLE scan row is outside frame data")?;
            self.compact_current_runs.clear();
            let mut x = 0usize;
            let mut previous_index = 0usize;
            loop {
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                let row_scan_start = Instant::now();
                let next_run_result = selected_next_foreground_run!(row, x, width, next_run);
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                {
                    row_scan_ns = row_scan_ns.saturating_add(row_scan_start.elapsed().as_nanos());
                }
                let Some((start_x, end_exclusive)) = next_run_result else {
                    break;
                };
                x = end_exclusive;
                let end_x = end_exclusive - 1;
                if next_label > u16::MAX as u32 {
                    return self.apply_run_length_rows_with_label_policy(
                        mask_rows, width, height, x_offset, y_offset, false,
                    );
                }
                let mut run = CompactComponentRun {
                    start_x: start_x as u16,
                    end_x: end_x as u16,
                    label: 0,
                };
                let overlap = if self.connectivity == Connectivity::Four {
                    assign_compact_run_label_four_with_components(
                        &mut run,
                        y as u16,
                        &self.compact_previous_runs,
                        &mut previous_index,
                        &mut self.compact_parent_labels,
                        &mut self.provisional_components,
                        &mut next_label,
                        &mut scan_timings,
                        &mut scan_counters,
                    )
                } else {
                    assign_compact_run_label_with_components(
                        self.connectivity,
                        &mut run,
                        y as u16,
                        &self.compact_previous_runs,
                        &mut previous_index,
                        &mut self.compact_parent_labels,
                        &mut self.provisional_components,
                        &mut next_label,
                        &mut scan_timings,
                        &mut scan_counters,
                    )
                };
                match overlap {
                    CompactRunOverlap::Zero => {
                        increment_ccl_counter!(zero_overlap_run_count);
                    }
                    CompactRunOverlap::Single => {
                        increment_ccl_counter!(single_overlap_run_count);
                    }
                    CompactRunOverlap::Multi { unions } => {
                        increment_ccl_counter!(multi_overlap_run_count);
                        add_ccl_counter!(union_count, unions);
                    }
                }
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                let run_emit_start = Instant::now();
                self.compact_current_runs.push(run);
                run_count = run_count.saturating_add(1);
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                {
                    run_emit_ns = run_emit_ns.saturating_add(run_emit_start.elapsed().as_nanos());
                }
            }
            std::mem::swap(
                &mut self.compact_previous_runs,
                &mut self.compact_current_runs,
            );
        }
        let scan_ns = scan_start.elapsed().as_nanos();

        let finalize_start = Instant::now();
        self.components.items.clear();
        let mut next_final_label = 1u32;
        let mut total_component_count = 0usize;
        for provisional in self.provisional_components.iter().copied().skip(1) {
            if provisional.area == 0 {
                continue;
            }
            total_component_count = total_component_count.saturating_add(1);
            #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
            let filter_start = Instant::now();
            if filter.is_some_and(|filter| {
                !component_stats_match_filter(
                    provisional.area,
                    provisional.min_x as u32,
                    provisional.min_y as u32,
                    provisional.max_x as u32,
                    provisional.max_y as u32,
                    filter,
                )
            }) {
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                {
                    filter_ns = filter_ns.saturating_add(filter_start.elapsed().as_nanos());
                }
                continue;
            }
            #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
            {
                filter_ns = filter_ns.saturating_add(filter_start.elapsed().as_nanos());
            }
            next_final_label = next_final_label.saturating_add(1);
            self.components.items.push(Component {
                label: next_final_label.saturating_sub(1),
                area: provisional.area,
                min_x: x_offset.saturating_add(provisional.min_x as u32),
                min_y: y_offset.saturating_add(provisional.min_y as u32),
                max_x: x_offset.saturating_add(provisional.max_x as u32),
                max_y: y_offset.saturating_add(provisional.max_y as u32),
            });
        }
        let finalize_ns = finalize_start.elapsed().as_nanos();

        self.diagnostics = ConnectedComponentsDiagnostics {
            component_count: total_component_count,
            run_count,
            zero_overlap_run_count,
            single_overlap_run_count,
            multi_overlap_run_count,
            union_count,
            previous_index_advance_count: scan_counters.previous_index_advance_count,
            overlap_scan_iteration_count: scan_counters.overlap_scan_iteration_count,
            root_find_count: scan_counters.root_find_count,
            root_canonical_hit_count: scan_counters.root_canonical_hit_count,
            root_full_walk_count: scan_counters.root_full_walk_count,
            union_attempt_count: scan_counters.union_attempt_count,
            parent_rewrite_count: scan_counters.parent_rewrite_count,
            queue_high_water: 0,
            label_width_bits: 32,
            label_bytes: 0,
            scan_ns,
            finalize_ns,
            row_scan_ns,
            run_emit_ns,
            overlap_resolve_ns: scan_timings.overlap_resolve_ns,
            component_stat_update_ns: scan_timings.component_stat_update_ns,
            filter_ns,
            final_compact_ns: finalize_ns.saturating_sub(filter_ns),
        };
        Ok(&self.components)
    }

    #[cfg(feature = "rayon")]
    fn collect_compact_run_band_group_without_label_image(
        &mut self,
        bands: &[(usize, &CompactRunImage)],
        group_index: usize,
        frame_width: usize,
        frame_height: usize,
    ) -> EidosResult<CclBandOutput> {
        let Some((group_start, first_image)) = bands.first().copied() else {
            return Ok(CclBandOutput {
                component_offset: 0,
                components: Vec::new(),
                first_boundary_runs: Vec::new(),
                last_boundary_runs: Vec::new(),
                diagnostics: ConnectedComponentsDiagnostics::default(),
            });
        };
        let group_end = bands
            .last()
            .map(|(row_start, run_image)| row_start.saturating_add(run_image.height() as usize))
            .unwrap_or(group_start);
        if first_image.width() as usize != frame_width
            || group_start > group_end
            || group_end > frame_height
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "parallel compact run group dimensions are not compatible",
            });
        }

        let height = group_end.saturating_sub(group_start);
        self.prepare_run_length_state(frame_width, height, 0, group_start as u32, false)?;
        self.compact_parent_labels.push(0);
        let run_capacity = bands
            .iter()
            .map(|(_, run_image)| run_image.runs().len())
            .sum::<usize>();
        self.compact_parent_labels.reserve(run_capacity);
        self.provisional_components.clear();
        self.provisional_components.reserve(run_capacity.min(8192));
        self.provisional_components
            .push(ProvisionalComponent::default());
        let mut next_label = 1u32;
        let mut run_count = 0usize;
        let zero_overlap_run_count = 0usize;
        let single_overlap_run_count = 0usize;
        let multi_overlap_run_count = 0usize;
        let union_count = 0usize;
        let row_scan_ns = 0u128;
        let run_emit_ns = 0u128;
        let mut scan_timings = CclScanTimings::default();
        let mut scan_counters = CclScanCounters::default();
        let mut first_boundary_runs = Vec::new();
        let mut last_boundary_runs = Vec::new();
        let four_connected = self.connectivity == Connectivity::Four;
        let connectivity = self.connectivity;
        let scan_start = Instant::now();

        let mut expected_row = group_start;
        for (row_start, run_image) in bands.iter().copied() {
            if run_image.width() as usize != frame_width
                || row_start < expected_row
                || row_start.saturating_add(run_image.height() as usize) > group_end
            {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "parallel compact run group dimensions are not compatible",
                });
            }
            if row_start > expected_row {
                self.compact_previous_runs.clear();
            }
            expected_row = row_start + run_image.height() as usize;
            let row_offsets = run_image.row_offsets();
            let row_runs = run_image.runs();
            for image_y in 0..run_image.height() as usize {
                let global_y = row_start + image_y;
                let local_y = global_y - group_start;
                self.compact_current_runs.clear();
                let mut previous_index = 0usize;
                for row_run in row_runs[row_offsets[image_y]..row_offsets[image_y + 1]]
                    .iter()
                    .copied()
                {
                    debug_assert!(u32::from(row_run.end_x) <= run_image.width());
                    debug_assert!(!row_run.is_empty());
                    if next_label > u16::MAX as u32 {
                        return Err(EidosError::InvalidFrameDescriptor {
                            reason: "parallel compact run group CCL exceeded u16 provisional label capacity",
                        });
                    }
                    let mut run = CompactComponentRun {
                        start_x: row_run.start_x,
                        end_x: row_run.end_x.saturating_sub(1),
                        label: 0,
                    };
                    if four_connected {
                        assign_compact_run_label_four_with_components_fast_no_count(
                            &mut run,
                            local_y as u16,
                            &self.compact_previous_runs,
                            &mut previous_index,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                        );
                    } else {
                        let _ = assign_compact_run_label_with_components(
                            connectivity,
                            &mut run,
                            local_y as u16,
                            &self.compact_previous_runs,
                            &mut previous_index,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                            &mut scan_timings,
                            &mut scan_counters,
                        );
                    }
                    if global_y == group_start {
                        first_boundary_runs.push(CclBandBoundaryRun {
                            band_index: group_index,
                            local_label: run.label as u32,
                            y: group_start as u32,
                            start_x: run.start_x as u32,
                            end_x: run.end_x as u32,
                        });
                    }
                    if global_y + 1 == group_end {
                        last_boundary_runs.push(CclBandBoundaryRun {
                            band_index: group_index,
                            local_label: run.label as u32,
                            y: group_end.saturating_sub(1) as u32,
                            start_x: run.start_x as u32,
                            end_x: run.end_x as u32,
                        });
                    }
                    self.compact_current_runs.push(run);
                    run_count = run_count.saturating_add(1);
                }
                std::mem::swap(
                    &mut self.compact_previous_runs,
                    &mut self.compact_current_runs,
                );
            }
        }
        let scan_ns = scan_start.elapsed().as_nanos();

        let finalize_start = Instant::now();
        self.final_labels.clear();
        self.final_labels.resize(next_label as usize, 0);
        let mut components = Vec::new();
        let mut next_final_label = 1u32;
        let mut total_component_count = 0usize;
        for (raw_label, provisional) in self
            .provisional_components
            .iter()
            .copied()
            .enumerate()
            .skip(1)
        {
            if provisional.area == 0 {
                continue;
            }
            total_component_count = total_component_count.saturating_add(1);
            let root = find_label_u16(&mut self.compact_parent_labels, raw_label as u16) as usize;
            if self.final_labels[root] == 0 {
                self.final_labels[root] = next_final_label;
                next_final_label = next_final_label.saturating_add(1);
            }
            let local_label = self.final_labels[root];
            components.push(CclBandComponent {
                band_index: group_index,
                local_label,
                component: Component {
                    label: local_label,
                    area: provisional.area,
                    min_x: provisional.min_x as u32,
                    min_y: group_start.saturating_add(provisional.min_y as usize) as u32,
                    max_x: provisional.max_x as u32,
                    max_y: group_start.saturating_add(provisional.max_y as usize) as u32,
                },
            });
        }

        finalize_boundary_run_labels(
            &mut first_boundary_runs,
            &mut self.compact_parent_labels,
            &self.final_labels,
        );
        finalize_boundary_run_labels(
            &mut last_boundary_runs,
            &mut self.compact_parent_labels,
            &self.final_labels,
        );
        let finalize_ns = finalize_start.elapsed().as_nanos();

        Ok(CclBandOutput {
            component_offset: 0,
            components,
            first_boundary_runs,
            last_boundary_runs,
            diagnostics: ConnectedComponentsDiagnostics {
                component_count: total_component_count,
                run_count,
                zero_overlap_run_count,
                single_overlap_run_count,
                multi_overlap_run_count,
                union_count,
                previous_index_advance_count: scan_counters.previous_index_advance_count,
                overlap_scan_iteration_count: scan_counters.overlap_scan_iteration_count,
                root_find_count: scan_counters.root_find_count,
                root_canonical_hit_count: scan_counters.root_canonical_hit_count,
                root_full_walk_count: scan_counters.root_full_walk_count,
                union_attempt_count: scan_counters.union_attempt_count,
                parent_rewrite_count: scan_counters.parent_rewrite_count,
                queue_high_water: 0,
                label_width_bits: 32,
                label_bytes: 0,
                scan_ns,
                finalize_ns,
                row_scan_ns,
                run_emit_ns,
                overlap_resolve_ns: scan_timings.overlap_resolve_ns,
                component_stat_update_ns: scan_timings.component_stat_update_ns,
                filter_ns: 0,
                final_compact_ns: finalize_ns,
            },
        })
    }

    fn collect_run_length_band_without_label_image<R: ComponentRowSource + ?Sized>(
        &mut self,
        mask_rows: &R,
        width: usize,
        band: CclBandRange,
        x_offset: u32,
        y_offset: u32,
    ) -> EidosResult<CclBandOutput> {
        let height = band.height() as usize;
        self.prepare_run_length_state(width, height, x_offset, y_offset, false)?;
        self.compact_parent_labels.push(0);
        self.provisional_components.clear();
        self.provisional_components
            .push(ProvisionalComponent::default());
        let mut next_label = 1u32;
        let mut run_count = 0usize;
        let mut zero_overlap_run_count = 0usize;
        let mut single_overlap_run_count = 0usize;
        let mut multi_overlap_run_count = 0usize;
        let mut union_count = 0usize;
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let mut row_scan_ns = 0u128;
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let row_scan_ns = 0u128;
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let mut run_emit_ns = 0u128;
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let run_emit_ns = 0u128;
        let mut scan_timings = CclScanTimings::default();
        let mut scan_counters = CclScanCounters::default();
        let mut first_boundary_runs = Vec::new();
        let mut last_boundary_runs = Vec::new();
        let scan_start = Instant::now();
        #[cfg(all(
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64"),
            not(all(feature = "neon", target_arch = "aarch64"))
        ))]
        let next_run = x86::best_next_foreground_run();

        for local_y in 0..height {
            let global_y = band.start_y as usize + local_y;
            let row = mask_rows.row(global_y, "component band row is outside frame data")?;
            self.compact_current_runs.clear();
            let mut x = 0usize;
            let mut previous_index = 0usize;
            loop {
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                let row_scan_start = Instant::now();
                let next_run_result = selected_next_foreground_run!(row, x, width, next_run);
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                {
                    row_scan_ns = row_scan_ns.saturating_add(row_scan_start.elapsed().as_nanos());
                }
                let Some((start_x, end_exclusive)) = next_run_result else {
                    break;
                };
                x = end_exclusive;
                let end_x = end_exclusive - 1;
                if next_label > u16::MAX as u32 {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "banded component prototype exceeded compact local labels",
                    });
                }
                let mut run = CompactComponentRun {
                    start_x: start_x as u16,
                    end_x: end_x as u16,
                    label: 0,
                };
                let overlap = assign_compact_run_label_with_components(
                    self.connectivity,
                    &mut run,
                    local_y as u16,
                    &self.compact_previous_runs,
                    &mut previous_index,
                    &mut self.compact_parent_labels,
                    &mut self.provisional_components,
                    &mut next_label,
                    &mut scan_timings,
                    &mut scan_counters,
                );
                match overlap {
                    CompactRunOverlap::Zero => {
                        zero_overlap_run_count = zero_overlap_run_count.saturating_add(1);
                    }
                    CompactRunOverlap::Single => {
                        single_overlap_run_count = single_overlap_run_count.saturating_add(1);
                    }
                    CompactRunOverlap::Multi { unions } => {
                        multi_overlap_run_count = multi_overlap_run_count.saturating_add(1);
                        union_count = union_count.saturating_add(unions);
                    }
                }
                if local_y == 0 {
                    first_boundary_runs.push(CclBandBoundaryRun {
                        band_index: band.index,
                        local_label: run.label as u32,
                        y: band.start_y,
                        start_x: run.start_x as u32,
                        end_x: run.end_x as u32,
                    });
                }
                if local_y + 1 == height {
                    last_boundary_runs.push(CclBandBoundaryRun {
                        band_index: band.index,
                        local_label: run.label as u32,
                        y: band.end_y.saturating_sub(1),
                        start_x: run.start_x as u32,
                        end_x: run.end_x as u32,
                    });
                }
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                let run_emit_start = Instant::now();
                self.compact_current_runs.push(run);
                run_count = run_count.saturating_add(1);
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                {
                    run_emit_ns = run_emit_ns.saturating_add(run_emit_start.elapsed().as_nanos());
                }
            }
            std::mem::swap(
                &mut self.compact_previous_runs,
                &mut self.compact_current_runs,
            );
        }
        let scan_ns = scan_start.elapsed().as_nanos();

        let finalize_start = Instant::now();
        self.final_labels.clear();
        self.final_labels.resize(next_label as usize, 0);
        let mut components = Vec::new();
        let mut next_final_label = 1u32;
        let mut total_component_count = 0usize;
        for (raw_label, provisional) in self
            .provisional_components
            .iter()
            .copied()
            .enumerate()
            .skip(1)
        {
            if provisional.area == 0 {
                continue;
            }
            total_component_count = total_component_count.saturating_add(1);
            let root = find_label_u16(&mut self.compact_parent_labels, raw_label as u16) as usize;
            if self.final_labels[root] == 0 {
                self.final_labels[root] = next_final_label;
                next_final_label = next_final_label.saturating_add(1);
            }
            let local_label = self.final_labels[root];
            components.push(CclBandComponent {
                band_index: band.index,
                local_label,
                component: Component {
                    label: local_label,
                    area: provisional.area,
                    min_x: x_offset.saturating_add(provisional.min_x as u32),
                    min_y: y_offset.saturating_add(provisional.min_y as u32),
                    max_x: x_offset.saturating_add(provisional.max_x as u32),
                    max_y: y_offset.saturating_add(provisional.max_y as u32),
                },
            });
        }

        finalize_boundary_run_labels(
            &mut first_boundary_runs,
            &mut self.compact_parent_labels,
            &self.final_labels,
        );
        finalize_boundary_run_labels(
            &mut last_boundary_runs,
            &mut self.compact_parent_labels,
            &self.final_labels,
        );
        let finalize_ns = finalize_start.elapsed().as_nanos();

        Ok(CclBandOutput {
            component_offset: 0,
            components,
            first_boundary_runs,
            last_boundary_runs,
            diagnostics: ConnectedComponentsDiagnostics {
                component_count: total_component_count,
                run_count,
                zero_overlap_run_count,
                single_overlap_run_count,
                multi_overlap_run_count,
                union_count,
                previous_index_advance_count: scan_counters.previous_index_advance_count,
                overlap_scan_iteration_count: scan_counters.overlap_scan_iteration_count,
                root_find_count: scan_counters.root_find_count,
                root_canonical_hit_count: scan_counters.root_canonical_hit_count,
                root_full_walk_count: scan_counters.root_full_walk_count,
                union_attempt_count: scan_counters.union_attempt_count,
                parent_rewrite_count: scan_counters.parent_rewrite_count,
                queue_high_water: 0,
                label_width_bits: 32,
                label_bytes: 0,
                scan_ns,
                finalize_ns,
                row_scan_ns,
                run_emit_ns,
                overlap_resolve_ns: scan_timings.overlap_resolve_ns,
                component_stat_update_ns: scan_timings.component_stat_update_ns,
                filter_ns: 0,
                final_compact_ns: finalize_ns,
            },
        })
    }

    fn prepare_run_length_state(
        &mut self,
        width: usize,
        height: usize,
        x_offset: u32,
        y_offset: u32,
        write_label_image: bool,
    ) -> EidosResult<()> {
        let pixels = width
            .checked_mul(height)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "component label buffer size overflowed",
            })?;
        if width > u32::MAX as usize || height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run coordinates exceed u32 capacity",
            });
        }
        if width > u16::MAX as usize || height > u16::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run coordinates exceed u16 compact run capacity",
            });
        }
        self.labels.clear();
        if write_label_image {
            self.labels.resize(pixels, 0);
        } else if self.labels.capacity() != 0 {
            self.labels.shrink_to(0);
        }
        self.components.items.clear();
        self.width = width;
        self.height = height;
        self.origin_x = x_offset;
        self.origin_y = y_offset;

        self.runs.clear();
        self.previous_runs.clear();
        self.current_runs.clear();
        self.compact_previous_runs.clear();
        self.compact_current_runs.clear();
        self.parent_labels.clear();
        self.compact_parent_labels.clear();
        Ok(())
    }

    fn finalize_run_components(
        &mut self,
        width: usize,
        next_label: u32,
        x_offset: u32,
        y_offset: u32,
        write_label_image: bool,
        scan_ns: u128,
    ) -> EidosResult<&Components> {
        let finalize_start = Instant::now();
        self.final_labels.clear();
        self.final_labels.resize(next_label as usize, 0);
        let mut next_final_label = 1u32;
        for run in self.runs.iter().copied() {
            let root = find_label(&mut self.parent_labels, run.label) as usize;
            let final_label = if self.final_labels[root] == 0 {
                let label = next_final_label;
                next_final_label = next_final_label.saturating_add(1);
                self.components.items.push(Component {
                    label,
                    area: 0,
                    min_x: x_offset.saturating_add(run.start_x as u32),
                    min_y: y_offset.saturating_add(run.y as u32),
                    max_x: x_offset.saturating_add(run.end_x as u32),
                    max_y: y_offset.saturating_add(run.y as u32),
                });
                self.final_labels[root] = label;
                label
            } else {
                self.final_labels[root]
            };
            let component = self
                .components
                .items
                .get_mut(final_label.saturating_sub(1) as usize)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "component RLE label index is outside component table",
                })?;
            let run_area = (run.end_x as u32)
                .saturating_sub(run.start_x as u32)
                .saturating_add(1);
            component.area = component.area.saturating_add(run_area);
            component.min_x = component
                .min_x
                .min(x_offset.saturating_add(run.start_x as u32));
            component.min_y = component.min_y.min(y_offset.saturating_add(run.y as u32));
            component.max_x = component
                .max_x
                .max(x_offset.saturating_add(run.end_x as u32));
            component.max_y = component.max_y.max(y_offset.saturating_add(run.y as u32));
            if write_label_image {
                let y = run.y as usize;
                for x in run.start_x as usize..=run.end_x as usize {
                    self.labels[y * width + x] = final_label;
                }
            }
        }

        self.diagnostics = ConnectedComponentsDiagnostics {
            component_count: self.components.items.len(),
            run_count: self.runs.len(),
            zero_overlap_run_count: 0,
            single_overlap_run_count: 0,
            multi_overlap_run_count: 0,
            union_count: 0,
            previous_index_advance_count: 0,
            overlap_scan_iteration_count: 0,
            root_find_count: 0,
            root_canonical_hit_count: 0,
            root_full_walk_count: 0,
            union_attempt_count: 0,
            parent_rewrite_count: 0,
            queue_high_water: 0,
            label_width_bits: 32,
            label_bytes: if write_label_image {
                self.labels.capacity().saturating_mul(size_of::<u32>())
            } else {
                0
            },
            scan_ns,
            finalize_ns: finalize_start.elapsed().as_nanos(),
            row_scan_ns: 0,
            run_emit_ns: 0,
            overlap_resolve_ns: 0,
            component_stat_update_ns: 0,
            filter_ns: 0,
            final_compact_ns: 0,
        };
        Ok(&self.components)
    }

    fn apply_block2x2_run_length_rows<R: ComponentRowSource + ?Sized>(
        &mut self,
        mask_rows: &R,
        width: usize,
        height: usize,
        x_offset: u32,
        y_offset: u32,
    ) -> EidosResult<&Components> {
        self.apply_block2x2_run_length_rows_with_label_policy(
            mask_rows, width, height, x_offset, y_offset, true,
        )
    }

    fn apply_block2x2_run_length_rows_with_label_policy<R: ComponentRowSource + ?Sized>(
        &mut self,
        mask_rows: &R,
        width: usize,
        height: usize,
        x_offset: u32,
        y_offset: u32,
        write_label_image: bool,
    ) -> EidosResult<&Components> {
        self.prepare_run_length_state(width, height, x_offset, y_offset, write_label_image)?;
        self.parent_labels.push(0);
        let mut next_label = 1u32;
        let scan_start = Instant::now();

        for y in 0..height {
            let row = mask_rows.row(y, "component block-RLE scan row is outside frame data")?;
            self.current_runs.clear();
            let mut x = 0usize;
            let mut previous_index = 0usize;
            while x < width {
                while x < width && block_pair_is_background(row, x, width) {
                    x = x.saturating_add(2);
                }
                if x >= width {
                    break;
                }
                let mut start_x = x;
                if row[start_x] == 0 && start_x + 1 < width && row[start_x + 1] != 0 {
                    start_x += 1;
                }
                x = start_x;
                while x < width && row[x] != 0 {
                    x += 1;
                }
                let end_x = x - 1;
                let label = next_label;
                next_label = next_label.saturating_add(1);
                self.parent_labels.push(label);
                let run = ComponentRun {
                    y: y as u16,
                    start_x: start_x as u16,
                    end_x: end_x as u16,
                    label,
                };
                union_touching_previous_runs(
                    self.connectivity,
                    run,
                    &self.previous_runs,
                    &mut previous_index,
                    &mut self.parent_labels,
                );
                self.current_runs.push(run);
                self.runs.push(run);
            }
            std::mem::swap(&mut self.previous_runs, &mut self.current_runs);
        }
        let scan_ns = scan_start.elapsed().as_nanos();

        self.finalize_run_components(
            width,
            next_label,
            x_offset,
            y_offset,
            write_label_image,
            scan_ns,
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
            if component_matches_filter(component, config) {
                if let Some(mark) = self.filter_label_marks.get_mut(component.label as usize) {
                    *mark = generation;
                }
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
        let mut planes = args.mask.as_frame_mut().planes_mut();
        let plane = planes
            .get_mut(0)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "component run area filter mask has no writable plane",
            })?;
        let stride = plane.stride();
        let data = plane.data();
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

    fn flood_component<R: ComponentRowSource + ?Sized>(
        &mut self,
        mask_rows: &R,
        width: usize,
        height: usize,
        start_x: usize,
        start_y: usize,
        label: u32,
        x_offset: u32,
        y_offset: u32,
    ) -> EidosResult<Component> {
        self.queue.clear();
        let start = start_y * width + start_x;
        self.labels[start] = label;
        self.queue.push(start);

        let mut area = 0u32;
        let mut min_x = start_x;
        let mut max_x = start_x;
        let mut min_y = start_y;
        let mut max_y = start_y;
        let mut head = 0usize;

        while head < self.queue.len() {
            let index = self.queue[head];
            head += 1;
            let x = index % width;
            let y = index / width;
            area = area.saturating_add(1);
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);

            if x > 0 {
                self.try_enqueue(mask_rows, width, x - 1, y, label)?;
            }
            if x + 1 < width {
                self.try_enqueue(mask_rows, width, x + 1, y, label)?;
            }
            if y > 0 {
                self.try_enqueue(mask_rows, width, x, y - 1, label)?;
            }
            if y + 1 < height {
                self.try_enqueue(mask_rows, width, x, y + 1, label)?;
            }
            if self.connectivity == Connectivity::Eight {
                if x > 0 && y > 0 {
                    self.try_enqueue(mask_rows, width, x - 1, y - 1, label)?;
                }
                if x + 1 < width && y > 0 {
                    self.try_enqueue(mask_rows, width, x + 1, y - 1, label)?;
                }
                if x > 0 && y + 1 < height {
                    self.try_enqueue(mask_rows, width, x - 1, y + 1, label)?;
                }
                if x + 1 < width && y + 1 < height {
                    self.try_enqueue(mask_rows, width, x + 1, y + 1, label)?;
                }
            }
        }

        Ok(Component {
            label,
            area,
            min_x: x_offset.saturating_add(min_x as u32),
            min_y: y_offset.saturating_add(min_y as u32),
            max_x: x_offset.saturating_add(max_x as u32),
            max_y: y_offset.saturating_add(max_y as u32),
        })
    }

    fn try_enqueue<R: ComponentRowSource + ?Sized>(
        &mut self,
        mask_rows: &R,
        width: usize,
        x: usize,
        y: usize,
        label: u32,
    ) -> EidosResult<()> {
        let index = y * width + x;
        if self.labels[index] != 0 {
            return Ok(());
        }
        let row = mask_rows.row(y, "component neighbor row is outside frame data")?;
        if row[x] == 0 {
            return Ok(());
        }
        self.labels[index] = label;
        self.queue.push(index);
        Ok(())
    }
}

fn next_unlabeled_foreground(row: &[u8], labels: &[u32], mut start: usize) -> Option<usize> {
    while start < row.len() {
        let offset = eidos_frame::first_nonzero_u8(row.get(start..)?)?;
        start += offset;
        if labels.get(start).copied().unwrap_or(0) == 0 {
            return Some(start);
        }
        start += 1;
        while start < row.len() && row[start] != 0 && labels[start] != 0 {
            start += 1;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::next_unlabeled_foreground;

    #[test]
    fn next_unlabeled_foreground_skips_background_and_labeled_runs() {
        let row = [0, 0, 255, 255, 255, 0, 255, 0, 255];
        let labels = [0, 0, 3, 3, 3, 0, 0, 0, 8];

        assert_eq!(next_unlabeled_foreground(&row, &labels, 0), Some(6));
        assert_eq!(next_unlabeled_foreground(&row, &labels, 7), None);
    }
}

impl ComponentFeatures {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn apply<'a>(
        &'a mut self,
        components: &ConnectedComponents,
        min_area: u32,
    ) -> &'a [ComponentFeature] {
        self.features.clear();
        let max_label = components
            .components
            .items
            .iter()
            .map(|component| component.label as usize)
            .max()
            .unwrap_or(0);
        self.moments.clear();
        self.moments
            .resize(max_label.saturating_add(1), ComponentMoments::default());
        for y in 0..components.height {
            for x in 0..components.width {
                let label = components.labels[y * components.width + x] as usize;
                if label != 0 && label <= max_label {
                    let x = components.origin_x as u64 + x as u64;
                    let y = components.origin_y as u64 + y as u64;
                    let item = &mut self.moments[label];
                    item.m00 = item.m00.saturating_add(1);
                    item.m10 = item.m10.saturating_add(x);
                    item.m01 = item.m01.saturating_add(y);
                    item.m20 = item.m20.saturating_add(x.saturating_mul(x));
                    item.m02 = item.m02.saturating_add(y.saturating_mul(y));
                    item.m11 = item.m11.saturating_add(x.saturating_mul(y));
                }
            }
        }
        self.features.extend(
            components
                .components
                .items
                .iter()
                .copied()
                .filter(|component| component.area >= min_area)
                .map(|component| component_feature_from_component(component, &self.moments)),
        );
        &self.features
    }
}
fn component_feature_from_component(
    component: Component,
    moments: &[ComponentMoments],
) -> ComponentFeature {
    let label = component.label as usize;
    let area = component.area.max(1) as f32;
    let raw_moments = moments.get(label).copied().unwrap_or_default();
    let centroid = (raw_moments.m10 as f32 / area, raw_moments.m01 as f32 / area);
    let normalized_moments = normalized_moments(raw_moments, centroid, area);
    let bbox_area = component.width().saturating_mul(component.height()).max(1) as f32;
    ComponentFeature {
        label: component.label,
        area: component.area,
        bounds: (
            component.min_x,
            component.min_y,
            component.width(),
            component.height(),
        ),
        centroid,
        raw_moments,
        normalized_moments,
        extent: component.area as f32 / bbox_area,
        aspect_ratio: component.width() as f32 / component.height().max(1) as f32,
    }
}

fn normalized_moments(
    moments: ComponentMoments,
    centroid: (f32, f32),
    area: f32,
) -> ComponentNormalizedMoments {
    let cx = centroid.0;
    let cy = centroid.1;
    ComponentNormalizedMoments {
        mu20: moments.m20 as f32 / area - cx * cx,
        mu02: moments.m02 as f32 / area - cy * cy,
        mu11: moments.m11 as f32 / area - cx * cy,
    }
}

fn component_matches_filter(component: Component, config: ComponentFilterConfig) -> bool {
    component_stats_match_filter(
        component.area,
        component.min_x,
        component.min_y,
        component.max_x,
        component.max_y,
        config,
    )
}

#[derive(Clone, Copy)]
struct PreparedComponentFilter {
    min_area: u32,
    max_area: u32,
    min_width_delta: u32,
    max_width: u32,
    min_height_delta: u32,
    max_height: u32,
    min_extent_percent: u32,
    max_extent_percent: u32,
    min_aspect_x100: u32,
    max_aspect_x100: u32,
    check_min_width: bool,
    check_min_height: bool,
    check_extent: bool,
    check_aspect: bool,
}

impl PreparedComponentFilter {
    #[inline(always)]
    fn new(config: ComponentFilterConfig) -> Self {
        Self {
            min_area: config.min_area.unwrap_or(0),
            max_area: config.max_area.unwrap_or(u32::MAX),
            min_width_delta: config.min_width.unwrap_or(0).saturating_sub(1),
            max_width: config.max_width.unwrap_or(u32::MAX),
            min_height_delta: config.min_height.unwrap_or(0).saturating_sub(1),
            max_height: config.max_height.unwrap_or(u32::MAX),
            min_extent_percent: config.min_extent_percent.unwrap_or(0),
            max_extent_percent: config.max_extent_percent.unwrap_or(100),
            min_aspect_x100: config.min_aspect_x100.unwrap_or(100),
            max_aspect_x100: config.max_aspect_x100.unwrap_or(u32::MAX),
            check_min_width: config.min_width.unwrap_or(0) > 1,
            check_min_height: config.min_height.unwrap_or(0) > 1,
            check_extent: config.min_extent_percent.is_some()
                || config.max_extent_percent.is_some(),
            check_aspect: config.min_aspect_x100.is_some() || config.max_aspect_x100.is_some(),
        }
    }

    #[inline(always)]
    fn matches_stats(self, area: u32, min_x: u32, min_y: u32, max_x: u32, max_y: u32) -> bool {
        let width_delta = max_x.saturating_sub(min_x);
        if self.check_min_width {
            if width_delta < self.min_width_delta {
                return false;
            }
        }
        let width = width_delta.saturating_add(1);
        if width > self.max_width {
            return false;
        }
        let height_delta = max_y.saturating_sub(min_y);
        if self.check_min_height && height_delta < self.min_height_delta {
            return false;
        }
        let height = height_delta.saturating_add(1);
        if height > self.max_height {
            return false;
        }
        if area < self.min_area || area > self.max_area {
            return false;
        }

        if self.check_extent {
            let bbox_area = width.saturating_mul(height).max(1);
            let scaled_area = u64::from(area) * 100;
            if scaled_area < u64::from(self.min_extent_percent) * u64::from(bbox_area) {
                return false;
            }
            if scaled_area >= u64::from(self.max_extent_percent + 1) * u64::from(bbox_area) {
                return false;
            }
        }

        if self.check_aspect {
            let min_side = width.min(height).max(1);
            let max_side = width.max(height);
            let scaled_max_side = u64::from(max_side).saturating_mul(100);
            if scaled_max_side < u64::from(self.min_aspect_x100).saturating_mul(u64::from(min_side))
            {
                return false;
            }
            if scaled_max_side
                >= u64::from(self.max_aspect_x100.saturating_add(1))
                    .saturating_mul(u64::from(min_side))
            {
                return false;
            }
        }

        true
    }

    #[inline(always)]
    fn matches_provisional(self, component: ProvisionalComponent) -> bool {
        let width_delta = u32::from(component.max_x - component.min_x);
        if self.check_min_width {
            if width_delta < self.min_width_delta {
                return false;
            }
        }
        let width = width_delta + 1;
        if width > self.max_width {
            return false;
        }
        let height_delta = u32::from(component.max_y - component.min_y);
        if self.check_min_height && height_delta < self.min_height_delta {
            return false;
        }
        let height = height_delta + 1;
        if height > self.max_height {
            return false;
        }
        let area = component.area;
        if area < self.min_area || area > self.max_area {
            return false;
        }

        if self.check_extent {
            let bbox_area = u64::from(width) * u64::from(height);
            let scaled_area = u64::from(area) * 100;
            if scaled_area < u64::from(self.min_extent_percent) * bbox_area {
                return false;
            }
            if scaled_area >= u64::from(self.max_extent_percent.saturating_add(1)) * bbox_area {
                return false;
            }
        }

        if self.check_aspect {
            let min_side = width.min(height).max(1);
            let max_side = width.max(height);
            let scaled_max_side = u64::from(max_side) * 100;
            if scaled_max_side < u64::from(self.min_aspect_x100) * u64::from(min_side) {
                return false;
            }
            if scaled_max_side
                >= u64::from(self.max_aspect_x100.saturating_add(1)) * u64::from(min_side)
            {
                return false;
            }
        }

        true
    }
}

#[inline(always)]
fn component_stats_match_filter(
    area: u32,
    min_x: u32,
    min_y: u32,
    max_x: u32,
    max_y: u32,
    config: ComponentFilterConfig,
) -> bool {
    let width = max_x.saturating_sub(min_x).saturating_add(1);
    let height = max_y.saturating_sub(min_y).saturating_add(1);
    if !min_max_matches(area, config.min_area, config.max_area)
        || !min_max_matches(width, config.min_width, config.max_width)
        || !min_max_matches(height, config.min_height, config.max_height)
    {
        return false;
    }

    if config.min_extent_percent.is_some() || config.max_extent_percent.is_some() {
        let bbox_area = width.saturating_mul(height).max(1);
        let scaled_area = u64::from(area).saturating_mul(100);
        if let Some(min_extent_percent) = config.min_extent_percent {
            if scaled_area < u64::from(min_extent_percent).saturating_mul(u64::from(bbox_area)) {
                return false;
            }
        }
        if let Some(max_extent_percent) = config.max_extent_percent {
            if scaled_area
                >= u64::from(max_extent_percent.saturating_add(1))
                    .saturating_mul(u64::from(bbox_area))
            {
                return false;
            }
        }
    }

    if config.min_aspect_x100.is_some() || config.max_aspect_x100.is_some() {
        let min_side = width.min(height).max(1);
        let max_side = width.max(height);
        let scaled_max_side = u64::from(max_side).saturating_mul(100);
        if let Some(min_aspect_x100) = config.min_aspect_x100 {
            if scaled_max_side < u64::from(min_aspect_x100).saturating_mul(u64::from(min_side)) {
                return false;
            }
        }
        if let Some(max_aspect_x100) = config.max_aspect_x100 {
            if scaled_max_side
                >= u64::from(max_aspect_x100.saturating_add(1)).saturating_mul(u64::from(min_side))
            {
                return false;
            }
        }
    }

    true
}

#[inline(always)]
fn min_max_matches(value: u32, min: Option<u32>, max: Option<u32>) -> bool {
    if let Some(min) = min {
        if value < min {
            return false;
        }
    }
    if let Some(max) = max {
        if value > max {
            return false;
        }
    }
    true
}

fn component_roi_rows<'a>(
    mask: &'a eidos_core::MaskFrame,
    roi: eidos_frame::FrameRoi,
) -> EidosResult<(ComponentRoiRows<'a>, usize, usize, u32, u32)> {
    validate_mask_dst(mask)?;
    if roi.width == 0 || roi.height == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "component ROI must be non-empty",
        });
    }

    let frame = mask.as_frame();
    let descriptor = frame.descriptor();
    let right = roi
        .x
        .checked_add(roi.width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "component ROI x range overflowed",
        })?;
    let bottom = roi
        .y
        .checked_add(roi.height)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "component ROI y range overflowed",
        })?;
    if right > descriptor.width || bottom > descriptor.height {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "component ROI is outside mask bounds",
        });
    }

    let rows = frame.visible_rows(0)?;
    let start_x = roi.x as usize;
    let end_x = right as usize;
    for y in roi.y as usize..bottom as usize {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "component ROI row is outside frame data",
        })?;
        row.data()
            .get(start_x..end_x)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "component ROI row slice is outside frame data",
            })?;
    }

    Ok((
        ComponentRoiRows {
            rows,
            y_start: roi.y as usize,
            start_x,
            end_x,
        },
        roi.width as usize,
        roi.height as usize,
        roi.x,
        roi.y,
    ))
}

trait ComponentRowSource {
    fn row(&self, y: usize, reason: &'static str) -> EidosResult<&[u8]>;
}

struct ComponentRoiRows<'a> {
    rows: eidos_core::VisibleRows<'a>,
    y_start: usize,
    start_x: usize,
    end_x: usize,
}

impl ComponentRowSource for ComponentRoiRows<'_> {
    fn row(&self, y: usize, reason: &'static str) -> EidosResult<&[u8]> {
        let row = self
            .rows
            .row(self.y_start.saturating_add(y))
            .ok_or(EidosError::InvalidFrameDescriptor { reason })?;
        row.data()
            .get(self.start_x..self.end_x)
            .ok_or(EidosError::InvalidFrameDescriptor { reason })
    }
}

impl ComponentRowSource for eidos_core::VisibleRows<'_> {
    fn row(&self, y: usize, reason: &'static str) -> EidosResult<&[u8]> {
        self.row(y)
            .map(|row| row.data())
            .ok_or(EidosError::InvalidFrameDescriptor { reason })
    }
}

impl ComponentRowSource for [&[u8]] {
    fn row(&self, y: usize, reason: &'static str) -> EidosResult<&[u8]> {
        self.get(y)
            .copied()
            .ok_or(EidosError::InvalidFrameDescriptor { reason })
    }
}

impl Default for ConnectedComponents {
    fn default() -> Self {
        Self::new()
    }
}

fn union_touching_previous_runs(
    connectivity: Connectivity,
    current: ComponentRun,
    previous_runs: &[ComponentRun],
    previous_index: &mut usize,
    parent_labels: &mut [u32],
) {
    let current_start = match connectivity {
        Connectivity::Four => current.start_x,
        Connectivity::Eight => current.start_x.saturating_sub(1),
    };
    let current_end = match connectivity {
        Connectivity::Four => current.end_x,
        Connectivity::Eight => current.end_x.saturating_add(1),
    };

    while previous_runs
        .get(*previous_index)
        .is_some_and(|previous| previous.end_x < current_start)
    {
        *previous_index += 1;
    }

    let mut scan = *previous_index;
    while let Some(previous) = previous_runs.get(scan).copied() {
        if previous.start_x > current_end {
            break;
        }
        union_labels(parent_labels, current.label, previous.label);
        scan += 1;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CompactRunOverlap {
    Zero,
    Single,
    Multi { unions: usize },
}

#[derive(Default)]
struct CclScanTimings {
    overlap_resolve_ns: u128,
    component_stat_update_ns: u128,
}

#[derive(Default)]
struct CclScanCounters {
    previous_index_advance_count: usize,
    overlap_scan_iteration_count: usize,
    root_find_count: usize,
    root_canonical_hit_count: usize,
    root_full_walk_count: usize,
    union_attempt_count: usize,
    parent_rewrite_count: usize,
}

struct CclBandOutput {
    component_offset: u32,
    components: Vec<CclBandComponent>,
    first_boundary_runs: Vec<CclBandBoundaryRun>,
    last_boundary_runs: Vec<CclBandBoundaryRun>,
    diagnostics: ConnectedComponentsDiagnostics,
}

fn finalize_boundary_run_labels(
    runs: &mut Vec<CclBandBoundaryRun>,
    parent_labels: &mut [u16],
    final_labels: &[u32],
) {
    let mut write = 0usize;
    for read in 0..runs.len() {
        let root = find_label_u16(parent_labels, runs[read].local_label as u16) as usize;
        let local_label = final_labels.get(root).copied().unwrap_or(0);
        if local_label == 0 {
            continue;
        }
        runs[read].local_label = local_label;
        runs[write] = runs[read];
        write += 1;
    }
    runs.truncate(write);
}

// These two overlap scanners intentionally stay duplicated. A shared helper and
// forced inlining were both measured slower on the component-prefilter fixture.
fn assign_compact_run_label_with_components(
    connectivity: Connectivity,
    current: &mut CompactComponentRun,
    y: u16,
    previous_runs: &[CompactComponentRun],
    previous_index: &mut usize,
    parent_labels: &mut Vec<u16>,
    components: &mut Vec<ProvisionalComponent>,
    next_label: &mut u32,
    timings: &mut CclScanTimings,
    counters: &mut CclScanCounters,
) -> CompactRunOverlap {
    #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
    let _ = timings;
    let current_start = match connectivity {
        Connectivity::Four => current.start_x,
        Connectivity::Eight => current.start_x.saturating_sub(1),
    };
    let current_end = match connectivity {
        Connectivity::Four => current.end_x,
        Connectivity::Eight => current.end_x.saturating_add(1),
    };

    #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
    let overlap_start = Instant::now();
    let previous_len = previous_runs.len();
    while *previous_index < previous_len && previous_runs[*previous_index].end_x < current_start {
        *previous_index += 1;
        increment_ccl_counter!(counters.previous_index_advance_count);
    }

    let mut scan = *previous_index;
    let mut first_label = 0u16;
    let mut overlap_count = 0usize;
    while scan < previous_len {
        let previous = previous_runs[scan];
        if previous.start_x > current_end {
            break;
        }
        increment_ccl_counter!(counters.overlap_scan_iteration_count);
        overlap_count = overlap_count.saturating_add(1);
        if first_label == 0 {
            first_label = previous.label;
        }
        scan += 1;
    }
    #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
    {
        timings.overlap_resolve_ns = timings
            .overlap_resolve_ns
            .saturating_add(overlap_start.elapsed().as_nanos());
    }

    #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
    let stat_start = Instant::now();
    let overlap = match overlap_count {
        0 => {
            current.label = allocate_compact_component_label(
                current.start_x,
                current.end_x,
                y,
                parent_labels,
                components,
                next_label,
            );
            CompactRunOverlap::Zero
        }
        1 => {
            increment_ccl_counter!(counters.root_find_count);
            let root = find_label_u16_counted(parent_labels, first_label, counters);
            current.label = root;
            merge_compact_run_into_component(current, y, root, components);
            CompactRunOverlap::Single
        }
        _ => {
            increment_ccl_counter!(counters.root_find_count);
            let mut root = find_label_u16_counted(parent_labels, first_label, counters);
            current.label = root;
            merge_compact_run_into_component(current, y, root, components);
            let mut unions = 0usize;
            let mut merge_scan = previous_index.saturating_add(1);
            while merge_scan < previous_len {
                let previous = previous_runs[merge_scan];
                if previous.start_x > current_end {
                    break;
                }
                increment_ccl_counter!(counters.union_attempt_count);
                increment_ccl_counter!(counters.root_find_count);
                let (new_root, rewrote_parent) = union_root_with_components(
                    parent_labels,
                    root,
                    previous.label,
                    components,
                    counters,
                );
                root = new_root;
                if rewrote_parent {
                    increment_ccl_counter!(counters.parent_rewrite_count);
                }
                unions = unions.saturating_add(1);
                merge_scan += 1;
            }
            current.label = root;
            CompactRunOverlap::Multi { unions }
        }
    };
    #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
    {
        timings.component_stat_update_ns = timings
            .component_stat_update_ns
            .saturating_add(stat_start.elapsed().as_nanos());
    };
    overlap
}

#[inline(always)]
fn assign_compact_run_label_four_with_components_fast(
    current: &mut CompactComponentRun,
    y: u16,
    previous_runs: &[CompactComponentRun],
    previous_index: &mut usize,
    parent_labels: &mut Vec<u16>,
    components: &mut Vec<ProvisionalComponent>,
    next_label: &mut u32,
) -> CompactRunOverlap {
    let current_start = current.start_x;
    let current_end = current.end_x;
    let previous_len = previous_runs.len();
    while *previous_index < previous_len
        && compact_run_unchecked(previous_runs, *previous_index).end_x < current_start
    {
        *previous_index += 1;
    }

    let mut scan = *previous_index;
    if scan >= previous_len || compact_run_unchecked(previous_runs, scan).start_x > current_end {
        current.label = allocate_compact_component_label_fast(
            current.start_x,
            current.end_x,
            y,
            parent_labels,
            components,
            next_label,
        );
        return CompactRunOverlap::Zero;
    }

    let first_label = compact_run_unchecked(previous_runs, scan).label;
    let mut root = find_label_u16_fast_canonical(parent_labels, first_label);
    current.label = root;
    merge_compact_run_into_component_fast(current, y, root, components);
    scan += 1;
    if scan >= previous_len || compact_run_unchecked(previous_runs, scan).start_x > current_end {
        return CompactRunOverlap::Single;
    }

    let mut unions = 0usize;
    while scan < previous_len {
        let previous = compact_run_unchecked(previous_runs, scan);
        if previous.start_x > current_end {
            break;
        }
        let right_root = find_label_u16_fast_canonical(parent_labels, previous.label);
        let (new_root, _) = union_component_roots_fast(parent_labels, root, right_root, components);
        root = new_root;
        unions = unions.saturating_add(1);
        scan += 1;
    }
    current.label = root;
    CompactRunOverlap::Multi { unions }
}

#[inline(always)]
fn assign_compact_run_label_four_with_components_fast_no_count(
    current: &mut CompactComponentRun,
    y: u16,
    previous_runs: &[CompactComponentRun],
    previous_index: &mut usize,
    parent_labels: &mut Vec<u16>,
    components: &mut Vec<ProvisionalComponent>,
    next_label: &mut u32,
) {
    let current_start = current.start_x;
    let current_end = current.end_x;
    let previous_len = previous_runs.len();
    while *previous_index < previous_len
        && compact_run_unchecked(previous_runs, *previous_index).end_x < current_start
    {
        *previous_index += 1;
    }

    let mut scan = *previous_index;
    if scan >= previous_len || compact_run_unchecked(previous_runs, scan).start_x > current_end {
        current.label = allocate_compact_component_label_fast(
            current.start_x,
            current.end_x,
            y,
            parent_labels,
            components,
            next_label,
        );
        return;
    }

    let first_label = compact_run_unchecked(previous_runs, scan).label;
    let mut root = find_label_u16_fast_canonical(parent_labels, first_label);
    current.label = root;
    merge_compact_run_into_component_fast(current, y, root, components);
    scan += 1;
    if scan >= previous_len || compact_run_unchecked(previous_runs, scan).start_x > current_end {
        return;
    }

    while scan < previous_len {
        let previous = compact_run_unchecked(previous_runs, scan);
        if previous.start_x > current_end {
            break;
        }
        let right_root = find_label_u16_fast_canonical(parent_labels, previous.label);
        let (new_root, _) = union_component_roots_fast(parent_labels, root, right_root, components);
        root = new_root;
        scan += 1;
    }
    current.label = root;
}

#[inline(always)]
fn assign_compact_run_bounds_four_with_components_fast_no_count(
    current_start: u16,
    current_end: u16,
    y: u16,
    previous_runs: &[CompactComponentRun],
    previous_index: &mut usize,
    parent_labels: &mut Vec<u16>,
    components: &mut Vec<ProvisionalComponent>,
    next_label: &mut u32,
) -> u16 {
    let previous_len = previous_runs.len();
    while *previous_index < previous_len
        && compact_run_unchecked(previous_runs, *previous_index).end_x < current_start
    {
        *previous_index += 1;
    }

    let mut scan = *previous_index;
    if scan >= previous_len || compact_run_unchecked(previous_runs, scan).start_x > current_end {
        return allocate_compact_component_label_fast(
            current_start,
            current_end,
            y,
            parent_labels,
            components,
            next_label,
        );
    }

    let first_label = compact_run_unchecked(previous_runs, scan).label;
    let mut root = find_label_u16_fast_canonical(parent_labels, first_label);
    merge_compact_bounds_into_component_fast(current_start, current_end, y, root, components);
    scan += 1;
    if scan >= previous_len || compact_run_unchecked(previous_runs, scan).start_x > current_end {
        return root;
    }

    while scan < previous_len {
        let previous = compact_run_unchecked(previous_runs, scan);
        if previous.start_x > current_end {
            break;
        }
        let right_root = find_label_u16_fast_canonical(parent_labels, previous.label);
        let (new_root, _) = union_component_roots_fast(parent_labels, root, right_root, components);
        root = new_root;
        scan += 1;
    }
    root
}

#[allow(unsafe_code)]
#[inline(always)]
fn compact_run_unchecked(runs: &[CompactComponentRun], index: usize) -> CompactComponentRun {
    debug_assert!(index < runs.len());
    // SAFETY: all call sites guard the index against the cached slice length
    // immediately before loading, and CompactComponentRun is Copy.
    unsafe { *runs.get_unchecked(index) }
}

#[allow(unsafe_code)]
#[inline(always)]
fn push_compact_component_run_reserved(
    runs: &mut Vec<CompactComponentRun>,
    run: CompactComponentRun,
) {
    if runs.len() < runs.capacity() {
        unsafe {
            let len = runs.len();
            runs.as_mut_ptr().add(len).write(run);
            runs.set_len(len + 1);
        }
    } else {
        runs.push(run);
    }
}

#[allow(unsafe_code)]
#[inline(always)]
fn push_compact_component_run_unchecked(
    runs: &mut Vec<CompactComponentRun>,
    run: CompactComponentRun,
) {
    debug_assert!(runs.len() < runs.capacity());
    unsafe {
        let len = runs.len();
        runs.as_mut_ptr().add(len).write(run);
        runs.set_len(len + 1);
    }
}

#[allow(unsafe_code)]
#[inline(always)]
fn find_label_u16_fast_canonical(parents: &mut [u16], label: u16) -> u16 {
    debug_assert!((label as usize) < parents.len());
    // SAFETY: label is allocated by this CCL instance. The common case is a
    // canonical root, so avoid the full path-compression routine when possible.
    unsafe {
        let parent = *parents.get_unchecked(label as usize);
        if parent == label {
            label
        } else {
            find_label_u16_from_parent(parents, label, parent)
        }
    }
}

#[inline(always)]
fn assign_compact_run_label_four_with_components(
    current: &mut CompactComponentRun,
    y: u16,
    previous_runs: &[CompactComponentRun],
    previous_index: &mut usize,
    parent_labels: &mut Vec<u16>,
    components: &mut Vec<ProvisionalComponent>,
    next_label: &mut u32,
    timings: &mut CclScanTimings,
    counters: &mut CclScanCounters,
) -> CompactRunOverlap {
    #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
    let _ = timings;
    let current_start = current.start_x;
    let current_end = current.end_x;

    #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
    let overlap_start = Instant::now();
    let previous_len = previous_runs.len();
    while *previous_index < previous_len && previous_runs[*previous_index].end_x < current_start {
        *previous_index += 1;
        increment_ccl_counter!(counters.previous_index_advance_count);
    }

    let mut scan = *previous_index;
    let mut first_label = 0u16;
    let mut overlap_count = 0usize;
    while scan < previous_len {
        let previous = previous_runs[scan];
        if previous.start_x > current_end {
            break;
        }
        increment_ccl_counter!(counters.overlap_scan_iteration_count);
        overlap_count = overlap_count.saturating_add(1);
        if first_label == 0 {
            first_label = previous.label;
        }
        scan += 1;
    }
    #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
    {
        timings.overlap_resolve_ns = timings
            .overlap_resolve_ns
            .saturating_add(overlap_start.elapsed().as_nanos());
    }

    #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
    let stat_start = Instant::now();
    let overlap = match overlap_count {
        0 => {
            current.label = allocate_compact_component_label(
                current.start_x,
                current.end_x,
                y,
                parent_labels,
                components,
                next_label,
            );
            CompactRunOverlap::Zero
        }
        1 => {
            increment_ccl_counter!(counters.root_find_count);
            let root = find_label_u16_counted(parent_labels, first_label, counters);
            current.label = root;
            merge_compact_run_into_component(current, y, root, components);
            CompactRunOverlap::Single
        }
        _ => {
            increment_ccl_counter!(counters.root_find_count);
            let mut root = find_label_u16_counted(parent_labels, first_label, counters);
            current.label = root;
            merge_compact_run_into_component(current, y, root, components);
            let mut merge_scan = previous_index.saturating_add(1);
            let mut unions = 0usize;
            while merge_scan < previous_len {
                let previous = previous_runs[merge_scan];
                if previous.start_x > current_end {
                    break;
                }
                increment_ccl_counter!(counters.union_attempt_count);
                let (new_root, rewrote_parent) = union_root_with_components(
                    parent_labels,
                    root,
                    previous.label,
                    components,
                    counters,
                );
                root = new_root;
                if rewrote_parent {
                    increment_ccl_counter!(counters.parent_rewrite_count);
                }
                unions = unions.saturating_add(1);
                merge_scan += 1;
            }
            current.label = root;
            CompactRunOverlap::Multi { unions }
        }
    };
    #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
    {
        timings.component_stat_update_ns = timings
            .component_stat_update_ns
            .saturating_add(stat_start.elapsed().as_nanos());
    }
    overlap
}

#[inline(always)]
fn allocate_compact_component_label(
    start_x: u16,
    end_x: u16,
    y: u16,
    parent_labels: &mut Vec<u16>,
    components: &mut Vec<ProvisionalComponent>,
    next_label: &mut u32,
) -> u16 {
    let label = *next_label as u16;
    *next_label = (*next_label).saturating_add(1);
    parent_labels.push(label);
    components.push(ProvisionalComponent {
        area: (end_x as u32)
            .saturating_sub(start_x as u32)
            .saturating_add(1),
        min_x: start_x,
        min_y: y,
        max_x: end_x,
        max_y: y,
    });
    label
}

#[inline(always)]
fn allocate_compact_component_label_fast(
    start_x: u16,
    end_x: u16,
    y: u16,
    parent_labels: &mut Vec<u16>,
    components: &mut Vec<ProvisionalComponent>,
    next_label: &mut u32,
) -> u16 {
    let label = *next_label as u16;
    *next_label += 1;
    push_u16_reserved(parent_labels, label);
    push_provisional_component_reserved(
        components,
        ProvisionalComponent {
            area: u32::from(end_x) - u32::from(start_x) + 1,
            min_x: start_x,
            min_y: y,
            max_x: end_x,
            max_y: y,
        },
    );
    label
}

#[allow(unsafe_code)]
#[inline(always)]
fn push_u16_reserved(values: &mut Vec<u16>, value: u16) {
    if values.len() < values.capacity() {
        unsafe {
            let len = values.len();
            values.as_mut_ptr().add(len).write(value);
            values.set_len(len + 1);
        }
    } else {
        values.push(value);
    }
}

#[allow(unsafe_code)]
#[inline(always)]
fn push_provisional_component_reserved(
    values: &mut Vec<ProvisionalComponent>,
    value: ProvisionalComponent,
) {
    if values.len() < values.capacity() {
        unsafe {
            let len = values.len();
            values.as_mut_ptr().add(len).write(value);
            values.set_len(len + 1);
        }
    } else {
        values.push(value);
    }
}

#[allow(unsafe_code)]
#[inline(always)]
fn merge_compact_run_into_component(
    run: &CompactComponentRun,
    y: u16,
    label: u16,
    components: &mut [ProvisionalComponent],
) {
    debug_assert!((label as usize) < components.len());
    // SAFETY: label is allocated by this CCL instance and remains within the
    // provisional component table for the whole pass.
    unsafe {
        let component = components.get_unchecked_mut(label as usize);
        component.area = component.area.saturating_add(
            (run.end_x as u32)
                .saturating_sub(run.start_x as u32)
                .saturating_add(1),
        );
        component.min_x = component.min_x.min(run.start_x);
        component.max_x = component.max_x.max(run.end_x);
        component.max_y = y;
    }
}

#[allow(unsafe_code)]
#[inline(always)]
fn merge_compact_run_into_component_fast(
    run: &CompactComponentRun,
    y: u16,
    label: u16,
    components: &mut [ProvisionalComponent],
) {
    debug_assert!((label as usize) < components.len());
    debug_assert!(run.end_x >= run.start_x);
    unsafe {
        let component = components.get_unchecked_mut(label as usize);
        component.area += u32::from(run.end_x) - u32::from(run.start_x) + 1;
        component.min_x = component.min_x.min(run.start_x);
        component.max_x = component.max_x.max(run.end_x);
        component.max_y = y;
    }
}

#[allow(unsafe_code)]
#[inline(always)]
fn merge_compact_bounds_into_component_fast(
    start_x: u16,
    end_x: u16,
    y: u16,
    label: u16,
    components: &mut [ProvisionalComponent],
) {
    debug_assert!((label as usize) < components.len());
    debug_assert!(end_x >= start_x);
    unsafe {
        let component = components.get_unchecked_mut(label as usize);
        component.area += u32::from(end_x) - u32::from(start_x) + 1;
        component.min_x = component.min_x.min(start_x);
        component.max_x = component.max_x.max(end_x);
        component.max_y = y;
    }
}

fn block_decision_tree_label(
    connectivity: Connectivity,
    parents: &mut Vec<u32>,
    labels: &[u32],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    block_y: usize,
    block_dy: usize,
    next_label: &mut u32,
) -> u32 {
    let mut label = 0u32;
    if x > 0 {
        merge_neighbor_label(&mut label, parents, labels[y * width + x - 1]);
    }
    if y > 0 {
        if connectivity == Connectivity::Eight && x > 0 {
            merge_neighbor_label(&mut label, parents, labels[(y - 1) * width + x - 1]);
        }
        merge_neighbor_label(&mut label, parents, labels[(y - 1) * width + x]);
        if connectivity == Connectivity::Eight && x + 1 < width {
            merge_neighbor_label(&mut label, parents, labels[(y - 1) * width + x + 1]);
        }
    }
    if connectivity == Connectivity::Eight && block_dy == 0 && block_y + 1 < height && x > 0 {
        merge_neighbor_label(&mut label, parents, labels[(y + 1) * width + x - 1]);
    }
    if label != 0 {
        return find_label(parents, label);
    }

    let new_label = *next_label;
    *next_label = (*next_label).saturating_add(1);
    parents.push(new_label);
    new_label
}

fn merge_neighbor_label(label: &mut u32, parents: &mut [u32], neighbor: u32) {
    if neighbor == 0 {
        return;
    }
    if *label == 0 {
        *label = find_label(parents, neighbor);
    } else {
        union_labels(parents, *label, neighbor);
        *label = find_label(parents, *label);
    }
}

#[inline(always)]
fn union_root_with_components(
    parents: &mut [u16],
    left_root: u16,
    right: u16,
    components: &mut [ProvisionalComponent],
    counters: &mut CclScanCounters,
) -> (u16, bool) {
    let right_root = find_label_u16_counted(parents, right, counters);
    union_component_roots(parents, left_root, right_root, components)
}

#[allow(unsafe_code)]
fn union_component_roots(
    parents: &mut [u16],
    left_root: u16,
    right_root: u16,
    components: &mut [ProvisionalComponent],
) -> (u16, bool) {
    if left_root == right_root {
        return (left_root, false);
    }
    let root = left_root.min(right_root);
    let child = left_root.max(right_root);
    debug_assert!((root as usize) < parents.len());
    debug_assert!((child as usize) < parents.len());
    debug_assert!((root as usize) < components.len());
    debug_assert!((child as usize) < components.len());
    // SAFETY: roots are labels allocated by this CCL instance and are checked in
    // debug builds. root != child due the early return above, so the mutable
    // component access does not alias.
    unsafe {
        *parents.get_unchecked_mut(child as usize) = root;
        let child_component = *components.get_unchecked(child as usize);
        let root_component = components.get_unchecked_mut(root as usize);
        root_component.area = root_component.area.saturating_add(child_component.area);
        root_component.min_x = root_component.min_x.min(child_component.min_x);
        root_component.min_y = root_component.min_y.min(child_component.min_y);
        root_component.max_x = root_component.max_x.max(child_component.max_x);
        root_component.max_y = root_component.max_y.max(child_component.max_y);
        components.get_unchecked_mut(child as usize).area = 0;
    }
    (root, true)
}

#[allow(unsafe_code)]
#[inline(always)]
fn union_component_roots_fast(
    parents: &mut [u16],
    left_root: u16,
    right_root: u16,
    components: &mut [ProvisionalComponent],
) -> (u16, bool) {
    if left_root == right_root {
        return (left_root, false);
    }
    let root = left_root.min(right_root);
    let child = left_root.max(right_root);
    debug_assert!((root as usize) < parents.len());
    debug_assert!((child as usize) < parents.len());
    debug_assert!((root as usize) < components.len());
    debug_assert!((child as usize) < components.len());
    unsafe {
        *parents.get_unchecked_mut(child as usize) = root;
        let child_component = *components.get_unchecked(child as usize);
        let root_component = components.get_unchecked_mut(root as usize);
        root_component.area += child_component.area;
        root_component.min_x = root_component.min_x.min(child_component.min_x);
        root_component.min_y = root_component.min_y.min(child_component.min_y);
        root_component.max_x = root_component.max_x.max(child_component.max_x);
        root_component.max_y = root_component.max_y.max(child_component.max_y);
        components.get_unchecked_mut(child as usize).area = 0;
    }
    (root, true)
}

#[allow(unsafe_code)]
fn find_label_u16(parents: &mut [u16], label: u16) -> u16 {
    debug_assert!((label as usize) < parents.len());
    // SAFETY: labels are allocated by this CCL instance and parent links always
    // point at allocated labels. Debug assertions catch invariant violations.
    unsafe {
        let parent_ptr = parents.as_mut_ptr();
        let parent_len = parents.len();
        let mut root = label as usize;
        while *parent_ptr.add(root) as usize != root {
            root = *parent_ptr.add(root) as usize;
            debug_assert!(root < parent_len);
        }
        let root_label = root as u16;
        let mut current = label as usize;
        while *parent_ptr.add(current) as usize != current {
            let next = *parent_ptr.add(current) as usize;
            debug_assert!(next < parent_len);
            *parent_ptr.add(current) = root_label;
            current = next;
        }
        root_label
    }
}

#[inline(always)]
fn find_label_u16_counted(parents: &mut [u16], label: u16, counters: &mut CclScanCounters) -> u16 {
    #[cfg(not(feature = "ccl-root-hit-diagnostics"))]
    let _ = &mut *counters;
    let parent = parents[label as usize];
    if parent == label {
        record_root_canonical_hit(counters);
        label
    } else {
        record_root_full_walk(counters);
        find_label_u16_from_parent(parents, label, parent)
    }
}

#[inline(always)]
fn record_root_canonical_hit(counters: &mut CclScanCounters) {
    #[cfg(feature = "ccl-root-hit-diagnostics")]
    {
        counters.root_canonical_hit_count = counters.root_canonical_hit_count.saturating_add(1);
    }
    #[cfg(not(feature = "ccl-root-hit-diagnostics"))]
    let _ = counters;
}

#[inline(always)]
fn record_root_full_walk(counters: &mut CclScanCounters) {
    #[cfg(feature = "ccl-root-hit-diagnostics")]
    {
        counters.root_full_walk_count = counters.root_full_walk_count.saturating_add(1);
    }
    #[cfg(not(feature = "ccl-root-hit-diagnostics"))]
    let _ = counters;
}

#[inline(always)]
fn find_label_u16_from_parent(parents: &mut [u16], label: u16, parent: u16) -> u16 {
    let mut root = parent;
    while parents[root as usize] != root {
        root = parents[root as usize];
    }
    parents[label as usize] = root;
    let mut current = parent;
    while parents[current as usize] != current {
        let next = parents[current as usize];
        parents[current as usize] = root;
        current = next;
    }
    root
}

#[cfg(not(all(
    feature = "x86",
    any(target_arch = "x86", target_arch = "x86_64"),
    not(all(feature = "neon", target_arch = "aarch64"))
)))]
fn next_foreground_run(row: &[u8], x: usize, width: usize) -> Option<(usize, usize)> {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        return neon::next_foreground_run(row, x, width);
    }
    #[allow(unreachable_code)]
    next_foreground_run_scalar(row, x, width)
}

#[cfg(not(all(
    feature = "x86",
    any(target_arch = "x86", target_arch = "x86_64"),
    not(all(feature = "neon", target_arch = "aarch64"))
)))]
fn next_foreground_run_scalar(row: &[u8], mut x: usize, width: usize) -> Option<(usize, usize)> {
    while x < width && row[x] == 0 {
        x += 1;
    }
    if x == width {
        return None;
    }
    let start = x;
    while x < width && row[x] != 0 {
        x += 1;
    }
    Some((start, x))
}

#[inline(always)]
fn next_bitmask_foreground_run(words: &[u64], width: usize, x: usize) -> Option<(usize, usize)> {
    if x >= width {
        return None;
    }
    let mut word_index = x >> 6;
    let mut word = *words.get(word_index)? & (!0u64 << (x & 63));
    while word == 0 {
        word_index += 1;
        if word_index >= words.len() {
            return None;
        }
        word = words[word_index];
    }
    let start = ((word_index << 6) + word.trailing_zeros() as usize).min(width);
    if start >= width {
        return None;
    }

    let mut end_word = word & (!0u64 << (start & 63));
    let mut valid_mask = !0u64 << (start & 63);
    loop {
        let zero_bits = !end_word & valid_mask;
        if zero_bits != 0 {
            let end = ((word_index << 6) + zero_bits.trailing_zeros() as usize).min(width);
            return Some((start, end));
        }
        word_index += 1;
        if word_index >= words.len() {
            return Some((start, width));
        }
        end_word = words[word_index];
        valid_mask = !0u64;
    }
}

#[inline(always)]
fn next_bitmask_foreground_run_full_words(
    words: &[u64],
    width: usize,
    x: usize,
) -> Option<(usize, usize)> {
    debug_assert_eq!(width & 63, 0);
    if x >= width {
        return None;
    }
    let word_count = width >> 6;
    let mut word_index = x >> 6;
    let mut word = words[word_index] & (!0u64 << (x & 63));
    while word == 0 {
        word_index += 1;
        if word_index >= word_count {
            return None;
        }
        word = words[word_index];
    }
    let start = (word_index << 6) + word.trailing_zeros() as usize;

    let start_bit = start & 63;
    let first_run_len = (word >> start_bit).trailing_ones() as usize;
    if start_bit + first_run_len < 64 {
        return Some((start, start + first_run_len));
    }

    loop {
        word_index += 1;
        if word_index >= word_count {
            return Some((start, width));
        }
        word = words[word_index];
        if word != !0u64 {
            return Some((start, (word_index << 6) + word.trailing_ones() as usize));
        }
    }
}

fn block_pair_is_background(row: &[u8], x: usize, width: usize) -> bool {
    row[x] == 0 && (x + 1 >= width || row[x + 1] == 0)
}

fn find_label(parents: &mut [u32], label: u32) -> u32 {
    let index = label as usize;
    if parents[index] != label {
        parents[index] = find_label(parents, parents[index]);
    }
    parents[index]
}

fn union_labels(parents: &mut [u32], left: u32, right: u32) {
    let left_root = find_label(parents, left);
    let right_root = find_label(parents, right);
    if left_root == right_root {
        return;
    }
    let root = left_root.min(right_root);
    let child = left_root.max(right_root);
    parents[child as usize] = root;
}
