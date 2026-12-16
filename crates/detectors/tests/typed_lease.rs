//! A host's own frame pool: `FrameLease<M>` with a metadata type of the
//! host's, not `()`, goes into the detectors without a copy. The detections
//! are those of a `FrameLease<()>` over the same bytes, the pool's buffer is
//! read in place (same address, nothing acquired, nothing copied), and the
//! CPU read window (a dma-buf's sync bracket) is closed again when the call
//! returns. A copy would allocate a frame's worth of bytes: the calls after
//! warm-up allocate none ([`ArucoDetector::apply_into`]) or far fewer.
#![allow(unsafe_code)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::ptr::NonNull;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use eidos_aruco::{
    ArucoDictionaryKind, CornerRefiner, MarkerValidationConfig, MarkerValidator,
    QuadDetectionDecoder, SUBPIXEL_QUAD_EDGE_OFFSET, dictionary,
};
use eidos_core::{
    BufferMemory, BufferSize, COPY_INTO, ColorRange, ColorSpace, CpuAccess, FourCc, FrameEntry,
    FrameLease, FramePool, MediaFormat, MemoryKind, Resolution, frame_from_visible_bytes,
    packed_layouts,
};
use eidos_detectors::aruco::{
    ArucoDetector, ArucoDetectorConfig, CandidateQuadFinderConfig, TrackedTagConfig,
    TrackedTagDetector, TrackedTagOutput, TrackedTagStages,
};
use eidos_frame::BorrowedLuma;

thread_local! {
    static COUNTING: Cell<bool> = const { Cell::new(false) };
    static BYTES: Cell<usize> = const { Cell::new(0) };
}

fn note_allocation(bytes: usize) {
    // `try_with` because the allocator also runs while thread-locals are
    // being torn down.
    let _ = COUNTING.try_with(|counting| {
        if counting.get() {
            let _ = BYTES.try_with(|count| count.set(count.get() + bytes));
        }
    });
}

struct CountingAllocator;

// SAFETY: every method forwards to `System` with the caller's arguments
// unchanged, so `System`'s guarantees carry over; the bookkeeping only
// touches const-initialised thread-locals, which never allocate.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note_allocation(layout.size());
        // SAFETY: forwarded unchanged; the caller upholds `alloc`'s contract.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        note_allocation(layout.size());
        // SAFETY: forwarded unchanged; the caller upholds `alloc_zeroed`'s
        // contract.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        note_allocation(new_size);
        // SAFETY: forwarded unchanged; the caller upholds `realloc`'s
        // contract for `ptr`, which `System` allocated.
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: forwarded unchanged; `ptr` came from `System` with
        // `layout`.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

/// Heap bytes `call` allocates on this thread, with its result.
fn allocated_during<R>(call: impl FnOnce() -> R) -> (R, usize) {
    BYTES.with(|count| count.set(0));
    COUNTING.with(|counting| counting.set(true));
    let out = call();
    COUNTING.with(|counting| counting.set(false));
    (out, BYTES.with(Cell::get))
}

/// A committed real camera still: 16h5 tags on a webcam frame.
const WEBCAM: &[u8] = include_bytes!("../../../testing/aruco16h5_webcam_cases/c1.pgm");
const DICTIONARY: ArucoDictionaryKind = ArucoDictionaryKind::AprilTag16h5;

/// A host's per-frame metadata: what Eidos never reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct HostMeta {
    sequence: u64,
    exposure_us: u32,
}

/// `(width, height, pixels)` of a binary PGM.
fn pgm(bytes: &[u8]) -> (u32, u32, &[u8]) {
    let mut fields = Vec::new();
    let mut at = 0;
    while fields.len() < 4 {
        while bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        let start = at;
        while !bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        fields.push(std::str::from_utf8(&bytes[start..at]).expect("header"));
    }
    assert_eq!(fields[0], "P5", "binary PGM");
    let width: u32 = fields[1].parse().expect("width");
    let height: u32 = fields[2].parse().expect("height");
    (
        width,
        height,
        &bytes[at + 1..at + 1 + (width * height) as usize],
    )
}

fn grey(width: u32, height: u32) -> MediaFormat {
    MediaFormat::new(
        FourCc::GREY,
        Resolution::new(width, height).expect("resolution"),
        ColorSpace::Unknown,
        ColorRange::Full,
    )
}

/// Counts the CPU read windows opened and closed on one buffer, as a
/// dma-buf's `DMA_BUF_IOCTL_SYNC` START and END would be.
#[derive(Clone, Default)]
struct Windows {
    begun: Arc<AtomicUsize>,
    ended: Arc<AtomicUsize>,
}

impl Windows {
    fn counts(&self) -> (usize, usize) {
        (
            self.begun.load(Ordering::SeqCst),
            self.ended.load(Ordering::SeqCst),
        )
    }
}

/// A host's mapped dma-buf: heap bytes standing in for the mapping, with the
/// read windows counted.
struct CountedDmabuf {
    bytes: Box<[u8]>,
    windows: Windows,
}

#[allow(unsafe_code)]
// SAFETY: `bytes` is a heap allocation owned by this value, never resized or
// reallocated while it lives, so `cpu_ptr` is the start of `len` bytes valid
// until drop. Writes go only through the pool's `write` window on the sole
// lease, which the pool's ownership rules order against every read.
unsafe impl BufferMemory for CountedDmabuf {
    fn kind(&self) -> MemoryKind {
        MemoryKind::Dmabuf
    }

    fn len(&self) -> usize {
        self.bytes.len()
    }

    fn cpu_ptr(&self) -> Option<NonNull<u8>> {
        NonNull::new(self.bytes.as_ptr().cast_mut())
    }

    fn cpu_writable(&self) -> bool {
        true
    }

    fn begin_cpu(&self, access: CpuAccess) {
        if access == CpuAccess::Read {
            self.windows.begun.fetch_add(1, Ordering::SeqCst);
        }
    }

    fn end_cpu(&self, access: CpuAccess) {
        if access == CpuAccess::Read {
            self.windows.ended.fetch_add(1, Ordering::SeqCst);
        }
    }
}

/// The host side: a one-buffer `FramePool<HostMeta>` over a counted dma-buf,
/// its frame holding the fixture's pixels and the host's metadata.
struct HostFrame {
    pool: FramePool<HostMeta>,
    lease: FrameLease<HostMeta>,
    windows: Windows,
}

fn host_frame(width: u32, height: u32, pixels: &[u8]) -> HostFrame {
    let format = grey(width, height);
    let layouts = packed_layouts(format.code, width, height, None, None).expect("layouts");
    let len = layouts.span().expect("span");
    let windows = Windows::default();
    let memory = CountedDmabuf {
        bytes: vec![0u8; len].into_boxed_slice(),
        windows: windows.clone(),
    };
    let pool: FramePool<HostMeta> = FramePool::new(
        BufferSize::new(len, 0),
        [Box::new(memory) as Box<dyn BufferMemory>],
    )
    .expect("pool");
    let mut lease = pool
        .acquire(FrameEntry::new(7, 1_000, format, layouts))
        .expect("acquire");
    lease
        .write()
        .expect("writable")
        .bytes()
        .get_mut(..pixels.len())
        .expect("buffer")
        .copy_from_slice(pixels);
    *lease.meta_mut().expect("sole lease") = HostMeta {
        sequence: 7,
        exposure_us: 8_000,
    };
    HostFrame {
        pool,
        lease,
        windows,
    }
}

/// What must hold across a detector call for it to have read the host's
/// buffer in place: the same buffer address, nothing acquired from the pool
/// or copied out of it, the lease still the only one, the metadata as the
/// host left it, and every read window opened during the call closed again.
struct InPlace {
    address: usize,
    acquired: usize,
    in_use: usize,
    copies: usize,
    windows: (usize, usize),
}

impl InPlace {
    fn before(host: &HostFrame) -> Self {
        let windows = host.windows.counts();
        assert_eq!(
            windows.0, windows.1,
            "a read window is open before the call"
        );
        let stats = host.pool.stats();
        Self {
            address: buffer_address(&host.lease),
            acquired: stats.acquired,
            in_use: stats.in_use,
            copies: COPY_INTO.copies(),
            windows,
        }
    }

    /// Runs `call` on the host frame and checks it read the frame in place,
    /// allocating fewer than `max_bytes` (a copy allocates the frame).
    fn run<R>(host: &HostFrame, name: &str, max_bytes: usize, call: impl FnOnce() -> R) -> R {
        let in_place = Self::before(host);
        let (out, bytes) = allocated_during(call);
        in_place.check(host, name);
        assert!(
            bytes <= max_bytes,
            "{name}: allocated {bytes} bytes (at most {max_bytes})"
        );
        out
    }

    fn check(self, host: &HostFrame, call: &str) {
        let (begun, ended) = host.windows.counts();
        assert!(
            begun > self.windows.0,
            "{call}: no CPU read window was opened"
        );
        assert_eq!(
            begun,
            ended,
            "{call}: {} read windows still open after the call",
            begun - ended
        );
        let stats = host.pool.stats();
        assert_eq!(
            stats.acquired, self.acquired,
            "{call}: a buffer was acquired"
        );
        assert_eq!(stats.in_use, self.in_use, "{call}: the pool's use changed");
        assert_eq!(
            COPY_INTO.copies(),
            self.copies,
            "{call}: the frame was copied"
        );
        assert_eq!(
            buffer_address(&host.lease),
            self.address,
            "{call}: the buffer moved"
        );
        assert!(host.lease.is_sole_owner(), "{call}: a lease was kept");
        assert_eq!(host.lease.meta().sequence, 7, "{call}: metadata changed");
        // Reading the address opened and closed one more window.
        assert_eq!(host.windows.counts().0, host.windows.counts().1);
    }
}

fn buffer_address<M>(lease: &FrameLease<M>) -> usize {
    lease.memory().cpu_ptr().expect("mapped").as_ptr() as usize
}

fn fixture() -> (u32, u32, Vec<u8>) {
    let (width, height, pixels) = pgm(WEBCAM);
    (width, height, pixels.to_vec())
}

fn aruco_config() -> ArucoDetectorConfig {
    ArucoDetectorConfig {
        dictionary: DICTIONARY,
        max_correction_bits: dictionary(DICTIONARY).max_correction_bits,
        ..ArucoDetectorConfig::default()
    }
}

#[test]
fn the_aruco_detector_reads_a_host_pool_frame_in_place() {
    let (width, height, pixels) = fixture();
    let unit = frame_from_visible_bytes(grey(width, height), 1_000, &pixels).expect("unit frame");
    let expected = ArucoDetector::new(aruco_config())
        .apply(&unit)
        .expect("unit detections");
    assert!(
        !expected.items.is_empty(),
        "the fixture has tags the detector finds"
    );

    let host = host_frame(width, height, &pixels);
    let frame_bytes = pixels.len();
    let mut detector = ArucoDetector::new(aruco_config());

    // The first call allocates the detector's own mask, a frame's worth.
    let found = InPlace::run(&host, "apply (first)", usize::MAX, || {
        detector.apply(&host.lease)
    })
    .expect("host detections");
    assert_eq!(found, expected);

    let found = InPlace::run(&host, "apply", frame_bytes / 4, || {
        detector.apply(&host.lease)
    })
    .expect("host detections");
    assert_eq!(found, expected);

    let output = InPlace::run(&host, "apply_with_report", frame_bytes / 4, || {
        detector.apply_with_report(&host.lease)
    })
    .expect("host detections with report");
    assert_eq!(output.detections, expected);

    // Warmed up, with its output storage reused, `apply_into` allocates
    // nothing at all.
    let mut into = Default::default();
    InPlace::run(&host, "apply_into (first)", frame_bytes / 4, || {
        detector.apply_into(&host.lease, &mut into)
    })
    .expect("host detections into");
    assert_eq!(into, expected);
    InPlace::run(&host, "apply_into", 0, || {
        detector.apply_into(&host.lease, &mut into)
    })
    .expect("host detections into");
    assert_eq!(into, expected);
}

fn tracked() -> TrackedTagDetector {
    let dict = dictionary(DICTIONARY);
    TrackedTagDetector::new(
        TrackedTagStages {
            mask: Default::default(),
            quads: CandidateQuadFinderConfig::default(),
            decoder: QuadDetectionDecoder::new(dict, dict.max_correction_bits),
            validator: MarkerValidator::new(dict, MarkerValidationConfig::DEFAULT),
            refiner: CornerRefiner::default(),
            edge_offset: SUBPIXEL_QUAD_EDGE_OFFSET,
        },
        TrackedTagConfig::default(),
    )
}

#[test]
fn the_tracked_detector_reads_a_host_pool_frame_in_place() {
    let (width, height, pixels) = fixture();
    let unit = frame_from_visible_bytes(grey(width, height), 1_000, &pixels).expect("unit frame");
    let host = host_frame(width, height, &pixels);

    for still in [false, true] {
        let (mut unit_detector, mut host_detector) = (tracked(), tracked());
        let (mut expected, mut found) = (TrackedTagOutput::default(), TrackedTagOutput::default());
        // Two frames: a full search, then a tracked one.
        for frame in 0..2 {
            let call = if still {
                "apply_still_frame_into"
            } else {
                "apply_frame_into"
            };
            let expected_report = if still {
                unit_detector.apply_still_frame_into(&unit, &mut expected)
            } else {
                unit_detector.apply_frame_into(&unit, &mut expected)
            }
            .expect("unit frame");
            // The first frame builds the detector's own levels.
            let max_bytes = if frame == 0 {
                usize::MAX
            } else {
                pixels.len() / 4
            };
            let report = InPlace::run(&host, call, max_bytes, || {
                if still {
                    host_detector.apply_still_frame_into(&host.lease, &mut found)
                } else {
                    host_detector.apply_frame_into(&host.lease, &mut found)
                }
            })
            .expect("host frame");
            assert_eq!(report, expected_report, "{call} frame {frame}");
            assert_eq!(found, expected, "{call} frame {frame}");
        }
        assert!(!expected.validated.kept.items.is_empty(), "tags found");
    }

    let mut unit_detector = tracked();
    let mut host_detector = tracked();
    for _ in 0..2 {
        let expected = unit_detector.measure_change(&unit).expect("unit change");
        let change = InPlace::run(&host, "measure_change", pixels.len() / 4, || {
            host_detector.measure_change(&host.lease)
        })
        .expect("host change");
        assert_eq!(change, expected);
    }
}

#[test]
fn borrowed_luma_reads_a_host_pool_frame_in_place() {
    let (width, height, pixels) = fixture();
    let host = host_frame(width, height, &pixels);
    let address = buffer_address(&host.lease);
    let (data, open) = InPlace::run(&host, "BorrowedLuma::with_frame", 0, || {
        BorrowedLuma::with_frame(&host.lease, |luma| {
            let (begun, ended) = host.windows.counts();
            (luma.data().as_ptr() as usize, begun - ended)
        })
    })
    .expect("luma");
    assert_eq!(data, address, "the luma is the host's buffer");
    assert_eq!(open, 1, "the read window is open while the view lives");
}
