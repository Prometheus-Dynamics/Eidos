//! Minimal direct-op (no-catalog) bare-metal image for MCU footprint measurement:
//! `SobelEdges` + `OtsuThreshold` + `FastDetector` + streaming `RGB565` pack.
//!
//! Deliberately avoids `eidos_nostd_smoke` (which references `catalog::operations()`)
//! so LTO dead-strips unused ops and measures real single-pipeline MCU size.
//!
//! Example:
//! `cargo build --release --target riscv32imac-unknown-none-elf -p eidos-nostd-smoke --features firmware --bin eidos-nostd-minimal`
//! `cargo build --release --target riscv32imc-unknown-none-elf -p eidos-nostd-smoke --features firmware,critical-section --bin eidos-nostd-minimal`
#![cfg_attr(target_os = "none", no_std, no_main)]
// The allocator, static frame buffers, critical-section stub, and entry point
// are the bare-metal image's unsafe code.
#![allow(unsafe_code)]

#[cfg(not(target_os = "none"))]
fn main() {}

#[cfg(target_os = "none")]
extern crate alloc;

#[cfg(target_os = "none")]
#[path = "../minimal.rs"]
mod minimal;

#[cfg(target_os = "none")]
mod image {
    use core::alloc::{GlobalAlloc, Layout};
    use core::cell::UnsafeCell;
    use core::panic::PanicInfo;

    use eidos_core::sync::{AtomicUsize, Ordering};

    use super::minimal::{self, FRAME_BYTES};

    /// Small bump heap for `FramePool` metadata, 3-row scratch rings, and FAST
    /// keypoints; frame pixels themselves live in flash (`PIXELS`) and the two
    /// static RAM buffers below.
    const HEAP_BYTES: usize = 32 * 1024;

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

    struct StaticBuf(UnsafeCell<[u8; FRAME_BYTES]>);

    // SAFETY: each static buffer is borrowed exclusively once in `_start`.
    unsafe impl Sync for StaticBuf {}

    #[global_allocator]
    static ALLOCATOR: Bump = Bump {
        heap: UnsafeCell::new([0; HEAP_BYTES]),
        next: AtomicUsize::new(0),
    };

    static EDGE_BUF: StaticBuf = StaticBuf(UnsafeCell::new([0; FRAME_BYTES]));
    static MASK_BUF: StaticBuf = StaticBuf(UnsafeCell::new([0; FRAME_BYTES]));

    /// Single-core no-op critical section stub for linking no-CAS bare-metal
    /// footprint checks (e.g. `riscv32imc-unknown-none-elf`). Real firmware
    /// links its HAL's interrupt-disabling `critical-section` implementation.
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
        // SAFETY: `_start` runs once and hands exclusive ownership of each
        // static buffer to `run_direct`.
        let edge_buf = unsafe { &mut *EDGE_BUF.0.get() };
        let mask_buf = unsafe { &mut *MASK_BUF.0.get() };
        let summary = minimal::run_direct(edge_buf, mask_buf);
        loop {
            core::hint::black_box(&summary);
            core::hint::spin_loop();
        }
    }
}
