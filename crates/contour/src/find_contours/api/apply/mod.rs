use super::*;

impl ContourFinder {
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
                .record_scratch_high_water(self.suzuki_abe_external_scratch_bytes());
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
}
