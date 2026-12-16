//! Bare-metal footprint image for the real `no_std` fiducial detector stack:
//! `ArucoDetector` (`Aruco4x4_50`) + `TrackedTagDetector` (`AprilTag36h11`).
//!
//! Example:
//! `cargo build --release --target riscv32imac-unknown-none-elf -p eidos-nostd-smoke --features firmware --bin eidos-nostd-aruco`
//! `cargo build --profile release-size --target riscv32imac-unknown-none-elf -p eidos-nostd-smoke --features firmware --bin eidos-nostd-aruco`
#![cfg_attr(target_os = "none", no_std, no_main)]
// The bump allocator, critical-section stub, and entry point are the
// bare-metal image's unsafe code.
#![allow(unsafe_code)]

#[cfg(not(target_os = "none"))]
fn main() {}

#[cfg(target_os = "none")]
extern crate alloc;

#[cfg(target_os = "none")]
#[path = "../aruco_smoke.rs"]
mod aruco_smoke;

#[cfg(target_os = "none")]
mod image {
    use core::alloc::{GlobalAlloc, Layout};
    use core::cell::UnsafeCell;
    use core::panic::PanicInfo;

    use eidos_core::sync::{AtomicUsize, Ordering};

    use super::aruco_smoke;

    /// Bump heap for the footprint binary; real firmware uses a freeing heap
    /// allocator (e.g. `esp-alloc` in internal SRAM / PSRAM).
    const HEAP_BYTES: usize = 512 * 1024;

    struct Bump {
        heap: UnsafeCell<[u8; HEAP_BYTES]>,
        next: AtomicUsize,
    }

    // SAFETY: single-core bare-metal footprint image; `next` hands out disjoint
    // ranges of `heap` via atomic compare-exchange.
    unsafe impl Sync for Bump {}

    // SAFETY: returned pointers stay inside `heap`, satisfy `layout.align()`,
    // and never overlap; dealloc is a no-op in a bump allocator.
    unsafe impl GlobalAlloc for Bump {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let base = self.heap.get() as usize;
            let mut current = self.next.load(Ordering::Relaxed);
            loop {
                let start = (base + current).next_multiple_of(layout.align()) - base;
                let Some(end) = start.checked_add(layout.size()) else {
                    return core::ptr::null_mut();
                };
                if end > HEAP_BYTES {
                    return core::ptr::null_mut();
                }
                match self.next.compare_exchange_weak(
                    current,
                    end,
                    Ordering::Relaxed,
                    Ordering::Relaxed,
                ) {
                    // SAFETY: `start..end` lies within `heap`.
                    Ok(_) => return unsafe { self.heap.get().cast::<u8>().add(start) },
                    Err(seen) => current = seen,
                }
            }
        }

        unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {}
    }

    #[global_allocator]
    static ALLOCATOR: Bump = Bump {
        heap: UnsafeCell::new([0; HEAP_BYTES]),
        next: AtomicUsize::new(0),
    };

    #[cfg(feature = "critical-section")]
    #[unsafe(no_mangle)]
    pub extern "C" fn _critical_section_1_0_acquire() -> bool {
        false
    }

    #[cfg(feature = "critical-section")]
    #[unsafe(no_mangle)]
    pub extern "C" fn _critical_section_1_0_release(_token: bool) {}

    #[panic_handler]
    fn panic(_info: &PanicInfo<'_>) -> ! {
        loop {
            core::hint::spin_loop();
        }
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn _start() -> ! {
        let summary = aruco_smoke::run_aruco_smoke();
        loop {
            core::hint::black_box(&summary);
            core::hint::spin_loop();
        }
    }
}
