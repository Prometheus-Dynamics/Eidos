use crate::types::ComponentRun;
use crate::{
    Component, ComponentFeature, ComponentFeatures, ComponentFilterArgs, ComponentFilterConfig,
    ComponentMoments, ComponentNormalizedMoments, ComponentRunSpan, Components,
    ConnectedComponents, ConnectedComponentsAlgorithm, ConnectedComponentsArgs,
    ConnectedComponentsDiagnostics, ConnectedComponentsRoiArgs, Connectivity, EidosResult,
    LabelImage, LabelImageFormat, LabelStorage,
};
use eidos_core::EidosError;
use eidos_frame::{validate_mask_dst, validate_writable};
use std::mem::size_of;

impl ConnectedComponents {
    pub fn new() -> Self {
        Self {
            labels: Vec::new(),
            queue: Vec::new(),
            runs: Vec::new(),
            previous_runs: Vec::new(),
            current_runs: Vec::new(),
            parent_labels: Vec::new(),
            final_labels: Vec::new(),
            filter_label_marks: Vec::new(),
            top_component_scratch: Vec::new(),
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
                self.parent_labels
                    .capacity()
                    .saturating_mul(size_of::<u32>()),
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
        self.parent_labels = Vec::new();
        self.final_labels = Vec::new();
        self.filter_label_marks = Vec::new();
        self.top_component_scratch = Vec::new();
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
                y: self.origin_y.saturating_add(run.y),
                start_x: self.origin_x.saturating_add(run.start_x),
                end_x: self.origin_x.saturating_add(run.end_x),
                label,
            })
        })
    }

    pub fn apply(&mut self, args: ConnectedComponentsArgs<'_>) -> EidosResult<&Components> {
        match self.algorithm {
            ConnectedComponentsAlgorithm::RunLength => self.apply_run_length(args),
            ConnectedComponentsAlgorithm::Block2x2RunLength => {
                self.apply_block2x2_run_length(args)
            }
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
            ConnectedComponentsAlgorithm::Block2x2RunLength => self
                .apply_block2x2_run_length_rows(&mask_rows, width, height, x_offset, y_offset),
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
        if width > u32::MAX as usize || height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run coordinates exceed u32 capacity",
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
            queue_high_water,
            label_width_bits: 32,
            label_bytes: self.labels.capacity().saturating_mul(size_of::<u32>()),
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
                self.apply_run_length_rows_with_label_policy(&rows, width, height, 0, 0, false)
            }
            ConnectedComponentsAlgorithm::Block2x2RunLength => self
                .apply_block2x2_run_length_rows_with_label_policy(
                    &rows, width, height, 0, 0, false,
                ),
            ConnectedComponentsAlgorithm::FloodFill => self.apply_flood_fill_rows(
                &rows, width, height, 0, 0,
            ),
        }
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

        for y in 0..height {
            let row = mask_rows.row(y, "component RLE scan row is outside frame data")?;
            self.current_runs.clear();
            let mut x = 0usize;
            while x < width {
                while x < width && row[x] == 0 {
                    x += 1;
                }
                if x == width {
                    break;
                }
                let start_x = x;
                while x < width && row[x] != 0 {
                    x += 1;
                }
                let end_x = x - 1;
                let label = next_label;
                next_label = next_label.saturating_add(1);
                self.parent_labels.push(label);
                let run = ComponentRun {
                    y: y as u32,
                    start_x: start_x as u32,
                    end_x: end_x as u32,
                    label,
                };
                for previous in self.previous_runs.iter().copied() {
                    if runs_touch(self.connectivity, run, previous) {
                        union_labels(&mut self.parent_labels, run.label, previous.label);
                    }
                }
                self.current_runs.push(run);
                self.runs.push(run);
            }
            std::mem::swap(&mut self.previous_runs, &mut self.current_runs);
        }

        self.finalize_run_components(width, next_label, x_offset, y_offset, write_label_image)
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
        self.parent_labels.clear();
        Ok(())
    }

    fn finalize_run_components(
        &mut self,
        width: usize,
        next_label: u32,
        x_offset: u32,
        y_offset: u32,
        write_label_image: bool,
    ) -> EidosResult<&Components> {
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
                    min_x: x_offset.saturating_add(run.start_x),
                    min_y: y_offset.saturating_add(run.y),
                    max_x: x_offset.saturating_add(run.end_x),
                    max_y: y_offset.saturating_add(run.y),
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
            let run_area = run.end_x.saturating_sub(run.start_x).saturating_add(1);
            component.area = component.area.saturating_add(run_area);
            component.min_x = component.min_x.min(x_offset.saturating_add(run.start_x));
            component.min_y = component.min_y.min(y_offset.saturating_add(run.y));
            component.max_x = component.max_x.max(x_offset.saturating_add(run.end_x));
            component.max_y = component.max_y.max(y_offset.saturating_add(run.y));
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
            queue_high_water: 0,
            label_width_bits: 32,
            label_bytes: if write_label_image {
                self.labels.capacity().saturating_mul(size_of::<u32>())
            } else {
                0
            },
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

        for y in 0..height {
            let row = mask_rows.row(y, "component block-RLE scan row is outside frame data")?;
            self.current_runs.clear();
            let mut x = 0usize;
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
                    y: y as u32,
                    start_x: start_x as u32,
                    end_x: end_x as u32,
                    label,
                };
                for previous in self.previous_runs.iter().copied() {
                    if runs_touch(self.connectivity, run, previous) {
                        union_labels(&mut self.parent_labels, run.label, previous.label);
                    }
                }
                self.current_runs.push(run);
                self.runs.push(run);
            }
            std::mem::swap(&mut self.previous_runs, &mut self.current_runs);
        }

        self.finalize_run_components(width, next_label, x_offset, y_offset, write_label_image)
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
    min_max_matches(component.area, config.min_area, config.max_area)
        && min_max_matches(component.width(), config.min_width, config.max_width)
        && min_max_matches(component.height(), config.min_height, config.max_height)
}

fn min_max_matches(value: u32, min: Option<u32>, max: Option<u32>) -> bool {
    if let Some(min) = min
        && value < min
    {
        return false;
    }
    if let Some(max) = max
        && value > max
    {
        return false;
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

fn runs_touch(connectivity: Connectivity, current: ComponentRun, previous: ComponentRun) -> bool {
    let current_start = match connectivity {
        Connectivity::Four => current.start_x,
        Connectivity::Eight => current.start_x.saturating_sub(1),
    };
    let current_end = match connectivity {
        Connectivity::Four => current.end_x,
        Connectivity::Eight => current.end_x.saturating_add(1),
    };
    current_start <= previous.end_x && previous.start_x <= current_end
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
