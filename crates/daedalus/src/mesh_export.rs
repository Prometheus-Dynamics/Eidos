//! `eidos:export.mesh_json`: the submap meshes of `eidos:dense.map` as bounded
//! JSON strings for stock `daedalusd` IPC streaming, with each submap's pose.
//!
//! Inputs `mesh_chunk` (`eidos:dense_mesh_chunks`) and `transforms`
//! (`eidos:dense_transforms`) are both optional per tick. Each output is one JSON
//! object of at most `max_bytes`:
//!
//! `{"epoch":1,"chunk":{"submap":3,"revision":1,"part":0,"parts":2,"vertices":[x,y,z,...],"indices":[a,b,c,...]},"submaps":[{"submap":3,"revision":1,"translation":[x,y,z],"quat":[w,x,y,z]}]}`
//!
//! - `vertices` are flat metres in the submap's own frame, 3 decimals; `indices`
//!   are flat triangle triples into this part's own vertices (renumbered from 0).
//!   A triangle is never split across parts.
//! - A chunk bigger than `max_bytes` goes out in `parts` parts, one part per
//!   output. A part is keyed by (`submap`, `part`): a later piece replaces the
//!   earlier one with the same key. A newer chunk of a submap drops that submap's
//!   parts still waiting here.
//! - `submaps` carries the world-from-submap pose of each submap whose transform
//!   arrived; poses that do not fit wait for the next output. A tick with a moved
//!   submap but no chunk part gives `submaps` alone, with no `chunk` key.
//! - A new `epoch` (the mapper was rebuilt) drops everything the node holds. A
//!   tick with nothing to send gives no output.
//! - A `removed` chunk (a tombstone, which `dense.map` never sends) has no
//!   triangles, so it goes out as one empty part: the consumer takes that as the
//!   submap's removal.
//! - The node sends one part per tick it runs. The graph must run it on the
//!   ticks the dense outputs arrive, and on ticks after, while parts wait.

use std::collections::VecDeque;
use std::ops::Range;
use std::sync::Arc;

use daedalus::prelude::{NodeConfig, node};

use crate::dense::{DenseChunk, DenseMeshChunks, DenseSubmapTransform, DenseTransforms};
use crate::stereo_export::write_se3_fields;
use crate::support::fast_fmt;

/// Configuration of `eidos:export.mesh_json`.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct MeshJsonConfig {
    #[port(
        default = 65536,
        min = 1024,
        max = 1048576,
        step = 1024,
        description = "Largest JSON string the node emits, in bytes (at least 1024). A chunk bigger than this is split into parts, one part per output.",
        label = "Max bytes",
        unit = "B",
        group = "Export",
        advanced = false
    )]
    pub max_bytes: u32,
}

impl Default for MeshJsonConfig {
    fn default() -> Self {
        Self { max_bytes: 65536 }
    }
}

/// The smallest `max_bytes` the node uses: one triangle and its keys always fit.
const MIN_MAX_BYTES: usize = 1024;
/// Bytes kept back from `max_bytes` for the envelope: `{"epoch":N,"chunk":{`
/// with a 20-digit epoch, and the closing braces.
const ENVELOPE_BYTES: usize = 160;
/// Bytes of one part's keys and brackets, with 20-digit numbers.
const PART_HEADER_BYTES: usize = 128;
/// Upper bound of one vertex in the array: three coordinates of at most 15
/// bytes (sign, 10 digits, point, 3 decimals) and a separator each.
const VERTEX_BYTES: usize = 3 * 15 + 3;
/// Upper bound of one triangle's indices: three of at most 10 digits and a separator each.
const TRIANGLE_BYTES: usize = 3 * 11;
/// Coordinates are clamped to this magnitude so the byte bounds hold (no mesh
/// is 8e9 m across, and `fast_fmt` writes them in at most 15 bytes).
const COORD_LIMIT: f32 = 8.0e9;
/// The vertex renumbering's marker for a vertex the part does not hold.
const UNMAPPED: u32 = u32::MAX;

/// One chunk still to send: the chunk (in its batch) and the raw triangle range
/// of each part; `next` is the part to send.
struct PendingChunk {
    mesh: Arc<DenseMeshChunks>,
    chunk: usize,
    parts: Vec<Range<usize>>,
    next: usize,
}

/// The state of `eidos:export.mesh_json`: the run's epoch, the parts still to
/// send, the submap poses still to send, and the scratch of planning and writing.
#[derive(Default)]
pub struct MeshJsonState {
    epoch: Option<u64>,
    pending: VecDeque<PendingChunk>,
    submaps: Vec<DenseSubmapTransform>,
    /// Per vertex: the planning generation that last took it into a part.
    stamp: Vec<u32>,
    generation: u32,
    /// Per vertex: its number in the part being written, or `UNMAPPED`. All
    /// `UNMAPPED` between writes.
    local: Vec<u32>,
}

fn le_u32(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

fn le_f32(bytes: &[u8], at: usize) -> f32 {
    f32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

/// The three vertices of raw triangle `t`, or `None` when one of them indexes
/// past the chunk's `vertices` (such a triangle is skipped).
fn triangle(indices: &[u8], t: usize, vertices: usize) -> Option<[usize; 3]> {
    let at = t * 12;
    let mut corners = [0usize; 3];
    for (k, corner) in corners.iter_mut().enumerate() {
        let v = le_u32(indices, at + 4 * k) as usize;
        if v >= vertices {
            return None;
        }
        *corner = v;
    }
    Some(corners)
}

/// How many of `v` the part of generation `cohort` does not hold yet.
fn fresh(stamp: &[u32], cohort: u32, v: [usize; 3]) -> usize {
    let mut n = 0;
    for (k, &x) in v.iter().enumerate() {
        if stamp[x] != cohort && !v[..k].contains(&x) {
            n += 1;
        }
    }
    n
}

fn next_generation(state: &mut MeshJsonState) -> u32 {
    state.generation = state.generation.wrapping_add(1);
    if state.generation == 0 {
        state.stamp.iter_mut().for_each(|s| *s = 0);
        state.generation = 1;
    }
    state.generation
}

/// Splits a chunk's triangles into parts of at most `budget` bytes (an upper
/// bound of what each writes), as ranges of its raw triangle indices. A chunk
/// with no valid triangle gives one empty part.
fn plan_parts(state: &mut MeshJsonState, chunk: &DenseChunk, budget: usize) -> Vec<Range<usize>> {
    let vertices = chunk.positions.len() / 12;
    let triangles = chunk.indices.len() / 12;
    if state.stamp.len() < vertices {
        state.stamp.resize(vertices, 0);
    }
    let mut parts = Vec::new();
    let mut start = 0;
    let mut bytes = PART_HEADER_BYTES;
    let mut count = 0usize;
    let mut cohort = next_generation(state);
    for t in 0..triangles {
        let Some(v) = triangle(&chunk.indices, t, vertices) else {
            continue;
        };
        let mut need = fresh(&state.stamp, cohort, v);
        if count > 0 && bytes + need * VERTEX_BYTES + TRIANGLE_BYTES > budget {
            parts.push(start..t);
            start = t;
            bytes = PART_HEADER_BYTES;
            count = 0;
            cohort = next_generation(state);
            need = fresh(&state.stamp, cohort, v);
        }
        for &x in &v {
            state.stamp[x] = cohort;
        }
        bytes += need * VERTEX_BYTES + TRIANGLE_BYTES;
        count += 1;
    }
    parts.push(start..triangles);
    parts
}

/// Writes the rest of a part (`"vertices":[...],"indices":[...]}`): the chunk's
/// valid triangles in `range`, their vertices renumbered from 0 in order of use.
fn write_part(out: &mut String, local: &mut Vec<u32>, chunk: &DenseChunk, range: Range<usize>) {
    let vertices = chunk.positions.len() / 12;
    if local.len() < vertices {
        local.resize(vertices, UNMAPPED);
    }
    out.push_str("\"vertices\":[");
    let mut mapped = 0u32;
    let mut first = true;
    for t in range.clone() {
        let Some(v) = triangle(&chunk.indices, t, vertices) else {
            continue;
        };
        for x in v {
            if local[x] != UNMAPPED {
                continue;
            }
            local[x] = mapped;
            mapped += 1;
            for k in 0..3 {
                if !first {
                    out.push(',');
                }
                first = false;
                let c = le_f32(&chunk.positions, x * 12 + 4 * k).clamp(-COORD_LIMIT, COORD_LIMIT);
                fast_fmt::push_f32_fixed(out, c, 3);
            }
        }
    }
    out.push_str("],\"indices\":[");
    let mut first = true;
    for t in range.clone() {
        let Some(v) = triangle(&chunk.indices, t, vertices) else {
            continue;
        };
        for x in v {
            if !first {
                out.push(',');
            }
            first = false;
            fast_fmt::push_u32(out, local[x]);
        }
    }
    out.push_str("]}");
    for t in range {
        if let Some(v) = triangle(&chunk.indices, t, vertices) {
            for x in v {
                local[x] = UNMAPPED;
            }
        }
    }
}

fn write_submap(out: &mut String, entry: &DenseSubmapTransform) {
    out.push_str("{\"submap\":");
    fast_fmt::push_u64(out, entry.submap);
    out.push_str(",\"revision\":");
    fast_fmt::push_u64(out, entry.revision);
    out.push(',');
    write_se3_fields(out, &entry.pose);
    out.push('}');
}

/// The next output: one part of the oldest pending chunk, then the pending
/// submap poses that fit. `None` when there is nothing to send.
fn next_output(state: &mut MeshJsonState, max_bytes: usize) -> Option<String> {
    let epoch = state.epoch?;
    let mut out = String::with_capacity(max_bytes);
    out.push_str("{\"epoch\":");
    fast_fmt::push_u64(&mut out, epoch);
    let mut sent_chunk = false;
    if let Some(mut item) = state.pending.pop_front() {
        let part = item.next;
        let parts = item.parts.len();
        let range = item.parts[part].clone();
        item.next += 1;
        let chunk = &item.mesh.chunks[item.chunk];
        out.push_str(",\"chunk\":{\"submap\":");
        fast_fmt::push_u64(&mut out, chunk.submap);
        out.push_str(",\"revision\":");
        fast_fmt::push_u64(&mut out, chunk.revision);
        out.push_str(",\"part\":");
        fast_fmt::push_u32(&mut out, part as u32);
        out.push_str(",\"parts\":");
        fast_fmt::push_u32(&mut out, parts as u32);
        out.push(',');
        write_part(&mut out, &mut state.local, chunk, range);
        sent_chunk = true;
        if item.next < parts {
            state.pending.push_front(item);
        }
    }
    let mark = out.len();
    out.push_str(",\"submaps\":[");
    let mut sent = 0usize;
    let mut i = 0usize;
    while i < state.submaps.len() {
        let before = out.len();
        if sent > 0 {
            out.push(',');
        }
        write_submap(&mut out, &state.submaps[i]);
        // Room for the closing `]}`; an entry that does not fit waits.
        if out.len() + 2 > max_bytes {
            out.truncate(before);
            i += 1;
            continue;
        }
        state.submaps.remove(i);
        sent += 1;
    }
    if sent == 0 {
        out.truncate(mark);
        if !sent_chunk {
            return None;
        }
        out.push('}');
    } else {
        out.push_str("]}");
    }
    Some(out)
}

/// Exports the submap meshes (`eidos:dense_mesh_chunks`) and their poses
/// (`eidos:dense_transforms`) of `eidos:dense.map` as bounded JSON strings.
#[node(
    id = "eidos:export.mesh_json",
    summary = "Exports the dense map's submap meshes in bounded JSON parts, with each submap's pose",
    inputs("mesh_chunk", "transforms", config = MeshJsonConfig),
    outputs("json"),
    state(MeshJsonState)
)]
pub fn mesh_json(
    mesh_chunk: Option<Arc<DenseMeshChunks>>,
    transforms: Option<Arc<DenseTransforms>>,
    config: MeshJsonConfig,
    state: &mut MeshJsonState,
) -> Option<String> {
    let max_bytes = (config.max_bytes as usize).max(MIN_MAX_BYTES);
    let budget = max_bytes - ENVELOPE_BYTES;
    for epoch in [
        mesh_chunk.as_ref().map(|m| m.epoch),
        transforms.as_ref().map(|t| t.epoch),
    ]
    .into_iter()
    .flatten()
    {
        if state.epoch != Some(epoch) {
            state.epoch = Some(epoch);
            state.pending.clear();
            state.submaps.clear();
        }
    }
    if let Some(mesh) = &mesh_chunk {
        for (index, chunk) in mesh.chunks.iter().enumerate() {
            state
                .pending
                .retain(|item| item.mesh.chunks[item.chunk].submap != chunk.submap);
            let parts = plan_parts(state, chunk, budget);
            state.pending.push_back(PendingChunk {
                mesh: Arc::clone(mesh),
                chunk: index,
                parts,
                next: 0,
            });
        }
    }
    if let Some(poses) = &transforms {
        for entry in &poses.entries {
            match state.submaps.iter_mut().find(|s| s.submap == entry.submap) {
                Some(slot) => *slot = *entry,
                None => state.submaps.push(*entry),
            }
        }
    }
    next_output(state, max_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use eidos_calibration::{RotationMatrix3, Se3Transform, Translation3};

    /// A `(n+1)^2`-vertex grid of `2n^2` triangles in submap `submap`.
    fn grid_chunk(submap: u64, n: usize) -> DenseChunk {
        let side = n + 1;
        let mut positions = Vec::with_capacity(side * side * 12);
        for j in 0..side {
            for i in 0..side {
                let x = i as f32 * 0.0137 + submap as f32 * 0.5;
                let y = j as f32 * 0.0211;
                let z = ((i * j) % 7) as f32 * 0.0123 - 0.04;
                for c in [x, y, z] {
                    positions.extend_from_slice(&c.to_le_bytes());
                }
            }
        }
        let mut indices = Vec::new();
        let mut tris = 0u64;
        for j in 0..n {
            for i in 0..n {
                let a = (j * side + i) as u32;
                let b = a + 1;
                let c = a + side as u32;
                let d = c + 1;
                for t in [[a, b, d], [a, d, c]] {
                    for v in t {
                        indices.extend_from_slice(&v.to_le_bytes());
                    }
                    tris += 1;
                }
            }
        }
        DenseChunk {
            submap,
            revision: 1,
            kind: "current",
            vertices: (side * side) as u64,
            triangles: tris,
            positions,
            indices,
            ..DenseChunk::default()
        }
    }

    fn mesh(epoch: u64, chunks: Vec<DenseChunk>) -> Arc<DenseMeshChunks> {
        Arc::new(DenseMeshChunks {
            frame: 1,
            t_ns: 0,
            epoch,
            chunks,
        })
    }

    fn pose(submap: u64, revision: u64) -> DenseSubmapTransform {
        DenseSubmapTransform {
            submap,
            revision,
            pose: Se3Transform {
                rotation: RotationMatrix3 {
                    m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                },
                translation: Translation3 {
                    x: 0.25 * submap as f64,
                    y: -1.0,
                    z: 2.0,
                },
            },
        }
    }

    fn transforms(epoch: u64, entries: Vec<DenseSubmapTransform>) -> Arc<DenseTransforms> {
        Arc::new(DenseTransforms {
            frame: 1,
            t_ns: 0,
            epoch,
            entries,
        })
    }

    /// Triangles as sorted triples of rounded (millimetre) corner points.
    fn triangles_of(chunk: &DenseChunk) -> Vec<[[i64; 3]; 3]> {
        let vertices: Vec<[i64; 3]> = chunk
            .positions
            .as_chunks::<12>()
            .0
            .iter()
            .map(|p| {
                let f = |k: usize| {
                    let v =
                        f32::from_le_bytes([p[4 * k], p[4 * k + 1], p[4 * k + 2], p[4 * k + 3]]);
                    (f64::from(v) * 1000.0).round() as i64
                };
                [f(0), f(1), f(2)]
            })
            .collect();
        let mut out: Vec<[[i64; 3]; 3]> = chunk
            .indices
            .as_chunks::<12>()
            .0
            .iter()
            .map(|t| {
                let v = |k: usize| {
                    let i =
                        u32::from_le_bytes([t[4 * k], t[4 * k + 1], t[4 * k + 2], t[4 * k + 3]]);
                    vertices[i as usize]
                };
                let mut corners = [v(0), v(1), v(2)];
                corners.sort_unstable();
                corners
            })
            .collect();
        out.sort_unstable();
        out
    }

    /// Runs ticks with no new input until the node has nothing to send.
    fn drain(state: &mut MeshJsonState, config: MeshJsonConfig) -> Vec<String> {
        let mut outputs = Vec::new();
        while let Some(out) = mesh_json(None, None, config, state) {
            outputs.push(out);
            assert!(outputs.len() < 100_000, "mesh_json never runs out of parts");
        }
        outputs
    }

    #[test]
    fn mesh_json_parts_stay_under_max_bytes_and_cover_every_triangle_once() {
        let config = MeshJsonConfig { max_bytes: 1024 };
        let chunk = grid_chunk(3, 30);
        let expected = triangles_of(&chunk);
        let mut state = MeshJsonState::default();
        let first = mesh_json(Some(mesh(7, vec![chunk])), None, config, &mut state)
            .expect("the first part");
        let mut outputs = vec![first];
        outputs.extend(drain(&mut state, config));

        assert!(
            outputs.len() > 5,
            "a chunk several times the limit makes parts"
        );
        let mut got = Vec::new();
        for (parts_seen, out) in outputs.iter().enumerate() {
            assert!(out.len() <= 1024, "output is {} bytes", out.len());
            let parsed: serde_json::Value = serde_json::from_str(out).expect("valid json");
            assert_eq!(parsed["epoch"], 7);
            let chunk = &parsed["chunk"];
            assert_eq!(chunk["submap"], 3);
            assert_eq!(chunk["revision"], 1);
            assert_eq!(chunk["parts"].as_u64(), Some(outputs.len() as u64));
            assert_eq!(chunk["part"].as_u64(), Some(parts_seen as u64));
            let coords: Vec<i64> = chunk["vertices"]
                .as_array()
                .expect("vertices")
                .iter()
                .map(|x| (x.as_f64().expect("number") * 1000.0).round() as i64)
                .collect();
            assert_eq!(coords.len() % 3, 0);
            let vertices: Vec<[i64; 3]> = coords.as_chunks::<3>().0.to_vec();
            let indices: Vec<usize> = chunk["indices"]
                .as_array()
                .expect("indices")
                .iter()
                .map(|x| x.as_u64().expect("index") as usize)
                .collect();
            assert_eq!(indices.len() % 3, 0);
            for t in indices.as_chunks::<3>().0 {
                let mut corners = [vertices[t[0]], vertices[t[1]], vertices[t[2]]];
                corners.sort_unstable();
                got.push(corners);
            }
        }
        got.sort_unstable();
        assert_eq!(got.len(), expected.len(), "every triangle, once");
        assert_eq!(got, expected);
    }

    #[test]
    fn mesh_json_new_epoch_drops_the_pending_parts() {
        let config = MeshJsonConfig { max_bytes: 1024 };
        let mut state = MeshJsonState::default();
        let first = mesh_json(
            Some(mesh(1, vec![grid_chunk(2, 30)])),
            None,
            config,
            &mut state,
        );
        assert!(first.is_some());
        assert!(
            state.pending.len() == 1,
            "the chunk still has parts to send"
        );

        // A new epoch with no chunk: the old parts are dropped, nothing is sent.
        let empty = mesh_json(Some(mesh(2, Vec::new())), None, config, &mut state);
        assert!(empty.is_none());
        assert!(drain(&mut state, config).is_empty());

        // A pose of the new epoch goes out under it, with no old part.
        let out = mesh_json(
            None,
            Some(transforms(2, vec![pose(9, 0)])),
            config,
            &mut state,
        )
        .expect("the pose");
        let parsed: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(parsed["epoch"], 2);
        assert!(parsed.get("chunk").is_none());
    }

    #[test]
    fn mesh_json_transforms_only_tick_has_no_chunk_key() {
        let config = MeshJsonConfig::default();
        let mut state = MeshJsonState::default();
        let out = mesh_json(
            None,
            Some(transforms(5, vec![pose(1, 0), pose(2, 3)])),
            config,
            &mut state,
        )
        .expect("the poses");
        let parsed: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(parsed["epoch"], 5);
        assert!(parsed.get("chunk").is_none());
        let submaps = parsed["submaps"].as_array().expect("submaps");
        assert_eq!(submaps.len(), 2);
        assert_eq!(submaps[1]["submap"], 2);
        assert_eq!(submaps[1]["revision"], 3);
        assert_eq!(submaps[0]["translation"].as_array().unwrap().len(), 3);
        assert_eq!(submaps[0]["quat"].as_array().unwrap().len(), 4);
        assert!(mesh_json(None, None, config, &mut state).is_none());
    }

    #[test]
    fn mesh_json_nothing_to_send_outputs_nothing() {
        let mut state = MeshJsonState::default();
        assert!(mesh_json(None, None, MeshJsonConfig::default(), &mut state).is_none());
    }

    #[test]
    fn mesh_json_poses_that_do_not_fit_wait_for_the_next_output() {
        let config = MeshJsonConfig { max_bytes: 1024 };
        let mut state = MeshJsonState::default();
        let entries: Vec<DenseSubmapTransform> = (0..60).map(|s| pose(s, 0)).collect();
        let mut outputs = Vec::new();
        if let Some(out) = mesh_json(None, Some(transforms(4, entries)), config, &mut state) {
            outputs.push(out);
        }
        outputs.extend(drain(&mut state, config));
        let mut submaps = Vec::new();
        for out in &outputs {
            assert!(out.len() <= 1024);
            let parsed: serde_json::Value = serde_json::from_str(out).unwrap();
            for s in parsed["submaps"].as_array().expect("submaps") {
                submaps.push(s["submap"].as_u64().unwrap());
            }
        }
        submaps.sort_unstable();
        assert_eq!(submaps, (0..60).collect::<Vec<u64>>());
    }

    #[test]
    fn mesh_json_removed_chunk_goes_out_as_an_empty_part() {
        let config = MeshJsonConfig::default();
        let mut state = MeshJsonState::default();
        let tombstone = DenseChunk {
            submap: 6,
            revision: 2,
            kind: "removed",
            ..DenseChunk::default()
        };
        let out = mesh_json(Some(mesh(1, vec![tombstone])), None, config, &mut state)
            .expect("the tombstone");
        let parsed: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(parsed["chunk"]["submap"], 6);
        assert_eq!(parsed["chunk"]["parts"], 1);
        assert!(parsed["chunk"]["vertices"].as_array().unwrap().is_empty());
        assert!(parsed["chunk"]["indices"].as_array().unwrap().is_empty());
        assert!(mesh_json(None, None, config, &mut state).is_none());
    }
}
