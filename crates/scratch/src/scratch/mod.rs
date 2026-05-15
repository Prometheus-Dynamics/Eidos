use crate::{
    ActiveFrontierMut, BitsetFrameMut, CompactIndexDequeMut, GenerationMarksMut, LabelBufferMut,
    PyramidSpec, RowRingSpec, RowRun, Scratch, ScratchDiagnostics, ScratchRegionDiagnostics,
    ScratchRequest, ScratchRequestError, bitset_frame_len_bytes,
};

impl Scratch {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.bytes.clear();
        self.rows.clear();
        self.indices.clear();
        self.stack.clear();
        self.stack_u16.clear();
        self.stack_u32.clear();
        for region in self.named.values_mut() {
            region.clear();
        }
        for region in self.named_u16.values_mut() {
            region.clear();
        }
        for region in self.named_u32.values_mut() {
            region.clear();
        }
        for region in self.named_u64.values_mut() {
            region.clear();
        }
        for region in self.named_usize.values_mut() {
            region.clear();
        }
        for region in self.named_i32.values_mut() {
            region.clear();
        }
        for region in self.named_i64.values_mut() {
            region.clear();
        }
        for region in self.named_f32.values_mut() {
            region.clear();
        }
        for region in self.named_row_runs.values_mut() {
            region.clear();
        }
        for region in self.named_u32_deques.values_mut() {
            region.clear();
        }
        for generation in self.named_generations.values_mut() {
            *generation = 0;
        }
    }

    pub fn with_temporary_scope<R>(&mut self, f: impl FnOnce(&mut Scratch) -> R) -> R {
        self.clear();
        let result = f(self);
        self.clear();
        result
    }

    pub fn reserve_bytes(&mut self, len: usize) -> &mut [u8] {
        let before = self.capacity_bytes();
        self.bytes.resize(len, 0);
        self.note_capacity_change(before);
        &mut self.bytes
    }

    pub fn try_reserve_bytes(
        &mut self,
        len: usize,
        max_capacity_bytes: Option<usize>,
    ) -> Result<&mut [u8], ScratchRequestError> {
        if let Some(max_capacity_bytes) = max_capacity_bytes {
            if len > max_capacity_bytes {
                return Err(ScratchRequestError::CapacityLimitExceeded {
                    requested_bytes: len,
                    max_capacity_bytes,
                });
            }
        }
        let before = self.capacity_bytes();
        if len > self.bytes.len() {
            self.bytes
                .try_reserve(len - self.bytes.len())
                .map_err(|_| ScratchRequestError::AllocationFailed {
                    requested_bytes: len,
                })?;
        }
        self.bytes.resize(len, 0);
        self.note_capacity_change(before);
        Ok(&mut self.bytes)
    }

    pub fn capacity(&self) -> usize {
        self.bytes.capacity()
    }

    pub fn row_buffer(&mut self, width: usize) -> &mut [u8] {
        let before = self.capacity_bytes();
        self.rows.resize(width, 0);
        self.note_capacity_change(before);
        &mut self.rows
    }

    pub fn index_buffer(&mut self, len: usize) -> &mut [usize] {
        let before = self.capacity_bytes();
        self.indices.resize(len, 0);
        self.note_capacity_change(before);
        &mut self.indices
    }

    pub fn stack_buffer(&mut self) -> &mut Vec<usize> {
        self.stack.clear();
        &mut self.stack
    }

    pub fn named_bytes_and_stack_buffer(
        &mut self,
        name: impl Into<String>,
        len: usize,
    ) -> (&mut [u8], &mut Vec<usize>) {
        let base_capacity = self.capacity_bytes();
        let region = self.named.entry(name.into()).or_default();
        let old_region_capacity = region.capacity();
        region.resize(len, 0);
        let new_region_capacity = region.capacity();
        if new_region_capacity > old_region_capacity {
            self.growth_events = self.growth_events.saturating_add(1);
            self.peak_capacity_bytes = self
                .peak_capacity_bytes
                .max(base_capacity - old_region_capacity + new_region_capacity);
        }
        self.stack.clear();
        (region, &mut self.stack)
    }

    pub fn named_bytes_and_u32_stack_buffer(
        &mut self,
        name: impl Into<String>,
        len: usize,
    ) -> (&mut [u8], &mut Vec<u32>) {
        let base_capacity = self.capacity_bytes();
        let region = self.named.entry(name.into()).or_default();
        let old_region_capacity = region.capacity();
        region.resize(len, 0);
        let new_region_capacity = region.capacity();
        if new_region_capacity > old_region_capacity {
            self.growth_events = self.growth_events.saturating_add(1);
            self.peak_capacity_bytes = self
                .peak_capacity_bytes
                .max(base_capacity - old_region_capacity + new_region_capacity);
        }
        self.stack_u32.clear();
        (region, &mut self.stack_u32)
    }

    pub fn named_bytes_and_u16_stack_buffer(
        &mut self,
        name: impl Into<String>,
        len: usize,
    ) -> (&mut [u8], &mut Vec<u16>) {
        let base_capacity = self.capacity_bytes();
        let region = self.named.entry(name.into()).or_default();
        let old_region_capacity = region.capacity();
        region.resize(len, 0);
        let new_region_capacity = region.capacity();
        if new_region_capacity > old_region_capacity {
            self.growth_events = self.growth_events.saturating_add(1);
            self.peak_capacity_bytes = self
                .peak_capacity_bytes
                .max(base_capacity - old_region_capacity + new_region_capacity);
        }
        self.stack_u16.clear();
        (region, &mut self.stack_u16)
    }

    pub fn named_bytes(&mut self, name: impl Into<String>, len: usize) -> &mut [u8] {
        let base_capacity = self.capacity_bytes();
        let region = self.named.entry(name.into()).or_default();
        let old_region_capacity = region.capacity();
        region.resize(len, 0);
        let new_region_capacity = region.capacity();
        if new_region_capacity > old_region_capacity {
            self.growth_events = self.growth_events.saturating_add(1);
            self.peak_capacity_bytes = self
                .peak_capacity_bytes
                .max(base_capacity - old_region_capacity + new_region_capacity);
        }
        region
    }

    pub fn try_named_bytes(
        &mut self,
        name: impl Into<String>,
        len: usize,
        max_capacity_bytes: Option<usize>,
    ) -> Result<&mut [u8], ScratchRequestError> {
        let base_capacity = self.capacity_bytes();
        let name = name.into();
        let old_region_capacity = self.named.get(&name).map(Vec::capacity).unwrap_or(0);
        let requested_capacity = old_region_capacity.max(len);
        let requested_total = base_capacity - old_region_capacity + requested_capacity;
        if let Some(max_capacity_bytes) = max_capacity_bytes {
            if requested_total > max_capacity_bytes {
                return Err(ScratchRequestError::CapacityLimitExceeded {
                    requested_bytes: requested_total,
                    max_capacity_bytes,
                });
            }
        }
        let region = self.named.entry(name).or_default();
        if len > region.capacity() {
            region
                .try_reserve_exact(len - region.capacity())
                .map_err(|_| ScratchRequestError::AllocationFailed {
                    requested_bytes: len,
                })?;
        }
        region.resize(len, 0);
        let new_region_capacity = region.capacity();
        if new_region_capacity > old_region_capacity {
            self.growth_events = self.growth_events.saturating_add(1);
            self.peak_capacity_bytes = self
                .peak_capacity_bytes
                .max(base_capacity - old_region_capacity + new_region_capacity);
        }
        Ok(region)
    }

    pub fn named_bitset_frame(
        &mut self,
        name: impl Into<String>,
        width: usize,
        height: usize,
    ) -> BitsetFrameMut<'_> {
        let len = bitset_frame_len_bytes(width, height);
        BitsetFrameMut::new(width, height, self.named_bytes(name, len))
    }

    pub fn named_u32s(&mut self, name: impl Into<String>, len: usize) -> &mut [u32] {
        let base_capacity = self.capacity_bytes();
        let region = self.named_u32.entry(name.into()).or_default();
        let old_region_capacity = region.capacity();
        region.resize(len, 0);
        let new_region_capacity = region.capacity();
        if new_region_capacity > old_region_capacity {
            self.growth_events = self.growth_events.saturating_add(1);
            self.peak_capacity_bytes = self.peak_capacity_bytes.max(
                base_capacity - old_region_capacity * std::mem::size_of::<u32>()
                    + new_region_capacity * std::mem::size_of::<u32>(),
            );
        }
        region
    }

    pub fn try_named_u32s(
        &mut self,
        name: impl Into<String>,
        len: usize,
        max_capacity_bytes: Option<usize>,
    ) -> Result<&mut [u32], ScratchRequestError> {
        let base_capacity = self.capacity_bytes();
        let name = name.into();
        let old_region_capacity = self.named_u32.get(&name).map(Vec::capacity).unwrap_or(0);
        let old_bytes = old_region_capacity * std::mem::size_of::<u32>();
        let requested_capacity = old_region_capacity.max(len);
        let requested_bytes = requested_capacity * std::mem::size_of::<u32>();
        let requested_total = base_capacity - old_bytes + requested_bytes;
        if let Some(max_capacity_bytes) = max_capacity_bytes {
            if requested_total > max_capacity_bytes {
                return Err(ScratchRequestError::CapacityLimitExceeded {
                    requested_bytes: requested_total,
                    max_capacity_bytes,
                });
            }
        }
        let region = self.named_u32.entry(name).or_default();
        if len > region.capacity() {
            region
                .try_reserve_exact(len - region.capacity())
                .map_err(|_| ScratchRequestError::AllocationFailed { requested_bytes })?;
        }
        region.resize(len, 0);
        let new_region_capacity = region.capacity();
        if new_region_capacity > old_region_capacity {
            self.growth_events = self.growth_events.saturating_add(1);
            self.peak_capacity_bytes = self
                .peak_capacity_bytes
                .max(base_capacity - old_bytes + new_region_capacity * std::mem::size_of::<u32>());
        }
        Ok(region)
    }

    pub fn named_u32_histogram(&mut self, name: impl Into<String>, bins: usize) -> &mut [u32] {
        let histogram = self.named_u32s(format!("{}-histogram-u32", name.into()), bins);
        histogram.fill(0);
        histogram
    }

    pub fn named_u32_map(&mut self, name: impl Into<String>, len: usize) -> &mut [u32] {
        self.named_u32s(format!("{}-map-u32", name.into()), len)
    }

    pub fn named_label_buffer(
        &mut self,
        name: impl Into<String>,
        len: usize,
        max_label: u32,
    ) -> LabelBufferMut<'_> {
        let name = name.into();
        if u16::try_from(max_label).is_ok() {
            LabelBufferMut::U16(self.named_u16s(format!("{name}-labels-u16"), len))
        } else {
            LabelBufferMut::U32(self.named_u32s(format!("{name}-labels-u32"), len))
        }
    }

    pub fn named_u16s(&mut self, name: impl Into<String>, len: usize) -> &mut [u16] {
        let base_capacity = self.capacity_bytes();
        let region = self.named_u16.entry(name.into()).or_default();
        let old_region_capacity = region.capacity();
        region.resize(len, 0);
        let new_region_capacity = region.capacity();
        if new_region_capacity > old_region_capacity {
            self.growth_events = self.growth_events.saturating_add(1);
            self.peak_capacity_bytes = self.peak_capacity_bytes.max(
                base_capacity - old_region_capacity * std::mem::size_of::<u16>()
                    + new_region_capacity * std::mem::size_of::<u16>(),
            );
        }
        region
    }

    pub fn named_u64s(&mut self, name: impl Into<String>, len: usize) -> &mut [u64] {
        let base_capacity = self.capacity_bytes();
        let region = self.named_u64.entry(name.into()).or_default();
        let old_region_capacity = region.capacity();
        region.resize(len, 0);
        let new_region_capacity = region.capacity();
        if new_region_capacity > old_region_capacity {
            self.growth_events = self.growth_events.saturating_add(1);
            self.peak_capacity_bytes = self.peak_capacity_bytes.max(
                base_capacity - old_region_capacity * std::mem::size_of::<u64>()
                    + new_region_capacity * std::mem::size_of::<u64>(),
            );
        }
        region
    }

    pub fn local_threshold_buffers(
        &mut self,
        pixels: usize,
        columns: usize,
    ) -> (&mut [u8], &mut [u32], &mut [u64]) {
        let before = self.capacity_bytes();

        let values = self
            .named
            .entry("local-threshold-values".to_owned())
            .or_default();
        let old_values_capacity = values.capacity();
        values.resize(pixels, 0);
        let new_values_capacity = values.capacity();

        let sums = self
            .named_u32
            .entry("local-threshold-column-sums".to_owned())
            .or_default();
        let old_sums_capacity = sums.capacity();
        sums.resize(columns, 0);
        let new_sums_capacity = sums.capacity();

        let squared_sums = self
            .named_u64
            .entry("local-threshold-column-squared-sums".to_owned())
            .or_default();
        let old_squared_sums_capacity = squared_sums.capacity();
        squared_sums.resize(columns, 0);
        let new_squared_sums_capacity = squared_sums.capacity();

        let old_bytes = old_values_capacity
            + old_sums_capacity * std::mem::size_of::<u32>()
            + old_squared_sums_capacity * std::mem::size_of::<u64>();
        let new_bytes = new_values_capacity
            + new_sums_capacity * std::mem::size_of::<u32>()
            + new_squared_sums_capacity * std::mem::size_of::<u64>();
        if new_bytes > old_bytes {
            self.growth_events = self.growth_events.saturating_add(1);
        }
        self.peak_capacity_bytes = self.peak_capacity_bytes.max(before - old_bytes + new_bytes);

        (values, sums, squared_sums)
    }

    pub fn local_threshold_radius3_buffers(&mut self, columns: usize) -> (&mut [u16], &mut [u32]) {
        let before = self.capacity_bytes();

        let sums = self
            .named_u16
            .entry("local-threshold-radius3-column-sums".to_owned())
            .or_default();
        let old_sums_capacity = sums.capacity();
        sums.resize(columns, 0);
        let new_sums_capacity = sums.capacity();

        let squared_sums = self
            .named_u32
            .entry("local-threshold-radius3-column-squared-sums".to_owned())
            .or_default();
        let old_squared_sums_capacity = squared_sums.capacity();
        squared_sums.resize(columns, 0);
        let new_squared_sums_capacity = squared_sums.capacity();

        let old_bytes = old_sums_capacity * std::mem::size_of::<u16>()
            + old_squared_sums_capacity * std::mem::size_of::<u32>();
        let new_bytes = new_sums_capacity * std::mem::size_of::<u16>()
            + new_squared_sums_capacity * std::mem::size_of::<u32>();
        if new_bytes > old_bytes {
            self.growth_events = self.growth_events.saturating_add(1);
        }
        self.peak_capacity_bytes = self.peak_capacity_bytes.max(before - old_bytes + new_bytes);

        (sums, squared_sums)
    }

    pub fn local_threshold_radius3_buffers_with_luma_ring(
        &mut self,
        columns: usize,
        ring_rows: usize,
    ) -> (&mut [u16], &mut [u32], &mut [u8], &mut [usize]) {
        let before = self.capacity_bytes();

        let sums = self
            .named_u16
            .entry("local-threshold-radius3-column-sums".to_owned())
            .or_default();
        let old_sums_capacity = sums.capacity();
        sums.resize(columns, 0);
        let new_sums_capacity = sums.capacity();

        let squared_sums = self
            .named_u32
            .entry("local-threshold-radius3-column-squared-sums".to_owned())
            .or_default();
        let old_squared_sums_capacity = squared_sums.capacity();
        squared_sums.resize(columns, 0);
        let new_squared_sums_capacity = squared_sums.capacity();

        let ring_name = "local-threshold-radius3-luma";
        let ring_bytes_name = format!("{ring_name}-row-ring-u8");
        let ring_tags_name = format!("{ring_name}-row-tags-usize");

        let luma_ring = self.named.entry(ring_bytes_name).or_default();
        let old_luma_capacity = luma_ring.capacity();
        reserve_exact_if_needed(luma_ring, columns.saturating_mul(ring_rows));
        luma_ring.resize(columns.saturating_mul(ring_rows), 0);
        let new_luma_capacity = luma_ring.capacity();

        let luma_tags = self.named_usize.entry(ring_tags_name).or_default();
        let old_tags_capacity = luma_tags.capacity();
        reserve_exact_if_needed(luma_tags, ring_rows);
        luma_tags.resize(ring_rows, usize::MAX);
        luma_tags.fill(usize::MAX);
        let new_tags_capacity = luma_tags.capacity();

        let old_bytes = old_sums_capacity * std::mem::size_of::<u16>()
            + old_squared_sums_capacity * std::mem::size_of::<u32>()
            + old_luma_capacity
            + old_tags_capacity * std::mem::size_of::<usize>();
        let new_bytes = new_sums_capacity * std::mem::size_of::<u16>()
            + new_squared_sums_capacity * std::mem::size_of::<u32>()
            + new_luma_capacity
            + new_tags_capacity * std::mem::size_of::<usize>();
        if new_bytes > old_bytes {
            self.growth_events = self.growth_events.saturating_add(1);
        }
        self.peak_capacity_bytes = self.peak_capacity_bytes.max(before - old_bytes + new_bytes);

        (sums, squared_sums, luma_ring, luma_tags)
    }

    pub fn named_usizes(&mut self, name: impl Into<String>, len: usize) -> &mut [usize] {
        let base_capacity = self.capacity_bytes();
        let region = self.named_usize.entry(name.into()).or_default();
        let old_region_capacity = region.capacity();
        region.resize(len, 0);
        let new_region_capacity = region.capacity();
        if new_region_capacity > old_region_capacity {
            self.growth_events = self.growth_events.saturating_add(1);
            self.peak_capacity_bytes = self.peak_capacity_bytes.max(
                base_capacity - old_region_capacity * std::mem::size_of::<usize>()
                    + new_region_capacity * std::mem::size_of::<usize>(),
            );
        }
        region
    }

    pub fn named_u8_row_ring_with_tags(
        &mut self,
        name: impl Into<String>,
        spec: RowRingSpec,
    ) -> (&mut [u8], &mut [usize]) {
        let before = self.capacity_bytes();
        let name = name.into();
        let rows_name = format!("{name}-row-ring-u8");
        let tags_name = format!("{name}-row-tags-usize");
        let row_len = spec.rows.saturating_mul(spec.width);

        let rows = self.named.entry(rows_name).or_default();
        let old_rows_capacity = rows.capacity();
        reserve_exact_if_needed(rows, row_len);
        rows.resize(row_len, 0);
        let new_rows_capacity = rows.capacity();

        let tags = self.named_usize.entry(tags_name).or_default();
        let old_tags_capacity = tags.capacity();
        reserve_exact_if_needed(tags, spec.rows);
        tags.resize(spec.rows, usize::MAX);
        tags.fill(usize::MAX);
        let new_tags_capacity = tags.capacity();

        let old_bytes = old_rows_capacity + old_tags_capacity * std::mem::size_of::<usize>();
        let new_bytes = new_rows_capacity + new_tags_capacity * std::mem::size_of::<usize>();
        if new_bytes > old_bytes {
            self.growth_events = self.growth_events.saturating_add(1);
        }
        self.peak_capacity_bytes = self.peak_capacity_bytes.max(before - old_bytes + new_bytes);

        (rows, tags)
    }

    pub fn named_i32s(&mut self, name: impl Into<String>, len: usize) -> &mut [i32] {
        let base_capacity = self.capacity_bytes();
        let region = self.named_i32.entry(name.into()).or_default();
        let old_region_capacity = region.capacity();
        region.resize(len, 0);
        let new_region_capacity = region.capacity();
        if new_region_capacity > old_region_capacity {
            self.growth_events = self.growth_events.saturating_add(1);
            self.peak_capacity_bytes = self.peak_capacity_bytes.max(
                base_capacity - old_region_capacity * std::mem::size_of::<i32>()
                    + new_region_capacity * std::mem::size_of::<i32>(),
            );
        }
        region
    }

    pub fn named_i64s(&mut self, name: impl Into<String>, len: usize) -> &mut [i64] {
        let base_capacity = self.capacity_bytes();
        let region = self.named_i64.entry(name.into()).or_default();
        let old_region_capacity = region.capacity();
        region.resize(len, 0);
        let new_region_capacity = region.capacity();
        if new_region_capacity > old_region_capacity {
            self.growth_events = self.growth_events.saturating_add(1);
            self.peak_capacity_bytes = self.peak_capacity_bytes.max(
                base_capacity - old_region_capacity * std::mem::size_of::<i64>()
                    + new_region_capacity * std::mem::size_of::<i64>(),
            );
        }
        region
    }

    pub fn l2_distance_work_buffers(
        &mut self,
        prefix: impl Into<String>,
        pixels: usize,
        work_len: usize,
    ) -> (&mut [u8], &mut [u16], &mut [u32], &mut [usize], &mut [i64]) {
        let before = self.capacity_bytes();
        let prefix = prefix.into();
        let u8_name = format!("{prefix}-horizontal-u8");
        let u16_name = format!("{prefix}-row-output-u16");
        let u32_name = format!("{prefix}-input-u32");
        let usize_name = format!("{prefix}-envelope-usize");
        let i64_name = format!("{prefix}-starts-i64");

        let horizontal = self.named.entry(u8_name).or_default();
        let old_u8_capacity = horizontal.capacity();
        reserve_exact_if_needed(horizontal, pixels);
        horizontal.resize(pixels, 0);
        let new_u8_capacity = horizontal.capacity();

        let row_output = self.named_u16.entry(u16_name).or_default();
        let old_u16_capacity = row_output.capacity();
        reserve_exact_if_needed(row_output, work_len);
        row_output.resize(work_len, 0);
        let new_u16_capacity = row_output.capacity();

        let row_input = self.named_u32.entry(u32_name).or_default();
        let old_u32_capacity = row_input.capacity();
        reserve_exact_if_needed(row_input, work_len);
        row_input.resize(work_len, 0);
        let new_u32_capacity = row_input.capacity();

        let envelope = self.named_usize.entry(usize_name).or_default();
        let old_usize_capacity = envelope.capacity();
        reserve_exact_if_needed(envelope, work_len);
        envelope.resize(work_len, 0);
        let new_usize_capacity = envelope.capacity();

        let starts = self.named_i64.entry(i64_name).or_default();
        let old_i64_capacity = starts.capacity();
        reserve_exact_if_needed(starts, work_len.saturating_add(1));
        starts.resize(work_len.saturating_add(1), 0);
        let new_i64_capacity = starts.capacity();

        let old_bytes = old_u8_capacity
            + old_u16_capacity * std::mem::size_of::<u16>()
            + old_u32_capacity * std::mem::size_of::<u32>()
            + old_usize_capacity * std::mem::size_of::<usize>()
            + old_i64_capacity * std::mem::size_of::<i64>();
        let new_bytes = new_u8_capacity
            + new_u16_capacity * std::mem::size_of::<u16>()
            + new_u32_capacity * std::mem::size_of::<u32>()
            + new_usize_capacity * std::mem::size_of::<usize>()
            + new_i64_capacity * std::mem::size_of::<i64>();
        if new_bytes > old_bytes {
            self.growth_events = self.growth_events.saturating_add(1);
        }
        let after = before - old_bytes + new_bytes;
        self.peak_capacity_bytes = self.peak_capacity_bytes.max(after);

        (horizontal, row_output, row_input, envelope, starts)
    }

    pub fn l2_row_work_buffers(
        &mut self,
        prefix: impl Into<String>,
        work_len: usize,
    ) -> (&mut [u16], &mut [u32], &mut [usize], &mut [i64]) {
        let before = self.capacity_bytes();
        let prefix = prefix.into();
        let u16_name = format!("{prefix}-row-output-u16");
        let u32_name = format!("{prefix}-input-u32");
        let usize_name = format!("{prefix}-envelope-usize");
        let i64_name = format!("{prefix}-starts-i64");

        let row_output = self.named_u16.entry(u16_name).or_default();
        let old_u16_capacity = row_output.capacity();
        reserve_exact_if_needed(row_output, work_len);
        row_output.resize(work_len, 0);
        let new_u16_capacity = row_output.capacity();

        let row_input = self.named_u32.entry(u32_name).or_default();
        let old_u32_capacity = row_input.capacity();
        reserve_exact_if_needed(row_input, work_len);
        row_input.resize(work_len, 0);
        let new_u32_capacity = row_input.capacity();

        let envelope = self.named_usize.entry(usize_name).or_default();
        let old_usize_capacity = envelope.capacity();
        reserve_exact_if_needed(envelope, work_len);
        envelope.resize(work_len, 0);
        let new_usize_capacity = envelope.capacity();

        let starts = self.named_i64.entry(i64_name).or_default();
        let old_i64_capacity = starts.capacity();
        reserve_exact_if_needed(starts, work_len.saturating_add(1));
        starts.resize(work_len.saturating_add(1), 0);
        let new_i64_capacity = starts.capacity();

        let old_bytes = old_u16_capacity * std::mem::size_of::<u16>()
            + old_u32_capacity * std::mem::size_of::<u32>()
            + old_usize_capacity * std::mem::size_of::<usize>()
            + old_i64_capacity * std::mem::size_of::<i64>();
        let new_bytes = new_u16_capacity * std::mem::size_of::<u16>()
            + new_u32_capacity * std::mem::size_of::<u32>()
            + new_usize_capacity * std::mem::size_of::<usize>()
            + new_i64_capacity * std::mem::size_of::<i64>();
        if new_bytes > old_bytes {
            self.growth_events = self.growth_events.saturating_add(1);
        }
        let after = before - old_bytes + new_bytes;
        self.peak_capacity_bytes = self.peak_capacity_bytes.max(after);

        (row_output, row_input, envelope, starts)
    }

    pub fn l2_threshold_work_buffers(
        &mut self,
        prefix: impl Into<String>,
        pixels: usize,
        work_len: usize,
    ) -> (&mut [u8], &mut [u16], &mut [u32], &mut [usize], &mut [i64]) {
        let before = self.capacity_bytes();
        let prefix = prefix.into();
        let u8_name = format!("{prefix}-horizontal-u8");
        let u16_name = format!("{prefix}-row-output-u16");
        let u32_name = format!("{prefix}-input-u32");
        let usize_name = format!("{prefix}-envelope-usize");
        let i64_name = format!("{prefix}-starts-i64");

        let horizontal = self.named.entry(u8_name).or_default();
        let old_u8_capacity = horizontal.capacity();
        reserve_exact_if_needed(horizontal, pixels);
        horizontal.resize(pixels, 0);
        let new_u8_capacity = horizontal.capacity();

        let row_output = self.named_u16.entry(u16_name).or_default();
        let old_u16_capacity = row_output.capacity();
        reserve_exact_if_needed(row_output, work_len);
        row_output.resize(work_len, 0);
        let new_u16_capacity = row_output.capacity();

        let row_input = self.named_u32.entry(u32_name).or_default();
        let old_u32_capacity = row_input.capacity();
        reserve_exact_if_needed(row_input, work_len);
        row_input.resize(work_len, 0);
        let new_u32_capacity = row_input.capacity();

        let envelope = self.named_usize.entry(usize_name).or_default();
        let old_usize_capacity = envelope.capacity();
        reserve_exact_if_needed(envelope, work_len);
        envelope.resize(work_len, 0);
        let new_usize_capacity = envelope.capacity();

        let starts = self.named_i64.entry(i64_name).or_default();
        let old_i64_capacity = starts.capacity();
        reserve_exact_if_needed(starts, work_len.saturating_add(1));
        starts.resize(work_len.saturating_add(1), 0);
        let new_i64_capacity = starts.capacity();

        let old_bytes = old_u8_capacity
            + old_u16_capacity * std::mem::size_of::<u16>()
            + old_u32_capacity * std::mem::size_of::<u32>()
            + old_usize_capacity * std::mem::size_of::<usize>()
            + old_i64_capacity * std::mem::size_of::<i64>();
        let new_bytes = new_u8_capacity
            + new_u16_capacity * std::mem::size_of::<u16>()
            + new_u32_capacity * std::mem::size_of::<u32>()
            + new_usize_capacity * std::mem::size_of::<usize>()
            + new_i64_capacity * std::mem::size_of::<i64>();
        if new_bytes > old_bytes {
            self.growth_events = self.growth_events.saturating_add(1);
        }
        let after = before - old_bytes + new_bytes;
        self.peak_capacity_bytes = self.peak_capacity_bytes.max(after);

        (horizontal, row_output, row_input, envelope, starts)
    }

    pub fn named_f32s(&mut self, name: impl Into<String>, len: usize) -> &mut [f32] {
        let base_capacity = self.capacity_bytes();
        let region = self.named_f32.entry(name.into()).or_default();
        let old_region_capacity = region.capacity();
        region.resize(len, 0.0);
        let new_region_capacity = region.capacity();
        if new_region_capacity > old_region_capacity {
            self.growth_events = self.growth_events.saturating_add(1);
            self.peak_capacity_bytes = self.peak_capacity_bytes.max(
                base_capacity - old_region_capacity * std::mem::size_of::<f32>()
                    + new_region_capacity * std::mem::size_of::<f32>(),
            );
        }
        region
    }

    pub fn named_row_runs(&mut self, name: impl Into<String>) -> &mut Vec<RowRun> {
        let region = self.named_row_runs.entry(name.into()).or_default();
        region.clear();
        region
    }

    pub fn named_u32_deque(&mut self, name: impl Into<String>) -> CompactIndexDequeMut<'_> {
        let region = self.named_u32_deques.entry(name.into()).or_default();
        CompactIndexDequeMut::new(region)
    }

    pub fn active_frontier_u32(&mut self, name: impl Into<String>) -> ActiveFrontierMut<'_> {
        ActiveFrontierMut::new(self.named_u32_deque(name))
    }

    pub fn named_generation_marks(
        &mut self,
        name: impl Into<String>,
        len: usize,
    ) -> GenerationMarksMut<'_> {
        let before = self.capacity_bytes();
        let name = name.into();
        let marks_name = format!("{name}-generation-marks-u32");
        let generation_name = format!("{name}-generation");

        let marks = self.named_u32.entry(marks_name).or_default();
        let old_capacity = marks.capacity();
        reserve_exact_if_needed(marks, len);
        marks.resize(len, 0);
        let new_capacity = marks.capacity();
        if new_capacity > old_capacity {
            self.growth_events = self.growth_events.saturating_add(1);
            self.peak_capacity_bytes = self.peak_capacity_bytes.max(
                before - old_capacity * std::mem::size_of::<u32>()
                    + new_capacity * std::mem::size_of::<u32>(),
            );
        }

        let generation = self.named_generations.entry(generation_name).or_insert(0);
        *generation = generation.wrapping_add(1);
        if *generation == 0 {
            marks.fill(0);
            *generation = 1;
        }

        GenerationMarksMut::new(*generation, marks)
    }

    pub fn row_ring(&mut self, spec: RowRingSpec) -> &mut [u8] {
        let len = spec.rows.saturating_mul(spec.width);
        self.named_bytes("__row_ring", len)
    }

    pub fn sliding_row_cache_u8(&mut self, spec: RowRingSpec) -> &mut [u8] {
        let len = spec.rows.saturating_mul(spec.width);
        self.named_bytes("__sliding_row_cache_u8", len)
    }

    pub fn integral_rows_u32(&mut self, rows: usize, width: usize) -> &mut [u32] {
        self.named_u32s("__integral_rows_u32", rows.saturating_mul(width))
    }

    pub fn label_image_u32(&mut self, width: usize, height: usize) -> &mut [u32] {
        self.named_u32s("__label_image_u32", width.saturating_mul(height))
    }

    pub fn queue_usize(&mut self, len: usize) -> &mut [usize] {
        self.named_usizes("__queue_usize", len)
    }

    pub fn flood_fill_queue_usize(&mut self, len: usize) -> &mut [usize] {
        self.named_usizes("__flood_fill_queue_usize", len)
    }

    pub fn union_find_parents_usize(&mut self, len: usize) -> &mut [usize] {
        self.named_usizes("__union_find_parents_usize", len)
    }

    pub fn union_find_ranks_u8(&mut self, len: usize) -> &mut [u8] {
        self.named_bytes("__union_find_ranks_u8", len)
    }

    pub fn graph_edges_usize(&mut self, len: usize) -> &mut [usize] {
        self.named_usizes("__graph_edges_usize", len)
    }

    pub fn graph_search_frontier_usize(&mut self, len: usize) -> &mut [usize] {
        self.named_usizes("__graph_search_frontier_usize", len)
    }

    pub fn pyramid_u8(&mut self, spec: PyramidSpec) -> &mut [u8] {
        self.named_bytes("__pyramid_u8", pyramid_elements(spec))
    }

    pub fn request<T>(
        &self,
        owner: impl Into<String>,
        name: impl Into<String>,
        elements: usize,
    ) -> Result<ScratchRequest, crate::ScratchRequestError> {
        ScratchRequest::new::<T>(owner, name, elements)
    }

    pub fn shrink_to_fit(&mut self) {
        self.bytes.shrink_to_fit();
        self.rows.shrink_to_fit();
        self.indices.shrink_to_fit();
        self.stack.shrink_to_fit();
        self.stack_u16.shrink_to_fit();
        self.stack_u32.shrink_to_fit();
        for region in self.named.values_mut() {
            region.shrink_to_fit();
        }
        for region in self.named_u16.values_mut() {
            region.shrink_to_fit();
        }
        for region in self.named_u32.values_mut() {
            region.shrink_to_fit();
        }
        for region in self.named_u64.values_mut() {
            region.shrink_to_fit();
        }
        for region in self.named_usize.values_mut() {
            region.shrink_to_fit();
        }
        for region in self.named_i32.values_mut() {
            region.shrink_to_fit();
        }
        for region in self.named_i64.values_mut() {
            region.shrink_to_fit();
        }
        for region in self.named_f32.values_mut() {
            region.shrink_to_fit();
        }
        for region in self.named_row_runs.values_mut() {
            region.shrink_to_fit();
        }
        for region in self.named_u32_deques.values_mut() {
            region.shrink_to_fit();
        }
        self.peak_capacity_bytes = self.peak_capacity_bytes.max(self.capacity_bytes());
    }

    pub fn reset_diagnostics(&mut self) -> ScratchDiagnostics {
        let diagnostics = self.diagnostics();
        self.peak_capacity_bytes = self.capacity_bytes();
        self.growth_events = 0;
        diagnostics
    }

    pub fn capacity_bytes(&self) -> usize {
        self.bytes.capacity()
            + self.rows.capacity()
            + self.indices.capacity() * std::mem::size_of::<usize>()
            + self.stack.capacity() * std::mem::size_of::<usize>()
            + self.stack_u16.capacity() * std::mem::size_of::<u16>()
            + self.stack_u32.capacity() * std::mem::size_of::<u32>()
            + self.named.values().map(Vec::capacity).sum::<usize>()
            + self
                .named_u16
                .values()
                .map(|region| region.capacity() * std::mem::size_of::<u16>())
                .sum::<usize>()
            + self
                .named_u32
                .values()
                .map(|region| region.capacity() * std::mem::size_of::<u32>())
                .sum::<usize>()
            + self
                .named_u64
                .values()
                .map(|region| region.capacity() * std::mem::size_of::<u64>())
                .sum::<usize>()
            + self
                .named_usize
                .values()
                .map(|region| region.capacity() * std::mem::size_of::<usize>())
                .sum::<usize>()
            + self
                .named_i32
                .values()
                .map(|region| region.capacity() * std::mem::size_of::<i32>())
                .sum::<usize>()
            + self
                .named_i64
                .values()
                .map(|region| region.capacity() * std::mem::size_of::<i64>())
                .sum::<usize>()
            + self
                .named_f32
                .values()
                .map(|region| region.capacity() * std::mem::size_of::<f32>())
                .sum::<usize>()
            + self
                .named_row_runs
                .values()
                .map(|region| region.capacity() * std::mem::size_of::<RowRun>())
                .sum::<usize>()
            + self
                .named_u32_deques
                .values()
                .map(|region| region.capacity() * std::mem::size_of::<u32>())
                .sum::<usize>()
    }

    pub fn live_bytes(&self) -> usize {
        self.bytes.len()
            + self.rows.len()
            + self.indices.len() * std::mem::size_of::<usize>()
            + self.stack.len() * std::mem::size_of::<usize>()
            + self.stack_u16.len() * std::mem::size_of::<u16>()
            + self.stack_u32.len() * std::mem::size_of::<u32>()
            + self.named.values().map(Vec::len).sum::<usize>()
            + self
                .named_u16
                .values()
                .map(|region| region.len() * std::mem::size_of::<u16>())
                .sum::<usize>()
            + self
                .named_u32
                .values()
                .map(|region| region.len() * std::mem::size_of::<u32>())
                .sum::<usize>()
            + self
                .named_u64
                .values()
                .map(|region| region.len() * std::mem::size_of::<u64>())
                .sum::<usize>()
            + self
                .named_usize
                .values()
                .map(|region| region.len() * std::mem::size_of::<usize>())
                .sum::<usize>()
            + self
                .named_i32
                .values()
                .map(|region| region.len() * std::mem::size_of::<i32>())
                .sum::<usize>()
            + self
                .named_i64
                .values()
                .map(|region| region.len() * std::mem::size_of::<i64>())
                .sum::<usize>()
            + self
                .named_f32
                .values()
                .map(|region| region.len() * std::mem::size_of::<f32>())
                .sum::<usize>()
            + self
                .named_row_runs
                .values()
                .map(|region| region.len() * std::mem::size_of::<RowRun>())
                .sum::<usize>()
            + self
                .named_u32_deques
                .values()
                .map(|region| region.len() * std::mem::size_of::<u32>())
                .sum::<usize>()
    }

    pub fn diagnostics(&self) -> ScratchDiagnostics {
        let named_region_details = self.named_region_details();
        ScratchDiagnostics {
            live_bytes: self.live_bytes(),
            capacity_bytes: self.capacity_bytes(),
            peak_capacity_bytes: self.peak_capacity_bytes.max(self.capacity_bytes()),
            growth_events: self.growth_events,
            named_regions: named_region_details.len(),
            named_region_details,
        }
    }

    fn note_capacity_change(&mut self, before: usize) {
        let after = self.capacity_bytes();
        if after > before {
            self.growth_events = self.growth_events.saturating_add(1);
        }
        self.peak_capacity_bytes = self.peak_capacity_bytes.max(after);
    }

    fn named_region_details(&self) -> Vec<ScratchRegionDiagnostics> {
        let mut details = Vec::with_capacity(
            self.named.len()
                + self.named_u16.len()
                + self.named_u32.len()
                + self.named_u64.len()
                + self.named_usize.len()
                + self.named_i32.len()
                + self.named_i64.len()
                + self.named_f32.len()
                + self.named_row_runs.len()
                + self.named_u32_deques.len(),
        );
        push_region_details(&mut details, &self.named, "u8");
        push_region_details(&mut details, &self.named_u16, "u16");
        push_region_details(&mut details, &self.named_u32, "u32");
        push_region_details(&mut details, &self.named_u64, "u64");
        push_region_details(&mut details, &self.named_usize, "usize");
        push_region_details(&mut details, &self.named_i32, "i32");
        push_region_details(&mut details, &self.named_i64, "i64");
        push_region_details(&mut details, &self.named_f32, "f32");
        push_region_details(&mut details, &self.named_row_runs, "RowRun");
        push_region_details(&mut details, &self.named_u32_deques, "u32-deque");
        details.sort_by(|a, b| {
            b.capacity_bytes
                .cmp(&a.capacity_bytes)
                .then_with(|| a.name.cmp(&b.name))
                .then_with(|| a.element_type.cmp(b.element_type))
        });
        details
    }
}

fn pyramid_elements(spec: PyramidSpec) -> usize {
    let mut total = 0usize;
    let mut width = spec.base_width;
    let mut height = spec.base_height;
    for _ in 0..spec.levels {
        total = total.saturating_add(width.saturating_mul(height));
        width = (width / 2).max(1);
        height = (height / 2).max(1);
    }
    total
}

fn reserve_exact_if_needed<T>(buffer: &mut Vec<T>, len: usize) {
    if len > buffer.capacity() {
        buffer.reserve_exact(len - buffer.capacity());
    }
}

trait ScratchRegionBytes {
    fn live_bytes(&self) -> usize;
    fn capacity_bytes(&self) -> usize;
}

impl<T> ScratchRegionBytes for Vec<T> {
    fn live_bytes(&self) -> usize {
        self.len() * std::mem::size_of::<T>()
    }

    fn capacity_bytes(&self) -> usize {
        self.capacity() * std::mem::size_of::<T>()
    }
}

impl<T> ScratchRegionBytes for std::collections::VecDeque<T> {
    fn live_bytes(&self) -> usize {
        self.len() * std::mem::size_of::<T>()
    }

    fn capacity_bytes(&self) -> usize {
        self.capacity() * std::mem::size_of::<T>()
    }
}

fn push_region_details<T: ScratchRegionBytes>(
    details: &mut Vec<ScratchRegionDiagnostics>,
    regions: &std::collections::HashMap<String, T>,
    element_type: &'static str,
) {
    for (name, region) in regions {
        details.push(ScratchRegionDiagnostics {
            name: name.clone(),
            element_type,
            live_bytes: region.live_bytes(),
            capacity_bytes: region.capacity_bytes(),
        });
    }
}
