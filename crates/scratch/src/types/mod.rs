use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::vec::Vec;

/// Named scratch regions by name. With `std`, std's `HashMap` as before;
/// without it a `BTreeMap` (no hasher needed). Only diagnostics iterate it,
/// and their order was never defined.
#[cfg(feature = "std")]
pub(crate) type NamedMap<V> = std::collections::HashMap<String, V>;
#[cfg(not(feature = "std"))]
pub(crate) type NamedMap<V> = alloc::collections::BTreeMap<String, V>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScratchDiagnostics {
    pub live_bytes: usize,
    pub capacity_bytes: usize,
    pub peak_capacity_bytes: usize,
    pub growth_events: u64,
    pub named_regions: usize,
    pub named_region_details: Vec<ScratchRegionDiagnostics>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScratchRegionDiagnostics {
    pub name: String,
    pub element_type: &'static str,
    pub live_bytes: usize,
    pub capacity_bytes: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScratchRequest {
    pub owner: String,
    pub name: String,
    pub element_type: &'static str,
    pub elements: usize,
    pub bytes: usize,
    pub alignment_bytes: usize,
}

impl ScratchRequest {
    pub fn new<T>(
        owner: impl Into<String>,
        name: impl Into<String>,
        elements: usize,
    ) -> Result<Self, ScratchRequestError> {
        let bytes = scratch_request_bytes::<T>(elements)?;
        Ok(Self {
            owner: owner.into(),
            name: name.into(),
            element_type: core::any::type_name::<T>(),
            elements,
            bytes,
            alignment_bytes: core::mem::align_of::<T>(),
        })
    }

    pub fn new_aligned<T>(
        owner: impl Into<String>,
        name: impl Into<String>,
        elements: usize,
        minimum_alignment_bytes: usize,
    ) -> Result<Self, ScratchRequestError> {
        if minimum_alignment_bytes == 0 || !minimum_alignment_bytes.is_power_of_two() {
            return Err(ScratchRequestError::InvalidAlignment {
                alignment_bytes: minimum_alignment_bytes,
            });
        }
        let bytes = scratch_request_bytes::<T>(elements)?;
        Ok(Self {
            owner: owner.into(),
            name: name.into(),
            element_type: core::any::type_name::<T>(),
            elements,
            bytes,
            alignment_bytes: core::mem::align_of::<T>().max(minimum_alignment_bytes),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScratchRequestError {
    SizeOverflow {
        elements: usize,
        element_size: usize,
    },
    InvalidAlignment {
        alignment_bytes: usize,
    },
    CapacityLimitExceeded {
        requested_bytes: usize,
        max_capacity_bytes: usize,
    },
    AllocationFailed {
        requested_bytes: usize,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScratchPolicy {
    Owned,
    Borrowed,
    Disabled,
    Capped { max_capacity_bytes: usize },
}

#[derive(Clone, Debug, Default)]
pub struct Scratch {
    pub(crate) bytes: Vec<u8>,
    pub(crate) rows: Vec<u8>,
    pub(crate) indices: Vec<usize>,
    pub(crate) stack: Vec<usize>,
    pub(crate) stack_u16: Vec<u16>,
    pub(crate) stack_u32: Vec<u32>,
    pub(crate) named: NamedMap<Vec<u8>>,
    pub(crate) named_u16: NamedMap<Vec<u16>>,
    pub(crate) named_u32: NamedMap<Vec<u32>>,
    pub(crate) named_u64: NamedMap<Vec<u64>>,
    pub(crate) named_usize: NamedMap<Vec<usize>>,
    pub(crate) named_i32: NamedMap<Vec<i32>>,
    pub(crate) named_i64: NamedMap<Vec<i64>>,
    pub(crate) named_f32: NamedMap<Vec<f32>>,
    pub(crate) named_row_runs: NamedMap<Vec<RowRun>>,
    pub(crate) named_u32_deques: NamedMap<VecDeque<u32>>,
    pub(crate) named_generations: NamedMap<u32>,
    pub(crate) peak_capacity_bytes: usize,
    pub(crate) growth_events: u64,
}

#[derive(Clone, Debug, Default)]
pub struct OperationScratch {
    pub(crate) scratch: Scratch,
}

pub struct BorrowedScratch<'a> {
    pub(crate) scratch: &'a mut Scratch,
}

pub struct BitsetFrameMut<'a> {
    width: usize,
    height: usize,
    stride_bytes: usize,
    data: &'a mut [u8],
}

impl<'a> BitsetFrameMut<'a> {
    pub(crate) fn new(width: usize, height: usize, data: &'a mut [u8]) -> Self {
        Self {
            width,
            height,
            stride_bytes: bitset_frame_stride_bytes(width),
            data,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn stride_bytes(&self) -> usize {
        self.stride_bytes
    }

    pub fn data(&self) -> &[u8] {
        self.data
    }

    pub fn data_mut(&mut self) -> &mut [u8] {
        self.data
    }

    pub fn row(&self, y: usize) -> Option<&[u8]> {
        if y >= self.height {
            return None;
        }
        let start = y.checked_mul(self.stride_bytes)?;
        self.data.get(start..start + self.stride_bytes)
    }

    pub fn row_mut(&mut self, y: usize) -> Option<&mut [u8]> {
        if y >= self.height {
            return None;
        }
        let start = y.checked_mul(self.stride_bytes)?;
        self.data.get_mut(start..start + self.stride_bytes)
    }

    pub fn clear(&mut self) {
        self.data.fill(0);
    }

    pub fn fill(&mut self) {
        self.data.fill(u8::MAX);
        if self.width == 0 {
            return;
        }
        let tail_bits = self.width & 7;
        if tail_bits == 0 {
            return;
        }
        let tail_mask = (1u8 << tail_bits) - 1;
        for y in 0..self.height {
            let tail_index = y * self.stride_bytes + self.stride_bytes - 1;
            self.data[tail_index] &= tail_mask;
        }
    }

    pub fn get(&self, x: usize, y: usize) -> Option<bool> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let index = y * self.stride_bytes + (x >> 3);
        Some((self.data[index] & (1u8 << (x & 7))) != 0)
    }

    pub fn set(&mut self, x: usize, y: usize, value: bool) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        let index = y * self.stride_bytes + (x >> 3);
        let mask = 1u8 << (x & 7);
        if value {
            self.data[index] |= mask;
        } else {
            self.data[index] &= !mask;
        }
        true
    }

    pub fn set_row_range(&mut self, y: usize, start_x: usize, end_x: usize) -> bool {
        if y >= self.height || start_x > end_x || end_x >= self.width {
            return false;
        }
        if self.width == 0 {
            return false;
        }
        let row_start = y * self.stride_bytes;
        let start_byte = start_x >> 3;
        let end_byte = end_x >> 3;
        let start_bit = start_x & 7;
        let end_bit = end_x & 7;
        if start_byte == end_byte {
            let start_mask = u8::MAX << start_bit;
            let end_mask = u8::MAX >> (7 - end_bit);
            self.data[row_start + start_byte] |= start_mask & end_mask;
            return true;
        }
        self.data[row_start + start_byte] |= u8::MAX << start_bit;
        if start_byte + 1 < end_byte {
            self.data[row_start + start_byte + 1..row_start + end_byte].fill(u8::MAX);
        }
        self.data[row_start + end_byte] |= u8::MAX >> (7 - end_bit);
        true
    }

    pub fn row_has_any_set(&self, y: usize) -> bool {
        let Some(row) = self.row(y) else {
            return false;
        };
        if self.width == 0 {
            return false;
        }
        #[cfg(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ))]
        if let Some(has_any) = crate::neon::bitset_row_has_any_set(self.width, row) {
            return has_any;
        }
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        if let Some(has_any) = crate::x86::bitset_row_has_any_set(self.width, row) {
            return has_any;
        }
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        if let Some(has_any) = crate::rvv::bitset_row_has_any_set(self.width, row) {
            return has_any;
        }
        let last = row.len() - 1;
        row[..last].iter().any(|byte| *byte != 0) || (row[last] & bitset_tail_mask(self.width)) != 0
    }

    pub fn row_all_set(&self, y: usize) -> bool {
        let Some(row) = self.row(y) else {
            return false;
        };
        if self.width == 0 {
            return false;
        }
        #[cfg(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ))]
        if let Some(all_set) = crate::neon::bitset_row_all_set(self.width, row) {
            return all_set;
        }
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        if let Some(all_set) = crate::x86::bitset_row_all_set(self.width, row) {
            return all_set;
        }
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        if let Some(all_set) = crate::rvv::bitset_row_all_set(self.width, row) {
            return all_set;
        }
        let last = row.len() - 1;
        row[..last].iter().all(|byte| *byte == u8::MAX)
            && (row[last] & bitset_tail_mask(self.width)) == bitset_tail_mask(self.width)
    }

    pub fn row_first_set(&self, y: usize) -> Option<usize> {
        let row = self.row(y)?;
        if self.width == 0 {
            return None;
        }
        #[cfg(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ))]
        if let Some(first_set) = crate::neon::bitset_row_first_set(self.width, row) {
            return first_set;
        }
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        if let Some(first_set) = crate::x86::bitset_row_first_set(self.width, row) {
            return first_set;
        }
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        if let Some(first_set) = crate::rvv::bitset_row_first_set(self.width, row) {
            return first_set;
        }
        for (byte_index, byte) in row.iter().copied().enumerate() {
            let mask = if byte_index + 1 == row.len() {
                bitset_tail_mask(self.width)
            } else {
                u8::MAX
            };
            let value = byte & mask;
            if value != 0 {
                return Some(byte_index * 8 + value.trailing_zeros() as usize);
            }
        }
        None
    }
}

pub fn bitset_frame_stride_bytes(width: usize) -> usize {
    width.saturating_add(7) / 8
}

pub fn bitset_frame_len_bytes(width: usize, height: usize) -> usize {
    bitset_frame_stride_bytes(width).saturating_mul(height)
}

fn bitset_tail_mask(width: usize) -> u8 {
    let tail_bits = width & 7;
    if tail_bits == 0 {
        u8::MAX
    } else {
        (1u8 << tail_bits) - 1
    }
}

pub enum LabelBufferMut<'a> {
    U16(&'a mut [u16]),
    U32(&'a mut [u32]),
}

impl<'a> LabelBufferMut<'a> {
    pub fn len(&self) -> usize {
        match self {
            Self::U16(labels) => labels.len(),
            Self::U32(labels) => labels.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn storage_bits(&self) -> u8 {
        match self {
            Self::U16(_) => 16,
            Self::U32(_) => 32,
        }
    }

    pub fn bytes(&self) -> usize {
        match self {
            Self::U16(labels) => core::mem::size_of_val(*labels),
            Self::U32(labels) => core::mem::size_of_val(*labels),
        }
    }

    pub fn fill(&mut self, value: u32) -> bool {
        match self {
            Self::U16(labels) => {
                let Ok(value) = u16::try_from(value) else {
                    return false;
                };
                labels.fill(value);
                true
            }
            Self::U32(labels) => {
                labels.fill(value);
                true
            }
        }
    }

    pub fn get(&self, index: usize) -> Option<u32> {
        match self {
            Self::U16(labels) => labels.get(index).map(|value| *value as u32),
            Self::U32(labels) => labels.get(index).copied(),
        }
    }

    pub fn set(&mut self, index: usize, value: u32) -> bool {
        match self {
            Self::U16(labels) => {
                let Some(label) = labels.get_mut(index) else {
                    return false;
                };
                let Ok(value) = u16::try_from(value) else {
                    return false;
                };
                *label = value;
                true
            }
            Self::U32(labels) => {
                let Some(label) = labels.get_mut(index) else {
                    return false;
                };
                *label = value;
                true
            }
        }
    }

    pub fn as_u16_mut(&mut self) -> Option<&mut [u16]> {
        match self {
            Self::U16(labels) => Some(labels),
            Self::U32(_) => None,
        }
    }

    pub fn as_u32_mut(&mut self) -> Option<&mut [u32]> {
        match self {
            Self::U16(_) => None,
            Self::U32(labels) => Some(labels),
        }
    }
}

pub struct CompactIndexDequeMut<'a> {
    queue: &'a mut VecDeque<u32>,
}

impl<'a> CompactIndexDequeMut<'a> {
    pub(crate) fn new(queue: &'a mut VecDeque<u32>) -> Self {
        queue.clear();
        Self { queue }
    }

    pub fn len(&self) -> usize {
        self.queue.len()
    }

    pub fn capacity(&self) -> usize {
        self.queue.capacity()
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }

    pub fn clear(&mut self) {
        self.queue.clear();
    }

    pub fn push_back(&mut self, value: u32) {
        self.queue.push_back(value);
    }

    pub fn push_front(&mut self, value: u32) {
        self.queue.push_front(value);
    }

    pub fn pop_front(&mut self) -> Option<u32> {
        self.queue.pop_front()
    }

    pub fn pop_back(&mut self) -> Option<u32> {
        self.queue.pop_back()
    }
}

pub struct ActiveFrontierMut<'a> {
    queue: CompactIndexDequeMut<'a>,
}

impl<'a> ActiveFrontierMut<'a> {
    pub(crate) fn new(queue: CompactIndexDequeMut<'a>) -> Self {
        Self { queue }
    }

    pub fn len(&self) -> usize {
        self.queue.len()
    }

    pub fn capacity(&self) -> usize {
        self.queue.capacity()
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }

    pub fn clear(&mut self) {
        self.queue.clear();
    }

    pub fn push_pixel_index(&mut self, index: u32) {
        self.queue.push_back(index);
    }

    pub fn push_priority_pixel_index(&mut self, index: u32) {
        self.queue.push_front(index);
    }

    pub fn pop_pixel_index(&mut self) -> Option<u32> {
        self.queue.pop_front()
    }

    pub fn pop_back_pixel_index(&mut self) -> Option<u32> {
        self.queue.pop_back()
    }
}

pub struct GenerationMarksMut<'a> {
    generation: u32,
    marks: &'a mut [u32],
}

impl<'a> GenerationMarksMut<'a> {
    pub(crate) fn new(generation: u32, marks: &'a mut [u32]) -> Self {
        Self { generation, marks }
    }

    pub fn generation(&self) -> u32 {
        self.generation
    }

    pub fn len(&self) -> usize {
        self.marks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.marks.is_empty()
    }

    pub fn is_marked(&self, index: usize) -> bool {
        self.marks
            .get(index)
            .is_some_and(|mark| *mark == self.generation)
    }

    pub fn mark(&mut self, index: usize) -> bool {
        let Some(mark) = self.marks.get_mut(index) else {
            return false;
        };
        *mark = self.generation;
        true
    }

    pub fn unmark(&mut self, index: usize) -> bool {
        let Some(mark) = self.marks.get_mut(index) else {
            return false;
        };
        if *mark == self.generation {
            *mark = 0;
        }
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowRun {
    pub y: u32,
    pub x_start: u32,
    pub x_end_exclusive: u32,
}

impl RowRun {
    pub fn new(y: u32, x_start: u32, x_end_exclusive: u32) -> Option<Self> {
        if x_start > x_end_exclusive {
            return None;
        }
        Some(Self {
            y,
            x_start,
            x_end_exclusive,
        })
    }

    pub fn len(self) -> u32 {
        self.x_end_exclusive - self.x_start
    }

    pub fn is_empty(self) -> bool {
        self.x_start == self.x_end_exclusive
    }

    pub fn contains_x(self, x: u32) -> bool {
        (self.x_start..self.x_end_exclusive).contains(&x)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowRingSpec {
    pub rows: usize,
    pub width: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyramidSpec {
    pub base_width: usize,
    pub base_height: usize,
    pub levels: usize,
}

fn scratch_request_bytes<T>(elements: usize) -> Result<usize, ScratchRequestError> {
    elements
        .checked_mul(core::mem::size_of::<T>())
        .ok_or(ScratchRequestError::SizeOverflow {
            elements,
            element_size: core::mem::size_of::<T>(),
        })
}
