use crate::geometry::{
    compare_detection_select, detection_area, detection_center, offset_quad_in_place, quad_area,
    quad_center, quad_min_avg_corner_dist2, scale_quad_in_place, suppress_nested_detections,
};
use crate::{
    ArucoDetection2d, ArucoDetections, ArucoQuads, DetectionAreaFilterConfig,
    DetectionIdFilterConfig, DetectionSelectMode, SpatialMergeConfig, SpatialMergeScratch,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_geometry::PointI;

fn prepare_spatial_scratch(scratch: &mut SpatialMergeScratch, total: usize) {
    scratch.centers.clear();
    if scratch.centers.capacity() < total {
        scratch.centers.reserve(total);
    }
    scratch.areas.clear();
    if scratch.areas.capacity() < total {
        scratch.areas.reserve(total);
    }
    for indices in scratch.grid.values_mut() {
        indices.clear();
    }
}

impl ArucoQuads {
    pub fn scale(&mut self, factor: f32, invert: bool) {
        let factor = factor.max(1.0);
        let scale = if invert { 1.0 / factor } else { factor };
        if (scale - 1.0).abs() <= f32::EPSILON {
            return;
        }
        for quad in &mut self.items {
            scale_quad_in_place(quad, scale);
        }
    }

    pub fn offset(&mut self, offset: PointI) {
        if offset.x == 0 && offset.y == 0 {
            return;
        }
        for quad in &mut self.items {
            offset_quad_in_place(quad, offset);
        }
    }

    pub fn merge_spatial(sources: &[&ArucoQuads], config: SpatialMergeConfig) -> Self {
        let mut merged = Self::default();
        Self::merge_spatial_into(sources, config, &mut merged);
        merged
    }

    pub fn merge_spatial_into(
        sources: &[&ArucoQuads],
        config: SpatialMergeConfig,
        merged: &mut ArucoQuads,
    ) {
        let mut scratch = SpatialMergeScratch::default();
        Self::merge_spatial_with_scratch(sources, config, merged, &mut scratch);
    }

    pub fn merge_spatial_with_scratch(
        sources: &[&ArucoQuads],
        config: SpatialMergeConfig,
        merged: &mut ArucoQuads,
        scratch: &mut SpatialMergeScratch,
    ) {
        let total: usize = sources.iter().map(|source| source.items.len()).sum();
        merged.items.clear();
        if merged.items.capacity() < total {
            merged.items.reserve(total);
        }
        let dist = config.center_dist_px.max(0.0);
        if dist <= 0.0 {
            for source in sources {
                merged.items.extend(source.items.iter().cloned());
            }
            return;
        }

        let dist2 = dist * dist;
        let cell_size = dist.max(1.0);
        let max_corner_dist2 = config.max_corner_dist_px.max(0.0).powi(2);
        let min_area_ratio = config.min_area_ratio.clamp(0.0, 1.0);
        prepare_spatial_scratch(scratch, total);

        for quad in sources
            .iter()
            .flat_map(|source| source.items.iter().cloned())
        {
            let (cx, cy) = quad_center(&quad);
            let area = quad_area(&quad);
            let gx = (cx / cell_size).floor() as i32;
            let gy = (cy / cell_size).floor() as i32;
            let mut duplicate = None;

            'cells: for yy in gy - 1..=gy + 1 {
                for xx in gx - 1..=gx + 1 {
                    let Some(indices) = scratch.grid.get(&(xx, yy)) else {
                        continue;
                    };
                    for &idx in indices {
                        let (px, py) = scratch.centers[idx];
                        if (cx - px).powi(2) + (cy - py).powi(2) > dist2 {
                            continue;
                        }
                        if min_area_ratio > 0.0 {
                            let larger = area.max(scratch.areas[idx]);
                            if larger > 0.0
                                && area.min(scratch.areas[idx]) / larger < min_area_ratio
                            {
                                continue;
                            }
                        }
                        if max_corner_dist2 > 0.0
                            && quad_min_avg_corner_dist2(&quad, &merged.items[idx])
                                > max_corner_dist2
                        {
                            continue;
                        }
                        duplicate = Some(idx);
                        break 'cells;
                    }
                }
            }

            if let Some(idx) = duplicate {
                if area > scratch.areas[idx] {
                    merged.items[idx] = quad;
                    scratch.centers[idx] = (cx, cy);
                    scratch.areas[idx] = area;
                }
                continue;
            }

            let idx = merged.items.len();
            merged.items.push(quad);
            scratch.centers.push((cx, cy));
            scratch.areas.push(area);
            scratch.grid.entry((gx, gy)).or_default().push(idx);
        }
    }
}

impl ArucoDetections {
    pub fn scale(&mut self, factor: f32, invert: bool) {
        let factor = factor.max(1.0);
        let scale = if invert { 1.0 / factor } else { factor };
        if (scale - 1.0).abs() <= f32::EPSILON {
            return;
        }
        for detection in &mut self.items {
            scale_quad_in_place(&mut detection.quad, scale);
        }
    }

    pub fn offset(&mut self, offset: PointI) {
        if offset.x == 0 && offset.y == 0 {
            return;
        }
        for detection in &mut self.items {
            offset_quad_in_place(&mut detection.quad, offset);
        }
    }

    pub fn merge_by_id(sources: &[&ArucoDetections]) -> Self {
        let mut merged = Self::default();
        Self::merge_by_id_into(sources, &mut merged);
        merged
    }

    pub fn merge_by_id_into(sources: &[&ArucoDetections], merged_output: &mut ArucoDetections) {
        let total: usize = sources.iter().map(|source| source.items.len()).sum();
        merged_output.items.clear();
        if merged_output.items.capacity() < total {
            merged_output.items.reserve(total);
        }
        for source in sources {
            merged_output.items.extend(source.items.iter().copied());
        }
        if merged_output.items.len() <= 1 {
            return;
        }

        merged_output.items.sort_by_key(|detection| detection.id);
        let mut write_index = 0usize;
        let mut read_index = 0usize;
        while read_index < merged_output.items.len() {
            let id = merged_output.items[read_index].id;
            let mut best_index = read_index;
            let mut best_area = detection_area(&merged_output.items[read_index]);
            read_index += 1;
            while read_index < merged_output.items.len() && merged_output.items[read_index].id == id
            {
                let area = detection_area(&merged_output.items[read_index]);
                if area > best_area {
                    best_index = read_index;
                    best_area = area;
                }
                read_index += 1;
            }
            if write_index != best_index {
                merged_output.items[write_index] = merged_output.items[best_index];
            }
            write_index += 1;
        }
        merged_output.items.truncate(write_index);
    }

    pub fn merge_spatial(sources: &[&ArucoDetections], config: SpatialMergeConfig) -> Self {
        let mut merged = Self::default();
        Self::merge_spatial_into(sources, config, &mut merged);
        merged
    }

    pub fn merge_spatial_into(
        sources: &[&ArucoDetections],
        config: SpatialMergeConfig,
        merged: &mut ArucoDetections,
    ) {
        let mut scratch = SpatialMergeScratch::default();
        Self::merge_spatial_with_scratch(sources, config, merged, &mut scratch);
    }

    pub fn merge_spatial_with_scratch(
        sources: &[&ArucoDetections],
        config: SpatialMergeConfig,
        merged: &mut ArucoDetections,
        scratch: &mut SpatialMergeScratch,
    ) {
        let total: usize = sources.iter().map(|source| source.items.len()).sum();
        merged.items.clear();
        if merged.items.capacity() < total {
            merged.items.reserve(total);
        }
        for source in sources {
            merged.items.extend(source.items.iter().cloned());
        }
        merged.dedup_spatial_with_scratch(config, scratch);
    }

    pub fn dedup_by_id_center(&mut self, center_dist_px: f32) {
        let dist2 = center_dist_px.max(0.0).powi(2);
        if self.items.len() <= 1 || dist2 <= 0.0 {
            return;
        }
        self.items
            .sort_by(|a, b| detection_area(b).total_cmp(&detection_area(a)));
        let mut kept_len = 0;
        for read_index in 0..self.items.len() {
            let (cx, cy) = detection_center(&self.items[read_index]);
            let id = self.items[read_index].id;
            let mut duplicate = false;
            for existing in &self.items[..kept_len] {
                if existing.id != id {
                    continue;
                }
                let (ex, ey) = detection_center(existing);
                if (cx - ex).powi(2) + (cy - ey).powi(2) <= dist2 {
                    duplicate = true;
                    break;
                }
            }
            if duplicate {
                continue;
            }
            if kept_len != read_index {
                self.items.swap(kept_len, read_index);
            }
            kept_len += 1;
        }
        self.items.truncate(kept_len);
        self.items.sort_by_key(|detection| detection.id);
    }

    pub fn dedup_spatial(&mut self, config: SpatialMergeConfig) {
        if self.items.len() <= 1 {
            return;
        }
        let mut scratch = SpatialMergeScratch::default();
        self.dedup_spatial_with_scratch(config, &mut scratch);
    }

    pub fn dedup_spatial_with_scratch(
        &mut self,
        config: SpatialMergeConfig,
        scratch: &mut SpatialMergeScratch,
    ) {
        if self.items.len() <= 1 {
            return;
        }
        let dist = config.center_dist_px.max(0.0);
        if dist <= 0.0 {
            return;
        }
        if self.items.len() <= 8 {
            dedup_spatial_small(&mut self.items, config, dist);
            return;
        }
        let dist2 = dist * dist;
        let cell_size = dist.max(1.0);
        let max_corner_dist2 = config.max_corner_dist_px.max(0.0).powi(2);
        let min_area_ratio = config.min_area_ratio.clamp(0.0, 1.0);
        self.items
            .sort_by(|a, b| detection_area(b).total_cmp(&detection_area(a)));
        prepare_spatial_scratch(scratch, self.items.len());
        let mut kept_len = 0;
        for read_index in 0..self.items.len() {
            let (cx, cy) = detection_center(&self.items[read_index]);
            let area = detection_area(&self.items[read_index]);
            let gx = (cx / cell_size).floor() as i32;
            let gy = (cy / cell_size).floor() as i32;
            let mut duplicate = false;

            'cells: for yy in gy - 1..=gy + 1 {
                for xx in gx - 1..=gx + 1 {
                    let Some(indices) = scratch.grid.get(&(xx, yy)) else {
                        continue;
                    };
                    for &idx in indices {
                        let (ex, ey) = scratch.centers[idx];
                        if (cx - ex).powi(2) + (cy - ey).powi(2) > dist2 {
                            continue;
                        }
                        let existing_area = scratch.areas[idx];
                        let larger = area.max(existing_area);
                        if min_area_ratio > 0.0
                            && larger > 0.0
                            && area.min(existing_area) / larger < min_area_ratio
                        {
                            continue;
                        }
                        if max_corner_dist2 > 0.0
                            && quad_min_avg_corner_dist2(
                                &self.items[read_index].quad,
                                &self.items[idx].quad,
                            ) > max_corner_dist2
                        {
                            continue;
                        }
                        duplicate = true;
                        break 'cells;
                    }
                }
            }
            if duplicate {
                continue;
            }
            if kept_len != read_index {
                self.items.swap(kept_len, read_index);
            }
            scratch.centers.push((cx, cy));
            scratch.areas.push(area);
            scratch.grid.entry((gx, gy)).or_default().push(kept_len);
            kept_len += 1;
        }
        self.items.truncate(kept_len);
        self.items.sort_by_key(|detection| detection.id);
    }

    pub fn filter_area(&mut self, config: DetectionAreaFilterConfig) {
        self.items.retain(|detection| {
            let area = detection_area(detection);
            area >= config.min_area.max(0.0) && config.max_area.is_none_or(|max| area <= max)
        });
        if config.suppress_nested {
            suppress_nested_detections(&mut self.items, config.nested_area_ratio_max);
        }
    }

    pub fn filter_ids(&mut self, config: DetectionIdFilterConfig) {
        self.items.retain(|detection| {
            config.min_id.is_none_or(|min| detection.id >= min)
                && config.max_id.is_none_or(|max| detection.id <= max)
        });
    }

    pub fn sort_by_id(&mut self) {
        self.items.sort_by_key(|detection| detection.id);
    }

    pub fn select_one(&self, mode: DetectionSelectMode) -> Option<ArucoDetection2d> {
        self.items
            .iter()
            .max_by(|a, b| compare_detection_select(a, b, mode))
            .cloned()
    }
}

fn dedup_spatial_small(items: &mut Vec<ArucoDetection2d>, config: SpatialMergeConfig, dist: f32) {
    let dist2 = dist * dist;
    let max_corner_dist2 = config.max_corner_dist_px.max(0.0).powi(2);
    let min_area_ratio = config.min_area_ratio.clamp(0.0, 1.0);
    items.sort_by(|a, b| detection_area(b).total_cmp(&detection_area(a)));

    let mut kept_len = 0usize;
    'read: for read_index in 0..items.len() {
        let (cx, cy) = detection_center(&items[read_index]);
        let area = detection_area(&items[read_index]);
        for existing_index in 0..kept_len {
            let existing = items[existing_index];
            let (ex, ey) = detection_center(&existing);
            let dx = cx - ex;
            let dy = cy - ey;
            if dx * dx + dy * dy > dist2 {
                continue;
            }
            let existing_area = detection_area(&existing);
            let larger = area.max(existing_area);
            if min_area_ratio > 0.0
                && larger > 0.0
                && area.min(existing_area) / larger < min_area_ratio
            {
                continue;
            }
            if max_corner_dist2 > 0.0
                && quad_min_avg_corner_dist2(&items[read_index].quad, &existing.quad)
                    > max_corner_dist2
            {
                continue;
            }
            continue 'read;
        }
        if kept_len != read_index {
            items.swap(kept_len, read_index);
        }
        kept_len += 1;
    }
    items.truncate(kept_len);
    items.sort_by_key(|detection| detection.id);
}
