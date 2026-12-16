//! Mesh cleanup after extraction: small floating pieces go.
//!
//! Multi-view depth leaves specks of surface where a few noisy views agree
//! on a point in free space. Those pieces share no vertex with the main
//! surface, so they are connected components of the triangle graph with few
//! triangles, and dropping them costs nothing where the surface is real.

#[allow(unused_imports)]
use eidos_core::prelude::*;

use crate::mesh::TriangleMesh;

/// Removes every connected component (triangles linked through shared
/// vertices) of fewer than `min_triangles` triangles, then the vertices no
/// triangle names. Returns the number of triangles removed.
pub fn remove_small_components(mesh: &mut TriangleMesh, min_triangles: usize) -> usize {
    remove_small_components_labelled(mesh, min_triangles, &mut Vec::new())
}

/// As [`remove_small_components`], and `labels` (one per vertex, when it has
/// that many) follows the vertices that are kept.
pub(crate) fn remove_small_components_labelled(
    mesh: &mut TriangleMesh,
    min_triangles: usize,
    labels: &mut Vec<u32>,
) -> usize {
    let vertices = mesh.positions.len();
    let mut parent: Vec<u32> = (0..vertices as u32).collect();
    for t in &mesh.triangles {
        let a = find(&mut parent, t[0]);
        let b = find(&mut parent, t[1]);
        let c = find(&mut parent, t[2]);
        parent[b as usize] = a;
        parent[c as usize] = a;
    }
    let mut size = vec![0usize; vertices];
    for t in &mesh.triangles {
        size[find(&mut parent, t[0]) as usize] += 1;
    }
    let before = mesh.triangles.len();
    mesh.triangles
        .retain(|t| size[find(&mut parent, t[0]) as usize] >= min_triangles);
    let removed = before - mesh.triangles.len();
    if removed > 0 {
        let kept = compact_vertices(mesh);
        if labels.len() == vertices {
            *labels = kept.iter().map(|&v| labels[v as usize]).collect();
        }
    }
    removed
}

/// Root of `v` with path halving.
fn find(parent: &mut [u32], mut v: u32) -> u32 {
    while parent[v as usize] != v {
        let up = parent[parent[v as usize] as usize];
        parent[v as usize] = up;
        v = up;
    }
    v
}

/// Drops the vertices no triangle names and renumbers the rest in order.
/// Returns the old index of each kept vertex, in its new order.
pub(crate) fn compact_vertices(mesh: &mut TriangleMesh) -> Vec<u32> {
    let mut used = vec![u32::MAX; mesh.positions.len()];
    for t in &mesh.triangles {
        for &v in t {
            used[v as usize] = 0;
        }
    }
    let grey = mesh.grey.len() == mesh.positions.len();
    let normals = mesh.normals.len() == mesh.positions.len();
    let mut next = 0u32;
    let mut kept = Vec::with_capacity(mesh.positions.len());
    for (old, slot) in used.iter_mut().enumerate() {
        if *slot == u32::MAX {
            continue;
        }
        *slot = next;
        kept.push(old as u32);
        mesh.positions[next as usize] = mesh.positions[old];
        if normals {
            mesh.normals[next as usize] = mesh.normals[old];
        }
        if grey {
            mesh.grey[next as usize] = mesh.grey[old];
        }
        next += 1;
    }
    mesh.positions.truncate(next as usize);
    if normals {
        mesh.normals.truncate(next as usize);
    }
    if grey {
        mesh.grey.truncate(next as usize);
    }
    for t in &mut mesh.triangles {
        for v in t.iter_mut() {
            *v = used[*v as usize];
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_small_pieces_and_renumbers() {
        let mut mesh = TriangleMesh::default();
        for i in 0..7 {
            mesh.positions.push([i as f32, 0.0, 0.0]);
            mesh.normals.push([0.0, 0.0, 1.0]);
        }
        // A speck on vertices 0-2 and a two-triangle piece on 3-6.
        mesh.triangles.push([0, 1, 2]);
        mesh.triangles.extend([[3, 4, 5], [4, 6, 5]]);
        let removed = remove_small_components(&mut mesh, 2);
        assert_eq!(removed, 1);
        assert_eq!(mesh.triangles, vec![[0, 1, 2], [1, 3, 2]]);
        assert_eq!(mesh.positions.len(), 4);
        assert_eq!(mesh.normals.len(), 4);
        assert_eq!(mesh.positions[0][0], 3.0);
    }
}
