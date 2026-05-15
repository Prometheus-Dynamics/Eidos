use super::*;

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
            point_buffers: Vec::new(),
            contours: Contours::default(),
            hierarchy: Vec::new(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::ContourFinder),
        }
    }

    pub fn config(&self) -> ContourFinderConfig {
        self.config
    }

    pub fn reusable_point_buffers(&self) -> usize {
        self.point_buffers.len()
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

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }
}
