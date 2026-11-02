//! The marching cubes case table, built at compile time.
//!
//! Instead of the classic hand-written 256-case table, every case is
//! derived from one rule: on each cube face, the zero crossing joins the
//! crossed face edges around the face's inside corners, and where two
//! inside corners sit diagonally (the ambiguous face) they stay separate.
//! Both cubes sharing a face see the same four corner values and so draw
//! the same segments on it, which makes the surface closed across cubes
//! (no cracks), and every segment is oriented so the surface faces the
//! outside (positive) corners. Each case's segments form closed loops that
//! are fanned into triangles.
//!
//! Corner `c` of a cube sits at `(c & 1, c >> 1 & 1, c >> 2 & 1)`; a case
//! has bit `c` set when corner `c` is inside (negative). Edge `4 a + k`
//! runs along axis `a` from corner [`EDGE_CORNERS`]`[e][0]`.

/// The two corners of each edge, the lower one first, and its axis.
pub(crate) const EDGE_CORNERS: [[usize; 2]; 12] = build_edges();
pub(crate) const EDGE_AXIS: [usize; 12] = [0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2];

/// Most edge entries one case lists (three per triangle).
pub(crate) const MAX_CASE_ENTRIES: usize = 36;

/// Per case, the triangles' edges, three per triangle, and their count.
pub(crate) struct CaseTable {
    pub edges: [[u8; MAX_CASE_ENTRIES]; 256],
    pub len: [u8; 256],
}

pub(crate) const TABLE: CaseTable = build_table();

const fn build_edges() -> [[usize; 2]; 12] {
    let mut edges = [[0usize; 2]; 12];
    let mut axis = 0;
    while axis < 3 {
        let mut k = 0;
        let mut corner = 0;
        while corner < 8 {
            if corner & (1 << axis) == 0 {
                edges[axis * 4 + k] = [corner, corner | (1 << axis)];
                k += 1;
            }
            corner += 1;
        }
        axis += 1;
    }
    edges
}

/// Twice a corner's position.
const fn corner2(corner: usize) -> [i32; 3] {
    [
        2 * (corner & 1) as i32,
        2 * ((corner >> 1) & 1) as i32,
        2 * ((corner >> 2) & 1) as i32,
    ]
}

/// Twice an edge's midpoint.
const fn mid2(edge: usize) -> [i32; 3] {
    let edges = build_edges();
    let a = corner2(edges[edge][0]);
    let b = corner2(edges[edge][1]);
    [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + b[2]) / 2]
}

const fn cross(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

const fn dot(a: [i32; 3], b: [i32; 3]) -> i32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

const fn sub(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

const fn inside(case: usize, corner: usize) -> bool {
    case & (1 << corner) != 0
}

const fn crossed(case: usize, edge: usize) -> bool {
    let edges = build_edges();
    inside(case, edges[edge][0]) != inside(case, edges[edge][1])
}

/// Links `p -> q` so the segment runs along `m x n_f`, with `m` the
/// in-face direction from inside to outside and `n_f` the face's outward
/// normal (the surface's boundary then runs counter-clockwise about its
/// outward normal).
const fn link(next: &mut [i8; 12], p: usize, q: usize, m: [i32; 3], normal: [i32; 3]) {
    let t = cross(m, normal);
    let along = dot(sub(mid2(q), mid2(p)), t);
    assert!(along != 0, "degenerate face segment");
    let (from, to) = if along > 0 { (p, q) } else { (q, p) };
    assert!(next[from] < 0, "edge leaves twice");
    next[from] = to as i8;
}

/// Whether two edges lie on one cube face.
const fn share_face(e1: usize, e2: usize) -> bool {
    let edges = build_edges();
    let corners = [edges[e1][0], edges[e1][1], edges[e2][0], edges[e2][1]];
    let mut axis = 0;
    while axis < 3 {
        let bit = (corners[0] >> axis) & 1;
        if (corners[1] >> axis) & 1 == bit
            && (corners[2] >> axis) & 1 == bit
            && (corners[3] >> axis) & 1 == bit
        {
            return true;
        }
        axis += 1;
    }
    false
}

/// A loop vertex to fan from whose chords (to every vertex but its two
/// neighbours) all cross the cube's interior. A chord between two
/// vertices on one face would lie on that face, where the neighbouring
/// cube can draw the same chord: the edge would then join four triangles.
/// Such vertex pairs only arise on a face the loop crosses twice.
const fn fan_apex(loop_edges: &[usize; 12], n: usize) -> usize {
    let mut apex = 0;
    while apex < n {
        let mut ok = true;
        let mut k = 2;
        while k + 1 < n {
            if share_face(loop_edges[apex], loop_edges[(apex + k) % n]) {
                ok = false;
            }
            k += 1;
        }
        if ok {
            return apex;
        }
        apex += 1;
    }
    panic!("no fan apex keeps the chords off the faces");
}

const fn build_table() -> CaseTable {
    let edges = build_edges();
    let mut table = CaseTable {
        edges: [[0; MAX_CASE_ENTRIES]; 256],
        len: [0; 256],
    };
    let mut case = 0;
    while case < 256 {
        let mut next = [-1i8; 12];
        let mut face = 0;
        while face < 6 {
            let axis = face / 2;
            let side = face % 2;
            let mut normal = [0i32; 3];
            normal[axis] = if side == 1 { 1 } else { -1 };
            // The face's corners and edges.
            let mut corners = [0usize; 4];
            let mut n = 0;
            let mut corner = 0;
            while corner < 8 {
                if (corner >> axis) & 1 == side {
                    corners[n] = corner;
                    n += 1;
                }
                corner += 1;
            }
            let mut face_edges = [0usize; 4];
            let mut n_edges = 0;
            let mut crossed_edges = [0usize; 4];
            let mut n_crossed = 0;
            let mut e = 0;
            while e < 12 {
                let a = edges[e][0];
                let b = edges[e][1];
                if (a >> axis) & 1 == side && (b >> axis) & 1 == side {
                    face_edges[n_edges] = e;
                    n_edges += 1;
                    if crossed(case, e) {
                        crossed_edges[n_crossed] = e;
                        n_crossed += 1;
                    }
                }
                e += 1;
            }
            assert!(n_edges == 4);
            if n_crossed == 2 {
                // m = outside centroid - inside centroid (scaled).
                let mut sum_in = [0i32; 3];
                let mut sum_out = [0i32; 3];
                let mut n_in = 0;
                let mut i = 0;
                while i < 4 {
                    let p = corner2(corners[i]);
                    if inside(case, corners[i]) {
                        sum_in = [sum_in[0] + p[0], sum_in[1] + p[1], sum_in[2] + p[2]];
                        n_in += 1;
                    } else {
                        sum_out = [sum_out[0] + p[0], sum_out[1] + p[1], sum_out[2] + p[2]];
                    }
                    i += 1;
                }
                let n_out = 4 - n_in;
                let m = [
                    sum_out[0] * n_in - sum_in[0] * n_out,
                    sum_out[1] * n_in - sum_in[1] * n_out,
                    sum_out[2] * n_in - sum_in[2] * n_out,
                ];
                link(&mut next, crossed_edges[0], crossed_edges[1], m, normal);
            } else if n_crossed == 4 {
                // Two diagonal inside corners: a segment around each.
                let mut i = 0;
                while i < 4 {
                    let c = corners[i];
                    if inside(case, c) {
                        let mut pair = [0usize; 2];
                        let mut k = 0;
                        let mut j = 0;
                        while j < 4 {
                            let fe = face_edges[j];
                            if edges[fe][0] == c || edges[fe][1] == c {
                                pair[k] = fe;
                                k += 1;
                            }
                            j += 1;
                        }
                        assert!(k == 2);
                        let away = sub(
                            [
                                mid2(pair[0])[0] + mid2(pair[1])[0],
                                mid2(pair[0])[1] + mid2(pair[1])[1],
                                mid2(pair[0])[2] + mid2(pair[1])[2],
                            ],
                            [2 * corner2(c)[0], 2 * corner2(c)[1], 2 * corner2(c)[2]],
                        );
                        link(&mut next, pair[0], pair[1], away, normal);
                    }
                    i += 1;
                }
            } else {
                assert!(n_crossed == 0);
            }
            face += 1;
        }
        // Follow the links into loops and fan each loop.
        let mut used = [false; 12];
        let mut len = 0usize;
        let mut start = 0;
        while start < 12 {
            if crossed(case, start) && !used[start] {
                let mut loop_edges = [0usize; 12];
                let mut n = 0;
                let mut e = start;
                while !used[e] {
                    used[e] = true;
                    loop_edges[n] = e;
                    n += 1;
                    assert!(next[e] >= 0, "edge without a successor");
                    e = next[e] as usize;
                }
                assert!(e == start, "open loop");
                assert!(n >= 3);
                let apex = fan_apex(&loop_edges, n);
                let mut i = 1;
                while i + 1 < n {
                    assert!(len + 3 <= MAX_CASE_ENTRIES);
                    table.edges[case][len] = loop_edges[apex] as u8;
                    table.edges[case][len + 1] = loop_edges[(apex + i) % n] as u8;
                    table.edges[case][len + 2] = loop_edges[(apex + i + 1) % n] as u8;
                    len += 3;
                    i += 1;
                }
            }
            start += 1;
        }
        table.len[case] = len as u8;
        case += 1;
    }
    table
}

/// Per case, its triangles' edges (see [`marching_cubes_table`]).
#[doc(hidden)]
pub type CaseEdges = [[u8; MAX_CASE_ENTRIES]; 256];

/// The case table as [`crate::MeshExtractor`] triangulates with it, for
/// another backend's form of the extraction: per case, the triangles' edges
/// (three per triangle) and their count; per edge, its lower corner and its
/// axis.
#[doc(hidden)]
pub fn marching_cubes_table() -> (&'static CaseEdges, &'static [u8; 256], [(usize, usize); 12]) {
    let mut edges = [(0, 0); 12];
    for (e, out) in edges.iter_mut().enumerate() {
        *out = (EDGE_CORNERS[e][0], EDGE_AXIS[e]);
    }
    (&TABLE.edges, &TABLE.len, edges)
}
