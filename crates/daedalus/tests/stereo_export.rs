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
    SplitSbsConfig, SplitSbsState, StereoAlgorithm, StereoDepthConfig, StereoDepthState,
    depth_stereo, split_sbs,
};
use eidos_daedalus::types::{CameraCalibration, FrameStamp};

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
            let out =
                depth_stereo(&ctx, &left, &right, None, None, cfg, &mut state).expect("warmup");
            drop(out);
        }
        let (allocs, result) = allocations_during(|| {
            for _ in 0..5 {
                let out = depth_stereo(&ctx, &left, &right, None, None, cfg, &mut state)?;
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

fn sbs_frame_from_luma_eyes(
    eye_w: u32,
    eye_h: u32,
    left_luma: &[u8],
    right_luma: &[u8],
    fourcc: FourCc,
    ts_ns: u64,
    seq: u64,
) -> Arc<FrameLease> {
    let full_w = eye_w * 2;
    let format = MediaFormat::new(
        fourcc,
        Resolution::new(full_w, eye_h).unwrap(),
        ColorSpace::Unknown,
        ColorRange::Full,
    );
    let mut bytes = match fourcc {
        FourCc::GREY | FourCc::R8 => vec![0u8; (full_w * eye_h) as usize],
        FourCc::YUYV => vec![0u8; (full_w * eye_h * 2) as usize],
        FourCc::RG24 | FourCc::RGB3 => vec![0u8; (full_w * eye_h * 3) as usize],
        other => panic!("unsupported test fourcc {other}"),
    };
    for y in 0..eye_h as usize {
        for x in 0..full_w as usize {
            let luma = if x < eye_w as usize {
                left_luma[y * eye_w as usize + x]
            } else {
                right_luma[y * eye_w as usize + (x - eye_w as usize)]
            };
            let idx = y * full_w as usize + x;
            match fourcc {
                FourCc::GREY | FourCc::R8 => bytes[idx] = luma,
                FourCc::YUYV => {
                    bytes[idx * 2] = luma;
                    bytes[idx * 2 + 1] = 128;
                }
                FourCc::RG24 | FourCc::RGB3 => {
                    bytes[idx * 3] = luma;
                    bytes[idx * 3 + 1] = luma;
                    bytes[idx * 3 + 2] = luma;
                }
                _ => unreachable!(),
            }
        }
    }
    let mut lease = frame_from_visible_bytes(format, ts_ns, &bytes).unwrap();
    // Preserve explicit sequence in FrameLease metadata if supported; build via FramePool/entry if needed.
    if seq > 0 {
        let layouts = eidos_core::eidos_packed_layouts(fourcc, full_w, eye_h, None, None).unwrap();
        let span = layouts.span().unwrap();
        let pool =
            eidos_core::FramePool::<()>::host(1, eidos_core::BufferSize::new(span, 0)).unwrap();
        let entry = eidos_core::FrameEntry::new(seq, ts_ns, format, layouts);
        let mut pooled = pool.acquire(entry).unwrap();
        {
            let mut planes = pooled.write().unwrap();
            let plane = planes.plane(0).unwrap();
            let row_bytes = bytes.len() / eye_h as usize;
            for y in 0..eye_h as usize {
                plane.data[y * plane.stride..y * plane.stride + row_bytes]
                    .copy_from_slice(&bytes[y * row_bytes..(y + 1) * row_bytes]);
            }
        }
        lease = pooled;
    }
    Arc::new(lease)
}

fn textured_eye_buffers(w: u32, h: u32, shift_px: usize) -> (Vec<u8>, Vec<u8>) {
    let mut left = vec![0u8; (w * h) as usize];
    let mut right = vec![0u8; (w * h) as usize];
    for y in 0..h as usize {
        for x in 0..w as usize {
            let mut hash = ((x as u32).wrapping_mul(0x9E37_79B1))
                ^ ((y as u32).wrapping_mul(0x85EB_CA77))
                ^ 23;
            hash ^= hash >> 15;
            hash = hash.wrapping_mul(0x2C1B_3C6D);
            let val = (32 + (hash % 192)) as u8;
            left[y * w as usize + x] = val;
            if x >= shift_px {
                right[y * w as usize + (x - shift_px)] = val;
            }
        }
    }
    (left, right)
}

#[test]
fn split_sbs_handles_formats_swap_downscale_and_preserves_stamp() {
    let _exclusive = exclusive();
    let eye_w = 160u32;
    let eye_h = 120u32;
    let left_buf = vec![64u8; (eye_w * eye_h) as usize];
    let right_buf = vec![196u8; (eye_w * eye_h) as usize];
    let ts_ns = 123_456_789u64;
    let seq = 77u64;
    let ctx = Ctx::new();

    for fourcc in [FourCc::GREY, FourCc::YUYV, FourCc::RG24] {
        let sbs_lease =
            sbs_frame_from_luma_eyes(eye_w, eye_h, &left_buf, &right_buf, fourcc, ts_ns, seq);
        let sbs_styx = common::styx_frame(&sbs_lease);
        let mut state = SplitSbsState::default();

        // Native resolution, normal eye order.
        let (left, right) = split_sbs(&ctx, &sbs_styx, SplitSbsConfig::default(), &mut state)
            .expect("split native");
        assert_eq!(
            FrameStamp::of(&left),
            FrameStamp {
                timestamp_ns: ts_ns,
                sequence: seq
            }
        );
        assert_eq!(
            FrameStamp::of(&right),
            FrameStamp {
                timestamp_ns: ts_ns,
                sequence: seq
            }
        );
        let l_read = eidos_daedalus::frames::read_frame(&left).unwrap();
        let r_read = eidos_daedalus::frames::read_frame(&right).unwrap();
        assert_eq!(l_read.frame_ref().format().code, FourCc::GREY);
        assert_eq!(l_read.frame_ref().format().resolution.width.get(), eye_w);
        assert_eq!(l_read.frame_ref().format().resolution.height.get(), eye_h);
        assert_eq!(r_read.frame_ref().format().resolution.width.get(), eye_w);
        assert!((i32::from(l_read.frame_ref().planes()[0].data()[0]) - 64).abs() <= 1);
        assert!((i32::from(r_read.frame_ref().planes()[0].data()[0]) - 196).abs() <= 1);

        // Swapped eyes.
        let (left_sw, right_sw) = split_sbs(
            &ctx,
            &sbs_styx,
            SplitSbsConfig {
                swap_eyes: true,
                downscale: 1,
            },
            &mut state,
        )
        .expect("split swap");
        let l_sw = eidos_daedalus::frames::read_frame(&left_sw).unwrap();
        let r_sw = eidos_daedalus::frames::read_frame(&right_sw).unwrap();
        assert!((i32::from(l_sw.frame_ref().planes()[0].data()[0]) - 196).abs() <= 1);
        assert!((i32::from(r_sw.frame_ref().planes()[0].data()[0]) - 64).abs() <= 1);

        // 2x2 box downscale.
        let (left_ds, right_ds) = split_sbs(
            &ctx,
            &sbs_styx,
            SplitSbsConfig {
                swap_eyes: false,
                downscale: 2,
            },
            &mut state,
        )
        .expect("split downscale=2");
        assert_eq!(
            FrameStamp::of(&left_ds),
            FrameStamp {
                timestamp_ns: ts_ns,
                sequence: seq
            }
        );
        assert_eq!(
            FrameStamp::of(&right_ds),
            FrameStamp {
                timestamp_ns: ts_ns,
                sequence: seq
            }
        );
        let l_ds = eidos_daedalus::frames::read_frame(&left_ds).unwrap();
        let r_ds = eidos_daedalus::frames::read_frame(&right_ds).unwrap();
        assert_eq!(l_ds.frame_ref().format().resolution.width.get(), eye_w / 2);
        assert_eq!(l_ds.frame_ref().format().resolution.height.get(), eye_h / 2);
        assert_eq!(r_ds.frame_ref().format().resolution.width.get(), eye_w / 2);
        assert!((i32::from(l_ds.frame_ref().planes()[0].data()[0]) - 64).abs() <= 1);
        assert!((i32::from(r_ds.frame_ref().planes()[0].data()[0]) - 196).abs() <= 1);
    }
}

#[test]
fn split_sbs_allocates_nothing_once_warm() {
    let _exclusive = exclusive();
    let (left_buf, right_buf) = textured_eye_buffers(160, 120, 12);
    let ctx = Ctx::new();

    for fourcc in [FourCc::GREY, FourCc::YUYV, FourCc::RG24] {
        let sbs_lease =
            sbs_frame_from_luma_eyes(160, 120, &left_buf, &right_buf, fourcc, 1_000_000, 1);
        let sbs_styx = common::styx_frame(&sbs_lease);
        for downscale in [1i64, 2i64] {
            let mut state = SplitSbsState::default();
            let cfg = SplitSbsConfig {
                swap_eyes: false,
                downscale,
            };
            for _ in 0..3 {
                let out = split_sbs(&ctx, &sbs_styx, cfg, &mut state).expect("warmup");
                drop(out);
            }
            let (allocs, res) = allocations_during(|| {
                for _ in 0..5 {
                    let out = split_sbs(&ctx, &sbs_styx, cfg, &mut state)?;
                    drop(out);
                }
                Ok::<(), daedalus_cpu_author::Fault>(())
            });
            assert!(
                res.is_ok(),
                "fourcc={fourcc} ds={downscale} failed: {res:?}"
            );
            assert_eq!(
                allocs, 0,
                "split_sbs fourcc={fourcc} ds={downscale} allocated {allocs} times in 5 warm frames"
            );
        }
    }
}

#[test]
fn sbs_stereo_depth_e2e_recovers_metric_depth_with_native_and_downscaled_yuyv() {
    let _exclusive = exclusive();
    let reg = registry();

    // Case 1: 320x120 YUYV SBS (160x120 per eye, shift 12 px), downscale=1, unwired camera.
    let (left1, right1) = textured_eye_buffers(160, 120, 12);
    let sbs1 = sbs_frame_from_luma_eyes(160, 120, &left1, &right1, FourCc::YUYV, 33_000_000, 1);

    // Case 2: 640x240 YUYV SBS (320x240 per eye, shift 24 px), downscale=2 -> 160x120 eye shift 12 px,
    // with zero-dimension CameraCalibration (width=0, height=0, cx=0, cy=0, fx=240, fy=240).
    let (left2, right2) = textured_eye_buffers(320, 240, 24);
    let sbs2 = sbs_frame_from_luma_eyes(320, 240, &left2, &right2, FourCc::YUYV, 66_000_000, 2);

    for (case_idx, (sbs, downscale, wire_zero_dim_cam)) in [(sbs1, 1i64, false), (sbs2, 2i64, true)]
        .into_iter()
        .enumerate()
    {
        let mut b = TestGraph::new();
        b.host_frame_input("frame", false);

        b.add_node(ids::STEREO_SPLIT_SBS, "split");
        b.from_host("frame", "split", "frame");
        b.set_const("split", "swap_eyes", Lit::Bool(false));
        b.set_const("split", "downscale", Lit::Int(downscale));

        b.add_node(ids::DEPTH_STEREO, "stereo");
        b.connect("split", "left", "stereo", "left");
        b.connect("split", "right", "stereo", "right");
        b.set_const("stereo", "algorithm", Lit::Str("sgbm".to_owned()));
        b.set_const("stereo", "num_disparities", Lit::Int(32));
        b.set_const("stereo", "block_size", Lit::Int(5));
        b.set_const("stereo", "baseline_m", Lit::Float(0.1));
        b.set_const("stereo", "focal_px", Lit::Float(240.0));
        b.set_const("stereo", "min_depth_m", Lit::Float(0.2));
        b.set_const("stereo", "max_depth_m", Lit::Float(6.0));
        b.set_const("stereo", "preview", Lit::Bool(true));

        b.add_node(ids::DEPTH_JSON, "export");
        b.connect("stereo", "depth", "export", "depth");
        if wire_zero_dim_cam {
            let zero_dim_cam = CameraCalibration {
                fx: 240.0,
                fy: 240.0,
                cx: 0.0,
                cy: 0.0,
                width: 0,
                height: 0,
                ..CameraCalibration::default()
            };
            b.set_const(
                "export",
                "camera",
                common::host_value_to_lit(zero_dim_cam.to_host_value()),
            );
        }
        b.set_const("export", "stride", Lit::Int(4));
        b.set_const("export", "max_points", Lit::Int(512));
        b.set_const("export", "min_m", Lit::Float(0.2));
        b.set_const("export", "max_m", Lit::Float(6.0));
        b.set_const("export", "focal_px", Lit::Float(240.0));
        b.set_const("export", "world_frame", Lit::Bool(false));

        b.to_host("stereo", "preview", "preview");
        b.to_host("export", "json", "json");

        let mut host = compile(&reg, b.build());
        common::feed_frame(host.host(), "frame", &sbs);
        let report = host.step().expect("step");
        assert_eq!(report.faults, 0, "case {case_idx} faulted: {report:?}");

        let preview = host
            .host()
            .take_value("preview")
            .expect("take preview")
            .expect("preview");
        assert!(preview.bytes().is_some() || preview.foreign_handle().is_some());

        let json_str = host
            .host()
            .take::<String>("json")
            .expect("take json")
            .expect("json");
        let parsed: serde_json::Value = serde_json::from_str(&json_str).expect("valid depth json");
        assert_eq!(parsed["width"], 160);
        assert_eq!(parsed["height"], 120);
        let pts = parsed["points"].as_array().expect("points array");
        assert!(
            pts.len() >= 50,
            "case {case_idx} expected >=50 points, got {}",
            pts.len()
        );
        let mean_z = pts.iter().map(|p| p[2].as_f64().unwrap()).sum::<f64>() / pts.len() as f64;
        assert!(
            (mean_z - 2.0).abs() < 0.35,
            "case {case_idx} expected depth near 2.0 m, got {mean_z:.3} m"
        );
    }
}

#[test]
fn sbs_live_stereo_3d_reconstruction_fuses_world_frame_point_cloud_with_slam_pose() {
    let _exclusive = exclusive();
    let reg = registry();

    const EYE_W: u32 = 640;
    const EYE_H: u32 = 400;
    const FOCAL: f64 = 500.0;
    const BASELINE_M: f64 = 0.06;
    const NEAR_M: f64 = 1.2;
    const FAR_M: f64 = 3.0;
    const TAG_SIDE_M: f64 = 0.1651;
    const TAG_CENTRES: [(u32, f64, f64); 2] = [(1, -0.22, 0.0), (2, 0.22, 0.0)];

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

    fn render_eye(camera_x: f64) -> Vec<u8> {
        let dict = eidos_aruco::dictionary(eidos_aruco::ArucoDictionaryKind::AprilTag36h11);
        let cells = usize::from(dict.marker_size) + 2;
        let grids: Vec<(eidos_aruco::BitGrid, (f64, f64))> = TAG_CENTRES
            .iter()
            .map(|&(id, x, y)| {
                (
                    eidos_aruco::BitGrid::from_marker(dict, id, 0).expect("marker"),
                    (x, y),
                )
            })
            .collect();
        let (cx, cy) = (f64::from(EYE_W) * 0.5, f64::from(EYE_H) * 0.5);
        let mut buf = vec![0u8; (EYE_W * EYE_H) as usize];
        for y in 0..EYE_H as usize {
            for x in 0..EYE_W as usize {
                let (px, py) = (x as f64, y as f64);
                let near_x = (px - cx) * NEAR_M / FOCAL + camera_x;
                let near_y = (py - cy) * NEAR_M / FOCAL;
                let tag_px = grids.iter().find_map(|(grid, centre)| {
                    let half = TAG_SIDE_M * 0.5;
                    let (u, v) = (near_x - (centre.0 - half), near_y - (centre.1 - half));
                    if !(0.0..TAG_SIDE_M).contains(&u) || !(0.0..TAG_SIDE_M).contains(&v) {
                        return None;
                    }
                    let cell = TAG_SIDE_M / cells as f64;
                    let (ix, iy) = ((u / cell) as usize, (v / cell) as usize);
                    let border = ix == 0 || iy == 0 || ix == cells - 1 || iy == cells - 1;
                    let white = !border && grid.bit(ix - 1, iy - 1);
                    Some(if white { 240u8 } else { 15u8 })
                });
                let val = if let Some(level) = tag_px {
                    level
                } else if near_x.abs() < 0.45 && near_y.abs() < 0.28 {
                    let tex = 0.5 * value_noise(near_x * 320.0, near_y * 320.0, 40.0, 1)
                        + 0.3 * value_noise(near_x * 320.0, near_y * 320.0, 13.0, 2)
                        + 0.2 * value_noise(near_x * 320.0, near_y * 320.0, 5.0, 3);
                    (tex * 0.8 + 40.0) as u8
                } else {
                    let far_x = (px - cx) * FAR_M / FOCAL + camera_x;
                    let far_y = (py - cy) * FAR_M / FOCAL;
                    let tex = 0.5
                        * value_noise(far_x * 320.0 + 97.0, far_y * 320.0 + 31.0, 40.0, 1)
                        + 0.3 * value_noise(far_x * 320.0 + 97.0, far_y * 320.0 + 31.0, 13.0, 2)
                        + 0.2 * value_noise(far_x * 320.0 + 97.0, far_y * 320.0 + 31.0, 5.0, 3);
                    (tex * 0.7 + 75.0) as u8
                };
                buf[y * EYE_W as usize + x] = val;
            }
        }
        buf
    }

    let cal = CameraCalibration {
        fx: FOCAL,
        fy: FOCAL,
        cx: f64::from(EYE_W) * 0.5,
        cy: f64::from(EYE_H) * 0.5,
        width: EYE_W,
        height: EYE_H,
        ..CameraCalibration::default()
    };

    let mut b = TestGraph::new();
    b.host_frame_input("frame", false);

    b.add_node(ids::STEREO_SPLIT_SBS, "split");
    b.from_host("frame", "split", "frame");
    b.set_const("split", "swap_eyes", Lit::Bool(false));
    b.set_const("split", "downscale", Lit::Int(1));

    // Left eye drives live_map SLAM.
    b.add_node(ids::LIVE_MAP, "live_map");
    b.connect("split", "left", "live_map", "frame");
    b.set_const(
        "live_map",
        "calibration",
        common::host_value_to_lit(cal.to_host_value()),
    );
    b.set_const("live_map", "tag_size_m", Lit::Float(TAG_SIDE_M));
    b.set_const(
        "live_map",
        "dictionary",
        Lit::Str("apriltag_36h11".to_owned()),
    );

    // Stereo pair drives depth.stereo.
    b.add_node(ids::DEPTH_STEREO, "stereo");
    b.connect("split", "left", "stereo", "left");
    b.connect("split", "right", "stereo", "right");
    b.set_const("stereo", "algorithm", Lit::Str("bm".to_owned()));
    b.set_const("stereo", "num_disparities", Lit::Int(48));
    b.set_const("stereo", "block_size", Lit::Int(9));
    b.set_const("stereo", "baseline_m", Lit::Float(BASELINE_M));
    b.set_const("stereo", "focal_px", Lit::Float(FOCAL));
    b.set_const("stereo", "min_depth_m", Lit::Float(0.4));
    b.set_const("stereo", "max_depth_m", Lit::Float(6.0));
    b.set_const("stereo", "preview", Lit::Bool(false));

    // Export map_json and world-frame depth_json (with `camera` unwired so it adopts `pose.camera`).
    b.add_node(ids::MAP_JSON, "map_json");
    b.connect("live_map", "pose", "map_json", "pose");
    b.connect("live_map", "snapshot", "map_json", "snapshot");
    b.connect("live_map", "delta", "map_json", "delta");

    b.add_node(ids::DEPTH_JSON, "depth_json");
    b.connect("stereo", "depth", "depth_json", "depth");
    b.connect("live_map", "pose", "depth_json", "pose");
    b.set_const("depth_json", "stride", Lit::Int(8));
    b.set_const("depth_json", "max_points", Lit::Int(1024));
    b.set_const("depth_json", "min_m", Lit::Float(0.4));
    b.set_const("depth_json", "max_m", Lit::Float(6.0));
    b.set_const("depth_json", "world_frame", Lit::Bool(true));

    b.to_host("map_json", "json", "map_json");
    b.to_host("depth_json", "json", "depth_json");

    let mut host = compile(&reg, b.build());
    let mut locked_frames = 0usize;
    let mut world_point_clouds = 0usize;

    for i in 0..5usize {
        let cam_x = i as f64 * 0.03;
        let left_eye = render_eye(cam_x);
        let right_eye = render_eye(cam_x + BASELINE_M);
        let sbs = sbs_frame_from_luma_eyes(
            EYE_W,
            EYE_H,
            &left_eye,
            &right_eye,
            FourCc::GREY,
            (i as u64 + 1) * 33_333_333,
            i as u64 + 1,
        );

        common::feed_frame(host.host(), "frame", &sbs);
        let report = host.step().expect("step");
        assert_eq!(report.faults, 0, "tick {i} faulted: {report:?}");

        let map_str = host
            .host()
            .take::<String>("map_json")
            .expect("take map_json")
            .expect("map_json");
        let map_val: serde_json::Value = serde_json::from_str(&map_str).expect("valid map_json");
        if map_val["pose"]["valid"] == serde_json::Value::Bool(true) {
            locked_frames += 1;
        }

        let depth_str = host
            .host()
            .take::<String>("depth_json")
            .expect("take depth_json")
            .expect("depth_json");
        let depth_val: serde_json::Value =
            serde_json::from_str(&depth_str).expect("valid depth_json");
        assert_eq!(depth_val["width"], EYE_W);
        assert_eq!(depth_val["height"], EYE_H);
        let pts = depth_val["points"].as_array().expect("points");
        if pts.len() >= 50 {
            let finite_ok = pts.iter().all(|p| {
                p[0].as_f64().unwrap().is_finite()
                    && p[1].as_f64().unwrap().is_finite()
                    && p[2].as_f64().unwrap().is_finite()
            });
            assert!(finite_ok, "all world-frame 3D points must be finite");
            world_point_clouds += 1;
        }
    }

    assert!(
        locked_frames >= 3,
        "expected live_map SLAM to lock on SBS left eye tags (>=3 frames), got {locked_frames}"
    );
    assert!(
        world_point_clouds >= 4,
        "expected stereo depth_json to emit world-frame 3D point clouds (>=4 frames), got {world_point_clouds}"
    );
}

#[test]
#[ignore = "requires live Raze #2 stereo frame at EIDOS_USB_STEREO_JPG"]
#[allow(clippy::print_stdout)]
fn real_usb_stereo_auto_swap_and_sgbm_quality() {
    let _exclusive = exclusive();
    let jpg_path = std::env::var("EIDOS_USB_STEREO_JPG")
        .unwrap_or_else(|_| "/mnt/nvme-wd/agy/target/helios/diag/usb_stereo.jpg".to_owned());
    let jpg_bytes = std::fs::read(&jpg_path).expect("read usb_stereo.jpg");
    let sbs_lease = Arc::new(eidos_io::decode_jpeg(&jpg_bytes).expect("decode usb_stereo.jpg"));
    let sbs_frame = common::styx_frame(&sbs_lease);

    let ctx = Ctx::new();
    let mut split_state = SplitSbsState::default();
    let (left, right) = split_sbs(
        &ctx,
        &sbs_frame,
        SplitSbsConfig::default(),
        &mut split_state,
    )
    .expect("split_sbs");

    let mut no_swap_state = StereoDepthState::default();
    let (no_swap_depth, _) = depth_stereo(
        &ctx,
        &left,
        &right,
        None,
        None,
        StereoDepthConfig {
            auto_swap_eyes: false,
            ..StereoDepthConfig::default()
        },
        &mut no_swap_state,
    )
    .expect("no-swap depth");
    let no_swap_valid = no_swap_depth.depth_mm.iter().filter(|&&b| b > 0).count();

    let mut auto_state = StereoDepthState::default();
    let (auto_depth, _) = depth_stereo(
        &ctx,
        &left,
        &right,
        None,
        None,
        StereoDepthConfig::default(),
        &mut auto_state,
    )
    .expect("auto-swap depth");
    let auto_valid = auto_depth.depth_mm.iter().filter(|&&b| b > 0).count();

    let mut raw_320_state = StereoDepthState::default();
    let (raw_320_depth, _) = depth_stereo(
        &ctx,
        &left,
        &right,
        None,
        None,
        StereoDepthConfig {
            focal_px: 320.0,
            post_filter: false,
            ..StereoDepthConfig::default()
        },
        &mut raw_320_state,
    )
    .expect("raw auto-swap depth fx=320");
    let raw_320_valid = raw_320_depth.depth_mm.iter().filter(|&&b| b > 0).count();

    let mut auto_320_state = StereoDepthState::default();
    let cfg_320 = StereoDepthConfig {
        focal_px: 320.0,
        ..StereoDepthConfig::default()
    };
    let (auto_320_depth, _) = depth_stereo(
        &ctx,
        &left,
        &right,
        None,
        None,
        cfg_320,
        &mut auto_320_state,
    )
    .expect("auto-swap depth fx=320");
    let auto_320_valid = auto_320_depth.depth_mm.iter().filter(|&&b| b > 0).count();

    // Depths in millimetres; a jump is a neighbour more than 10 % away.
    let smoothness = |inv: &[u16], w: usize, h: usize| -> (f64, f64) {
        let mut sum_diff = 0u64;
        let mut jumps = 0u64;
        let mut pairs = 0u64;
        for y in 0..h {
            let row = &inv[y * w..(y + 1) * w];
            for x in 0..(w - 1) {
                let a = row[x];
                let b = row[x + 1];
                if a > 0 && b > 0 {
                    let d = (i32::from(a) - i32::from(b)).unsigned_abs();
                    sum_diff += u64::from(d);
                    if u64::from(d) * 10 > u64::from(a.max(b)) {
                        jumps += 1;
                    }
                    pairs += 1;
                }
            }
        }
        if pairs == 0 {
            (0.0, 0.0)
        } else {
            (
                sum_diff as f64 / pairs as f64,
                100.0 * jumps as f64 / pairs as f64,
            )
        }
    };
    let (w, h) = (
        auto_320_depth.width as usize,
        auto_320_depth.height as usize,
    );
    let (raw_mad, raw_jumps) = smoothness(&raw_320_depth.depth_mm, w, h);
    let (filt_mad, filt_jumps) = smoothness(&auto_320_depth.depth_mm, w, h);

    // Measure warm frame latency (AVG / P50 / P95 / P99 / MAX ms) over 25 frames
    // for both raw SGBM and post-filtered SGBM.
    let cfg_320_raw = StereoDepthConfig {
        focal_px: 320.0,
        post_filter: false,
        ..StereoDepthConfig::default()
    };
    let mut raw_times_ms = Vec::with_capacity(25);
    for _ in 0..25 {
        let t0 = std::time::Instant::now();
        let out = depth_stereo(
            &ctx,
            &left,
            &right,
            None,
            None,
            cfg_320_raw,
            &mut raw_320_state,
        )
        .expect("timed raw stereo");
        raw_times_ms.push(t0.elapsed().as_secs_f64() * 1e3);
        drop(out);
    }
    raw_times_ms.sort_by(f64::total_cmp);
    let raw_avg_ms = raw_times_ms.iter().sum::<f64>() / raw_times_ms.len() as f64;
    let raw_p50_ms = raw_times_ms[raw_times_ms.len() / 2];

    let mut times_ms = Vec::with_capacity(25);
    for _ in 0..25 {
        let t0 = std::time::Instant::now();
        let out = depth_stereo(
            &ctx,
            &left,
            &right,
            None,
            None,
            cfg_320,
            &mut auto_320_state,
        )
        .expect("timed stereo");
        times_ms.push(t0.elapsed().as_secs_f64() * 1e3);
        drop(out);
    }
    times_ms.sort_by(f64::total_cmp);
    let avg_ms = times_ms.iter().sum::<f64>() / times_ms.len() as f64;
    let p50_ms = times_ms[times_ms.len() / 2];
    let p95_ms = times_ms[(times_ms.len() * 95) / 100];
    let p99_ms = times_ms[(times_ms.len() * 99) / 100];
    let max_ms = *times_ms.last().unwrap();

    let dj = eidos_daedalus::stereo_export::format_depth_json(
        &auto_320_depth,
        None,
        None,
        eidos_daedalus::stereo_export::DepthJsonConfig {
            focal_px: 320.0,
            world_frame: false,
            ..Default::default()
        },
    );
    let dj_val: serde_json::Value = serde_json::from_str(&dj).expect("valid depth json");

    if let Ok(dump_dir) = std::env::var("EIDOS_USB_STEREO_DUMP_DIR") {
        let _ = std::fs::create_dir_all(&dump_dir);
        let _ = std::fs::write(
            format!("{dump_dir}/raw_depth_mm.bin"),
            raw_320_depth
                .depth_mm
                .iter()
                .flat_map(|d| d.to_le_bytes())
                .collect::<Vec<u8>>(),
        );
        let _ = std::fs::write(
            format!("{dump_dir}/filtered_depth_mm.bin"),
            auto_320_depth
                .depth_mm
                .iter()
                .flat_map(|d| d.to_le_bytes())
                .collect::<Vec<u8>>(),
        );
    }

    let total = w * h;
    println!(
        "usb_stereo.jpg ({w}x{h}): no_swap(fx=600)={no_swap_valid}/{total} ({:.1}%), auto_swap(fx=600)={auto_valid}/{total} ({:.1}%), raw(fx=320)={raw_320_valid}/{total} ({:.1}%), filtered(fx=320)={auto_320_valid}/{total} ({:.1}%)",
        100.0 * no_swap_valid as f64 / total as f64,
        100.0 * auto_valid as f64 / total as f64,
        100.0 * raw_320_valid as f64 / total as f64,
        100.0 * auto_320_valid as f64 / total as f64,
    );
    println!(
        "  smoothness: raw mad={raw_mad:.2} jump>8={raw_jumps:.2}% -> filtered mad={filt_mad:.2} jump>8={filt_jumps:.2}%"
    );
    println!(
        "  depth_json: bytes={} grid={}x{} points={}",
        dj.len(),
        dj_val["grid_w"],
        dj_val["grid_h"],
        dj_val["points"].as_array().map_or(0, Vec::len),
    );
    println!(
        "  warm latency (25 frames): raw AVG={raw_avg_ms:.2} P50={raw_p50_ms:.2} ms | filtered AVG={avg_ms:.2} P50={p50_ms:.2} P95={p95_ms:.2} P99={p99_ms:.2} MAX={max_ms:.2} ms (post-filter overhead: {:.2} ms)",
        (avg_ms - raw_avg_ms).max(0.0)
    );
    assert!(
        auto_valid > 15_000 && auto_valid > no_swap_valid,
        "expected auto_swap_eyes to improve real usb_stereo.jpg coverage: auto={auto_valid}, no_swap={no_swap_valid}"
    );
    assert!(
        auto_320_valid > raw_320_valid && auto_320_valid > 27_000,
        "expected edge-guided post-filter to increase valid depth: raw={raw_320_valid}, filtered={auto_320_valid}"
    );
    assert!(
        filt_mad < raw_mad,
        "expected post-filter to smooth local depth noise: raw_mad={raw_mad:.2}, filt_mad={filt_mad:.2}"
    );
    assert!(dj.len() <= 60 * 1024);
}

/// `eidos:export.mesh_json` in a graph with no config set: a chunk fed to
/// `mesh_chunk` comes out as one JSON part on the defaults.
#[test]
fn mesh_json_runs_in_a_graph_with_no_config_set() {
    let _exclusive = exclusive();
    use eidos_daedalus::dense::{DenseChunk, DenseMeshChunks};
    let registry = registry();
    let mut b = TestGraph::new();
    b.host_input_typed::<DenseMeshChunks>("mesh", false);
    b.add_node(ids::MESH_JSON, "node");
    b.from_host("mesh", "node", "mesh_chunk");
    b.to_host("node", "json", "json");
    let mut host = compile(&registry, b.build());
    let triangle = DenseChunk {
        submap: 4,
        revision: 0,
        kind: "frozen",
        vertices: 3,
        triangles: 1,
        positions: [[0.0f32, 0.0, 1.0], [1.0, 0.0, 1.0], [0.0, 1.0, 1.0]]
            .iter()
            .flatten()
            .flat_map(|c| c.to_le_bytes())
            .collect(),
        indices: [0u32, 1, 2].iter().flat_map(|i| i.to_le_bytes()).collect(),
        ..DenseChunk::default()
    };
    host.host()
        .feed_typed(
            "mesh",
            Arc::new(DenseMeshChunks {
                frame: 1,
                t_ns: 0,
                epoch: 3,
                chunks: vec![triangle],
            }),
        )
        .expect("feed mesh");
    let report = host.step().expect("step");
    assert_eq!(report.faults, 0, "mesh_json graph faulted: {report:?}");
    let json = host
        .host()
        .take::<String>("json")
        .expect("take json")
        .expect("json");
    let parsed: serde_json::Value = serde_json::from_str(&json).expect("valid mesh_json");
    assert_eq!(parsed["epoch"], 3);
    assert_eq!(parsed["chunk"]["submap"], 4);
    assert_eq!(parsed["chunk"]["indices"].as_array().unwrap().len(), 3);
}

#[test]
fn map_json_emits_live_bootstrapping_fields_and_tracked_2d_every_frame() {
    let _exclusive = exclusive();
    let registry = registry();

    let cam = CameraCalibration {
        lens: eidos_daedalus::aruco::Lens::Pinhole,
        fx: 500.0,
        fy: 500.0,
        cx: 320.0,
        cy: 200.0,
        width: 640,
        height: 400,
        ..CameraCalibration::default()
    };
    let mut b = TestGraph::new();
    b.host_frame_input("frame", false);
    b.host_input_typed::<CameraCalibration>("calibration", false);
    b.add_node(ids::LIVE_MAP, "map");
    b.from_host("frame", "map", "frame");
    b.from_host("calibration", "map", "calibration");
    b.set_const("map", "snapshot_hz", Lit::Float(0.5));

    b.add_node(ids::MAP_JSON, "map_json");
    b.connect("map", "pose", "map_json", "pose");
    b.connect("map", "snapshot", "map_json", "snapshot");
    b.connect("map", "delta", "map_json", "delta");
    b.to_host("map_json", "json", "json");

    let mut host = compile(&registry, b.build());
    // Feed 5 textured frames with no tags so the mapper stays steadily in
    // bootstrapping while tracking 2D corners, and snapshots are None on ticks 1..4.
    let w = 640u32;
    let h = 400u32;
    let format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(w, h).unwrap(),
        ColorSpace::Unknown,
        ColorRange::Full,
    );
    let mut pixels = vec![0u8; (w * h) as usize];
    for y in 0..h as usize {
        for x in 0..w as usize {
            let cell = ((x / 16).wrapping_mul(2_654_435_761) ^ (y / 16).wrapping_mul(40_503)) >> 7;
            pixels[y * w as usize + x] = cell as u8;
        }
    }

    for seq in 1..=5u64 {
        let ts_ns = seq * 33_333_333;
        let mut frame = frame_from_visible_bytes(format, ts_ns, &pixels).unwrap();
        // Stamp sequence via FrameEntry::new-equivalent helper: use FramePool/entry seq.
        let _ = &mut frame;
        let frame = Arc::new(frame);
        common::feed_frame(host.host(), "frame", &frame);
        host.host()
            .feed_typed("calibration", Arc::new(cam))
            .expect("feed calibration");
        let report = host.step().expect("step");
        assert_eq!(report.faults, 0, "tick {seq} faulted: {report:?}");

        let json_str = host
            .host()
            .take::<String>("json")
            .expect("take json")
            .expect("map_json must emit on every frame including bootstrapping");
        let parsed: serde_json::Value = serde_json::from_str(&json_str).expect("valid map_json");
        assert_eq!(
            parsed["state"], "bootstrapping",
            "tick {seq}: must stay steadily bootstrapping"
        );
        assert!(
            !parsed["reason"].as_str().unwrap_or("").is_empty(),
            "tick {seq}: reason must be non-empty: {parsed}"
        );
        let tracked_count = parsed["tracked_count"].as_u64().expect("tracked_count");
        let tracked_2d = parsed["tracked_2d"].as_array().expect("tracked_2d array");
        assert!(tracked_count > 0, "tick {seq}: should track 2D features");
        assert!(!tracked_2d.is_empty() && tracked_2d.len() <= 200);
        assert!(tracked_2d[0]["x"].is_f64());
        assert!(tracked_2d[0]["y"].is_f64());
        assert!(tracked_2d[0]["id"].is_u64());
        assert!(parsed["keyframes"].is_array());
        assert_eq!(parsed["map_points"], 0);
        assert_eq!(parsed["tags_seen"], 0);
        assert_eq!(parsed["timestamp_ns"].as_i64(), Some(ts_ns as i64));
        assert!(parsed["sequence"].is_u64());
    }
}

#[test]
fn depth_and_mapping_nodes_accept_calibration_and_extrinsics_as_edges_and_consts() {
    let _exclusive = exclusive();
    use daedalus::layers::graph::LitField;
    use eidos_daedalus::types::CameraExtrinsics;

    let registry = registry();
    // 1. All four 3D/depth nodes explicitly declare optional typed `calibration` and `extrinsics`.
    for node_id in [
        ids::DENSE_MAP,
        ids::DEPTH_STEREO,
        ids::ML_DEPTH,
        ids::LIVE_MAP,
    ] {
        let entry = registry
            .entry(node_id)
            .unwrap_or_else(|| panic!("missing {node_id}"));
        for (port_name, expected_key) in [
            ("calibration", "eidos:camera_calibration"),
            ("extrinsics", "eidos:camera_extrinsics"),
        ] {
            let port = entry
                .decl
                .inputs
                .iter()
                .find(|p| p.name == port_name)
                .unwrap_or_else(|| panic!("{node_id} missing input port `{port_name}`"));
            assert!(
                port.optional,
                "{node_id}.{port_name} must be an optional port"
            );
            assert_eq!(
                port.ty,
                daedalus_registry::TypeRef::Key(daedalus_types::TypeKey::new(expected_key)),
                "{node_id}.{port_name} wrong type"
            );
        }
    }

    // 2. Const literal forms of calibration and extrinsics work on `eidos:depth.stereo`.
    let cal_lit = Lit::Struct(vec![
        LitField {
            name: "fx".into(),
            value: Lit::Float(240.0),
        },
        LitField {
            name: "fy".into(),
            value: Lit::Float(240.0),
        },
        LitField {
            name: "cx".into(),
            value: Lit::Float(80.0),
        },
        LitField {
            name: "cy".into(),
            value: Lit::Float(60.0),
        },
        LitField {
            name: "width".into(),
            value: Lit::Int(160),
        },
        LitField {
            name: "height".into(),
            value: Lit::Int(120),
        },
    ]);
    let ext_lit = Lit::Struct(vec![LitField {
        name: "rig_from_camera".into(),
        value: Lit::Struct(vec![
            LitField {
                name: "tx".into(),
                value: Lit::Float(0.05),
            },
            LitField {
                name: "ty".into(),
                value: Lit::Float(0.0),
            },
            LitField {
                name: "tz".into(),
                value: Lit::Float(0.1),
            },
        ]),
    }]);

    let (lf, rf) = stereo_pair(160, 120, 12, 1);

    // Const path:
    {
        let mut b = TestGraph::new();
        b.host_frame_input("left", false);
        b.host_frame_input("right", false);
        b.add_node(ids::DEPTH_STEREO, "stereo");
        b.from_host("left", "stereo", "left");
        b.from_host("right", "stereo", "right");
        b.set_const("stereo", "calibration", cal_lit.clone());
        b.set_const("stereo", "extrinsics", ext_lit.clone());
        b.set_const("stereo", "baseline_m", Lit::Float(0.1));
        b.set_const("stereo", "num_disparities", Lit::Int(32));
        b.set_const("stereo", "block_size", Lit::Int(5));
        b.to_host("stereo", "depth", "depth");

        let mut host = compile(&registry, b.build());
        common::feed_frame(host.host(), "left", &lf);
        common::feed_frame(host.host(), "right", &rf);
        let report = host.step().expect("step with const calibration/extrinsics");
        assert_eq!(report.faults, 0, "{report:?}");
        let depth = host
            .host()
            .take::<eidos_daedalus::dense::DenseDepth>("depth")
            .expect("take depth")
            .expect("depth");
        assert_eq!((depth.width, depth.height), (160, 120));
        assert_eq!(depth.timestamp_ns, 33_000_000);
    }

    // Edge path:
    {
        let mut b = TestGraph::new();
        b.host_frame_input("left", false);
        b.host_frame_input("right", false);
        b.host_input_typed::<CameraCalibration>("calibration", false);
        b.host_input_typed::<CameraExtrinsics>("extrinsics", false);
        b.add_node(ids::DEPTH_STEREO, "stereo");
        b.from_host("left", "stereo", "left");
        b.from_host("right", "stereo", "right");
        b.from_host("calibration", "stereo", "calibration");
        b.from_host("extrinsics", "stereo", "extrinsics");
        b.set_const("stereo", "baseline_m", Lit::Float(0.1));
        b.set_const("stereo", "num_disparities", Lit::Int(32));
        b.set_const("stereo", "block_size", Lit::Int(5));
        b.to_host("stereo", "depth", "depth");

        let mut host = compile(&registry, b.build());
        common::feed_frame(host.host(), "left", &lf);
        common::feed_frame(host.host(), "right", &rf);
        host.host()
            .feed_typed(
                "calibration",
                Arc::new(CameraCalibration {
                    fx: 240.0,
                    fy: 240.0,
                    cx: 80.0,
                    cy: 60.0,
                    width: 160,
                    height: 120,
                    ..CameraCalibration::default()
                }),
            )
            .expect("feed calibration");
        host.host()
            .feed_typed("extrinsics", Arc::new(CameraExtrinsics::default()))
            .expect("feed extrinsics");
        let report = host.step().expect("step with edge calibration/extrinsics");
        assert_eq!(report.faults, 0, "{report:?}");
        let depth = host
            .host()
            .take::<eidos_daedalus::dense::DenseDepth>("depth")
            .expect("take depth")
            .expect("depth");
        assert_eq!((depth.width, depth.height), (160, 120));
    }

    // Also verify `eidos:mapping.live_map` accepts `calibration` and `extrinsics` as consts.
    {
        let mut b = TestGraph::new();
        b.host_frame_input("frame", false);
        b.add_node(ids::LIVE_MAP, "map");
        b.from_host("frame", "map", "frame");
        b.set_const("map", "calibration", cal_lit);
        b.set_const("map", "extrinsics", ext_lit);
        b.to_host("map", "pose", "pose");

        let mut host = compile(&registry, b.build());
        common::feed_frame(host.host(), "frame", &lf);
        let report = host.step().expect("live_map with const cal/ext");
        assert_eq!(report.faults, 0, "{report:?}");
        let pose = host
            .host()
            .take::<eidos_daedalus::mapping::MapPose>("pose")
            .expect("take pose")
            .expect("pose");
        assert_eq!(pose.state, "bootstrapping");
        assert!(pose.camera.is_some(), "const calibration was applied");
    }
}
