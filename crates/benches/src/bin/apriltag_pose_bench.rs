//! Benchmarks the end-to-end `eidos-daedalus-plugin` (`cdylib`) AprilTag +
//! 6-DOF pose + annotated preview overlay pipelines across 640x400, 640x480,
//! and 1280x800 grayscale frames, reporting AVG / P50 / P90 / P99 / MAX (ms)
//! and equivalent FPS.
//!
//! ```text
//! apriltag_pose_bench --plugin PATH/libeidos_daedalus_plugin.so \
//!     --video /tmp/cm5-room/frames.raw [--frames 300]
//! ```

use std::collections::BTreeMap;
use std::error::Error;
use std::fs::File;
use std::io::Read;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use daedalus::host::HostValue;
use daedalus::layers::graph::{
    EdgeDoc, GraphBody, Lit, LitField, NodeDoc, NodeKindDoc, PortRefDoc,
};
use daedalus::prelude::{Config, LoadOptions, LoadedHost, Registry, plan};
use daedalus_loader::{Loader, Plugin, PluginBackend};
use daedalus_types::WireForm;
use eidos_aruco::{
    ArucoDetections, CameraCalibrationF32, PoseUncertainty, TagCornersArgs, TagPoseEstimator,
    TagPoseSolutionF32, TagPoseSolutions, estimate_tag_poses_f32_with_executor,
};
use eidos_core::{
    ColorRange, ColorSpace, FourCc, FrameLease, FrameLeaseCompat as _, InlineExecutor, MediaFormat,
    Resolution, frame_from_visible_bytes,
};
use eidos_daedalus::aruco::{APRILTAG_DETECTOR_GROUP_ID, APRILTAG_TRACKED_DETECTOR_GROUP_ID, Lens};
use eidos_daedalus::frames::styx_frame;
use eidos_daedalus::ids;
use eidos_daedalus::types::{
    CameraCalibration, Detections, FRAME_TYPE_KEY, RefinedCorners, TagPoses,
};
use eidos_frame::pyramid::box_downscale_luma;

type BoxError = Box<dyn Error>;

fn host_value_to_lit(value: HostValue) -> Lit {
    match value {
        HostValue::Unit => Lit::Unit,
        HostValue::Bool(b) => Lit::Bool(b),
        HostValue::Int(i) => Lit::Int(i),
        HostValue::Float(f) => Lit::Float(f),
        HostValue::Text(s) => Lit::Str(s),
        HostValue::List(items) => Lit::List(items.into_iter().map(host_value_to_lit).collect()),
        HostValue::Struct(fields) => Lit::Struct(
            fields
                .into_iter()
                .map(|(name, value)| LitField {
                    name,
                    value: host_value_to_lit(value),
                })
                .collect(),
        ),
    }
}

fn stats_line(label: &str, samples_ms: &[f64], extra: &str) {
    let mut s = samples_ms.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    let n = s.len().max(1);
    let avg = s.iter().sum::<f64>() / n as f64;
    let pct = |p: f64| -> f64 {
        let idx = ((p * n as f64).ceil() as usize)
            .saturating_sub(1)
            .min(n - 1);
        s[idx]
    };
    let p50 = pct(0.50);
    let p90 = pct(0.90);
    let p99 = pct(0.99);
    let max = s[n - 1];
    let fps_avg = if avg > 0.0 { 1000.0 / avg } else { 0.0 };
    let fps_p99 = if p99 > 0.0 { 1000.0 / p99 } else { 0.0 };
    println!(
        "  {label:<32} AVG {avg:6.3} / P50 {p50:6.3} / P90 {p90:6.3} / P99 {p99:6.3} / MAX {max:6.3} ms  ({fps_avg:6.1} avg FPS, {fps_p99:6.1} P99 FPS) {extra}"
    );
}

fn edge(from_node: u32, from_port: &str, to_node: u32, to_port: &str) -> EdgeDoc {
    EdgeDoc {
        from: PortRefDoc {
            node: from_node,
            port: from_port.to_owned(),
        },
        to: PortRefDoc {
            node: to_node,
            port: to_port.to_owned(),
        },
        policy: Default::default(),
    }
}

fn compile_plugin_graph(
    plugin: &Arc<Plugin>,
    mut graph: GraphBody,
) -> Result<LoadedHost, BoxError> {
    let mut registry = Registry::new();
    plugin.join(&mut registry).map_err(|e| format!("{e:?}"))?;

    let mut inferred = Vec::new();
    for e in &graph.edges {
        let to_idx = e.to.node as usize;
        let from_idx = e.from.node as usize;
        if graph.nodes.get(to_idx).is_some_and(|n| {
            n.kind == NodeKindDoc::HostBridge && !n.port_types.contains_key(&e.to.port)
        }) && let Some(from_node) = graph.nodes.get(from_idx)
            && let Some(entry) = registry.entry(&from_node.id)
            && let Some(port) = entry.decl.outputs.iter().find(|p| p.name == e.from.port)
            && let daedalus_registry::TypeRef::Key(k) = entry.port_type(port)
        {
            inferred.push((to_idx, e.to.port.clone(), k.as_str().to_owned()));
        }
    }
    for (idx, port, key) in inferred {
        graph.nodes[idx].port_types.entry(port).or_insert(key);
    }

    for node in &mut graph.nodes {
        if node.kind == NodeKindDoc::HostBridge {
            continue;
        }
        let Some(entry) = registry.entry(&node.id) else {
            continue;
        };
        if entry.decl.group.is_some() || !entry.decl.config.iter().any(|c| c.name == "config") {
            continue;
        }
        let mut moved = Vec::new();
        let keys: Vec<String> = node.consts.keys().cloned().collect();
        for key in keys {
            if key == "config" || entry.decl.inputs.iter().any(|p| p.name == key) {
                continue;
            }
            if let Some(value) = node.consts.remove(&key) {
                moved.push(LitField { name: key, value });
            }
        }
        if !moved.is_empty() {
            let entry = node
                .consts
                .entry("config".to_owned())
                .or_insert_with(|| Lit::Struct(Vec::new()));
            if let Lit::Struct(fields) = entry {
                fields.extend(moved);
            }
        }
    }

    let backend = PluginBackend::new(Arc::clone(plugin), 0);
    let planned =
        plan(&graph, &registry, &[&backend], &Config::default()).map_err(|e| format!("{e:?}"))?;
    LoadedHost::load(planned, LoadOptions::default()).map_err(|e| format!("{e:?}").into())
}

fn build_detect_pose_graph(
    detector_id: &str,
    calibration: CameraCalibration,
    with_overlay: bool,
    use_tag_overlay_node: bool,
) -> GraphBody {
    let mut host_in = NodeDoc::new("host.in");
    host_in.kind = NodeKindDoc::HostBridge;
    host_in.label = Some("host_in".to_owned());
    host_in
        .port_types
        .insert("frame".to_owned(), FRAME_TYPE_KEY.to_owned());

    let mut det = NodeDoc::new(detector_id);
    det.label = Some("det".to_owned());

    let mut pose = NodeDoc::new(ids::POSE);
    pose.label = Some("pose".to_owned());
    pose.consts
        .insert("tag_size_m".to_owned(), Lit::Float(0.1651));
    pose.consts.insert(
        "camera".to_owned(),
        host_value_to_lit(calibration.to_host_value()),
    );

    let mut host_out = NodeDoc::new("host.out");
    host_out.kind = NodeKindDoc::HostBridge;
    host_out.label = Some("host_out".to_owned());

    let mut nodes = vec![host_in, det, pose];
    let mut edges = vec![
        edge(0, "frame", 1, "frame"),
        edge(1, "detections", 2, "detections"),
        edge(1, "refined_corners", 2, "refined_corners"),
    ];

    if with_overlay {
        if use_tag_overlay_node {
            let mut ov = NodeDoc::new("eidos:draw.tag_overlay");
            ov.label = Some("overlay".to_owned());
            ov.consts.insert(
                "camera".to_owned(),
                host_value_to_lit(calibration.to_host_value()),
            );
            nodes.push(ov);
            let ov_idx = 3;
            let out_idx = 4;
            nodes.push(host_out);
            edges.push(edge(0, "frame", ov_idx, "frame"));
            edges.push(edge(1, "detections", ov_idx, "detections"));
            edges.push(edge(1, "refined_corners", ov_idx, "refined_corners"));
            edges.push(edge(2, "poses", ov_idx, "poses"));
            edges.push(edge(ov_idx, "frame", out_idx, "overlay"));
            edges.push(edge(2, "poses", out_idx, "poses"));
        } else {
            let mut draw_det = NodeDoc::new("eidos:draw.detections");
            draw_det.label = Some("draw_det".to_owned());
            let mut draw_axes = NodeDoc::new("eidos:draw.pose_axes");
            draw_axes.label = Some("draw_axes".to_owned());
            draw_axes
                .consts
                .insert("fx".to_owned(), Lit::Float(calibration.fx));
            draw_axes
                .consts
                .insert("fy".to_owned(), Lit::Float(calibration.fy));
            draw_axes
                .consts
                .insert("cx".to_owned(), Lit::Float(calibration.cx));
            draw_axes
                .consts
                .insert("cy".to_owned(), Lit::Float(calibration.cy));
            nodes.push(draw_det);
            nodes.push(draw_axes);
            let out_idx = 5;
            nodes.push(host_out);
            edges.push(edge(0, "frame", 3, "frame"));
            edges.push(edge(1, "detections", 3, "detections"));
            edges.push(edge(3, "frame", 4, "frame"));
            edges.push(edge(2, "poses", 4, "poses"));
            edges.push(edge(4, "frame", out_idx, "overlay"));
            edges.push(edge(2, "poses", out_idx, "poses"));
        }
    } else {
        let out_idx = 3;
        nodes.push(host_out);
        edges.push(edge(2, "poses", out_idx, "poses"));
    }

    GraphBody {
        nodes,
        edges,
        groups: Vec::new(),
    }
}

fn build_unified_graph(
    calibration: CameraCalibration,
    tracked: bool,
    draw_overlay: bool,
) -> GraphBody {
    let mut host_in = NodeDoc::new("host.in");
    host_in.kind = NodeKindDoc::HostBridge;
    host_in.label = Some("host_in".to_owned());
    host_in
        .port_types
        .insert("frame".to_owned(), FRAME_TYPE_KEY.to_owned());

    let mut node = NodeDoc::new("eidos:detectors.apriltag_pose");
    node.label = Some("apriltag_pose".to_owned());
    node.consts
        .insert("family".to_owned(), Lit::Str("apriltag_36h11".to_owned()));
    node.consts.insert("tracked".to_owned(), Lit::Bool(tracked));
    node.consts
        .insert("tag_size_m".to_owned(), Lit::Float(0.1651));
    node.consts
        .insert("draw_overlay".to_owned(), Lit::Bool(draw_overlay));
    node.consts.insert(
        "camera".to_owned(),
        host_value_to_lit(calibration.to_host_value()),
    );

    let mut host_out = NodeDoc::new("host.out");
    host_out.kind = NodeKindDoc::HostBridge;
    host_out.label = Some("host_out".to_owned());

    let mut edges = vec![edge(0, "frame", 1, "frame"), edge(1, "poses", 2, "poses")];
    if draw_overlay {
        edges.push(edge(1, "annotated_frame", 2, "overlay"));
    }
    GraphBody {
        nodes: vec![host_in, node, host_out],
        edges,
        groups: Vec::new(),
    }
}

fn load_1280x800_frames(path: &PathBuf, limit: usize) -> Result<Vec<Arc<FrameLease>>, BoxError> {
    let mut f = File::open(path)?;
    let bytes_per_frame = 1280 * 800;
    let mut buf = vec![0u8; bytes_per_frame];
    let mut out = Vec::with_capacity(limit);
    let fmt = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(1280, 800).unwrap(),
        ColorSpace::Unknown,
        ColorRange::Full,
    );
    for idx in 0..limit {
        if f.read_exact(&mut buf).is_err() {
            break;
        }
        let t_ns = (idx as u64) * 8_333_333;
        let lease = frame_from_visible_bytes(fmt, t_ns, &buf)?;
        out.push(Arc::new(lease));
    }
    Ok(out)
}

fn make_640x400_frames(src: &[Arc<FrameLease>]) -> Result<Vec<Arc<FrameLease>>, BoxError> {
    let mut out = Vec::with_capacity(src.len());
    for frame in src {
        let half = box_downscale_luma(frame, 1)?;
        out.push(Arc::new(half));
    }
    Ok(out)
}

fn make_640x480_frames(src_640x400: &[Arc<FrameLease>]) -> Result<Vec<Arc<FrameLease>>, BoxError> {
    let fmt = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(640, 480).unwrap(),
        ColorSpace::Unknown,
        ColorRange::Full,
    );
    let mut out = Vec::with_capacity(src_640x400.len());
    let mut buf = vec![128u8; 640 * 480];
    for (idx, frame) in src_640x400.iter().enumerate() {
        let vis = frame.as_ref().to_visible_vec()?;
        buf[640 * 40..640 * 440].copy_from_slice(&vis);
        let t_ns = (idx as u64) * 8_333_333;
        let lease = frame_from_visible_bytes(fmt, t_ns, &buf)?;
        out.push(Arc::new(lease));
    }
    Ok(out)
}

fn calibration_for(w: u32, h: u32) -> CameraCalibration {
    let scale = w as f64 / 1280.0;
    CameraCalibration {
        lens: Lens::Pinhole,
        fx: 720.0 * scale,
        fy: 720.0 * scale,
        cx: w as f64 * 0.5,
        cy: h as f64 * 0.5,
        width: w,
        height: h,
        ..CameraCalibration::default()
    }
}

fn bench_host(
    label: &str,
    host: &mut LoadedHost,
    frames: &[Arc<FrameLease>],
    drain_overlay: bool,
) -> Result<(Vec<f64>, usize), BoxError> {
    let mut times = Vec::with_capacity(frames.len());
    let mut total_poses = 0usize;
    for (idx, frame) in frames.iter().enumerate() {
        let t0 = Instant::now();
        let styx = styx_frame(frame.share()).ok_or("styx_frame")?;
        host.host()
            .feed_foreign("frame", styx.into_handle())
            .map_err(|e| format!("{e:?}"))?;
        host.step().map_err(|e| format!("{e:?}"))?;
        if let Some(val) = host
            .host()
            .take_value("poses")
            .map_err(|e| format!("{e:?}"))?
        {
            if let Some(bytes) = val.bytes()
                && let Some(poses) = TagPoses::read_cell(bytes)
            {
                total_poses += poses.poses.items.len();
            }
        }
        if drain_overlay {
            let _ = host
                .host()
                .take_value("overlay")
                .map_err(|e| format!("{e:?}"))?;
        }
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        if idx >= 5 {
            times.push(ms);
        }
    }
    stats_line(label, &times, &format!("[poses={total_poses}]"));
    Ok((times, total_poses))
}

fn bench_pose_micro(
    label: &str,
    detections: &[ArucoDetections],
    refined: &[RefinedCorners],
    calib: CameraCalibration,
) {
    let cal_f64 = calib.calibration();
    let cal_f32 = CameraCalibrationF32::from_calibration(&cal_f64);
    let uncertainty = PoseUncertainty::default();
    let mut est = TagPoseEstimator::new(0.1651);
    let mut sol = TagPoseSolutions::default();
    let mut f32_out: Vec<TagPoseSolutionF32> = Vec::new();

    let mut t_pnp = Vec::new();
    let mut t_cov = Vec::new();
    let mut t_f32 = Vec::new();
    for (d, r) in detections.iter().zip(refined.iter()) {
        if d.items.is_empty() {
            continue;
        }
        let t0 = Instant::now();
        let _ = est.apply_solutions_into(
            TagCornersArgs {
                detections: d,
                corners: Some(&r.corners),
                calibration: &cal_f64,
            },
            &mut sol,
        );
        let t1 = Instant::now();
        let mut _cov_ok = 0usize;
        for item in &sol.items {
            let (b, _a) = item.covariances_with(
                &cal_f64,
                0.1651,
                item.residual_corner_sigma_px(),
                &uncertainty,
            );
            if b.is_some() {
                _cov_ok += 1;
            }
        }
        let t2 = Instant::now();
        let _ = estimate_tag_poses_f32_with_executor(
            d,
            Some(&r.corners),
            &cal_f32,
            0.1651,
            &InlineExecutor,
            &mut f32_out,
        );
        let t3 = Instant::now();
        t_pnp.push((t1 - t0).as_secs_f64() * 1000.0);
        t_cov.push((t2 - t1).as_secs_f64() * 1000.0);
        t_f32.push((t3 - t2).as_secs_f64() * 1000.0);
    }
    if !t_pnp.is_empty() {
        stats_line(&format!("{label} f64 IPPE+LM20"), &t_pnp, "");
        stats_line(&format!("{label} f64 2x cov"), &t_cov, "");
        stats_line(&format!("{label} f32 IPPE"), &t_f32, "");
    }
}

fn main() -> Result<(), BoxError> {
    let mut plugin_path = PathBuf::new();
    let mut video_path = PathBuf::from("/tmp/cm5-room/frames.raw");
    let mut frames_limit = 300usize;
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let val = args.next().ok_or("missing arg value")?;
        match flag.as_str() {
            "--plugin" => plugin_path = PathBuf::from(val),
            "--video" => video_path = PathBuf::from(val),
            "--frames" => frames_limit = val.parse()?,
            other => return Err(format!("unknown flag {other}").into()),
        }
    }
    if plugin_path.as_os_str().is_empty() {
        return Err("usage: apriltag_pose_bench --plugin LIB.so [--video RAW] [--frames N]".into());
    }

    let mut loader = Loader::new();
    let plugin = Arc::new(loader.open(&plugin_path).map_err(|e| format!("{e:?}"))?);
    let has_tag_overlay = plugin
        .nodes()
        .iter()
        .any(|n| n.id == "eidos:draw.tag_overlay");
    let has_unified = plugin
        .nodes()
        .iter()
        .any(|n| n.id == "eidos:detectors.apriltag_pose");

    let frames_1280 = load_1280x800_frames(&video_path, frames_limit)?;
    let frames_640x400 = make_640x400_frames(&frames_1280)?;
    let frames_640x480 = make_640x480_frames(&frames_640x400)?;

    let datasets: [(&str, u32, u32, &[Arc<FrameLease>]); 3] = [
        ("640x400", 640, 400, &frames_640x400),
        ("640x480", 640, 480, &frames_640x480),
        ("1280x800", 1280, 800, &frames_1280),
    ];

    let mut sample_dets: BTreeMap<&str, (Vec<ArucoDetections>, Vec<RefinedCorners>)> =
        BTreeMap::new();

    for (name, w, h, frames) in datasets {
        println!("\n=== {name} ({} frames, cdylib plugin) ===", frames.len());
        let calib = calibration_for(w, h);

        let mut host = compile_plugin_graph(
            &plugin,
            build_detect_pose_graph(APRILTAG_DETECTOR_GROUP_ID, calib, false, false),
        )?;
        bench_host("cdylib untracked + pose", &mut host, frames, false)?;

        let mut host = compile_plugin_graph(
            &plugin,
            build_detect_pose_graph(APRILTAG_TRACKED_DETECTOR_GROUP_ID, calib, false, false),
        )?;
        bench_host("cdylib tracked + pose", &mut host, frames, false)?;

        let mut host = compile_plugin_graph(
            &plugin,
            build_detect_pose_graph(APRILTAG_TRACKED_DETECTOR_GROUP_ID, calib, true, false),
        )?;
        bench_host("cdylib tracked+pose+2xdraw", &mut host, frames, true)?;

        if has_tag_overlay {
            let mut host = compile_plugin_graph(
                &plugin,
                build_detect_pose_graph(APRILTAG_TRACKED_DETECTOR_GROUP_ID, calib, true, true),
            )?;
            bench_host("cdylib tracked+pose+tag_ov", &mut host, frames, true)?;
        }

        if has_unified {
            let mut host = compile_plugin_graph(&plugin, build_unified_graph(calib, true, false))?;
            bench_host("cdylib unified tracked", &mut host, frames, false)?;

            let mut host = compile_plugin_graph(&plugin, build_unified_graph(calib, true, true))?;
            bench_host("cdylib unified tracked+ov", &mut host, frames, true)?;

            let mut host = compile_plugin_graph(&plugin, build_unified_graph(calib, false, true))?;
            bench_host("cdylib unified untracked+ov", &mut host, frames, true)?;
        }

        if name == "1280x800" {
            let b = GraphBody {
                nodes: vec![
                    {
                        let mut n = NodeDoc::new("host.in");
                        n.kind = NodeKindDoc::HostBridge;
                        n.port_types
                            .insert("frame".to_owned(), FRAME_TYPE_KEY.to_owned());
                        n
                    },
                    NodeDoc::new(APRILTAG_TRACKED_DETECTOR_GROUP_ID),
                    {
                        let mut n = NodeDoc::new("host.out");
                        n.kind = NodeKindDoc::HostBridge;
                        n
                    },
                ],
                edges: vec![
                    edge(0, "frame", 1, "frame"),
                    edge(1, "detections", 2, "detections"),
                    edge(1, "refined_corners", 2, "refined_corners"),
                ],
                groups: Vec::new(),
            };
            let mut host = compile_plugin_graph(&plugin, b)?;
            let mut dets = Vec::new();
            let mut refs = Vec::new();
            for frame in frames.iter().take(150) {
                let s = styx_frame(frame.share()).ok_or("styx_frame")?;
                host.host()
                    .feed_foreign("frame", s.into_handle())
                    .map_err(|e| format!("{e:?}"))?;
                host.step().map_err(|e| format!("{e:?}"))?;
                if let (Some(dv), Some(rv)) = (
                    host.host()
                        .take_value("detections")
                        .map_err(|e| format!("{e:?}"))?,
                    host.host()
                        .take_value("refined_corners")
                        .map_err(|e| format!("{e:?}"))?,
                ) {
                    if let (Some(db), Some(rb)) = (dv.bytes(), rv.bytes())
                        && let (Some(d), Some(r)) =
                            (Detections::read_cell(db), RefinedCorners::read_cell(rb))
                    {
                        dets.push(d.detections);
                        refs.push(r);
                    }
                }
            }
            sample_dets.insert(name, (dets, refs));
        }
    }

    if let Some((dets, refs)) = sample_dets.get("1280x800") {
        println!("\n=== Pose solver micro-breakdown (1280x800, frames with tags) ===");
        bench_pose_micro("pose", dets, refs, calibration_for(1280, 800));
    }

    Ok(())
}
