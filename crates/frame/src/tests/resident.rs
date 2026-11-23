//! ResidentLuma tests: host and mapped dma-buf frames read in place,
//! unreadable ones are refused, and explicit host_copy / refill reuse memory
//! without allocation once warm.

use super::borrowed::allocations_during;
use super::*;

/// A `width` x `height` GREY frame with `stride`-byte rows (padding bytes
/// distinct from the pixels) over a mapped dma-buf.
fn dmabuf_grey(width: u32, height: u32, stride: usize, seed: u8) -> FrameLease {
    let bytes = grey_bytes(width, height, stride, seed);
    let len = bytes.len();
    let format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(width, height).expect("resolution"),
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    external_frame(
        format,
        7,
        &[PlaneLayout {
            offset: 0,
            len,
            stride,
        }],
        Box::new(MappedDmabufBacking::new(bytes)),
    )
}

/// An unmapped dma-buf GREY frame (no CPU pointer).
fn unmapped_dmabuf_grey(width: u32, height: u32, stride: usize) -> FrameLease {
    let len = stride * (height as usize - 1) + width as usize;
    let format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(width, height).expect("resolution"),
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    external_frame(
        format,
        7,
        &[PlaneLayout {
            offset: 0,
            len,
            stride,
        }],
        Box::new(UnmappedDmabufBacking(len)),
    )
}

/// The same bytes in a host frame of its own buffer.
fn host_grey(width: u32, height: u32, stride: usize, seed: u8) -> FrameLease {
    let bytes = grey_bytes(width, height, stride, seed);
    let len = bytes.len();
    let format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(width, height).expect("resolution"),
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let layouts = Layouts::new(&[PlaneLayout::new(0, stride, len)]).expect("layout");
    let pool: FramePool<()> = FramePool::host(1, BufferSize::new(len.max(1), 0)).expect("pool");
    let mut frame = pool
        .acquire(FrameEntry::new(0, 7, format, layouts))
        .expect("acquire");
    {
        let mut planes = frame.write().expect("writable");
        planes.plane(0).expect("plane").data[..len].copy_from_slice(&bytes);
    }
    frame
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

#[test]
fn cached_dmabuf_frames_are_read_in_place() {
    let frame = dmabuf_grey(37, 9, 40, 1);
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
fn host_copy_produces_a_bit_identical_host_copy() {
    // Widths around the 128-byte NEON step, with padded rows.
    for (width, stride) in [(4, 6), (127, 128), (200, 256), (1280, 1280), (301, 320)] {
        let frame = dmabuf_grey(width, 13, stride, 3);
        let host = host_grey(width, 13, stride, 3);
        let read = ResidentLuma::host_copy(&frame).expect("host copy");
        assert_eq!(read.residency(), FrameResidency::Host);
        assert_eq!(read.timestamp_ns(), frame.timestamp_ns());
        assert_eq!(read.layout_slice()[0].stride, stride);
        assert_eq!(rows_of(&read), rows_of(&host), "{width}x13 stride {stride}");
        // The whole span, padding included, is the source's.
        assert_eq!(read.planes()[0].data(), host.planes()[0].data());
        // An op reads the copy as it reads host memory.
        let read_luma = BorrowedLuma::from_frame(&read).expect("copy luma");
        let host_luma = BorrowedLuma::from_frame(&host).expect("host luma");
        for y in 0..13 {
            assert_eq!(read_luma.row(y), host_luma.row(y));
        }
        let half = |frame: &FrameLease| {
            let level = box_downscale_luma(frame, 1).expect("downscale");
            rows_of(&level)
        };
        assert_eq!(half(&read), half(&host));
    }
}

#[test]
fn unreadable_frames_are_still_refused() {
    let frame = unmapped_dmabuf_grey(16, 4, 16);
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
fn shared_host_copies_read_as_the_source_and_refill_in_place() {
    let first = dmabuf_grey(301, 21, 320, 2);
    let mut copy = ResidentLuma::host_copy(&first).expect("copy");
    assert_eq!(copy.residency(), FrameResidency::Host);
    assert_eq!(rows_of(&copy), rows_of(&host_grey(301, 21, 320, 2)));
    // A later frame of the same size refills it without allocating.
    let next = dmabuf_grey(301, 21, 320, 4);
    let (allocations, refilled) =
        allocations_during(|| ResidentLuma::refill(&mut copy, &next).expect("refill"));
    assert!(refilled);
    assert_eq!(allocations, 0);
    assert_eq!(rows_of(&copy), rows_of(&host_grey(301, 21, 320, 4)));
    assert_eq!(
        copy.planes()[0].data(),
        host_grey(301, 21, 320, 4).planes()[0].data()
    );
    // Another size or stride is refused and leaves the copy as it was.
    for other in [dmabuf_grey(300, 21, 320, 6), dmabuf_grey(301, 21, 384, 6)] {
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
    let cached = dmabuf_grey(1280, 800, 1280, 1);
    for (name, frame) in [("host", &host), ("cached dma-buf", &cached)] {
        let ns = best(1_000_000, |_| {
            black_box(resident.resident(0, black_box(frame)).expect("staged"));
        });
        println!("in place, {name}: {ns:.1} ns per frame");
    }
    let sizes = [(1280, 800), (640, 400), (320, 200), (160, 100)];
    let frames: Vec<Vec<FrameLease>> = sizes
        .iter()
        .map(|&(w, h)| {
            (0..8)
                .map(|seed| dmabuf_grey(w, h, w as usize, seed))
                .collect()
        })
        .collect();
    for (level, &(w, h)) in sizes.iter().enumerate() {
        let mut copy = ResidentLuma::host_copy(&frames[level][0]).expect("copy");
        let ns = best(400, |rep| {
            ResidentLuma::refill(&mut copy, &frames[level][rep % 8]).expect("refill");
        });
        let bytes = (w * h) as f64;
        println!(
            "host_copy refill, level {level} ({w}x{h}): {:.1} us, {:.1} GB/s",
            ns / 1e3,
            bytes / ns
        );
        let mut dst = vec![0u8; w as usize * h as usize];
        let ns = best(400, |rep| {
            let planes = frames[level][rep % 8].planes();
            dst.copy_from_slice(black_box(planes[0].data()));
        });
        println!("  memcpy of the same bytes: {:.1} us", ns / 1e3);
    }
}
