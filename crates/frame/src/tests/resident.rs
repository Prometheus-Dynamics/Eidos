//! Copy-once reads of uncached frames: cached and host frames read in place,
//! uncached ones through one host copy that reads bit for bit as the source,
//! unreadable ones still refused, and no allocation once warm.

use super::borrowed::allocations_during;
use super::*;

/// A `width` x `height` GREY frame with `stride`-byte rows (padding bytes
/// distinct from the pixels) over a dma-buf mapped with `access`.
fn dmabuf_grey(width: u32, height: u32, stride: usize, access: CpuAccess, seed: u8) -> FrameLease {
    let bytes = grey_bytes(width, height, stride, seed);
    let format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(width, height).expect("resolution"),
        ColorSpace::Unknown,
    );
        ColorRange::Unknown,
    FrameLease::from_external(
        FrameMeta::new(format, 7),
        smallvec![PlaneLayout {
            offset: 0,
            len: bytes.len(),
            stride,
        }],
        Arc::new(DmabufWithAccess(bytes, access)),
    )
}

/// The same bytes in a host frame of its own buffer.
fn host_grey(width: u32, height: u32, stride: usize, seed: u8) -> FrameLease {
    let bytes = grey_bytes(width, height, stride, seed);
    let format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(width, height).expect("resolution"),
        ColorSpace::Unknown,
    );
    let pool = BufferPool::lazy(0, 1);
    let mut lease = pool.lease_sized(bytes.len());
    lease.as_mut_slice().copy_from_slice(&bytes);
    FrameLease::single_plane(FrameMeta::new(format, 7), lease, bytes.len(), stride)
}

fn grey_bytes(width: u32, height: u32, stride: usize, seed: u8) -> Vec<u8> {
    let (width, height) = (width as usize, height as usize);
    (0..stride * (height - 1) + width)
        .map(|at| {
            if at % stride < width {
                (at as u8).wrapping_mul(31).wrapping_add(seed)
            } else {
                0xEE
            }
        })
        .collect()
}

fn rows_of(frame: &FrameLease) -> Vec<Vec<u8>> {
    let rows = frame.luma_rows().expect("luma rows");
    rows.iter().map(|row| row.data().to_vec()).collect()
}
        ColorRange::Unknown,

#[test]
fn cached_dmabuf_frames_are_read_in_place() {
    let frame = dmabuf_grey(37, 9, 40, CpuAccess::Cached, 1);
    let mut resident = ResidentLuma::new();
    let read = resident.resident(0, &frame).expect("staged");
    assert!(core::ptr::eq(read, &frame), "a cached frame is not copied");
    validate_readable(read).expect("a cached dma-buf is readable");

    let host = host_grey(37, 9, 40, 1);
    assert!(!ResidentLuma::is_uncached(&host));
    let read = resident.resident(0, &host).expect("staged");
    assert!(core::ptr::eq(read, &host), "a host frame is not copied");
}

#[test]
fn uncached_frames_read_through_a_bit_identical_host_copy() {
    // Widths around the 128-byte NEON step, with padded rows.
    for (width, stride) in [(4, 6), (127, 128), (200, 256), (1280, 1280), (301, 320)] {
        let frame = dmabuf_grey(width, 13, stride, CpuAccess::Uncached, 3);
        let host = host_grey(width, 13, stride, 3);
        assert!(ResidentLuma::is_uncached(&frame));
        let mut resident = ResidentLuma::new();
        let read = resident.resident(2, &frame).expect("staged");
        assert!(!core::ptr::eq(read, &frame), "an uncached frame is copied");
        assert_eq!(read.cpu_access(), CpuAccess::Cached);
        assert_eq!(read.residency(), FrameResidency::HostOwned);
        assert_eq!(read.meta().timestamp, frame.meta().timestamp);
        assert_eq!(read.layout_slice()[0].stride, stride);
        assert_eq!(rows_of(read), rows_of(&host), "{width}x13 stride {stride}");
        // The whole span, padding included, is the source's.
        assert_eq!(
            read.plane_at(0).expect("plane").data(),
            host.plane_at(0).expect("plane").data()
        );
        // An op reads the copy as it reads host memory.
        let read_luma = BorrowedLuma::from_frame(read).expect("copy luma");
        let host_luma = BorrowedLuma::from_frame(&host).expect("host luma");
        for y in 0..13 {
            assert_eq!(read_luma.row(y), host_luma.row(y));
        }
        let half = |frame: &FrameLease| {
            let level = styx_core::buffer::box_downscale_luma(frame, 1).expect("downscale");
            rows_of(&level)
        };
        assert_eq!(half(read), half(&host));
    }
}

#[test]
fn uncached_rows_copied_as_they_become_final_match_one_copy() {
    let frame = dmabuf_grey(301, 21, 320, CpuAccess::Uncached, 5);
    let mut whole = ResidentLuma::new();
    whole.stage(1, &frame).expect("staged");
    let mut sliced = ResidentLuma::new();
    sliced.begin(1, &frame).expect("begun");
    for rows in [0, 3, 3, 8, 20, 21, 40] {
        sliced.copy_rows(1, &frame, rows).expect("rows");
    }
    assert_eq!(
        rows_of(sliced.get(1, &frame)),
        rows_of(whole.get(1, &frame))
    );
}

#[test]
fn a_slot_follows_its_frame_from_uncached_to_cached() {
    let uncached = dmabuf_grey(64, 8, 64, CpuAccess::Uncached, 9);
    let cached = dmabuf_grey(64, 8, 64, CpuAccess::Cached, 9);
    let mut resident = ResidentLuma::new();
    resident.stage(0, &uncached).expect("staged");
    assert!(!core::ptr::eq(resident.get(0, &uncached), &uncached));
    resident.stage(0, &cached).expect("staged");
    assert!(core::ptr::eq(resident.get(0, &cached), &cached));
}

#[test]
fn unreadable_frames_are_still_refused() {
    let frame = dmabuf_grey(16, 4, 16, CpuAccess::None, 0);
    assert!(!ResidentLuma::is_uncached(&frame));
    let mut resident = ResidentLuma::new();
    let read = resident.resident(0, &frame).expect("staged");
    assert!(core::ptr::eq(read, &frame));
    assert!(matches!(
        validate_readable(read),
        Err(EidosError::FrameNotReadable {
            residency: FrameResidency::Dmabuf
        })
    ));
}

#[test]
fn uncached_copies_allocate_nothing_once_warm() {
    let frames: Vec<FrameLease> = (0..3)
        .map(|seed| dmabuf_grey(320, 200, 320, CpuAccess::Uncached, seed))
        .collect();
    let levels: Vec<FrameLease> = (0..3)
        .map(|seed| dmabuf_grey(160, 100, 192, CpuAccess::Uncached, seed))
        .collect();
    let mut resident = ResidentLuma::new();
    let pass = |resident: &mut ResidentLuma| {
        for (frame, level) in frames.iter().zip(&levels) {
            resident.stage(0, frame).expect("staged");
            resident.begin(1, level).expect("begun");
            resident.copy_rows(1, level, 50).expect("rows");
            resident.copy_rows(1, level, 100).expect("rows");
            let _ = (resident.get(0, frame), resident.get(1, level));
        }
    };
    pass(&mut resident);
    let (allocations, ()) = allocations_during(|| pass(&mut resident));
    assert_eq!(allocations, 0);
}

#[test]
fn shared_host_copies_read_as_the_source_and_refill_in_place() {
    let first = dmabuf_grey(301, 21, 320, CpuAccess::Uncached, 2);
    let mut copy = ResidentLuma::host_copy(&first).expect("copy");
    assert_eq!(copy.cpu_access(), CpuAccess::Cached);
    assert_eq!(rows_of(&copy), rows_of(&host_grey(301, 21, 320, 2)));
    // A later frame of the same size refills it without allocating.
    let next = dmabuf_grey(301, 21, 320, CpuAccess::Uncached, 4);
    let (allocations, refilled) =
        allocations_during(|| ResidentLuma::refill(&mut copy, &next).expect("refill"));
    assert!(refilled);
    assert_eq!(allocations, 0);
    assert_eq!(rows_of(&copy), rows_of(&host_grey(301, 21, 320, 4)));
    assert_eq!(
        copy.plane_at(0).expect("plane").data(),
        host_grey(301, 21, 320, 4)
            .plane_at(0)
            .expect("plane")
            .data()
    );
    // Another size or stride is refused and leaves the copy as it was.
    for other in [
        dmabuf_grey(300, 21, 320, CpuAccess::Uncached, 6),
        dmabuf_grey(301, 21, 384, CpuAccess::Uncached, 6),
    ] {
        assert!(!ResidentLuma::refill(&mut copy, &other).expect("refill"));
        assert_eq!(rows_of(&copy), rows_of(&host_grey(301, 21, 320, 4)));
    }
}

/// Copy-once costs on this core:
///
/// `cargo test --release -p eidos-frame --lib resident_bench -- --ignored --nocapture`
#[test]
#[ignore = "micro-benchmark; run with --ignored --nocapture in release"]
#[allow(clippy::print_stdout)]
fn resident_bench() {
    use std::hint::black_box;
    use std::time::Instant;

    /// Best time per repetition of `body` over 9 rounds, in nanoseconds.
    fn best(reps: usize, mut body: impl FnMut(usize)) -> f64 {
        (0..9)
            .map(|_| {
                let start = Instant::now();
                for rep in 0..reps {
                    body(rep);
                }
                start.elapsed().as_nanos() as f64 / reps as f64
            })
            .fold(f64::MAX, f64::min)
    }

    let mut resident = ResidentLuma::new();
    let host = host_grey(1280, 800, 1280, 1);
    let cached = dmabuf_grey(1280, 800, 1280, CpuAccess::Cached, 1);
    for (name, frame) in [("host", &host), ("cached dma-buf", &cached)] {
        let ns = best(1_000_000, |_| {
            black_box(resident.resident(0, black_box(frame)).expect("staged"));
        });
        println!("in place, {name}: {ns:.1} ns per frame");
    }
    // Eight frames of each size in turn (8.7 MB), so each copy reads memory
    // the last ones did not leave in the near caches.
    let sizes = [(1280, 800), (640, 400), (320, 200), (160, 100)];
    let frames: Vec<Vec<FrameLease>> = sizes
        .iter()
        .map(|&(w, h)| {
            (0..8)
                .map(|seed| dmabuf_grey(w, h, w as usize, CpuAccess::Uncached, seed))
                .collect()
        })
        .collect();
    for (level, &(w, h)) in sizes.iter().enumerate() {
        let ns = best(400, |rep| {
            resident
                .stage(level, &frames[level][rep % 8])
                .expect("staged");
        });
        let bytes = (w * h) as f64;
        println!(
            "uncached copy, level {level} ({w}x{h}): {:.1} us, {:.1} GB/s",
            ns / 1e3,
            bytes / ns
        );
        let mut dst = vec![0u8; w as usize * h as usize];
        let ns = best(400, |rep| {
            let src = frames[level][rep % 8].plane_at(0).expect("plane");
            dst.copy_from_slice(black_box(src.data()));
        });
        println!("  memcpy of the same bytes: {:.1} us", ns / 1e3);
    }
}
