use crate::Scratch;

pub(crate) type L2DistanceWorkBuffers<'a> = (
    &'a mut [u8],
    &'a mut [u16],
    &'a mut [u32],
    &'a mut [usize],
    &'a mut [i64],
);
pub(crate) type L2RowWorkBuffers<'a> =
    (&'a mut [u16], &'a mut [u32], &'a mut [usize], &'a mut [i64]);

impl Scratch {
    pub fn l2_distance_work_buffers(
        &mut self,
        prefix: impl Into<String>,
        pixels: usize,
        work_len: usize,
    ) -> L2DistanceWorkBuffers<'_> {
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
    ) -> L2RowWorkBuffers<'_> {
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
    ) -> L2DistanceWorkBuffers<'_> {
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
}

fn reserve_exact_if_needed<T>(buffer: &mut Vec<T>, len: usize) {
    if len > buffer.capacity() {
        buffer.reserve_exact(len - buffer.capacity());
    }
}
