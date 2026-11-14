//! Guard-page harness for the NEON and x86 row threshold kernels.
//!
//! Every buffer a row kernel reads or writes ends exactly where a `PROT_NONE`
//! page begins, so a vector load or store past the end of the slice faults
//! instead of reading neighbouring memory. `row_kernels_stay_inside_guarded_buffers`
//! sweeps every public row wrapper over widths 1..=300 (plus the 640 and 1280
//! rows) with both strides, both polarities and several offsets.
//!
//! `row_kernels_output_digest_dump` runs the same cases on plain `Vec` buffers
//! and writes one digest line per case to `$EIDOS_ROW_DUMP`. Diffing that file
//! before and after a change shows whether its outputs are byte-identical.
//!
//! Set `EIDOS_ROW_GUARD_TRACE=1` to print each case before it runs; after a
//! fault, the last line names the kernel and the case that read past the end.
#![allow(unsafe_code)]
#![allow(clippy::print_stderr)]

use crate::ThresholdPolarity;
use crate::types::CompactRunImage;
use core::mem::{size_of, size_of_val};
use core::slice;

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// A buffer whose last byte ends at the start of a `PROT_NONE` page.
struct Guarded<T> {
    map: *mut libc::c_void,
    map_len: usize,
    start: *mut T,
    len: usize,
}

impl<T: Copy> Guarded<T> {
    fn new(len: usize) -> Self {
        // SAFETY: `sysconf` has no preconditions.
        let page = usize::try_from(unsafe { libc::sysconf(libc::_SC_PAGESIZE) })
            .expect("page size is positive");
        let bytes = len * size_of::<T>();
        let data_pages = bytes.div_ceil(page).max(1);
        let map_len = (data_pages + 1) * page;
        // SAFETY: a fresh anonymous private mapping; its result is checked.
        let map = unsafe {
            libc::mmap(
                core::ptr::null_mut(),
                map_len,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            )
        };
        assert!(map != libc::MAP_FAILED, "mmap failed");
        let guard = map.cast::<u8>().wrapping_add(data_pages * page);
        // SAFETY: `guard` is page-aligned and lies inside the mapping, which
        // is `map_len` bytes long, so the page is ours to protect.
        let rc = unsafe { libc::mprotect(guard.cast(), page, libc::PROT_NONE) };
        assert_eq!(rc, 0, "mprotect failed");
        // SAFETY: `bytes` lies before the guard page inside the mapping, and
        // `guard` is page-aligned, so the start is aligned for `T`.
        let start = unsafe { guard.sub(bytes) }.cast::<T>();
        Self {
            map,
            map_len,
            start,
            len,
        }
    }
}

impl<T> Drop for Guarded<T> {
    fn drop(&mut self) {
        // SAFETY: unmaps exactly the mapping `new` created.
        unsafe {
            libc::munmap(self.map, self.map_len);
        }
    }
}

/// Column sums that hold the `sub` value each pixel is about to lose, as a
/// sliding window's sums do. The add/sub kernels subtract that value, so
/// unrelated sums would wrap, a state the real callers never reach.
fn consistent_column_sums(
    mode: Mode,
    width: usize,
    sub: &[u8],
    stride: usize,
    r: &mut Rng,
) -> Buf<u16> {
    let mut cs = Buf::new(mode, width, || 0u16);
    for (x, value) in cs.slice_mut().iter_mut().enumerate() {
        *value = u16::from(sub[x * stride]) + (r.next() % 2550) as u16;
    }
    cs
}

/// A row buffer: guard-paged in `Guard` mode, a plain `Vec` in `Dump` mode.
enum Buf<T> {
    Guard(Guarded<T>),
    Plain(Vec<T>),
}

impl<T: Copy + Default> Buf<T> {
    fn new(mode: Mode, len: usize, mut make: impl FnMut() -> T) -> Self {
        let mut buf = match mode {
            Mode::Guard => Self::Guard(Guarded::new(len)),
            Mode::Dump => Self::Plain(vec![T::default(); len]),
        };
        for value in buf.slice_mut() {
            *value = make();
        }
        buf
    }

    fn slice(&self) -> &[T] {
        match self {
            // SAFETY: `start..start + len` is inside the read-write pages
            // `Guarded::new` mapped, and the buffer owns them.
            Self::Guard(g) => unsafe { slice::from_raw_parts(g.start, g.len) },
            Self::Plain(v) => v,
        }
    }

    fn slice_mut(&mut self) -> &mut [T] {
        match self {
            // SAFETY: as in `slice`, and `&mut self` makes the access unique.
            Self::Guard(g) => unsafe { slice::from_raw_parts_mut(g.start, g.len) },
            Self::Plain(v) => v,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    Guard,
    Dump,
}

#[derive(Clone, Copy, Debug)]
struct Case {
    width: usize,
    stride: usize,
    polarity: ThresholdPolarity,
    offset: i16,
}

fn cases() -> Vec<Case> {
    const OFFSETS: [i16; 5] = [0, 4, 8, 9, 10];
    let widths = (1..=300usize).chain([639, 640, 641, 1279, 1280, 1281]);
    let mut out = Vec::new();
    for width in widths {
        for stride in [1, 2] {
            for polarity in [ThresholdPolarity::Binary, ThresholdPolarity::BinaryInv] {
                for offset in OFFSETS {
                    out.push(Case {
                        width,
                        stride,
                        polarity,
                        offset,
                    });
                }
            }
        }
    }
    out
}

/// Deterministic xorshift stream, seeded per kernel and case, so both modes see
/// identical input rows.
struct Rng(u64);

impl Rng {
    fn for_case(kernel: &str, c: &Case) -> Self {
        let mut h = fnv_bytes(FNV_OFFSET, kernel.as_bytes());
        for word in [
            c.width as u64,
            c.stride as u64,
            u64::from(c.polarity == ThresholdPolarity::BinaryInv),
            c.offset as u64,
        ] {
            h = fnv_bytes(h, &word.to_le_bytes());
        }
        Self(h | 1)
    }

    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn byte(&mut self) -> u8 {
        (self.next() >> 24) as u8
    }

    /// A column sum of up to seven 8-bit rows.
    fn column_sum(&mut self) -> u16 {
        (self.next() % 1800) as u16
    }

    fn squared_sum(&mut self) -> u32 {
        (self.next() % 300_000) as u32
    }

    fn word(&mut self) -> u64 {
        self.next()
    }
}

fn fnv_bytes(mut h: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        h = (h ^ u64::from(b)).wrapping_mul(FNV_PRIME);
    }
    h
}

fn fnv<T: Copy>(h: u64, values: &[T]) -> u64 {
    // SAFETY: `values` is `size_of_val(values)` initialised bytes of plain
    // integers with no padding, read only.
    let bytes = unsafe { slice::from_raw_parts(values.as_ptr().cast::<u8>(), size_of_val(values)) };
    fnv_bytes(h, bytes)
}

fn fnv_debug(h: u64, value: &impl core::fmt::Debug) -> u64 {
    fnv_bytes(h, format!("{value:?}").as_bytes())
}

/// Runs `body` over every case. `body` returns the wrapper's result and a
/// digest of everything the call wrote.
///
/// `Dump` mode runs the cases in-process. `Guard` mode runs them in a forked
/// child: a fault ends the child, and the parent records the case, then starts
/// a new child from the next case.
fn drive(
    lines: &mut Vec<String>,
    mode: Mode,
    kernel: &str,
    mut body: impl FnMut(Mode, &Case, &mut Rng) -> (usize, u64),
) {
    let all = cases();
    match mode {
        Mode::Guard => guarded_sweep(lines, kernel, &all, &mut body),
        Mode::Dump => dump_sweep(lines, kernel, &all, &mut body),
    }
}

/// Slots in the shared progress block: `[current, panic_count, panic_0, ...]`.
const PANIC_SLOTS: usize = 1024;

/// Guard-mode sweep of one kernel. The child writes the index of the case it is
/// running into shared memory before each case, so after a fault the parent
/// knows which case faulted.
fn guarded_sweep(
    lines: &mut Vec<String>,
    kernel: &str,
    all: &[Case],
    body: &mut impl FnMut(Mode, &Case, &mut Rng) -> (usize, u64),
) {
    let trace = std::env::var_os("EIDOS_ROW_GUARD_TRACE").is_some();
    let slots_len = 2 + PANIC_SLOTS;
    // SAFETY: a fresh shared anonymous mapping, checked below; parent and
    // children read and write it as `usize` slots.
    let shared = unsafe {
        libc::mmap(
            core::ptr::null_mut(),
            slots_len * size_of::<usize>(),
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_SHARED | libc::MAP_ANONYMOUS,
            -1,
            0,
        )
    };
    assert!(shared != libc::MAP_FAILED, "mmap failed");
    let slots = shared.cast::<usize>();
    let mut start = 0usize;
    while start < all.len() {
        // SAFETY: `slots` is the mapping above, `slots_len` slots long.
        unsafe {
            *slots.add(1) = 0;
        }
        // SAFETY: fork; the child only runs kernel cases and leaves through `_exit`.
        let pid = unsafe { libc::fork() };
        assert!(pid >= 0, "fork failed");
        if pid == 0 {
            let no_core = libc::rlimit {
                rlim_cur: 0,
                rlim_max: 0,
            };
            // SAFETY: plain syscall with a valid limit struct.
            unsafe {
                libc::setrlimit(libc::RLIMIT_CORE, &no_core);
            }
            for (index, c) in all.iter().enumerate().skip(start) {
                // SAFETY: slot 0 is in the shared mapping.
                unsafe {
                    *slots = index;
                }
                if trace {
                    eprintln!("row-guard {kernel} {c:?}");
                }
                let mut rng = Rng::for_case(kernel, c);
                let ran = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
                    body(Mode::Guard, c, &mut rng);
                }));
                if ran.is_err() {
                    // SAFETY: slots 1 and 2.. are in the shared mapping.
                    unsafe {
                        let count = *slots.add(1);
                        if count < PANIC_SLOTS {
                            *slots.add(2 + count) = index;
                        }
                        *slots.add(1) = count + 1;
                    }
                }
            }
            // SAFETY: ends the child without running the parent's destructors.
            unsafe { libc::_exit(0) }
        }
        let mut status = 0;
        // SAFETY: `pid` is our child; `status` is a valid out-pointer.
        unsafe {
            libc::waitpid(pid, &mut status, 0);
        }
        // SAFETY: the child has exited, so the slots are no longer written.
        let (current, panics) = unsafe { (*slots, *slots.add(1)) };
        for k in 0..panics.min(PANIC_SLOTS) {
            // SAFETY: as above, the slot index is below `PANIC_SLOTS`.
            let index = unsafe { *slots.add(2 + k) };
            lines.push(format!("PANIC {kernel} {:?}", all[index]));
        }
        if libc::WIFSIGNALED(status) {
            let c = &all[current];
            lines.push(format!(
                "FAULT {kernel} w={} s={} p={:?} o={} signal={}",
                c.width,
                c.stride,
                c.polarity,
                c.offset,
                libc::WTERMSIG(status)
            ));
            // Cases are ordered by width, so skip the rest of this width: one
            // fault per kernel and width is enough to find the over-read.
            let width = all[current].width;
            start = all[current..]
                .iter()
                .position(|c| c.width != width)
                .map_or(all.len(), |k| current + k);
        } else {
            break;
        }
    }
    // SAFETY: unmaps exactly the mapping made above.
    unsafe {
        libc::munmap(shared, slots_len * size_of::<usize>());
    }
}

/// One case's result in the dump sweep's shared memory.
#[repr(C)]
#[derive(Clone, Copy)]
struct DumpSlot {
    /// `SLOT_DIGEST`, `SLOT_PANIC` or `SLOT_FAULT`; zero (`0`) when the case has not run.
    state: usize,
    ret: usize,
    digest: u64,
}

const SLOT_DIGEST: usize = 1;
const SLOT_PANIC: usize = 2;
const SLOT_FAULT: usize = 3;

/// Dump-mode sweep of one kernel, on plain `Vec` buffers. Each child runs
/// cases in order and records every result in shared memory before the next,
/// so a case that faults ends only its child: the parent marks that case
/// `FAULT`, then starts a new child at the case after it. A kernel that
/// faults therefore still yields a digest for every case that did not.
fn dump_sweep(
    lines: &mut Vec<String>,
    kernel: &str,
    all: &[Case],
    body: &mut impl FnMut(Mode, &Case, &mut Rng) -> (usize, u64),
) {
    let words = size_of::<usize>();
    let bytes = words + all.len() * size_of::<DumpSlot>();
    // SAFETY: a fresh shared anonymous mapping, checked below; parent and
    // children read and write it as the `current` word followed by slots.
    let shared = unsafe {
        libc::mmap(
            core::ptr::null_mut(),
            bytes,
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_SHARED | libc::MAP_ANONYMOUS,
            -1,
            0,
        )
    };
    assert!(shared != libc::MAP_FAILED, "mmap failed");
    let current = shared.cast::<usize>();
    // SAFETY: the mapping holds `bytes` bytes, and the slots follow the word.
    let slots = unsafe { shared.cast::<u8>().add(words).cast::<DumpSlot>() };
    // SAFETY: `all.len()` zeroed slots lie inside the mapping; zero means not run.
    unsafe {
        core::ptr::write_bytes(slots, 0, all.len());
    }
    let mut start = 0usize;
    while start < all.len() {
        // SAFETY: fork; the child only runs kernel cases and leaves through `_exit`.
        let pid = unsafe { libc::fork() };
        assert!(pid >= 0, "fork failed");
        if pid == 0 {
            let no_core = libc::rlimit {
                rlim_cur: 0,
                rlim_max: 0,
            };
            // SAFETY: plain syscall with a valid limit struct.
            unsafe {
                libc::setrlimit(libc::RLIMIT_CORE, &no_core);
            }
            for (index, c) in all.iter().enumerate().skip(start) {
                // SAFETY: `current` is the first word of the mapping.
                unsafe {
                    *current = index;
                }
                let mut rng = Rng::for_case(kernel, c);
                let ran = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
                    body(Mode::Dump, c, &mut rng)
                }));
                let slot = match ran {
                    Ok((ret, digest)) => DumpSlot {
                        state: SLOT_DIGEST,
                        ret,
                        digest,
                    },
                    Err(_) => DumpSlot {
                        state: SLOT_PANIC,
                        ret: 0,
                        digest: 0,
                    },
                };
                // SAFETY: `index < all.len()`, so the slot is inside the mapping.
                unsafe {
                    *slots.add(index) = slot;
                }
            }
            // SAFETY: ends the child without running the parent's destructors.
            unsafe { libc::_exit(0) }
        }
        let mut status = 0;
        // SAFETY: `pid` is our child; `status` is a valid out-pointer.
        unsafe {
            libc::waitpid(pid, &mut status, 0);
        }
        if !libc::WIFSIGNALED(status) {
            break;
        }
        // SAFETY: the child has exited, so the word is no longer written.
        let index = unsafe { *current };
        // SAFETY: `index` is the case the child was running, below `all.len()`.
        unsafe {
            *slots.add(index) = DumpSlot {
                state: SLOT_FAULT,
                ret: libc::WTERMSIG(status) as usize,
                digest: 0,
            };
        }
        start = index + 1;
    }
    for (index, c) in all.iter().enumerate() {
        // SAFETY: the children have exited, and `index < all.len()`.
        let slot = unsafe { *slots.add(index) };
        match slot.state {
            SLOT_DIGEST => lines.push(format!(
                "{kernel} w={} s={} p={:?} o={} ret={} h={:016x}",
                c.width, c.stride, c.polarity, c.offset, slot.ret, slot.digest
            )),
            SLOT_PANIC => lines.push(format!("PANIC {kernel} {c:?}")),
            SLOT_FAULT => lines.push(format!(
                "FAULT {kernel} w={} s={} p={:?} o={} signal={}",
                c.width, c.stride, c.polarity, c.offset, slot.ret
            )),
            _ => {}
        }
    }
    // SAFETY: unmaps exactly the mapping made above.
    unsafe {
        libc::munmap(shared, bytes);
    }
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
mod neon_sweep {
    use super::super::neon::*;
    use super::*;
    use crate::types::BinaryRun;

    fn box_radius<const R: usize>(mode: Mode, lines: &mut Vec<String>) {
        drive(lines, mode, &format!("box_compact_r{R}"), |m, c, r| {
            let src = Buf::new(m, c.width * c.stride, || r.byte());
            let cs = Buf::new(m, c.width, || r.column_sum());
            let mut rs = usize::MAX;
            let mut img = CompactRunImage::new(c.width as u32, 1);
            let ret = adaptive_mean_box_offset_threshold_row_compact_runs_shrn_u16::<R>(
                src.slice(),
                c.stride,
                cs.slice(),
                c.width,
                c.offset,
                c.polarity,
                &mut rs,
                &mut img,
            );
            (ret, fnv_debug(fnv_debug(FNV_OFFSET, &img), &rs))
        });
        drive(lines, mode, &format!("box_bitmask_r{R}"), |m, c, r| {
            let src = Buf::new(m, c.width * c.stride, || r.byte());
            let cs = Buf::new(m, c.width, || r.column_sum());
            let mut words = Buf::new(m, c.width.div_ceil(64), || r.word());
            let ret = adaptive_mean_box_offset_threshold_row_bitmask_shrn_u16::<R>(
                src.slice(),
                c.stride,
                cs.slice(),
                c.width,
                c.offset,
                c.polarity,
                words.slice_mut(),
            );
            (ret, fnv(FNV_OFFSET, words.slice()))
        });
        drive(lines, mode, &format!("box_mask_r{R}"), |m, c, r| {
            let src = Buf::new(m, c.width * c.stride, || r.byte());
            let cs = Buf::new(m, c.width, || r.column_sum());
            let mut mask = Buf::new(m, c.width, || 0u8);
            let mut rs = usize::MAX;
            let mut img = CompactRunImage::new(c.width as u32, 1);
            let ret = adaptive_mean_box_offset_threshold_row_compact_runs_mask_shrn_u16::<R>(
                src.slice(),
                c.stride,
                cs.slice(),
                c.width,
                c.offset,
                c.polarity,
                &mut rs,
                &mut img,
                mask.slice_mut(),
            );
            (ret, fnv(fnv_debug(FNV_OFFSET, &img), mask.slice()))
        });
        drive(lines, mode, &format!("box_add_sub_r{R}"), |m, c, r| {
            let src = Buf::new(m, c.width * c.stride, || r.byte());
            let add = Buf::new(m, c.width, || r.byte());
            let sub = Buf::new(m, c.width, || r.byte());
            let mut cs = consistent_column_sums(m, c.width, sub.slice(), 1, r);
            let mut rs = usize::MAX;
            let mut img = CompactRunImage::new(c.width as u32, 1);
            let ret = adaptive_mean_box_add_sub_threshold_row_compact_runs_shrn_u16::<R>(
                src.slice(),
                add.slice(),
                sub.slice(),
                c.stride,
                cs.slice_mut(),
                c.width,
                c.offset,
                c.polarity,
                &mut rs,
                &mut img,
            );
            (ret, fnv(fnv_debug(FNV_OFFSET, &img), cs.slice()))
        });
    }

    fn large_box_radius<const R: usize>(mode: Mode, lines: &mut Vec<String>) {
        drive(
            lines,
            mode,
            &format!("large_box_compact_r{R}"),
            |m, c, r| {
                let src = Buf::new(m, c.width * c.stride, || r.byte());
                let cs = Buf::new(m, c.width, || r.column_sum());
                let mut rs = usize::MAX;
                let mut img = CompactRunImage::new(c.width as u32, 1);
                let vertical = 1 + (c.offset as u32 % 3);
                let ret = adaptive_mean_large_box_offset_threshold_row_compact_runs_u16::<R>(
                    src.slice(),
                    c.stride,
                    cs.slice(),
                    c.width,
                    c.offset,
                    c.polarity,
                    &mut rs,
                    &mut img,
                    vertical,
                );
                (ret, fnv_debug(FNV_OFFSET, &img))
            },
        );
    }

    pub(super) fn run(mode: Mode, lines: &mut Vec<String>) {
        drive(lines, mode, "add_u8_to_u16_row", |m, c, r| {
            let src = Buf::new(m, c.width * c.stride, || r.byte());
            let mut cs = Buf::new(m, c.width, || r.column_sum());
            let ret = add_u8_to_u16_row(src.slice(), c.stride, cs.slice_mut());
            (ret, fnv(FNV_OFFSET, cs.slice()))
        });
        drive(lines, mode, "subtract_u8_from_u16_row", |m, c, r| {
            let src = Buf::new(m, c.width * c.stride, || r.byte());
            let mut cs = Buf::new(m, c.width, || r.column_sum());
            let ret = subtract_u8_from_u16_row(src.slice(), c.stride, cs.slice_mut());
            (ret, fnv(FNV_OFFSET, cs.slice()))
        });
        drive(lines, mode, "add_sub_u8_rows_to_u16_row", |m, c, r| {
            let add = Buf::new(m, c.width * c.stride, || r.byte());
            let sub = Buf::new(m, c.width * c.stride, || r.byte());
            let mut cs = consistent_column_sums(m, c.width, sub.slice(), c.stride, r);
            let ret =
                add_sub_u8_rows_to_u16_row(add.slice(), sub.slice(), c.stride, cs.slice_mut());
            (ret, fnv(FNV_OFFSET, cs.slice()))
        });
        drive(lines, mode, "gaussian_radius3_vertical_u16", |m, c, r| {
            let rows: Vec<Buf<u8>> = (0..7).map(|_| Buf::new(m, c.width, || r.byte())).collect();
            let mut cs = Buf::new(m, c.width, || r.column_sum());
            let refs: [&[u8]; 7] = core::array::from_fn(|i| rows[i].slice());
            let ret = gaussian_radius3_vertical_u16(refs, cs.slice_mut(), c.width);
            (ret, fnv(FNV_OFFSET, cs.slice()))
        });
        drive(lines, mode, "add_local_stats_radius3_row", |m, c, r| {
            let src = Buf::new(m, c.width * c.stride, || r.byte());
            let mut cs = Buf::new(m, c.width, || r.column_sum());
            let mut sq = Buf::new(m, c.width, || r.squared_sum());
            let ret = add_local_stats_radius3_row(
                src.slice(),
                c.stride,
                cs.slice_mut(),
                sq.slice_mut(),
                c.width,
            );
            (ret, fnv(fnv(FNV_OFFSET, cs.slice()), sq.slice()))
        });
        drive(
            lines,
            mode,
            "subtract_local_stats_radius3_row",
            |m, c, r| {
                let src = Buf::new(m, c.width * c.stride, || r.byte());
                let mut cs = Buf::new(m, c.width, || r.column_sum());
                let mut sq = Buf::new(m, c.width, || r.squared_sum());
                let ret = subtract_local_stats_radius3_row(
                    src.slice(),
                    c.stride,
                    cs.slice_mut(),
                    sq.slice_mut(),
                    c.width,
                );
                (ret, fnv(fnv(FNV_OFFSET, cs.slice()), sq.slice()))
            },
        );
        drive(
            lines,
            mode,
            "adaptive_mean_radius3_offset5_threshold_row_u16",
            |m, c, r| {
                let src = Buf::new(m, c.width * c.stride, || r.byte());
                let cs = Buf::new(m, c.width, || r.column_sum());
                let mut dst = Buf::new(m, c.width, || 0u8);
                let ret = adaptive_mean_radius3_offset5_threshold_row_u16(
                    src.slice(),
                    c.stride,
                    cs.slice(),
                    dst.slice_mut(),
                    c.width,
                );
                (ret, fnv(FNV_OFFSET, dst.slice()))
            },
        );
        drive(
            lines,
            mode,
            "adaptive_mean_radius3_offset_threshold_row_u16",
            |m, c, r| {
                let src = Buf::new(m, c.width * c.stride, || r.byte());
                let cs = Buf::new(m, c.width, || r.column_sum());
                let mut dst = Buf::new(m, c.width, || 0u8);
                let ret = adaptive_mean_radius3_offset_threshold_row_u16(
                    src.slice(),
                    c.stride,
                    cs.slice(),
                    dst.slice_mut(),
                    c.width,
                    c.offset,
                    c.polarity,
                );
                (ret, fnv(FNV_OFFSET, dst.slice()))
            },
        );
        drive(
            lines,
            mode,
            "adaptive_mean_radius3_offset_threshold_row_runs_shrn_u16",
            |m, c, r| {
                let src = Buf::new(m, c.width * c.stride, || r.byte());
                let cs = Buf::new(m, c.width, || r.column_sum());
                let mut rs = usize::MAX;
                let mut runs: Vec<BinaryRun> = Vec::new();
                let ret = adaptive_mean_radius3_offset_threshold_row_runs_shrn_u16(
                    src.slice(),
                    c.stride,
                    cs.slice(),
                    c.width,
                    3,
                    c.offset,
                    c.polarity,
                    &mut rs,
                    &mut runs,
                );
                (ret, fnv_debug(fnv_debug(FNV_OFFSET, &runs), &rs))
            },
        );
        drive(
            lines,
            mode,
            "adaptive_mean_radius3_dark_bright_threshold_row_runs_shrn_u16",
            |m, c, r| {
                let src = Buf::new(m, c.width * c.stride, || r.byte());
                let cs = Buf::new(m, c.width, || r.column_sum());
                let (mut dark_rs, mut bright_rs) = (usize::MAX, usize::MAX);
                let mut dark: Vec<BinaryRun> = Vec::new();
                let mut bright: Vec<BinaryRun> = Vec::new();
                let ret = adaptive_mean_radius3_dark_bright_threshold_row_runs_shrn_u16(
                    src.slice(),
                    c.stride,
                    cs.slice(),
                    c.width,
                    5,
                    c.offset,
                    2 - c.offset,
                    &mut dark_rs,
                    &mut bright_rs,
                    &mut dark,
                    &mut bright,
                );
                (
                    ret,
                    fnv_debug(
                        fnv_debug(fnv_debug(FNV_OFFSET, &dark), &bright),
                        &(dark_rs, bright_rs),
                    ),
                )
            },
        );
        drive(
            lines,
            mode,
            "adaptive_mean_radius3_offset_threshold_row_compact_runs_shrn_u16",
            |m, c, r| {
                let src = Buf::new(m, c.width * c.stride, || r.byte());
                let cs = Buf::new(m, c.width, || r.column_sum());
                let mut rs = usize::MAX;
                let mut img = CompactRunImage::new(c.width as u32, 1);
                let ret = adaptive_mean_radius3_offset_threshold_row_compact_runs_shrn_u16(
                    src.slice(),
                    c.stride,
                    cs.slice(),
                    c.width,
                    c.offset,
                    c.polarity,
                    &mut rs,
                    &mut img,
                    3,
                );
                (ret, fnv_debug(fnv_debug(FNV_OFFSET, &img), &rs))
            },
        );
        drive(
            lines,
            mode,
            "adaptive_mean_radius3_offset_threshold_row_bitmask_shrn_u16",
            |m, c, r| {
                let src = Buf::new(m, c.width * c.stride, || r.byte());
                let cs = Buf::new(m, c.width, || r.column_sum());
                let mut words = Buf::new(m, c.width.div_ceil(64), || r.word());
                let ret = adaptive_mean_radius3_offset_threshold_row_bitmask_shrn_u16(
                    src.slice(),
                    c.stride,
                    cs.slice(),
                    c.width,
                    c.offset,
                    c.polarity,
                    words.slice_mut(),
                );
                (ret, fnv(FNV_OFFSET, words.slice()))
            },
        );
        drive(
            lines,
            mode,
            "adaptive_mean_radius5_add_sub_threshold_row_compact_runs_shrn_u16",
            |m, c, r| {
                let src = Buf::new(m, c.width * c.stride, || r.byte());
                let add = Buf::new(m, c.width, || r.byte());
                let sub = Buf::new(m, c.width, || r.byte());
                let mut cs = consistent_column_sums(m, c.width, sub.slice(), 1, r);
                let mut rs = usize::MAX;
                let mut img = CompactRunImage::new(c.width as u32, 1);
                let ret = adaptive_mean_radius5_add_sub_threshold_row_compact_runs_shrn_u16(
                    src.slice(),
                    add.slice(),
                    sub.slice(),
                    c.stride,
                    cs.slice_mut(),
                    c.width,
                    c.offset,
                    c.polarity,
                    &mut rs,
                    &mut img,
                );
                (ret, fnv(fnv_debug(FNV_OFFSET, &img), cs.slice()))
            },
        );
        box_radius::<4>(mode, lines);
        box_radius::<5>(mode, lines);
        box_radius::<6>(mode, lines);
        box_radius::<7>(mode, lines);
        large_box_radius::<8>(mode, lines);
        large_box_radius::<12>(mode, lines);
        large_box_radius::<31>(mode, lines);
        drive(
            lines,
            mode,
            "adaptive_gaussian_radius3_offset5_threshold_row_u16",
            |m, c, r| {
                let src = Buf::new(m, c.width * c.stride, || r.byte());
                let rows: Vec<Buf<u16>> = (0..7)
                    .map(|_| Buf::new(m, c.width, || r.column_sum()))
                    .collect();
                let mut dst = Buf::new(m, c.width, || 0u8);
                let refs: [&[u16]; 7] = core::array::from_fn(|i| rows[i].slice());
                let ret = adaptive_gaussian_radius3_offset5_threshold_row_u16(
                    src.slice(),
                    c.stride,
                    refs[0],
                    refs[1],
                    refs[2],
                    refs[3],
                    refs[4],
                    refs[5],
                    refs[6],
                    dst.slice_mut(),
                    c.width,
                );
                (ret, fnv(FNV_OFFSET, dst.slice()))
            },
        );
        drive(lines, mode, "classify_hysteresis_native_row", |m, c, r| {
            let data = Buf::new(m, c.width, || r.byte());
            let mut state = Buf::new(m, c.width, || 0u8);
            let ret = classify_hysteresis_native_row(
                data.slice(),
                c.offset as u8,
                c.offset as u8 ^ 0x80,
                state.slice_mut(),
            );
            (ret, fnv(FNV_OFFSET, state.slice()))
        });
        drive(
            lines,
            mode,
            "classify_hysteresis_strided2_row",
            |m, c, r| {
                let data = Buf::new(m, c.width * 2, || r.byte());
                let mut state = Buf::new(m, c.width, || 0u8);
                let ret = classify_hysteresis_strided2_row(
                    data.slice(),
                    c.offset as u8,
                    c.offset as u8 ^ 0x80,
                    state.slice_mut(),
                );
                (ret, fnv(FNV_OFFSET, state.slice()))
            },
        );
    }
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86_sweep {
    use super::super::x86::*;
    use super::*;

    /// SSE2 kernels the wrappers reach only without AVX2, called directly so
    /// an AVX2 host still exercises them.
    pub(super) fn sse2_direct(mode: Mode, lines: &mut Vec<String>) {
        drive(lines, mode, "sse2_add_u8_to_u16_row_stride1", |m, c, r| {
            let src = Buf::new(m, c.width, || r.byte());
            let mut cs = Buf::new(m, c.width, || r.column_sum());
            // SAFETY: SSE2 is baseline on x86_64, and the lengths are the slices'.
            let ret =
                unsafe { add_u8_to_u16_row_stride1_sse2(src.slice(), cs.slice_mut(), c.width) };
            (ret, fnv(FNV_OFFSET, cs.slice()))
        });
        drive(
            lines,
            mode,
            "sse2_subtract_u8_from_u16_row_stride1",
            |m, c, r| {
                let src = Buf::new(m, c.width, || r.byte());
                let mut cs = Buf::new(m, c.width, || r.column_sum());
                // SAFETY: as above.
                let ret = unsafe {
                    subtract_u8_from_u16_row_stride1_sse2(src.slice(), cs.slice_mut(), c.width)
                };
                (ret, fnv(FNV_OFFSET, cs.slice()))
            },
        );
        drive(
            lines,
            mode,
            "sse2_add_sub_u8_rows_to_u16_row_stride1",
            |m, c, r| {
                let add = Buf::new(m, c.width, || r.byte());
                let sub = Buf::new(m, c.width, || r.byte());
                let mut cs = consistent_column_sums(m, c.width, sub.slice(), 1, r);
                // SAFETY: as above.
                let ret = unsafe {
                    add_sub_u8_rows_to_u16_row_stride1_sse2(
                        add.slice(),
                        sub.slice(),
                        cs.slice_mut(),
                        c.width,
                    )
                };
                (ret, fnv(FNV_OFFSET, cs.slice()))
            },
        );
        drive(
            lines,
            mode,
            "sse2_adaptive_mean_radius3_offset5_threshold_row_u16",
            |m, c, r| {
                let src = Buf::new(m, c.width, || r.byte());
                let cs = Buf::new(m, c.width, || r.column_sum());
                let mut dst = Buf::new(m, c.width, || 0u8);
                // SAFETY: as above; the offset is the wrapper's `offset + 1`.
                let ret = unsafe {
                    adaptive_mean_radius3_offset5_threshold_row_u16_sse2(
                        src.slice(),
                        cs.slice(),
                        dst.slice_mut(),
                        c.width,
                        (c.offset + 1) as u16,
                        c.polarity,
                    )
                };
                (ret, fnv(FNV_OFFSET, dst.slice()))
            },
        );
        drive(
            lines,
            mode,
            "sse2_adaptive_mean_radius3_offset_threshold_row_compact_runs_u16",
            |m, c, r| {
                let src = Buf::new(m, c.width, || r.byte());
                let cs = Buf::new(m, c.width, || r.column_sum());
                let mut rs = usize::MAX;
                let mut img = CompactRunImage::new(c.width as u32, 1);
                // SAFETY: as above.
                let ret = unsafe {
                    adaptive_mean_radius3_offset_threshold_row_compact_runs_u16_sse2(
                        src.slice(),
                        cs.slice(),
                        c.width,
                        (c.offset + 1) as u16,
                        c.polarity,
                        &mut rs,
                        &mut img,
                    )
                };
                (ret, fnv_debug(fnv_debug(FNV_OFFSET, &img), &rs))
            },
        );
        drive(
            lines,
            mode,
            "sse2_adaptive_mean_radius3_offset_threshold_row_bitmask_u16",
            |m, c, r| {
                let src = Buf::new(m, c.width, || r.byte());
                let cs = Buf::new(m, c.width, || r.column_sum());
                let mut words = Buf::new(m, c.width.div_ceil(64), || r.word());
                // SAFETY: as above.
                let ret = unsafe {
                    adaptive_mean_radius3_offset_threshold_row_bitmask_u16_sse2(
                        src.slice(),
                        cs.slice(),
                        c.width,
                        (c.offset + 1) as u16,
                        c.polarity,
                        words.slice_mut(),
                    )
                };
                (ret, fnv(FNV_OFFSET, words.slice()))
            },
        );
    }

    fn box_radius<const R: usize>(mode: Mode, lines: &mut Vec<String>) {
        drive(lines, mode, &format!("box_compact_r{R}"), |m, c, r| {
            let src = Buf::new(m, c.width * c.stride, || r.byte());
            let cs = Buf::new(m, c.width, || r.column_sum());
            let mut rs = usize::MAX;
            let mut img = CompactRunImage::new(c.width as u32, 1);
            let ret = adaptive_mean_box_offset_threshold_row_compact_runs_u16::<R>(
                src.slice(),
                c.stride,
                cs.slice(),
                c.width,
                c.offset,
                c.polarity,
                &mut rs,
                &mut img,
            );
            (ret, fnv_debug(fnv_debug(FNV_OFFSET, &img), &rs))
        });
    }

    pub(super) fn run(mode: Mode, lines: &mut Vec<String>) {
        drive(lines, mode, "add_u8_to_u16_row", |m, c, r| {
            let src = Buf::new(m, c.width * c.stride, || r.byte());
            let mut cs = Buf::new(m, c.width, || r.column_sum());
            let ret = add_u8_to_u16_row(src.slice(), c.stride, cs.slice_mut());
            (ret, fnv(FNV_OFFSET, cs.slice()))
        });
        drive(lines, mode, "subtract_u8_from_u16_row", |m, c, r| {
            let src = Buf::new(m, c.width * c.stride, || r.byte());
            let mut cs = Buf::new(m, c.width, || r.column_sum());
            let ret = subtract_u8_from_u16_row(src.slice(), c.stride, cs.slice_mut());
            (ret, fnv(FNV_OFFSET, cs.slice()))
        });
        drive(lines, mode, "add_sub_u8_rows_to_u16_row", |m, c, r| {
            let add = Buf::new(m, c.width * c.stride, || r.byte());
            let sub = Buf::new(m, c.width * c.stride, || r.byte());
            let mut cs = consistent_column_sums(m, c.width, sub.slice(), c.stride, r);
            let ret =
                add_sub_u8_rows_to_u16_row(add.slice(), sub.slice(), c.stride, cs.slice_mut());
            (ret, fnv(FNV_OFFSET, cs.slice()))
        });
        drive(lines, mode, "gaussian_radius3_vertical_u16", |m, c, r| {
            let rows: Vec<Buf<u8>> = (0..7).map(|_| Buf::new(m, c.width, || r.byte())).collect();
            let mut cs = Buf::new(m, c.width, || r.column_sum());
            let refs: [&[u8]; 7] = core::array::from_fn(|i| rows[i].slice());
            let ret = gaussian_radius3_vertical_u16(refs, cs.slice_mut(), c.width);
            (ret, fnv(FNV_OFFSET, cs.slice()))
        });
        drive(lines, mode, "add_local_stats_radius3_row", |m, c, r| {
            let src = Buf::new(m, c.width * c.stride, || r.byte());
            let mut cs = Buf::new(m, c.width, || r.column_sum());
            let mut sq = Buf::new(m, c.width, || r.squared_sum());
            let ret = add_local_stats_radius3_row(
                src.slice(),
                c.stride,
                cs.slice_mut(),
                sq.slice_mut(),
                c.width,
            );
            (ret, fnv(fnv(FNV_OFFSET, cs.slice()), sq.slice()))
        });
        drive(
            lines,
            mode,
            "subtract_local_stats_radius3_row",
            |m, c, r| {
                let src = Buf::new(m, c.width * c.stride, || r.byte());
                let mut cs = Buf::new(m, c.width, || r.column_sum());
                let mut sq = Buf::new(m, c.width, || r.squared_sum());
                let ret = subtract_local_stats_radius3_row(
                    src.slice(),
                    c.stride,
                    cs.slice_mut(),
                    sq.slice_mut(),
                    c.width,
                );
                (ret, fnv(fnv(FNV_OFFSET, cs.slice()), sq.slice()))
            },
        );
        drive(
            lines,
            mode,
            "adaptive_mean_radius3_offset5_threshold_row_u16",
            |m, c, r| {
                let src = Buf::new(m, c.width * c.stride, || r.byte());
                let cs = Buf::new(m, c.width, || r.column_sum());
                let mut dst = Buf::new(m, c.width, || 0u8);
                let ret = adaptive_mean_radius3_offset5_threshold_row_u16(
                    src.slice(),
                    c.stride,
                    cs.slice(),
                    dst.slice_mut(),
                    c.width,
                );
                (ret, fnv(FNV_OFFSET, dst.slice()))
            },
        );
        drive(
            lines,
            mode,
            "adaptive_mean_radius3_offset_threshold_row_u16",
            |m, c, r| {
                let src = Buf::new(m, c.width * c.stride, || r.byte());
                let cs = Buf::new(m, c.width, || r.column_sum());
                let mut dst = Buf::new(m, c.width, || 0u8);
                let ret = adaptive_mean_radius3_offset_threshold_row_u16(
                    src.slice(),
                    c.stride,
                    cs.slice(),
                    dst.slice_mut(),
                    c.width,
                    c.offset,
                    c.polarity,
                );
                (ret, fnv(FNV_OFFSET, dst.slice()))
            },
        );
        drive(
            lines,
            mode,
            "adaptive_mean_radius3_offset_threshold_row_compact_runs_u16",
            |m, c, r| {
                let src = Buf::new(m, c.width * c.stride, || r.byte());
                let cs = Buf::new(m, c.width, || r.column_sum());
                let mut rs = usize::MAX;
                let mut img = CompactRunImage::new(c.width as u32, 1);
                let ret = adaptive_mean_radius3_offset_threshold_row_compact_runs_u16(
                    src.slice(),
                    c.stride,
                    cs.slice(),
                    c.width,
                    c.offset,
                    c.polarity,
                    &mut rs,
                    &mut img,
                );
                (ret, fnv_debug(fnv_debug(FNV_OFFSET, &img), &rs))
            },
        );
        drive(
            lines,
            mode,
            "adaptive_mean_radius3_offset_threshold_row_bitmask_u16",
            |m, c, r| {
                let src = Buf::new(m, c.width * c.stride, || r.byte());
                let cs = Buf::new(m, c.width, || r.column_sum());
                let mut words = Buf::new(m, c.width.div_ceil(64), || r.word());
                let ret = adaptive_mean_radius3_offset_threshold_row_bitmask_u16(
                    src.slice(),
                    c.stride,
                    cs.slice(),
                    c.width,
                    c.offset,
                    c.polarity,
                    words.slice_mut(),
                );
                (ret, fnv(FNV_OFFSET, words.slice()))
            },
        );
        box_radius::<4>(mode, lines);
        box_radius::<5>(mode, lines);
        box_radius::<6>(mode, lines);
        box_radius::<7>(mode, lines);
        drive(
            lines,
            mode,
            "adaptive_gaussian_radius3_offset5_threshold_row_u16",
            |m, c, r| {
                let src = Buf::new(m, c.width * c.stride, || r.byte());
                let rows: Vec<Buf<u16>> = (0..7)
                    .map(|_| Buf::new(m, c.width, || r.column_sum()))
                    .collect();
                let mut dst = Buf::new(m, c.width, || 0u8);
                let refs: [&[u16]; 7] = core::array::from_fn(|i| rows[i].slice());
                let ret = adaptive_gaussian_radius3_offset5_threshold_row_u16(
                    src.slice(),
                    c.stride,
                    refs[0],
                    refs[1],
                    refs[2],
                    refs[3],
                    refs[4],
                    refs[5],
                    refs[6],
                    dst.slice_mut(),
                    c.width,
                );
                (ret, fnv(FNV_OFFSET, dst.slice()))
            },
        );
        drive(lines, mode, "classify_hysteresis_native_row", |m, c, r| {
            let data = Buf::new(m, c.width, || r.byte());
            let mut state = Buf::new(m, c.width, || 0u8);
            let ret = classify_hysteresis_native_row(
                data.slice(),
                c.offset as u8,
                c.offset as u8 ^ 0x80,
                state.slice_mut(),
            );
            (ret, fnv(FNV_OFFSET, state.slice()))
        });
        drive(
            lines,
            mode,
            "classify_hysteresis_strided2_row",
            |m, c, r| {
                let data = Buf::new(m, c.width * 2, || r.byte());
                let mut state = Buf::new(m, c.width, || 0u8);
                let ret = classify_hysteresis_strided2_row(
                    data.slice(),
                    c.offset as u8,
                    c.offset as u8 ^ 0x80,
                    state.slice_mut(),
                );
                (ret, fnv(FNV_OFFSET, state.slice()))
            },
        );
    }
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[test]
fn small_width_add_sub_kernels_do_not_panic() {
    if !eidos_frame::neon_ready() {
        return;
    }
    use super::neon::*;
    for width in 1..=32usize {
        for stride in [1usize, 2] {
            for polarity in [ThresholdPolarity::Binary, ThresholdPolarity::BinaryInv] {
                for offset in [0i16, 4, 8, 9] {
                    let src = vec![7u8; width * stride];
                    let add = vec![9u8; width];
                    let sub = vec![3u8; width];
                    let mut cs = vec![40u16; width];
                    let (mut rs, mut img) = (usize::MAX, CompactRunImage::new(width as u32, 1));
                    adaptive_mean_radius5_add_sub_threshold_row_compact_runs_shrn_u16(
                        &src, &add, &sub, stride, &mut cs, width, offset, polarity, &mut rs,
                        &mut img,
                    );
                    let mut rs = usize::MAX;
                    let mut img = CompactRunImage::new(width as u32, 1);
                    adaptive_mean_box_add_sub_threshold_row_compact_runs_shrn_u16::<6>(
                        &src, &add, &sub, stride, &mut cs, width, offset, polarity, &mut rs,
                        &mut img,
                    );
                    let mut rs = usize::MAX;
                    let mut img = CompactRunImage::new(width as u32, 1);
                    adaptive_mean_box_add_sub_threshold_row_compact_runs_shrn_u16::<7>(
                        &src, &add, &sub, stride, &mut cs, width, offset, polarity, &mut rs,
                        &mut img,
                    );
                }
            }
        }
    }
}

fn run_all(mode: Mode) -> Vec<String> {
    let mut lines = Vec::new();
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    neon_sweep::run(mode, &mut lines);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    x86_sweep::run(mode, &mut lines);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    x86_sweep::sse2_direct(mode, &mut lines);
    lines
}

/// Every row wrapper, every width 1..=300 and the 640/1280 rows, reading and
/// writing only guard-paged buffers. Each case that faults (a read or write
/// past a slice's end) is listed, and the test fails.
/// Run it with `--test-threads=1` (the cases fork).
#[test]
fn row_kernels_stay_inside_guarded_buffers() {
    let faults: Vec<String> = run_all(Mode::Guard)
        .into_iter()
        .filter(|line| line.starts_with("FAULT") || line.starts_with("PANIC"))
        .collect();
    assert!(
        faults.is_empty(),
        "{} row-kernel cases read or wrote past their slice, or panicked:\n{}",
        faults.len(),
        faults.join("\n")
    );
}

/// Writes one output digest per case to `$EIDOS_ROW_DUMP`, for the
/// before/after byte-identity check. Does nothing when the variable is unset.
#[test]
fn row_kernels_output_digest_dump() {
    let Some(path) = std::env::var_os("EIDOS_ROW_DUMP") else {
        return;
    };
    let lines = run_all(Mode::Dump);
    std::fs::write(path, lines.join("\n") + "\n").expect("write digest dump");
}
