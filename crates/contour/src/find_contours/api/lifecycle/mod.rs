use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl ContourFinder {
    pub(crate) fn background_visited_label(&self) -> u32 {
        if self.labels.is_tiny() {
            BACKGROUND_VISITED_LABEL_U8
        } else if self.labels.is_compact() {
            BACKGROUND_VISITED_LABEL_U16
        } else {
            BACKGROUND_VISITED_LABEL_U32
        }
    }

    pub fn new(config: ContourFinderConfig) -> Self {
        Self {
            config,
            labels: LabelPlane::default(),
            queue: Vec::new(),
            boundary_marks: Default::default(),
            background_marks: Default::default(),
            suzuki_labels_u8: Vec::new(),
            suzuki_u8_row_states: Vec::new(),
            suzuki_labels_i16: Vec::new(),
            suzuki_labels: Vec::new(),
            suzuki_nbd_to_contour: Vec::new(),
            suzuki_border_parent_nbd: Vec::new(),
            suzuki_border_is_hole: Vec::new(),
            suzuki_background_runs_u16: Vec::new(),
            suzuki_background_runs_u32: Vec::new(),
            suzuki_selected_label_width_bits: 0,
            suzuki_selected_label_bytes: 0,
            borders_followed: 0,
            border_pixels_visited: 0,
            marked_boundary_indices: Vec::new(),
            label_to_contour: Vec::new(),
            link_runs: Vec::new(),
            link_previous_runs: Vec::new(),
            link_current_runs: Vec::new(),
            link_parent_labels: Vec::new(),
            link_final_labels: Vec::new(),
            link_label_to_contour: Vec::new(),
            link_background_runs: Vec::new(),
            link_background_previous_runs: Vec::new(),
            link_background_current_runs: Vec::new(),
            link_background_parent_labels: Vec::new(),
            link_background_final_labels: Vec::new(),
            link_hole_components: Vec::new(),
            link_label_to_hole_contour: Vec::new(),
            link_row_offsets: Vec::new(),
            point_buffers: Vec::new(),
            contours: Contours::default(),
            hierarchy: Vec::new(),
            contour_measurements: ContourMeasurements::default(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::ContourFinder),
            row_slices: RowSliceBuffer::default(),
            cropped_row_slices: RowSliceBuffer::default(),
            teh_chin: Default::default(),
        }
    }

    pub fn config(&self) -> ContourFinderConfig {
        self.config
    }

    pub fn reusable_point_buffers(&self) -> usize {
        self.point_buffers.len()
    }

    pub fn contour_measurements(&self) -> &ContourMeasurements {
        &self.contour_measurements
    }

    pub fn borders_followed(&self) -> u64 {
        self.borders_followed
    }

    pub fn border_pixels_visited(&self) -> u64 {
        self.border_pixels_visited
    }

    pub fn release_retained_scratch(&mut self) {
        self.labels.release();
        self.queue = Vec::new();
        self.boundary_marks.release();
        self.background_marks.release();
        self.suzuki_labels_u8 = Vec::new();
        self.suzuki_u8_row_states = Vec::new();
        self.suzuki_labels_i16 = Vec::new();
        self.suzuki_labels = Vec::new();
        self.suzuki_nbd_to_contour = Vec::new();
        self.suzuki_border_parent_nbd = Vec::new();
        self.suzuki_border_is_hole = Vec::new();
        self.suzuki_background_runs_u16 = Vec::new();
        self.suzuki_background_runs_u32 = Vec::new();
        self.marked_boundary_indices = Vec::new();
        self.label_to_contour = Vec::new();
        self.link_runs = Vec::new();
        self.link_previous_runs = Vec::new();
        self.link_current_runs = Vec::new();
        self.link_parent_labels = Vec::new();
        self.link_final_labels = Vec::new();
        self.link_label_to_contour = Vec::new();
        self.link_background_runs = Vec::new();
        self.link_background_previous_runs = Vec::new();
        self.link_background_current_runs = Vec::new();
        self.link_background_parent_labels = Vec::new();
        self.link_background_final_labels = Vec::new();
        self.link_hole_components = Vec::new();
        self.link_label_to_hole_contour = Vec::new();
        self.link_row_offsets = Vec::new();
        self.point_buffers = Vec::new();
        self.teh_chin = Default::default();
        self.contour_measurements.items = Vec::new();
        self.suzuki_selected_label_width_bits = 0;
        self.suzuki_selected_label_bytes = 0;
    }

    pub(crate) fn recycle_active_contour_points(&mut self) {
        self.point_buffers.reserve(self.contours.items.len());
        // Reversed, so the pool hands contour `k` of the next call the buffer
        // contour `k` filled this call: on a steady input each buffer
        // already holds its contour's points and never grows.
        for contour in self.contours.items.drain(..).rev() {
            self.point_buffers.push(contour.points);
        }
        self.contour_measurements.items.clear();
    }

    pub(crate) fn push_contour(&mut self, contour: Contour) -> usize {
        let index = self.contours.items.len();
        self.contour_measurements
            .items
            .push(measure_contour_points(&contour.points));
        self.contours.items.push(contour);
        index
    }

    pub(crate) fn push_external_contour_if_accepted(&mut self, contour: Contour) -> Option<usize> {
        let measurement = measure_contour_points(&contour.points);
        if self
            .config
            .output_filter
            .is_some_and(|filter| !filter.accepts(measurement))
        {
            self.point_buffers.push(contour.points);
            return None;
        }
        let index = self.contours.items.len();
        self.contour_measurements.items.push(measurement);
        self.contours.items.push(contour);
        Some(index)
    }

    pub(crate) fn sync_contour_measurements(&mut self) {
        self.apply_teh_chin_approximation();
        if self.contour_measurements.items.len() == self.contours.items.len() {
            return;
        }
        self.contour_measurements.items.clear();
        self.contour_measurements.items.extend(
            self.contours
                .items
                .iter()
                .map(|contour| measure_contour_points(&contour.points)),
        );
    }

    /// Replaces each traced border by its Teh-Chin dominant points under a
    /// TC89 approximation; the tracers traced every border pixel for it.
    fn apply_teh_chin_approximation(&mut self) {
        let Some(curvature) = self.config.approximation.teh_chin_curvature() else {
            return;
        };
        let buffers = &mut self.teh_chin;
        let mut changed = false;
        for contour in &mut self.contours.items {
            if crate::approximate_contour_teh_chin_into(
                &contour.points,
                curvature,
                &mut buffers.points,
                &mut buffers.scratch,
            ) {
                core::mem::swap(&mut contour.points, &mut buffers.points);
                changed = true;
            }
        }
        if changed {
            self.contour_measurements.items.clear();
        }
    }

    pub fn take_output(&mut self) -> ContourFinderOutput {
        ContourFinderOutput {
            contours: core::mem::take(&mut self.contours),
            hierarchy: core::mem::take(&mut self.hierarchy),
            measurements: core::mem::take(&mut self.contour_measurements),
        }
    }

    pub fn take_output_and_release_retained_scratch(&mut self) -> ContourFinderOutput {
        let output = self.take_output();
        self.release_retained_scratch();
        output
    }

    pub fn retained_point_capacity_bytes(&self) -> usize {
        let pooled = self
            .point_buffers
            .iter()
            .map(|points| points.capacity().saturating_mul(size_of::<PointI>()))
            .sum::<usize>();
        let active = self
            .contours
            .items
            .iter()
            .map(|contour| {
                contour
                    .points
                    .capacity()
                    .saturating_mul(size_of::<PointI>())
            })
            .sum::<usize>();
        pooled.saturating_add(active)
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.labels.capacity_bytes()
            + self.queue.capacity() * size_of::<u32>()
            + self.boundary_marks.capacity_bytes()
            + self.background_marks.capacity_bytes()
            + self.suzuki_labels_u8.capacity() * size_of::<u8>()
            + self.suzuki_u8_row_states.capacity() * size_of::<u8>()
            + self.suzuki_labels_i16.capacity() * size_of::<i16>()
            + self.suzuki_labels.capacity() * size_of::<i32>()
            + self.suzuki_nbd_to_contour.capacity() * size_of::<u32>()
            + self.suzuki_border_parent_nbd.capacity() * size_of::<i32>()
            + self.suzuki_border_is_hole.capacity() * size_of::<bool>()
            + self.suzuki_background_runs_u16.capacity() * size_of::<u16>()
            + self.suzuki_background_runs_u32.capacity() * size_of::<u32>()
            + self.marked_boundary_indices.capacity() * size_of::<u32>()
            + self.label_to_contour.capacity() * size_of::<Option<usize>>()
            + self.link_runs.capacity() * size_of::<crate::types::ContourRun>()
            + self.link_previous_runs.capacity() * size_of::<crate::types::ContourRun>()
            + self.link_current_runs.capacity() * size_of::<crate::types::ContourRun>()
            + self.link_parent_labels.capacity() * size_of::<u32>()
            + self.link_final_labels.capacity() * size_of::<u32>()
            + self.link_label_to_contour.capacity() * size_of::<Option<usize>>()
            + self.link_background_runs.capacity() * size_of::<crate::types::ContourRun>()
            + self.link_background_previous_runs.capacity() * size_of::<crate::types::ContourRun>()
            + self.link_background_current_runs.capacity() * size_of::<crate::types::ContourRun>()
            + self.link_background_parent_labels.capacity() * size_of::<u32>()
            + self.link_background_final_labels.capacity() * size_of::<u32>()
            + self.link_hole_components.capacity() * size_of::<crate::types::LinkRunHoleComponent>()
            + self.link_label_to_hole_contour.capacity() * size_of::<Option<usize>>()
            + self.link_row_offsets.capacity() * size_of::<usize>()
            + self.hierarchy.capacity() * size_of::<ContourHierarchyEntry>()
    }

    pub fn hierarchy(&self) -> &[ContourHierarchyEntry] {
        &self.hierarchy
    }

    pub fn external_indices(&self) -> impl Iterator<Item = usize> + '_ {
        self.hierarchy
            .iter()
            .enumerate()
            .filter_map(|(index, entry)| {
                (!entry.is_hole && entry.parent.is_none()).then_some(index)
            })
    }

    pub fn hole_indices(&self) -> impl Iterator<Item = usize> + '_ {
        self.hierarchy
            .iter()
            .enumerate()
            .filter_map(|(index, entry)| entry.is_hole.then_some(index))
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        CONTOUR_FINDER_PATHS
    }
}

fn measure_contour_points(points: &[PointI]) -> ContourMeasurement {
    let mut min_x = i32::MAX;
    let mut min_y = i32::MAX;
    let mut max_x = i32::MIN;
    let mut max_y = i32::MIN;
    for point in points {
        min_x = min_x.min(point.x);
        min_y = min_y.min(point.y);
        max_x = max_x.max(point.x);
        max_y = max_y.max(point.y);
    }
    let bounds = if points.is_empty() {
        RectI {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
        }
    } else {
        RectI {
            x: min_x,
            y: min_y,
            width: (max_x - min_x + 1) as u32,
            height: (max_y - min_y + 1) as u32,
        }
    };
    ContourMeasurement {
        bounds,
        point_count: points.len(),
    }
}
