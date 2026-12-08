#[allow(unused_imports)]
use crate::prelude::*;
use crate::{
    ActiveFrontierMut, BitsetFrameMut, CompactIndexDequeMut, GenerationMarksMut, LabelBufferMut,
    PyramidSpec, RowRingSpec, RowRun, Scratch, ScratchRequest, ScratchRequestError,
    bitset_frame_len_bytes,
};

mod diagnostics;
mod l2;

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

    /// Reserves `capacity_bytes` in the scratch byte buffer and wraps it as a
    /// [`crate::ScratchBumpArena`] implementing [`core::alloc::Allocator`].
    pub fn bump_arena(&mut self, capacity_bytes: usize) -> crate::ScratchBumpArena<'_> {
        crate::ScratchBumpArena::from_slice(self.reserve_bytes(capacity_bytes))
    }

    pub fn try_reserve_bytes(
        &mut self,
        len: usize,
        max_capacity_bytes: Option<usize>,
    ) -> Result<&mut [u8], ScratchRequestError> {
        if let Some(max_capacity_bytes) = max_capacity_bytes
            && len > max_capacity_bytes
        {
            return Err(ScratchRequestError::CapacityLimitExceeded {
                requested_bytes: len,
                max_capacity_bytes,
            });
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
        name: impl AsRef<str> + Into<String>,
        len: usize,
    ) -> (&mut [u8], &mut Vec<usize>) {
        let base_capacity = self.capacity_bytes();
        let region = named_entry(&mut self.named, name);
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
        name: impl AsRef<str> + Into<String>,
        len: usize,
    ) -> (&mut [u8], &mut Vec<u32>) {
        let base_capacity = self.capacity_bytes();
        let region = named_entry(&mut self.named, name);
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
        name: impl AsRef<str> + Into<String>,
        len: usize,
    ) -> (&mut [u8], &mut Vec<u16>) {
        let base_capacity = self.capacity_bytes();
        let region = named_entry(&mut self.named, name);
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

    pub fn named_bytes(&mut self, name: impl AsRef<str> + Into<String>, len: usize) -> &mut [u8] {
        let base_capacity = self.capacity_bytes();
        let region = named_entry(&mut self.named, name);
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
        name: impl AsRef<str> + Into<String>,
        len: usize,
        max_capacity_bytes: Option<usize>,
    ) -> Result<&mut [u8], ScratchRequestError> {
        let base_capacity = self.capacity_bytes();
        let old_region_capacity = self
            .named
            .get(name.as_ref())
            .map(Vec::capacity)
            .unwrap_or(0);
        let requested_capacity = old_region_capacity.max(len);
        let requested_total = base_capacity - old_region_capacity + requested_capacity;
        if let Some(max_capacity_bytes) = max_capacity_bytes
            && requested_total > max_capacity_bytes
        {
            return Err(ScratchRequestError::CapacityLimitExceeded {
                requested_bytes: requested_total,
                max_capacity_bytes,
            });
        }
        let region = named_entry(&mut self.named, name);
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
        name: impl AsRef<str> + Into<String>,
        width: usize,
        height: usize,
    ) -> BitsetFrameMut<'_> {
        let len = bitset_frame_len_bytes(width, height);
        BitsetFrameMut::new(width, height, self.named_bytes(name, len))
    }

    pub fn named_u32s(&mut self, name: impl AsRef<str> + Into<String>, len: usize) -> &mut [u32] {
        let base_capacity = self.capacity_bytes();
        let region = named_entry(&mut self.named_u32, name);
        let old_region_capacity = region.capacity();
        region.resize(len, 0);
        let new_region_capacity = region.capacity();
        if new_region_capacity > old_region_capacity {
            self.growth_events = self.growth_events.saturating_add(1);
            self.peak_capacity_bytes = self.peak_capacity_bytes.max(
                base_capacity - old_region_capacity * core::mem::size_of::<u32>()
                    + new_region_capacity * core::mem::size_of::<u32>(),
            );
        }
        region
    }

    pub fn try_named_u32s(
        &mut self,
        name: impl AsRef<str> + Into<String>,
        len: usize,
        max_capacity_bytes: Option<usize>,
    ) -> Result<&mut [u32], ScratchRequestError> {
        let base_capacity = self.capacity_bytes();
        let old_region_capacity = self
            .named_u32
            .get(name.as_ref())
            .map(Vec::capacity)
            .unwrap_or(0);
        let old_bytes = old_region_capacity * core::mem::size_of::<u32>();
        let requested_capacity = old_region_capacity.max(len);
        let requested_bytes = requested_capacity * core::mem::size_of::<u32>();
        let requested_total = base_capacity - old_bytes + requested_bytes;
        if let Some(max_capacity_bytes) = max_capacity_bytes
            && requested_total > max_capacity_bytes
        {
            return Err(ScratchRequestError::CapacityLimitExceeded {
                requested_bytes: requested_total,
                max_capacity_bytes,
            });
        }
        let region = named_entry(&mut self.named_u32, name);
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
                .max(base_capacity - old_bytes + new_region_capacity * core::mem::size_of::<u32>());
        }
        Ok(region)
    }

    pub fn named_u32_histogram(
        &mut self,
        name: impl AsRef<str> + Into<String>,
        bins: usize,
    ) -> &mut [u32] {
        let histogram = self.named_u32s(JoinedName::new(name.as_ref(), "-histogram-u32"), bins);
        histogram.fill(0);
        histogram
    }

    pub fn named_u32_map(
        &mut self,
        name: impl AsRef<str> + Into<String>,
        len: usize,
    ) -> &mut [u32] {
        self.named_u32s(JoinedName::new(name.as_ref(), "-map-u32"), len)
    }

    pub fn named_label_buffer(
        &mut self,
        name: impl AsRef<str> + Into<String>,
        len: usize,
        max_label: u32,
    ) -> LabelBufferMut<'_> {
        let name = name.as_ref();
        if u16::try_from(max_label).is_ok() {
            LabelBufferMut::U16(self.named_u16s(JoinedName::new(name, "-labels-u16"), len))
        } else {
            LabelBufferMut::U32(self.named_u32s(JoinedName::new(name, "-labels-u32"), len))
        }
    }

    pub fn named_u16s(&mut self, name: impl AsRef<str> + Into<String>, len: usize) -> &mut [u16] {
        let base_capacity = self.capacity_bytes();
        let region = named_entry(&mut self.named_u16, name);
        let old_region_capacity = region.capacity();
        region.resize(len, 0);
        let new_region_capacity = region.capacity();
        if new_region_capacity > old_region_capacity {
            self.growth_events = self.growth_events.saturating_add(1);
            self.peak_capacity_bytes = self.peak_capacity_bytes.max(
                base_capacity - old_region_capacity * core::mem::size_of::<u16>()
                    + new_region_capacity * core::mem::size_of::<u16>(),
            );
        }
        region
    }

    pub fn named_u64s(&mut self, name: impl AsRef<str> + Into<String>, len: usize) -> &mut [u64] {
        let base_capacity = self.capacity_bytes();
        let region = named_entry(&mut self.named_u64, name);
        let old_region_capacity = region.capacity();
        region.resize(len, 0);
        let new_region_capacity = region.capacity();
        if new_region_capacity > old_region_capacity {
            self.growth_events = self.growth_events.saturating_add(1);
            self.peak_capacity_bytes = self.peak_capacity_bytes.max(
                base_capacity - old_region_capacity * core::mem::size_of::<u64>()
                    + new_region_capacity * core::mem::size_of::<u64>(),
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

        let values = named_entry(&mut self.named, "local-threshold-values");
        let old_values_capacity = values.capacity();
        values.resize(pixels, 0);
        let new_values_capacity = values.capacity();

        let sums = named_entry(&mut self.named_u32, "local-threshold-column-sums");
        let old_sums_capacity = sums.capacity();
        sums.resize(columns, 0);
        let new_sums_capacity = sums.capacity();

        let squared_sums = named_entry(&mut self.named_u64, "local-threshold-column-squared-sums");
        let old_squared_sums_capacity = squared_sums.capacity();
        squared_sums.resize(columns, 0);
        let new_squared_sums_capacity = squared_sums.capacity();

        let old_bytes = old_values_capacity
            + old_sums_capacity * core::mem::size_of::<u32>()
            + old_squared_sums_capacity * core::mem::size_of::<u64>();
        let new_bytes = new_values_capacity
            + new_sums_capacity * core::mem::size_of::<u32>()
            + new_squared_sums_capacity * core::mem::size_of::<u64>();
        if new_bytes > old_bytes {
            self.growth_events = self.growth_events.saturating_add(1);
        }
        self.peak_capacity_bytes = self.peak_capacity_bytes.max(before - old_bytes + new_bytes);

        (values, sums, squared_sums)
    }

    pub fn local_threshold_radius3_buffers(&mut self, columns: usize) -> (&mut [u16], &mut [u32]) {
        let before = self.capacity_bytes();

        let sums = named_entry(&mut self.named_u16, "local-threshold-radius3-column-sums");
        let old_sums_capacity = sums.capacity();
        sums.resize(columns, 0);
        let new_sums_capacity = sums.capacity();

        let squared_sums = named_entry(
            &mut self.named_u32,
            "local-threshold-radius3-column-squared-sums",
        );
        let old_squared_sums_capacity = squared_sums.capacity();
        squared_sums.resize(columns, 0);
        let new_squared_sums_capacity = squared_sums.capacity();

        let old_bytes = old_sums_capacity * core::mem::size_of::<u16>()
            + old_squared_sums_capacity * core::mem::size_of::<u32>();
        let new_bytes = new_sums_capacity * core::mem::size_of::<u16>()
            + new_squared_sums_capacity * core::mem::size_of::<u32>();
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

        let sums = named_entry(&mut self.named_u16, "local-threshold-radius3-column-sums");
        let old_sums_capacity = sums.capacity();
        sums.resize(columns, 0);
        let new_sums_capacity = sums.capacity();

        let squared_sums = named_entry(
            &mut self.named_u32,
            "local-threshold-radius3-column-squared-sums",
        );
        let old_squared_sums_capacity = squared_sums.capacity();
        squared_sums.resize(columns, 0);
        let new_squared_sums_capacity = squared_sums.capacity();

        let luma_ring = named_entry(&mut self.named, "local-threshold-radius3-luma-row-ring-u8");
        let old_luma_capacity = luma_ring.capacity();
        reserve_exact_if_needed(luma_ring, columns.saturating_mul(ring_rows));
        luma_ring.resize(columns.saturating_mul(ring_rows), 0);
        let new_luma_capacity = luma_ring.capacity();

        let luma_tags = named_entry(
            &mut self.named_usize,
            "local-threshold-radius3-luma-row-tags-usize",
        );
        let old_tags_capacity = luma_tags.capacity();
        reserve_exact_if_needed(luma_tags, ring_rows);
        luma_tags.resize(ring_rows, usize::MAX);
        luma_tags.fill(usize::MAX);
        let new_tags_capacity = luma_tags.capacity();

        let old_bytes = old_sums_capacity * core::mem::size_of::<u16>()
            + old_squared_sums_capacity * core::mem::size_of::<u32>()
            + old_luma_capacity
            + old_tags_capacity * core::mem::size_of::<usize>();
        let new_bytes = new_sums_capacity * core::mem::size_of::<u16>()
            + new_squared_sums_capacity * core::mem::size_of::<u32>()
            + new_luma_capacity
            + new_tags_capacity * core::mem::size_of::<usize>();
        if new_bytes > old_bytes {
            self.growth_events = self.growth_events.saturating_add(1);
        }
        self.peak_capacity_bytes = self.peak_capacity_bytes.max(before - old_bytes + new_bytes);

        (sums, squared_sums, luma_ring, luma_tags)
    }

    pub fn named_usizes(
        &mut self,
        name: impl AsRef<str> + Into<String>,
        len: usize,
    ) -> &mut [usize] {
        let base_capacity = self.capacity_bytes();
        let region = named_entry(&mut self.named_usize, name);
        let old_region_capacity = region.capacity();
        region.resize(len, 0);
        let new_region_capacity = region.capacity();
        if new_region_capacity > old_region_capacity {
            self.growth_events = self.growth_events.saturating_add(1);
            self.peak_capacity_bytes = self.peak_capacity_bytes.max(
                base_capacity - old_region_capacity * core::mem::size_of::<usize>()
                    + new_region_capacity * core::mem::size_of::<usize>(),
            );
        }
        region
    }

    pub fn named_u8_row_ring_with_tags(
        &mut self,
        name: impl AsRef<str> + Into<String>,
        spec: RowRingSpec,
    ) -> (&mut [u8], &mut [usize]) {
        let before = self.capacity_bytes();
        let name = name.as_ref();
        let row_len = spec.rows.saturating_mul(spec.width);

        let rows = named_entry_joined(&mut self.named, name, "-row-ring-u8");
        let old_rows_capacity = rows.capacity();
        reserve_exact_if_needed(rows, row_len);
        rows.resize(row_len, 0);
        let new_rows_capacity = rows.capacity();

        let tags = named_entry_joined(&mut self.named_usize, name, "-row-tags-usize");
        let old_tags_capacity = tags.capacity();
        reserve_exact_if_needed(tags, spec.rows);
        tags.resize(spec.rows, usize::MAX);
        tags.fill(usize::MAX);
        let new_tags_capacity = tags.capacity();

        let old_bytes = old_rows_capacity + old_tags_capacity * core::mem::size_of::<usize>();
        let new_bytes = new_rows_capacity + new_tags_capacity * core::mem::size_of::<usize>();
        if new_bytes > old_bytes {
            self.growth_events = self.growth_events.saturating_add(1);
        }
        self.peak_capacity_bytes = self.peak_capacity_bytes.max(before - old_bytes + new_bytes);

        (rows, tags)
    }

    pub fn named_i32s(&mut self, name: impl AsRef<str> + Into<String>, len: usize) -> &mut [i32] {
        let base_capacity = self.capacity_bytes();
        let region = named_entry(&mut self.named_i32, name);
        let old_region_capacity = region.capacity();
        region.resize(len, 0);
        let new_region_capacity = region.capacity();
        if new_region_capacity > old_region_capacity {
            self.growth_events = self.growth_events.saturating_add(1);
            self.peak_capacity_bytes = self.peak_capacity_bytes.max(
                base_capacity - old_region_capacity * core::mem::size_of::<i32>()
                    + new_region_capacity * core::mem::size_of::<i32>(),
            );
        }
        region
    }

    pub fn named_i64s(&mut self, name: impl AsRef<str> + Into<String>, len: usize) -> &mut [i64] {
        let base_capacity = self.capacity_bytes();
        let region = named_entry(&mut self.named_i64, name);
        let old_region_capacity = region.capacity();
        region.resize(len, 0);
        let new_region_capacity = region.capacity();
        if new_region_capacity > old_region_capacity {
            self.growth_events = self.growth_events.saturating_add(1);
            self.peak_capacity_bytes = self.peak_capacity_bytes.max(
                base_capacity - old_region_capacity * core::mem::size_of::<i64>()
                    + new_region_capacity * core::mem::size_of::<i64>(),
            );
        }
        region
    }

    pub fn named_f32s(&mut self, name: impl AsRef<str> + Into<String>, len: usize) -> &mut [f32] {
        let base_capacity = self.capacity_bytes();
        let region = named_entry(&mut self.named_f32, name);
        let old_region_capacity = region.capacity();
        region.resize(len, 0.0);
        let new_region_capacity = region.capacity();
        if new_region_capacity > old_region_capacity {
            self.growth_events = self.growth_events.saturating_add(1);
            self.peak_capacity_bytes = self.peak_capacity_bytes.max(
                base_capacity - old_region_capacity * core::mem::size_of::<f32>()
                    + new_region_capacity * core::mem::size_of::<f32>(),
            );
        }
        region
    }

    pub fn named_row_runs(&mut self, name: impl AsRef<str> + Into<String>) -> &mut Vec<RowRun> {
        let region = named_entry(&mut self.named_row_runs, name);
        region.clear();
        region
    }

    pub fn named_u32_deque(
        &mut self,
        name: impl AsRef<str> + Into<String>,
    ) -> CompactIndexDequeMut<'_> {
        let region = named_entry(&mut self.named_u32_deques, name);
        CompactIndexDequeMut::new(region)
    }

    pub fn active_frontier_u32(
        &mut self,
        name: impl AsRef<str> + Into<String>,
    ) -> ActiveFrontierMut<'_> {
        ActiveFrontierMut::new(self.named_u32_deque(name))
    }

    pub fn named_generation_marks(
        &mut self,
        name: impl AsRef<str> + Into<String>,
        len: usize,
    ) -> GenerationMarksMut<'_> {
        let before = self.capacity_bytes();
        let name = name.as_ref();

        let marks = named_entry_joined(&mut self.named_u32, name, "-generation-marks-u32");
        let old_capacity = marks.capacity();
        reserve_exact_if_needed(marks, len);
        marks.resize(len, 0);
        let new_capacity = marks.capacity();
        if new_capacity > old_capacity {
            self.growth_events = self.growth_events.saturating_add(1);
            self.peak_capacity_bytes = self.peak_capacity_bytes.max(
                before - old_capacity * core::mem::size_of::<u32>()
                    + new_capacity * core::mem::size_of::<u32>(),
            );
        }

        let generation = named_entry_joined(&mut self.named_generations, name, "-generation");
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
        name: impl AsRef<str> + Into<String>,
        elements: usize,
    ) -> Result<ScratchRequest, crate::ScratchRequestError> {
        ScratchRequest::new::<T>(owner, name, elements)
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

/// The region named `name`, created empty on first use. Existing regions are
/// found by `&str`, so steady-state calls allocate no key.
fn named_entry<T: Default>(
    map: &mut crate::types::NamedMap<T>,
    name: impl AsRef<str> + Into<String>,
) -> &mut T {
    if map.contains_key(name.as_ref()) {
        return map.get_mut(name.as_ref()).expect("region is present");
    }
    map.entry(name.into()).or_default()
}

/// [`named_entry`] for the name `{prefix}{suffix}`.
fn named_entry_joined<'a, T: Default>(
    map: &'a mut crate::types::NamedMap<T>,
    prefix: &str,
    suffix: &str,
) -> &'a mut T {
    named_entry(map, JoinedName::new(prefix, suffix))
}

/// A region name `{prefix}{suffix}` joined on the stack, so that finding an
/// existing region by it allocates nothing; names past the buffer go to
/// the heap.
struct JoinedName {
    buffer: [u8; 128],
    len: usize,
    long: Option<String>,
}

impl JoinedName {
    fn new(prefix: &str, suffix: &str) -> Self {
        let mut name = Self {
            buffer: [0; 128],
            len: prefix.len() + suffix.len(),
            long: None,
        };
        if name.len > name.buffer.len() {
            name.long = Some(format!("{prefix}{suffix}"));
        } else {
            name.buffer[..prefix.len()].copy_from_slice(prefix.as_bytes());
            name.buffer[prefix.len()..name.len].copy_from_slice(suffix.as_bytes());
        }
        name
    }
}

impl AsRef<str> for JoinedName {
    fn as_ref(&self) -> &str {
        match &self.long {
            Some(long) => long,
            None => {
                core::str::from_utf8(&self.buffer[..self.len]).expect("two joined strs are UTF-8")
            }
        }
    }
}

impl From<JoinedName> for String {
    fn from(name: JoinedName) -> Self {
        name.as_ref().to_owned()
    }
}
