//! Sub-pixel corners for candidate quads found on a smaller pyramid level.
//!
//! [`crate::CandidateQuadFinder`] reports the contour vertices of the
//! foreground, which are the centres of its outermost pixels: the dark
//! region's true outline lies about half a pixel further out on every side.
//! Mapping those integer vertices to the full frame with
//! [`crate::scale_coord_between_levels`] (`x -> 2x` for a half-size level)
//! also shifts the quad by half a full-frame pixel, since a level pixel's
//! centre sits at `2x + 0.5`. On small markers the two together put the
//! corners about 1.5 px off, enough to sample bit cells of their neighbours.

use crate::{ArucoQuads, PointF, RefinedCorners, RefinedQuad};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// Outline offset [`rescale_quads_subpixel`] callers use by default: each
/// side of the quad is moved this far outward, in pixels of the level the
/// quads were found on, before mapping them to the full frame.
///
/// Half a pixel is the geometric distance from the outermost foreground
/// pixel centres to the region's boundary. It is the most accurate offset on
/// sharp markers; on blurred ones the adaptive threshold puts the mask
/// boundary further inside the luma edge, and decode recall is flat between
/// 0.5 and 1.0 (weak decodes are refined anyway, see
/// [`crate::QuadDecodePolicy::refine_weak`]).
pub const SUBPIXEL_QUAD_EDGE_OFFSET: f32 = 0.5;

/// Replaces `out` with `quads`, found on a `level_size` plane, as sub-pixel
/// corners on the `frame_size` frame (pixel centres at integer coordinates,
/// in the input corner order), marked as not refined.
///
/// Every side is moved `edge_offset` level pixels outward (see
/// [`SUBPIXEL_QUAD_EDGE_OFFSET`]) and neighbouring sides are intersected;
/// then a level coordinate `x` maps to `(x + 0.5) * scale - 0.5`. A side
/// shorter than a hundredth of a pixel, or two parallel neighbours, keep the
/// corner where it is. No heap allocation once `out.items` has grown to the
/// input count.
pub fn rescale_quads_subpixel(
    quads: &ArucoQuads,
    level_size: (usize, usize),
    frame_size: (usize, usize),
    edge_offset: f32,
    out: &mut RefinedCorners,
) {
    out.items.clear();
    out.items.reserve(quads.items.len());
    let scale_x = frame_size.0 as f32 / level_size.0.max(1) as f32;
    let scale_y = frame_size.1 as f32 / level_size.1.max(1) as f32;
    for quad in &quads.items {
        let corners = quad.corners.map(|point| PointF {
            x: point.x as f32,
            y: point.y as f32,
        });
        let grown = offset_outline(corners, edge_offset);
        out.items.push(RefinedQuad {
            corners: grown.map(|point| PointF {
                x: (point.x + 0.5) * scale_x - 0.5,
                y: (point.y + 0.5) * scale_y - 0.5,
            }),
            refined: false,
        });
    }
}

#[cold]
#[inline(never)]
fn inv4_fallback(v: [f32; 4]) -> [f32; 4] {
    [1.0 / v[0], 1.0 / v[1], 1.0 / v[2], 1.0 / v[3]]
}

#[cold]
#[inline(never)]
fn offset_outline_corners_fallback(
    corners: [PointF; 4],
    lines: [(PointF, PointF); 4],
    crosses: [f32; 4],
    valid: [bool; 4],
) -> [PointF; 4] {
    let mut grown = corners;
    for i in 0..4 {
        if !valid[i] {
            continue;
        }
        let (p, d) = lines[(i + 3) & 3];
        let (q, e) = lines[i];
        let t = ((q.x - p.x) * e.y - (q.y - p.y) * e.x) / crosses[i];
        grown[i] = PointF {
            x: d.x * t + p.x,
            y: d.y * t + p.y,
        };
    }
    grown
}

/// `corners` with every side moved `offset` outward (away from the inside
/// of the quad, whichever its winding).
pub(crate) fn offset_outline(corners: [PointF; 4], offset: f32) -> [PointF; 4] {
    if offset == 0.0 {
        return corners;
    }
    let twice_area: f32 = (0..4)
        .map(|i| {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            a.x * b.y - b.x * a.y
        })
        .sum();
    // In image coordinates (y down) a positive area is clockwise on screen,
    // and the outward normal of a side along `(dx, dy)` is `(dy, -dx)`.
    let sign = if twice_area >= 0.0 { offset } else { -offset };
    let mut diffs = [(0.0f32, 0.0f32); 4];
    let mut lengths = [0.0f32; 4];
    for i in 0..4 {
        let (a, b) = (corners[i], corners[(i + 1) & 3]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let length = (dx * dx + dy * dy).sqrt();
        if length.is_nan() || length <= 0.01 {
            return corners;
        }
        diffs[i] = (dx, dy);
        lengths[i] = length;
    }
    // Batch all 4 side reciprocals with Montgomery's trick (1 division instead of 4).
    let inv_lengths = {
        let p01 = lengths[0] * lengths[1];
        let p23 = lengths[2] * lengths[3];
        let prod = p01 * p23;
        if prod.is_finite() && prod > 1e-24 {
            let inv_all = 1.0 / prod;
            let inv01 = inv_all * p23;
            let inv23 = inv_all * p01;
            [
                inv01 * lengths[1],
                inv01 * lengths[0],
                inv23 * lengths[3],
                inv23 * lengths[2],
            ]
        } else {
            inv4_fallback(lengths)
        }
    };
    let mut lines = [(PointF::default(), PointF::default()); 4];
    for i in 0..4 {
        let a = corners[i];
        let (dx, dy) = diffs[i];
        let inv_length = inv_lengths[i];
        let dir = PointF {
            x: dx * inv_length,
            y: dy * inv_length,
        };
        lines[i] = (
            PointF {
                x: dir.y * sign + a.x,
                y: (-dir.x) * sign + a.y,
            },
            dir,
        );
    }
    let mut crosses = [0.0f32; 4];
    let mut valid = [false; 4];
    for i in 0..4 {
        let (_, d) = lines[(i + 3) & 3];
        let (_, e) = lines[i];
        let cross = d.x * e.y - d.y * e.x;
        crosses[i] = cross;
        valid[i] = cross.abs() >= 1e-4;
    }
    if valid[0] && valid[1] && valid[2] && valid[3] {
        // Common path: batch all 4 corner intersection reciprocals (1 division instead of 4).
        let p01 = crosses[0] * crosses[1];
        let p23 = crosses[2] * crosses[3];
        let prod = p01 * p23;
        if prod.is_finite() && prod.abs() > 1e-24 {
            let inv_all = 1.0 / prod;
            let inv01 = inv_all * p23;
            let inv23 = inv_all * p01;
            let inv_cross = [
                inv01 * crosses[1],
                inv01 * crosses[0],
                inv23 * crosses[3],
                inv23 * crosses[2],
            ];
            let mut grown = corners;
            for i in 0..4 {
                let (p, d) = lines[(i + 3) & 3];
                let (q, e) = lines[i];
                let t = ((q.x - p.x) * e.y - (q.y - p.y) * e.x) * inv_cross[i];
                grown[i] = PointF {
                    x: d.x * t + p.x,
                    y: d.y * t + p.y,
                };
            }
            return grown;
        }
    }
    offset_outline_corners_fallback(corners, lines, crosses, valid)
}
