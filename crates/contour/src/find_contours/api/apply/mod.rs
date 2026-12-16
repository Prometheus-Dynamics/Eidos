use super::*;
use eidos_core::FrameLeaseCompat as _;

impl ContourFinder {
    pub fn apply(&mut self, args: ContourFinderArgs<'_>) -> EidosResult<&Contours> {
        self.apply_mask(args)?;
        Ok(&self.contours)
    }

    pub fn apply_with_metrics(
        &mut self,
        args: ContourFinderArgs<'_>,
    ) -> EidosResult<ContourFinderMetricsOutput<'_>> {
        self.apply_mask(args)?;
        Ok(ContourFinderMetricsOutput {
            contours: &self.contours,
            measurements: &self.contour_measurements,
            metrics: self.metrics.metrics().clone(),
        })
    }

    /// Traces `args.mask` into the finder's contours and measurements,
    /// leaving the metrics in place instead of cloning them out.
    pub(crate) fn apply_mask(&mut self, args: ContourFinderArgs<'_>) -> EidosResult<()> {
        let descriptor = args.mask.as_frame().descriptor();
        let dimensions = CvDimensions::from(&descriptor);
        let timer = self
            .metrics
            .begin(descriptor.fourcc, descriptor.fourcc, dimensions, None);
        let kernel = contour_finder_kernel(descriptor.fourcc)?;
        validate_mask_dst(args.mask)?;
        let rows = args.mask.as_frame().visible_rows(0)?;
        let width = rows.row_bytes();
        let height = rows.len();
        self.apply_mask_rows(timer, kernel.path_kind, &rows, width, height)
    }

    pub fn apply_roi(&mut self, args: ContourFinderRoiArgs<'_>) -> EidosResult<&Contours> {
        self.apply_roi_inner(args)?;
        Ok(&self.contours)
    }

    pub fn apply_roi_with_measurements(
        &mut self,
        args: ContourFinderRoiArgs<'_>,
    ) -> EidosResult<(&Contours, &ContourMeasurements)> {
        self.apply_roi_inner(args)?;
        Ok((&self.contours, &self.contour_measurements))
    }

    pub fn apply_roi_with_metrics(
        &mut self,
        args: ContourFinderRoiArgs<'_>,
    ) -> EidosResult<ContourFinderMetricsOutput<'_>> {
        self.apply_roi_inner(args)?;
        Ok(ContourFinderMetricsOutput {
            contours: &self.contours,
            measurements: &self.contour_measurements,
            metrics: self.metrics.metrics().clone(),
        })
    }

    pub fn apply_contiguous_rows_with_offset(
        &mut self,
        rows_data: &[u8],
        stride: usize,
        width: usize,
        height: usize,
        roi_offset: PointI,
    ) -> EidosResult<(&Contours, &ContourMeasurements)> {
        if width == 0 || height == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "contour row view must be non-empty",
            });
        }
        if stride < width {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "contour row stride is smaller than row width",
            });
        }
        let last_row = height - 1;
        let required = last_row
            .checked_mul(stride)
            .and_then(|offset| offset.checked_add(width))
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "contour row view size overflowed",
            })?;
        if rows_data.len() < required {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "contour row view data is smaller than dimensions",
            });
        }

        let dimensions = CvDimensions {
            width: width as u32,
            height: height as u32,
        };
        let timer = self.metrics.begin(FourCc::R8, FourCc::R8, dimensions, None);
        let kernel = contour_finder_kernel(FourCc::R8)?;
        let mut mask_rows = self.row_slices.take();
        for y in 0..height {
            let row_start = y * stride;
            mask_rows.push(&rows_data[row_start..row_start + width]);
        }
        let previous_offset = self.config.roi_offset;
        self.config.roi_offset = PointI {
            x: previous_offset.x.saturating_add(roi_offset.x),
            y: previous_offset.y.saturating_add(roi_offset.y),
        };
        let result = self.apply_rows(timer, kernel.path_kind, &mask_rows, width, height);
        self.row_slices.restore(mask_rows);
        self.config.roi_offset = previous_offset;
        result?;
        Ok((&self.contours, &self.contour_measurements))
    }

    pub fn apply_contiguous_rows_with_offset_metrics_output(
        &mut self,
        rows_data: &[u8],
        stride: usize,
        width: usize,
        height: usize,
        roi_offset: PointI,
    ) -> EidosResult<ContourFinderMetricsOutput<'_>> {
        self.apply_contiguous_rows_with_offset(rows_data, stride, width, height, roi_offset)?;
        Ok(ContourFinderMetricsOutput {
            contours: &self.contours,
            measurements: &self.contour_measurements,
            metrics: self.metrics.metrics().clone(),
        })
    }

    pub fn apply_contiguous_rows_with_offset_no_metrics(
        &mut self,
        rows_data: &[u8],
        stride: usize,
        width: usize,
        height: usize,
        roi_offset: PointI,
    ) -> EidosResult<(&Contours, &ContourMeasurements)> {
        if width == 0 || height == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "contour row view must be non-empty",
            });
        }
        if stride < width {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "contour row stride is smaller than row width",
            });
        }
        let last_row = height - 1;
        let required = last_row
            .checked_mul(stride)
            .and_then(|offset| offset.checked_add(width))
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "contour row view size overflowed",
            })?;
        if rows_data.len() < required {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "contour row view data is smaller than dimensions",
            });
        }

        let previous_offset = self.config.roi_offset;
        self.config.roi_offset = PointI {
            x: previous_offset.x.saturating_add(roi_offset.x),
            y: previous_offset.y.saturating_add(roi_offset.y),
        };
        if self.config.algorithm == ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing {
            let result = self
                .apply_suzuki_ccomp_contiguous_rows_no_metrics(rows_data, stride, width, height);
            self.config.roi_offset = previous_offset;
            result?;
            return Ok((&self.contours, &self.contour_measurements));
        }

        let mut mask_rows = self.row_slices.take();
        for y in 0..height {
            let row_start = y * stride;
            mask_rows.push(&rows_data[row_start..row_start + width]);
        }
        let result = match self.config.algorithm {
            ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing => {
                self.apply_suzuki_external_rows_no_metrics(&mask_rows, width, height)
            }
            ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing => {
                self.apply_suzuki_ccomp_rows_no_metrics(&mask_rows, width, height)
            }
            _ => {
                self.row_slices.restore(mask_rows);
                self.config.roi_offset = previous_offset;
                return self.apply_contiguous_rows_with_offset(
                    rows_data, stride, width, height, roi_offset,
                );
            }
        };
        self.row_slices.restore(mask_rows);
        self.config.roi_offset = previous_offset;
        result?;
        Ok((&self.contours, &self.contour_measurements))
    }

    pub fn apply_compact_run_bands_roi_with_offset_no_metrics<'a, I>(
        &mut self,
        frame_width: usize,
        frame_height: usize,
        bands: I,
        roi: eidos_frame::FrameRoi,
    ) -> EidosResult<(&Contours, &ContourMeasurements)>
    where
        I: Clone + IntoIterator<Item = (usize, &'a eidos_mask::CompactRunImage)>,
    {
        let roi_right = roi
            .x
            .checked_add(roi.width)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "contour compact-run ROI x extent overflowed",
            })?;
        let roi_bottom =
            roi.y
                .checked_add(roi.height)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "contour compact-run ROI y extent overflowed",
                })?;
        if roi.width == 0
            || roi.height == 0
            || roi_right as usize > frame_width
            || roi_bottom as usize > frame_height
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "contour compact-run ROI is outside frame bounds",
            });
        }
        if self.config.algorithm != ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "compact-run contour path currently supports suzuki-ccomp only",
            });
        }

        let width = roi.width as usize;
        let height = roi.height as usize;
        let pixels = width
            .checked_mul(height)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "contour compact-run label buffer size overflowed",
            })?;
        if pixels >= u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "contour queue index exceeds reserved u32 label capacity",
            });
        }

        self.hierarchy.clear();
        self.borders_followed = 0;
        self.border_pixels_visited = 0;
        self.recycle_active_contour_points();
        let previous_offset = self.config.roi_offset;
        self.config.roi_offset = PointI {
            x: previous_offset.x.saturating_add(roi.x as i32),
            y: previous_offset.y.saturating_add(roi.y as i32),
        };
        let overflowed = self.trace_suzuki_abe_ccomp_borders_compact_run_bands_u8(
            frame_width,
            frame_height,
            bands.clone(),
            roi,
        );
        if overflowed {
            self.borders_followed = 0;
            self.border_pixels_visited = 0;
            self.recycle_active_contour_points();
            self.hierarchy.clear();
            let overflowed = self.trace_suzuki_abe_ccomp_borders_compact_run_bands_i16(
                frame_width,
                frame_height,
                bands,
                roi,
            );
            self.config.roi_offset = previous_offset;
            if overflowed {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "compact-run suzuki-ccomp exceeded i16 label capacity",
                });
            }
        } else {
            self.config.roi_offset = previous_offset;
        }
        self.sync_contour_measurements();
        Ok((&self.contours, &self.contour_measurements))
    }

    pub fn apply_compact_run_bands_roi_with_offset_i16_no_metrics<'a, I>(
        &mut self,
        frame_width: usize,
        frame_height: usize,
        bands: I,
        roi: eidos_frame::FrameRoi,
    ) -> EidosResult<(&Contours, &ContourMeasurements)>
    where
        I: IntoIterator<Item = (usize, &'a eidos_mask::CompactRunImage)>,
    {
        let roi_right = roi
            .x
            .checked_add(roi.width)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "contour compact-run ROI x extent overflowed",
            })?;
        let roi_bottom =
            roi.y
                .checked_add(roi.height)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "contour compact-run ROI y extent overflowed",
                })?;
        if roi.width == 0
            || roi.height == 0
            || roi_right as usize > frame_width
            || roi_bottom as usize > frame_height
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "contour compact-run ROI is outside frame bounds",
            });
        }
        if self.config.algorithm != ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "compact-run contour path currently supports suzuki-ccomp only",
            });
        }

        let width = roi.width as usize;
        let height = roi.height as usize;
        let pixels = width
            .checked_mul(height)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "contour compact-run label buffer size overflowed",
            })?;
        if pixels >= u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "contour queue index exceeds reserved u32 label capacity",
            });
        }

        self.hierarchy.clear();
        self.borders_followed = 0;
        self.border_pixels_visited = 0;
        self.recycle_active_contour_points();
        let previous_offset = self.config.roi_offset;
        self.config.roi_offset = PointI {
            x: previous_offset.x.saturating_add(roi.x as i32),
            y: previous_offset.y.saturating_add(roi.y as i32),
        };
        let overflowed = self.trace_suzuki_abe_ccomp_borders_compact_run_bands_i16(
            frame_width,
            frame_height,
            bands,
            roi,
        );
        self.config.roi_offset = previous_offset;
        if overflowed {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "compact-run suzuki-ccomp exceeded i16 label capacity",
            });
        }
        self.sync_contour_measurements();
        Ok((&self.contours, &self.contour_measurements))
    }

    fn apply_roi_inner(&mut self, args: ContourFinderRoiArgs<'_>) -> EidosResult<()> {
        let descriptor = args.mask.as_frame().descriptor();
        let roi = args.roi;
        if roi.width == 0 || roi.height == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "contour ROI must be non-empty",
            });
        }
        let roi_right = roi
            .x
            .checked_add(roi.width)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "contour ROI x extent overflowed",
            })?;
        let roi_bottom =
            roi.y
                .checked_add(roi.height)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "contour ROI y extent overflowed",
                })?;
        if roi_right > descriptor.width || roi_bottom > descriptor.height {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "contour ROI is outside mask bounds",
            });
        }
        let dimensions = CvDimensions {
            width: roi.width,
            height: roi.height,
        };
        let timer = self
            .metrics
            .begin(descriptor.fourcc, descriptor.fourcc, dimensions, None);
        let kernel = contour_finder_kernel(descriptor.fourcc)?;
        validate_mask_dst(args.mask)?;
        let rows = args.mask.as_frame().visible_rows(0)?;
        let width = roi.width as usize;
        let height = roi.height as usize;
        let x0 = roi.x as usize;
        let x1 = roi_right as usize;
        let y0 = roi.y as usize;
        let y1 = roi_bottom as usize;
        let mut mask_rows = self.row_slices.take();
        for y in y0..y1 {
            let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "contour ROI row is outside frame data",
            })?;
            let cropped = row
                .data()
                .get(x0..x1)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "contour ROI row range is outside frame data",
                })?;
            mask_rows.push(cropped);
        }
        let previous_offset = self.config.roi_offset;
        self.config.roi_offset = PointI {
            x: previous_offset.x.saturating_add(roi.x as i32),
            y: previous_offset.y.saturating_add(roi.y as i32),
        };
        let result = self.apply_rows(timer, kernel.path_kind, &mask_rows, width, height);
        self.row_slices.restore(mask_rows);
        self.config.roi_offset = previous_offset;
        result?;
        Ok(())
    }

    /// Runs [`ContourFinder::apply_rows`] over the visible rows of a mask,
    /// with the row list kept in reusable storage.
    fn apply_mask_rows(
        &mut self,
        timer: eidos_core::CvTimer,
        path_kind: eidos_core::CvPathKind,
        rows: &eidos_core::VisibleRows<'_>,
        width: usize,
        height: usize,
    ) -> EidosResult<()> {
        let mut mask_rows = self.row_slices.take();
        for y in 0..height {
            let Some(row) = rows.row(y) else {
                self.row_slices.restore(mask_rows);
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "contour row is outside frame data",
                });
            };
            mask_rows.push(row.data());
        }
        let result = self.apply_rows(timer, path_kind, &mask_rows, width, height);
        self.row_slices.restore(mask_rows);
        result
    }

    fn apply_rows(
        &mut self,
        timer: eidos_core::CvTimer,
        path_kind: eidos_core::CvPathKind,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
    ) -> EidosResult<()> {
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
        self.hierarchy.clear();
        self.borders_followed = 0;
        self.border_pixels_visited = 0;
        self.recycle_active_contour_points();
        if self.config.algorithm == ContourTraceAlgorithm::RasterBoundaryScan {
            let backend = self.trace_raster_boundary_scan(mask_rows, width, height, pixels);
            self.metrics.select_backend(backend);
            self.finish_contour_metrics(
                timer,
                path_kind,
                pixels,
                self.raster_boundary_scratch_bytes(),
            );
            return Ok(());
        }
        if self.config.algorithm == ContourTraceAlgorithm::LinkRunsExternalBoundary {
            self.trace_link_runs_external_boundaries(mask_rows, width, height);
            self.finish_contour_metrics(timer, path_kind, pixels, self.link_runs_scratch_bytes());
            return Ok(());
        }
        if self.config.algorithm == ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing {
            self.trace_suzuki_abe_external_borders(mask_rows, width, height, pixels);
            self.finish_contour_metrics(
                timer,
                path_kind,
                pixels,
                self.suzuki_abe_external_scratch_bytes(),
            );
            return Ok(());
        }
        if self.config.algorithm == ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing {
            self.trace_suzuki_abe_ccomp_borders(mask_rows, width, height, pixels);
            self.finish_contour_metrics(
                timer,
                path_kind,
                pixels,
                self.suzuki_abe_ccomp_scratch_bytes(),
            );
            return Ok(());
        }
        if self.config.external_only {
            self.trace_external_component_boundaries(mask_rows, width, height, pixels);
            self.finish_contour_metrics(
                timer,
                path_kind,
                pixels,
                self.external_component_scratch_bytes(),
            );
            return Ok(());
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
            self.recycle_active_contour_points();
            self.hierarchy.clear();

            if use_tiny_labels && self.config.connectivity == ContourConnectivity::Four {
                if self.trace_connected_component_boundaries_u8(mask_rows, width, height) {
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
                        self.trace_component_boundary(mask_rows, width, height, x, y, next_label)?;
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
                self.trace_hole_contours(mask_rows, width, height)?;
            }
            break;
        }

        let scratch_bytes = self.labels.capacity_bytes()
            + self.queue.capacity() * size_of::<u32>()
            + self.marked_boundary_indices.capacity() * size_of::<u32>()
            + self.label_to_contour.capacity() * size_of::<Option<usize>>();
        self.finish_contour_metrics(timer, path_kind, pixels, scratch_bytes);
        Ok(())
    }

    fn apply_suzuki_external_rows_no_metrics(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
    ) -> EidosResult<()> {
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
        self.hierarchy.clear();
        self.borders_followed = 0;
        self.border_pixels_visited = 0;
        self.recycle_active_contour_points();
        self.trace_suzuki_abe_external_borders(mask_rows, width, height, pixels);
        self.sync_contour_measurements();
        Ok(())
    }

    fn apply_suzuki_ccomp_rows_no_metrics(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
    ) -> EidosResult<()> {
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
        self.hierarchy.clear();
        self.borders_followed = 0;
        self.border_pixels_visited = 0;
        self.recycle_active_contour_points();
        self.trace_suzuki_abe_ccomp_borders(mask_rows, width, height, pixels);
        self.sync_contour_measurements();
        Ok(())
    }

    fn apply_suzuki_ccomp_contiguous_rows_no_metrics(
        &mut self,
        rows_data: &[u8],
        stride: usize,
        width: usize,
        height: usize,
    ) -> EidosResult<()> {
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
        self.hierarchy.clear();
        self.borders_followed = 0;
        self.border_pixels_visited = 0;
        self.recycle_active_contour_points();
        self.trace_suzuki_abe_ccomp_borders_contiguous(rows_data, stride, width, height, pixels);
        self.sync_contour_measurements();
        Ok(())
    }

    fn finish_contour_metrics(
        &mut self,
        timer: eidos_core::CvTimer,
        path_kind: eidos_core::CvPathKind,
        pixels: usize,
        scratch_bytes: usize,
    ) {
        let contour_count = self.contours.items.len() as u64;
        let hierarchy_nodes = self.hierarchy.len() as u64;
        self.sync_contour_measurements();
        let points_emitted = self
            .contours
            .items
            .iter()
            .map(|contour| contour.points.len() as u64)
            .sum();
        self.metrics.select_path(path_kind);
        self.metrics.record_pixels(pixels as u64, 0);
        self.metrics.record_output_items(contour_count);
        self.metrics.record_hierarchy_nodes(hierarchy_nodes);
        self.metrics.record_points_emitted(points_emitted);
        self.metrics
            .record_border_tracing(self.borders_followed, self.border_pixels_visited);
        self.metrics.record_scratch_high_water(scratch_bytes);
        self.metrics
            .record_retained_buffer_high_water(self.retained_point_capacity_bytes());
        if self.config.algorithm == ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing
            && self.suzuki_selected_label_width_bits != 0
        {
            self.metrics.record_label_storage(
                u32::from(self.suzuki_selected_label_width_bits),
                self.suzuki_selected_label_bytes,
            );
        }
        self.metrics.finish(timer);
    }
}
