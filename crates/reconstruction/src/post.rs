//! Mesh post-processing after marching cubes: smoothing that keeps the
//! surface's size, and filling of small holes.
//!
//! Marching cubes leaves stair steps where the voxel grid cuts a smooth
//! surface. Taubin smoothing (a shrinking step, then a slightly larger
//! inflating one, per iteration) removes them without the shrinkage a plain
//! Laplacian step causes. Boundary vertices of open meshes stay where they
//! are.

#[allow(unused_imports)]
use eidos_core::prelude::*;

use crate::cleanup::{compact_vertices, remove_small_components_labelled};
use crate::mesh::TriangleMesh;

/// Taubin smoothing parameters: a shrink factor `lambda` (positive) and an
/// inflate factor `mu` (negative, with `|mu| > lambda`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SmoothConfig {
    pub iterations: usize,
    pub lambda: f32,
    pub mu: f32,
}

impl Default for SmoothConfig {
    fn default() -> Self {
        Self {
            iterations: 0,
            lambda: 0.5,
            mu: -0.53,
        }
    }
}

/// Vertex neighbours in compressed rows, and which vertices lie on an open
/// boundary.
struct Graph {
    offsets: Vec<u32>,
    neighbours: Vec<u32>,
    boundary: Vec<bool>,
}

fn graph(mesh: &TriangleMesh) -> Graph {
    let n = mesh.positions.len();
    // Each undirected edge once per triangle, as (low, high).
    let mut edges: Vec<u64> = Vec::with_capacity(mesh.triangles.len() * 3);
    for t in &mesh.triangles {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            edges.push(u64::from(a.min(b)) << 32 | u64::from(a.max(b)));
        }
    }
    edges.sort_unstable();
    let mut boundary = vec![false; n];
    let mut pairs: Vec<(u32, u32)> = Vec::with_capacity(edges.len());
    let mut i = 0;
    while i < edges.len() {
        let mut j = i + 1;
        while j < edges.len() && edges[j] == edges[i] {
            j += 1;
        }
        let (a, b) = ((edges[i] >> 32) as u32, edges[i] as u32);
        if j - i == 1 {
            boundary[a as usize] = true;
            boundary[b as usize] = true;
        }
        pairs.push((a, b));
        pairs.push((b, a));
        i = j;
    }
    pairs.sort_unstable();
    pairs.dedup();
    let mut offsets = vec![0u32; n + 1];
    for &(a, _) in &pairs {
        offsets[a as usize + 1] += 1;
    }
    for v in 0..n {
        offsets[v + 1] += offsets[v];
    }
    let neighbours = pairs.iter().map(|&(_, b)| b).collect();
    Graph {
        offsets,
        neighbours,
        boundary,
    }
}

/// One Laplacian step of `factor` (signed) on the interior vertices of
/// `from`, written to `to`.
fn laplacian_step(graph: &Graph, from: &[[f32; 3]], to: &mut [[f32; 3]], factor: f32) {
    for (v, out) in to.iter_mut().enumerate() {
        let (lo, hi) = (graph.offsets[v] as usize, graph.offsets[v + 1] as usize);
        let p = from[v];
        if graph.boundary[v] || lo == hi {
            *out = p;
            continue;
        }
        let mut mean = [0.0f32; 3];
        for &u in &graph.neighbours[lo..hi] {
            let q = from[u as usize];
            mean[0] += q[0];
            mean[1] += q[1];
            mean[2] += q[2];
        }
        let inv = 1.0 / (hi - lo) as f32;
        *out = [0, 1, 2].map(|k| p[k] + factor * (mean[k] * inv - p[k]));
    }
}

/// Taubin smoothing of the vertex positions, `config.iterations` times (each
/// iteration is a shrink step and an inflate step). Normals and grey stay as
/// they are.
pub fn taubin_smooth(mesh: &mut TriangleMesh, config: &SmoothConfig) {
    if config.iterations == 0 || mesh.positions.is_empty() {
        return;
    }
    let graph = graph(mesh);
    let mut scratch = vec![[0.0f32; 3]; mesh.positions.len()];
    for _ in 0..config.iterations {
        laplacian_step(&graph, &mesh.positions, &mut scratch, config.lambda);
        laplacian_step(&graph, &scratch, &mut mesh.positions, config.mu);
    }
}

/// What [`fill_small_holes`] found and filled.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FillReport {
    /// Boundary loops in the mesh.
    pub loops: usize,
    /// Loops of at most the limit that were filled.
    pub filled: usize,
    /// Triangles added.
    pub triangles: usize,
}

/// Fills every boundary loop of at most `max_edges` edges with a fan around
/// a new vertex at the loop's centroid (its normal and grey are the loop's
/// means). Larger loops stay open.
pub fn fill_small_holes(mesh: &mut TriangleMesh, max_edges: usize) -> FillReport {
    let mut report = FillReport::default();
    // Directed edges of the triangles, and those whose reverse is missing.
    let mut directed: Vec<u64> = Vec::with_capacity(mesh.triangles.len() * 3);
    for t in &mesh.triangles {
        for k in 0..3 {
            directed.push(u64::from(t[k]) << 32 | u64::from(t[(k + 1) % 3]));
        }
    }
    directed.sort_unstable();
    let mut next: Vec<(u32, u32)> = Vec::new();
    for &key in &directed {
        let (u, v) = ((key >> 32) as u32, key as u32);
        let reverse = u64::from(v) << 32 | u64::from(u);
        if directed.binary_search(&reverse).is_err() {
            next.push((u, v));
        }
    }
    if next.is_empty() {
        return report;
    }
    next.sort_unstable();
    // The successor of each boundary vertex (the first, where several meet).
    let vertices = mesh.positions.len();
    let mut successor = vec![u32::MAX; vertices];
    for &(u, v) in &next {
        if successor[u as usize] == u32::MAX {
            successor[u as usize] = v;
        }
    }
    let grey = mesh.grey.len() == mesh.positions.len();
    let mut visited = vec![false; vertices];
    let mut loop_vertices: Vec<u32> = Vec::new();
    for &(start, _) in &next {
        if visited[start as usize] {
            continue;
        }
        loop_vertices.clear();
        let mut v = start;
        // Walk the loop; a broken chain (a vertex with no successor) ends it.
        while !visited[v as usize] {
            visited[v as usize] = true;
            loop_vertices.push(v);
            let w = successor[v as usize];
            if w == u32::MAX {
                break;
            }
            v = w;
            if v == start {
                break;
            }
        }
        if v != start || loop_vertices.len() < 3 {
            continue;
        }
        report.loops += 1;
        if loop_vertices.len() > max_edges {
            continue;
        }
        let n = loop_vertices.len() as f32;
        let (mut centre, mut normal, mut sum_grey) = ([0.0f32; 3], [0.0f32; 3], 0.0f32);
        for &u in &loop_vertices {
            let p = mesh.positions[u as usize];
            let m = mesh
                .normals
                .get(u as usize)
                .copied()
                .unwrap_or([0.0, 0.0, 1.0]);
            for k in 0..3 {
                centre[k] += p[k] / n;
                normal[k] += m[k];
            }
            if grey {
                sum_grey += f32::from(mesh.grey[u as usize]);
            }
        }
        let length = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
        let normal = if length > 1e-12 {
            normal.map(|c| c / length)
        } else {
            [0.0, 0.0, 1.0]
        };
        let c = mesh.positions.len() as u32;
        mesh.positions.push(centre);
        mesh.normals.push(normal);
        if grey {
            mesh.grey
                .push((sum_grey / n).round().clamp(0.0, 255.0) as u8);
        }
        let m = loop_vertices.len();
        for i in 0..m {
            let (u, w) = (loop_vertices[i], loop_vertices[(i + 1) % m]);
            // The boundary edge u -> w gets the reverse triangle.
            mesh.triangles.push([w, u, c]);
        }
        report.filled += 1;
        report.triangles += m;
    }
    report
}

/// Drops the triangles that repeat a surface of a later submap. Submaps
/// are meshed one volume at a time, so where two submaps see the same wall
/// their surfaces lie a little apart, a double wall. `submap[v]` is the
/// submap of vertex `v` (its index in the order the submaps were built). A
/// triangle goes when each of its vertices has a vertex of a later submap
/// within `radius`, whose normal has a cosine of at least `min_cos` with its
/// own; the later surface stays. Vertices no triangle names are dropped, and
/// `submap` follows them. Returns the triangles removed.
pub fn remove_duplicate_surfaces(
    mesh: &mut TriangleMesh,
    submap: &mut Vec<u32>,
    radius: f32,
    min_cos: f32,
) -> usize {
    if mesh.positions.is_empty() || submap.len() != mesh.positions.len() {
        return 0;
    }
    let cell = |p: [f32; 3]| p.map(|c| (c / radius).floor() as i32);
    // Vertices by cell, sorted, so a cell's vertices are one run.
    let mut cells: Vec<([i32; 3], u32)> = mesh
        .positions
        .iter()
        .enumerate()
        .map(|(v, &p)| (cell(p), v as u32))
        .collect();
    cells.sort_unstable();
    let r2 = radius * radius;
    let positions = &mesh.positions;
    let normals = &mesh.normals;
    let same_side = normals.len() == positions.len();
    let has_later = |v: u32, than: u32| {
        let p = positions[v as usize];
        let c = cell(p);
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let key = [c[0] + dx, c[1] + dy, c[2] + dz];
                    let mut i = cells.partition_point(|e| e.0 < key);
                    while i < cells.len() && cells[i].0 == key {
                        let u = cells[i].1;
                        i += 1;
                        if submap[u as usize] <= than {
                            continue;
                        }
                        let q = positions[u as usize];
                        let d2 = (p[0] - q[0]) * (p[0] - q[0])
                            + (p[1] - q[1]) * (p[1] - q[1])
                            + (p[2] - q[2]) * (p[2] - q[2]);
                        // A double wall faces the same way; a surface that only
                        // touches the vertex at an angle is not a copy.
                        let facing = !same_side || {
                            let (a, b) = (normals[v as usize], normals[u as usize]);
                            a[0] * b[0] + a[1] * b[1] + a[2] * b[2] >= min_cos
                        };
                        if d2 <= r2 && facing {
                            return true;
                        }
                    }
                }
            }
        }
        false
    };
    let before = mesh.triangles.len();
    let kept: Vec<[u32; 3]> = mesh
        .triangles
        .iter()
        .filter(|t| {
            let s = submap[t[0] as usize];
            !t.iter().all(|&v| has_later(v, s))
        })
        .copied()
        .collect();
    let removed = before - kept.len();
    mesh.triangles = kept;
    if removed > 0 {
        let old = compact_vertices(mesh);
        *submap = old.iter().map(|&v| submap[v as usize]).collect();
    }
    removed
}

/// Planar regions: large connected patches of near-parallel triangles, whose
/// vertices are pulled onto the patch's plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanarConfig {
    /// Triangles join a region while their normal's cosine with the seed
    /// triangle's is at least this.
    pub min_cos: f32,
    /// Vertices closer than this to the plane (metres) are pulled onto it.
    pub tolerance: f32,
    /// Regions of fewer triangles are left as they are.
    pub min_triangles: usize,
}

impl Default for PlanarConfig {
    fn default() -> Self {
        Self {
            min_cos: 0.95,
            tolerance: 0.02,
            min_triangles: 200,
        }
    }
}

/// What [`flatten_planar_regions`] did.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlanarReport {
    /// Regions of at least `min_triangles` triangles.
    pub regions: usize,
    /// Vertices pulled onto their region's plane.
    pub snapped: usize,
}

/// Finds the planar regions of the mesh by region growing over shared edges
/// and pulls each region's own vertices (those whose triangles all belong to
/// it) onto the region's plane, where they lie within `tolerance` of it. The
/// plane's normal is the area-weighted mean of the region's normals, and its
/// offset the median of the vertices' distances along it.
pub fn flatten_planar_regions(mesh: &mut TriangleMesh, config: &PlanarConfig) -> PlanarReport {
    let mut report = PlanarReport::default();
    let tris = mesh.triangles.len();
    if tris == 0 {
        return report;
    }
    let p = &mesh.positions;
    // Unit normals (degenerate triangles get none) and area-weighted ones.
    let mut area_normal = vec![[0.0f32; 3]; tris];
    for (i, t) in mesh.triangles.iter().enumerate() {
        let (a, b, c) = (p[t[0] as usize], p[t[1] as usize], p[t[2] as usize]);
        let (u, v) = (
            [0, 1, 2].map(|k| b[k] - a[k]),
            [0, 1, 2].map(|k| c[k] - a[k]),
        );
        area_normal[i] = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
    }
    // Triangles sharing an edge, as a compressed adjacency.
    let mut edges: Vec<(u64, u32)> = Vec::with_capacity(tris * 3);
    for (i, t) in mesh.triangles.iter().enumerate() {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            edges.push((u64::from(a.min(b)) << 32 | u64::from(a.max(b)), i as u32));
        }
    }
    edges.sort_unstable();
    let mut links: Vec<(u32, u32)> = Vec::with_capacity(edges.len());
    let mut i = 0;
    while i < edges.len() {
        let mut j = i + 1;
        while j < edges.len() && edges[j].0 == edges[i].0 {
            j += 1;
        }
        if j - i == 2 {
            let (x, y) = (edges[i].1, edges[i + 1].1);
            links.push((x, y));
            links.push((y, x));
        }
        i = j;
    }
    links.sort_unstable();
    let mut offsets = vec![0u32; tris + 1];
    for &(x, _) in &links {
        offsets[x as usize + 1] += 1;
    }
    for k in 0..tris {
        offsets[k + 1] += offsets[k];
    }
    let neighbours: Vec<u32> = links.iter().map(|&(_, y)| y).collect();
    // Region growing: each triangle gets the region it is first reached in.
    const NONE: u32 = u32::MAX;
    let mut region = vec![NONE; tris];
    let mut stack: Vec<u32> = Vec::new();
    let mut members: Vec<u32> = Vec::new();
    let mut regions: Vec<(u32, usize, [f32; 3])> = Vec::new();
    for seed in 0..tris {
        if region[seed] != NONE {
            continue;
        }
        let an = area_normal[seed];
        let len = (an[0] * an[0] + an[1] * an[1] + an[2] * an[2]).sqrt();
        let id = regions.len() as u32;
        region[seed] = id;
        stack.clear();
        stack.push(seed as u32);
        members.clear();
        let mut sum = [0.0f32; 3];
        while let Some(t) = stack.pop() {
            members.push(t);
            let n = area_normal[t as usize];
            sum = [sum[0] + n[0], sum[1] + n[1], sum[2] + n[2]];
            let nl = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            for &u in &neighbours[offsets[t as usize] as usize..offsets[t as usize + 1] as usize] {
                if region[u as usize] != NONE {
                    continue;
                }
                let m = area_normal[u as usize];
                let ml = (m[0] * m[0] + m[1] * m[1] + m[2] * m[2]).sqrt();
                if len > 0.0 && ml > 0.0 && nl > 0.0 {
                    let cos = (an[0] * m[0] + an[1] * m[1] + an[2] * m[2]) / (len * ml);
                    if cos < config.min_cos {
                        continue;
                    }
                }
                region[u as usize] = id;
                stack.push(u);
            }
        }
        regions.push((id, members.len(), sum));
    }
    // Vertices: the region of their triangles, if they all share one.
    let vertices = mesh.positions.len();
    let mut owner = vec![NONE; vertices];
    for (i, t) in mesh.triangles.iter().enumerate() {
        for &v in t {
            let o = &mut owner[v as usize];
            if *o == NONE {
                *o = region[i];
            } else if *o != region[i] {
                *o = NONE - 1;
            }
        }
    }
    // Each large region: its plane, then its own vertices.
    let mut region_vertices: Vec<Vec<u32>> = vec![Vec::new(); regions.len()];
    for (v, &o) in owner.iter().enumerate() {
        if o < NONE - 1 {
            region_vertices[o as usize].push(v as u32);
        }
    }
    for &(id, count, sum) in &regions {
        if count < config.min_triangles {
            continue;
        }
        let len = (sum[0] * sum[0] + sum[1] * sum[1] + sum[2] * sum[2]).sqrt();
        if len <= 0.0 {
            continue;
        }
        let n = sum.map(|c| c / len);
        let own = &region_vertices[id as usize];
        if own.is_empty() {
            continue;
        }
        let mut d: Vec<f32> = own
            .iter()
            .map(|&v| {
                let q = mesh.positions[v as usize];
                q[0] * n[0] + q[1] * n[1] + q[2] * n[2]
            })
            .collect();
        let mid = d.len() / 2;
        let (_, median, _) = d.select_nth_unstable_by(mid, f32::total_cmp);
        let offset = *median;
        report.regions += 1;
        for &v in own {
            let q = &mut mesh.positions[v as usize];
            let dist = q[0] * n[0] + q[1] * n[1] + q[2] * n[2] - offset;
            if dist.abs() <= config.tolerance && dist != 0.0 {
                for k in 0..3 {
                    q[k] -= dist * n[k];
                }
                report.snapped += 1;
            }
        }
    }
    report
}

/// The post-processing steps of [`post_process`], each off by its zero value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PostConfig {
    /// Duplicate-surface radius in voxels (0: off), and the normal cosine it needs.
    pub duplicate_voxels: f32,
    pub duplicate_cos: f32,
    /// Connected pieces of fewer triangles go (0: keep all).
    pub min_component: usize,
    /// Planar regions flattened (`None`: off).
    pub planar: Option<PlanarConfig>,
    /// Taubin iterations (0: off).
    pub smooth: SmoothConfig,
    /// Boundary loops of at most this many edges are filled (0: off).
    pub fill_edges: usize,
}

impl Default for PostConfig {
    fn default() -> Self {
        Self {
            duplicate_voxels: 0.0,
            duplicate_cos: 0.5,
            min_component: 30,
            planar: None,
            smooth: SmoothConfig::default(),
            fill_edges: 0,
        }
    }
}

/// What [`post_process`] did.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PostReport {
    pub duplicate_triangles: usize,
    pub component_triangles: usize,
    pub planar: PlanarReport,
    pub fill: FillReport,
}

/// Runs the enabled steps in this order: duplicate surfaces, small pieces,
/// planar flattening, smoothing, hole filling. Filling comes last so that
/// it does not close the fragments cleanup removes. `submap` (one per vertex,
/// or empty) is the submap of each vertex and follows the vertices kept;
/// `voxel` is the voxel size the radii are in.
pub fn post_process(
    mesh: &mut TriangleMesh,
    submap: &mut Vec<u32>,
    voxel: f32,
    config: &PostConfig,
) -> PostReport {
    let mut report = PostReport::default();
    if config.duplicate_voxels > 0.0 {
        report.duplicate_triangles = remove_duplicate_surfaces(
            mesh,
            submap,
            config.duplicate_voxels * voxel,
            config.duplicate_cos,
        );
    }
    if config.min_component > 0 {
        report.component_triangles =
            remove_small_components_labelled(mesh, config.min_component, submap);
    }
    if let Some(planar) = &config.planar {
        report.planar = flatten_planar_regions(mesh, planar);
    }
    taubin_smooth(mesh, &config.smooth);
    if config.fill_edges > 0 {
        report.fill = fill_small_holes(mesh, config.fill_edges);
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A square of two triangles with a hole in the middle that is a quad
    /// of a closed box side: four triangles around the open top.
    fn open_pyramid() -> TriangleMesh {
        // Four sides of a pyramid, the base left open.
        TriangleMesh {
            positions: vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0],
                [0.5, 0.5, 1.0],
            ],
            normals: vec![[0.0, 0.0, 1.0]; 5],
            grey: Vec::new(),
            triangles: vec![[0, 4, 1], [1, 4, 2], [2, 4, 3], [3, 4, 0]],
        }
    }

    #[test]
    fn fills_a_small_loop_and_keeps_a_large_one_open() {
        let mut mesh = open_pyramid();
        let report = fill_small_holes(&mut mesh, 8);
        assert_eq!(report.loops, 1);
        assert_eq!(report.filled, 1);
        assert_eq!(mesh.triangles.len(), 8);
        assert_eq!(mesh.positions.len(), 6);
        let mut tight = open_pyramid();
        let report = fill_small_holes(&mut tight, 3);
        assert_eq!(report.loops, 1);
        assert_eq!(report.filled, 0);
        assert_eq!(tight.triangles.len(), 4);
    }

    /// An `n` by `n` grid of triangles on the plane z = 0.1 x + 0.01 y
    /// (vertices pushed off it by `bump` in z, alternately), with the
    /// boundary as it is.
    fn wavy_grid(n: usize, bump: f32) -> TriangleMesh {
        let mut mesh = TriangleMesh::default();
        for j in 0..=n {
            for i in 0..=n {
                let (x, y) = (i as f32 * 0.1, j as f32 * 0.1);
                let z = 0.1 * x + 0.01 * y + if (i + j) % 2 == 0 { bump } else { 0.0 };
                mesh.positions.push([x, y, z]);
                mesh.normals.push([0.0, 0.0, 1.0]);
            }
        }
        let v = |i: usize, j: usize| (j * (n + 1) + i) as u32;
        for j in 0..n {
            for i in 0..n {
                mesh.triangles.push([v(i, j), v(i + 1, j), v(i + 1, j + 1)]);
                mesh.triangles.push([v(i, j), v(i + 1, j + 1), v(i, j + 1)]);
            }
        }
        mesh
    }

    #[test]
    fn flattens_a_planar_patch_onto_its_plane() {
        let mut mesh = wavy_grid(12, 0.004);
        let config = PlanarConfig {
            min_cos: 0.9,
            tolerance: 0.01,
            min_triangles: 100,
        };
        let report = flatten_planar_regions(&mut mesh, &config);
        assert_eq!(report.regions, 1);
        assert!(report.snapped > 100, "snapped {}", report.snapped);
        // Interior vertices share one plane (the median of the bumped and
        // flat levels); boundary ones stay where they were.
        let offsets: Vec<f32> = (1..12)
            .flat_map(|j| (1..12).map(move |i| (i, j)))
            .map(|(i, j)| {
                let p = mesh.positions[j * 13 + i];
                p[2] - (0.1 * p[0] + 0.01 * p[1])
            })
            .collect();
        let (lo, hi) = offsets
            .iter()
            .fold((f32::MAX, f32::MIN), |(lo, hi), &o| (lo.min(o), hi.max(o)));
        assert!(hi - lo < 1e-4, "interior spread {}", hi - lo);
    }

    #[test]
    fn smoothing_keeps_boundary_vertices_fixed() {
        let mut mesh = open_pyramid();
        let before = mesh.positions.clone();
        taubin_smooth(
            &mut mesh,
            &SmoothConfig {
                iterations: 5,
                ..SmoothConfig::default()
            },
        );
        for v in 0..4 {
            assert_eq!(mesh.positions[v], before[v]);
        }
        assert_ne!(mesh.positions[4], before[4]);
    }
}
