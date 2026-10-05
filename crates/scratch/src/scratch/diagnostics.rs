#[allow(unused_imports)]
use crate::prelude::*;
use crate::{RowRun, Scratch, ScratchDiagnostics, ScratchRegionDiagnostics};

impl Scratch {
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
            + self.indices.capacity() * core::mem::size_of::<usize>()
            + self.stack.capacity() * core::mem::size_of::<usize>()
            + self.stack_u16.capacity() * core::mem::size_of::<u16>()
            + self.stack_u32.capacity() * core::mem::size_of::<u32>()
            + self.named.values().map(Vec::capacity).sum::<usize>()
            + self
                .named_u16
                .values()
                .map(|region| region.capacity() * core::mem::size_of::<u16>())
                .sum::<usize>()
            + self
                .named_u32
                .values()
                .map(|region| region.capacity() * core::mem::size_of::<u32>())
                .sum::<usize>()
            + self
                .named_u64
                .values()
                .map(|region| region.capacity() * core::mem::size_of::<u64>())
                .sum::<usize>()
            + self
                .named_usize
                .values()
                .map(|region| region.capacity() * core::mem::size_of::<usize>())
                .sum::<usize>()
            + self
                .named_i32
                .values()
                .map(|region| region.capacity() * core::mem::size_of::<i32>())
                .sum::<usize>()
            + self
                .named_i64
                .values()
                .map(|region| region.capacity() * core::mem::size_of::<i64>())
                .sum::<usize>()
            + self
                .named_f32
                .values()
                .map(|region| region.capacity() * core::mem::size_of::<f32>())
                .sum::<usize>()
            + self
                .named_row_runs
                .values()
                .map(|region| region.capacity() * core::mem::size_of::<RowRun>())
                .sum::<usize>()
            + self
                .named_u32_deques
                .values()
                .map(|region| region.capacity() * core::mem::size_of::<u32>())
                .sum::<usize>()
    }

    pub fn live_bytes(&self) -> usize {
        self.bytes.len()
            + self.rows.len()
            + self.indices.len() * core::mem::size_of::<usize>()
            + self.stack.len() * core::mem::size_of::<usize>()
            + self.stack_u16.len() * core::mem::size_of::<u16>()
            + self.stack_u32.len() * core::mem::size_of::<u32>()
            + self.named.values().map(Vec::len).sum::<usize>()
            + self
                .named_u16
                .values()
                .map(|region| region.len() * core::mem::size_of::<u16>())
                .sum::<usize>()
            + self
                .named_u32
                .values()
                .map(|region| region.len() * core::mem::size_of::<u32>())
                .sum::<usize>()
            + self
                .named_u64
                .values()
                .map(|region| region.len() * core::mem::size_of::<u64>())
                .sum::<usize>()
            + self
                .named_usize
                .values()
                .map(|region| region.len() * core::mem::size_of::<usize>())
                .sum::<usize>()
            + self
                .named_i32
                .values()
                .map(|region| region.len() * core::mem::size_of::<i32>())
                .sum::<usize>()
            + self
                .named_i64
                .values()
                .map(|region| region.len() * core::mem::size_of::<i64>())
                .sum::<usize>()
            + self
                .named_f32
                .values()
                .map(|region| region.len() * core::mem::size_of::<f32>())
                .sum::<usize>()
            + self
                .named_row_runs
                .values()
                .map(|region| region.len() * core::mem::size_of::<RowRun>())
                .sum::<usize>()
            + self
                .named_u32_deques
                .values()
                .map(|region| region.len() * core::mem::size_of::<u32>())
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

    pub(super) fn note_capacity_change(&mut self, before: usize) {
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

trait ScratchRegionBytes {
    fn live_bytes(&self) -> usize;
    fn capacity_bytes(&self) -> usize;
}

impl<T> ScratchRegionBytes for Vec<T> {
    fn live_bytes(&self) -> usize {
        self.len() * core::mem::size_of::<T>()
    }

    fn capacity_bytes(&self) -> usize {
        self.capacity() * core::mem::size_of::<T>()
    }
}

impl<T> ScratchRegionBytes for alloc::collections::VecDeque<T> {
    fn live_bytes(&self) -> usize {
        self.len() * core::mem::size_of::<T>()
    }

    fn capacity_bytes(&self) -> usize {
        self.capacity() * core::mem::size_of::<T>()
    }
}

fn push_region_details<T: ScratchRegionBytes>(
    details: &mut Vec<ScratchRegionDiagnostics>,
    regions: &crate::types::NamedMap<T>,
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
