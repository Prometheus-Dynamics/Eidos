//! Unit tests of the hash table, the block walk and the case table.

use std::collections::{HashMap, HashSet};

use crate::hash::{COORD_LIMIT, KeyMap, pack};
use crate::integrate::walk_blocks_for_test;
use crate::mc_table::{EDGE_CORNERS, TABLE};
use crate::{ExtractionConfig, MeshExtractor, TriangleMesh, TsdfConfig, TsdfVolume};

mod reference_mesh;
mod surface;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[test]
fn key_map_matches_a_std_map_through_growth_and_clear() {
    let mut map = KeyMap::default();
    let mut reference = HashMap::new();
    let mut rng = Rng(7);
    for i in 0..20_000u32 {
        let coords = [
            (rng.next() * 400.0 - 200.0) as i32,
            (rng.next() * 400.0 - 200.0) as i32,
            (rng.next() * 40.0 - 20.0) as i32,
        ];
        let key = pack(coords, i % 3).expect("in range");
        let next = reference.len() as u32;
        let expected = *reference.entry(key).or_insert(next);
        let (value, _) = map.get_or_insert_with(key, || next);
        assert_eq!(value, expected);
    }
    assert_eq!(map.len(), reference.len());
    for (&key, &value) in &reference {
        assert_eq!(map.get(key), Some(value));
    }
    map.clear();
    assert_eq!(map.len(), 0);
    assert!(reference.keys().all(|&key| map.get(key).is_none()));
}

#[test]
fn packing_keeps_coordinates_and_tags_apart() {
    let limit = COORD_LIMIT;
    assert!(pack([limit, 0, 0], 0).is_none());
    assert!(pack([0, -limit - 1, 0], 0).is_none());
    let corners = [
        pack([-limit, -limit, -limit], 0),
        pack([limit - 1, limit - 1, limit - 1], 3),
        pack([0, 0, 0], 0),
        pack([0, 0, 0], 1),
        pack([1, 0, 0], 0),
        pack([0, 1, 0], 0),
        pack([0, 0, 1], 0),
    ];
    let unique: HashSet<_> = corners.iter().map(|k| k.expect("in range")).collect();
    assert_eq!(unique.len(), corners.len());
    assert!(!unique.contains(&u64::MAX));
}

#[test]
fn block_walk_visits_every_cell_the_segment_crosses_in_order() {
    let mut rng = Rng(11);
    for _ in 0..2000 {
        let a = [
            rng.next() * 10.0 - 5.0,
            rng.next() * 10.0 - 5.0,
            rng.next() * 10.0 - 5.0,
        ];
        let b = [
            rng.next() * 10.0 - 5.0,
            rng.next() * 10.0 - 5.0,
            rng.next() * 10.0 - 5.0,
        ];
        let cells = walk_blocks_for_test(a, b);
        assert_eq!(cells[0], a.map(|v| v.floor() as i32));
        assert_eq!(*cells.last().expect("cells"), b.map(|v| v.floor() as i32));
        for pair in cells.windows(2) {
            let steps: i32 = (0..3).map(|i| (pair[1][i] - pair[0][i]).abs()).sum();
            assert_eq!(
                steps, 1,
                "cells {:?} -> {:?} are not face neighbours",
                pair[0], pair[1]
            );
        }
        // Dense samples of the segment all fall in visited cells.
        let visited: HashSet<_> = cells.iter().copied().collect();
        for k in 0..=400 {
            let t = k as f64 / 400.0;
            let p = [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t);
            let cell = p.map(|v| v.floor() as i32);
            // Points within 1e-9 of a cell boundary may round either way.
            let near_boundary = p.iter().any(|v| (v - v.round()).abs() < 1e-9);
            assert!(near_boundary || visited.contains(&cell), "missed {cell:?}");
        }
    }
}

/// Every case's triangles bound the inside corners: each crossed edge is
/// used, every triangle edge on a cube face is used exactly once, and the
/// triangles' normals point from the inside corners to the outside ones.
#[test]
fn case_table_covers_every_crossed_edge_once_per_loop() {
    for case in 0..256usize {
        let len = TABLE.len[case] as usize;
        let entries = &TABLE.edges[case][..len];
        assert_eq!(len % 3, 0);
        let crossed: HashSet<usize> = (0..12)
            .filter(|&e| {
                let [a, b] = EDGE_CORNERS[e];
                (case >> a & 1) != (case >> b & 1)
            })
            .collect();
        let used: HashSet<usize> = entries.iter().map(|&e| e as usize).collect();
        assert_eq!(used, crossed, "case {case}");
        // Each directed triangle edge appears once; the boundary edges of
        // the fans (unpaired) are the face segments, two per crossed edge.
        let mut directed = HashMap::new();
        for t in entries.chunks_exact(3) {
            for k in 0..3 {
                *directed.entry((t[k], t[(k + 1) % 3])).or_insert(0) += 1;
            }
        }
        assert!(directed.values().all(|&n| n == 1), "case {case}");
        let boundary = directed
            .keys()
            .filter(|(a, b)| !directed.contains_key(&(*b, *a)))
            .count();
        assert_eq!(boundary, crossed.len(), "case {case}");
    }
}

fn corner(c: usize) -> [f32; 3] {
    [(c & 1) as f32, ((c >> 1) & 1) as f32, (c >> 2) as f32]
}

fn edge_point(e: usize, values: &[f32; 8]) -> [f32; 3] {
    let [a, b] = EDGE_CORNERS[e];
    let t = values[a] / (values[a] - values[b]);
    let (pa, pb) = (corner(a), corner(b));
    [0, 1, 2].map(|i| pa[i] + (pb[i] - pa[i]) * t)
}

#[test]
fn case_table_triangles_face_the_outside() {
    // Corner values +-1: each triangle's normal points away from the
    // inside corners' centroid.
    for case in 1..255usize {
        let values: [f32; 8] = std::array::from_fn(|c| if case >> c & 1 == 1 { -1.0 } else { 1.0 });
        let len = TABLE.len[case] as usize;
        let mut total = [0f32; 3];
        for t in TABLE.edges[case][..len].chunks_exact(3) {
            let [p, q, r] = [0, 1, 2].map(|k| edge_point(t[k] as usize, &values));
            let u = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
            let v = [r[0] - p[0], r[1] - p[1], r[2] - p[2]];
            let n = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            for i in 0..3 {
                total[i] += n[i];
            }
        }
        // The summed area vector points from inside to outside.
        let mut inside = [0f32; 3];
        let mut outside = [0f32; 3];
        let n_in = case.count_ones() as f32;
        for c in 0..8 {
            let p = corner(c);
            let target = if case >> c & 1 == 1 {
                &mut inside
            } else {
                &mut outside
            };
            for i in 0..3 {
                target[i] += p[i];
            }
        }
        let dir = [0, 1, 2].map(|i| outside[i] / (8.0 - n_in) - inside[i] / n_in);
        let along = total[0] * dir[0] + total[1] * dir[1] + total[2] * dir[2];
        let dir_len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
        // Symmetric cases (centroids equal) have no preferred direction.
        if dir_len > 1e-6 {
            assert!(
                along > 0.0,
                "case {case}: area vector {total:?} against {dir:?}"
            );
        }
    }
}

/// Closed-mesh check: every undirected edge in exactly two triangles,
/// every directed edge once (consistent winding).
pub(crate) fn assert_closed(mesh: &TriangleMesh) {
    let mut directed = HashMap::new();
    for t in &mesh.triangles {
        for k in 0..3 {
            *directed.entry((t[k], t[(k + 1) % 3])).or_insert(0u32) += 1;
        }
    }
    for (&(a, b), &n) in &directed {
        assert_eq!(n, 1, "directed edge {a}->{b} used {n} times");
        assert!(directed.contains_key(&(b, a)), "edge {a}->{b} has no twin");
    }
}

#[test]
fn random_grids_give_closed_consistently_wound_meshes() {
    let config = TsdfConfig {
        store_grey: false,
        ..TsdfConfig::with_voxel_size(0.1)
    };
    let mut rng = Rng(3);
    let mut extractor = MeshExtractor::new();
    let mut mesh = TriangleMesh::default();
    for round in 0..20 {
        let mut volume = TsdfVolume::new(config).expect("config");
        // A 3x3x3-block region of random values, positive on its outer
        // shell so the zero set stays inside.
        for bz in -1..2 {
            for by in -1..2 {
                for bx in -1..2 {
                    volume.allocate([bx, by, bz]).expect("block");
                }
            }
        }
        let p_inside = 0.2 + 0.6 * rng.next();
        for (block, &coords) in volume.block_coords().to_vec().iter().enumerate() {
            for local in 0..512 {
                let g = [
                    coords[0] * 8 + (local & 7) as i32,
                    coords[1] * 8 + ((local >> 3) & 7) as i32,
                    coords[2] * 8 + (local >> 6) as i32,
                ];
                let shell = g.iter().any(|&c| !(-7..15).contains(&c));
                let value = if shell {
                    1.0
                } else if rng.next() < p_inside {
                    -(rng.next() as f32) - 0.01
                } else {
                    rng.next() as f32 + 0.01
                };
                let index = block * 512 + local;
                volume.tsdf[index] = crate::volume::encode_tsdf(value);
                volume.weight[index] = volume.encode_weight(1.0);
            }
        }
        extractor.extract(&volume, &ExtractionConfig::default(), &mut mesh);
        assert!(mesh.triangle_count() > 0, "round {round}");
        assert_closed(&mesh);
    }
}
