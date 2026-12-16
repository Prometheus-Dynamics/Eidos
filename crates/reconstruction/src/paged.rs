//! Voxel arrays in fixed pages of whole blocks.
//!
//! A flat `Vec` doubles when it grows, and the copy into the new buffer
//! holds both at once: on a volume of a few thousand blocks that is a spike
//! of the whole volume. Pages are allocated once each, `PAGE_BLOCKS` blocks
//! at a time, and nothing is copied. A block's voxels never straddle a page,
//! so a slice of one block's run is always contiguous.

use core::ops::{Index, IndexMut, Range};

use alloc::vec;
use alloc::vec::Vec;

use crate::volume::BLOCK_VOXELS;

/// Blocks per page.
pub(crate) const PAGE_BLOCKS: usize = 64;
/// Voxels per page.
const PAGE_LEN: usize = PAGE_BLOCKS * BLOCK_VOXELS;

/// Values of the blocks in pages of [`PAGE_BLOCKS`] blocks. A lazy store
/// (voxels kept elsewhere, e.g. on the GPU) has pages of one block, none
/// until written: reading a missing page gives `fill`, and its pages can be
/// dropped again ([`Paged::drop_pages`]). One-block pages keep a scattered
/// read of a few blocks from making the whole volume's pages.
#[derive(Clone, Debug)]
pub(crate) struct Paged<T> {
    pages: Vec<Option<Vec<T>>>,
    len: usize,
    fill: T,
    lazy: bool,
    /// Values per page: `1 << shift`.
    shift: u32,
    /// A page of `fill`, for range reads of a missing page (lazy only).
    fill_page: Vec<T>,
    /// Where a stepped drop ([`Paged::drop_pages_step`]) is.
    drop_at: usize,
}

impl<T: Copy> Paged<T> {
    pub(crate) fn new(fill: T) -> Self {
        Self {
            pages: Vec::new(),
            len: 0,
            fill,
            lazy: false,
            shift: PAGE_LEN.trailing_zeros(),
            fill_page: Vec::new(),
            drop_at: 0,
        }
    }

    #[inline]
    fn page_len(&self) -> usize {
        1 << self.shift
    }

    /// Whether pages are made only when written (an empty store).
    pub(crate) fn set_lazy(&mut self, lazy: bool) {
        assert!(
            self.len == 0 || lazy == self.lazy,
            "set_lazy on a filled store"
        );
        self.lazy = lazy;
        self.shift = if lazy { BLOCK_VOXELS } else { PAGE_LEN }.trailing_zeros();
        self.fill_page = if lazy {
            vec![self.fill; BLOCK_VOXELS]
        } else {
            Vec::new()
        };
    }

    pub(crate) fn push_block(&mut self, value: T) {
        if self.len.is_multiple_of(self.page_len()) {
            self.pages
                .push((!self.lazy).then(|| Vec::with_capacity(PAGE_LEN)));
        }
        if let Some(Some(page)) = self.pages.last_mut() {
            page.extend(core::iter::repeat_n(value, BLOCK_VOXELS));
        }
        self.len += BLOCK_VOXELS;
    }

    /// Room for `blocks` blocks' page table without growing it.
    pub(crate) fn reserve_blocks(&mut self, blocks: usize) {
        let pages = (blocks * BLOCK_VOXELS).div_ceil(self.page_len());
        self.pages.reserve(pages.saturating_sub(self.pages.len()));
    }

    /// Drops every page (a lazy store's voxels, once read).
    pub(crate) fn drop_pages(&mut self) {
        self.pages.fill(None);
        self.drop_at = 0;
    }

    /// Drops up to `max` pages, from where the last call stopped; true once
    /// every page is dropped (a mesh's reads free thousands of one-block
    /// pages: a few milliseconds at once on the A76).
    pub(crate) fn drop_pages_step(&mut self, max: usize) -> bool {
        let mut dropped = 0;
        while self.drop_at < self.pages.len() && dropped < max {
            if self.pages[self.drop_at].take().is_some() {
                dropped += 1;
            }
            self.drop_at += 1;
        }
        if self.drop_at >= self.pages.len() {
            self.drop_at = 0;
            return true;
        }
        false
    }

    pub(crate) fn clear(&mut self) {
        self.pages.clear();
        self.len = 0;
    }

    pub(crate) fn capacity_bytes(&self) -> usize {
        self.pages.iter().flatten().count() * self.page_len() * core::mem::size_of::<T>()
            + self.fill_page.capacity() * core::mem::size_of::<T>()
    }

    #[cfg(feature = "rayon")]
    #[inline]
    pub(crate) fn is_lazy(&self) -> bool {
        self.lazy
    }

    #[cfg(feature = "rayon")]
    #[inline]
    pub(crate) fn page_count(&self) -> usize {
        self.pages.len()
    }

    #[cfg(feature = "rayon")]
    #[inline]
    pub(crate) fn pages_mut(&mut self) -> &mut [Option<Vec<T>>] {
        &mut self.pages
    }

    pub(crate) fn get(&self, index: usize) -> Option<&T> {
        (index < self.len).then(|| &self[index])
    }

    /// The `BLOCK_VOXELS` values of `block` as a contiguous slice.
    #[inline]
    pub(crate) fn block_slice(&self, block: usize) -> &[T] {
        let base = block * BLOCK_VOXELS;
        let page = base >> self.shift;
        let start = base & (self.page_len() - 1);
        match &self.pages[page] {
            Some(p) => &p[start..start + BLOCK_VOXELS],
            None => &self.fill_page[..BLOCK_VOXELS],
        }
    }

    /// Mutable contiguous slice of `BLOCK_VOXELS` values of `block`.
    #[inline]
    pub(crate) fn block_slice_mut(&mut self, block: usize) -> &mut [T] {
        let base = block * BLOCK_VOXELS;
        let page = base >> self.shift;
        let start = base & (self.page_len() - 1);
        &mut self.page_mut(page)[start..start + BLOCK_VOXELS]
    }

    /// Page `page`, made when missing (filled to the store's length).
    fn page_mut(&mut self, page: usize) -> &mut Vec<T> {
        let len = (self.len - (page << self.shift)).min(self.page_len());
        let fill = self.fill;
        self.pages[page].get_or_insert_with(|| vec![fill; len])
    }
}

impl<T: Copy> Index<usize> for Paged<T> {
    type Output = T;

    #[inline]
    fn index(&self, index: usize) -> &T {
        match &self.pages[index >> self.shift] {
            Some(page) => &page[index & (self.page_len() - 1)],
            None => &self.fill,
        }
    }
}

impl<T: Copy> IndexMut<usize> for Paged<T> {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut T {
        let (page, at) = (index >> self.shift, index & (self.page_len() - 1));
        &mut self.page_mut(page)[at]
    }
}

impl<T: Copy> Index<Range<usize>> for Paged<T> {
    type Output = [T];

    #[inline]
    fn index(&self, range: Range<usize>) -> &[T] {
        let (page, start) = (
            range.start >> self.shift,
            range.start & (self.page_len() - 1),
        );
        match &self.pages[page] {
            Some(p) => &p[start..start + range.len()],
            None => &self.fill_page[start..start + range.len()],
        }
    }
}

impl<T: Copy> IndexMut<Range<usize>> for Paged<T> {
    #[inline]
    fn index_mut(&mut self, range: Range<usize>) -> &mut [T] {
        let (page, start) = (
            range.start >> self.shift,
            range.start & (self.page_len() - 1),
        );
        &mut self.page_mut(page)[start..start + range.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lazy_store_reads_its_fill_until_written_and_after_a_drop() {
        let mut values = Paged::new(7u16);
        values.set_lazy(true);
        for _ in 0..(PAGE_BLOCKS + 3) {
            values.push_block(0);
        }
        let fill = BLOCK_VOXELS * 2;
        assert_eq!(values.capacity_bytes(), fill);
        assert_eq!(values[5], 7);
        assert_eq!(&values[PAGE_LEN..PAGE_LEN + 3], &[7, 7, 7]);
        values[PAGE_LEN + 1] = 3;
        assert_eq!(values[PAGE_LEN + 1], 3);
        assert_eq!(values[PAGE_LEN], 7);
        // One block's page made, no more.
        assert_eq!(values.capacity_bytes(), fill + BLOCK_VOXELS * 2);
        values.drop_pages();
        assert_eq!(values[PAGE_LEN + 1], 7);
        assert_eq!(values.capacity_bytes(), fill);
    }

    #[test]
    fn blocks_append_across_pages_and_index_back() {
        let mut values = Paged::new(0u16);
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
