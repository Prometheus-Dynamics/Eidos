//! Zero-global-allocation bump arena backed by [`crate::Scratch`] implementing
//! Rust 1.100's stable [`core::alloc::Allocator`] trait (`no_std` + `alloc`).
//!
//! Algorithms can pass `&arena` directly into `alloc::vec::Vec::new_in(&arena)`
//! or `alloc::boxed::Box::new_in(val, &arena)` so temporary collections draw
//! exclusively from a pre-reserved scratch buffer with zero global heap traffic.

#![allow(unsafe_code)]

use core::alloc::{AllocError, Allocator, Layout};
use core::cell::Cell;
use core::marker::PhantomData;
use core::ptr::{self, NonNull};

/// Bump allocator borrowing a reusable byte buffer (typically from
/// [`crate::Scratch::bump_arena`]) and implementing [`core::alloc::Allocator`].
///
/// Supports O(1) bump allocation, LIFO deallocation rewind, and zero-copy
/// in-place `grow`/`shrink` for the top allocation (such as a growing
/// `Vec<T, &ScratchBumpArena<'_>>`).
pub struct ScratchBumpArena<'a> {
    base: NonNull<u8>,
    capacity: usize,
    offset: Cell<usize>,
    _marker: PhantomData<&'a mut [u8]>,
}

impl<'a> ScratchBumpArena<'a> {
    /// Creates a bump arena over a caller-owned byte slice.
    #[inline]
    pub fn from_slice(buf: &'a mut [u8]) -> Self {
        let capacity = buf.len();
        // SAFETY: a valid `&mut [u8]` always has a non-null data pointer.
        let base = unsafe { NonNull::new_unchecked(buf.as_mut_ptr()) };
        Self {
            base,
            capacity,
            offset: Cell::new(0),
            _marker: PhantomData,
        }
    }

    /// Bytes currently allocated from this arena.
    #[inline]
    pub fn used_bytes(&self) -> usize {
        self.offset.get()
    }

    /// Total backing buffer capacity in bytes.
    #[inline]
    pub fn capacity_bytes(&self) -> usize {
        self.capacity
    }

    /// Remaining unallocated bytes before alignment padding.
    #[inline]
    pub fn remaining_bytes(&self) -> usize {
        self.capacity.saturating_sub(self.offset.get())
    }

    /// Resets the bump cursor to 0. Requires `&mut self` so no live
    /// allocations borrowing `&self` can exist across the reset.
    #[inline]
    pub fn reset(&mut self) {
        self.offset.set(0);
    }

    #[inline]
    fn alloc_raw(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let size = layout.size();
        let align = layout.align();
        if size == 0 {
            let ptr = NonNull::without_provenance(
                // SAFETY: `Layout::align` is always a non-zero power of two.
                unsafe { core::num::NonZeroUsize::new_unchecked(align) },
            );
            return Ok(NonNull::slice_from_raw_parts(ptr, 0));
        }
        let base_addr = self.base.as_ptr() as usize;
        let cur = self.offset.get();
        let cur_addr = base_addr.checked_add(cur).ok_or(AllocError)?;
        let align_mask = align - 1;
        let aligned_addr = cur_addr.checked_add(align_mask).ok_or(AllocError)? & !align_mask;
        let start = aligned_addr - base_addr;
        let end = start.checked_add(size).ok_or(AllocError)?;
        if end > self.capacity {
            return Err(AllocError);
        }
        self.offset.set(end);
        // SAFETY: `start + size <= self.capacity`, staying strictly within the
        // live `'a` backing slice.
        let ptr = unsafe { NonNull::new_unchecked(self.base.as_ptr().add(start)) };
        Ok(NonNull::slice_from_raw_parts(ptr, size))
    }

    #[inline]
    fn ptr_offset(&self, ptr: NonNull<u8>) -> Option<usize> {
        let base_addr = self.base.as_ptr() as usize;
        let addr = ptr.as_ptr() as usize;
        let off = addr.checked_sub(base_addr)?;
        (off <= self.capacity).then_some(off)
    }
}

// SAFETY: Every returned pointer stays strictly inside the unique `'a` backing
// buffer, respects `layout.align()` and `layout.size()`, never aliases live
// allocations, and remains valid until deallocated or the arena is dropped/reset.
unsafe impl Allocator for ScratchBumpArena<'_> {
    #[inline]
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        self.alloc_raw(layout)
    }

    #[inline]
    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        if layout.size() == 0 {
            return;
        }
        if let Some(off) = self.ptr_offset(ptr)
            && off.saturating_add(layout.size()) == self.offset.get()
        {
            self.offset.set(off);
        }
    }

    #[inline]
    unsafe fn grow(
        &self,
        ptr: NonNull<u8>,
        old_layout: Layout,
        new_layout: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        debug_assert!(new_layout.size() >= old_layout.size());
        if old_layout.size() > 0
            && (ptr.as_ptr() as usize).is_multiple_of(new_layout.align())
            && let Some(off) = self.ptr_offset(ptr)
            && off.saturating_add(old_layout.size()) == self.offset.get()
        {
            let new_end = off.checked_add(new_layout.size()).ok_or(AllocError)?;
            if new_end <= self.capacity {
                self.offset.set(new_end);
                return Ok(NonNull::slice_from_raw_parts(ptr, new_layout.size()));
            }
            return Err(AllocError);
        }
        let new_ptr = self.alloc_raw(new_layout)?;
        if old_layout.size() > 0 {
            // SAFETY: `ptr` is valid for `old_layout.size()` bytes and `new_ptr`
            // is a freshly carved non-overlapping region of at least that size.
            unsafe {
                ptr::copy_nonoverlapping(
                    ptr.as_ptr(),
                    new_ptr.as_ptr().cast::<u8>(),
                    old_layout.size(),
                );
            }
        }
        Ok(new_ptr)
    }

    #[inline]
    unsafe fn shrink(
        &self,
        ptr: NonNull<u8>,
        old_layout: Layout,
        new_layout: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        debug_assert!(new_layout.size() <= old_layout.size());
        if new_layout.size() == 0 {
            // SAFETY: forwarded from `shrink`'s precondition.
            unsafe { self.deallocate(ptr, old_layout) };
            return self.alloc_raw(new_layout);
        }
        if (ptr.as_ptr() as usize).is_multiple_of(new_layout.align()) {
            if let Some(off) = self.ptr_offset(ptr)
                && off.saturating_add(old_layout.size()) == self.offset.get()
            {
                self.offset.set(off + new_layout.size());
            }
            return Ok(NonNull::slice_from_raw_parts(ptr, new_layout.size()));
        }
        let new_ptr = self.alloc_raw(new_layout)?;
        // SAFETY: `new_layout.size() <= old_layout.size()` and regions do not overlap.
        unsafe {
            ptr::copy_nonoverlapping(
                ptr.as_ptr(),
                new_ptr.as_ptr().cast::<u8>(),
                new_layout.size(),
            );
        }
        Ok(new_ptr)
    }
}

#[cfg(test)]
mod tests {
    use alloc::boxed::Box;
    use alloc::vec::Vec;

    use super::*;
    use crate::Scratch;

    #[test]
    fn scratch_bump_arena_backs_vec_and_box_with_lifo_and_inplace_grow() {
        let mut scratch = Scratch::new();
        let mut arena = scratch.bump_arena(1024);
        assert_eq!(arena.capacity_bytes(), 1024);
        assert_eq!(arena.used_bytes(), 0);

        {
            let mut v: Vec<u32, &ScratchBumpArena<'_>> = Vec::with_capacity_in(4, &arena);
            for i in 0..32u32 {
                v.push(i * 3);
            }
            assert_eq!(v.len(), 32);
            assert_eq!(v[31], 93);
            // In-place grow kept total arena usage tight (no leaked old slabs).
            assert!(arena.used_bytes() <= 256, "used={}", arena.used_bytes());
        }
        // LIFO rewind when `v` dropped at top of arena.
        assert_eq!(arena.used_bytes(), 0);

        #[repr(align(64))]
        struct Aligned64([u8; 64]);

        {
            let b = Box::new_in(Aligned64([7u8; 64]), &arena);
            assert_eq!((&*b as *const Aligned64 as usize) % 64, 0);
            assert_eq!(b.0[63], 7);
        }
        // Reset cleanly reclaims all space.
        arena.reset();
        assert_eq!(arena.used_bytes(), 0);

        // OOM cleanly returns Err via try_reserve without panicking.
        let mut big: Vec<u8, &ScratchBumpArena<'_>> = Vec::new_in(&arena);
        core::assert_matches!(big.try_reserve(2048), Err(_));
    }
}
