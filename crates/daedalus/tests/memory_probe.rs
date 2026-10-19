#![allow(unsafe_code)]
//! Experiment (not for commit): live heap of the tracked template against
//! the detector it wraps, after a warm run on recorded frames.
mod common;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::Arc;
use std::sync::atomic::{AtomicIsize, Ordering};
use common::{compile, registry, run_graph};
use eidos_core::catalog::OpParams;
use eidos_core::{BufferPool, ColorSpace, FourCc, FrameLease, FrameMeta, MediaFormat, Resolution};
use eidos_daedalus::aruco::Dictionary;
use eidos_daedalus::templates::{TrackedDetectorTemplate, tracked_detector_graph};
use eidos_detectors::aruco::{TrackedTagArgs, TrackedTagOutput};
use eidos_detectors::catalog::TrackedDetectorParams;

struct Counting;
static LIVE: AtomicIsize = AtomicIsize::new(0);
static PEAK: AtomicIsize = AtomicIsize::new(0);
static SLOT: [AtomicIsize; 13] = [const { AtomicIsize::new(0) }; 13];
fn slot() -> &'static AtomicIsize { &SLOT[eidos_daedalus::NODE_CURRENT.load(Ordering::Relaxed).min(12)] }
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        slot().fetch_add(l.size() as isize, Ordering::Relaxed);
        let n = LIVE.fetch_add(l.size() as isize, Ordering::Relaxed) + l.size() as isize;
        PEAK.fetch_max(n, Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        slot().fetch_sub(l.size() as isize, Ordering::Relaxed);
        LIVE.fetch_sub(l.size() as isize, Ordering::Relaxed);
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, new: usize) -> *mut u8 {
        slot().fetch_add(new as isize - l.size() as isize, Ordering::Relaxed);
        let n = LIVE.fetch_add(new as isize - l.size() as isize, Ordering::Relaxed) + new as isize - l.size() as isize;
        PEAK.fetch_max(n, Ordering::Relaxed);
        unsafe { System.realloc(p, l, new) }
    }
}
#[global_allocator]
static A: Counting = Counting;

#[test]
#[ignore]
fn memory_probe() {
    let path = std::env::var("ROOM_RAW").expect("ROOM_RAW");
    let (w, h) = (1280usize, 800usize);
    let bytes = std::fs::read(path).expect("raw");
    let n = (bytes.len() / (w * h)).min(100);
    let pool = BufferPool::with_limits(8, w * h, 8);
    let frames: Vec<Arc<FrameLease>> = (0..n).map(|i| {
        let mut buffer = pool.lease();
        buffer.resize(w * h);
        buffer.as_mut_slice().copy_from_slice(&bytes[i * w * h..(i + 1) * w * h]);
        let format = MediaFormat::new(FourCc::GREY, Resolution::new(w as u32, h as u32).unwrap(), ColorSpace::Unknown);
        Arc::new(FrameLease::single_plane(FrameMeta::new(format, i as u64 + 1), buffer, w * h, w).with_box_pyramid(1, 1).unwrap())
    }).collect();
    drop(bytes);
    let registry = registry();
    let mb = |b: isize| b as f64 / 1e6;

    for kind in [eidos_aruco::ArucoDictionaryKind::AprilTag16h5, eidos_aruco::ArucoDictionaryKind::AprilTag36h11] {
        let dict = eidos_aruco::dictionary(kind);
        let b = LIVE.load(Ordering::Relaxed);
        let d = eidos_aruco::QuadDecoder::new(dict);
        let t = LIVE.load(Ordering::Relaxed);
        let d = d.max_correction_bits(dict.max_correction_bits);
        let c = LIVE.load(Ordering::Relaxed);
        let full = eidos_aruco::QuadDetectionDecoder::new_with_policy(dict, dict.max_correction_bits, eidos_aruco::QuadDecodePolicy::ADAPTIVE);
        let f = LIVE.load(Ordering::Relaxed);
        eprintln!("DECODER {kind:?}: QuadDecoder::new {:.3} MB, after max_correction_bits {:.3} MB, QuadDetectionDecoder {:.3} MB", mb(t - b), mb(c - b), mb(f - c));
        drop((d, full));
    }
    let base = LIVE.load(Ordering::Relaxed);
    let mut params = TrackedDetectorParams::from_params(&[]);
    params.dictionary = eidos_aruco::ArucoDictionaryKind::AprilTag16h5;
    params.full_search_every = 8;
    let mut direct = params.detector();
    let mut out = TrackedTagOutput::default();
    let built = LIVE.load(Ordering::Relaxed);
    PEAK.store(built, Ordering::Relaxed);
    for frame in &frames {
        let level = frame.pyramid_level(1).unwrap();
        direct.apply_into(TrackedTagArgs { frame, level }, &mut out).unwrap();
    }
    eprintln!("DIRECT built {:.2} MB, warm {:.2} MB, peak {:.2} MB", mb(built - base), mb(LIVE.load(Ordering::Relaxed) - base), mb(PEAK.load(Ordering::Relaxed) - base));
    drop(direct); drop(out);

    let base = LIVE.load(Ordering::Relaxed);
    let mut graph = compile(&registry, tracked_detector_graph(&registry, &TrackedDetectorTemplate::new(Dictionary::AprilTag16h5, 8)).unwrap());
    let built = LIVE.load(Ordering::Relaxed);
    PEAK.store(built, Ordering::Relaxed);
    for s in &SLOT { s.store(0, Ordering::Relaxed); }
    for frame in &frames { run_graph(&mut graph, frame); }
    let mut names = eidos_daedalus::NODE_PROBE_NAMES.to_vec(); names.push("outside node bodies");
    for (i, name) in names.iter().enumerate() { eprintln!("SLOT {name}: {:.3} MB", mb(SLOT[i].load(Ordering::Relaxed))); }
    eprintln!("GRAPH built {:.2} MB, warm {:.2} MB, peak {:.2} MB", mb(built - base), mb(LIVE.load(Ordering::Relaxed) - base), mb(PEAK.load(Ordering::Relaxed) - base));
}
