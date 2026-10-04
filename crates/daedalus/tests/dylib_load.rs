//! Builds `eidos-daedalus-plugin` as a `cdylib`, loads it with Daedalus's
//! plugin loader, and checks it installs the same nodes as the static
//! plugin and runs the detector template the same way.
#![cfg(feature = "dylib")]
#![allow(unsafe_code)]

mod common;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;

use daedalus::PluginLibrary;
use daedalus::runtime::plugins::PluginRegistry;
use eidos_aruco::ArucoDictionaryKind;
use eidos_daedalus::templates::{DetectorTemplate, detector_graph};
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
/// Types crossing the boundary (`FrameLease`, the Eidos hand-off types)
/// must be the same Rust types on both sides, and a crate's types change
/// with the features of everything it depends on, Daedalus included. This
/// test host enables Daedalus's `engine`, so the library is built with it
/// too.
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

#[test]
fn cdylib_plugin_installs_and_runs_like_the_static_plugin() {
    let path = build_plugin();
    // SAFETY: the library is this workspace's own plugin, built just now
    // by the same cargo and toolchain; loading runs no foreign code beyond
    // Daedalus's export entry points.
    let library = unsafe { PluginLibrary::load(&path) }
        .unwrap_or_else(|error| panic!("load {}: {error}", path.display()));
    assert_eq!(library.schema().plugin.name, eidos_daedalus::PLUGIN_ID);

    let static_registry = common::registry();
    let mut dynamic_registry = PluginRegistry::new();
    dynamic_registry
        .install(&StyxFramesPlugin::new())
        .expect("install frames");
    library
        .install_into(&mut dynamic_registry)
        .unwrap_or_else(|error| panic!("install {}: {error}", path.display()));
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
    assert!(schema_nodes.contains("eidos:aruco.decode"));

    let frame = Arc::new(common::with_half_level(common::marker_scene(
        ArucoDictionaryKind::Aruco4x4_50,
        &[3, 10, 17],
        640,
        400,
        0,
        1,
    )));
    let template = DetectorTemplate::default();
    let mut from_static = common::compile(
        &static_registry,
        detector_graph(&static_registry, &template).expect("graph"),
    );
    let mut from_library = common::compile(
        &dynamic_registry,
        detector_graph(&dynamic_registry, &template).expect("graph"),
    );
    let expected = common::run_graph(&mut from_static, &frame);
    assert!(!expected.detections.items.is_empty());
    assert_eq!(common::run_graph(&mut from_library, &frame), expected);
}
