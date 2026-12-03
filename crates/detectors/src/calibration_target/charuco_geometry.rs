//! Geometric consensus, marker-edge masking, and fisheye-safe local surface
//! prediction for [`super::charuco::CharucoDetector`].

use super::charuco::CharucoMarker;
use eidos_calibration::{
    CalibrationPointPair, PixelCoordinate, Point2, apply_homography, estimate_homography_normalized,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub(crate) struct MarkerCandidate {
    pub(crate) index: usize,
    pub(crate) marker: CharucoMarker,
    board_center: Point2,
    img_center: PixelCoordinate,
    sq_px: f64,
    jx: (f64, f64),
    jy: (f64, f64),
    det_j: f64,
}

impl MarkerCandidate {
    pub(crate) fn new(
        index: usize,
        id: u32,
        object: [Point2; 4],
        corners: [PixelCoordinate; 4],
        side_px: f64,
        square_size: f64,
        marker_size: f64,
    ) -> Self {
        let board_center = Point2 {
            x: 0.25 * (object[0].x + object[1].x + object[2].x + object[3].x),
            y: 0.25 * (object[0].y + object[1].y + object[2].y + object[3].y),
        };
        let img_center = PixelCoordinate {
            u: 0.25 * (corners[0].u + corners[1].u + corners[2].u + corners[3].u),
            v: 0.25 * (corners[0].v + corners[1].v + corners[2].v + corners[3].v),
        };
        let inv_2m = 0.5 / marker_size;
        let jx = (
            ((corners[1].u - corners[0].u) + (corners[2].u - corners[3].u)) * inv_2m,
            ((corners[1].v - corners[0].v) + (corners[2].v - corners[3].v)) * inv_2m,
        );
        let jy = (
            ((corners[3].u - corners[0].u) + (corners[2].u - corners[1].u)) * inv_2m,
            ((corners[3].v - corners[0].v) + (corners[2].v - corners[1].v)) * inv_2m,
        );
        let det_j = jx.0 * jy.1 - jx.1 * jy.0;
        let sq_px = side_px * square_size / marker_size;
        Self {
            index,
            marker: CharucoMarker { id, corners },
            board_center,
            img_center,
            sq_px,
            jx,
            jy,
            det_j,
        }
    }
}

/// Filters decoded markers to the largest pairwise-consistent consensus
/// component using midpoint-Jacobian (trapezoidal) prediction.
///
/// Drops isolated outlier or background false-decode markers without discarding
/// the board, while refusing mismatched board geometries when no strict
/// majority of distinct decoded markers agree or when a second coherent
/// multi-marker cluster disagrees.
pub(crate) fn filter_consistent_markers(
    candidates: Vec<MarkerCandidate>,
    square_size: f64,
    marker_consistency: f64,
) -> Option<Vec<(usize, CharucoMarker)>> {
    let n = candidates.len();
    if n == 0 {
        return None;
    }

    let mut distinct_indices: Vec<usize> = candidates.iter().map(|c| c.index).collect();
    distinct_indices.sort_unstable();
    distinct_indices.dedup();
    let distinct_decoded = distinct_indices.len();
    if distinct_decoded == 1 {
        let first = candidates.into_iter().next()?;
        return Some(vec![(first.index, first.marker)]);
    }

    let mut adj: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n];
    let mut nearest: Vec<(f64, usize)> = Vec::with_capacity(n);
    for i in 0..n {
        let ci = &candidates[i];
        if !ci.det_j.is_finite() || ci.det_j.abs() <= 1e-9 {
            continue;
        }
        nearest.clear();
        for j in 0..n {
            if candidates[j].index == ci.index {
                continue;
            }
            let dx = candidates[j].board_center.x - ci.board_center.x;
            let dy = candidates[j].board_center.y - ci.board_center.y;
            nearest.push(((dx * dx + dy * dy).sqrt() / square_size, j));
        }
        nearest.sort_by(|a, b| a.0.total_cmp(&b.0));

        // Test all immediate/2-hop neighbours (<= 2.6 squares) plus up to 4
        // nearest markers so sparse partial boards stay connected.
        for (rank, &(d_sq, j)) in nearest.iter().enumerate() {
            if d_sq > 2.6 && rank >= 4 {
                break;
            }
            let cj = &candidates[j];
            if !cj.det_j.is_finite() || ci.det_j * cj.det_j <= 0.0 {
                continue;
            }
            if let Some(err_sq) = trapezoidal_marker_error(ci, cj, d_sq, marker_consistency)
                && !adj[i].iter().any(|&(k, _)| k == j)
            {
                adj[i].push((j, err_sq));
                adj[j].push((i, err_sq));
            }
        }
    }

    let mut visited = vec![false; n];
    let mut best_kept: Vec<usize> = Vec::new();
    let mut best_err = f64::INFINITY;
    let mut second_best_len = 0usize;
    let mut stack: Vec<usize> = Vec::new();

    for start in 0..n {
        if visited[start] {
            continue;
        }
        visited[start] = true;
        stack.push(start);
        let mut comp = Vec::new();
        while let Some(u) = stack.pop() {
            comp.push(u);
            for &(v, _) in &adj[u] {
                if !visited[v] {
                    visited[v] = true;
                    stack.push(v);
                }
            }
        }

        // Deduplicate by board marker index inside this component.
        comp.sort_by(|&a, &b| {
            candidates[a]
                .index
                .cmp(&candidates[b].index)
                .then_with(|| adj[b].len().cmp(&adj[a].len()))
                .then_with(|| mean_edge_err(&adj[a]).total_cmp(&mean_edge_err(&adj[b])))
        });
        let mut unique_comp: Vec<usize> = Vec::with_capacity(comp.len());
        for node in comp {
            if unique_comp
                .last()
                .is_none_or(|&prev| candidates[prev].index != candidates[node].index)
            {
                unique_comp.push(node);
            }
        }
        let comp_err: f64 = unique_comp.iter().map(|&u| mean_edge_err(&adj[u])).sum();
        if unique_comp.len() > best_kept.len()
            || (unique_comp.len() == best_kept.len() && comp_err < best_err)
        {
            second_best_len = second_best_len.max(best_kept.len());
            best_kept = unique_comp;
            best_err = comp_err;
        } else {
            second_best_len = second_best_len.max(unique_comp.len());
        }
    }

    // Require at least 2 markers, a strict majority of distinct decoded markers,
    // and no second coherent multi-marker cluster (`second_best_len >= 2` is
    // the signature of a shifted/mismatched board layout such as Legacy vs
    // Standard or wrong column count, whereas isolated outlier markers are
    // singletons).
    if best_kept.len() < 2 || best_kept.len() * 2 <= distinct_decoded || second_best_len >= 2 {
        return None;
    }

    let mut out: Vec<(usize, CharucoMarker)> = best_kept
        .into_iter()
        .map(|i| (candidates[i].index, candidates[i].marker))
        .collect();
    out.sort_by_key(|(idx, _)| *idx);
    Some(out)
}

fn mean_edge_err(edges: &[(usize, f64)]) -> f64 {
    if edges.is_empty() {
        return f64::INFINITY;
    }
    edges.iter().map(|&(_, e)| e).sum::<f64>() / edges.len() as f64
}

/// Pairwise midpoint-Jacobian (trapezoidal) consistency check between markers
/// `a` and `b`. Returns `Some(err_sq)` when consistent, `None` otherwise.
fn trapezoidal_marker_error(
    a: &MarkerCandidate,
    b: &MarkerCandidate,
    d_sq: f64,
    marker_consistency: f64,
) -> Option<f64> {
    let min_sq = a.sq_px.min(b.sq_px);
    let max_sq = a.sq_px.max(b.sq_px);
    if min_sq <= 1e-6 {
        return None;
    }
    let max_ratio = 3.0 + 0.5 * (d_sq - 2.5).max(0.0);
    if max_sq / min_sq > max_ratio {
        return None;
    }

    let dx = b.board_center.x - a.board_center.x;
    let dy = b.board_center.y - a.board_center.y;
    let dpa = (a.jx.0 * dx + a.jy.0 * dy, a.jx.1 * dx + a.jy.1 * dy);
    let dpb = (b.jx.0 * dx + b.jy.0 * dy, b.jx.1 * dx + b.jy.1 * dy);
    let dp_pred = (0.5 * (dpa.0 + dpb.0), 0.5 * (dpa.1 + dpb.1));
    let dp_actual = (
        b.img_center.u - a.img_center.u,
        b.img_center.v - a.img_center.v,
    );

    if dp_actual.0 * dpa.0 + dp_actual.1 * dpa.1 <= 0.0
        || dp_actual.0 * dpb.0 + dp_actual.1 * dpb.1 <= 0.0
    {
        return None;
    }

    let local_sq = 0.5 * (a.sq_px + b.sq_px);
    let err_px = ((dp_actual.0 - dp_pred.0).powi(2) + (dp_actual.1 - dp_pred.1).powi(2)).sqrt();
    let err_sq = err_px / local_sq;
    let tol = marker_consistency * (1.0 + 0.15 * (d_sq - 1.5).max(0.0));
    (err_sq <= tol).then_some(err_sq)
}

/// Precomputed quad with expanded AABB and unit-normal half-planes for fast
/// marker-edge masking without per-pixel `sqrt`.
#[derive(Clone, Copy)]
pub(crate) struct PreparedQuad {
    min_x: f64,
    max_x: f64,
    min_y: f64,
    max_y: f64,
    edges: [(f64, f64, f64); 4],
}

impl PreparedQuad {
    pub(crate) fn new(quad: &[PixelCoordinate; 4], margin: f64) -> Self {
        let mut area = 0.0;
        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for i in 0..4 {
            let a = quad[i];
            let b = quad[(i + 1) % 4];
            area += a.u * b.v - b.u * a.v;
            min_x = min_x.min(a.u);
            max_x = max_x.max(a.u);
            min_y = min_y.min(a.v);
            max_y = max_y.max(a.v);
        }
        let sign = if area >= 0.0 { 1.0 } else { -1.0 };
        let mut edges = [(0.0, 0.0, 0.0); 4];
        for i in 0..4 {
            let a = quad[i];
            let b = quad[(i + 1) % 4];
            let (ex, ey) = (b.u - a.u, b.v - a.v);
            let inv_len = sign / (ex * ex + ey * ey).sqrt().max(1e-9);
            let nx = -ey * inv_len;
            let ny = ex * inv_len;
            let c = -(nx * a.u + ny * a.v) + margin;
            edges[i] = (nx, ny, c);
        }
        Self {
            min_x: min_x - margin,
            max_x: max_x + margin,
            min_y: min_y - margin,
            max_y: max_y + margin,
            edges,
        }
    }

    #[inline]
    pub(crate) fn overlaps_box(&self, x0: f64, x1: f64, y0: f64, y1: f64) -> bool {
        self.max_x >= x0 && self.min_x <= x1 && self.max_y >= y0 && self.min_y <= y1
    }

    #[inline]
    fn contains(&self, x: f64, y: f64) -> bool {
        if x < self.min_x || x > self.max_x || y < self.min_y || y > self.max_y {
            return false;
        }
        for &(nx, ny, c) in &self.edges {
            if nx * x + ny * y + c < 0.0 {
                return false;
            }
        }
        true
    }
}

#[inline]
pub(crate) fn near_any_prepared(quads: &[PreparedQuad], x: f64, y: f64) -> bool {
    quads.iter().any(|q| q.contains(x, y))
}

pub(crate) fn distance(a: PixelCoordinate, b: PixelCoordinate) -> f64 {
    ((a.u - b.u).powi(2) + (a.v - b.v).powi(2)).sqrt()
}

/// Mean of the four edge lengths of a quad, in pixels.
pub(crate) fn mean_side(corners: &[PixelCoordinate; 4]) -> f64 {
    let mut sum = 0.0;
    for i in 0..4 {
        let a = corners[i];
        let b = corners[(i + 1) % 4];
        sum += ((a.u - b.u).powi(2) + (a.v - b.v).powi(2)).sqrt();
    }
    sum * 0.25
}

/// Predicts the image of board point `object` (and optional local square size
/// in pixels) from the nearest known correspondences, optionally excluding
/// corner `exclude_id`. Uses a local weighted 2D quadratic surface when
/// well-conditioned so wide-angle fisheye barrel curvature is captured, falling
/// back to a local homography when fewer or degenerate neighbours are present.
pub(crate) fn predict_local(
    known: &[(Point2, PixelCoordinate, Option<usize>)],
    exclude_id: Option<usize>,
    object: Point2,
    neighbours: usize,
    square_size: f64,
    order: &mut Vec<(f64, usize)>,
    pairs: &mut Vec<CalibrationPointPair>,
) -> Option<(PixelCoordinate, Option<f64>)> {
    order.clear();
    for (i, (o, _, cid)) in known.iter().enumerate() {
        if exclude_id.is_some() && *cid == exclude_id {
            continue;
        }
        let dx = o.x - object.x;
        let dy = o.y - object.y;
        order.push((dx * dx + dy * dy, i));
    }
    let k = neighbours.max(4).min(order.len());
    if k < 4 {
        return None;
    }
    if k < order.len() {
        order.select_nth_unstable_by(k, |a, b| a.0.total_cmp(&b.0));
    }
    let chosen = &order[..k];

    if k >= 8
        && let Some((pred, local_sq)) = predict_quadratic(known, chosen, object, square_size)
    {
        return Some((pred, Some(local_sq)));
    }

    pairs.clear();
    pairs.extend(chosen.iter().map(|&(_, i)| CalibrationPointPair {
        object: known[i].0,
        image: Point2 {
            x: known[i].1.u,
            y: known[i].1.v,
        },
    }));
    let homography = estimate_homography_normalized(pairs)?;
    let image = apply_homography(homography, object)?;
    (image.x.is_finite() && image.y.is_finite()).then_some((
        PixelCoordinate {
            u: image.x,
            v: image.y,
        },
        None,
    ))
}

/// Fits a local inverse-distance-weighted 2D quadratic
/// `p(dx, dy) = c0 + c1 dx + c2 dy + c3 dx^2 + c4 dx dy + c5 dy^2` centered at
/// `object` (in board square units), returning `(p(0, 0), local_square_px)`.
fn predict_quadratic(
    known: &[(Point2, PixelCoordinate, Option<usize>)],
    chosen: &[(f64, usize)],
    object: Point2,
    square_size: f64,
) -> Option<(PixelCoordinate, f64)> {
    let inv_s = 1.0 / square_size;
    let mut m = [[0.0f64; 6]; 6];
    let mut bu = [0.0f64; 6];
    let mut bv = [0.0f64; 6];
    let mut total_w = 0.0f64;

    for &(_, idx) in chosen {
        let (o, p, _) = known[idx];
        let dx = (o.x - object.x) * inv_s;
        let dy = (o.y - object.y) * inv_s;
        let w = 1.0 / (dx * dx + dy * dy + 0.25);
        total_w += w;
        let phi = [1.0, dx, dy, dx * dx, dx * dy, dy * dy];
        for r in 0..6 {
            let wr = w * phi[r];
            bu[r] += wr * p.u;
            bv[r] += wr * p.v;
            for c in r..6 {
                m[r][c] += wr * phi[c];
            }
        }
    }
    m[3][3] += 1e-4;
    m[4][4] += 1e-4;
    m[5][5] += 1e-4;

    let mut l = [[0.0f64; 6]; 6];
    for i in 0..6 {
        for j in 0..=i {
            let mut sum = m[j][i];
            for k in 0..j {
                sum -= l[i][k] * l[j][k];
            }
            if i == j {
                if !sum.is_finite() || sum <= 1e-5 * m[i][i].max(1e-9) {
                    return None;
                }
                l[i][i] = sum.sqrt();
            } else {
                l[i][j] = sum / l[j][j];
            }
        }
    }

    let mut y = [0.0f64; 6];
    y[0] = 1.0 / l[0][0];
    for i in 1..6 {
        let mut sum = 0.0;
        for k in 0..i {
            sum -= l[i][k] * y[k];
        }
        y[i] = sum / l[i][i];
    }
    let leverage = y.iter().map(|v| v * v).sum::<f64>() * total_w;
    if !leverage.is_finite() || leverage > 12.0 {
        return None;
    }

    let cu = cholesky_solve(&l, &bu);
    let cv = cholesky_solve(&l, &bv);
    let u = cu[0];
    let v = cv[0];
    let local_sq = (cu[1] * cv[2] - cu[2] * cv[1]).abs().sqrt();
    if !(u.is_finite() && v.is_finite() && local_sq.is_finite() && local_sq > 1.0) {
        return None;
    }
    Some((PixelCoordinate { u, v }, local_sq))
}

fn cholesky_solve(l: &[[f64; 6]; 6], b: &[f64; 6]) -> [f64; 6] {
    let mut y = [0.0f64; 6];
    for i in 0..6 {
        let mut sum = b[i];
        for k in 0..i {
            sum -= l[i][k] * y[k];
        }
        y[i] = sum / l[i][i];
    }
    let mut x = [0.0f64; 6];
    for i in (0..6).rev() {
        let mut sum = y[i];
        for k in (i + 1)..6 {
            sum -= l[k][i] * x[k];
        }
        x[i] = sum / l[i][i];
    }
    x
}
