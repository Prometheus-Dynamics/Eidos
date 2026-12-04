//! End-to-end `daedalus-loader` plugin tests (`A7`, MV-D10):
//! builds `eidos-daedalus-plugin` as a `cdylib`, loads it via
//! [`daedalus_loader::Loader::open`], wraps its [`PluginBackend`] with
//! [`styx_daedalus::with_plugin_frames`], plans and executes tag-detection and
//! tag-pose graphs strictly through the loaded plugin (with nothing statically
//! linked into the plugin registry), and verifies bit-identical outputs against
//! in-process [`CpuBackend`] execution.
#![cfg(feature = "dylib")]

mod common;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;

use daedalus::layers::graph::{GraphBody, Lit, LitField, NodeKindDoc};
use daedalus::layers::planner::explain::explain_plan;
use daedalus::prelude::{Config, LoadOptions, LoadedHost, Registry, plan};
use daedalus_loader::{Loader, Plugin, PluginBackend};
use daedalus_types::WireForm;
use eidos_aruco::ArucoDictionaryKind;
use eidos_core::{FrameLease, FrameLeaseCompat};
use eidos_daedalus::aruco::{
    APRILTAG_TRACKED_DETECTOR_GROUP_ID, ARUCO_DETECTOR_GROUP_ID, Lens, PoseConfig,
};
use eidos_daedalus::frames::{StyxFrame, read_frame, styx_frame, styx_frame_with_second};
use eidos_daedalus::templates::{CameraInput, DetectorTemplate, detector_graph, ports};
use eidos_daedalus::types::{
    CameraCalibration, Detections, Mask, RefinedCorners, RejectedMarkers, TagPoseSolutions,
    TagPoses,
};
use styx_daedalus::with_plugin_frames;

const PACKAGE: &str = "eidos-daedalus-plugin";
const LIB_NAME: &str = "eidos_daedalus_plugin";

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

/// Builds the plugin with the cargo running this test, in the same profile,
/// and returns the library's path.
fn build_plugin() -> PathBuf {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let mut command = Command::new(cargo);
    command
        .args(["build", "-p", PACKAGE, "--lib", "--message-format=json"])
        .current_dir(workspace_root())
        .stderr(Stdio::inherit());
    if !cfg!(debug_assertions) {
        command.arg("--release");
    }
    let output = command.output().expect("spawn cargo build");
    assert!(output.status.success(), "plugin build failed");
    let stdout = String::from_utf8(output.stdout).expect("cargo output is UTF-8");
    stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|message| {
            message["reason"] == "compiler-artifact" && message["target"]["name"] == LIB_NAME
        })
        .flat_map(|message| {
            message["filenames"]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter_map(|path| path.as_str().map(PathBuf::from))
        })
        .find(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.ends_with(std::env::consts::DLL_SUFFIX))
        })
        .expect("cargo reported no cdylib for the plugin")
}

/// Packs flat config-field consts into `consts["config"]` matching
/// `common::compile`, then plans `graph` exclusively against the loaded
/// `plugin`'s nodes. When `wrap_frames` is false, plans against a bare
/// [`PluginBackend`] without `styx_daedalus::with_plugin_frames` to prove
/// Option A auto-declared `ForeignTyped` (`DDCL` tag 12) discovery.
fn compile_plugin_with_options(
    plugin: &Arc<Plugin>,
    mut graph: GraphBody,
    expect_pyramid: bool,
    wrap_frames: bool,
) -> LoadedHost {
    let mut registry = Registry::new();
    plugin
        .join(&mut registry)
        .expect("join plugin declarations into empty registry");

    // Infer missing HostBridge output port types from the connected source node.
    let mut inferred: Vec<(usize, String, String)> = Vec::new();
    for edge in &graph.edges {
        let to_idx = edge.to.node as usize;
        let from_idx = edge.from.node as usize;
        if graph.nodes.get(to_idx).is_some_and(|n| {
            n.kind == NodeKindDoc::HostBridge && !n.port_types.contains_key(&edge.to.port)
        }) && let Some(from_node) = graph.nodes.get(from_idx)
            && let Some(entry) = registry.entry(&from_node.id)
            && let Some(port) = entry.decl.outputs.iter().find(|p| p.name == edge.from.port)
            && let daedalus_registry::TypeRef::Key(k) = entry.port_type(port)
        {
            inferred.push((to_idx, edge.to.port.clone(), k.as_str().to_owned()));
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
    let planned = if wrap_frames {
        let backend = with_plugin_frames(PluginBackend::new(Arc::clone(plugin), 0));
        plan(&graph, &registry, &[&backend], &Config::default()).expect("plan graph on plugin")
    } else {
        let backend = PluginBackend::new(Arc::clone(plugin), 0);
        plan(&graph, &registry, &[&backend], &Config::default())
            .expect("plan graph on bare PluginBackend")
    };
    if expect_pyramid {
        let explain = explain_plan(&planned);
        let pyramid_adds: Vec<_> = explain
            .added
            .iter()
            .filter(|a| a.id == eidos_daedalus::ids::PYRAMID_BUILD)
            .collect();
        assert_eq!(
            pyramid_adds.len(),
            1,
            "planner must auto-insert eidos:pyramid.build from loaded cdylib plugin; got: {:?}",
            explain.added
        );
    }
    LoadedHost::load(planned, LoadOptions::default()).expect("load plugin host")
}

/// Plans `graph` exclusively against `plugin` with `with_plugin_frames`.
fn compile_plugin_raw(plugin: &Arc<Plugin>, graph: GraphBody, expect_pyramid: bool) -> LoadedHost {
    compile_plugin_with_options(plugin, graph, expect_pyramid, true)
}

/// Plans `graph` exclusively against `plugin` and asserts that Daedalus
/// automatically inserts `eidos:pyramid.build`.
fn compile_plugin(plugin: &Arc<Plugin>, graph: GraphBody) -> LoadedHost {
    compile_plugin_raw(plugin, graph, true)
}

/// Reads the visible bytes of a `styx:frame` output from a host bridge.
fn take_frame_bytes(host: &mut LoadedHost, port: &str) -> Vec<u8> {
    let value = host
        .host()
        .take_value(port)
        .expect("take frame value")
        .expect("frame output present");
    let daedalus::layers::value::Owner::Foreign(shared) = &value.owner else {
        panic!("port `{port}` is not a foreign frame: {value:?}");
    };
    let styx = StyxFrame::checked(shared.clone()).expect("styx:frame handle");
    let read = read_frame(&styx).expect("read foreign frame");
    read.frame_ref().to_visible_vec().expect("visible bytes")
}

/// Decodes a required `WireForm` output from the loaded plugin's host bridge.
fn take_wire_required<T: WireForm>(host: &mut LoadedHost, port: &str) -> T {
    let value = host
        .host()
        .take_value(port)
        .expect("take value")
        .unwrap_or_else(|| panic!("port `{port}` missing"));
    let bytes = value
        .bytes()
        .unwrap_or_else(|| panic!("port `{port}` did not cross as bytes: {value:?}"));
    T::read_cell(bytes).unwrap_or_else(|| panic!("failed to decode WireForm on port `{port}`"))
}

/// Decodes a `WireForm` output from the loaded plugin's host bridge.
fn take_wire<T: WireForm + Default>(host: &mut LoadedHost, port: &str) -> T {
    let Some(value) = host.host().take_value(port).expect("take value") else {
        return T::default();
    };
    let bytes = value
        .bytes()
        .unwrap_or_else(|| panic!("port `{port}` did not cross as bytes: {value:?}"));
    T::read_cell(bytes).unwrap_or_else(|| panic!("failed to decode WireForm on port `{port}`"))
}

/// Feeds one `styx:frame` into the plugin host and decodes the three tag
/// detection outputs across the plugin boundary.
fn run_plugin_graph(
    host: &mut LoadedHost,
    frame: &FrameLease,
) -> (Detections, RejectedMarkers, RefinedCorners) {
    let styx = styx_frame(frame.share()).expect("styx frame");
    host.host()
        .feed_foreign(ports::FRAME, styx.into_handle())
        .expect("feed styx:frame foreign handle");
    host.step().expect("step plugin graph");
    let detections: Detections = take_wire(host, ports::DETECTIONS);
    let rejected: RejectedMarkers = take_wire(host, ports::REJECTED);
    let refined: RefinedCorners = take_wire(host, ports::REFINED_CORNERS);
    (detections, rejected, refined)
}

/// Builds `eidos-daedalus-plugin`, loads it with `daedalus-loader`, and checks
/// that both tag-detection and tag-pose graphs run end-to-end strictly through
/// the loaded `cdylib` plugin and produce bit-identical outputs to in-process
/// `CpuBackend`.
///
/// Run with:
/// `cargo test -p eidos-daedalus --features dylib --test dylib_load -- --ignored`.
#[test]
#[ignore = "builds the plugin library separately; run with -p eidos-daedalus --features dylib -- --ignored"]
fn cdylib_plugin_runs_tag_and_pose_graphs_identically_to_in_process() {
    let path = build_plugin();
    let mut loader = Loader::new();
    let plugin = Arc::new(
        loader
            .open(&path)
            .unwrap_or_else(|error| panic!("load {}: {error}", path.display())),
    );
    assert_eq!(plugin.name(), eidos_daedalus::PLUGIN_ID);
    assert!(
        plugin.backend(eidos_daedalus::PLUGIN_ID).is_some(),
        "expected `{}` backend in loaded plugin",
        eidos_daedalus::PLUGIN_ID
    );
    let static_registry = common::registry();
    let static_ids: BTreeSet<String> = static_registry
        .entries()
        .map(|entry| entry.decl.id.to_owned())
        .collect();
    let plugin_ids: BTreeSet<String> = plugin
        .nodes()
        .iter()
        .map(|decl| decl.id.clone())
        .collect();
    assert_eq!(
        plugin_ids, static_ids,
        "plugin must export the exact full set of nodes registered by eidos_daedalus::register"
    );
    assert!(
        plugin_ids.len() >= 175,
        "expected full Eidos catalog + static + copy + detector groups, got {}",
        plugin_ids.len()
    );

    // Verify catalog parameter metadata (label, unit, description, default, rule)
    // survives `daedalus_plugin_describe` -> `Plugin::join`.
    let mut joined_registry = Registry::new();
    plugin
        .join(&mut joined_registry)
        .expect("join full plugin catalog into empty registry");
    let blur = joined_registry
        .entry("eidos:filter.gaussian_blur")
        .expect("eidos:filter.gaussian_blur in loaded plugin");
    let radius = blur
        .decl
        .inputs
        .iter()
        .find(|p| p.name == "radius")
        .expect("radius param port");
    assert!(radius.optional);
    assert_eq!(radius.label, "Radius");
    assert_eq!(radius.unit, "px");
    assert!(!radius.description.is_empty());
    assert!(radius.default.is_some());
    assert!(radius.rule.min.is_some() && radius.rule.max.is_some());

    let color_mask = joined_registry
        .entry("eidos:color.mask")
        .expect("eidos:color.mask in loaded plugin");
    let min_h = color_mask
        .decl
        .inputs
        .iter()
        .find(|p| p.name == "min_h")
        .expect("min_h param port");
    assert_eq!(min_h.label, "Min h");
    assert_eq!(min_h.unit, "deg");

    // 1. Tag detector graph (pyramid.build -> mask_prep_runs -> quads_from_runs
    //    -> decode -> validate -> refine): multi-tick stateful plugin execution
    //    vs in-process, bit-for-bit identical.
    let graph = detector_graph(&DetectorTemplate::default()).expect("detector graph");
    let mut in_proc = common::compile(&static_registry, graph.clone());
    let mut loaded = compile_plugin(&plugin, graph);

    for (tick, shift) in [0usize, 6, 12, 18].into_iter().enumerate() {
        let frame = Arc::new(common::marker_scene(
            ArucoDictionaryKind::Aruco4x4_50,
            &[3, 10, 17],
            640,
            400,
            shift,
            (tick + 1) as u64,
        ));
        let expected = common::run_graph(&mut in_proc, &frame);
        let (det, rej, refined) = run_plugin_graph(&mut loaded, &frame);
        assert_eq!(det.detections.items.len(), 3, "shift {shift}");
        assert_eq!(
            det.detections, expected.detections,
            "detections shift {shift}"
        );
        assert_eq!(rej.items, expected.rejected, "rejected shift {shift}");
        assert_eq!(refined.corners, expected.refined, "refined shift {shift}");
    }

    // 2. Tag detector + tag pose graph: exercises CameraCalibration consts and
    //    TagPoses + TagPoseSolutions WireForm outputs across the plugin boundary.
    let calibration = CameraCalibration {
        lens: Lens::Pinhole,
        fx: 500.0,
        fy: 500.0,
        cx: 320.0,
        cy: 200.0,
        width: 640,
        height: 400,
        ..CameraCalibration::default()
    };
    let pose_template = DetectorTemplate {
        camera: CameraInput::Constant(calibration),
        pose: Some(PoseConfig {
            tag_size_m: 0.1651,
            ..PoseConfig::default()
        }),
        ..DetectorTemplate::default()
    };
    let pose_graph = detector_graph(&pose_template).expect("pose detector graph");
    let mut in_proc_pose = common::compile(&static_registry, pose_graph.clone());
    let mut loaded_pose = compile_plugin(&plugin, pose_graph);

    let frame = Arc::new(common::marker_scene(
        ArucoDictionaryKind::Aruco4x4_50,
        &[3, 10, 17],
        640,
        400,
        0,
        1,
    ));
    let expected = common::run_graph(&mut in_proc_pose, &frame);
    let expected_poses = in_proc_pose
        .host()
        .take_value(ports::POSES)
        .expect("take poses")
        .expect("poses present");
    let expected_poses = expected_poses.typed::<TagPoses>().expect("TagPoses");
    let expected_solutions = in_proc_pose
        .host()
        .take_value(ports::POSE_SOLUTIONS)
        .expect("take solutions")
        .expect("solutions present");
    let expected_solutions = expected_solutions
        .typed::<TagPoseSolutions>()
        .expect("TagPoseSolutions");

    let (det, rej, refined) = run_plugin_graph(&mut loaded_pose, &frame);
    let plugin_poses: TagPoses = take_wire(&mut loaded_pose, ports::POSES);
    let plugin_solutions: TagPoseSolutions = take_wire(&mut loaded_pose, ports::POSE_SOLUTIONS);

    assert_eq!(det.detections, expected.detections);
    assert_eq!(rej.items, expected.rejected);
    assert_eq!(refined.corners, expected.refined);
    assert_eq!(plugin_poses.poses.items.len(), 3);
    assert_eq!(&plugin_poses, expected_poses);
    assert_eq!(&plugin_solutions, expected_solutions);

    // 3. Styx P3 paired hardware level 1 (`StyxFrame::from_lease_with_second`)
    //    crosses the cdylib plugin boundary via `SecondFrameInterface`, gets
    //    adopted by the plugin's planner-inserted `eidos:pyramid.build`, and
    //    produces bit-identical detections.
    let half = common::half_level(&frame);
    let styx_half = styx_frame(half).expect("half styx");
    let paired =
        styx_frame_with_second(frame.share(), Some(styx_half)).expect("paired p3 styx frame");
    loaded
        .host()
        .feed_foreign(ports::FRAME, paired.into_handle())
        .expect("feed paired P3 frame");
    loaded.step().expect("step paired P3 plugin tick");
    let p3_det: Detections = take_wire(&mut loaded, ports::DETECTIONS);
    let p3_refined: RefinedCorners = take_wire(&mut loaded, ports::REFINED_CORNERS);
    assert_eq!(p3_det.detections, expected.detections);
    assert_eq!(p3_refined.corners, expected.refined);

    // 4. Composed detector groups (`eidos:detectors.aruco` and
    //    `eidos:detectors.apriltag_tracked`) running directly through the
    //    loaded `cdylib` plugin match in-process group expansion bit-for-bit.
    {
        let mut b = common::TestGraph::new();
        b.host_input(ports::FRAME, eidos_daedalus::types::FRAME_TYPE_KEY, false);
        b.add_node(ARUCO_DETECTOR_GROUP_ID, "det");
        b.from_host(ports::FRAME, "det", "frame");
        b.to_host("det", "detections", ports::DETECTIONS);
        b.to_host("det", "rejected", ports::REJECTED);
        b.to_host("det", "refined_corners", ports::REFINED_CORNERS);
        let group_graph = b.build();

        let mut in_proc_group = common::compile(&static_registry, group_graph.clone());
        let mut plugin_group = compile_plugin_raw(&plugin, group_graph, false);

        let expected = common::run_graph(&mut in_proc_group, &frame);
        let (det, rej, refined) = run_plugin_graph(&mut plugin_group, &frame);
        assert_eq!(det.detections.items.len(), 3);
        assert_eq!(det.detections, expected.detections);
        assert_eq!(rej.items, expected.rejected);
        assert_eq!(refined.corners, expected.refined);
    }

    {
        let mut b = common::TestGraph::new();
        b.host_input(ports::FRAME, eidos_daedalus::types::FRAME_TYPE_KEY, false);
        b.add_node(APRILTAG_TRACKED_DETECTOR_GROUP_ID, "tracked");
        b.from_host(ports::FRAME, "tracked", "frame");
        b.to_host("tracked", "detections", ports::DETECTIONS);
        b.to_host("tracked", "rejected", ports::REJECTED);
        b.to_host("tracked", "refined_corners", ports::REFINED_CORNERS);
        let tracked_graph = b.build();

        let mut in_proc_tracked = common::compile(&static_registry, tracked_graph.clone());
        let mut plugin_tracked = compile_plugin_raw(&plugin, tracked_graph, false);

        for (tick, shift) in [0usize, 6, 12, 18].into_iter().enumerate() {
            let april_frame = Arc::new(common::marker_scene(
                ArucoDictionaryKind::AprilTag36h11,
                &[1, 4, 9],
                640,
                400,
                shift,
                (tick + 1) as u64,
            ));
            let expected = common::run_graph(&mut in_proc_tracked, &april_frame);
            let (det, rej, refined) = run_plugin_graph(&mut plugin_tracked, &april_frame);
            assert_eq!(det.detections.items.len(), 3, "tracked shift {shift}");
            assert_eq!(
                det.detections, expected.detections,
                "tracked detections shift {shift}"
            );
            assert_eq!(rej.items, expected.rejected, "tracked rejected shift {shift}");
            assert_eq!(
                refined.corners, expected.refined,
                "tracked refined shift {shift}"
            );
        }
    }

    // 5. Multi-stage op-catalog pipeline crossing `styx:frame` in/out,
    //    non-default catalog param constants, zero-copy internal plugin edges
    //    (`Frame -> Frame -> Mask -> Contours -> Frame`), AND host-facing
    //    `eidos:mask` WireForm output — bit-identical to in-process `CpuBackend`.
    {
        let mut b = common::TestGraph::new();
        b.host_input("frame", eidos_daedalus::types::FRAME_TYPE_KEY, false);
        b.add_node("eidos:filter.gaussian_blur", "blur");
        b.set_const("blur", "radius", Lit::Int(3));
        b.add_node("eidos:mask.adaptive_mean_threshold", "thresh");
        b.set_const("thresh", "radius", Lit::Int(5));
        b.add_node("eidos:contour.find", "contours");
        b.add_node("eidos:draw.contours", "draw");
        b.from_host("frame", "blur", "frame");
        b.connect("blur", "frame", "thresh", "frame");
        b.connect("thresh", "mask", "contours", "mask");
        b.from_host("frame", "draw", "frame");
        b.connect("contours", "contours", "draw", "contours");
        b.to_host("draw", "frame", "drawn");
        b.to_host("thresh", "mask", "mask");
        let cat_graph = b.build();

        let mut in_proc_cat = common::compile(&static_registry, cat_graph.clone());
        let mut plugin_cat = compile_plugin_raw(&plugin, cat_graph, false);

        // Step in-process.
        let in_styx = styx_frame(frame.share()).expect("in styx frame");
        in_proc_cat
            .host()
            .feed_foreign("frame", in_styx.into_handle())
            .expect("feed in-proc");
        in_proc_cat.step().expect("step in-proc catalog");
        let expected_drawn = take_frame_bytes(&mut in_proc_cat, "drawn");
        let expected_mask = in_proc_cat
            .host()
            .take_value("mask")
            .expect("take in-proc mask")
            .expect("in-proc mask present");
        let expected_mask = expected_mask
            .typed::<Mask>()
            .expect("in-proc Mask")
            .mask
            .as_frame()
            .to_visible_vec()
            .expect("in-proc mask bytes");

        // Step through loaded cdylib plugin.
        let plug_styx = styx_frame(frame.share()).expect("plug styx frame");
        plugin_cat
            .host()
            .feed_foreign("frame", plug_styx.into_handle())
            .expect("feed plugin");
        plugin_cat.step().expect("step plugin catalog");
        let plugin_drawn = take_frame_bytes(&mut plugin_cat, "drawn");
        let plugin_mask: Mask = take_wire_required(&mut plugin_cat, "mask");
        let plugin_mask_bytes = plugin_mask
            .mask
            .as_frame()
            .to_visible_vec()
            .expect("plugin mask bytes");

        assert!(!plugin_drawn.is_empty());
        assert_eq!(plugin_drawn, expected_drawn, "catalog drawn frame mismatch");
        assert_eq!(plugin_mask_bytes, expected_mask, "catalog mask mismatch");
    }

    // 6. Live `patch_const` on a running catalog op inside the `cdylib` plugin.
    {
        let blur_graph = |radius: i64| {
            let mut b = common::TestGraph::new();
            b.host_input("frame", eidos_daedalus::types::FRAME_TYPE_KEY, false);
            b.add_node("eidos:filter.gaussian_blur", "blur");
            b.set_const("blur", "radius", Lit::Int(radius));
            b.from_host("frame", "blur", "frame");
            b.to_host("blur", "frame", "out");
            b.build()
        };

        let mut in_proc_r1 = common::compile(&static_registry, blur_graph(1));
        let mut in_proc_r4 = common::compile(&static_registry, blur_graph(4));
        let mut plugin_live = compile_plugin_raw(&plugin, blur_graph(1), false);

        let step_once = |host: &mut LoadedHost| {
            let s = styx_frame(frame.share()).expect("styx");
            host.host()
                .feed_foreign("frame", s.into_handle())
                .expect("feed");
            host.step().expect("step");
            take_frame_bytes(host, "out")
        };

        let expected_r1 = step_once(&mut in_proc_r1);
        let expected_r4 = step_once(&mut in_proc_r4);
        assert_ne!(expected_r1, expected_r4, "blur r=1 and r=4 must differ");

        let plugin_r1 = step_once(&mut plugin_live);
        assert_eq!(plugin_r1, expected_r1, "initial blur r=1 mismatch");

        plugin_live
            .patch_const("blur", "radius", Lit::Int(4))
            .expect("live patch_const on catalog node inside plugin");
        let plugin_r4 = step_once(&mut plugin_live);
        assert_eq!(plugin_r4, expected_r4, "live-patched blur r=4 mismatch");
    }

    // 7. Cross-kind internal plugin interop (HeliOS Seam 5 overlay + pose):
    //    `eidos:detectors.aruco` (detector group) fans out `eidos:detections`
    //    via zero-copy `hand_inside` to BOTH `eidos:draw.detections` (catalog
    //    op emitting burned-in `styx:frame`) AND `eidos:aruco.pose` (static
    //    node emitting `eidos:tag_poses` WireForm).
    {
        let mut b = common::TestGraph::new();
        b.host_input("frame", eidos_daedalus::types::FRAME_TYPE_KEY, false);
        b.add_node(ARUCO_DETECTOR_GROUP_ID, "det");
        b.add_node("eidos:draw.detections", "overlay");
        b.add_node(eidos_daedalus::ids::POSE, "pose");
        b.set_const("pose", "tag_size_m", Lit::Float(0.1651));
        b.set_const(
            "pose",
            "camera",
            common::host_value_to_lit(calibration.to_host_value()),
        );
        b.from_host("frame", "det", "frame");
        b.from_host("frame", "overlay", "frame");
        b.connect("det", "detections", "overlay", "detections");
        b.connect("det", "detections", "pose", "detections");
        b.connect("det", "refined_corners", "pose", "refined_corners");
        b.to_host("overlay", "frame", "overlay_frame");
        b.to_host("pose", "poses", "poses");
        b.to_host("pose", "solutions", "solutions");
        let interop_graph = b.build();

        let mut in_proc_interop = common::compile(&static_registry, interop_graph.clone());
        let mut plugin_interop = compile_plugin_raw(&plugin, interop_graph, false);

        let in_styx = styx_frame(frame.share()).expect("in styx");
        in_proc_interop
            .host()
            .feed_foreign("frame", in_styx.into_handle())
            .expect("feed in-proc");
        in_proc_interop.step().expect("step in-proc interop");
        let expected_overlay = take_frame_bytes(&mut in_proc_interop, "overlay_frame");
        let expected_poses = in_proc_interop
            .host()
            .take_value("poses")
            .expect("take poses")
            .expect("poses present");
        let expected_poses = expected_poses.typed::<TagPoses>().expect("TagPoses");

        let plug_styx = styx_frame(frame.share()).expect("plug styx");
        plugin_interop
            .host()
            .feed_foreign("frame", plug_styx.into_handle())
            .expect("feed plugin");
        plugin_interop.step().expect("step plugin interop");
        let plugin_overlay = take_frame_bytes(&mut plugin_interop, "overlay_frame");
        let plugin_poses: TagPoses = take_wire(&mut plugin_interop, "poses");

        assert_eq!(plugin_overlay, expected_overlay, "overlay frame mismatch");
        assert_eq!(plugin_poses.poses.items.len(), 3);
        assert_eq!(&plugin_poses, expected_poses, "interop poses mismatch");
    }

    // 8. Option A auto-declared ForeignTyped (`DDCL` tag 12) + unwired multi-output
    //    ports (`Daedalus 842656fe`):
    //    - `plugin.foreign_types()` must advertise `styx:frame` automatically so stock
    //      `daedalusd` / `PluginSet` routes `styx:frame` handles without `with_plugin_frames`.
    //    - Multi-output nodes (`eidos:detectors.aruco` and `eidos:aruco.pose`) with unwired
    //      trailing outputs (`rejected`, `refined_corners`, `solutions`) must plan and execute
    //      cleanly on a bare `PluginBackend::new` (no `with_plugin_frames`).
    {
        let frame_key = daedalus_types::TypeKey::new(eidos_daedalus::types::FRAME_TYPE_KEY);
        assert!(
            plugin.foreign_types().contains(&frame_key),
            "plugin must auto-declare `{}` in DDCL tag 12 foreign_types; got: {:?}",
            eidos_daedalus::types::FRAME_TYPE_KEY,
            plugin.foreign_types()
        );

        let mut b = common::TestGraph::new();
        b.host_input("frame", eidos_daedalus::types::FRAME_TYPE_KEY, false);
        b.add_node(ARUCO_DETECTOR_GROUP_ID, "det");
        b.add_node(eidos_daedalus::ids::POSE, "pose");
        b.set_const("pose", "tag_size_m", Lit::Float(0.1651));
        b.set_const(
            "pose",
            "camera",
            common::host_value_to_lit(calibration.to_host_value()),
        );
        b.from_host("frame", "det", "frame");
        // Intentionally leave `det.rejected`, `det.refined_corners`, and `pose.solutions` unwired.
        b.connect("det", "detections", "pose", "detections");
        b.to_host("pose", "poses", "poses");
        let sparse_graph = b.build();

        // Bare `PluginBackend::new` without `with_plugin_frames`: relies on Option A
        // auto-declared `styx:frame` foreign type discovery.
        let mut bare_host = compile_plugin_with_options(&plugin, sparse_graph, false, false);

        let s = styx_frame(frame.share()).expect("styx frame");
        bare_host
            .host()
            .feed_foreign("frame", s.into_handle())
            .expect("feed styx:frame into bare PluginBackend");
        bare_host
            .step()
            .expect("step sparse multi-output graph without panic");
        let sparse_poses: TagPoses = take_wire(&mut bare_host, "poses");
        assert_eq!(sparse_poses.poses.items.len(), 3);
    }
}
