//! Live known-tag map provider node: `eidos:aruco.tag_map`.
//!
//! Parses a JSON tag map (e.g. from `orion.subscribe("field.tag_map")`) into
//! `eidos:known_tag_poses` ([`KnownTagPoses`]) so `eidos:aruco.multi_tag_pose`,
//! `eidos:mapping.tag_fuse`, and `eidos:mapping.map_update` can consume live
//! field/world layouts with zero per-tick parsing overhead when the JSON is
//! unchanged.

use std::sync::Arc;

use daedalus::prelude::{NodeConfig, node};
use daedalus_cpu_author::Fault;
use eidos_calibration::{
    Quaternion, RotationMatrix3, quaternion_from_rotation_matrix, rotation_matrix_from_quaternion,
};
use serde_json::Value as JsonValue;

use crate::types::{KnownTagPoses, KnownTagValue, Pose3, UnitQuaternion, Vector3};

/// Proper SO(3) rotation (`det = +1`) mapping the Eidos marker frame
/// (`+x` right across marker face, `+y` down marker face, `+z` into marker)
/// into the WPILib AprilTag frame (`+X` out of marker face normal, `+Y` right
/// when facing the marker, `+Z` up).
///
/// Equivalently `R_z(180°) * flu_from_optical()`:
/// - Eidos `+x` `[1,0,0]` -> WPILib `+Y` `[0, 1, 0]`
/// - Eidos `+y` `[0,1,0]` -> WPILib `-Z` `[0, 0,-1]`
/// - Eidos `+z` `[0,0,1]` -> WPILib `-X` `[-1,0, 0]`
const R_WPI_TAG_FROM_EIDOS_MARKER: [[f64; 3]; 3] =
    [[0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0]];

/// Configuration for `eidos:aruco.tag_map`.
#[derive(Clone, Debug, PartialEq, NodeConfig)]
pub struct TagMapConfig {
    #[port(
        default = 0.1651,
        min = 0.001,
        max = 10.0,
        step = 0.0001,
        description = "Default tag side length in metres used when a tag entry omits side_m / side.",
        label = "Default tag size",
        unit = "m",
        group = "Tags",
        advanced = false
    )]
    pub tag_size_m: f64,
    #[port(
        default = "",
        description = "Fallback map name emitted when the incoming JSON does not specify a name or id.",
        label = "Map name",
        group = "Tags",
        advanced = false
    )]
    pub map_name: String,
}

impl Default for TagMapConfig {
    fn default() -> Self {
        Self {
            tag_size_m: 0.1651,
            map_name: String::new(),
        }
    }
}

fn mat3_mul(a: [[f64; 3]; 3], b: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    out
}

fn normalize_quat(w: f64, x: f64, y: f64, z: f64) -> UnitQuaternion {
    let n = (w * w + x * x + y * y + z * z).sqrt();
    if n.is_finite() && n > 1e-12 {
        UnitQuaternion {
            w: w / n,
            x: x / n,
            y: y / n,
            z: z / n,
        }
    } else {
        UnitQuaternion::default()
    }
}

fn quat_from_rot(m: [[f64; 3]; 3]) -> UnitQuaternion {
    let q = quaternion_from_rotation_matrix(RotationMatrix3 { m });
    normalize_quat(q.w, q.x, q.y, q.z)
}

/// Composes `R_z(yaw) * R_y(pitch) * R_x(roll)` (degrees) with
/// [`R_WPI_TAG_FROM_EIDOS_MARKER`].
fn eidos_quat_from_wpi_rpy_deg(roll_deg: f64, pitch_deg: f64, yaw_deg: f64) -> UnitQuaternion {
    let (sr, cr) = roll_deg.to_radians().sin_cos();
    let (sp, cp) = pitch_deg.to_radians().sin_cos();
    let (sy, cy) = yaw_deg.to_radians().sin_cos();
    let rx = [[1.0, 0.0, 0.0], [0.0, cr, -sr], [0.0, sr, cr]];
    let ry = [[cp, 0.0, sp], [0.0, 1.0, 0.0], [-sp, 0.0, cp]];
    let rz = [[cy, -sy, 0.0], [sy, cy, 0.0], [0.0, 0.0, 1.0]];
    let r_field_from_wpi = mat3_mul(mat3_mul(rz, ry), rx);
    quat_from_rot(mat3_mul(r_field_from_wpi, R_WPI_TAG_FROM_EIDOS_MARKER))
}

/// Converts a WPILib tag-frame quaternion (`field_from_wpi_tag`) into an
/// Eidos marker-frame quaternion (`field_from_eidos_marker`).
fn eidos_quat_from_wpi_quat(w: f64, x: f64, y: f64, z: f64) -> UnitQuaternion {
    let q = normalize_quat(w, x, y, z);
    let r_field_from_wpi = rotation_matrix_from_quaternion(Quaternion {
        w: q.w,
        x: q.x,
        y: q.y,
        z: q.z,
    })
    .m;
    quat_from_rot(mat3_mul(r_field_from_wpi, R_WPI_TAG_FROM_EIDOS_MARKER))
}

fn json_f64(val: &JsonValue, keys: &[&str]) -> Option<f64> {
    for &k in keys {
        if let Some(v) = val.get(k).and_then(JsonValue::as_f64)
            && v.is_finite()
        {
            return Some(v);
        }
    }
    None
}

fn json_u32(val: &JsonValue, keys: &[&str]) -> Option<u32> {
    for &k in keys {
        if let Some(v) = val.get(k).and_then(JsonValue::as_u64)
            && let Ok(id) = u32::try_from(v)
        {
            return Some(id);
        }
    }
    None
}

fn parse_vec3(val: &JsonValue) -> Option<Vector3> {
    if let Some(arr) = val.as_array()
        && arr.len() >= 3
    {
        let x = arr[0].as_f64()?;
        let y = arr[1].as_f64()?;
        let z = arr[2].as_f64()?;
        if x.is_finite() && y.is_finite() && z.is_finite() {
            return Some(Vector3 { x, y, z });
        }
    } else if val.is_object() {
        let x = json_f64(val, &["x", "X"])?;
        let y = json_f64(val, &["y", "Y"])?;
        let z = json_f64(val, &["z", "Z"])?;
        return Some(Vector3 { x, y, z });
    }
    None
}

fn parse_quat_array_or_obj(val: &JsonValue) -> Option<(f64, f64, f64, f64)> {
    if let Some(arr) = val.as_array()
        && arr.len() >= 4
    {
        let w = arr[0].as_f64()?;
        let x = arr[1].as_f64()?;
        let y = arr[2].as_f64()?;
        let z = arr[3].as_f64()?;
        if w.is_finite() && x.is_finite() && y.is_finite() && z.is_finite() {
            return Some((w, x, y, z));
        }
    } else if val.is_object() {
        let w = json_f64(val, &["w", "W"])?;
        let x = json_f64(val, &["x", "X"])?;
        let y = json_f64(val, &["y", "Y"])?;
        let z = json_f64(val, &["z", "Z"])?;
        return Some((w, x, y, z));
    }
    None
}

fn parse_tag_entry(entry: &JsonValue, default_side_m: f64) -> Option<KnownTagValue> {
    let id = json_u32(entry, &["id", "ID"])?;
    let side = json_f64(entry, &["side_m", "side", "tag_size_m"])
        .filter(|&s| s > 0.0)
        .unwrap_or(default_side_m);

    // Position: `translation`, `pose.translation`, `reference_from_tag.translation`, or top-level `x/y/z`.
    let translation = entry
        .get("translation")
        .and_then(parse_vec3)
        .or_else(|| {
            entry
                .get("pose")
                .and_then(|p| p.get("translation"))
                .and_then(parse_vec3)
        })
        .or_else(|| {
            entry
                .get("reference_from_tag")
                .and_then(|p| p.get("translation"))
                .and_then(parse_vec3)
        })
        .or_else(|| {
            let x = json_f64(entry, &["x", "X"])?;
            let y = json_f64(entry, &["y", "Y"])?;
            let z = json_f64(entry, &["z", "Z"])?;
            Some(Vector3 { x, y, z })
        })
        .unwrap_or_default();

    // Orientation:
    // 1. Direct Eidos marker-frame quaternion (`quat`, `reference_from_tag.rotation`, or `rotation`).
    // 2. WPILib `pose.rotation.quaternion` -> converted to Eidos marker frame.
    // 3. `rpy_deg` / `roll_deg, pitch_deg, yaw_deg` -> converted to Eidos marker frame.
    let rotation = if let Some((w, x, y, z)) = entry
        .get("quat")
        .and_then(parse_quat_array_or_obj)
        .or_else(|| {
            entry
                .get("reference_from_tag")
                .and_then(|p| p.get("rotation"))
                .and_then(parse_quat_array_or_obj)
        })
        .or_else(|| entry.get("rotation").and_then(parse_quat_array_or_obj))
    {
        normalize_quat(w, x, y, z)
    } else if let Some((w, x, y, z)) = entry
        .get("pose")
        .and_then(|p| p.get("rotation"))
        .and_then(|r| r.get("quaternion").or(Some(r)))
        .and_then(parse_quat_array_or_obj)
    {
        eidos_quat_from_wpi_quat(w, x, y, z)
    } else if let Some(rpy) = entry.get("rpy_deg").and_then(JsonValue::as_array)
        && rpy.len() >= 3
    {
        let r = rpy[0].as_f64().unwrap_or(0.0);
        let p = rpy[1].as_f64().unwrap_or(0.0);
        let y = rpy[2].as_f64().unwrap_or(0.0);
        eidos_quat_from_wpi_rpy_deg(r, p, y)
    } else if entry.get("roll_deg").is_some()
        || entry.get("pitch_deg").is_some()
        || entry.get("yaw_deg").is_some()
    {
        let r = json_f64(entry, &["roll_deg"]).unwrap_or(0.0);
        let p = json_f64(entry, &["pitch_deg"]).unwrap_or(0.0);
        let y = json_f64(entry, &["yaw_deg"]).unwrap_or(0.0);
        eidos_quat_from_wpi_rpy_deg(r, p, y)
    } else {
        eidos_quat_from_wpi_rpy_deg(0.0, 0.0, 0.0)
    };

    Some(KnownTagValue {
        id,
        side,
        reference_from_tag: Pose3 {
            translation,
            rotation,
        },
        placement_covariance: None,
        placement_sigma_m: json_f64(entry, &["placement_sigma_m"]),
        placement_sigma_rad: json_f64(entry, &["placement_sigma_rad"]),
    })
}

/// Parses a JSON tag map string (HeliOS canonical format or WPILib field layout
/// format) into `(KnownTagPoses, map_name)`.
pub fn parse_tag_map_json(
    json: &str,
    default_tag_size_m: f64,
    fallback_name: &str,
) -> Result<(KnownTagPoses, String), Fault> {
    let root: JsonValue = serde_json::from_str(json).map_err(|_| Fault {
        code: 1,
        reason: "invalid tag_map JSON",
    })?;
    let root_side = json_f64(&root, &["tag_size_m", "side_m", "side"])
        .filter(|&s| s > 0.0)
        .unwrap_or_else(|| {
            if default_tag_size_m.is_finite() && default_tag_size_m > 0.0 {
                default_tag_size_m
            } else {
                0.1651
            }
        });
    let map_name = root
        .get("name")
        .and_then(JsonValue::as_str)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            root.get("id")
                .and_then(JsonValue::as_str)
                .filter(|s| !s.is_empty())
        })
        .unwrap_or(fallback_name)
        .to_owned();

    let mut tags = Vec::new();
    if let Some(arr) = root.get("tags").and_then(JsonValue::as_array) {
        tags.reserve(arr.len());
        for entry in arr {
            if let Some(tag) = parse_tag_entry(entry, root_side) {
                tags.push(tag);
            }
        }
    } else if let Some(arr) = root.as_array() {
        tags.reserve(arr.len());
        for entry in arr {
            if let Some(tag) = parse_tag_entry(entry, root_side) {
                tags.push(tag);
            }
        }
    }

    Ok((KnownTagPoses { tags }, map_name))
}

#[derive(Default)]
enum TagMapCacheKey {
    #[default]
    Empty,
    Json {
        raw: String,
        tag_size_bits: u64,
        fallback_name: String,
    },
    Fallback {
        fallback_name: String,
    },
}

/// Persistent cache for [`tag_map`] so unchanged JSON or fallback inputs do
/// zero parsing and zero heap allocations per tick.
pub struct TagMapState {
    key: TagMapCacheKey,
    cached_tags: Arc<KnownTagPoses>,
    cached_name: Arc<String>,
    parse_count: u64,
}

impl Default for TagMapState {
    fn default() -> Self {
        Self {
            key: TagMapCacheKey::Empty,
            cached_tags: Arc::new(KnownTagPoses::default()),
            cached_name: Arc::new(String::new()),
            parse_count: 0,
        }
    }
}

impl TagMapState {
    /// Number of JSON parses performed by this state (useful for verifying
    /// steady-state cache hits in tests).
    pub fn parse_count(&self) -> u64 {
        self.parse_count
    }
}

/// Provides known AprilTag field/world tag poses (`eidos:known_tag_poses`)
/// from a live Orion JSON topic or static fallback layout, caching parsed
/// results for zero steady-state allocations.
#[node(
    id = "eidos:aruco.tag_map",
    summary = "Provides known AprilTag field/world tag poses from a live Orion JSON topic or static fallback layout",
    inputs("json", "fallback", config = TagMapConfig),
    outputs("known_tags", "tag_count", "map_name"),
    state(TagMapState)
)]
pub fn tag_map(
    json: Option<&String>,
    fallback: Option<&KnownTagPoses>,
    config: TagMapConfig,
    state: &mut TagMapState,
) -> Result<(Arc<KnownTagPoses>, u32, Arc<String>), Fault> {
    let active_json = json
        .map(|s| s.as_str().trim())
        .filter(|s| !s.is_empty() && *s != "null");

    if let Some(raw) = active_json {
        let size_bits = config.tag_size_m.to_bits();
        let cache_hit = matches!(
            &state.key,
            TagMapCacheKey::Json {
                raw: prev,
                tag_size_bits,
                fallback_name,
            } if prev == raw && *tag_size_bits == size_bits && fallback_name == &config.map_name
        );
        if !cache_hit {
            let (parsed, name) = parse_tag_map_json(raw, config.tag_size_m, &config.map_name)?;
            state.cached_tags = Arc::new(parsed);
            state.cached_name = Arc::new(name);
            state.key = TagMapCacheKey::Json {
                raw: raw.to_owned(),
                tag_size_bits: size_bits,
                fallback_name: config.map_name,
            };
            state.parse_count = state.parse_count.saturating_add(1);
        }
    } else if let Some(fb) = fallback {
        let cache_hit = matches!(
            &state.key,
            TagMapCacheKey::Fallback { fallback_name } if fallback_name == &config.map_name
        ) && state.cached_tags.as_ref() == fb;
        if !cache_hit {
            state.cached_tags = Arc::new(fb.clone());
            state.cached_name = Arc::new(config.map_name.clone());
            state.key = TagMapCacheKey::Fallback {
                fallback_name: config.map_name,
            };
        }
    } else {
        let cache_hit = matches!(&state.key, TagMapCacheKey::Empty)
            && state.cached_tags.tags.is_empty()
            && state.cached_name.as_str() == config.map_name.as_str();
        if !cache_hit {
            state.cached_tags = Arc::new(KnownTagPoses::default());
            state.cached_name = Arc::new(config.map_name);
            state.key = TagMapCacheKey::Empty;
        }
    }

    let count = state.cached_tags.tags.len() as u32;
    Ok((
        Arc::clone(&state.cached_tags),
        count,
        Arc::clone(&state.cached_name),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use eidos_calibration::{Point3, transform_point};

    #[test]
    fn wpi_to_eidos_basis_is_proper_so3_and_aligns_tag_face() {
        let m = R_WPI_TAG_FROM_EIDOS_MARKER;
        let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
        assert!((det - 1.0).abs() < 1e-12, "basis det must be +1, got {det}");

        // Tag at origin facing +X (yaw = 0°): marker top-right corner (+0.1, -0.1, 0)
        // maps to (0, +0.1, +0.1) in field space (+Y right when facing tag, +Z up).
        let q = eidos_quat_from_wpi_rpy_deg(0.0, 0.0, 0.0);
        let se3 = Pose3 {
            translation: Vector3::default(),
            rotation: q,
        }
        .to_se3();
        let tr = transform_point(
            &se3,
            Point3 {
                x: 0.1,
                y: -0.1,
                z: 0.0,
            },
        );
        assert!(tr.x.abs() < 1e-12);
        assert!((tr.y - 0.1).abs() < 1e-12);
        assert!((tr.z - 0.1).abs() < 1e-12);
    }

    #[test]
    fn parses_helios_canonical_json_and_caches_steady_state() {
        let json = r#"{
            "id": "bench-2026",
            "name": "Bench Field",
            "tag_size_m": 0.1651,
            "tags": [
                {
                    "id": 1,
                    "side_m": 0.1651,
                    "translation": [1.5, 2.0, 0.75],
                    "quat": [0.5, -0.5, 0.5, -0.5]
                },
                {
                    "id": 2,
                    "x": 3.0,
                    "y": 0.5,
                    "z": 1.0,
                    "rpy_deg": [0.0, 0.0, 180.0]
                }
            ]
        }"#
        .to_owned();

        let mut state = TagMapState::default();
        let (tags1, count1, name1) =
            tag_map(Some(&json), None, TagMapConfig::default(), &mut state).expect("parse 1");
        assert_eq!(count1, 2);
        assert_eq!(name1.as_str(), "Bench Field");
        assert_eq!(state.parse_count(), 1);
        assert_eq!(tags1.tags[0].id, 1);
        assert!((tags1.tags[0].side - 0.1651).abs() < 1e-12);
        assert!((tags1.tags[0].reference_from_tag.translation.x - 1.5).abs() < 1e-12);
        assert_eq!(tags1.tags[1].id, 2);
        assert!((tags1.tags[1].reference_from_tag.translation.x - 3.0).abs() < 1e-12);

        // Steady-state tick with identical JSON hits cache (same Arc pointer, parse_count stays 1).
        let (tags2, count2, name2) =
            tag_map(Some(&json), None, TagMapConfig::default(), &mut state).expect("parse 2");
        assert_eq!(count2, 2);
        assert_eq!(state.parse_count(), 1);
        assert!(Arc::ptr_eq(&tags1, &tags2));
        assert!(Arc::ptr_eq(&name1, &name2));
    }

    #[test]
    fn parses_wpilib_json_layout() {
        let json = r#"{
            "tags": [
                {
                    "ID": 7,
                    "pose": {
                        "translation": { "x": 4.25, "y": 1.1, "z": 1.45 },
                        "rotation": {
                            "quaternion": { "W": 1.0, "X": 0.0, "Y": 0.0, "Z": 0.0 }
                        }
                    }
                }
            ]
        }"#
        .to_owned();

        let mut state = TagMapState::default();
        let cfg = TagMapConfig {
            tag_size_m: 0.1651,
            map_name: "WPILib Field".to_owned(),
        };
        let (tags, count, name) = tag_map(Some(&json), None, cfg, &mut state).expect("parse wpi");
        assert_eq!(count, 1);
        assert_eq!(name.as_str(), "WPILib Field");
        assert_eq!(tags.tags[0].id, 7);
        assert!((tags.tags[0].reference_from_tag.translation.x - 4.25).abs() < 1e-12);
        assert!((tags.tags[0].reference_from_tag.translation.z - 1.45).abs() < 1e-12);
        // Converted to Eidos marker frame: marker +z points along -X in field space.
        let se3 = tags.tags[0].reference_from_tag.to_se3();
        let into_tag = transform_point(
            &se3,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
        );
        assert!((into_tag.x - 3.25).abs() < 1e-12);
        assert!((into_tag.y - 1.1).abs() < 1e-12);
        assert!((into_tag.z - 1.45).abs() < 1e-12);
    }

    #[test]
    fn explicit_empty_tags_does_not_fall_back_while_absent_json_uses_fallback() {
        let fallback = KnownTagPoses {
            tags: vec![KnownTagValue {
                id: 42,
                side: 0.2,
                reference_from_tag: Pose3::default(),
                placement_covariance: None,
                placement_sigma_m: None,
                placement_sigma_rad: None,
            }],
        };

        let mut state = TagMapState::default();
        let cfg = TagMapConfig {
            tag_size_m: 0.1651,
            map_name: "Fallback Map".to_owned(),
        };

        // Absent JSON -> uses fallback.
        let (tags_fb, count_fb, name_fb) =
            tag_map(None, Some(&fallback), cfg.clone(), &mut state).expect("fallback");
        assert_eq!(count_fb, 1);
        assert_eq!(tags_fb.tags[0].id, 42);
        assert_eq!(name_fb.as_str(), "Fallback Map");

        // Whitespace JSON -> uses fallback.
        let ws = "   \n ".to_owned();
        let (tags_ws, count_ws, _) =
            tag_map(Some(&ws), Some(&fallback), cfg.clone(), &mut state).expect("ws fallback");
        assert_eq!(count_ws, 1);
        assert!(Arc::ptr_eq(&tags_fb, &tags_ws));

        // Explicit empty `"tags": []` -> NO tags (must NOT use fallback!).
        let empty = r#"{"name": "Cleared", "tags": []}"#.to_owned();
        let (tags_empty, count_empty, name_empty) =
            tag_map(Some(&empty), Some(&fallback), cfg, &mut state).expect("explicit empty");
        assert_eq!(count_empty, 0);
        assert!(tags_empty.tags.is_empty());
        assert_eq!(name_empty.as_str(), "Cleared");
    }
}
