//! A linked bare-metal image over the smoke library: what an application
//! adds to use Eidos without `std` is this file's allocator and panic
//! handler, nothing else. Built (not run) for the bare-metal targets, so
//! every symbol the crates need (libm, compiler builtins) resolves:
//! `cargo build -p eidos-nostd-smoke --features firmware --target thumbv7em-none-eabihf`.
//! On a hosted target (a workspace build with every feature) it is an
//! empty program.
#![cfg_attr(target_os = "none", no_std, no_main)]
// The allocator and the entry point are the application's unsafe code.
#![allow(unsafe_code)]

#[cfg(not(target_os = "none"))]
fn main() {}

#[cfg(target_os = "none")]
mod image {
    use core::alloc::{GlobalAlloc, Layout};
    use core::cell::UnsafeCell;
    use core::panic::PanicInfo;
    use core::sync::atomic::{AtomicUsize, Ordering};

    /// One smoke run allocates about 6 MB in all (4.2 MB live at its peak,
    /// measured on the host), and a bump allocator never reuses memory.
    const HEAP_BYTES: usize = 8 * 1024 * 1024;

    /// A bump allocator over a static array: enough for one smoke run.
    struct Bump {
        heap: UnsafeCell<[u8; HEAP_BYTES]>,
        next: AtomicUsize,
    }

    // SAFETY: `next` hands out disjoint ranges of `heap` (compare-and-swap), so
    // no two allocations alias; the array itself is only reached through them.
    unsafe impl Sync for Bump {}

    // SAFETY: every returned pointer is inside `heap`, aligned to the layout,
    // and never handed out twice; dealloc keeps memory (a bump allocator).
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
                    // SAFETY: `start..end` lies inside `heap` (checked above).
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

    #[panic_handler]
    fn panic(_info: &PanicInfo<'_>) -> ! {
        loop {
            core::hint::spin_loop();
        }
    }

    /// The entry point a startup routine jumps to.
    // SAFETY: one `_start` in the image; the name is the entry the linker uses.
    #[unsafe(no_mangle)]
    pub extern "C" fn _start() -> ! {
        let ok = eidos_nostd_smoke::run().is_ok_and(|digests| !digests.is_empty());
        loop {
            core::hint::black_box(ok);
            core::hint::spin_loop();
        }
    }
}
