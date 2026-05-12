use std::collections::HashMap;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScratchDiagnostics {
    pub live_bytes: usize,
    pub capacity_bytes: usize,
    pub peak_capacity_bytes: usize,
    pub growth_events: u64,
    pub named_regions: usize,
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
            element_type: std::any::type_name::<T>(),
            elements,
            bytes,
            alignment_bytes: std::mem::align_of::<T>(),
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
            element_type: std::any::type_name::<T>(),
            elements,
            bytes,
            alignment_bytes: std::mem::align_of::<T>().max(minimum_alignment_bytes),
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
    pub(crate) stack_u32: Vec<u32>,
    pub(crate) named: HashMap<String, Vec<u8>>,
    pub(crate) named_u16: HashMap<String, Vec<u16>>,
    pub(crate) named_u32: HashMap<String, Vec<u32>>,
    pub(crate) named_u64: HashMap<String, Vec<u64>>,
    pub(crate) named_usize: HashMap<String, Vec<usize>>,
    pub(crate) named_i32: HashMap<String, Vec<i32>>,
    pub(crate) named_i64: HashMap<String, Vec<i64>>,
    pub(crate) named_f32: HashMap<String, Vec<f32>>,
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
        .checked_mul(std::mem::size_of::<T>())
        .ok_or(ScratchRequestError::SizeOverflow {
            elements,
            element_size: std::mem::size_of::<T>(),
        })
}
