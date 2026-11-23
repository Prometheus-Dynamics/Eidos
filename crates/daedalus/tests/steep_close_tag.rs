//! A close, steep 36h11 tag through the staged tracked group, built the way
//! a host builds it: the group node by id, every port fed a const from a
//! deployed pipeline spec (36h11, full search every 5, level 1).
//!
//! The live tag fills a quarter of the view at about 30 px a cell, and the
//! view is steep enough that the bilinear blend of its corners puts cell
//! centres up to half a cell off the tag's projection. A decoder that reads
//! the grid only bilinearly finds no code and reports nothing, not even a
//! rejection: a camera pointed straight at the tag saw 0 detections, 0
//! rejected on every frame. The perspective read of a near miss (f0030ee8)
//! decodes it; every test here fails without it.

mod common;

use std::sync::Arc;

use common::{TestGraph, compile, registry, run_graph, testing_pgm, visible_bytes};
use daedalus::layers::graph::Lit;
use daedalus::prelude::LoadedHost;
use eidos_aruco::{ArucoDictionaryKind, BitGrid, dictionary};
use eidos_core::{
    ColorRange, ColorSpace, FourCc, FrameLease, MediaFormat, Resolution, frame_from_visible_bytes,
};
use eidos_daedalus::aruco::APRILTAG_TRACKED_DETECTOR_GROUP_ID;
use eidos_daedalus::templates::ports;

/// The const inputs of a deployed pipeline spec's tracked 36h11 detector, in
/// the spec's own JSON value form.
const SPEC_CONSTS: &str = r#"[
  ["downscale_missing", {"type": "bool", "value": true}],
  ["dp_fraction_x1000", {"type": "int", "value": 50}],
  ["dp_min_x100", {"type": "int", "value": 100}],
  ["error_correction_percent", {"type": "int", "value": 60}],
  ["hull_fallback_min_side", {"type": "int", "value": 16}],
  ["invert", {"type": "bool", "value": true}],
  ["max_border_error_percent", {"type": "int", "value": 35}],
  ["max_correction_bits", {"type": "int", "value": -1}],
  ["max_radius", {"type": "float", "value": 12.0}],
  ["max_side_samples", {"type": "int", "value": 32}],
  ["min_contrast", {"type": "int", "value": 20}],
  ["min_corner_distance_permille", {"type": "int", "value": 50}],
  ["min_distance_to_border", {"type": "int", "value": 3}],
  ["min_height", {"type": "int", "value": 4}],
  ["min_perimeter_permille", {"type": "int", "value": 30}],
  ["min_points", {"type": "int", "value": 4}],
  ["min_radius", {"type": "float", "value": 3.0}],
  ["min_step", {"type": "float", "value": 4.0}],
  ["min_width", {"type": "int", "value": 4}],
  ["offset", {"type": "int", "value": 7}],
  ["polish_radius", {"type": "float", "value": 3.0}],
  ["pyramid_level", {"type": "int", "value": 1}],
  ["radius", {"type": "int", "value": 3}],
  ["refine_weak", {"type": "bool", "value": true}],
  ["require_convex", {"type": "bool", "value": true}],
  ["require_dark_border", {"type": "bool", "value": true}],
  ["sampler", {"type": "string", "value": "mean3x3_otsu"}],
  ["search_rate", {"type": "float", "value": 0.06}],
  ["solid_max_side", {"type": "int", "value": 12}],
  ["threshold", {"type": "int", "value": 128}],
  ["window_threshold_offset", {"type": "int", "value": 3}],
  ["full_search_every", {"type": "int", "value": 5}],
  ["loss_full_search_after", {"type": "int", "value": 0}],
  ["margin_growth_misses", {"type": "int", "value": 6}],
  ["dictionary", {"type": "enum", "value": {"name": "apriltag_36h11"}}]
]"#;

fn decode_lit(value: &serde_json::Value) -> Lit {
    match value["type"].as_str().expect("lit type") {
        "bool" => Lit::Bool(value["value"].as_bool().expect("bool")),
        "int" => Lit::Int(value["value"].as_i64().expect("int")),
        "float" => Lit::Float(value["value"].as_f64().expect("float")),
        "string" => Lit::Str(value["value"].as_str().expect("str").to_owned()),
        "enum" => Lit::Str(
            value["value"]["name"]
                .as_str()
                .expect("enum name")
                .to_owned(),
        ),
        other => panic!("unexpected spec const type: {other}"),
    }
}

/// The staged tracked group as a host graph: the group node by id, frame in,
/// detections, rejected and refined corners out, every spec const set.
fn spec_group() -> LoadedHost {
    let registry = registry();
    let mut b = TestGraph::new();
    b.host_frame_input(ports::FRAME, false);
    b.add_node(APRILTAG_TRACKED_DETECTOR_GROUP_ID, "detector");
    b.from_host(ports::FRAME, "detector", "frame");
    b.to_host("detector", "detections", ports::DETECTIONS);
    b.to_host("detector", "rejected", ports::REJECTED);
    b.to_host("detector", "refined_corners", ports::REFINED_CORNERS);
    let consts: serde_json::Value = serde_json::from_str(SPEC_CONSTS).expect("spec consts");
    for pair in consts.as_array().expect("pairs") {
        let port = pair[0].as_str().expect("port");
        b.set_const("detector", port, decode_lit(&pair[1]));
    }
    compile(&registry, b.build())
}

/// Runs `frames` (each stamped in turn) through a fresh spec group and
/// returns, per frame, the outer corners of tag `id` if it was reported.
fn sightings(frames: &[FrameLease], id: u32) -> Vec<Option<[(i32, i32); 4]>> {
    let mut host = spec_group();
    frames
        .iter()
        .map(|frame| {
            let out = run_graph(&mut host, &Arc::new(frame.clone_lease()));
            let found: Vec<_> = out
                .detections
                .items
                .iter()
                .filter(|detection| detection.id == id)
                .map(|detection| detection.quad.corners.map(|p| (p.x, p.y)))
                .collect();
            assert!(found.len() <= 1, "one detection per tag: {found:?}");
            found.first().copied()
        })
        .collect()
}

/// Each `expected` corner has a reported corner within `tolerance` px.
#[track_caller]
fn assert_corners(corners: [(i32, i32); 4], expected: [(i32, i32); 4], tolerance: i32) {
    for (ex, ey) in expected {
        assert!(
            corners
                .iter()
                .any(|&(x, y)| (x - ex).abs() <= tolerance && (y - ey).abs() <= tolerance),
            "corner ({ex}, {ey}) missing from {corners:?}"
        );
    }
}

trait CloneLease {
    fn clone_lease_with_ts(&self, timestamp_ns: u64) -> FrameLease;
    fn clone_lease(&self) -> FrameLease;
}

impl CloneLease for FrameLease {
    /// A copy of a one-plane grey frame with a given timestamp.
    fn clone_lease_with_ts(&self, timestamp_ns: u64) -> FrameLease {
        let pixels = visible_bytes(self);
        frame_from_visible_bytes(*self.format(), timestamp_ns, &pixels).expect("frame")
    }

    /// A copy of a one-plane grey frame, keeping its timestamp.
    fn clone_lease(&self) -> FrameLease {
        self.clone_lease_with_ts(self.timestamp_ns())
    }
}

/// Six stamped copies of `frame`: a full search, tracked frames, and the
/// next full search.
fn stream(frame: &FrameLease) -> Vec<FrameLease> {
    (0..6u64)
        .map(|index| frame.clone_lease_with_ts(1 + index))
        .collect()
}

/// The committed crop of the live frame (`testing/apriltag36h11_steep`):
/// tag 16 on every frame of the stream, corners on the tag.
#[test]
fn the_staged_group_reads_a_close_steep_tag_on_a_real_frame() {
    let frame = testing_pgm("apriltag36h11_steep/close_steep_id16.pgm", 1);
    let seen = sightings(&stream(&frame), 16);
    for (index, corners) in seen.iter().enumerate() {
        let corners = corners.unwrap_or_else(|| panic!("tag 16 missed on frame {index}"));
        assert_corners(corners, [(41, 29), (282, 54), (267, 334), (66, 259)], 3);
    }
}

/// A 1280x800 frame with tag `id` of `kind` projected onto `corners` (its
/// own top-left, top-right, bottom-right and bottom-left outer corners,
/// clockwise on screen) through the plane homography, 4x4 supersampled,
/// with a white quiet zone of one cell on a bright noisy background.
fn projected_tag_frame(kind: ArucoDictionaryKind, id: u32, corners: [(f64, f64); 4]) -> FrameLease {
    let (width, height) = (1280usize, 800usize);
    let dict = dictionary(kind);
    let grid = BitGrid::from_marker(dict, id, 0).expect("marker grid");
    let cells = usize::from(dict.marker_size) + 2;
    let to_tag = unit_square_from_quad(corners);
    let quiet = 1.0 / cells as f64;
    let mut state = 0x2545_f491_4f6c_dd1du64;
    let mut pixels = vec![0u8; width * height];
    for (index, value) in pixels.iter_mut().enumerate() {
        let (x, y) = ((index % width) as f64, (index / width) as f64);
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let background = 146.0 + (state >> 61) as f64;
        let mut sum = 0.0;
        for sy in 0..4 {
            for sx in 0..4 {
                let px = x + (f64::from(sx) + 0.5) / 4.0 - 0.5;
                let py = y + (f64::from(sy) + 0.5) / 4.0 - 0.5;
                let (u, v) = to_tag(px, py);
                sum += if u <= -quiet || v <= -quiet || u >= 1.0 + quiet || v >= 1.0 + quiet {
                    background
                } else if u < 0.0 || v < 0.0 || u >= 1.0 || v >= 1.0 {
                    235.0
                } else {
                    let (gx, gy) = ((u * cells as f64) as usize, (v * cells as f64) as usize);
                    let border = gx == 0 || gy == 0 || gx == cells - 1 || gy == cells - 1;
                    if !border && grid.bit(gx - 1, gy - 1) {
                        235.0
                    } else {
                        20.0
                    }
                };
            }
        }
        *value = (sum / 16.0).round() as u8;
    }
    eidos_frame::from_bytes(FourCc::GREY, width as u32, height as u32, &pixels).expect("frame")
}

/// The inverse of the projective map taking the unit square's corners
/// (0,0), (1,0), (1,1), (0,1) onto `quad`: image point to tag (u, v).
fn unit_square_from_quad(quad: [(f64, f64); 4]) -> impl Fn(f64, f64) -> (f64, f64) {
    let [(x0, y0), (x1, y1), (x2, y2), (x3, y3)] = quad;
    let (dx1, dy1, dx2, dy2) = (x1 - x2, y1 - y2, x3 - x2, y3 - y2);
    let (dx3, dy3) = (x0 - x1 + x2 - x3, y0 - y1 + y2 - y3);
    let den = dx1 * dy2 - dx2 * dy1;
    let g = (dx3 * dy2 - dx2 * dy3) / den;
    let h = (dx1 * dy3 - dx3 * dy1) / den;
    // Square to quad: [a b c; d e f; g h 1].
    let m = [
        [x1 - x0 + g * x1, x3 - x0 + h * x3, x0],
        [y1 - y0 + g * y1, y3 - y0 + h * y3, y0],
        [g, h, 1.0],
    ];
    // Adjugate of m (its inverse up to scale).
    let inv = [
        [
            m[1][1] * m[2][2] - m[1][2] * m[2][1],
            m[0][2] * m[2][1] - m[0][1] * m[2][2],
            m[0][1] * m[1][2] - m[0][2] * m[1][1],
        ],
        [
            m[1][2] * m[2][0] - m[1][0] * m[2][2],
            m[0][0] * m[2][2] - m[0][2] * m[2][0],
            m[0][2] * m[1][0] - m[0][0] * m[1][2],
        ],
        [
            m[1][0] * m[2][1] - m[1][1] * m[2][0],
            m[0][1] * m[2][0] - m[0][0] * m[2][1],
            m[0][0] * m[1][1] - m[0][1] * m[1][0],
        ],
    ];
    move |x, y| {
        let w = inv[2][0] * x + inv[2][1] * y + inv[2][2];
        (
            (inv[0][0] * x + inv[0][1] * y + inv[0][2]) / w,
            (inv[1][0] * x + inv[1][1] * y + inv[1][2]) / w,
        )
    }
}

/// Rendered close, steep tags, sharp and bright: the bilinear cell centres
/// sit up to 1.4 cells (27 px cells) and 1.1 cells (50 px cells) off the
/// projection. The live frame's own pose (0.53 cells) decodes bilinearly
/// when rendered this cleanly; the camera's blur and shading on top of it
/// is what took the live tag out, so the renders go steeper.
#[test]
fn the_staged_group_reads_close_steep_tags_on_projected_frames() {
    for corners in [
        [(400, 200), (618, 182), (603, 462), (415, 350)],
        [(300, 150), (700, 100), (690, 600), (320, 450)],
    ] {
        let frame = projected_tag_frame(
            ArucoDictionaryKind::AprilTag36h11,
            16,
            corners.map(|(x, y)| (f64::from(x), f64::from(y))),
        );
        let seen = sightings(&stream(&frame), 16);
        for (index, found) in seen.iter().enumerate() {
            let found =
                found.unwrap_or_else(|| panic!("tag 16 at {corners:?} missed on frame {index}"));
            assert_corners(found, corners, 3);
        }
    }
}

/// The full live recording when present: `EIDOS_STEEP_TAG_FRAMES` names a
/// file of 1280x800 grey frames back to back; tag 16 is read on every one.
#[test]
fn the_staged_group_reads_the_steep_tag_recording_when_present() {
    // Unset: skipped (the recording is not in the repo).
    let Some(path) = std::env::var_os("EIDOS_STEEP_TAG_FRAMES") else {
        return;
    };
    let bytes = std::fs::read(&path).expect("recording");
    let size = 1280 * 800;
    assert!(
        !bytes.is_empty() && bytes.len() % size == 0,
        "whole 1280x800 frames"
    );
    let format = MediaFormat::new(
        FourCc::R8,
        Resolution::new(1280, 800).expect("non-zero resolution"),
        ColorSpace::Unknown,
        ColorRange::Full,
    );
    let frames: Vec<FrameLease> = bytes
        .chunks_exact(size)
        .enumerate()
        .map(|(index, pixels)| {
            frame_from_visible_bytes(format, 1 + index as u64, pixels).expect("frame")
        })
        .collect();
    let seen = sightings(&frames, 16);
    let missed: Vec<usize> = (0..seen.len())
        .filter(|&index| seen[index].is_none())
        .collect();
    assert!(
        missed.is_empty(),
        "tag 16 missed on frames {missed:?} of {}",
        seen.len()
    );
}
