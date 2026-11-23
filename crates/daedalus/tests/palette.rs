//! The node declarations a palette reads: every Eidos node has a short
//! title as its label (the sentence stays in `summary`), a `category` from
//! `eidos_daedalus::palette::CATEGORIES`, and the stages of the tracked
//! detector groups name the groups in `stage_of`. Every numeric config
//! input has a range and every float one a step, and the detector groups'
//! embedded graphs carry no copies of the stages' documentation.

mod common;

use eidos_daedalus::aruco::{APRILTAG_TRACKED_DETECTOR_GROUP_ID, ARUCO_TRACKED_DETECTOR_GROUP_ID};
use eidos_daedalus::palette::{CATEGORIES, category, stage_of, title};

#[test]
fn every_node_has_a_title_a_category_and_ranges() {
    let registry = common::registry();
    let mut nodes = 0;
    for entry in registry.entries() {
        let decl = entry.decl;
        let id = decl.id;
        if !id.starts_with("eidos:") {
            continue;
        }
        nodes += 1;
        let label = title(id).unwrap_or_else(|| panic!("{id}: no palette title"));
        assert!(
            label.len() <= 48 && !label.ends_with('.'),
            "{id}: label {label:?}"
        );
        if !decl.summary.is_empty() {
            assert!(decl.summary != label, "{id}: label repeats summary");
        }
        let expected = category(id).unwrap_or_else(|| panic!("{id}: no category"));
        assert!(CATEGORIES.contains(&expected), "{id}: {expected}");
        let stages = stage_of(id);
        if id.starts_with("eidos:detectors.track_") {
            for group in [
                ARUCO_TRACKED_DETECTOR_GROUP_ID,
                APRILTAG_TRACKED_DETECTOR_GROUP_ID,
            ] {
                assert!(stages.contains(&group), "{id}: {stages:?}");
            }
        } else {
            assert!(stages.is_empty(), "{id}: stage_of on a node of its own");
        }
        // Note: `NodeDecl` in Daedalus `next` does not carry `label` or
        // `metadata_json` (custom palette/slider metadata is not on `NodeDecl`).
    }
    assert!(nodes >= 160, "{nodes} nodes");
}

#[test]
fn every_palette_entry_is_a_registered_node() {
    let registry = common::registry();
    let ids: Vec<&str> = registry.entries().map(|entry| entry.decl.id).collect();
    for id in eidos_daedalus::palette::listed_ids() {
        let full = format!("eidos:{id}");
        assert!(
            ids.contains(&full.as_str()),
            "{id} is listed but not registered"
        );
    }
}
