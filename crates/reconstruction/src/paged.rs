//! Voxel arrays in fixed pages of whole blocks.
//!
//! A flat `Vec` doubles when it grows, and the copy into the new buffer
//! holds both at once: on a volume of a few thousand blocks that is a spike
//! of the whole volume. Pages are allocated once each, `PAGE_BLOCKS` blocks
//! at a time, and nothing is copied. A block's voxels never straddle a page,
//! so a slice of one block's run is always contiguous.

use core::ops::{Index, IndexMut, Range};

use alloc::vec::Vec;

use crate::volume::BLOCK_VOXELS;

/// Blocks per page.
pub(crate) const PAGE_BLOCKS: usize = 64;
/// Voxels per page.
const PAGE_LEN: usize = PAGE_BLOCKS * BLOCK_VOXELS;

/// A growable array of voxel values in pages.
#[derive(Clone, Debug)]
pub(crate) struct Paged<T> {
    pages: Vec<Vec<T>>,
    len: usize,
}

impl<T: Copy> Paged<T> {
    pub(crate) fn new() -> Self {
        Self {
            pages: Vec::new(),
            len: 0,
        }
    }

    /// Appends one block's worth of `value`.
    pub(crate) fn push_block(&mut self, value: T) {
        if self.len.is_multiple_of(PAGE_LEN) {
            self.pages.push(Vec::with_capacity(PAGE_LEN));
        }
        if let Some(page) = self.pages.last_mut() {
            page.extend(core::iter::repeat_n(value, BLOCK_VOXELS));
        }
        self.len += BLOCK_VOXELS;
    }

    /// Drops every page.
    pub(crate) fn clear(&mut self) {
        self.pages.clear();
        self.len = 0;
    }

    /// Bytes the pages hold.
    pub(crate) fn capacity_bytes(&self) -> usize {
        self.pages.len() * PAGE_LEN * core::mem::size_of::<T>()
    }

    /// The value at `index`, when it is held.
    pub(crate) fn get(&self, index: usize) -> Option<&T> {
        (index < self.len).then(|| &self[index])
    }
}

impl<T: Copy> Index<usize> for Paged<T> {
    type Output = T;

    #[inline]
    fn index(&self, index: usize) -> &T {
        &self.pages[index / PAGE_LEN][index % PAGE_LEN]
    }
}

impl<T: Copy> IndexMut<usize> for Paged<T> {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut T {
        &mut self.pages[index / PAGE_LEN][index % PAGE_LEN]
    }
}

impl<T: Copy> Index<Range<usize>> for Paged<T> {
    type Output = [T];

    /// A run within one block, as a slice.
    #[inline]
    fn index(&self, range: Range<usize>) -> &[T] {
        let (page, start) = (range.start / PAGE_LEN, range.start % PAGE_LEN);
        &self.pages[page][start..start + range.len()]
    }
}

impl<T: Copy> IndexMut<Range<usize>> for Paged<T> {
    #[inline]
    fn index_mut(&mut self, range: Range<usize>) -> &mut [T] {
        let (page, start) = (range.start / PAGE_LEN, range.start % PAGE_LEN);
        &mut self.pages[page][start..start + range.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_append_across_pages_and_index_back() {
        let mut values = Paged::new();
        for block in 0..(PAGE_BLOCKS + 3) {
            values.push_block(block as u16);
        }
        let total = (PAGE_BLOCKS + 3) * BLOCK_VOXELS;
        assert!(values.get(total - 1).is_some() && values.get(total).is_none());
        let last = total - BLOCK_VOXELS;
        assert_eq!(values[last], (PAGE_BLOCKS + 2) as u16);
        values[last + 5] = 7;
        assert_eq!(values[last..last + 8][5], 7);
        values.clear();
        assert!(values.get(0).is_none());
    }
}
