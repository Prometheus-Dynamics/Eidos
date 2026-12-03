//! End-to-end `daedalus-loader` plugin tests (`A7`, MV-D10):
//! builds `eidos-daedalus-plugin` as a `cdylib`, loads it via
//! [`daedalus_loader::Loader::open`], wraps its [`PluginBackend`] with
//! [`styx_daedalus::with_plugin_frames`], plans and executes tag-detection and
//! tag-pose graphs strictly through the loaded plugin (with nothing statically
//! linked into the plugin registry), and verifies bit-identical outputs against
//! in-process [`CpuBackend`] execution.
#![cfg(feature = "dylib")]

mod common;

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;

use daedalus::layers::graph::{
    EdgeDoc, EdgePolicyDoc, GraphBody, Lit, LitField, NodeDoc, NodeKindDoc, PortRefDoc,
};
use daedalus::prelude::{Config, LoadOptions, LoadedHost, Registry, plan};
use daedalus_loader::{Loader, Plugin, PluginBackend};
use daedalus_types::WireForm;
use eidos_aruco::ArucoDictionaryKind;
use eidos_core::FrameLease;
use eidos_daedalus::aruco::{Lens, PoseConfig};
use eidos_daedalus::frames::styx_frame;
use eidos_daedalus::templates::{CameraInput, DetectorTemplate, detector_graph, ports};
use eidos_daedalus::types::{
    CameraCalibration, Detections, RefinedCorners, RejectedMarkers, TagPoseSolutions, TagPoses,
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
/// `plugin`'s nodes and `with_plugin_frames(PluginBackend)`.
///
/// Until `daedalus-loader`'s `decl.rs` carries `NodeDecl::conversion` across
/// `PluginEntry` for `MadeNode`s, any edge from `host.frame` (`styx:frame`) to
/// a `FramePyramid` input is routed through one explicit `eidos:pyramid.build`
/// node in the graph, while plain `styx:frame` readers stay wired directly.
fn compile_plugin(plugin: &Arc<Plugin>, mut graph: GraphBody) -> LoadedHost {
    let mut registry = Registry::new();
    plugin
        .join(&mut registry)
        .expect("join plugin declarations into empty registry");

    let pyramid_edges: Vec<usize> = graph
        .edges
        .iter()
        .enumerate()
        .filter_map(|(idx, edge)| {
            let from_node = graph.nodes.get(edge.from.node as usize)?;
            let to_node = graph.nodes.get(edge.to.node as usize)?;
            if from_node.kind != NodeKindDoc::HostBridge || edge.from.port != ports::FRAME {
                return None;
            }
            let entry = registry.entry(&to_node.id)?;
            let port = entry.decl.inputs.iter().find(|p| p.name == edge.to.port)?;
            matches!(
                entry.port_type(port),
                daedalus_registry::TypeRef::Key(k)
                    if k.as_str() == eidos_daedalus::pyramid::FRAME_PYRAMID_TYPE_KEY
            )
            .then_some(idx)
        })
        .collect();
    if !pyramid_edges.is_empty() {
        let pyr_idx = graph.nodes.len() as u32;
        graph
            .nodes
            .push(NodeDoc::new(eidos_daedalus::ids::PYRAMID_BUILD));
        for idx in pyramid_edges {
            graph.edges[idx].from = PortRefDoc {
                node: pyr_idx,
                port: "pyramid".to_owned(),
            };
        }
        graph.edges.push(EdgeDoc {
            from: PortRefDoc {
                node: 0,
                port: ports::FRAME.to_owned(),
            },
            to: PortRefDoc {
                node: pyr_idx,
                port: "frame".to_owned(),
            },
            policy: EdgePolicyDoc::default(),
        });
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
    let backend = with_plugin_frames(PluginBackend::new(Arc::clone(plugin), 0));
    let planned =
        plan(&graph, &registry, &[&backend], &Config::default()).expect("plan graph on plugin");
    LoadedHost::load(planned, LoadOptions::default()).expect("load plugin host")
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
    assert_eq!(
        plugin.nodes().len(),
        eidos_daedalus::STATIC_NODES.len(),
        "plugin should export all hand-written Eidos nodes"
    );

    // 1. Tag detector graph (pyramid.build -> mask_prep_runs -> quads_from_runs
    //    -> decode -> validate -> refine): multi-tick stateful plugin execution
    //    vs in-process, bit-for-bit identical.
    let static_registry = common::registry();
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
}
