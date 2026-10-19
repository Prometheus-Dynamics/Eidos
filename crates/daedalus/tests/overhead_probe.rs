//! Experiment (not for commit): the tracked template's tick against the
//! detector it wraps, on recorded frames with a half level.
mod common;
use std::sync::Arc;
use std::time::Instant;
use common::{compile, registry, run_graph};
use eidos_core::catalog::OpParams;
use eidos_core::{BufferPool, ColorSpace, FourCc, FrameLease, FrameMeta, MediaFormat, Resolution};
use eidos_daedalus::aruco::Dictionary;
use eidos_daedalus::templates::{TrackedDetectorTemplate, tracked_detector_graph};
use eidos_detectors::aruco::{TrackedTagArgs, TrackedTagOutput};
use eidos_detectors::catalog::TrackedDetectorParams;

#[test]
#[ignore]
fn overhead_probe() {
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
    let registry = registry();
    // Where a tick's time goes: handlers against the whole tick.
    {
        use daedalus::engine::{Engine, EngineConfig};
        use daedalus::runtime::MetricsLevel;
        let mut graph = Engine::new(EngineConfig::default().with_metrics_level(MetricsLevel::Timing))
            .unwrap()
            .compile_registry(&registry, tracked_detector_graph(&registry, &TrackedDetectorTemplate::new(Dictionary::AprilTag16h5, 8)).unwrap())
            .unwrap();
        let (mut total, mut handlers, mut unattributed, mut nodes) = (0f64, 0f64, 0f64, 0usize);
        let mut per_node: std::collections::BTreeMap<String, (f64, f64)> = Default::default();
        let mut node_min: std::collections::BTreeMap<String, f64> = Default::default();
        let mut node_calls: std::collections::BTreeMap<String, usize> = Default::default();
        for frame in &frames {
            graph.push_payload(eidos_daedalus::templates::ports::FRAME, styx_core::daedalus::shared_frame_payload(Arc::clone(frame)));
            let telemetry = graph.tick().unwrap();
            let _ = graph.take_payload(eidos_daedalus::templates::ports::DETECTIONS);
            let _ = graph.take_payload(eidos_daedalus::templates::ports::REJECTED);
            let _ = graph.take_payload(eidos_daedalus::templates::ports::REFINED_CORNERS);
            total += telemetry.graph_duration.as_secs_f64();
            unattributed += telemetry.unattributed_runtime_duration.as_secs_f64();
            nodes += telemetry.nodes_executed;
            for (index, m) in telemetry.node_metrics.iter() {
                handlers += m.handler_duration.as_secs_f64();
                let e = per_node.entry(format!("{index:?}")).or_default();
                e.0 += m.total_duration.as_secs_f64();
                e.1 += m.handler_duration.as_secs_f64();
                let t = m.total_duration.as_secs_f64();
                *node_calls.entry(format!("{index:?}")).or_default() += m.calls;
                let entry = node_min.entry(format!("{index:?}")).or_insert(f64::MAX);
                *entry = entry.min(t);
            }
        }
        let n = frames.len() as f64;
        eprintln!("GRAPH band runs {} fine_band_into {:.1} us/run", eidos_detectors::aruco::STAGE_PROBE[7].load(core::sync::atomic::Ordering::Relaxed), eidos_detectors::aruco::STAGE_PROBE[6].load(core::sync::atomic::Ordering::Relaxed) as f64 / 1e3 / eidos_detectors::aruco::STAGE_PROBE[7].load(core::sync::atomic::Ordering::Relaxed).max(1) as f64);
        eprintln!("TICK graph {:.1} us, handlers {:.1} us, unattributed {:.1} us, nodes {:.1}/tick", total / n * 1e6, handlers / n * 1e6, unattributed / n * 1e6, nodes as f64 / n);
        for (k, (t, hd)) in per_node {
            let calls = node_calls[&k];
            eprintln!("NODE {k}: calls {calls} avg/call {:.1} us total/frame {:.1} us", t / calls.max(1) as f64 * 1e6, t / n * 1e6);
            let _ = hd;
        }
    }
    {
        let mut graph = compile(&registry, tracked_detector_graph(&registry, &TrackedDetectorTemplate::new(Dictionary::AprilTag16h5, 8)).unwrap());
        for frame in &frames { run_graph(&mut graph, frame); }
        for slot in &eidos_daedalus::NODE_PROBE { slot.store(0, core::sync::atomic::Ordering::Relaxed); }
        for slot in &eidos_daedalus::NODE_CALLS { slot.store(0, core::sync::atomic::Ordering::Relaxed); }
        for slot in &eidos_detectors::aruco::STAGE_PROBE { slot.store(0, core::sync::atomic::Ordering::Relaxed); }
        let t = Instant::now();
        for frame in &frames { run_graph(&mut graph, frame); }
        let total = t.elapsed().as_secs_f64() * 1e6 / frames.len() as f64;
        let mut sum = 0.0;
        for (slot, name) in eidos_daedalus::NODE_PROBE_NAMES.iter().enumerate() {
            let us = eidos_daedalus::NODE_PROBE[slot].load(core::sync::atomic::Ordering::Relaxed) as f64 / 1e3 / frames.len() as f64;
            sum += us;
            let calls = eidos_daedalus::NODE_CALLS[slot].load(core::sync::atomic::Ordering::Relaxed);
            eprintln!("BODY {name}: {us:.1} us/tick calls {calls}");
        }
        for (slot, name) in [(12, "plan: shape check"), (13, "plan cue + band select"), (14, "plan_frame + band stage.get")] {
            eprintln!("PART {name}: {:.1} us/tick", eidos_daedalus::NODE_PROBE[slot].load(core::sync::atomic::Ordering::Relaxed) as f64 / 1e3 / frames.len() as f64);
        }
        eprintln!("PART tracker rebuilds: {} (band fill {:.1} us/tick); cached stage builds {}", eidos_daedalus::NODE_CALLS[12].load(core::sync::atomic::Ordering::Relaxed), eidos_daedalus::NODE_PROBE[15].load(core::sync::atomic::Ordering::Relaxed) as f64 / 1e3 / frames.len() as f64, eidos_daedalus::NODE_CALLS[15].load(core::sync::atomic::Ordering::Relaxed));
        eprintln!("GRAPH band runs {} fine_band_into {:.1} us/run", eidos_detectors::aruco::STAGE_PROBE[7].load(core::sync::atomic::Ordering::Relaxed), eidos_detectors::aruco::STAGE_PROBE[6].load(core::sync::atomic::Ordering::Relaxed) as f64 / 1e3 / eidos_detectors::aruco::STAGE_PROBE[7].load(core::sync::atomic::Ordering::Relaxed).max(1) as f64);
        for slot in &eidos_detectors::aruco::STAGE_PROBE { slot.store(0, core::sync::atomic::Ordering::Relaxed); }
        eprintln!("BODY sum {sum:.1} us/tick of tick {total:.1} us (runtime and outside bodies {:.1} us)", total - sum);
    }
    {
        let mut cue = eidos_temporal::FrameChangeCue::new(8);
        let t = Instant::now();
        for frame in &frames {
            let level = frame.pyramid_level(1).unwrap();
            let rows = eidos_frame::luma_source(level, eidos_frame::LumaPolicy::PreferNative).unwrap().rows().unwrap();
            let _ = cue.measure(rows).unwrap();
        }
        eprintln!("CUE direct measure {:.1} us/frame", t.elapsed().as_secs_f64() * 1e6 / frames.len() as f64);
    }
    for round in 0..3 {
        let mut graph = compile(&registry, tracked_detector_graph(&registry, &TrackedDetectorTemplate::new(Dictionary::AprilTag16h5, 8)).unwrap());
        let mut params = TrackedDetectorParams::from_params(&[]);
        params.dictionary = eidos_aruco::ArucoDictionaryKind::AprilTag16h5;
        params.full_search_every = 8;
        let mut direct = params.detector();
        let mut out = TrackedTagOutput::default();
        let (mut g, mut d) = (Vec::new(), Vec::new());
        let (mut gd, mut dd) = (0, 0);
        let (mut coarse_frames, mut band_frames, mut recovery_frames, mut full_frames) = (0, 0, 0, 0);
        for frame in &frames {
            run_graph(&mut graph, frame);
            let level = frame.pyramid_level(1).unwrap();
            direct.apply_into(TrackedTagArgs { frame, level }, &mut out).unwrap();
        }
        for slot in &eidos_detectors::aruco::STAGE_PROBE { slot.store(0, core::sync::atomic::Ordering::Relaxed); }
        for frame in &frames {
            let t = Instant::now();
            gd += run_graph(&mut graph, frame).detections.items.len();
            g.push(t.elapsed().as_secs_f64() * 1e3);
            let level = frame.pyramid_level(1).unwrap();
            let t = Instant::now();
            let report = direct.apply_into(TrackedTagArgs { frame, level }, &mut out).unwrap();
            if round == 0 {
                coarse_frames += usize::from(report.coarse_pixels > 0);
                band_frames += usize::from(report.fine_band.is_some());
                recovery_frames += usize::from(report.recovery_pass);
                full_frames += usize::from(report.plan.full_search.is_some());
            }
            d.push(t.elapsed().as_secs_f64() * 1e3);
            dd += out.validated.kept.items.len();
        }
        let mut diff: Vec<f64> = g.iter().zip(&d).map(|(a, b)| (a - b) * 1e3).collect();
        diff.sort_by(f64::total_cmp);
        eprintln!("round {round}: first tick graph {:.1} us direct {:.1} us; graph-direct per frame p10 {:.1} p50 {:.1} p90 {:.1} us", g[0] * 1e3, d[0] * 1e3, diff[n / 10], diff[n / 2], diff[n * 9 / 10]);
        let (gm, dm) = (g.iter().sum::<f64>() / n as f64 * 1e3, d.iter().sum::<f64>() / n as f64 * 1e3);
        eprintln!("round {round}: mean graph {gm:.1} us direct {dm:.1} us");
        g.sort_by(f64::total_cmp); d.sort_by(f64::total_cmp);
        if round == 0 {
            eprintln!("DIRECT frames: full {full_frames} coarse {coarse_frames} band {band_frames} recovery {recovery_frames}");
            let names = ["tracked windows pass (level+decode+frame windows)", "recovery pass", "full-search decode", "full-search frame windows", "coarse", "band"];
            for (slot, name) in names.iter().enumerate() {
                eprintln!("DIRECT {name}: {:.1} us/frame", eidos_detectors::aruco::STAGE_PROBE[slot].load(core::sync::atomic::Ordering::Relaxed) as f64 / 1e3 / n as f64);
            }
        }
        eprintln!("round {round}: graph p50 {:.3} p90 {:.3} | direct p50 {:.3} p90 {:.3} ms | detections {gd} vs {dd}", g[n/2], g[n*9/10], d[n/2], d[n*9/10]);
    }
}
