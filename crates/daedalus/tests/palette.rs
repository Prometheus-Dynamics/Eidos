//! The node declarations a palette reads: every Eidos node has a short
//! title as its label (the sentence stays in `summary`), a `category` from
//! `eidos_daedalus::palette::CATEGORIES`, and the stages of the tracked
//! detector groups name the groups in `stage_of`. Every numeric config
//! input has a range and every float one a step, and the detector groups'
//! embedded graphs carry no copies of the stages' documentation.

mod common;

use eidos_daedalus::aruco::{APRILTAG_TRACKED_DETECTOR_GROUP_ID, ARUCO_TRACKED_DETECTOR_GROUP_ID};
use eidos_daedalus::palette::{CATEGORIES, category, title};

#[test]
fn every_node_has_a_title_a_category_and_ranges() {
    let registry = common::registry();
    let mut nodes = 0;
    for decl in registry.transport_capabilities.nodes().values() {
        let id = decl.id.to_string();
        if !id.starts_with("eidos:") {
            continue;
        }
        nodes += 1;
        let label = decl
            .label
            .as_deref()
            .unwrap_or_else(|| panic!("{id}: no label"));
        assert_eq!(Some(label), title(&id), "{id}");
        assert!(
            label.len() <= 48 && !label.ends_with('.'),
            "{id}: label {label:?}"
        );
        if let Some(summary) = decl.metadata_json.get("summary") {
            assert!(
                !summary.contains(&format!("\"{label}\"")),
                "{id}: label repeats summary"
            );
        }
        let category_json = decl
            .metadata_json
            .get("category")
            .unwrap_or_else(|| panic!("{id}: no category"));
        let expected = category(&id).expect("listed");
        assert!(CATEGORIES.contains(&expected), "{id}: {expected}");
        assert!(
            category_json.contains(&format!("\"{expected}\"")),
            "{id}: {category_json}"
        );
        let stage_of = decl.metadata_json.get("stage_of");
        if id.starts_with("eidos:detectors.track_") {
            let stage_of = stage_of.unwrap_or_else(|| panic!("{id}: no stage_of"));
            for group in [
                ARUCO_TRACKED_DETECTOR_GROUP_ID,
                APRILTAG_TRACKED_DETECTOR_GROUP_ID,
            ] {
                assert!(stage_of.contains(group), "{id}: {stage_of}");
            }
        } else {
            assert!(stage_of.is_none(), "{id}: stage_of on a node of its own");
        }
        for port in &decl.inputs {
            let Some(constant) = &port.const_value_json else {
                continue;
            };
            let float = constant.contains("\"Float\"");
            if !(float || constant.contains("\"Int\"")) {
                continue;
            }
            for key in ["min", "max"] {
                assert!(
                    decl.metadata_json
                        .contains_key(&format!("inputs.{}.{key}", port.name)),
                    "{id}: {} has no {key}",
                    port.name
                );
            }
            if float {
                assert!(
                    decl.metadata_json
                        .contains_key(&format!("inputs.{}.step", port.name)),
                    "{id}: {} has no step",
                    port.name
                );
            }
        }
        if let Some(graph) = decl.metadata_json.get("daedalus.embedded_graph") {
            assert!(!graph.contains(".description"), "{id}: embedded stage docs");
        }
    }
    assert!(nodes >= 160, "{nodes} nodes");
}

#[test]
fn every_palette_entry_is_a_registered_node() {
    let registry = common::registry();
    let ids: Vec<String> = registry
        .transport_capabilities
        .nodes()
        .values()
        .map(|decl| decl.id.to_string())
        .collect();
    for id in eidos_daedalus::palette::listed_ids() {
        assert!(
            ids.contains(&format!("eidos:{id}")),
            "{id} is listed but not registered"
        );
    }
}
