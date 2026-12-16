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

use daedalus::layers::graph::{GraphBody, Lit, LitField, NodeDoc, NodeKindDoc};
use daedalus::layers::planner::explain::explain_plan;
use daedalus::prelude::{Config, LoadOptions, LoadedHost, Planned, Registry, plan};
use daedalus_backend::Backend;
use daedalus_loader::{Loader, Plugin, PluginBackend};
use daedalus_types::{Scalar, Typed, WireForm};
use daedalus_wire::codec::Writer;
use daedalus_wire::{Schema, WireType, WireValue, encode_bare};
use eidos_aruco::ArucoDictionaryKind;
use eidos_core::{
    ColorRange, ColorSpace, FourCc, FrameLease, FrameLeaseCompat, MediaFormat, Resolution,
    frame_from_visible_bytes,
};
use eidos_daedalus::aruco::{
    APRILTAG_DETECTOR_GROUP_ID, APRILTAG_TRACKED_DETECTOR_GROUP_ID, ARUCO_DETECTOR_GROUP_ID, Lens,
    PoseConfig,
};
use eidos_daedalus::calibration::{CalibrationTarget, CalibrationViewIds, TargetKind};
use eidos_daedalus::frames::{StyxFrame, read_frame, styx_frame, styx_frame_with_second};
use eidos_daedalus::templates::{
    CalibrationTemplate, CameraInput, DetectorTemplate, calibration_document, detector_graph, ports,
};
use eidos_daedalus::types::{
    CameraCalibration, Detections, KnownTagPoses, KnownTagValue, Mask, MultiTagPose, Pose3,
    RefinedCorners, RejectedMarkers, TagPoseSolutions, TagPoses, Vector3,
};
use styx_daedalus::with_plugin_frames;
// Linked so cargo builds the fixture plugin's cdylib with this test
// (`styx_fixture_library` finds it).
use styx_daedalus_fixture as _;

const PACKAGE: &str = "eidos-daedalus-plugin";
const LIB_NAME: &str = "eidos_daedalus_plugin";
const STYX_FIXTURE_PACKAGE: &str = "styx-daedalus-fixture";
const STYX_FIXTURE_LIB: &str = "styx_daedalus_fixture";

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

/// Builds the plugin with the cargo running this test, in the same profile,
/// and returns the library's path.
fn build_plugin() -> PathBuf {
    build_cdylib(PACKAGE, LIB_NAME)
}

/// Styx's fixture plugin (`styx-daedalus-fixture`, with its `daedalus`
/// feature): a plugin of its own whose `styx_fixture.pass` gives a frame on
/// as it is, so a frame reaches an Eidos node from a node of another plugin,
/// as `styx.source` feeds one on a board. Cargo builds its cdylib with this
/// test (a dev-dependency it links) but leaves it in the target folder: the
/// newest `libstyx_daedalus_fixture.so` there, in the layout with a folder
/// per build unit (`<profile>/build/<package>/<hash>/out`) or the one before
/// it (`<profile>/deps`), as Styx's own fixture test finds it.
fn styx_fixture_library() -> PathBuf {
    let file = format!(
        "{}{STYX_FIXTURE_LIB}{}",
        std::env::consts::DLL_PREFIX,
        std::env::consts::DLL_SUFFIX
    );
    let exe = std::env::current_exe().expect("the test's path");
    let mut found: Vec<PathBuf> = Vec::new();
    for dir in exe.ancestors().skip(1).take(5) {
        found.push(dir.join(&file));
        found.push(dir.join("deps").join(&file));
        if let Ok(units) = std::fs::read_dir(dir.join("build").join(STYX_FIXTURE_PACKAGE)) {
            found.extend(
                units
                    .flatten()
                    .map(|unit| unit.path().join("out").join(&file)),
            );
        }
    }
    found
        .into_iter()
        .filter_map(|path| Some((path.metadata().ok()?.modified().ok()?, path)))
        .max_by_key(|(modified, _)| *modified)
        .map(|(_, path)| path)
        .unwrap_or_else(|| panic!("cargo built no {file} beside {}", exe.display()))
}

/// Builds `package`'s library with the cargo running this test, in the same
/// profile, and returns its cdylib's path.
fn build_cdylib(package: &str, lib_name: &str) -> PathBuf {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let mut command = Command::new(cargo);
    command
        .args(["build", "-p", package, "--lib", "--message-format=json"])
        .current_dir(workspace_root())
        .stderr(Stdio::inherit());
    if !cfg!(debug_assertions) {
        command.arg("--release");
    }
    let output = command.output().expect("spawn cargo build");
    assert!(output.status.success(), "{package} build failed");
    let stdout = String::from_utf8(output.stdout).expect("cargo output is UTF-8");
    stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|message| {
            message["reason"] == "compiler-artifact" && message["target"]["name"] == lib_name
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
        .unwrap_or_else(|| panic!("cargo reported no cdylib for {package}"))
}

/// Packs flat config-field consts into `consts["config"]` matching
/// `common::compile`, then plans `graph` against the loaded `plugins`' nodes
/// only, each on its own [`PluginBackend`] (wrapped with
/// `styx_daedalus::with_plugin_frames` when `wrap_frames`). The planner's
/// refusal comes back in its words.
fn plan_on_plugins(
    plugins: &[&Arc<Plugin>],
    mut graph: GraphBody,
    wrap_frames: bool,
) -> Result<Planned, String> {
    let mut registry = Registry::new();
    for plugin in plugins {
        plugin
            .join(&mut registry)
            .expect("join plugin declarations into empty registry");
    }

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
    let backends: Vec<Box<dyn Backend>> = plugins
        .iter()
        .map(|plugin| {
            let backend = PluginBackend::new(Arc::clone(plugin), 0);
            if wrap_frames {
                Box::new(with_plugin_frames(backend)) as Box<dyn Backend>
            } else {
                Box::new(backend)
            }
        })
        .collect();
    let backends: Vec<&dyn Backend> = backends.iter().map(Box::as_ref).collect();
    plan(&graph, &registry, &backends, &Config::default()).map_err(|error| error.to_string())
}

/// Plans `graph` on `plugin` alone ([`plan_on_plugins`]), checks the
/// planner inserted `eidos:pyramid.build` when `expect_pyramid`, and loads it.
/// When `wrap_frames` is false, plans against a bare [`PluginBackend`] to
/// prove Option A auto-declared `ForeignTyped` (`DDCL` tag 12) discovery.
fn compile_plugin_with_options(
    plugin: &Arc<Plugin>,
    graph: GraphBody,
    expect_pyramid: bool,
    wrap_frames: bool,
) -> LoadedHost {
    let planned = plan_on_plugins(&[plugin], graph, wrap_frames)
        .unwrap_or_else(|error| panic!("plan graph on plugin: {error}"));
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
    let plugin_ids: BTreeSet<String> = plugin.nodes().iter().map(|decl| decl.id.clone()).collect();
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
    // Check the serialized declarations after the host has joined the plugin.
    // Cover a catalog op, a hand-written stage, and both group builders.
    for (id, title) in [
        ("eidos:filter.gaussian_blur", "Gaussian blur"),
        ("eidos:aruco.mask_prep_runs", "Mask prep (runs)"),
        (ARUCO_DETECTOR_GROUP_ID, "ArUco detector"),
        (
            APRILTAG_TRACKED_DETECTOR_GROUP_ID,
            "AprilTag detector (tracked)",
        ),
    ] {
        let decl = joined_registry.entry(id).expect("loaded node").decl;
        assert_eq!(decl.label, title, "{id} after plugin load");
    }
    // The loaded plugin declares the types the in-process registry does, each
    // with the same expression: `wire_forms::expression_codec` walks the
    // in-process ones, so it walks what a host learns its codecs from.
    let declared = |registry: &Registry| -> Vec<(String, u64)> {
        registry
            .types()
            .records()
            .map(|record| {
                (
                    record.key.as_str().to_owned(),
                    record.expr.structural_hash(),
                )
            })
            .collect()
    };
    assert_eq!(
        declared(&joined_registry),
        declared(&static_registry),
        "the loaded plugin's type declarations are the in-process registry's"
    );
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
    let expected_poses = expected_poses.read(TagPoses::clone).expect("TagPoses");
    let expected_solutions = in_proc_pose
        .host()
        .take_value(ports::POSE_SOLUTIONS)
        .expect("take solutions")
        .expect("solutions present");
    let expected_solutions = expected_solutions
        .read(TagPoseSolutions::clone)
        .expect("TagPoseSolutions");

    let (det, rej, refined) = run_plugin_graph(&mut loaded_pose, &frame);
    let plugin_poses: TagPoses = take_wire(&mut loaded_pose, ports::POSES);
    let plugin_solutions: TagPoseSolutions = take_wire(&mut loaded_pose, ports::POSE_SOLUTIONS);

    assert_eq!(det.detections, expected.detections);
    assert_eq!(rej.items, expected.rejected);
    assert_eq!(refined.corners, expected.refined);
    assert_eq!(plugin_poses.poses.items.len(), 3);
    assert_eq!(plugin_poses, expected_poses);
    assert_eq!(plugin_solutions, expected_solutions);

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
            assert_eq!(
                rej.items, expected.rejected,
                "tracked rejected shift {shift}"
            );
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
            .read(|mask: &Mask| mask.mask.as_frame().to_visible_vec())
            .expect("in-proc Mask")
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

    // 7. Cross-kind internal plugin interop (overlay + pose, as a host pipeline wires them):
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
        let expected_poses = expected_poses.read(TagPoses::clone).expect("TagPoses");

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
        assert_eq!(plugin_poses, expected_poses, "interop poses mismatch");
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

    // 9. Dropdown `family` enum policy export + live `patch_const` family
    //    switching across AprilTag 36h11 -> AprilTag 16h5 -> ArUco 4x4_50 on
    //    BOTH `eidos:detectors.apriltag_tracked` and `eidos:detectors.apriltag_pose`.
    {
        for (node_id, port_name) in [
            (APRILTAG_DETECTOR_GROUP_ID, "dictionary"),
            (APRILTAG_TRACKED_DETECTOR_GROUP_ID, "dictionary"),
            (eidos_daedalus::ids::APRILTAG_POSE, "family"),
        ] {
            let entry = joined_registry
                .entry(node_id)
                .unwrap_or_else(|| panic!("{node_id} missing from plugin"));
            let policy = entry
                .decl
                .inputs
                .iter()
                .find(|p| p.name == port_name)
                .map(|p| p.rule.policy)
                .or_else(|| {
                    entry
                        .decl
                        .config
                        .iter()
                        .flat_map(|c| c.fields.iter())
                        .find(|f| f.name == port_name)
                        .map(|f| f.rule.policy)
                })
                .unwrap_or("");
            for required in [
                "apriltag_36h11",
                "apriltag_16h5",
                "apriltag_25h9",
                "apriltag_36h10",
                "aruco_4x4_50",
                "aruco_5x5_50",
                "aruco_6x6_50",
            ] {
                assert!(
                    policy.contains(required),
                    "{node_id}.{port_name} policy missing `{required}`: `{policy}`"
                );
            }
        }

        let scene_36h11 = Arc::new(common::marker_scene(
            ArucoDictionaryKind::AprilTag36h11,
            &[1, 4, 9],
            640,
            400,
            0,
            10,
        ));
        let scene_16h5 = Arc::new(common::marker_scene(
            ArucoDictionaryKind::AprilTag16h5,
            &[2, 5, 8],
            640,
            400,
            0,
            11,
        ));
        let scene_aruco = Arc::new(common::marker_scene(
            ArucoDictionaryKind::Aruco4x4_50,
            &[3, 10, 17],
            640,
            400,
            0,
            12,
        ));

        // 9a. Live family switching on `eidos:detectors.apriltag_tracked` via `patch_const`.
        let mut b = common::TestGraph::new();
        b.host_input("frame", eidos_daedalus::types::FRAME_TYPE_KEY, false);
        b.add_node(APRILTAG_TRACKED_DETECTOR_GROUP_ID, "det");
        b.set_const("det", "dictionary", Lit::Str("apriltag_36h11".to_owned()));
        b.from_host("frame", "det", "frame");
        b.to_host("det", "detections", "detections");
        let mut live_det = compile_plugin_with_options(&plugin, b.build(), false, false);

        let step_det = |host: &mut LoadedHost, f: &Arc<FrameLease>| -> Detections {
            let s = styx_frame(f.share()).expect("styx");
            host.host()
                .feed_foreign("frame", s.into_handle())
                .expect("feed");
            host.step().expect("step");
            take_wire_required(host, "detections")
        };

        let d1 = step_det(&mut live_det, &scene_36h11);
        assert_eq!(d1.family, "apriltag_36h11");
        assert_eq!(d1.detections.items.len(), 3);
        assert_eq!(d1.decision_margins.len(), 3);
        assert!(d1.decision_margins.iter().all(|&m| m > 0.0));

        // Switch live using the short dropdown alias `"16h5"` via `config.dictionary`.
        live_det
            .patch_const(
                "det",
                "config",
                Lit::Struct(vec![LitField {
                    name: "dictionary".to_owned(),
                    value: Lit::Str("16h5".to_owned()),
                }]),
            )
            .expect("live patch_const config.dictionary=16h5");
        let d2 = step_det(&mut live_det, &scene_16h5);
        assert_eq!(d2.family, "apriltag_16h5");
        assert_eq!(d2.detections.items.len(), 3);

        // Switch live to ArUco 4x4_50 via `config.dictionary`.
        live_det
            .patch_const(
                "det",
                "config",
                Lit::Struct(vec![LitField {
                    name: "dictionary".to_owned(),
                    value: Lit::Str("aruco_4x4_50".to_owned()),
                }]),
            )
            .expect("live patch_const config.dictionary=aruco_4x4_50");
        let d3 = step_det(&mut live_det, &scene_aruco);
        assert_eq!(d3.family, "aruco_4x4_50");
        assert_eq!(d3.detections.items.len(), 3);
    }

    // 10. Unified `eidos:detectors.apriltag_pose` + `eidos:draw.tag_overlay`:
    //     verifies single-pass annotated preview overlay (quads, corner indices
    //     0..3, `#id` badges, 3D axes), structured 6-DOF `TagPoses` (including
    //     `pose_3d`, `reprojection_error`, `decision_margin`, `family`, `corners`),
    //     multi-tag `camera_pose` in the known tags' frame, live family switching, and
    //     `threads = 2` (`BandExecutor`) parity.
    {
        let scene_36h11 = Arc::new(common::marker_scene(
            ArucoDictionaryKind::AprilTag36h11,
            &[1, 4, 9],
            640,
            400,
            0,
            20,
        ));
        let scene_16h5 = Arc::new(common::marker_scene(
            ArucoDictionaryKind::AprilTag16h5,
            &[2, 5, 8],
            640,
            400,
            0,
            21,
        ));
        let raw_bytes = scene_36h11.as_ref().to_visible_vec().expect("raw bytes");

        let known_tags = KnownTagPoses {
            tags: vec![
                KnownTagValue {
                    id: 1,
                    side: 0.1651,
                    reference_from_tag: Pose3 {
                        translation: Vector3 {
                            x: 0.0,
                            y: 0.0,
                            z: 0.0,
                        },
                        ..Pose3::default()
                    },
                    ..KnownTagValue::default()
                },
                KnownTagValue {
                    id: 4,
                    side: 0.1651,
                    reference_from_tag: Pose3 {
                        translation: Vector3 {
                            x: 0.5,
                            y: 0.0,
                            z: 0.0,
                        },
                        ..Pose3::default()
                    },
                    ..KnownTagValue::default()
                },
                KnownTagValue {
                    id: 9,
                    side: 0.1651,
                    reference_from_tag: Pose3 {
                        translation: Vector3 {
                            x: 1.0,
                            y: 0.0,
                            z: 0.0,
                        },
                        ..Pose3::default()
                    },
                    ..KnownTagValue::default()
                },
            ],
        };

        let build_unified = |threads: i64| {
            let mut b = common::TestGraph::new();
            b.host_input("frame", eidos_daedalus::types::FRAME_TYPE_KEY, false);
            b.add_node(eidos_daedalus::ids::APRILTAG_POSE, "ap");
            b.set_const("ap", "family", Lit::Str("apriltag_36h11".to_owned()));
            b.set_const("ap", "tracked", Lit::Bool(true));
            b.set_const("ap", "threads", Lit::Int(threads));
            b.set_const("ap", "tag_size_m", Lit::Float(0.1651));
            b.set_const("ap", "draw_overlay", Lit::Bool(true));
            b.set_const(
                "ap",
                "camera",
                common::host_value_to_lit(calibration.to_host_value()),
            );
            b.set_const(
                "ap",
                "known_tags",
                common::host_value_to_lit(known_tags.to_host_value()),
            );
            b.from_host("frame", "ap", "frame");
            b.add_node(eidos_daedalus::ids::APRILTAG_JSON, "json_out");
            b.connect("ap", "detections", "json_out", "detections");
            b.connect("ap", "poses", "json_out", "poses");
            b.to_host("ap", "annotated_frame", "overlay");
            b.to_host("ap", "detections", "detections");
            b.to_host("ap", "poses", "poses");
            b.to_host("ap", "camera_pose", "camera_pose");
            b.to_host("json_out", "json", "json");
            b.build()
        };

        let mut host_1t = compile_plugin_with_options(&plugin, build_unified(1), false, false);
        let mut host_2t = compile_plugin_with_options(&plugin, build_unified(2), false, false);

        for _ in 0..3 {
            let s1 = styx_frame(scene_36h11.share()).expect("styx");
            host_1t
                .host()
                .feed_foreign("frame", s1.into_handle())
                .expect("feed 1t");
            host_1t.step().expect("step 1t");
            let overlay_1t = take_frame_bytes(&mut host_1t, "overlay");
            let det_1t: Detections = take_wire_required(&mut host_1t, "detections");
            let poses_1t: TagPoses = take_wire_required(&mut host_1t, "poses");
            let cam_1t: MultiTagPose = take_wire_required(&mut host_1t, "camera_pose");
            let json_val = host_1t
                .host()
                .take_value("json")
                .expect("take json")
                .expect("json present");
            let json_str: String = String::read_cell(
                json_val
                    .bytes()
                    .expect("json output must cross as scalar str wire bytes"),
            )
            .expect("decode scalar str JSON");
            let parsed_json: serde_json::Value =
                serde_json::from_str(&json_str).expect("valid apriltag_json");
            assert_eq!(parsed_json["frame_width"], 640);
            assert_eq!(parsed_json["frame_height"], 400);
            assert_eq!(parsed_json["family"], "apriltag_36h11");
            assert_eq!(parsed_json["detections"].as_array().unwrap().len(), 3);
            assert_eq!(parsed_json["poses"].as_array().unwrap().len(), 3);

            assert_eq!(overlay_1t.len(), raw_bytes.len());
            assert_ne!(
                overlay_1t, raw_bytes,
                "annotated_frame must contain drawn tag overlay pixels"
            );
            assert_eq!(det_1t.family, "apriltag_36h11");
            assert_eq!(det_1t.detections.items.len(), 3);
            assert_eq!(poses_1t.family, "apriltag_36h11");
            assert_eq!(poses_1t.poses.items.len(), 3);
            assert_eq!(poses_1t.corners.len(), 3);
            assert_eq!(poses_1t.reprojection_errors.len(), 3);
            assert_eq!(poses_1t.ambiguities.len(), 3);
            assert_eq!(poses_1t.decision_margins.len(), 3);
            assert!(poses_1t.decision_margins.iter().all(|&m| m > 0.0));
            assert!(cam_1t.pose.valid, "multi-tag camera_pose must solve");

            // Check structured HostValue representation for 3D localization & UI overlay consumers.
            // `{timestamp_ns, sequence, poses: [...]}`: the frame's stamp first.
            let hv = poses_1t.to_host_value();
            let daedalus::host::HostValue::Struct(top) = hv else {
                panic!("TagPoses::to_host_value must return HostValue::Struct");
            };
            let names: Vec<&str> = top.iter().map(|(name, _)| name.as_str()).collect();
            assert_eq!(names, ["timestamp_ns", "sequence", "poses"]);
            let daedalus::host::HostValue::List(items) = &top[2].1 else {
                panic!("TagPoses::to_host_value's poses must be HostValue::List");
            };
            assert_eq!(items.len(), 3);
            let daedalus::host::HostValue::Struct(fields) = &items[0] else {
                panic!("TagPoses item must be HostValue::Struct");
            };
            for field in [
                "id",
                "family",
                "corners",
                "pose_3d",
                "translation",
                "rotation",
                "reprojection_error",
                "ambiguity",
                "decision_margin",
            ] {
                assert!(
                    fields.iter().any(|(k, _)| k == field),
                    "TagPoses HostValue missing `{field}`"
                );
            }

            // Verify 2-thread BandExecutor matches 1-thread output.
            let s2 = styx_frame(scene_36h11.share()).expect("styx");
            host_2t
                .host()
                .feed_foreign("frame", s2.into_handle())
                .expect("feed 2t");
            host_2t.step().expect("step 2t");
            let overlay_2t = take_frame_bytes(&mut host_2t, "overlay");
            let poses_2t: TagPoses = take_wire_required(&mut host_2t, "poses");
            assert_eq!(poses_2t.poses.items.len(), poses_1t.poses.items.len());
            assert_eq!(overlay_2t, overlay_1t);
        }

        // Live switch `family` on `eidos:detectors.apriltag_pose` via `patch_const` on `config`.
        host_1t
            .patch_const(
                "ap",
                "config",
                Lit::Struct(vec![
                    LitField {
                        name: "family".to_owned(),
                        value: Lit::Str("16h5".to_owned()),
                    },
                    LitField {
                        name: "tracked".to_owned(),
                        value: Lit::Bool(true),
                    },
                    LitField {
                        name: "tag_size_m".to_owned(),
                        value: Lit::Float(0.1651),
                    },
                    LitField {
                        name: "draw_overlay".to_owned(),
                        value: Lit::Bool(true),
                    },
                ]),
            )
            .expect("live patch_const config.family=16h5 on apriltag_pose");
        let s16 = styx_frame(scene_16h5.share()).expect("styx");
        host_1t
            .host()
            .feed_foreign("frame", s16.into_handle())
            .expect("feed 16h5");
        host_1t.step().expect("step 16h5");
        let poses_16: TagPoses = take_wire_required(&mut host_1t, "poses");
        assert_eq!(poses_16.family, "apriltag_16h5");
        assert_eq!(poses_16.poses.items.len(), 3);

        // Standalone `eidos:draw.tag_overlay` node test through cdylib plugin.
        let mut ov_b = common::TestGraph::new();
        ov_b.host_input("frame", eidos_daedalus::types::FRAME_TYPE_KEY, false);
        ov_b.add_node(APRILTAG_TRACKED_DETECTOR_GROUP_ID, "det");
        ov_b.add_node(eidos_daedalus::ids::POSE, "pose");
        ov_b.set_const("pose", "tag_size_m", Lit::Float(0.1651));
        ov_b.set_const(
            "pose",
            "camera",
            common::host_value_to_lit(calibration.to_host_value()),
        );
        ov_b.add_node(eidos_daedalus::ids::TAG_OVERLAY, "ov");
        ov_b.set_const(
            "ov",
            "camera",
            common::host_value_to_lit(calibration.to_host_value()),
        );
        ov_b.from_host("frame", "det", "frame");
        ov_b.connect("det", "detections", "pose", "detections");
        ov_b.connect("det", "refined_corners", "pose", "refined_corners");
        ov_b.from_host("frame", "ov", "frame");
        ov_b.connect("det", "detections", "ov", "detections");
        ov_b.connect("det", "refined_corners", "ov", "refined_corners");
        ov_b.connect("pose", "poses", "ov", "poses");
        ov_b.to_host("ov", "frame", "overlay");
        let mut ov_host = compile_plugin_with_options(&plugin, ov_b.build(), false, false);
        let s_ov = styx_frame(scene_36h11.share()).expect("styx");
        ov_host
            .host()
            .feed_foreign("frame", s_ov.into_handle())
            .expect("feed ov");
        ov_host.step().expect("step ov");
        let ov_bytes = take_frame_bytes(&mut ov_host, "overlay");
        assert_eq!(ov_bytes.len(), raw_bytes.len());
        assert_ne!(ov_bytes, raw_bytes, "tag_overlay must draw onto frame");
    }
}

/// `{views: [...]}` as a host sends `drop_views` (HeliOS's `calibration.drop_views`):
/// a typed struct of one `list<int>`.
fn view_ids_value(ids: &[i64]) -> (WireType, WireValue) {
    let ty = WireType::Struct(vec![(
        "views".to_owned(),
        WireType::List(Box::new(WireType::Scalar(Scalar::Int))),
    )]);
    let value = WireValue::Struct(vec![WireValue::List(
        ids.iter().map(|&id| WireValue::I64(id)).collect(),
    )]);
    (ty, value)
}

/// Feeds `drop_views` the way daedalusd's codec for a keyed type does
/// (`WireCodec::structured`): the structure is the one the loaded plugin's
/// declaration gives `eidos:calibration_view_ids`, the value has to be of that
/// structure, and the port gets the structure's wire form, as shared bytes.
fn feed_view_ids_as_the_service(host: &mut LoadedHost, registry: &Registry, ids: &[i64]) {
    let key = <CalibrationViewIds as Typed>::KEY;
    let record = registry.types().get(&key).unwrap_or_else(|| {
        panic!(
            "the loaded plugin declares no structure for `{}`: a host has no codec to feed `drop_views` with",
            key.as_str()
        )
    });
    let structure = WireType::from_expr(&record.expr);
    let (sent, value) = view_ids_value(ids);
    assert_eq!(
        structure, sent,
        "the plugin's structure is the one a host sends"
    );
    let mut out = Writer::new();
    encode_bare(&structure, &value, &Schema::new(), &mut out).expect("encode {views}");
    host.host()
        .feed_shared(ports::DROP_VIEWS, Arc::from(out.buf))
        .expect("feed drop_views");
}

fn take_frame_json(host: &mut LoadedHost) -> serde_json::Value {
    let json: String = take_wire_required(host, ports::FRAME_JSON);
    serde_json::from_str(&json).unwrap_or_else(|error| panic!("frame_json {json}: {error}"))
}

/// Puts Styx's `styx_fixture.pass` (a node of the fixture plugin) between
/// the host's frame and `calibration.camera`'s `frame`, the shape of a board's
/// graph, where `styx.source` (a node of Styx's plugin) feeds the frame: the
/// node reads a frame another plugin gives it, not the host's.
fn frame_through_styx_plugin(graph: &mut GraphBody) {
    let calibration = graph
        .nodes
        .iter()
        .position(|node| node.id == eidos_daedalus::ids::CALIBRATION_CAMERA)
        .expect("the document has calibration.camera") as u32;
    let edge = graph
        .edges
        .iter()
        .position(|edge| edge.to.node == calibration && edge.to.port == "frame")
        .expect("the frame reaches calibration.camera");
    let pass = graph.nodes.len() as u32;
    graph.nodes.push(NodeDoc::new("styx_fixture.pass"));
    let mut onward = graph.edges[edge].clone();
    onward.from.node = pass;
    onward.from.port = "frame".to_owned();
    graph.edges[edge].to.node = pass;
    graph.edges.push(onward);
}

/// The calibration graph as a host plans it: [`calibration_document`] against
/// the loaded plugin, its frame a real `styx:frame` given by a node of another
/// plugin (Styx's fixture, standing in for a board's `styx.source`), and fed
/// by the host. The node reads the frame in place: the plan holds no pyramid
/// conversion, which between two plugins' nodes would copy the frame, and
/// `styx:frame` refuses a copy (the planner refused the board's graph so,
/// with `calibration.camera` reading a pyramid). Every port of a
/// plugin node that no node of the plugin feeds or reads is on its boundary,
/// so each type on them needs a crossing form: the frame (a foreign handle),
/// the target (a constant), the command counters (`u64`), `drop_views`
/// (`eidos:calibration_view_ids`), `view_id` (`u64`), and every output, read or
/// not. With preview off, as a board that does not stream it runs it, and on.
/// `drop_views` is fed as a host does through the service's codec for a keyed
/// type, from the structure the loaded plugin declares; a dropped view leaves
/// the count. A captured view is listed in `frame_json`'s `kept` with its
/// frame's capture time, and a `view_id` gives its corners as `view_json`.
#[test]
#[ignore = "builds the plugin library separately; run with -p eidos-daedalus --features dylib -- --ignored"]
fn the_calibration_document_plans_and_runs_on_the_loaded_plugin() {
    let path = build_plugin();
    let mut loader = Loader::new();
    let plugin = Arc::new(
        loader
            .open(&path)
            .unwrap_or_else(|error| panic!("load {}: {error}", path.display())),
    );
    let fixture_path = styx_fixture_library();
    let styx_plugin = Arc::new(
        loader
            .open(&fixture_path)
            .unwrap_or_else(|error| panic!("load {}: {error}", fixture_path.display())),
    );
    let mut registry = Registry::new();
    plugin
        .join(&mut registry)
        .expect("join plugin declarations into empty registry");
    // The document as it is, the frame fed by the host; and with the frame
    // from a node of Styx's plugin, as on a board. Either way the node reads
    // the frame in place: the plan holds no pyramid conversion to copy it.
    let compile = |graph: GraphBody, from_styx: bool| -> LoadedHost {
        let mut graph = graph;
        let plugins = if from_styx {
            frame_through_styx_plugin(&mut graph);
            vec![&plugin, &styx_plugin]
        } else {
            vec![&plugin]
        };
        let planned = plan_on_plugins(&plugins, graph, true).unwrap_or_else(|error| {
            panic!("the calibration document (frame from Styx's plugin: {from_styx}): {error}")
        });
        let explain = explain_plan(&planned);
        assert!(
            explain
                .added
                .iter()
                .all(|added| added.id != eidos_daedalus::ids::PYRAMID_BUILD),
            "calibration.camera reads the frame itself: {:?}",
            explain.added
        );
        LoadedHost::load(planned, LoadOptions::default()).expect("load plugin host")
    };
    let (width, height) = (640u32, 400u32);
    let format = MediaFormat::new(
        FourCc::R8,
        Resolution::new(width, height).expect("non-zero resolution"),
        ColorSpace::Unknown,
        ColorRange::Full,
    );
    let pixels = vec![128u8; (width * height) as usize];
    let grey = |time_ns: u64| frame_from_visible_bytes(format, time_ns, &pixels).expect("grey");
    let counters = |host: &mut LoadedHost, capture: u64| {
        for (command, value) in [
            (ports::SOLVE, 0u64),
            (ports::CAPTURE, capture),
            (ports::RESET, 0),
        ] {
            host.host()
                .feed_inline(command, &value.to_le_bytes())
                .unwrap_or_else(|error| panic!("feed `{command}`: {error}"));
        }
    };
    let chessboard = CalibrationTarget {
        kind: TargetKind::Chessboard,
        cols: 9,
        rows: 6,
        square_m: 0.025,
        ..CalibrationTarget::default()
    };
    for (preview, from_styx) in [(false, true), (true, true), (false, false), (true, false)] {
        let template = CalibrationTemplate {
            preview,
            ..CalibrationTemplate::new(chessboard.clone())
        };
        let document = calibration_document(&template).expect("calibration document");
        let mut host = compile(document.graph, from_styx);
        let styx = styx_frame(grey(33_000_000).share()).expect("styx frame");
        host.host()
            .feed_foreign(ports::FRAME, styx.into_handle())
            .expect("feed the frame");
        counters(&mut host, 0);
        feed_view_ids_as_the_service(&mut host, &registry, &[3, 7]);
        let report = host.step().expect("step the calibration graph");
        assert_eq!(
            report.faults, 0,
            "preview {preview}, from Styx {from_styx}: {report:?}"
        );
        let frame_json = take_frame_json(&mut host);
        assert_eq!(frame_json["width"], width, "{frame_json}");
        assert_eq!(frame_json["height"], height, "{frame_json}");
        assert_eq!(frame_json["capture_mode"], "manual", "{frame_json}");
        assert_eq!(frame_json["detected"], false, "{frame_json}");
        if preview {
            let drawn = take_frame_bytes(&mut host, ports::PREVIEW);
            assert_eq!(drawn, pixels, "nothing found: the preview is the frame");
        }
    }

    // Views kept by a capture, then one dropped by its id through the codec.
    let tags = CalibrationTarget {
        kind: TargetKind::Tags,
        tag_size_m: 0.1651,
        ..CalibrationTarget::default()
    };
    let template = CalibrationTemplate {
        preview: false,
        ..CalibrationTemplate::new(tags)
    };
    let document = calibration_document(&template).expect("calibration document");
    let mut host = compile(document.graph, true);
    let scene = common::marker_scene(
        ArucoDictionaryKind::AprilTag36h11,
        &[1, 2, 3],
        width,
        height,
        0,
        7,
    );
    let styx = styx_frame(scene.share()).expect("styx frame");
    host.host()
        .feed_foreign(ports::FRAME, styx.into_handle())
        .expect("feed the tags frame");
    counters(&mut host, 1);
    let report = host.step().expect("step the capture");
    assert_eq!(report.faults, 0, "{report:?}");
    let captured = take_frame_json(&mut host);
    assert_eq!(captured["accepted"], true, "{captured}");
    let kept = captured["views"].as_u64().expect("views");
    let first = captured["view_id"].as_i64().expect("a kept view's id");
    assert!(kept >= 1, "{captured}");
    assert_eq!(captured["timestamp_ns"], 7, "{captured}");
    let listed = captured["kept"].as_array().expect("kept list");
    assert_eq!(listed.len() as u64, kept, "{captured}");
    assert!(
        listed.iter().all(|view| view["timestamp_ns"] == 7),
        "each kept view carries its frame's capture time: {captured}"
    );

    // One kept view's corners, on request (a `consume` id), as `view_json`.
    let styx = styx_frame(grey(50_000_000).share()).expect("styx frame");
    host.host()
        .feed_foreign(ports::FRAME, styx.into_handle())
        .expect("feed the grey frame");
    host.host()
        .feed_inline(ports::VIEW_ID, &(first as u64).to_le_bytes())
        .expect("feed view_id");
    let report = host.step().expect("step the view request");
    assert_eq!(report.faults, 0, "{report:?}");
    let view_json: String = take_wire_required(&mut host, ports::VIEW_JSON);
    let corners: serde_json::Value = serde_json::from_str(&view_json).expect("view_json");
    assert_eq!(corners["view_id"].as_i64(), Some(first), "{corners}");
    assert_eq!(corners["timestamp_ns"], 7, "{corners}");
    assert!(
        corners["detected"].as_array().expect("detected").len() >= 4,
        "{corners}"
    );
    assert!(corners["error"].is_null(), "{corners}");
    let asked = take_frame_json(&mut host);
    assert_eq!(asked["views"].as_u64(), Some(kept), "{asked}");

    let styx = styx_frame(grey(66_000_000).share()).expect("styx frame");
    host.host()
        .feed_foreign(ports::FRAME, styx.into_handle())
        .expect("feed the grey frame");
    feed_view_ids_as_the_service(&mut host, &registry, &[first]);
    let report = host.step().expect("step the drop");
    assert_eq!(report.faults, 0, "{report:?}");
    let dropped = take_frame_json(&mut host);
    assert_eq!(
        dropped["views"].as_u64(),
        Some(kept - 1),
        "view {first} dropped: {dropped}"
    );
}

/// Detections and poses found on a frame carry the frame's own stamp (its
/// entry's capture time and sequence) across the loaded plugin's boundary, the
/// frame given by a node of another plugin (Styx's fixture, as `styx.source`
/// gives one on a board): a host pairs them with the frame, its preview among
/// them, by an exact match of `timestamp_ns`. The numbers are past 32 bits.
#[test]
#[ignore = "builds the plugin library separately; run with -p eidos-daedalus --features dylib -- --ignored"]
fn detections_carry_their_frames_stamp_through_the_loaded_plugin() {
    use eidos_daedalus::types::FrameStamp;

    const STAMP: FrameStamp = FrameStamp {
        timestamp_ns: 987_654_321_012_345,
        sequence: (1 << 33) + 4_242,
    };
    let path = build_plugin();
    let mut loader = Loader::new();
    let plugin = Arc::new(
        loader
            .open(&path)
            .unwrap_or_else(|error| panic!("load {}: {error}", path.display())),
    );
    let fixture_path = styx_fixture_library();
    let styx_plugin = Arc::new(
        loader
            .open(&fixture_path)
            .unwrap_or_else(|error| panic!("load {}: {error}", fixture_path.display())),
    );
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
    let mut b = common::TestGraph::new();
    b.host_input("frame", eidos_daedalus::types::FRAME_TYPE_KEY, false);
    b.add_node("styx_fixture.pass", "source");
    b.add_node(eidos_daedalus::ids::APRILTAG_POSE, "ap");
    b.set_const("ap", "family", Lit::Str("apriltag_36h11".to_owned()));
    b.set_const("ap", "tag_size_m", Lit::Float(0.1651));
    b.set_const(
        "ap",
        "camera",
        common::host_value_to_lit(calibration.to_host_value()),
    );
    b.add_node(eidos_daedalus::ids::APRILTAG_JSON, "json_out");
    b.from_host("frame", "source", "frame");
    b.connect("source", "frame", "ap", "frame");
    b.connect("ap", "detections", "json_out", "detections");
    b.connect("ap", "poses", "json_out", "poses");
    b.to_host("ap", "detections", "detections");
    b.to_host("ap", "refined_corners", "refined_corners");
    b.to_host("ap", "poses", "poses");
    b.to_host("ap", "solutions", "solutions");
    b.to_host("json_out", "json", "json");
    let planned = plan_on_plugins(&[&plugin, &styx_plugin], b.build(), true)
        .unwrap_or_else(|error| panic!("plan the AprilTag graph on both plugins: {error}"));
    let mut host = LoadedHost::load(planned, LoadOptions::default()).expect("load plugin host");

    let mut frame = common::marker_scene(
        ArucoDictionaryKind::AprilTag36h11,
        &[1, 4, 9],
        640,
        400,
        0,
        STAMP.timestamp_ns,
    );
    let mut entry = *frame.entry();
    entry.id = STAMP.sequence;
    frame.set_entry(entry).expect("set the frame's sequence");
    let styx = styx_frame(frame.share()).expect("styx frame");
    assert_eq!(
        FrameStamp::of(&styx),
        STAMP,
        "the frame carries the numbers"
    );
    host.host()
        .feed_foreign("frame", styx.into_handle())
        .expect("feed the frame");
    let report = host.step().expect("step");
    assert_eq!(report.faults, 0, "{report:?}");

    let detections: Detections = take_wire_required(&mut host, "detections");
    assert_eq!(detections.detections.items.len(), 3, "the tags are found");
    assert_eq!(detections.stamp, STAMP, "detections");
    let refined: RefinedCorners = take_wire_required(&mut host, "refined_corners");
    assert_eq!(refined.stamp, STAMP, "refined corners");
    let poses: TagPoses = take_wire_required(&mut host, "poses");
    assert_eq!(poses.poses.items.len(), 3, "the poses are solved");
    assert_eq!(poses.stamp, STAMP, "poses");
    let solutions: TagPoseSolutions = take_wire_required(&mut host, "solutions");
    assert_eq!(solutions.stamp, STAMP, "solutions");
    let json: String = take_wire_required(&mut host, "json");
    let json: serde_json::Value = serde_json::from_str(&json).expect("valid JSON");
    assert_eq!(json["timestamp_ns"], STAMP.timestamp_ns, "{json}");
    assert_eq!(json["sequence"], STAMP.sequence, "{json}");
}

/// Cross-plugin board planning test: `styx_fixture.pass` (standing in for
/// `styx.source` on a board) feeding `eidos:mapping.live_map` and
/// `eidos:dense.map` directly on two separate plugins (`eidos` + Styx fixture).
/// Neither node requires a planner-inserted `eidos:pyramid.build` conversion,
/// so `styx:frame`'s `CopyRule::Refused` never rejects the plan.
#[test]
#[ignore = "builds the plugin library separately; run with -p eidos-daedalus --features dylib -- --ignored"]
fn styx_fixture_live_map_and_dense_map_plan_and_run_without_pyramid_copy() {
    let path = build_plugin();
    let mut loader = Loader::new();
    let plugin = Arc::new(
        loader
            .open(&path)
            .unwrap_or_else(|error| panic!("load {}: {error}", path.display())),
    );
    let fixture_path = styx_fixture_library();
    let styx_plugin = Arc::new(
        loader
            .open(&fixture_path)
            .unwrap_or_else(|error| panic!("load {}: {error}", fixture_path.display())),
    );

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

    // 1. `styx_fixture.pass` -> `eidos:mapping.live_map` -> `eidos:dense.map`
    let mut b = common::TestGraph::new();
    b.host_input("frame", eidos_daedalus::types::FRAME_TYPE_KEY, false);
    b.add_node("styx_fixture.pass", "source");
    b.add_node(eidos_daedalus::ids::LIVE_MAP, "live_map");
    b.set_const(
        "live_map",
        "calibration",
        common::host_value_to_lit(calibration.to_host_value()),
    );
    b.set_const(
        "live_map",
        "dictionary",
        Lit::Str("apriltag_36h11".to_owned()),
    );
    b.set_const("live_map", "tag_size_m", Lit::Float(0.1651));
    b.add_node(eidos_daedalus::ids::DENSE_MAP, "dense_map");
    b.set_const(
        "dense_map",
        "calibration",
        common::host_value_to_lit(calibration.to_host_value()),
    );
    b.from_host("frame", "source", "frame");
    b.connect("source", "frame", "live_map", "frame");
    b.connect("source", "frame", "dense_map", "frame");
    b.connect("live_map", "pose", "dense_map", "pose");
    b.to_host("live_map", "pose", "pose");
    b.to_host("dense_map", "timing", "dense_timing");
    b.to_host("dense_map", "status", "dense_status");

    let planned = plan_on_plugins(&[&plugin, &styx_plugin], b.build(), true).unwrap_or_else(|e| {
        panic!(
            "styx_fixture -> mapping.live_map + dense.map must plan without CopyRule::Refused: {e}"
        )
    });
    let explain = explain_plan(&planned);
    assert!(
        explain
            .added
            .iter()
            .all(|added| added.id != eidos_daedalus::ids::PYRAMID_BUILD),
        "live_map and dense_map must read styx:frame directly (no pyramid.build conversion): {:?}",
        explain.added
    );

    let mut host = LoadedHost::load(planned, LoadOptions::default()).expect("load plugin host");
    let frame = common::marker_scene(
        ArucoDictionaryKind::AprilTag36h11,
        &[1, 4, 9],
        640,
        400,
        0,
        1_000_000,
    );
    let styx = styx_frame(frame.share()).expect("styx frame");
    host.host()
        .feed_foreign("frame", styx.into_handle())
        .expect("feed styx:frame");
    let report = host.step().expect("step cross-plugin live_map + dense_map");
    assert_eq!(report.faults, 0, "{report:?}");

    let pose: eidos_daedalus::mapping::MapPose = take_wire_required(&mut host, "pose");
    assert_eq!(pose.t_ns, 1_000_000);
    let timing: eidos_daedalus::dense::DenseTiming = take_wire_required(&mut host, "dense_timing");
    assert_eq!(timing.t_ns, 1_000_000);
    let status: eidos_daedalus::dense::DenseStatus = take_wire_required(&mut host, "dense_status");
    assert_eq!(status.t_ns, 1_000_000);
}

#[test]
#[ignore = "builds the plugin library separately; run with -p eidos-daedalus --features dylib -- --ignored"]
fn localization_imu_fuse_and_apriltag_json_cross_cdylib_boundary() {
    use eidos_daedalus::localization::{ImuSample, OrientationSample};

    fn feed_wire<T: WireForm>(host: &mut LoadedHost, port: &str, value: &T) {
        let mut buf = vec![0u8; value.cell_len()];
        let n = value.write_cell(&mut buf);
        assert_eq!(n, buf.len());
        host.host()
            .feed_shared(port, Arc::from(buf))
            .unwrap_or_else(|e| panic!("feed {port}: {e:?}"));
    }

    let path = build_plugin();
    let mut loader = Loader::new();
    let plugin = Arc::new(
        loader
            .open(&path)
            .unwrap_or_else(|error| panic!("load {}: {error}", path.display())),
    );

    let mut b = common::TestGraph::new();
    b.host_input("detections", Detections::KEY.as_str(), false);
    b.host_input("camera_pose", MultiTagPose::KEY.as_str(), false);
    b.host_input("imu", ImuSample::KEY.as_str(), false);
    b.host_input("orientation", OrientationSample::KEY.as_str(), false);

    b.add_node(eidos_daedalus::ids::LOCALIZATION_IMU_FUSE, "fuse");
    b.from_host("camera_pose", "fuse", "camera_pose");
    b.from_host("imu", "fuse", "imu");
    b.from_host("orientation", "fuse", "orientation");

    b.add_node(eidos_daedalus::ids::APRILTAG_JSON, "export");
    b.from_host("detections", "export", "detections");
    b.connect("fuse", "fused_pose", "export", "camera_pose");
    b.connect("fuse", "status", "export", "fusion_status");

    b.to_host("export", "json", "json");
    b.to_host("fuse", "status", "status");

    let planned = plan_on_plugins(&[&plugin], b.build(), false)
        .unwrap_or_else(|e| panic!("plan localization.imu_fuse -> apriltag_json: {e}"));
    let mut host = LoadedHost::load(planned, LoadOptions::default()).expect("load plugin host");

    let dets = Detections::default();
    let mut pose = MultiTagPose::default();
    pose.stamp.timestamp_ns = 1_000_000_000;
    pose.pose.status = eidos_calibration::CalibrationStatus::Calibrated;
    pose.pose.valid = true;
    pose.pose.inlier_tags = 2;
    pose.pose.reference_from_camera.translation.x = 2.0;

    let imu = ImuSample {
        timestamp_ns: 1_000_000_000,
        az: 9.81,
        valid: true,
        ..ImuSample::default()
    };
    let orient = OrientationSample {
        timestamp_ns: 1_000_000_000,
        qw: 1.0,
        valid: true,
        ..OrientationSample::default()
    };

    feed_wire(&mut host, "detections", &dets);
    feed_wire(&mut host, "camera_pose", &pose);
    feed_wire(&mut host, "imu", &imu);
    feed_wire(&mut host, "orientation", &orient);
    let report = host.step().expect("step 1");
    assert_eq!(report.faults, 0, "{report:?}");

    let status1: String = take_wire_required(&mut host, "status");
    assert_eq!(status1, "vision+imu");
    let json1_str: String = take_wire_required(&mut host, "json");
    let json1: serde_json::Value = serde_json::from_str(&json1_str).expect("valid json");
    assert_eq!(json1["robot_pose"]["valid"], true);
    assert_eq!(json1["robot_pose"]["source"], "vision+imu");
    assert_eq!(json1["robot_pose"]["imu_fused"], true);

    // Tick 2: visual dropout at +100 ms -> coasting across cdylib boundary.
    let mut inv_pose = MultiTagPose::default();
    inv_pose.stamp.timestamp_ns = 1_100_000_000;
    inv_pose.pose.valid = false;
    let orient2 = OrientationSample {
        timestamp_ns: 1_100_000_000,
        qw: 1.0,
        valid: true,
        ..OrientationSample::default()
    };
    let imu2 = ImuSample {
        timestamp_ns: 1_100_000_000,
        ..imu
    };
    feed_wire(&mut host, "detections", &dets);
    feed_wire(&mut host, "camera_pose", &inv_pose);
    feed_wire(&mut host, "imu", &imu2);
    feed_wire(&mut host, "orientation", &orient2);
    let report2 = host.step().expect("step 2");
    assert_eq!(report2.faults, 0, "{report2:?}");

    let status2: String = take_wire_required(&mut host, "status");
    assert_eq!(status2, "imu_coast");
    let json2_str: String = take_wire_required(&mut host, "json");
    let json2: serde_json::Value = serde_json::from_str(&json2_str).expect("valid json");
    assert_eq!(json2["robot_pose"]["valid"], true);
    assert_eq!(json2["robot_pose"]["source"], "imu_coast");
    assert_eq!(json2["robot_pose"]["imu_fused"], true);
}
