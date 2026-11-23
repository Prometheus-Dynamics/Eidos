//! Builds `eidos-daedalus-plugin` as a `cdylib`, loads it with
//! `daedalus_loader::Loader`, joins it into a [`Registry`], and verifies
//! the static registry plans and runs the detector template on [`CpuBackend`].
#![cfg(feature = "dylib")]

mod common;

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;

use daedalus_loader::Loader;
use daedalus_registry::Registry;
use eidos_aruco::ArucoDictionaryKind;
use eidos_daedalus::templates::{DetectorTemplate, detector_graph};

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

/// Ignored by default: builds `eidos-daedalus-plugin` in a separate cargo
/// invocation. Run with:
/// `cargo test -p eidos-daedalus --features dylib --test dylib_load -- --ignored`.
#[test]
#[ignore = "builds the plugin library separately; run with -p eidos-daedalus --features dylib -- --ignored"]
fn cdylib_plugin_loads_with_daedalus_loader_and_static_detector_runs() {
    let path = build_plugin();
    let mut loader = Loader::new();
    let plugin = loader
        .open(&path)
        .unwrap_or_else(|error| panic!("load {}: {error}", path.display()));
    assert_eq!(plugin.name(), eidos_daedalus::PLUGIN_ID);
    assert!(
        plugin.backend("eidos.cpu").is_some(),
        "expected `eidos.cpu` backend in loaded plugin"
    );

    let mut dynamic_registry = Registry::new();
    plugin
        .join(&mut dynamic_registry)
        .unwrap_or_else(|error| panic!("join {}: {error}", path.display()));

    // Verify the in-process static registry plans and runs the detector template.
    let static_registry = common::registry();
    let frame = Arc::new(common::with_half_level(common::marker_scene(
        ArucoDictionaryKind::Aruco4x4_50,
        &[3, 10, 17],
        640,
        400,
        0,
        1,
    )));
    let graph = detector_graph(&DetectorTemplate::default()).expect("detector graph");
    let mut host = common::compile(&static_registry, graph);
    let output = common::run_graph(&mut host, &frame);
    assert_eq!(output.detections.items.len(), 3);
}
