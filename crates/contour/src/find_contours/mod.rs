use crate::types::LabelPlane;
use crate::{
    Contour, ContourConnectivity, ContourFinder, ContourFinderArgs, ContourFinderConfig,
    ContourHierarchyEntry, ContourTraceAlgorithm, Contours, EidosResult, PointI,
};
use eidos_core::{
    CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvOperationId, CvOperationMetrics,
    CvPathDeclaration, CvPathKind, CvPathPolicy, EidosError, FourCc,
};
use eidos_frame::validate_mask_dst;
use smallvec::SmallVec;
use std::mem::size_of;

const BACKGROUND_VISITED_LABEL_U16: u32 = u16::MAX as u32;
const BACKGROUND_VISITED_LABEL_U32: u32 = u32::MAX;
const BACKGROUND_VISITED_LABEL_U8: u32 = u8::MAX as u32;

impl ContourFinder {
    #[inline]
    fn background_visited_label(&self) -> u32 {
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

    pub fn apply(&mut self, args: ContourFinderArgs<'_>) -> EidosResult<&Contours> {
        let descriptor = args.mask.as_frame().descriptor();
        let dimensions = CvDimensions {
            width: descriptor.width,
            height: descriptor.height,
        };
        let timer = self
            .metrics
            .begin(descriptor.fourcc, descriptor.fourcc, dimensions, None);
        let kernel = contour_finder_kernel(descriptor.fourcc)?;
        validate_mask_dst(args.mask)?;
        let rows = args.mask.as_frame().visible_rows(0)?;
        let width = rows.row_bytes();
        let height = rows.len();
        let pixels = width
            .checked_mul(height)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "contour label buffer size overflowed",
            })?;
        if pixels >= u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "contour queue index exceeds reserved u32 label capacity",
            });
        }
        let mut mask_rows = SmallVec::<[&[u8]; 2048]>::new();
        for y in 0..height {
            let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "contour row is outside frame data",
            })?;
            mask_rows.push(row.data());
        }
        self.hierarchy.clear();
        for contour in self.contours.items.drain(..) {
            self.point_buffers.push(contour.points);
        }
        if self.config.algorithm == ContourTraceAlgorithm::RasterBoundaryScan {
            self.trace_raster_boundary_scan(&mask_rows, width, height, pixels);
            self.metrics.select_path(kernel.path_kind);
            self.metrics.record_pixels(pixels as u64, 0);
            self.metrics
                .record_scratch_high_water(self.raster_boundary_scratch_bytes());
            self.metrics.finish(timer);
            return Ok(&self.contours);
        }
        if self.config.algorithm == ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing {
            self.trace_suzuki_abe_external_borders(&mask_rows, width, height, pixels);
            self.metrics.select_path(kernel.path_kind);
            self.metrics.record_pixels(pixels as u64, 0);
            self.metrics
                .record_scratch_high_water(self.raster_boundary_scratch_bytes());
            self.metrics.finish(timer);
            return Ok(&self.contours);
        }
        if self.config.algorithm == ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing {
            self.trace_suzuki_abe_ccomp_borders(&mask_rows, width, height, pixels);
            self.metrics.select_path(kernel.path_kind);
            self.metrics.record_pixels(pixels as u64, 0);
            self.metrics
                .record_scratch_high_water(self.suzuki_abe_ccomp_scratch_bytes());
            self.metrics.finish(timer);
            return Ok(&self.contours);
        }
        if self.config.external_only {
            self.trace_external_component_boundaries(&mask_rows, width, height, pixels);
            self.metrics.select_path(kernel.path_kind);
            self.metrics.record_pixels(pixels as u64, 0);
            self.metrics
                .record_scratch_high_water(self.external_component_scratch_bytes());
            self.metrics.finish(timer);
            return Ok(&self.contours);
        }
        let mut use_tiny_labels = true;
        let mut use_wide_labels = false;
        'trace_components: loop {
            if use_tiny_labels {
                self.labels.use_tiny(pixels);
            } else if use_wide_labels {
                self.labels.use_wide(pixels);
            } else {
                self.labels.use_compact(pixels);
            }
            self.label_to_contour.clear();
            self.label_to_contour.push(None);
            for contour in self.contours.items.drain(..) {
                self.point_buffers.push(contour.points);
            }
            self.hierarchy.clear();

            if use_tiny_labels && self.config.connectivity == ContourConnectivity::Four {
                if self.trace_connected_component_boundaries_u8(&mask_rows, width, height) {
                    use_tiny_labels = false;
                    continue 'trace_components;
                }
                break;
            }

            let mut next_label = 1u32;
            for y in 0..height {
                let row = mask_rows[y];
                let row_base = y * width;
                let mut x = 0usize;
                while x < width {
                    let index = y * width + x;
                    if mask_rows[y][x] == 0 || self.labels.get(index) != 0 {
                        while x < width && (row[x] == 0 || self.labels.get(row_base + x) != 0) {
                            x += 1;
                        }
                        continue;
                    }
                    if use_tiny_labels && next_label == BACKGROUND_VISITED_LABEL_U8 {
                        use_tiny_labels = false;
                        continue 'trace_components;
                    }
                    if !use_wide_labels && next_label == BACKGROUND_VISITED_LABEL_U16 {
                        use_tiny_labels = false;
                        use_wide_labels = true;
                        continue 'trace_components;
                    }
                    let contour =
                        self.trace_component_boundary(&mask_rows, width, height, x, y, next_label)?;
                    if !contour.points.is_empty() {
                        let contour_index = self.contours.items.len();
                        self.contours.items.push(contour);
                        self.hierarchy.push(ContourHierarchyEntry::default());
                        if self.label_to_contour.len() <= next_label as usize {
                            self.label_to_contour.resize(next_label as usize + 1, None);
                        }
                        self.label_to_contour[next_label as usize] = Some(contour_index);
                    }
                    next_label = next_label.saturating_add(1);
                    x += 1;
                }
            }

            if !self.config.external_only {
                self.trace_hole_contours(&mask_rows, width, height)?;
            }
            break;
        }

        let scratch_bytes = self.labels.capacity_bytes()
            + self.queue.capacity() * size_of::<u32>()
            + self.marked_boundary_indices.capacity() * size_of::<u32>()
            + self.label_to_contour.capacity() * size_of::<Option<usize>>();
        self.metrics.select_path(kernel.path_kind);
        self.metrics.record_pixels(pixels as u64, 0);
        self.metrics.record_scratch_high_water(scratch_bytes);
        self.metrics.finish(timer);
        Ok(&self.contours)
    }

    fn trace_connected_component_boundaries_u8(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
    ) -> bool {
        let Self {
            config,
            labels,
            queue,
            marked_boundary_indices,
            label_to_contour,
            point_buffers,
            contours,
            hierarchy,
            ..
        } = self;
        let LabelPlane::U8(labels) = labels else {
            return false;
        };
        let config = *config;
        let labels = labels.as_mut_slice();
        let mut next_label = 1u8;

        for y in 0..height {
            let row = mask_rows[y];
            let row_base = y * width;
            let mut x = 0usize;
            while x < width {
                let index = row_base + x;
                if row[x] == 0 || labels[index] != 0 {
                    while x < width && (row[x] == 0 || labels[row_base + x] != 0) {
                        x += 1;
                    }
                    continue;
                }
                if next_label == BACKGROUND_VISITED_LABEL_U8 as u8 {
                    return true;
                }

                let contour = trace_component_boundary_scanline_u8(
                    labels,
                    queue,
                    point_buffers,
                    config.roi_offset,
                    mask_rows,
                    width,
                    height,
                    x,
                    y,
                    next_label,
                );
                if !contour.points.is_empty() {
                    let contour_index = contours.items.len();
                    contours.items.push(contour);
                    hierarchy.push(ContourHierarchyEntry::default());
                    if label_to_contour.len() <= next_label as usize {
                        label_to_contour.resize(next_label as usize + 1, None);
                    }
                    label_to_contour[next_label as usize] = Some(contour_index);
                }
                next_label = next_label.saturating_add(1);
                x += 1;
            }
        }

        if !config.external_only {
            trace_hole_contours_u8(
                labels,
                queue,
                marked_boundary_indices,
                label_to_contour,
                point_buffers,
                contours,
                hierarchy,
                config.roi_offset,
                mask_rows,
                width,
                height,
            );
        }
        false
    }

    fn trace_raster_boundary_scan(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        pixels: usize,
    ) {
        self.boundary_marks.ensure_clear(pixels);
        self.queue.clear();
        for y in 0..height {
            for x in 0..width {
                let index = y * width + x;
                if self.boundary_marks.is_set(index)
                    || !is_boundary_at(mask_rows, width, height, x, y)
                {
                    continue;
                }
                let contour = self.trace_boundary_component(mask_rows, width, height, x, y);
                if !contour.points.is_empty() {
                    self.contours.items.push(contour);
                    self.hierarchy.push(ContourHierarchyEntry::default());
                }
            }
        }
    }

    fn trace_boundary_component(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        start_x: usize,
        start_y: usize,
    ) -> Contour {
        let start = start_y * width + start_x;
        self.boundary_marks.set(start);
        self.queue.push(start as u32);
        let mut points = self.point_buffers.pop().unwrap_or_default();
        points.clear();
        while let Some(index) = self.queue.pop() {
            let index = index as usize;
            let x = index % width;
            let y = index / width;
            points.push(PointI {
                x: (x as i32).saturating_add(self.config.roi_offset.x),
                y: (y as i32).saturating_add(self.config.roi_offset.y),
            });
            self.enqueue_boundary_neighbors(mask_rows, width, height, x, y);
        }
        Contour { points }
    }

    fn enqueue_boundary_neighbors(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        x: usize,
        y: usize,
    ) {
        let x0 = x.saturating_sub(1);
        let x1 = (x + 1).min(width.saturating_sub(1));
        let y0 = y.saturating_sub(1);
        let y1 = (y + 1).min(height.saturating_sub(1));
        for yy in y0..=y1 {
            for xx in x0..=x1 {
                if xx == x && yy == y {
                    continue;
                }
                let index = yy * width + xx;
                if self.boundary_marks.is_set(index)
                    || !is_boundary_at(mask_rows, width, height, xx, yy)
                {
                    continue;
                }
                self.boundary_marks.set(index);
                self.queue.push(index as u32);
            }
        }
    }

    fn raster_boundary_scratch_bytes(&self) -> usize {
        self.boundary_marks.capacity_bytes()
            + self.background_marks.capacity_bytes()
            + self.queue.capacity() * size_of::<u32>()
            + self.hierarchy.capacity() * size_of::<ContourHierarchyEntry>()
    }

    fn trace_suzuki_abe_external_borders(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        pixels: usize,
    ) {
        self.boundary_marks.ensure_clear(pixels);
        self.mark_frame_connected_background(mask_rows, width, height, pixels);
        for y in 0..height {
            let row = mask_rows[y];
            let row_base = y * width;
            let mut x = 0usize;
            while x < width {
                while x < width && row[x] == 0 {
                    x += 1;
                }
                if x >= width {
                    break;
                }
                let index = row_base + x;
                if !self.boundary_marks.is_set(index)
                    && self.is_suzuki_abe_external_start(row_base, row, x)
                {
                    let contour = self.trace_moore_external_border(mask_rows, width, height, x, y);
                    if !contour.points.is_empty() {
                        self.contours.items.push(contour);
                        self.hierarchy.push(ContourHierarchyEntry::default());
                    }
                }
                while x < width && row[x] != 0 {
                    x += 1;
                }
            }
        }
    }

    fn trace_suzuki_abe_ccomp_borders(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        pixels: usize,
    ) {
        if !self.trace_suzuki_abe_ccomp_borders_u8(mask_rows, width, height) {
            return;
        }
        if !self.trace_suzuki_abe_ccomp_borders_i16(mask_rows, width, height, pixels) {
            return;
        }
        self.suzuki_labels.resize(pixels, 0);
        for y in 0..height {
            let row = mask_rows[y];
            let row_base = y * width;
            for x in 0..width {
                self.suzuki_labels[row_base + x] = i32::from(row[x] != 0);
            }
        }

        self.suzuki_nbd_to_contour.clear();
        self.suzuki_border_parent_nbd.clear();
        self.suzuki_border_is_hole.clear();
        self.suzuki_nbd_to_contour.resize(2, None);
        self.suzuki_border_parent_nbd.resize(2, 1);
        self.suzuki_border_is_hole.resize(2, false);

        let mut nbd = 1i32;
        for y in 0..height {
            let mut lnbd = 1i32;
            for x in 0..width {
                let index = y * width + x;
                let value = self.suzuki_labels[index];
                if value == 0 {
                    continue;
                }

                let mut start_neighbor = None;
                let mut is_hole = false;
                if value == 1
                    && suzuki_label(
                        &self.suzuki_labels,
                        width,
                        height,
                        x as isize - 1,
                        y as isize,
                    ) == 0
                {
                    nbd = nbd.saturating_add(1);
                    start_neighbor = Some((x as isize - 1, y as isize));
                } else if value >= 1
                    && suzuki_label(
                        &self.suzuki_labels,
                        width,
                        height,
                        x as isize + 1,
                        y as isize,
                    ) == 0
                {
                    nbd = nbd.saturating_add(1);
                    start_neighbor = Some((x as isize + 1, y as isize));
                    is_hole = true;
                    if value > 1 {
                        lnbd = value;
                    }
                }

                if let Some((neighbor_x, neighbor_y)) = start_neighbor {
                    let parent_nbd = suzuki_parent_border_nbd(
                        lnbd,
                        is_hole,
                        &self.suzuki_border_parent_nbd,
                        &self.suzuki_border_is_hole,
                    );
                    let parent = if parent_nbd > 1 {
                        self.suzuki_nbd_to_contour
                            .get(parent_nbd as usize)
                            .and_then(|contour| *contour)
                    } else {
                        None
                    };

                    let contour = trace_suzuki_abe_border(
                        &mut self.suzuki_labels,
                        &mut self.point_buffers,
                        self.config.roi_offset,
                        width,
                        height,
                        x as isize,
                        y as isize,
                        neighbor_x,
                        neighbor_y,
                        nbd,
                    );

                    let contour_index = if !self.config.external_only || !is_hole {
                        if contour.points.is_empty() {
                            None
                        } else {
                            let contour_index = self.contours.items.len();
                            self.contours.items.push(contour);
                            let next_sibling = parent
                                .and_then(|parent_index| self.hierarchy.get(parent_index))
                                .and_then(|entry| entry.first_child);
                            self.hierarchy.push(ContourHierarchyEntry {
                                parent,
                                first_child: None,
                                next_sibling,
                                is_hole,
                            });
                            if let Some(parent_index) = parent {
                                self.hierarchy[parent_index].first_child = Some(contour_index);
                            }
                            Some(contour_index)
                        }
                    } else {
                        self.point_buffers.push(contour.points);
                        None
                    };

                    let nbd_index = nbd as usize;
                    if self.suzuki_nbd_to_contour.len() <= nbd_index {
                        self.suzuki_nbd_to_contour.resize(nbd_index + 1, None);
                        self.suzuki_border_parent_nbd.resize(nbd_index + 1, 1);
                        self.suzuki_border_is_hole.resize(nbd_index + 1, false);
                    }
                    self.suzuki_nbd_to_contour[nbd_index] = contour_index;
                    self.suzuki_border_parent_nbd[nbd_index] = parent_nbd;
                    self.suzuki_border_is_hole[nbd_index] = is_hole;
                }

                let updated = self.suzuki_labels[index];
                if updated != 0 && updated != 1 {
                    lnbd = updated.abs();
                }
            }
        }
    }

    fn trace_suzuki_abe_ccomp_borders_u8(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
    ) -> bool {
        if mask_all_nonzero(mask_rows, width, height) {
            self.trace_all_foreground_frame_contour(width, height);
            return false;
        }
        if !mask_likely_fits_suzuki_u8_budget(mask_rows, width, height) {
            return true;
        }
        let padded_width = width + 2;
        let padded_height = height + 2;
        let padded_pixels = padded_width * padded_height;
        self.suzuki_labels_u8.resize(padded_pixels, 0);
        self.suzuki_u8_row_states.resize(height, SUZUKI_ROW_EMPTY);
        self.suzuki_labels_u8[..padded_width].fill(0);
        self.suzuki_labels_u8[(padded_height - 1) * padded_width..].fill(0);
        for y in 0..height {
            let src = mask_rows[y];
            let row_base = (y + 1) * padded_width;
            self.suzuki_labels_u8[row_base] = 0;
            self.suzuki_labels_u8[row_base + width + 1] = 0;
            let dst_base = row_base + 1;
            let dst = &mut self.suzuki_labels_u8[dst_base..dst_base + width];
            if row_all_zero(src, width) {
                self.suzuki_u8_row_states[y] = SUZUKI_ROW_EMPTY;
                continue;
            }
            if row_all_nonzero(src, width) {
                dst.fill(1);
                self.suzuki_u8_row_states[y] = SUZUKI_ROW_FULL;
                continue;
            }
            let mut foreground_count = 0usize;
            for x in 0..width {
                let value = u8::from(src[x] != 0);
                foreground_count += value as usize;
                dst[x] = value;
            }
            self.suzuki_u8_row_states[y] = if foreground_count == 0 {
                SUZUKI_ROW_EMPTY
            } else if foreground_count == width {
                SUZUKI_ROW_FULL
            } else {
                SUZUKI_ROW_MIXED
            };
        }
        for y in 0..height {
            if self.suzuki_u8_row_states[y] != SUZUKI_ROW_EMPTY {
                continue;
            }
            let previous_nonempty = y > 0 && self.suzuki_u8_row_states[y - 1] != SUZUKI_ROW_EMPTY;
            let next_nonempty =
                y + 1 < height && self.suzuki_u8_row_states[y + 1] != SUZUKI_ROW_EMPTY;
            if previous_nonempty || next_nonempty {
                let row_base = (y + 1) * padded_width + 1;
                self.suzuki_labels_u8[row_base..row_base + width].fill(0);
            }
        }

        self.suzuki_nbd_to_contour.clear();
        self.suzuki_border_parent_nbd.clear();
        self.suzuki_border_is_hole.clear();
        self.suzuki_nbd_to_contour.resize(2, None);
        self.suzuki_border_parent_nbd.resize(2, 1);
        self.suzuki_border_is_hole.resize(2, false);

        let mut nbd = 1i32;
        for y in 1..=height {
            match self.suzuki_u8_row_states[y - 1] {
                SUZUKI_ROW_EMPTY => continue,
                SUZUKI_ROW_FULL => {
                    if self.trace_suzuki_abe_full_u8_row(padded_width, width, y, &mut nbd) {
                        return true;
                    }
                    continue;
                }
                _ => {}
            }
            let row_base = y * padded_width;
            let mut lnbd = 1i32;
            let mut x = 1usize;
            while x <= width {
                while x <= width && suzuki_low_u8(self.suzuki_labels_u8[row_base + x]) == 0 {
                    x += 1;
                }
                if x > width {
                    break;
                }

                let run_start = x;
                let left = suzuki_low_u8(self.suzuki_labels_u8[row_base + run_start - 1]);
                if self.suzuki_labels_u8[row_base + run_start] == 1 && left == 0 {
                    if nbd == SUZUKI_U8_MAX_LABEL as i32 {
                        self.contours.items.clear();
                        self.hierarchy.clear();
                        return true;
                    }
                    nbd += 1;
                    self.trace_suzuki_abe_ccomp_border_u8(
                        padded_width,
                        run_start,
                        y,
                        run_start - 1,
                        y,
                        nbd as u8,
                        false,
                        lnbd,
                    );
                }

                while x <= width && suzuki_low_u8(self.suzuki_labels_u8[row_base + x]) != 0 {
                    let value = suzuki_low_u8(self.suzuki_labels_u8[row_base + x]);
                    if value > 1 {
                        lnbd = i32::from(value);
                    }
                    x += 1;
                }

                let run_end = x - 1;
                let right = suzuki_low_u8(self.suzuki_labels_u8[row_base + run_end + 1]);
                let end_raw = self.suzuki_labels_u8[row_base + run_end];
                let end_value = suzuki_low_u8(end_raw);
                if end_value >= 1 && right == 0 && (end_raw & SUZUKI_U8_RIGHT_FLAG) == 0 {
                    if nbd == SUZUKI_U8_MAX_LABEL as i32 {
                        self.contours.items.clear();
                        self.hierarchy.clear();
                        return true;
                    }
                    nbd += 1;
                    if end_value > 1 {
                        lnbd = i32::from(end_value);
                    }
                    self.trace_suzuki_abe_ccomp_border_u8(
                        padded_width,
                        run_end,
                        y,
                        run_end + 1,
                        y,
                        nbd as u8,
                        true,
                        lnbd,
                    );
                }
            }
        }
        false
    }

    fn trace_all_foreground_frame_contour(&mut self, width: usize, height: usize) {
        let mut points = self.point_buffers.pop().unwrap_or_default();
        points.clear();
        if width == 0 || height == 0 {
            return;
        }
        push_frame_boundary_points(&mut points, self.config.roi_offset, width, height);
        self.contours.items.push(Contour { points });
        self.hierarchy.push(ContourHierarchyEntry::default());
    }

    fn trace_suzuki_abe_full_u8_row(
        &mut self,
        padded_width: usize,
        width: usize,
        y: usize,
        nbd: &mut i32,
    ) -> bool {
        let row_base = y * padded_width;
        if self.suzuki_labels_u8[row_base + 1] == 1
            && suzuki_low_u8(self.suzuki_labels_u8[row_base]) == 0
        {
            if *nbd == SUZUKI_U8_MAX_LABEL as i32 {
                self.contours.items.clear();
                self.hierarchy.clear();
                return true;
            }
            *nbd += 1;
            self.trace_suzuki_abe_ccomp_border_u8(padded_width, 1, y, 0, y, *nbd as u8, false, 1);
        }

        let run_end = width;
        let right = suzuki_low_u8(self.suzuki_labels_u8[row_base + run_end + 1]);
        let end_raw = self.suzuki_labels_u8[row_base + run_end];
        let end_value = suzuki_low_u8(end_raw);
        if end_value >= 1 && right == 0 && (end_raw & SUZUKI_U8_RIGHT_FLAG) == 0 {
            if *nbd == SUZUKI_U8_MAX_LABEL as i32 {
                self.contours.items.clear();
                self.hierarchy.clear();
                return true;
            }
            *nbd += 1;
            let lnbd = if end_value > 1 {
                i32::from(end_value)
            } else {
                1
            };
            self.trace_suzuki_abe_ccomp_border_u8(
                padded_width,
                run_end,
                y,
                run_end + 1,
                y,
                *nbd as u8,
                true,
                lnbd,
            );
        }
        false
    }

    #[allow(clippy::too_many_arguments)]
    fn trace_suzuki_abe_ccomp_border_u8(
        &mut self,
        padded_width: usize,
        start_x: usize,
        start_y: usize,
        neighbor_x: usize,
        neighbor_y: usize,
        nbd: u8,
        is_hole: bool,
        lnbd: i32,
    ) {
        let parent_nbd = suzuki_parent_border_nbd(
            lnbd,
            is_hole,
            &self.suzuki_border_parent_nbd,
            &self.suzuki_border_is_hole,
        );
        let parent = if parent_nbd > 1 {
            self.suzuki_nbd_to_contour
                .get(parent_nbd as usize)
                .and_then(|contour| *contour)
        } else {
            None
        };

        let contour = trace_suzuki_abe_border_u8(
            &mut self.suzuki_labels_u8,
            &mut self.point_buffers,
            self.config.roi_offset,
            padded_width,
            start_x,
            start_y,
            neighbor_x,
            neighbor_y,
            nbd,
        );

        let contour_index = if !self.config.external_only || !is_hole {
            if contour.points.is_empty() {
                None
            } else {
                let contour_index = self.contours.items.len();
                self.contours.items.push(contour);
                let next_sibling = parent
                    .and_then(|parent_index| self.hierarchy.get(parent_index))
                    .and_then(|entry| entry.first_child);
                self.hierarchy.push(ContourHierarchyEntry {
                    parent,
                    first_child: None,
                    next_sibling,
                    is_hole,
                });
                if let Some(parent_index) = parent {
                    self.hierarchy[parent_index].first_child = Some(contour_index);
                }
                Some(contour_index)
            }
        } else {
            self.point_buffers.push(contour.points);
            None
        };

        let nbd_index = nbd as usize;
        if self.suzuki_nbd_to_contour.len() <= nbd_index {
            self.suzuki_nbd_to_contour.resize(nbd_index + 1, None);
            self.suzuki_border_parent_nbd.resize(nbd_index + 1, 1);
            self.suzuki_border_is_hole.resize(nbd_index + 1, false);
        }
        self.suzuki_nbd_to_contour[nbd_index] = contour_index;
        self.suzuki_border_parent_nbd[nbd_index] = parent_nbd;
        self.suzuki_border_is_hole[nbd_index] = is_hole;
    }

    fn trace_suzuki_abe_ccomp_borders_i16(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        pixels: usize,
    ) -> bool {
        self.suzuki_labels_i16.resize(pixels, 0);
        for y in 0..height {
            let row = mask_rows[y];
            let row_base = y * width;
            for x in 0..width {
                self.suzuki_labels_i16[row_base + x] = i16::from(row[x] != 0);
            }
        }

        self.suzuki_nbd_to_contour.clear();
        self.suzuki_border_parent_nbd.clear();
        self.suzuki_border_is_hole.clear();
        self.suzuki_nbd_to_contour.resize(2, None);
        self.suzuki_border_parent_nbd.resize(2, 1);
        self.suzuki_border_is_hole.resize(2, false);

        let mut nbd = 1i32;
        for y in 0..height {
            let mut lnbd = 1i32;
            let row_base = y * width;
            let mut x = 0usize;
            while x < width {
                let index = y * width + x;
                let value = i32::from(self.suzuki_labels_i16[index]);
                if value == 0 {
                    x += 1;
                    continue;
                }

                let run_start = x;
                let left = if run_start == 0 {
                    0
                } else {
                    i32::from(self.suzuki_labels_i16[row_base + run_start - 1])
                };
                if value == 1 && left == 0 {
                    if nbd == i16::MAX as i32 {
                        self.contours.items.clear();
                        self.hierarchy.clear();
                        return true;
                    }
                    nbd += 1;
                    self.trace_suzuki_abe_ccomp_border_i16(
                        width,
                        height,
                        run_start,
                        y,
                        run_start as isize - 1,
                        y as isize,
                        nbd as i16,
                        false,
                        lnbd,
                    );
                }

                while x < width && self.suzuki_labels_i16[row_base + x] != 0 {
                    let value = i32::from(self.suzuki_labels_i16[row_base + x]);
                    if value.abs() > 1 {
                        lnbd = value.abs();
                    }
                    x += 1;
                }

                let run_end = x - 1;
                let right = if run_end + 1 < width {
                    i32::from(self.suzuki_labels_i16[row_base + run_end + 1])
                } else {
                    0
                };
                let end_value = i32::from(self.suzuki_labels_i16[row_base + run_end]);
                if end_value >= 1 && right == 0 {
                    if nbd == i16::MAX as i32 {
                        self.contours.items.clear();
                        self.hierarchy.clear();
                        return true;
                    }
                    nbd += 1;
                    if end_value > 1 {
                        lnbd = end_value;
                    }
                    self.trace_suzuki_abe_ccomp_border_i16(
                        width,
                        height,
                        run_end,
                        y,
                        run_end as isize + 1,
                        y as isize,
                        nbd as i16,
                        true,
                        lnbd,
                    );
                }
            }
        }
        false
    }

    #[allow(clippy::too_many_arguments)]
    fn trace_suzuki_abe_ccomp_border_i16(
        &mut self,
        width: usize,
        height: usize,
        start_x: usize,
        start_y: usize,
        neighbor_x: isize,
        neighbor_y: isize,
        nbd: i16,
        is_hole: bool,
        lnbd: i32,
    ) {
        let parent_nbd = suzuki_parent_border_nbd(
            lnbd,
            is_hole,
            &self.suzuki_border_parent_nbd,
            &self.suzuki_border_is_hole,
        );
        let parent = if parent_nbd > 1 {
            self.suzuki_nbd_to_contour
                .get(parent_nbd as usize)
                .and_then(|contour| *contour)
        } else {
            None
        };

        let contour = trace_suzuki_abe_border_i16(
            &mut self.suzuki_labels_i16,
            &mut self.point_buffers,
            self.config.roi_offset,
            width,
            height,
            start_x as isize,
            start_y as isize,
            neighbor_x,
            neighbor_y,
            nbd,
        );

        let contour_index = if !self.config.external_only || !is_hole {
            if contour.points.is_empty() {
                None
            } else {
                let contour_index = self.contours.items.len();
                self.contours.items.push(contour);
                let next_sibling = parent
                    .and_then(|parent_index| self.hierarchy.get(parent_index))
                    .and_then(|entry| entry.first_child);
                self.hierarchy.push(ContourHierarchyEntry {
                    parent,
                    first_child: None,
                    next_sibling,
                    is_hole,
                });
                if let Some(parent_index) = parent {
                    self.hierarchy[parent_index].first_child = Some(contour_index);
                }
                Some(contour_index)
            }
        } else {
            self.point_buffers.push(contour.points);
            None
        };

        let nbd_index = nbd as usize;
        if self.suzuki_nbd_to_contour.len() <= nbd_index {
            self.suzuki_nbd_to_contour.resize(nbd_index + 1, None);
            self.suzuki_border_parent_nbd.resize(nbd_index + 1, 1);
            self.suzuki_border_is_hole.resize(nbd_index + 1, false);
        }
        self.suzuki_nbd_to_contour[nbd_index] = contour_index;
        self.suzuki_border_parent_nbd[nbd_index] = parent_nbd;
        self.suzuki_border_is_hole[nbd_index] = is_hole;
    }

    fn suzuki_abe_ccomp_scratch_bytes(&self) -> usize {
        self.suzuki_labels_u8.capacity() * size_of::<u8>()
            + self.suzuki_u8_row_states.capacity() * size_of::<u8>()
            + self.suzuki_labels_i16.capacity() * size_of::<i16>()
            + self.suzuki_labels.capacity() * size_of::<i32>()
            + self.suzuki_nbd_to_contour.capacity() * size_of::<Option<usize>>()
            + self.suzuki_border_parent_nbd.capacity() * size_of::<i32>()
            + self.suzuki_border_is_hole.capacity() * size_of::<bool>()
            + self.hierarchy.capacity() * size_of::<ContourHierarchyEntry>()
    }

    fn mark_frame_connected_background(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        pixels: usize,
    ) {
        self.background_marks.ensure_clear(pixels);
        self.queue.clear();
        if width == 0 || height == 0 {
            return;
        }
        for x in 0..width {
            self.try_enqueue_external_background(mask_rows, width, x, 0);
            if height > 1 {
                self.try_enqueue_external_background(mask_rows, width, x, height - 1);
            }
        }
        for y in 1..height.saturating_sub(1) {
            self.try_enqueue_external_background(mask_rows, width, 0, y);
            if width > 1 {
                self.try_enqueue_external_background(mask_rows, width, width - 1, y);
            }
        }
        while let Some(index) = self.queue.pop() {
            let index = index as usize;
            let x = index % width;
            let y = index / width;
            if x > 0 {
                self.try_enqueue_external_background(mask_rows, width, x - 1, y);
            }
            if x + 1 < width {
                self.try_enqueue_external_background(mask_rows, width, x + 1, y);
            }
            if y > 0 {
                self.try_enqueue_external_background(mask_rows, width, x, y - 1);
            }
            if y + 1 < height {
                self.try_enqueue_external_background(mask_rows, width, x, y + 1);
            }
        }
    }

    fn try_enqueue_external_background(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        x: usize,
        y: usize,
    ) {
        let index = y * width + x;
        if self.background_marks.is_set(index) || mask_rows[y][x] != 0 {
            return;
        }
        self.background_marks.set(index);
        self.queue.push(index as u32);
    }

    #[inline]
    fn is_suzuki_abe_external_start(&self, row_base: usize, row: &[u8], x: usize) -> bool {
        x == 0 || (row[x - 1] == 0 && self.background_marks.is_set(row_base + x - 1))
    }

    fn trace_moore_external_border(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        start_x: usize,
        start_y: usize,
    ) -> Contour {
        let mut points = self.point_buffers.pop().unwrap_or_default();
        points.clear();

        let start = BorderPoint {
            x: start_x as isize,
            y: start_y as isize,
        };
        let mut current = start;
        let mut previous = BorderPoint {
            x: start.x - 1,
            y: start.y,
        };
        let mut second = None;
        let mut steps = 0usize;
        let max_steps = width.saturating_mul(height).saturating_mul(8).max(1);

        loop {
            let current_index = current.y as usize * width + current.x as usize;
            if !self.boundary_marks.is_set(current_index) {
                self.boundary_marks.set(current_index);
                points.push(PointI {
                    x: (current.x as i32).saturating_add(self.config.roi_offset.x),
                    y: (current.y as i32).saturating_add(self.config.roi_offset.y),
                });
            }

            let Some((next, next_previous)) =
                next_moore_border_point(mask_rows, width, height, current, previous)
            else {
                break;
            };
            if second.is_none() {
                second = Some(next);
            } else if current == start && Some(next) == second {
                break;
            }
            previous = next_previous;
            current = next;
            steps = steps.saturating_add(1);
            if steps > max_steps {
                break;
            }
        }

        Contour { points }
    }

    fn trace_external_component_boundaries(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        pixels: usize,
    ) {
        self.boundary_marks.ensure_clear(pixels);
        self.queue.clear();
        for y in 0..height {
            let row = mask_rows[y];
            let row_base = y * width;
            let mut x = 0usize;
            while x < width {
                let index = y * width + x;
                if mask_rows[y][x] == 0 || self.boundary_marks.is_set(index) {
                    while x < width && (row[x] == 0 || self.boundary_marks.is_set(row_base + x)) {
                        x += 1;
                    }
                    continue;
                }
                let contour =
                    self.trace_external_component_boundary(mask_rows, width, height, x, y);
                if !contour.points.is_empty() {
                    self.contours.items.push(contour);
                    self.hierarchy.push(ContourHierarchyEntry::default());
                }
                x += 1;
            }
        }
    }

    fn trace_external_component_boundary(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        start_x: usize,
        start_y: usize,
    ) -> Contour {
        if self.config.connectivity == ContourConnectivity::Four {
            return self.trace_external_component_boundary_scanline(
                mask_rows, width, height, start_x, start_y,
            );
        }
        let start = start_y * width + start_x;
        self.boundary_marks.set(start);
        self.queue.push(start as u32);

        let mut points = self.point_buffers.pop().unwrap_or_default();
        points.clear();
        while let Some(index) = self.queue.pop() {
            let index = index as usize;
            let x = index % width;
            let y = index / width;

            if is_boundary(mask_rows, width, height, x, y) {
                points.push(PointI {
                    x: (x as i32).saturating_add(self.config.roi_offset.x),
                    y: (y as i32).saturating_add(self.config.roi_offset.y),
                });
            }

            self.enqueue_external_component_neighbors(mask_rows, width, height, x, y);
        }

        Contour { points }
    }

    fn trace_external_component_boundary_scanline(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        start_x: usize,
        start_y: usize,
    ) -> Contour {
        self.queue.push((start_y * width + start_x) as u32);

        let mut points = self.point_buffers.pop().unwrap_or_default();
        points.clear();

        while let Some(seed) = self.queue.pop() {
            let seed = seed as usize;
            if self.boundary_marks.is_set(seed) {
                continue;
            }
            let y = seed / width;
            let x = seed - y * width;
            if mask_rows[y][x] == 0 {
                continue;
            }

            let row = mask_rows[y];
            let row_base = y * width;
            let mut left = x;
            while left > 0 {
                let next = left - 1;
                if row[next] == 0 || self.boundary_marks.is_set(row_base + next) {
                    break;
                }
                left = next;
            }
            let mut right = x;
            while right + 1 < width {
                let next = right + 1;
                if row[next] == 0 || self.boundary_marks.is_set(row_base + next) {
                    break;
                }
                right = next;
            }

            self.boundary_marks
                .set_range(row_base + left, row_base + right + 1);
            push_scanline_run_boundary_points(
                &mut points,
                self.config.roi_offset,
                mask_rows,
                width,
                height,
                left,
                right,
                y,
            );

            if y > 0 {
                self.enqueue_external_scanline_neighbor_runs(mask_rows, width, y - 1, left, right);
            }
            if y + 1 < height {
                self.enqueue_external_scanline_neighbor_runs(mask_rows, width, y + 1, left, right);
            }
        }

        Contour { points }
    }

    fn enqueue_external_scanline_neighbor_runs(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        y: usize,
        left: usize,
        right: usize,
    ) {
        let row = mask_rows[y];
        let row_base = y * width;
        let mut x = left;
        while x <= right {
            let index = row_base + x;
            if row[x] == 0 || self.boundary_marks.is_set(index) {
                x += 1;
                continue;
            }
            self.queue.push(index as u32);
            x += 1;
            while x <= right && row[x] != 0 && !self.boundary_marks.is_set(row_base + x) {
                x += 1;
            }
        }
    }

    fn enqueue_external_component_neighbors(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        x: usize,
        y: usize,
    ) {
        self.try_enqueue_external(mask_rows, width, x.wrapping_sub(1), y, x > 0);
        self.try_enqueue_external(mask_rows, width, x + 1, y, x + 1 < width);
        self.try_enqueue_external(mask_rows, width, x, y.wrapping_sub(1), y > 0);
        self.try_enqueue_external(mask_rows, width, x, y + 1, y + 1 < height);
        if self.config.connectivity == ContourConnectivity::Eight {
            self.try_enqueue_external(
                mask_rows,
                width,
                x.wrapping_sub(1),
                y.wrapping_sub(1),
                x > 0 && y > 0,
            );
            self.try_enqueue_external(
                mask_rows,
                width,
                x + 1,
                y.wrapping_sub(1),
                x + 1 < width && y > 0,
            );
            self.try_enqueue_external(
                mask_rows,
                width,
                x.wrapping_sub(1),
                y + 1,
                x > 0 && y + 1 < height,
            );
            self.try_enqueue_external(
                mask_rows,
                width,
                x + 1,
                y + 1,
                x + 1 < width && y + 1 < height,
            );
        }
    }

    fn try_enqueue_external(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        x: usize,
        y: usize,
        in_bounds: bool,
    ) {
        if !in_bounds {
            return;
        }
        let index = y * width + x;
        if self.boundary_marks.is_set(index) || mask_rows[y][x] == 0 {
            return;
        }
        self.boundary_marks.set(index);
        self.queue.push(index as u32);
    }

    fn external_component_scratch_bytes(&self) -> usize {
        self.boundary_marks.capacity_bytes()
            + self.queue.capacity() * size_of::<u32>()
            + self.hierarchy.capacity() * size_of::<ContourHierarchyEntry>()
    }

    fn trace_component_boundary(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        start_x: usize,
        start_y: usize,
        label: u32,
    ) -> EidosResult<Contour> {
        if self.config.connectivity == ContourConnectivity::Four {
            return Ok(self.trace_component_boundary_scanline(
                mask_rows, width, height, start_x, start_y, label,
            ));
        }
        self.queue.clear();
        let start = start_y * width + start_x;
        self.labels.set(start, label);
        self.queue.push(start as u32);

        let mut points = self.point_buffers.pop().unwrap_or_default();
        points.clear();
        let mut contour = Contour { points };
        while let Some(index) = self.queue.pop() {
            let index = index as usize;
            let x = index % width;
            let y = index / width;

            if is_boundary(mask_rows, width, height, x, y) {
                contour.points.push(PointI {
                    x: (x as i32).saturating_add(self.config.roi_offset.x),
                    y: (y as i32).saturating_add(self.config.roi_offset.y),
                });
            }

            self.enqueue_component_neighbors(mask_rows, width, height, x, y, label);
        }

        Ok(contour)
    }

    fn trace_component_boundary_scanline(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        start_x: usize,
        start_y: usize,
        label: u32,
    ) -> Contour {
        self.queue.clear();
        self.queue.push((start_y * width + start_x) as u32);

        let mut points = self.point_buffers.pop().unwrap_or_default();
        points.clear();

        while let Some(seed) = self.queue.pop() {
            let seed = seed as usize;
            if self.labels.get(seed) != 0 {
                continue;
            }
            let y = seed / width;
            let x = seed - y * width;
            if mask_rows[y][x] == 0 {
                continue;
            }

            let row = mask_rows[y];
            let row_base = y * width;
            let mut left = x;
            while left > 0 {
                let next = left - 1;
                if row[next] == 0 || self.labels.get(row_base + next) != 0 {
                    break;
                }
                left = next;
            }
            let mut right = x;
            while right + 1 < width {
                let next = right + 1;
                if row[next] == 0 || self.labels.get(row_base + next) != 0 {
                    break;
                }
                right = next;
            }

            self.labels
                .fill_range(row_base + left, row_base + right + 1, label);

            push_scanline_run_boundary_points(
                &mut points,
                self.config.roi_offset,
                mask_rows,
                width,
                height,
                left,
                right,
                y,
            );

            if y > 0 {
                self.enqueue_scanline_neighbor_runs(mask_rows, width, y - 1, left, right);
            }
            if y + 1 < height {
                self.enqueue_scanline_neighbor_runs(mask_rows, width, y + 1, left, right);
            }
        }

        Contour { points }
    }

    fn enqueue_scanline_neighbor_runs(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        y: usize,
        left: usize,
        right: usize,
    ) {
        let row = mask_rows[y];
        let row_base = y * width;
        let mut x = left;
        while x <= right {
            let index = row_base + x;
            if row[x] == 0 || self.labels.get(index) != 0 {
                x += 1;
                continue;
            }
            self.queue.push(index as u32);
            x += 1;
            while x <= right && row[x] != 0 && self.labels.get(row_base + x) == 0 {
                x += 1;
            }
        }
    }

    fn trace_hole_contours(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
    ) -> EidosResult<()> {
        let background_visited_label = self.background_visited_label();
        for y in 0..height {
            let row = mask_rows[y];
            let row_base = y * width;
            let mut x = 0usize;
            while x < width {
                let index = y * width + x;
                if self.labels.get(index) == background_visited_label || mask_rows[y][x] != 0 {
                    while x < width
                        && (row[x] != 0
                            || self.labels.get(row_base + x) == background_visited_label)
                    {
                        x += 1;
                    }
                    continue;
                }
                if let Some((parent, contour)) =
                    self.trace_background_component(mask_rows, width, height, x, y)?
                {
                    let contour_index = self.contours.items.len();
                    self.contours.items.push(contour);
                    let next_sibling = self.hierarchy[parent].first_child;
                    self.hierarchy.push(ContourHierarchyEntry {
                        parent: Some(parent),
                        first_child: None,
                        next_sibling,
                        is_hole: true,
                    });
                    self.hierarchy[parent].first_child = Some(contour_index);
                }
                x += 1;
            }
        }
        Ok(())
    }

    fn trace_background_component(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        start_x: usize,
        start_y: usize,
    ) -> EidosResult<Option<(usize, Contour)>> {
        if self.config.connectivity == ContourConnectivity::Four {
            return Ok(self
                .trace_background_component_scanline(mask_rows, width, height, start_x, start_y));
        }
        self.queue.clear();
        self.marked_boundary_indices.clear();
        let start = start_y * width + start_x;
        let background_visited_label = self.background_visited_label();
        self.labels.set(start, background_visited_label);
        self.queue.push(start as u32);
        let mut touches_frame_border = false;
        let mut parent = None;
        let mut parent_label = 0u32;

        while let Some(index) = self.queue.pop() {
            let index = index as usize;
            let x = index % width;
            let y = index / width;
            let was_border_background = touches_frame_border;
            touches_frame_border |= x == 0 || y == 0 || x + 1 == width || y + 1 == height;

            self.visit_background_neighbor(mask_rows, width, x.wrapping_sub(1), y, x > 0);
            self.visit_background_neighbor(mask_rows, width, x + 1, y, x + 1 < width);
            self.visit_background_neighbor(mask_rows, width, x, y.wrapping_sub(1), y > 0);
            self.visit_background_neighbor(mask_rows, width, x, y + 1, y + 1 < height);

            if touches_frame_border {
                if !was_border_background {
                    self.clear_marked_boundary();
                    parent = None;
                    parent_label = 0;
                }
                continue;
            }
            self.mark_labeled_neighbors(width, height, x, y, &mut parent, &mut parent_label);
        }

        if touches_frame_border {
            self.clear_marked_boundary();
            return Ok(None);
        }
        let Some(parent) = parent else {
            self.clear_marked_boundary();
            return Ok(None);
        };

        let mut points = self.point_buffers.pop().unwrap_or_default();
        points.clear();
        self.dedup_marked_boundary_indices();
        for index in self.marked_boundary_indices.drain(..) {
            let index = index as usize;
            let x = index % width;
            let y = index / width;
            points.push(PointI {
                x: (x as i32).saturating_add(self.config.roi_offset.x),
                y: (y as i32).saturating_add(self.config.roi_offset.y),
            });
        }
        Ok(Some((parent, Contour { points })))
    }

    fn trace_background_component_scanline(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        start_x: usize,
        start_y: usize,
    ) -> Option<(usize, Contour)> {
        self.queue.clear();
        self.marked_boundary_indices.clear();
        self.queue.push((start_y * width + start_x) as u32);

        let background_visited_label = self.background_visited_label();
        let mut touches_frame_border = false;
        let mut parent = None;
        let mut parent_label = 0u32;

        while let Some(seed) = self.queue.pop() {
            let seed = seed as usize;
            if self.labels.get(seed) != 0 {
                continue;
            }
            let y = seed / width;
            let x = seed - y * width;
            if mask_rows[y][x] != 0 {
                continue;
            }

            let row = mask_rows[y];
            let row_base = y * width;
            let mut left = x;
            while left > 0 {
                let next = left - 1;
                if row[next] != 0 || self.labels.get(row_base + next) != 0 {
                    break;
                }
                left = next;
            }
            let mut right = x;
            while right + 1 < width {
                let next = right + 1;
                if row[next] != 0 || self.labels.get(row_base + next) != 0 {
                    break;
                }
                right = next;
            }

            self.labels.fill_range(
                row_base + left,
                row_base + right + 1,
                background_visited_label,
            );

            let was_border_background = touches_frame_border;
            touches_frame_border |= y == 0 || y + 1 == height || left == 0 || right + 1 == width;
            if touches_frame_border {
                if !was_border_background {
                    self.clear_marked_boundary();
                    parent = None;
                    parent_label = 0;
                }
            } else {
                self.mark_labeled_scanline_run_neighbors(
                    width,
                    height,
                    left,
                    right,
                    y,
                    &mut parent,
                    &mut parent_label,
                );
            }

            if y > 0 {
                self.enqueue_background_scanline_neighbor_runs(
                    mask_rows,
                    width,
                    y - 1,
                    left,
                    right,
                );
            }
            if y + 1 < height {
                self.enqueue_background_scanline_neighbor_runs(
                    mask_rows,
                    width,
                    y + 1,
                    left,
                    right,
                );
            }
        }

        if touches_frame_border {
            self.clear_marked_boundary();
            return None;
        }
        let parent = parent?;

        let mut points = self.point_buffers.pop().unwrap_or_default();
        points.clear();
        self.dedup_marked_boundary_indices();
        for index in self.marked_boundary_indices.drain(..) {
            let index = index as usize;
            let x = index % width;
            let y = index / width;
            points.push(PointI {
                x: (x as i32).saturating_add(self.config.roi_offset.x),
                y: (y as i32).saturating_add(self.config.roi_offset.y),
            });
        }
        Some((parent, Contour { points }))
    }

    fn enqueue_background_scanline_neighbor_runs(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        y: usize,
        left: usize,
        right: usize,
    ) {
        let row = mask_rows[y];
        let row_base = y * width;
        let mut x = left;
        while x <= right {
            let index = row_base + x;
            if row[x] != 0 || self.labels.get(index) != 0 {
                x += 1;
                continue;
            }
            self.queue.push(index as u32);
            x += 1;
            while x <= right && row[x] == 0 && self.labels.get(row_base + x) == 0 {
                x += 1;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn visit_background_neighbor(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        nx: usize,
        ny: usize,
        in_bounds: bool,
    ) {
        if !in_bounds {
            return;
        }
        let index = ny * width + nx;
        if self.labels.get(index) != 0 || mask_rows[ny][nx] != 0 {
            return;
        }
        self.labels.set(index, self.background_visited_label());
        self.queue.push(index as u32);
    }

    fn clear_marked_boundary(&mut self) {
        self.marked_boundary_indices.clear();
    }

    fn dedup_marked_boundary_indices(&mut self) {
        sort_dedup_boundary_indices(&mut self.marked_boundary_indices);
    }

    fn try_enqueue(&mut self, mask_rows: &[&[u8]], width: usize, x: usize, y: usize, label: u32) {
        let index = y * width + x;
        if self.labels.get(index) != 0 {
            return;
        }
        if mask_rows[y][x] == 0 {
            return;
        }
        self.labels.set(index, label);
        self.queue.push(index as u32);
    }

    fn enqueue_component_neighbors(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        x: usize,
        y: usize,
        label: u32,
    ) {
        if x > 0 {
            self.try_enqueue(mask_rows, width, x - 1, y, label);
        }
        if x + 1 < width {
            self.try_enqueue(mask_rows, width, x + 1, y, label);
        }
        if y > 0 {
            self.try_enqueue(mask_rows, width, x, y - 1, label);
        }
        if y + 1 < height {
            self.try_enqueue(mask_rows, width, x, y + 1, label);
        }
        if self.config.connectivity == ContourConnectivity::Eight {
            if x > 0 && y > 0 {
                self.try_enqueue(mask_rows, width, x - 1, y - 1, label);
            }
            if x + 1 < width && y > 0 {
                self.try_enqueue(mask_rows, width, x + 1, y - 1, label);
            }
            if x > 0 && y + 1 < height {
                self.try_enqueue(mask_rows, width, x - 1, y + 1, label);
            }
            if x + 1 < width && y + 1 < height {
                self.try_enqueue(mask_rows, width, x + 1, y + 1, label);
            }
        }
    }

    fn mark_labeled_neighbors(
        &mut self,
        width: usize,
        height: usize,
        x: usize,
        y: usize,
        parent: &mut Option<usize>,
        parent_label: &mut u32,
    ) {
        if x > 0 {
            self.mark_labeled_neighbor(width, x - 1, y, parent, parent_label);
        }
        if x + 1 < width {
            self.mark_labeled_neighbor(width, x + 1, y, parent, parent_label);
        }
        if y > 0 {
            self.mark_labeled_neighbor(width, x, y - 1, parent, parent_label);
        }
        if y + 1 < height {
            self.mark_labeled_neighbor(width, x, y + 1, parent, parent_label);
        }
        if self.config.connectivity == ContourConnectivity::Eight {
            if x > 0 && y > 0 {
                self.mark_labeled_neighbor(width, x - 1, y - 1, parent, parent_label);
            }
            if x + 1 < width && y > 0 {
                self.mark_labeled_neighbor(width, x + 1, y - 1, parent, parent_label);
            }
            if x > 0 && y + 1 < height {
                self.mark_labeled_neighbor(width, x - 1, y + 1, parent, parent_label);
            }
            if x + 1 < width && y + 1 < height {
                self.mark_labeled_neighbor(width, x + 1, y + 1, parent, parent_label);
            }
        }
    }

    fn mark_labeled_scanline_run_neighbors(
        &mut self,
        width: usize,
        height: usize,
        left: usize,
        right: usize,
        y: usize,
        parent: &mut Option<usize>,
        parent_label: &mut u32,
    ) {
        if left > 0 {
            self.mark_labeled_neighbor(width, left - 1, y, parent, parent_label);
        }
        if right + 1 < width {
            self.mark_labeled_neighbor(width, right + 1, y, parent, parent_label);
        }
        if y > 0 {
            for x in left..=right {
                self.mark_labeled_neighbor(width, x, y - 1, parent, parent_label);
            }
        }
        if y + 1 < height {
            for x in left..=right {
                self.mark_labeled_neighbor(width, x, y + 1, parent, parent_label);
            }
        }
    }

    fn mark_labeled_neighbor(
        &mut self,
        width: usize,
        x: usize,
        y: usize,
        parent: &mut Option<usize>,
        parent_label: &mut u32,
    ) {
        let index = y * width + x;
        let label = self.labels.get(index);
        if label == 0 || label == self.background_visited_label() {
            return;
        }
        self.marked_boundary_indices.push(index as u32);
        if parent.is_none() || label < *parent_label {
            *parent_label = label;
            *parent = self
                .label_to_contour
                .get(label as usize)
                .and_then(|contour| *contour);
        }
    }
}

impl Default for ContourFinderConfig {
    fn default() -> Self {
        Self {
            external_only: false,
            roi_offset: PointI { x: 0, y: 0 },
            connectivity: ContourConnectivity::Four,
            algorithm: ContourTraceAlgorithm::ConnectedComponentBoundary,
        }
    }
}

impl Default for ContourFinder {
    fn default() -> Self {
        Self::new(ContourFinderConfig::default())
    }
}

impl CvInstrumentedOp for ContourFinder {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::ContourFinder
    }

    fn supported_paths(&self) -> &'static [CvPathDeclaration] {
        Self::supported_paths()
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ContourFinderKernel {
    format: FourCc,
    path_kind: CvPathKind,
    input_reads_per_pixel: u8,
}

macro_rules! contour_finder_kernels {
    ($(($format:expr, $reads:expr)),+ $(,)?) => {
        const CONTOUR_FINDER_KERNELS: &[ContourFinderKernel] = &[
            $(
                ContourFinderKernel {
                    format: $format,
                    path_kind: CvPathKind::Native,
                    input_reads_per_pixel: $reads,
                },
            )+
        ];

        const CONTOUR_FINDER_PATHS: &[CvPathDeclaration] = &[
            $(
                contour_path($format, $reads),
            )+
        ];
    };
}

contour_finder_kernels! {
    (FourCc::R8, 1),
    (FourCc::GREY, 1),
}

fn contour_finder_kernel(format: FourCc) -> EidosResult<&'static ContourFinderKernel> {
    CONTOUR_FINDER_KERNELS
        .iter()
        .find(|kernel| kernel.format == format)
        .ok_or(EidosError::UnsupportedFormat { fourcc: format })
}

const fn contour_path(fourcc: FourCc, input_reads_per_pixel: u8) -> CvPathDeclaration {
    CvPathDeclaration::new(
        CvOperationId::ContourFinder,
        CvPathKind::Native,
        fourcc,
        fourcc,
        input_reads_per_pixel,
        0,
    )
    .with_scratch(true)
}

#[inline]
fn is_boundary_at(mask_rows: &[&[u8]], width: usize, height: usize, x: usize, y: usize) -> bool {
    if x > 0 && y > 0 && x + 1 < width && y + 1 < height {
        is_boundary_interior(mask_rows, x, y)
    } else {
        is_boundary(mask_rows, width, height, x, y)
    }
}

#[allow(clippy::too_many_arguments)]
fn push_scanline_run_boundary_points(
    points: &mut Vec<PointI>,
    roi_offset: PointI,
    mask_rows: &[&[u8]],
    width: usize,
    height: usize,
    left: usize,
    right: usize,
    y: usize,
) {
    if y == 0 || y + 1 == height {
        for x in left..=right {
            points.push(PointI {
                x: (x as i32).saturating_add(roi_offset.x),
                y: (y as i32).saturating_add(roi_offset.y),
            });
        }
        return;
    }

    if is_boundary(mask_rows, width, height, left, y) {
        points.push(PointI {
            x: (left as i32).saturating_add(roi_offset.x),
            y: (y as i32).saturating_add(roi_offset.y),
        });
    }
    if left == right {
        return;
    }

    let top = mask_rows[y - 1];
    let bottom = mask_rows[y + 1];
    for x in left + 1..right {
        if top[x] == 0 || bottom[x] == 0 {
            points.push(PointI {
                x: (x as i32).saturating_add(roi_offset.x),
                y: (y as i32).saturating_add(roi_offset.y),
            });
        }
    }

    if is_boundary(mask_rows, width, height, right, y) {
        points.push(PointI {
            x: (right as i32).saturating_add(roi_offset.x),
            y: (y as i32).saturating_add(roi_offset.y),
        });
    }
}

fn push_frame_boundary_points(
    points: &mut Vec<PointI>,
    roi_offset: PointI,
    width: usize,
    height: usize,
) {
    if width == 1 && height == 1 {
        points.push(PointI {
            x: roi_offset.x,
            y: roi_offset.y,
        });
        return;
    }
    if height == 1 {
        for x in 0..width {
            points.push(PointI {
                x: (x as i32).saturating_add(roi_offset.x),
                y: roi_offset.y,
            });
        }
        return;
    }
    if width == 1 {
        for y in 0..height {
            points.push(PointI {
                x: roi_offset.x,
                y: (y as i32).saturating_add(roi_offset.y),
            });
        }
        return;
    }

    for x in 0..width {
        points.push(PointI {
            x: (x as i32).saturating_add(roi_offset.x),
            y: roi_offset.y,
        });
    }
    for y in 1..height {
        points.push(PointI {
            x: (width as i32 - 1).saturating_add(roi_offset.x),
            y: (y as i32).saturating_add(roi_offset.y),
        });
    }
    for x in (0..width - 1).rev() {
        points.push(PointI {
            x: (x as i32).saturating_add(roi_offset.x),
            y: (height as i32 - 1).saturating_add(roi_offset.y),
        });
    }
    for y in (1..height - 1).rev() {
        points.push(PointI {
            x: roi_offset.x,
            y: (y as i32).saturating_add(roi_offset.y),
        });
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BorderPoint {
    x: isize,
    y: isize,
}

const MOORE_DIRECTIONS: [BorderPoint; 8] = [
    BorderPoint { x: -1, y: 0 },
    BorderPoint { x: -1, y: -1 },
    BorderPoint { x: 0, y: -1 },
    BorderPoint { x: 1, y: -1 },
    BorderPoint { x: 1, y: 0 },
    BorderPoint { x: 1, y: 1 },
    BorderPoint { x: 0, y: 1 },
    BorderPoint { x: -1, y: 1 },
];

const SUZUKI_DIRECTIONS: [BorderPoint; 8] = [
    BorderPoint { x: 1, y: 0 },
    BorderPoint { x: 1, y: 1 },
    BorderPoint { x: 0, y: 1 },
    BorderPoint { x: -1, y: 1 },
    BorderPoint { x: -1, y: 0 },
    BorderPoint { x: -1, y: -1 },
    BorderPoint { x: 0, y: -1 },
    BorderPoint { x: 1, y: -1 },
];

const SUZUKI_U8_RIGHT_FLAG: u8 = 0x80;
const SUZUKI_U8_LOW_MASK: u8 = 0x7f;
const SUZUKI_U8_MAX_LABEL: u8 = SUZUKI_U8_LOW_MASK;
const SUZUKI_ROW_EMPTY: u8 = 0;
const SUZUKI_ROW_MIXED: u8 = 1;
const SUZUKI_ROW_FULL: u8 = 2;

#[allow(clippy::too_many_arguments)]
fn trace_suzuki_abe_border_u8(
    labels: &mut [u8],
    point_buffers: &mut Vec<Vec<PointI>>,
    roi_offset: PointI,
    padded_width: usize,
    start_x: usize,
    start_y: usize,
    neighbor_x: usize,
    neighbor_y: usize,
    nbd: u8,
) -> Contour {
    let mut points = point_buffers.pop().unwrap_or_default();
    points.clear();

    let start_index = start_y * padded_width + start_x;
    let direction_offsets = suzuki_u8_direction_offsets(padded_width);
    let start_direction = suzuki_direction_index_unchecked(
        start_x as isize,
        start_y as isize,
        neighbor_x as isize,
        neighbor_y as isize,
    );
    let Some((first_index, first_direction)) = suzuki_nonzero_clockwise_u8_linear(
        labels,
        start_index,
        start_direction,
        &direction_offsets,
    ) else {
        labels[start_index] = nbd | SUZUKI_U8_RIGHT_FLAG;
        points.push(PointI {
            x: (start_x as i32 - 1).saturating_add(roi_offset.x),
            y: (start_y as i32 - 1).saturating_add(roi_offset.y),
        });
        return Contour { points };
    };

    let mut previous_direction = first_direction;
    let mut current_index = start_index;
    let mut current_x = start_x;
    let mut current_y = start_y;
    let max_steps = labels.len().saturating_mul(8).max(1);
    let mut steps = 0usize;

    loop {
        let Some((next_index, next_direction)) = suzuki_nonzero_counter_clockwise_u8_linear(
            labels,
            current_index,
            previous_direction,
            &direction_offsets,
        ) else {
            break;
        };

        points.push(PointI {
            x: (current_x as i32 - 1).saturating_add(roi_offset.x),
            y: (current_y as i32 - 1).saturating_add(roi_offset.y),
        });

        if suzuki_low_u8(labels[current_index + 1]) == 0 {
            labels[current_index] = nbd | SUZUKI_U8_RIGHT_FLAG;
        } else if labels[current_index] == 1 {
            labels[current_index] = nbd;
        }

        if next_index == start_index && current_index == first_index {
            break;
        }

        current_index = next_index;
        let direction = SUZUKI_DIRECTIONS[next_direction];
        current_x = (current_x as isize + direction.x) as usize;
        current_y = (current_y as isize + direction.y) as usize;
        previous_direction = (next_direction + 4) & 7;
        steps = steps.saturating_add(1);
        if steps > max_steps {
            break;
        }
    }

    Contour { points }
}

#[allow(clippy::too_many_arguments)]
fn trace_suzuki_abe_border(
    labels: &mut [i32],
    point_buffers: &mut Vec<Vec<PointI>>,
    roi_offset: PointI,
    width: usize,
    height: usize,
    start_x: isize,
    start_y: isize,
    neighbor_x: isize,
    neighbor_y: isize,
    nbd: i32,
) -> Contour {
    let mut points = point_buffers.pop().unwrap_or_default();
    points.clear();

    let Some(first) = suzuki_nonzero_clockwise(
        labels, width, height, start_x, start_y, neighbor_x, neighbor_y, 0,
    ) else {
        if let Some(index) = suzuki_index(width, height, start_x, start_y) {
            labels[index] = -nbd;
            points.push(PointI {
                x: (start_x as i32).saturating_add(roi_offset.x),
                y: (start_y as i32).saturating_add(roi_offset.y),
            });
        }
        return Contour { points };
    };

    let mut previous = first;
    let mut current = BorderPoint {
        x: start_x,
        y: start_y,
    };
    let max_steps = width.saturating_mul(height).saturating_mul(8).max(1);
    let mut steps = 0usize;

    loop {
        let Some(next) = suzuki_nonzero_counter_clockwise(
            labels, width, height, current.x, current.y, previous.x, previous.y, 1,
        ) else {
            break;
        };

        points.push(PointI {
            x: (current.x as i32).saturating_add(roi_offset.x),
            y: (current.y as i32).saturating_add(roi_offset.y),
        });

        if let Some(index) = suzuki_index(width, height, current.x, current.y) {
            if suzuki_label(labels, width, height, current.x + 1, current.y) == 0 {
                labels[index] = -nbd;
            } else if labels[index] == 1 {
                labels[index] = nbd;
            }
        }

        if next.x == start_x && next.y == start_y && current == first {
            break;
        }

        previous = current;
        current = next;
        steps = steps.saturating_add(1);
        if steps > max_steps {
            break;
        }
    }

    Contour { points }
}

#[allow(clippy::too_many_arguments)]
fn trace_suzuki_abe_border_i16(
    labels: &mut [i16],
    point_buffers: &mut Vec<Vec<PointI>>,
    roi_offset: PointI,
    width: usize,
    height: usize,
    start_x: isize,
    start_y: isize,
    neighbor_x: isize,
    neighbor_y: isize,
    nbd: i16,
) -> Contour {
    let mut points = point_buffers.pop().unwrap_or_default();
    points.clear();

    let Some(first) = suzuki_nonzero_clockwise_i16(
        labels, width, height, start_x, start_y, neighbor_x, neighbor_y, 0,
    ) else {
        if let Some(index) = suzuki_index(width, height, start_x, start_y) {
            labels[index] = -nbd;
            points.push(PointI {
                x: (start_x as i32).saturating_add(roi_offset.x),
                y: (start_y as i32).saturating_add(roi_offset.y),
            });
        }
        return Contour { points };
    };

    let mut previous = first;
    let mut current = BorderPoint {
        x: start_x,
        y: start_y,
    };
    let max_steps = width.saturating_mul(height).saturating_mul(8).max(1);
    let mut steps = 0usize;

    loop {
        let Some(next) = suzuki_nonzero_counter_clockwise_i16(
            labels, width, height, current.x, current.y, previous.x, previous.y, 1,
        ) else {
            break;
        };

        points.push(PointI {
            x: (current.x as i32).saturating_add(roi_offset.x),
            y: (current.y as i32).saturating_add(roi_offset.y),
        });

        if let Some(index) = suzuki_index(width, height, current.x, current.y) {
            if suzuki_label_i16(labels, width, height, current.x + 1, current.y) == 0 {
                labels[index] = -nbd;
            } else if labels[index] == 1 {
                labels[index] = nbd;
            }
        }

        if next.x == start_x && next.y == start_y && current == first {
            break;
        }

        previous = current;
        current = next;
        steps = steps.saturating_add(1);
        if steps > max_steps {
            break;
        }
    }

    Contour { points }
}

fn suzuki_parent_border_nbd(
    lnbd: i32,
    is_hole: bool,
    parent_by_nbd: &[i32],
    is_hole_by_nbd: &[bool],
) -> i32 {
    if lnbd <= 1 {
        return 1;
    }
    let lnbd_index = lnbd as usize;
    let lnbd_is_hole = is_hole_by_nbd.get(lnbd_index).copied().unwrap_or(false);
    if lnbd_is_hole == is_hole {
        parent_by_nbd.get(lnbd_index).copied().unwrap_or(1)
    } else {
        lnbd
    }
}

#[inline]
fn suzuki_u8_direction_offsets(padded_width: usize) -> [isize; 8] {
    let row = padded_width as isize;
    [1, row + 1, row, row - 1, -1, -row - 1, -row, 1 - row]
}

#[inline]
fn suzuki_nonzero_clockwise_u8_linear(
    labels: &[u8],
    center_index: usize,
    start: usize,
    direction_offsets: &[isize; 8],
) -> Option<(usize, usize)> {
    for step in 0..8 {
        let direction = (start + 16 - step) & 7;
        let candidate_index = center_index.wrapping_add_signed(direction_offsets[direction]);
        if suzuki_low_u8(labels[candidate_index]) != 0 {
            return Some((candidate_index, direction));
        }
    }
    None
}

fn suzuki_nonzero_clockwise(
    labels: &[i32],
    width: usize,
    height: usize,
    center_x: isize,
    center_y: isize,
    from_x: isize,
    from_y: isize,
    offset: usize,
) -> Option<BorderPoint> {
    let start = suzuki_direction_index(center_x, center_y, from_x, from_y)?;
    for step in 0..8 {
        let direction = SUZUKI_DIRECTIONS[(start + 16 - offset - step) & 7];
        let candidate = BorderPoint {
            x: center_x + direction.x,
            y: center_y + direction.y,
        };
        if suzuki_label(labels, width, height, candidate.x, candidate.y) != 0 {
            return Some(candidate);
        }
    }
    None
}

fn suzuki_nonzero_clockwise_i16(
    labels: &[i16],
    width: usize,
    height: usize,
    center_x: isize,
    center_y: isize,
    from_x: isize,
    from_y: isize,
    offset: usize,
) -> Option<BorderPoint> {
    let start = suzuki_direction_index(center_x, center_y, from_x, from_y)?;
    for step in 0..8 {
        let direction = SUZUKI_DIRECTIONS[(start + 16 - offset - step) & 7];
        let candidate = BorderPoint {
            x: center_x + direction.x,
            y: center_y + direction.y,
        };
        if suzuki_label_i16(labels, width, height, candidate.x, candidate.y) != 0 {
            return Some(candidate);
        }
    }
    None
}

#[inline]
fn suzuki_nonzero_counter_clockwise_u8_linear(
    labels: &[u8],
    center_index: usize,
    start: usize,
    direction_offsets: &[isize; 8],
) -> Option<(usize, usize)> {
    for step in 1..=8 {
        let direction = (start + step) & 7;
        let candidate_index = center_index.wrapping_add_signed(direction_offsets[direction]);
        if suzuki_low_u8(labels[candidate_index]) != 0 {
            return Some((candidate_index, direction));
        }
    }
    None
}

fn suzuki_nonzero_counter_clockwise(
    labels: &[i32],
    width: usize,
    height: usize,
    center_x: isize,
    center_y: isize,
    from_x: isize,
    from_y: isize,
    offset: usize,
) -> Option<BorderPoint> {
    let start = suzuki_direction_index(center_x, center_y, from_x, from_y)?;
    for step in 0..8 {
        let direction = SUZUKI_DIRECTIONS[(start + offset + step) & 7];
        let candidate = BorderPoint {
            x: center_x + direction.x,
            y: center_y + direction.y,
        };
        if suzuki_label(labels, width, height, candidate.x, candidate.y) != 0 {
            return Some(candidate);
        }
    }
    None
}

fn suzuki_nonzero_counter_clockwise_i16(
    labels: &[i16],
    width: usize,
    height: usize,
    center_x: isize,
    center_y: isize,
    from_x: isize,
    from_y: isize,
    offset: usize,
) -> Option<BorderPoint> {
    let start = suzuki_direction_index(center_x, center_y, from_x, from_y)?;
    for step in 0..8 {
        let direction = SUZUKI_DIRECTIONS[(start + offset + step) & 7];
        let candidate = BorderPoint {
            x: center_x + direction.x,
            y: center_y + direction.y,
        };
        if suzuki_label_i16(labels, width, height, candidate.x, candidate.y) != 0 {
            return Some(candidate);
        }
    }
    None
}

fn suzuki_direction_index(center_x: isize, center_y: isize, x: isize, y: isize) -> Option<usize> {
    let direction = BorderPoint {
        x: x - center_x,
        y: y - center_y,
    };
    SUZUKI_DIRECTIONS
        .iter()
        .position(|candidate| *candidate == direction)
}

#[inline]
fn suzuki_direction_index_unchecked(center_x: isize, center_y: isize, x: isize, y: isize) -> usize {
    match (x - center_x, y - center_y) {
        (1, 0) => 0,
        (1, 1) => 1,
        (0, 1) => 2,
        (-1, 1) => 3,
        (-1, 0) => 4,
        (-1, -1) => 5,
        (0, -1) => 6,
        (1, -1) => 7,
        _ => 0,
    }
}

#[inline]
fn suzuki_index(width: usize, height: usize, x: isize, y: isize) -> Option<usize> {
    (x >= 0 && y >= 0 && (x as usize) < width && (y as usize) < height)
        .then_some(y as usize * width + x as usize)
}

#[inline]
fn suzuki_label(labels: &[i32], width: usize, height: usize, x: isize, y: isize) -> i32 {
    suzuki_index(width, height, x, y).map_or(0, |index| labels[index])
}

#[inline]
fn suzuki_low_u8(value: u8) -> u8 {
    value & SUZUKI_U8_LOW_MASK
}

#[inline]
fn suzuki_label_i16(labels: &[i16], width: usize, height: usize, x: isize, y: isize) -> i16 {
    suzuki_index(width, height, x, y).map_or(0, |index| labels[index])
}

fn mask_likely_fits_suzuki_u8_budget(mask_rows: &[&[u8]], width: usize, height: usize) -> bool {
    let sample_rows = height.min(8);
    let mut transitions = 0usize;
    for row in mask_rows.iter().take(sample_rows) {
        let mut previous = false;
        for &value in &row[..width] {
            let current = value != 0;
            if current != previous {
                transitions += 1;
                if transitions >= SUZUKI_U8_MAX_LABEL as usize {
                    return false;
                }
                previous = current;
            }
        }
        if previous {
            transitions += 1;
            if transitions >= SUZUKI_U8_MAX_LABEL as usize {
                return false;
            }
        }
    }
    true
}

fn mask_all_nonzero(mask_rows: &[&[u8]], width: usize, height: usize) -> bool {
    mask_rows
        .iter()
        .take(height)
        .all(|row| !slice_has_zero_u8(&row[..width]))
}

#[inline]
fn row_all_zero(row: &[u8], width: usize) -> bool {
    !slice_has_nonzero_u8(&row[..width])
}

#[inline]
fn row_all_nonzero(row: &[u8], width: usize) -> bool {
    !slice_has_zero_u8(&row[..width])
}

#[inline]
fn slice_has_nonzero_u8(values: &[u8]) -> bool {
    let mut chunks = values.chunks_exact(size_of::<u64>());
    for chunk in &mut chunks {
        if u64::from_ne_bytes(chunk.try_into().unwrap()) != 0 {
            return true;
        }
    }
    chunks.remainder().iter().any(|&value| value != 0)
}

#[inline]
fn slice_has_zero_u8(values: &[u8]) -> bool {
    const LO_BITS: u64 = 0x0101_0101_0101_0101;
    const HI_BITS: u64 = 0x8080_8080_8080_8080;

    let mut chunks = values.chunks_exact(size_of::<u64>());
    for chunk in &mut chunks {
        let word = u64::from_ne_bytes(chunk.try_into().unwrap());
        if ((word.wrapping_sub(LO_BITS)) & !word & HI_BITS) != 0 {
            return true;
        }
    }
    chunks.remainder().iter().any(|&value| value == 0)
}

fn next_moore_border_point(
    mask_rows: &[&[u8]],
    width: usize,
    height: usize,
    current: BorderPoint,
    previous: BorderPoint,
) -> Option<(BorderPoint, BorderPoint)> {
    let previous_dir = moore_direction_index(BorderPoint {
        x: previous.x - current.x,
        y: previous.y - current.y,
    })
    .unwrap_or(0);
    let mut last_checked = previous;
    for step in 1..=8 {
        let direction = MOORE_DIRECTIONS[(previous_dir + step) & 7];
        let candidate = BorderPoint {
            x: current.x + direction.x,
            y: current.y + direction.y,
        };
        if is_foreground_point(mask_rows, width, height, candidate) {
            return Some((candidate, last_checked));
        }
        last_checked = candidate;
    }
    None
}

#[inline]
fn moore_direction_index(direction: BorderPoint) -> Option<usize> {
    MOORE_DIRECTIONS
        .iter()
        .position(|candidate| *candidate == direction)
}

#[inline]
fn is_foreground_point(
    mask_rows: &[&[u8]],
    width: usize,
    height: usize,
    point: BorderPoint,
) -> bool {
    point.x >= 0
        && point.y >= 0
        && (point.x as usize) < width
        && (point.y as usize) < height
        && mask_rows[point.y as usize][point.x as usize] != 0
}

#[inline]
fn is_boundary_interior(mask_rows: &[&[u8]], x: usize, y: usize) -> bool {
    let row = mask_rows[y];
    row[x] != 0
        && (row[x - 1] == 0
            || row[x + 1] == 0
            || mask_rows[y - 1][x] == 0
            || mask_rows[y + 1][x] == 0)
}

#[inline]
fn is_boundary(mask_rows: &[&[u8]], width: usize, height: usize, x: usize, y: usize) -> bool {
    mask_rows[y][x] != 0
        && (x == 0
            || y == 0
            || x + 1 == width
            || y + 1 == height
            || mask_rows[y][x - 1] == 0
            || mask_rows[y][x + 1] == 0
            || mask_rows[y - 1][x] == 0
            || mask_rows[y + 1][x] == 0)
}

#[allow(clippy::too_many_arguments)]
fn trace_component_boundary_scanline_u8(
    labels: &mut [u8],
    queue: &mut Vec<u32>,
    point_buffers: &mut Vec<Vec<PointI>>,
    roi_offset: PointI,
    mask_rows: &[&[u8]],
    width: usize,
    height: usize,
    start_x: usize,
    start_y: usize,
    label: u8,
) -> Contour {
    queue.clear();
    queue.push((start_y * width + start_x) as u32);

    let mut points = point_buffers.pop().unwrap_or_default();
    points.clear();

    while let Some(seed) = queue.pop() {
        let seed = seed as usize;
        if labels[seed] != 0 {
            continue;
        }
        let y = seed / width;
        let x = seed - y * width;
        if mask_rows[y][x] == 0 {
            continue;
        }

        let row = mask_rows[y];
        let row_base = y * width;
        let mut left = x;
        while left > 0 {
            let next = left - 1;
            if row[next] == 0 || labels[row_base + next] != 0 {
                break;
            }
            left = next;
        }
        let mut right = x;
        while right + 1 < width {
            let next = right + 1;
            if row[next] == 0 || labels[row_base + next] != 0 {
                break;
            }
            right = next;
        }

        labels[row_base + left..row_base + right + 1].fill(label);

        push_scanline_run_boundary_points(
            &mut points,
            roi_offset,
            mask_rows,
            width,
            height,
            left,
            right,
            y,
        );

        if y > 0 {
            enqueue_scanline_neighbor_runs_u8(labels, queue, mask_rows, width, y - 1, left, right);
        }
        if y + 1 < height {
            enqueue_scanline_neighbor_runs_u8(labels, queue, mask_rows, width, y + 1, left, right);
        }
    }

    Contour { points }
}

fn enqueue_scanline_neighbor_runs_u8(
    labels: &[u8],
    queue: &mut Vec<u32>,
    mask_rows: &[&[u8]],
    width: usize,
    y: usize,
    left: usize,
    right: usize,
) {
    let row = mask_rows[y];
    let row_base = y * width;
    let label_row = &labels[row_base..row_base + width];
    let mut x = left;
    while x <= right {
        let index = row_base + x;
        if row[x] == 0 || label_row[x] != 0 {
            x += 1;
            continue;
        }
        queue.push(index as u32);
        x += 1;
        while x <= right && row[x] != 0 && label_row[x] == 0 {
            x += 1;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn trace_hole_contours_u8(
    labels: &mut [u8],
    queue: &mut Vec<u32>,
    marked_boundary_indices: &mut Vec<u32>,
    label_to_contour: &[Option<usize>],
    point_buffers: &mut Vec<Vec<PointI>>,
    contours: &mut Contours,
    hierarchy: &mut Vec<ContourHierarchyEntry>,
    roi_offset: PointI,
    mask_rows: &[&[u8]],
    width: usize,
    height: usize,
) {
    for y in 0..height {
        let row = mask_rows[y];
        let row_base = y * width;
        let mut x = 0usize;
        while x < width {
            let index = row_base + x;
            if labels[index] == BACKGROUND_VISITED_LABEL_U8 as u8 || row[x] != 0 {
                while x < width
                    && (row[x] != 0 || labels[row_base + x] == BACKGROUND_VISITED_LABEL_U8 as u8)
                {
                    x += 1;
                }
                continue;
            }
            if let Some((parent, contour)) = trace_background_component_scanline_u8(
                labels,
                queue,
                marked_boundary_indices,
                label_to_contour,
                point_buffers,
                roi_offset,
                mask_rows,
                width,
                height,
                x,
                y,
            ) {
                let contour_index = contours.items.len();
                contours.items.push(contour);
                let next_sibling = hierarchy[parent].first_child;
                hierarchy.push(ContourHierarchyEntry {
                    parent: Some(parent),
                    first_child: None,
                    next_sibling,
                    is_hole: true,
                });
                hierarchy[parent].first_child = Some(contour_index);
            }
            x += 1;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn trace_background_component_scanline_u8(
    labels: &mut [u8],
    queue: &mut Vec<u32>,
    marked_boundary_indices: &mut Vec<u32>,
    label_to_contour: &[Option<usize>],
    point_buffers: &mut Vec<Vec<PointI>>,
    roi_offset: PointI,
    mask_rows: &[&[u8]],
    width: usize,
    height: usize,
    start_x: usize,
    start_y: usize,
) -> Option<(usize, Contour)> {
    queue.clear();
    marked_boundary_indices.clear();

    if let Some(hole) = trace_isolated_background_pixel_hole_u8(
        labels,
        label_to_contour,
        point_buffers,
        roi_offset,
        mask_rows,
        width,
        height,
        start_x,
        start_y,
    ) {
        return Some(hole);
    }

    queue.push((start_y * width + start_x) as u32);

    let mut touches_frame_border = false;
    let mut parent = None;
    let mut parent_label = 0u8;

    while let Some(seed) = queue.pop() {
        let seed = seed as usize;
        if labels[seed] != 0 {
            continue;
        }
        let y = seed / width;
        let x = seed - y * width;
        if mask_rows[y][x] != 0 {
            continue;
        }

        let row = mask_rows[y];
        let row_base = y * width;
        let mut left = x;
        while left > 0 {
            let next = left - 1;
            if row[next] != 0 || labels[row_base + next] != 0 {
                break;
            }
            left = next;
        }
        let mut right = x;
        while right + 1 < width {
            let next = right + 1;
            if row[next] != 0 || labels[row_base + next] != 0 {
                break;
            }
            right = next;
        }

        labels[row_base + left..row_base + right + 1].fill(BACKGROUND_VISITED_LABEL_U8 as u8);

        let was_border_background = touches_frame_border;
        touches_frame_border |= y == 0 || y + 1 == height || left == 0 || right + 1 == width;
        if touches_frame_border {
            if !was_border_background {
                marked_boundary_indices.clear();
                parent = None;
                parent_label = 0;
            }
        } else {
            mark_labeled_scanline_run_neighbors_u8(
                labels,
                label_to_contour,
                marked_boundary_indices,
                width,
                height,
                left,
                right,
                y,
                &mut parent,
                &mut parent_label,
            );
        }

        if y > 0 {
            enqueue_background_scanline_neighbor_runs_u8(
                labels,
                queue,
                mask_rows,
                width,
                y - 1,
                left,
                right,
            );
        }
        if y + 1 < height {
            enqueue_background_scanline_neighbor_runs_u8(
                labels,
                queue,
                mask_rows,
                width,
                y + 1,
                left,
                right,
            );
        }
    }

    if touches_frame_border {
        marked_boundary_indices.clear();
        return None;
    }
    let parent = parent?;

    let mut points = point_buffers.pop().unwrap_or_default();
    points.clear();
    sort_dedup_boundary_indices(marked_boundary_indices);
    for index in marked_boundary_indices.drain(..) {
        let index = index as usize;
        let x = index % width;
        let y = index / width;
        points.push(PointI {
            x: (x as i32).saturating_add(roi_offset.x),
            y: (y as i32).saturating_add(roi_offset.y),
        });
    }
    Some((parent, Contour { points }))
}

#[allow(clippy::too_many_arguments)]
fn trace_isolated_background_pixel_hole_u8(
    labels: &mut [u8],
    label_to_contour: &[Option<usize>],
    point_buffers: &mut Vec<Vec<PointI>>,
    roi_offset: PointI,
    mask_rows: &[&[u8]],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
) -> Option<(usize, Contour)> {
    if x == 0 || y == 0 || x + 1 == width || y + 1 == height {
        return None;
    }

    let row = mask_rows[y];
    if row[x - 1] == 0 || row[x + 1] == 0 || mask_rows[y - 1][x] == 0 || mask_rows[y + 1][x] == 0 {
        return None;
    }

    let index = y * width + x;
    let left_index = index - 1;
    let right_index = index + 1;
    let top_index = index - width;
    let bottom_index = index + width;
    let left_label = labels[left_index];
    let right_label = labels[right_index];
    let top_label = labels[top_index];
    let bottom_label = labels[bottom_index];
    let background_label = BACKGROUND_VISITED_LABEL_U8 as u8;
    if left_label == 0
        || right_label == 0
        || top_label == 0
        || bottom_label == 0
        || left_label == background_label
        || right_label == background_label
        || top_label == background_label
        || bottom_label == background_label
    {
        return None;
    }

    let parent_label = left_label.min(right_label).min(top_label).min(bottom_label);
    let parent = label_to_contour
        .get(parent_label as usize)
        .and_then(|contour| *contour)?;

    labels[index] = background_label;
    let mut points = point_buffers.pop().unwrap_or_default();
    points.clear();
    points.push(PointI {
        x: (x as i32).saturating_add(roi_offset.x),
        y: ((y - 1) as i32).saturating_add(roi_offset.y),
    });
    points.push(PointI {
        x: ((x - 1) as i32).saturating_add(roi_offset.x),
        y: (y as i32).saturating_add(roi_offset.y),
    });
    points.push(PointI {
        x: ((x + 1) as i32).saturating_add(roi_offset.x),
        y: (y as i32).saturating_add(roi_offset.y),
    });
    points.push(PointI {
        x: (x as i32).saturating_add(roi_offset.x),
        y: ((y + 1) as i32).saturating_add(roi_offset.y),
    });
    Some((parent, Contour { points }))
}

fn enqueue_background_scanline_neighbor_runs_u8(
    labels: &[u8],
    queue: &mut Vec<u32>,
    mask_rows: &[&[u8]],
    width: usize,
    y: usize,
    left: usize,
    right: usize,
) {
    let row = mask_rows[y];
    let row_base = y * width;
    let label_row = &labels[row_base..row_base + width];
    let mut x = left;
    while x <= right {
        let index = row_base + x;
        if row[x] != 0 || label_row[x] != 0 {
            x += 1;
            continue;
        }
        queue.push(index as u32);
        x += 1;
        while x <= right && row[x] == 0 && label_row[x] == 0 {
            x += 1;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn mark_labeled_scanline_run_neighbors_u8(
    labels: &[u8],
    label_to_contour: &[Option<usize>],
    marked_boundary_indices: &mut Vec<u32>,
    width: usize,
    height: usize,
    left: usize,
    right: usize,
    y: usize,
    parent: &mut Option<usize>,
    parent_label: &mut u8,
) {
    if left > 0 {
        let index = y * width + left - 1;
        mark_labeled_neighbor_index_u8(
            labels,
            label_to_contour,
            marked_boundary_indices,
            index,
            parent,
            parent_label,
        );
    }
    if right + 1 < width {
        let index = y * width + right + 1;
        mark_labeled_neighbor_index_u8(
            labels,
            label_to_contour,
            marked_boundary_indices,
            index,
            parent,
            parent_label,
        );
    }
    if y > 0 {
        mark_labeled_neighbor_row_u8(
            labels,
            label_to_contour,
            marked_boundary_indices,
            (y - 1) * width,
            left,
            right,
            parent,
            parent_label,
        );
    }
    if y + 1 < height {
        mark_labeled_neighbor_row_u8(
            labels,
            label_to_contour,
            marked_boundary_indices,
            (y + 1) * width,
            left,
            right,
            parent,
            parent_label,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn mark_labeled_neighbor_row_u8(
    labels: &[u8],
    label_to_contour: &[Option<usize>],
    marked_boundary_indices: &mut Vec<u32>,
    row_base: usize,
    left: usize,
    right: usize,
    parent: &mut Option<usize>,
    parent_label: &mut u8,
) {
    let label_row = &labels[row_base..row_base + right + 1];
    for x in left..=right {
        let label = label_row[x];
        if label == 0 || label == BACKGROUND_VISITED_LABEL_U8 as u8 {
            continue;
        }
        let index = row_base + x;
        marked_boundary_indices.push(index as u32);
        if parent.is_none() || label < *parent_label {
            *parent_label = label;
            *parent = label_to_contour
                .get(label as usize)
                .and_then(|contour| *contour);
        }
    }
}

fn mark_labeled_neighbor_index_u8(
    labels: &[u8],
    label_to_contour: &[Option<usize>],
    marked_boundary_indices: &mut Vec<u32>,
    index: usize,
    parent: &mut Option<usize>,
    parent_label: &mut u8,
) {
    let label = labels[index];
    if label == 0 || label == BACKGROUND_VISITED_LABEL_U8 as u8 {
        return;
    }
    marked_boundary_indices.push(index as u32);
    if parent.is_none() || label < *parent_label {
        *parent_label = label;
        *parent = label_to_contour
            .get(label as usize)
            .and_then(|contour| *contour);
    }
}

fn sort_dedup_boundary_indices(indices: &mut Vec<u32>) {
    let len = indices.len();
    if len <= 1 {
        return;
    }
    if len > 32 {
        indices.sort_unstable();
        indices.dedup();
        return;
    }

    for i in 1..len {
        let value = indices[i];
        let mut j = i;
        while j > 0 && indices[j - 1] > value {
            indices[j] = indices[j - 1];
            j -= 1;
        }
        indices[j] = value;
    }

    let mut write = 1usize;
    for read in 1..len {
        if indices[read] != indices[write - 1] {
            indices[write] = indices[read];
            write += 1;
        }
    }
    indices.truncate(write);
}
