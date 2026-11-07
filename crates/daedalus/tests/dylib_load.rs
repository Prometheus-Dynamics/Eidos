//! Builds `eidos-daedalus-plugin` as a `cdylib`, loads it with Daedalus's
//! plugin loader, and checks it installs the same nodes as the static
//! plugin and runs the detector template the same way.
#![cfg(feature = "dylib")]
#![allow(unsafe_code)]

mod common;

use eidos_daedalus::ids;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;

use daedalus::data::model::Value;
use daedalus::dylib::InstallPath;
use daedalus::runtime::PayloadInspection;
use daedalus::runtime::plugins::PluginRegistry;
use daedalus::{PluginLibrary, PluginLibraryError};
use eidos_aruco::ArucoDictionaryKind;
use eidos_daedalus::templates::{DetectorTemplate, detector_graph, ports};
use styx_core::daedalus::StyxFramesPlugin;

const PACKAGE: &str = "eidos-daedalus-plugin";
const LIB_NAME: &str = "eidos_daedalus_plugin";

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

/// Builds the plugin with the cargo (so the rustc) running this test, in
/// the same profile, and returns the library's path.
///
/// The frame type crosses the boundary, so `FrameLease` must be the same
/// Rust type on both sides, and a crate's types change with the features of
/// everything it depends on, Daedalus included (`install_into` checks it).
/// This test host enables Daedalus's `engine`, so the library is built with
/// it too.
fn build_plugin() -> PathBuf {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let mut command = Command::new(cargo);
    command
        .args(["build", "-p", PACKAGE, "--lib", "--message-format=json"])
        .args(["--features", "daedalus/engine"])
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

fn eidos_nodes(registry: &PluginRegistry) -> BTreeSet<String> {
    registry
        .combined_transport_capabilities()
        .expect("capabilities")
        .nodes()
        .values()
        .map(|decl| decl.id.0.clone())
        .filter(|id| id.starts_with("eidos:"))
        .collect()
}

/// Ignored by default: the library is built in a cargo invocation of its
/// own, so it shares this host's `FrameLease` only when this test binary is
/// built for this package alone. In a workspace-wide build, other members'
/// features unify into `styx-core-rs`'s dependencies and `install_into`
/// rightly refuses the library (`BoundaryTypeConflict` on `styx:framelease`). Run it with
/// `cargo test -p eidos-daedalus --features dylib --test dylib_load -- --ignored`.
#[test]
#[ignore = "builds the plugin library separately; run with -p eidos-daedalus --features dylib -- --ignored"]
fn cdylib_plugin_installs_and_runs_like_the_static_plugin() {
    let path = build_plugin();
    // SAFETY: the library is this workspace's own plugin, built just now
    // by the same cargo and toolchain; loading runs no foreign code beyond
    // Daedalus's export entry points.
    let library = unsafe { PluginLibrary::load(&path) }
        .unwrap_or_else(|error| panic!("load {}: {error}", path.display()));
    assert_eq!(library.schema().plugin.name, eidos_daedalus::PLUGIN_ID);
    // Loading checked `PLUGIN_ABI_VERSION` (9); the library was built with
    // this host's Daedalus, rustc and fingerprint, so it takes the Rust ABI
    // path, the one `FrameLease` and the hand-off types can cross.
    assert_eq!(
        library.info().daedalus_version.as_str(),
        Some(daedalus::version())
    );
    assert_eq!(library.install_mode(), Some(InstallPath::RustAbi));
    assert_eq!(library.schema().dependencies, ["styx.frames"]);
    // Without the frame plugin installed first, the library refuses to
    // install.
    assert!(matches!(
        library.install_into(&mut PluginRegistry::new()),
        Err(PluginLibraryError::MissingDependencies { .. })
    ));

    let static_registry = common::registry();
    // `#[plugin(.., crate_build)]`: the library exports this crate's build,
    // and it matches the host's (one cargo build, the same features).
    assert!(
        library
            .crate_builds()
            .iter()
            .any(|build| build.name == "eidos_daedalus")
    );
    let diffs: Vec<String> = library
        .crate_build_diff(&static_registry)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert!(diffs.is_empty(), "crate builds differ: {diffs:?}");
    let mut dynamic_registry = PluginRegistry::new();
    dynamic_registry
        .install(&StyxFramesPlugin::new())
        .expect("install frames");
    let install_path = library
        .install_into(&mut dynamic_registry)
        .unwrap_or_else(|error| panic!("install {}: {error}", path.display()));
    assert_eq!(install_path, InstallPath::RustAbi);
    let schema_nodes: BTreeSet<String> = library
        .schema()
        .nodes
        .iter()
        .map(|node| node.id.clone())
        .collect();
    assert_eq!(
        eidos_nodes(&dynamic_registry),
        eidos_nodes(&static_registry)
    );
    assert!(schema_nodes.is_subset(&eidos_nodes(&static_registry)));
    assert!(schema_nodes.contains(ids::DECODE));
    // The palette titles and categories come through the library too.
    for (id, label, category) in [
        ("eidos:filter.gaussian_blur", "Gaussian blur", "filter"),
        (ids::TRACK_COARSE, "Coarse pass", "fiducials"),
    ] {
        let decl = dynamic_registry
            .transport_capabilities
            .nodes()
            .values()
            .find(|decl| decl.id.to_string() == id)
            .unwrap_or_else(|| panic!("{id} not installed"));
        assert_eq!(decl.label.as_deref(), Some(label), "{id}");
        let category_json = decl.metadata_json.get("category").expect("category");
        assert!(category_json.contains(category), "{id}: {category_json}");
    }

    let frame = Arc::new(common::with_half_level(common::marker_scene(
        ArucoDictionaryKind::Aruco4x4_50,
        &[3, 10, 17],
        640,
        400,
        0,
        1,
    )));
    // Outputs are compared as inspected values: the library's hand-off
    // types are its own Rust types, which a host reads through the
    // serializers the library registers (only the frame type is shared).
    let template = DetectorTemplate::default();
    let mut outputs = Vec::new();
    for registry in [&static_registry, &dynamic_registry] {
        let mut host = common::compile(
            registry,
            detector_graph(registry, &template).expect("graph"),
        );
        host.push_payload(
            ports::FRAME,
            styx_core::daedalus::shared_frame_payload(Arc::clone(&frame)),
        );
        let telemetry = host.tick().expect("tick");
        host.recycle_telemetry(telemetry);
        let inspected: Vec<_> = host
            .inspect_outputs()
            .into_iter()
            .map(|(port, inspection)| match inspection {
                PayloadInspection::Value { value, .. } => (port.as_str().to_owned(), value),
                PayloadInspection::Opaque(summary) => panic!("{port:?}: {summary:?}"),
            })
            .collect();
        outputs.push(inspected);
    }
    let detections = outputs[0]
        .iter()
        .find(|(port, _)| port == ports::DETECTIONS)
        .and_then(|(_, value)| value.field("detections"));
    assert!(matches!(detections, Some(Value::List(items)) if items.len() == 3));
    assert_eq!(outputs[1], outputs[0]);
}
