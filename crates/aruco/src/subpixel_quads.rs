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
    let mut lines = [(PointF::default(), PointF::default()); 4];
    for (i, line) in lines.iter_mut().enumerate() {
        let (a, b) = (corners[i], corners[(i + 1) % 4]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let length = (dx * dx + dy * dy).sqrt();
        if length.is_nan() || length <= 0.01 {
            return corners;
        }
        let inv_length = 1.0 / length;
        let dir = PointF {
            x: dx * inv_length,
            y: dy * inv_length,
        };
        *line = (
            PointF {
                x: dir.y * sign + a.x,
                y: (-dir.x) * sign + a.y,
            },
            dir,
        );
    }
    let mut grown = corners;
    for (i, corner) in grown.iter_mut().enumerate() {
        let (p, d) = lines[(i + 3) % 4];
        let (q, e) = lines[i];
        let cross = d.x * e.y - d.y * e.x;
        if cross.abs() < 1e-4 {
            continue;
        }
        let t = ((q.x - p.x) * e.y - (q.y - p.y) * e.x) / cross;
        *corner = PointF {
            x: d.x * t + p.x,
            y: d.y * t + p.y,
        };
    }
    grown
}
