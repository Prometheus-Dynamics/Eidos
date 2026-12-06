//! End-to-end graph and steady-state allocation tests for `eidos:depth.stereo`,
//! `eidos:export.map_json`, and `eidos:export.depth_json`.

mod common;

use std::sync::Arc;

use common::alloc::{CountingAllocator, allocations_during, exclusive};
use common::{TestGraph, compile, registry};
use daedalus::layers::graph::Lit;
use daedalus_cpu::Ctx;
use eidos_core::{
    ColorRange, ColorSpace, FourCc, FrameLease, MediaFormat, Resolution, frame_from_visible_bytes,
};
use eidos_daedalus::ids;
use eidos_daedalus::stereo_export::{
    StereoAlgorithm, StereoDepthConfig, StereoDepthState, depth_stereo,
};

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

fn stereo_pair(w: u32, h: u32, shift_px: usize, seq: u64) -> (Arc<FrameLease>, Arc<FrameLease>) {
    let format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(w, h).unwrap(),
        ColorSpace::Unknown,
        ColorRange::Full,
    );
    let mut left = vec![0u8; (w * h) as usize];
    let mut right = vec![0u8; (w * h) as usize];
    for y in 0..h as usize {
        for x in 0..w as usize {
            let mut hash = ((x as u32).wrapping_mul(0x9E37_79B1))
                ^ ((y as u32).wrapping_mul(0x85EB_CA77))
                ^ 17;
            hash ^= hash >> 15;
            hash = hash.wrapping_mul(0x2C1B_3C6D);
            let val = (32 + (hash % 192)) as u8;
            left[y * w as usize + x] = val;
            if x >= shift_px {
                right[y * w as usize + (x - shift_px)] = val;
            }
        }
    }
    let lf = frame_from_visible_bytes(format, seq * 33_000_000, &left).unwrap();
    let rf = frame_from_visible_bytes(format, seq * 33_000_000, &right).unwrap();
    (Arc::new(lf), Arc::new(rf))
}

#[test]
fn stereo_depth_graph_emits_depth_preview_and_depth_json_for_sgbm_and_bm() {
    let _exclusive = exclusive();
    let registry = registry();
    let (lf, rf) = stereo_pair(160, 120, 12, 1);

    for algo in ["sgbm", "bm"] {
        let mut b = TestGraph::new();
        b.host_frame_input("left", false);
        b.host_frame_input("right", false);
        b.add_node(ids::DEPTH_STEREO, "stereo");
        b.from_host("left", "stereo", "left");
        b.from_host("right", "stereo", "right");
        b.set_const("stereo", "algorithm", Lit::Str(algo.to_owned()));
        b.set_const("stereo", "num_disparities", Lit::Int(32));
        b.set_const("stereo", "block_size", Lit::Int(5));
        b.set_const("stereo", "baseline_m", Lit::Float(0.1));
        b.set_const("stereo", "focal_px", Lit::Float(240.0));
        b.set_const("stereo", "min_depth_m", Lit::Float(0.2));
        b.set_const("stereo", "max_depth_m", Lit::Float(6.0));
        b.set_const("stereo", "preview", Lit::Bool(true));

        b.add_node(ids::DEPTH_JSON, "export");
        b.connect("stereo", "depth", "export", "depth");
        b.set_const("export", "stride", Lit::Int(4));
        b.set_const("export", "max_points", Lit::Int(512));
        b.set_const("export", "min_m", Lit::Float(0.2));
        b.set_const("export", "max_m", Lit::Float(6.0));
        b.set_const("export", "focal_px", Lit::Float(240.0));
        b.set_const("export", "world_frame", Lit::Bool(false));

        b.to_host("stereo", "preview", "preview");
        b.to_host("export", "json", "json");

        let mut host = compile(&registry, b.build());
        common::feed_frame(host.host(), "left", &lf);
        common::feed_frame(host.host(), "right", &rf);
        let report = host.step().expect("step");
        assert_eq!(report.faults, 0, "algo={algo} faulted: {report:?}");

        let preview = host
            .host()
            .take_value("preview")
            .expect("take preview")
            .expect("preview output");
        assert!(preview.bytes().is_some() || preview.foreign_handle().is_some());

        let json_str = host
            .host()
            .take::<String>("json")
            .expect("take json")
            .expect("json output");
        let parsed: serde_json::Value = serde_json::from_str(&json_str).expect("valid depth json");
        assert_eq!(parsed["width"], 160);
        assert_eq!(parsed["height"], 120);
        let pts = parsed["points"].as_array().expect("points array");
        assert!(!pts.is_empty(), "algo={algo} should emit 3D points");
        assert!(pts.len() <= 512);
        let mean_z = pts.iter().map(|p| p[2].as_f64().unwrap()).sum::<f64>() / pts.len() as f64;
        assert!(
            (mean_z - 2.0).abs() < 0.3,
            "algo={algo} expected depth near 2.0 m, got {mean_z:.3} m"
        );
    }
}

#[test]
fn stereo_depth_allocates_nothing_once_warm() {
    let _exclusive = exclusive();
    let (lf, rf) = stereo_pair(160, 120, 12, 1);
    let left = common::styx_frame(&lf);
    let right = common::styx_frame(&rf);
    let ctx = Ctx::new();

    for algorithm in [StereoAlgorithm::Sgbm, StereoAlgorithm::Bm] {
        let mut state = StereoDepthState::default();
        let cfg = StereoDepthConfig {
            algorithm,
            num_disparities: 32,
            block_size: 5,
            baseline_m: 0.1,
            focal_px: 240.0,
            preview: true,
            ..StereoDepthConfig::default()
        };
        // Warm up matcher scratch, OutputPool, and 4-slot preview FramePool.
        for _ in 0..3 {
            let out = depth_stereo(&ctx, &left, &right, None, cfg, &mut state).expect("warmup");
            drop(out);
        }
        let (allocs, result) = allocations_during(|| {
            for _ in 0..5 {
                let out = depth_stereo(&ctx, &left, &right, None, cfg, &mut state)?;
                drop(out);
            }
            Ok::<(), daedalus_cpu_author::Fault>(())
        });
        assert!(result.is_ok(), "algo={algorithm:?} failed: {result:?}");
        assert_eq!(
            allocs, 0,
            "algo={algorithm:?} allocated {allocs} times in 5 warm frames"
        );
    }
}

#[test]
fn live_map_to_map_json_graph_plans_and_emits_valid_json() {
    let _exclusive = exclusive();
    let registry = registry();
    let frame = Arc::new(common::marker_scene(
        eidos_aruco::ArucoDictionaryKind::AprilTag36h11,
        &[1, 2, 3],
        640,
        400,
        0,
        33_000_000,
    ));

    let mut b = TestGraph::new();
    b.host_frame_input("frame", false);
    b.add_node(ids::APRILTAG_POSE, "det");
    b.from_host("frame", "det", "frame");
    b.set_const("det", "family", Lit::Str("apriltag_36h11".to_owned()));
    b.set_const("det", "draw_overlay", Lit::Bool(false));

    b.add_node(ids::LIVE_MAP, "map");
    b.from_host("frame", "map", "frame");
    b.connect("det", "detections", "map", "detections");
    b.connect("det", "refined_corners", "map", "refined_corners");

    b.add_node(ids::MAP_JSON, "map_json");
    b.connect("map", "pose", "map_json", "pose");
    b.connect("map", "snapshot", "map_json", "snapshot");
    b.connect("map", "delta", "map_json", "delta");
    b.set_const("map_json", "max_points", Lit::Int(500));
    b.set_const("map_json", "max_keyframes", Lit::Int(50));
    b.to_host("map_json", "json", "json");

    let mut host = compile(&registry, b.build());
    common::feed_frame(host.host(), "frame", &frame);
    let report = host.step().expect("step");
    assert_eq!(report.faults, 0, "map_json graph faulted: {report:?}");
    let json_str = host
        .host()
        .take::<String>("json")
        .expect("take json")
        .expect("json");
    let parsed: serde_json::Value = serde_json::from_str(&json_str).expect("valid map_json");
    assert!(parsed["state"].is_string());
    assert!(parsed["pose"].is_object());
    assert!(parsed["points"].is_array());
    assert!(parsed["keyframes"].is_array());
    assert!(parsed["tags"].is_array());
}
