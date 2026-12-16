//! End-to-end single-camera monocular keyframe depth tests:
//! `styx:frame` -> `eidos:mapping.live_map` -> `eidos:dense.map` -> `eidos:export.depth_json`.
//!
//! Verifies:
//! 1. `eidos:dense.map` and `eidos:export.depth_json` automatically adopt the
//!    camera intrinsics carried in `eidos:map_pose` (`pose.camera`) even when
//!    their optional `calibration` / `camera` ports are left unwired.
//! 2. A stationary single camera produces zero fake depth maps / points.
//! 3. A translating single camera produces real monocular keyframe depth maps
//!    and valid metric 3D point clouds via `eidos:export.depth_json`.

mod common;

use std::sync::Arc;

use common::{TestGraph, compile, registry};
use daedalus::layers::graph::{EdgePolicyDoc, Lit};
use eidos_aruco::ArucoDictionaryKind;
use eidos_core::{
    ColorRange, ColorSpace, FourCc, FrameLease, FrameLeaseCompat as _, MediaFormat, Resolution,
    allocate_host_frame,
};
use eidos_daedalus::dense::DenseTiming;
use eidos_daedalus::ids;
use eidos_daedalus::mapping::MapPose;
use eidos_daedalus::types::CameraCalibration;

const WIDTH: u32 = 640;
const HEIGHT: u32 = 400;
const FOCAL: f64 = 500.0;
const NEAR_M: f64 = 1.2;
const FAR_M: f64 = 3.0;
const TAG_SIDE_M: f64 = 0.1651;
const TAG_CENTRES: [(u32, f64, f64); 2] = [(1, -0.22, 0.0), (2, 0.22, 0.0)];
const FRAME_NS: u64 = 33_333_333;

fn value_noise(x: f64, y: f64, cell: f64, seed: u32) -> f64 {
    let lattice = |i: i64, j: i64| -> f64 {
        let mut h = (i as u32).wrapping_mul(0x9E37_79B1)
            ^ (j as u32).wrapping_mul(0x85EB_CA77)
            ^ seed.wrapping_mul(0xC2B2_AE3D);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2C1B_3C6D);
        h ^= h >> 12;
        f64::from(h & 0xFF)
    };
    let (gx, gy) = (x / cell, y / cell);
    let (i, j) = (gx.floor() as i64, gy.floor() as i64);
    let smooth = |t: f64| t * t * (3.0 - 2.0 * t);
    let (u, v) = (smooth(gx - gx.floor()), smooth(gy - gy.floor()));
    let top = lattice(i, j) * (1.0 - u) + lattice(i + 1, j) * u;
    let bottom = lattice(i, j + 1) * (1.0 - u) + lattice(i + 1, j + 1) * u;
    top * (1.0 - v) + bottom * v
}

fn texture(x: f64, y: f64) -> f64 {
    0.5 * value_noise(x, y, 40.0, 1)
        + 0.3 * value_noise(x, y, 13.0, 2)
        + 0.2 * value_noise(x, y, 5.0, 3)
}

fn tag_level(
    grid: &eidos_aruco::BitGrid,
    cells: usize,
    centre: (f64, f64),
    x: f64,
    y: f64,
) -> Option<u8> {
    let half = TAG_SIDE_M / 2.0;
    let (u, v) = (x - (centre.0 - half), y - (centre.1 - half));
    if !(0.0..TAG_SIDE_M).contains(&u) || !(0.0..TAG_SIDE_M).contains(&v) {
        return None;
    }
    let cell = TAG_SIDE_M / cells as f64;
    let (cx, cy) = ((u / cell) as usize, (v / cell) as usize);
    let border = cx == 0 || cy == 0 || cx == cells - 1 || cy == cells - 1;
    let white = !border && grid.bit(cx - 1, cy - 1);
    Some(if white { 240 } else { 15 })
}

fn scene_frame(camera_x: f64, index: usize) -> Arc<FrameLease> {
    let dictionary = eidos_aruco::dictionary(ArucoDictionaryKind::AprilTag36h11);
    let cells = usize::from(dictionary.marker_size) + 2;
    let grids: Vec<(eidos_aruco::BitGrid, (f64, f64))> = TAG_CENTRES
        .iter()
        .map(|&(id, x, y)| {
            (
                eidos_aruco::BitGrid::from_marker(dictionary, id, 0).expect("marker"),
                (x, y),
            )
        })
        .collect();
    let (cx, cy) = (f64::from(WIDTH) / 2.0, f64::from(HEIGHT) / 2.0);
    let format = MediaFormat::new(
        FourCc::R8,
        Resolution::new(WIDTH, HEIGHT).expect("resolution"),
        ColorSpace::Unknown,
        ColorRange::Full,
    );
    let mut frame =
        allocate_host_frame(format, index as u64 * FRAME_NS, None, None).expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..WIDTH as usize].iter_mut().enumerate() {
                let (px, py) = (x as f64, y as f64);
                let near_x = (px - cx) * NEAR_M / FOCAL + camera_x;
                let near_y = (py - cy) * NEAR_M / FOCAL;
                if let Some(level) = grids
                    .iter()
                    .find_map(|(g, c)| tag_level(g, cells, *c, near_x, near_y))
                {
                    *value = level;
                } else if near_x.abs() < 0.45 && near_y.abs() < 0.28 {
                    *value = (texture(near_x * 320.0, near_y * 320.0) * 0.8 + 40.0) as u8;
                } else {
                    let far_x = (px - cx) * FAR_M / FOCAL + camera_x;
                    let far_y = (py - cy) * FAR_M / FOCAL;
                    *value =
                        (texture(far_x * 320.0 + 97.0, far_y * 320.0 + 31.0) * 0.7 + 75.0) as u8;
                }
            }
        });
    Arc::new(frame)
}

fn camera_calibration() -> CameraCalibration {
    CameraCalibration {
        fx: FOCAL,
        fy: FOCAL,
        cx: f64::from(WIDTH) / 2.0,
        cy: f64::from(HEIGHT) / 2.0,
        width: WIDTH,
        height: HEIGHT,
        ..CameraCalibration::default()
    }
}

fn build_monocular_depth_graph(world_frame: bool) -> daedalus::layers::graph::GraphBody {
    let mut b = TestGraph::new();
    b.host_frame_input("frame", false);

    b.add_node(ids::LIVE_MAP, "live_map");
    b.from_host("frame", "live_map", "frame");
    b.set_const(
        "live_map",
        "calibration",
        common::host_value_to_lit(camera_calibration().to_host_value()),
    );
    b.set_const("live_map", "tag_size_m", Lit::Float(TAG_SIDE_M));
    b.set_const(
        "live_map",
        "dictionary",
        Lit::Str("apriltag_36h11".to_owned()),
    );

    // Intentionally leave `dense_map.calibration` and `depth_json.camera`
    // unwired so both nodes must adopt `pose.camera` from `live_map`.
    b.add_node(ids::DENSE_MAP, "dense_map");
    b.from_host("frame", "dense_map", "frame");
    b.connect("live_map", "pose", "dense_map", "pose");
    b.set_const("dense_map", "key_every", Lit::Int(4));
    b.set_const("dense_map", "min_depth_m", Lit::Float(0.3));
    b.set_const("dense_map", "max_depth_m", Lit::Float(6.0));
    b.set_const("dense_map", "planes", Lit::Int(48));
    b.set_const("dense_map", "sweep_up", Lit::Bool(false));
    b.set_const("dense_map", "mesh_hz", Lit::Float(0.0));
    b.set_const("dense_map", "depth_hz", Lit::Float(10.0));
    b.set_const("dense_map", "budget_ms", Lit::Float(0.0));

    b.add_node(ids::DEPTH_JSON, "depth_json");
    b.connect("dense_map", "depth", "depth_json", "depth");
    b.connect("live_map", "pose", "depth_json", "pose");
    b.set_const("depth_json", "stride", Lit::Int(1));
    b.set_const("depth_json", "max_points", Lit::Int(2048));
    b.set_const("depth_json", "min_m", Lit::Float(0.3));
    b.set_const("depth_json", "max_m", Lit::Float(6.0));
    b.set_const("depth_json", "world_frame", Lit::Bool(world_frame));

    b.to_host("live_map", "pose", "pose");
    b.to_host("dense_map", "timing", "dense_timing");
    b.to_host("depth_json", "json", "depth_json");
    let mut graph = b.build();
    // High-rate pose -> lower-rate keyframe depth_json uses LatestOnly policy.
    for edge in &mut graph.edges {
        if edge.from.port == "pose"
            && edge.to.port == "pose"
            && graph.nodes[edge.to.node as usize].id == ids::DEPTH_JSON
        {
            edge.policy = EdgePolicyDoc::LatestOnly;
        }
    }
    graph
}

#[test]
fn stationary_single_camera_emits_zero_fake_depth_points() {
    let reg = registry();
    let mut host = compile(&reg, build_monocular_depth_graph(false));
    let static_frame = scene_frame(0.0, 0);

    let mut posed_ticks = 0usize;
    let mut depth_emits = 0usize;
    let mut last_timing: Option<DenseTiming> = None;

    for i in 0..35usize {
        let f = if i == 0 {
            Arc::clone(&static_frame)
        } else {
            scene_frame(0.0, i)
        };
        common::feed_frame(host.host(), "frame", &f);
        let report = host.step().expect("step");
        assert_eq!(report.faults, 0, "tick {i} faulted: {report:?}");

        let pose: MapPose = host.host().take("pose").expect("take pose").expect("pose");
        if pose.estimate.is_some() {
            posed_ticks += 1;
        }
        let timing: DenseTiming = host
            .host()
            .take("dense_timing")
            .expect("take timing")
            .expect("timing");
        assert_ne!(
            timing.state, "waiting",
            "dense.map must adopt pose.camera without an explicit calibration wire"
        );
        last_timing = Some(timing);

        if let Some(json_str) = host.host().take::<String>("depth_json").expect("take json") {
            let parsed: serde_json::Value = serde_json::from_str(&json_str).expect("valid json");
            let pts = parsed["points"].as_array().expect("points array");
            if !pts.is_empty() {
                depth_emits += 1;
            }
        }
    }

    assert!(posed_ticks >= 30, "live_map should lock pose on tags");
    assert_eq!(
        depth_emits, 0,
        "stationary single camera must emit zero fake depth points"
    );
    let timing = last_timing.expect("timing");
    assert_eq!(timing.keyframes, 0, "stationary camera sweeps no keyframes");
}

#[test]
fn translating_single_camera_live_map_to_dense_map_to_depth_json_emits_real_metric_3d_points() {
    let reg = registry();
    // Use camera-frame unprojection (`world_frame: false`) so we can assert
    // exact metric Z directly against the synthetic scene's 1.2 m / 3.0 m planes.
    let mut host = compile(&reg, build_monocular_depth_graph(false));

    let mut depth_jsons: Vec<serde_json::Value> = Vec::new();
    let mut last_timing: Option<DenseTiming> = None;

    // Translate smoothly by 1.2 cm/frame across 45 frames (~54 cm total baseline).
    for i in 0..45usize {
        let camera_x = (i as f64 - 22.0) * 0.012;
        let f = scene_frame(camera_x, i);
        common::feed_frame(host.host(), "frame", &f);
        let report = host.step().expect("step");
        assert_eq!(report.faults, 0, "tick {i} faulted: {report:?}");

        let timing: DenseTiming = host
            .host()
            .take("dense_timing")
            .expect("take timing")
            .expect("timing");
        assert_ne!(
            timing.state, "waiting",
            "dense.map must adopt pose.camera without an explicit calibration wire"
        );
        last_timing = Some(timing);

        if let Some(json_str) = host.host().take::<String>("depth_json").expect("take json") {
            let parsed: serde_json::Value = serde_json::from_str(&json_str).expect("valid json");
            depth_jsons.push(parsed);
        }
    }

    let timing = last_timing.expect("timing");
    assert!(
        timing.keyframes >= 1,
        "translating single camera must complete at least 1 keyframe: {timing:?}"
    );
    assert!(
        !depth_jsons.is_empty(),
        "export.depth_json must fire from dense.map monocular keyframe depth: {timing:?}"
    );

    let best = depth_jsons
        .iter()
        .max_by_key(|v| v["points"].as_array().map_or(0, Vec::len))
        .expect("at least one depth json");
    let pts = best["points"].as_array().expect("points array");
    assert!(
        pts.len() >= 100,
        "expected >= 100 real 3D monocular depth points, got {} (timing={timing:?})",
        pts.len()
    );

    // Every emitted 3D point must be finite and have a realistic metric Z
    // within the scene's depth range (near plane 1.2 m, far plane 3.0 m).
    let mut zs: Vec<f64> = Vec::with_capacity(pts.len());
    let mut in_scene_band = 0usize;
    for p in pts {
        let arr = p.as_array().expect("[x,y,z,r,g,b]");
        assert_eq!(arr.len(), 6);
        let x = arr[0].as_f64().expect("x");
        let y = arr[1].as_f64().expect("y");
        let z = arr[2].as_f64().expect("z");
        assert!(x.is_finite() && y.is_finite() && z.is_finite());
        assert!((0.3..=6.0).contains(&z), "depth out of range: {z}");
        if (0.8..=3.8).contains(&z) {
            in_scene_band += 1;
        }
        zs.push(z);
    }
    zs.sort_by(f64::total_cmp);
    let median_z = zs[zs.len() / 2];
    let in_band_ratio = in_scene_band as f64 / pts.len() as f64;
    assert!(
        in_band_ratio >= 0.70,
        "expected >= 70% of points in [0.8, 3.8] m scene band, got {:.1}% (median_z={median_z:.2} m)",
        in_band_ratio * 100.0
    );
    assert!(
        (0.9..=3.5).contains(&median_z),
        "expected median monocular depth between 0.9 m and 3.5 m, got {median_z:.2} m"
    );
}

/// Keyframe steps per tick in the budgeted test: the first keyframe's depth
/// comes out a dozen ticks after its neighbour window closes.
const STEPS_PER_TICK: u32 = 200;

#[test]
fn default_budgeted_dense_map_emits_monocular_depth_json_without_calibration_wire() {
    let reg = registry();
    let mut b = TestGraph::new();
    b.host_frame_input("frame", false);

    b.add_node(ids::LIVE_MAP, "live_map");
    b.from_host("frame", "live_map", "frame");
    b.set_const(
        "live_map",
        "calibration",
        common::host_value_to_lit(camera_calibration().to_host_value()),
    );
    b.set_const("live_map", "tag_size_m", Lit::Float(TAG_SIDE_M));
    b.set_const(
        "live_map",
        "dictionary",
        Lit::Str("apriltag_36h11".to_owned()),
    );

    // Budgeted incremental pacing + `pose.camera` adoption + the default
    // `depth_hz` emission, end-to-end. The one override is the budget's unit:
    // `budget_steps` runs the same incremental path as the default
    // `budget_ms = 2.0`, but the deadline is a step count, so the result does
    // not depend on the build or the host's load. (A keyframe here is about
    // 2,000-2,600 steps: ~25 ms of release CPU, but ~0.4 s or more in a debug
    // build, more than 160 ticks of 2 ms can hold.)
    b.add_node(ids::DENSE_MAP, "dense_map");
    b.from_host("frame", "dense_map", "frame");
    b.connect("live_map", "pose", "dense_map", "pose");
    b.set_const(
        "dense_map",
        "budget_steps",
        Lit::Int(i64::from(STEPS_PER_TICK)),
    );

    b.add_node(ids::DEPTH_JSON, "depth_json");
    b.connect("dense_map", "depth", "depth_json", "depth");
    b.connect("live_map", "pose", "depth_json", "pose");
    b.set_const("depth_json", "min_m", Lit::Float(0.3));
    b.set_const("depth_json", "max_m", Lit::Float(8.0));
    b.set_const("depth_json", "world_frame", Lit::Bool(false));

    b.to_host("dense_map", "timing", "dense_timing");
    b.to_host("depth_json", "json", "depth_json");

    let mut graph = b.build();
    for edge in &mut graph.edges {
        if edge.from.port == "pose"
            && edge.to.port == "pose"
            && graph.nodes[edge.to.node as usize].id == ids::DEPTH_JSON
        {
            edge.policy = EdgePolicyDoc::LatestOnly;
        }
    }
    let mut host = compile(&reg, graph);
    let mut emitted_points = 0usize;
    let mut last_timing: Option<DenseTiming> = None;
    for i in 0..160usize {
        // Gentle sweep +/-0.24 m keeping both tags cleanly inside the 640x400 FOV.
        let phase = (i as f64 / 80.0) * std::f64::consts::PI;
        let camera_x = -0.24 * phase.cos();
        let f = scene_frame(camera_x, i);
        common::feed_frame(host.host(), "frame", &f);
        let report = host.step().expect("step");
        assert_eq!(report.faults, 0, "tick {i} faulted: {report:?}");

        let timing: DenseTiming = host
            .host()
            .take("dense_timing")
            .expect("take timing")
            .expect("timing");
        assert_ne!(timing.state, "waiting");
        assert_eq!(timing.budget_steps, u64::from(STEPS_PER_TICK));
        last_timing = Some(timing);

        if let Some(json_str) = host.host().take::<String>("depth_json").expect("take json") {
            let parsed: serde_json::Value = serde_json::from_str(&json_str).expect("valid json");
            let pts = parsed["points"].as_array().expect("points array");
            emitted_points = emitted_points.max(pts.len());
        }
    }
    assert!(
        emitted_points >= 50,
        "budgeted default dense.map -> export.depth_json must emit real 3D points, got {emitted_points} (timing={last_timing:?})"
    );
}
