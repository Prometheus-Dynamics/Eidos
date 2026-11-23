//! Borrowed luma views: checks, padded rows, equivalence with the owned
//! frame path, and no allocation to wrap or read a plane.
#![allow(unsafe_code)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use crate::{
    BorrowedLuma, EidosError, FourCc, FrameLeaseCompat as _, LumaPolicy, LumaSourceKind,
    from_bytes, luma_source,
};

struct CountingAllocator;

thread_local! {
    static COUNTING: Cell<bool> = const { Cell::new(false) };
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
}

fn note_allocation() {
    let _ = COUNTING.try_with(|counting| {
        if counting.get() {
            let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
        }
    });
}

// SAFETY: every method forwards to `System` unchanged; the bookkeeping touches
// only const-initialised thread-locals.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note_allocation();
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        note_allocation();
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        note_allocation();
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

/// Heap allocation calls made by `call` on this thread.
pub(super) fn allocations_during<R>(call: impl FnOnce() -> R) -> (u64, R) {
    ALLOCATIONS.with(|count| count.set(0));
    COUNTING.with(|counting| counting.set(true));
    let result = call();
    COUNTING.with(|counting| counting.set(false));
    (ALLOCATIONS.with(Cell::get), result)
}

fn pixels(width: usize, height: usize, seed: usize) -> Vec<u8> {
    (0..width * height)
        .map(|index| (index * 37 + seed * 11) as u8)
        .collect()
}

#[test]
fn validation_refuses_what_cannot_be_read() {
    let bytes = [0u8; 64];
    // Zero sizes.
    assert!(matches!(
        BorrowedLuma::new(FourCc::GREY, &bytes, 0, 4, 8),
        Err(EidosError::InvalidFrameDescriptor { .. })
    ));
    assert!(matches!(
        BorrowedLuma::new(FourCc::GREY, &bytes, 8, 0, 8),
        Err(EidosError::InvalidFrameDescriptor { .. })
    ));
    // A stride shorter than a row (one byte per pixel).
    assert!(matches!(
        BorrowedLuma::new(FourCc::GREY, &bytes, 8, 4, 7),
        Err(EidosError::InvalidFrameDescriptor { .. })
    ));
    // Short data: the last row needs its `width` bytes, not a full stride.
    assert!(BorrowedLuma::new(FourCc::GREY, &bytes[..3 * 8 + 8], 8, 4, 8).is_ok());
    assert!(matches!(
        BorrowedLuma::new(FourCc::GREY, &bytes[..3 * 8 + 7], 8, 4, 8),
        Err(EidosError::InvalidFrameDescriptor { .. })
    ));
    // Overflowing (height - 1) * stride is refused, not wrapped.
    assert!(matches!(
        BorrowedLuma::new(FourCc::GREY, &bytes, 1, 3, usize::MAX / 2 + 1),
        Err(EidosError::InvalidFrameDescriptor { .. })
    ));
    // Formats whose luma is not one byte per pixel, or not luma at all.
    for fourcc in [FourCc::RGB3, FourCc::YUYV, FourCc::MJPG] {
        assert!(
            matches!(
                BorrowedLuma::new(fourcc, &bytes, 4, 4, 4),
                Err(EidosError::UnsupportedFormat { .. })
            ),
            "{fourcc:?}"
        );
    }
}

#[test]
fn raw_pointer_views_refuse_null_and_check_like_slices() {
    let bytes = pixels(6, 4, 1);
    // SAFETY: `bytes` is valid for reads of its length for this scope.
    let view =
        unsafe { BorrowedLuma::from_raw_parts(FourCc::R8, bytes.as_ptr(), bytes.len(), 6, 4, 6) }
            .expect("raw view");
    assert_eq!(view.row(2), Some(&bytes[12..18]));
    // SAFETY: a null pointer is refused before any read.
    let null = unsafe { BorrowedLuma::from_raw_parts(FourCc::R8, core::ptr::null(), 0, 6, 4, 6) };
    assert!(matches!(
        null,
        Err(EidosError::InvalidFrameDescriptor { .. })
    ));
    // SAFETY: as above; the length is short, which is refused.
    let short = unsafe { BorrowedLuma::from_raw_parts(FourCc::R8, bytes.as_ptr(), 20, 6, 4, 6) };
    assert!(short.is_err());
}

#[test]
fn padded_rows_read_their_pixels_and_skip_the_padding() {
    // 5 x 3 pixels, stride 8: three bytes of padding after each row, marked
    // 0xee. The last row needs no padding.
    let (width, height, stride) = (5usize, 3usize, 8usize);
    let mut plane = vec![0xeeu8; (height - 1) * stride + width];
    let pixels = pixels(width, height, 2);
    for y in 0..height {
        plane[y * stride..y * stride + width].copy_from_slice(&pixels[y * width..][..width]);
    }
    let view = BorrowedLuma::new(FourCc::GREY, &plane, width as u32, height as u32, stride)
        .expect("padded view");
    assert_eq!((view.width(), view.height(), view.stride()), (5, 3, 8));
    assert_eq!(view.kind(), LumaSourceKind::Native);
    for y in 0..height {
        assert_eq!(view.row(y), Some(&pixels[y * width..][..width]), "row {y}");
    }
    assert_eq!(view.row(height), None);
    assert_eq!(view.pixel(4, 2), Some(pixels[2 * width + 4]));
    assert_eq!(view.pixel(5, 0), None);
    assert_eq!(view.rows().count(), height);
    // The view reads the caller's bytes: no copy.
    assert_eq!(view.data().as_ptr(), plane.as_ptr());
}

#[test]
fn nv12_luma_is_the_owned_frames_luma() {
    let (width, height) = (8u32, 6u32);
    let len = (width * height + width * (height / 2)) as usize;
    let bytes: Vec<u8> = (0..len).map(|index| (index * 29 + 3) as u8).collect();
    let frame = from_bytes(FourCc::NV12, width, height, &bytes).expect("nv12 frame");
    let source = luma_source(&frame, LumaPolicy::PreferNative).expect("luma");
    assert_eq!(source.kind(), LumaSourceKind::Nv12);
    let plane = source.first_plane().expect("y plane");
    let owned_rows: Vec<&[u8]> = (0..height as usize)
        .map(|y| &plane.data()[y * plane.stride()..][..width as usize])
        .collect();

    // The view takes the Y plane of the same bytes, in place.
    let y_plane = &bytes[..(width * height) as usize];
    let view =
        BorrowedLuma::new(FourCc::NV12, y_plane, width, height, width as usize).expect("nv12 view");
    assert_eq!(view.kind(), LumaSourceKind::Nv12);
    for (y, owned) in owned_rows.iter().enumerate() {
        assert_eq!(view.row(y), Some(*owned), "row {y}");
    }
}

#[test]
fn a_row_kernel_on_the_view_matches_the_owned_path() {
    // A thresholding pass per row, the step a detector runs over a frame,
    // over a padded view and over the owned frame's plane.
    let (width, height, stride) = (13usize, 7usize, 20usize);
    let pixels = pixels(width, height, 5);
    let mut padded = vec![0x55u8; (height - 1) * stride + width];
    for y in 0..height {
        padded[y * stride..y * stride + width].copy_from_slice(&pixels[y * width..][..width]);
    }
    let owned = from_bytes(FourCc::GREY, width as u32, height as u32, &pixels).expect("owned");
    assert_eq!(owned.planes()[0].stride(), width);
    let source = luma_source(&owned, LumaPolicy::PreferNative).expect("luma");
    let plane = source.first_plane().expect("plane");
    let view = BorrowedLuma::new(FourCc::GREY, &padded, width as u32, height as u32, stride)
        .expect("view");

    let level = 128u8;
    let mut from_view = vec![0u8; width * height];
    let mut from_owned = vec![0u8; width * height];
    // The kernel reads a row as `width` bytes from its start (its `src`
    // must hold a full stride, so each row is passed on its own).
    for y in 0..height {
        crate::threshold_luma_strided_row(
            level,
            width,
            width,
            view.row(y).expect("row"),
            &mut from_view[y * width..][..width],
        );
        crate::threshold_luma_strided_row(
            level,
            width,
            width,
            &plane.data()[y * plane.stride()..][..width],
            &mut from_owned[y * width..][..width],
        );
    }
    assert_eq!(from_view, from_owned);
    let above = from_view.iter().filter(|&&value| value == 255).count();
    assert!(
        above > 0 && above < width * height,
        "the test image must split"
    );
}

#[test]
fn wrapping_and_reading_a_plane_makes_no_allocation() {
    let (width, height, stride) = (32usize, 24usize, 40usize);
    let plane = vec![0x7fu8; (height - 1) * stride + width];
    let mut out = vec![0u8; width * height];
    // Warm the thread (the first call may fault in its own state), and the
    // kernel: its first call detects the backend once (on armv7 test builds
    // that reads `EIDOS_ARMV7_NEON`, an allocation), which an earlier test
    // in the same process may or may not have done.
    let _ = BorrowedLuma::new(FourCc::GREY, &plane, width as u32, height as u32, stride);
    crate::threshold_luma_strided_row(100, stride, width, &plane[..width], &mut out[..width]);
    let (allocations, sum) = allocations_during(|| {
        let view = BorrowedLuma::new(FourCc::GREY, &plane, width as u32, height as u32, stride)
            .expect("view");
        let mut sum = 0u64;
        for (y, row) in view.rows().enumerate() {
            crate::threshold_luma_strided_row(
                100,
                view.stride(),
                width,
                row,
                &mut out[y * width..][..width],
            );
            sum += row.iter().map(|&value| u64::from(value)).sum::<u64>();
        }
        sum
    });
    assert_eq!(allocations, 0, "wrapping and reading must not allocate");
    assert_eq!(sum, (width * height) as u64 * 0x7f);
}

#[test]
fn grey_constructors_and_indexed_access() {
    // Three rows of four pixels at stride eight; the last row is not padded.
    let bytes: Vec<u8> = (0..20).collect();
    let view = BorrowedLuma::grey(&bytes, 4, 3, 8).expect("strided grey view");
    assert_eq!(view.fourcc(), FourCc::GREY);
    assert_eq!(view.line(1), &bytes[8..12]);
    assert_eq!(view.line(2), &bytes[16..20]);
    assert_eq!(view.at(2, 2), bytes[18]);
    assert!(
        BorrowedLuma::grey(&bytes, 4, 3, 3).is_err(),
        "stride below width"
    );
    assert!(
        BorrowedLuma::grey(&bytes[..19], 4, 3, 8).is_err(),
        "unpadded last row is short"
    );
    let tight = BorrowedLuma::tight_grey(&bytes[..12], 4, 3).expect("tight grey view");
    assert_eq!(tight.stride(), 4);
    assert_eq!(tight.line(2), &bytes[8..12]);
    assert!(BorrowedLuma::grey(&bytes, usize::MAX, 3, usize::MAX).is_err());
}

#[test]
fn copy_tight_packs_rows_and_reuses_the_buffer() {
    // 3 rows of 4 pixels, 6 bytes apart; the last row is not padded.
    let bytes: Vec<u8> = (0..16).collect();
    let view = BorrowedLuma::grey(&bytes, 4, 3, 6).expect("strided grey view");
    let mut out = Vec::new();
    view.copy_tight_into(&mut out);
    assert_eq!(out, [0, 1, 2, 3, 6, 7, 8, 9, 12, 13, 14, 15]);
    let tight = BorrowedLuma::tight_grey(&bytes[..12], 4, 3).expect("tight grey view");
    let (count, ()) = allocations_during(|| tight.copy_tight_into(&mut out));
    assert_eq!(count, 0, "a buffer of the size is refilled in place");
    assert_eq!(out, &bytes[..12]);
    let (count, ()) = allocations_during(|| view.copy_tight_into(&mut out));
    assert_eq!(count, 0);
    assert_eq!(out, [0, 1, 2, 3, 6, 7, 8, 9, 12, 13, 14, 15]);
}
