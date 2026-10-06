//! The corner convention of decoded markers.
//!
//! Every detection the staged pipeline reports lists its corners in **marker
//! order**, the ArUco/AprilTag (and OpenCV) convention:
//!
//! - corner 0 is the marker's own top-left corner (the top-left cell of the
//!   code as the dictionary draws it), whatever the marker's rotation in the
//!   image;
//! - corners 1, 2 and 3 follow clockwise as the marker is seen on screen
//!   (image `y` pointing down): top-right, bottom-right, bottom-left.
//!
//! Candidate quads start at whichever corner the contour reached first and
//! may come in either winding. The decoder makes them clockwise
//! ([`clockwise_corners`]) before it samples the bit grid, decodes, and then
//! applies the decoded rotation once ([`marker_order`]), so the integer
//! quad, the sub-pixel corners, the corners refined from them and any pose
//! estimated from them all start at the same physical corner from frame to
//! frame. A detection's `rotation` is defined relative to its own reported
//! corners; for decoder outputs it is therefore always 0.

use crate::{ArucoDetection2d, ArucoQuad, DecodedMarker, PointF};

/// `corners` reordered to start at the marker's own first corner, given the
/// rotation a decode of the grid sampled at `corners` reported: marker
/// corner `i` is `corners[(i + 4 - rotation) % 4]`. Expects the clockwise
/// winding of [`clockwise_corners`].
#[inline]
pub fn marker_order<T: Copy>(corners: [T; 4], rotation: u8) -> [T; 4] {
    let shift = (4 - usize::from(rotation & 3)) & 3;
    [
        corners[shift],
        corners[(shift + 1) & 3],
        corners[(shift + 2) & 3],
        corners[(shift + 3) & 3],
    ]
}

/// Twice the signed area of the quad in image coordinates: positive when the
/// corners run clockwise on screen (`y` down), negative when they run
/// counter-clockwise.
#[inline]
pub fn quad_signed_area2(corners: [PointF; 4]) -> f32 {
    let mut area = 0.0f32;
    for i in 0..4 {
        let (a, b) = (corners[i], corners[(i + 1) & 3]);
        area += a.x * b.y - b.x * a.y;
    }
    area
}

/// Whether `corners` run counter-clockwise on screen, the winding the
/// decoder reverses before sampling.
#[inline]
pub(crate) fn is_counter_clockwise(corners: [PointF; 4]) -> bool {
    quad_signed_area2(corners) < 0.0
}

/// The same quad in the other winding, starting at the same corner.
#[inline]
pub(crate) fn reverse_winding<T: Copy>(corners: [T; 4]) -> [T; 4] {
    [corners[0], corners[3], corners[2], corners[1]]
}

/// `corners` in clockwise winding on screen (`y` down), starting at the
/// same corner: counter-clockwise quads are reversed, the others (including
/// degenerate ones of zero area) are returned unchanged. A marker's bit grid
/// read along counter-clockwise corners is its mirror image, which the
/// dictionary does not hold, so the decoder applies this first.
#[inline]
pub fn clockwise_corners(corners: [PointF; 4]) -> [PointF; 4] {
    if is_counter_clockwise(corners) {
        reverse_winding(corners)
    } else {
        corners
    }
}

/// [`clockwise_corners`] for an integer quad.
#[inline]
pub fn clockwise_quad(quad: ArucoQuad) -> ArucoQuad {
    let corners = quad.corners.map(|point| PointF {
        x: point.x as f32,
        y: point.y as f32,
    });
    if is_counter_clockwise(corners) {
        ArucoQuad {
            corners: reverse_winding(quad.corners),
        }
    } else {
        quad
    }
}

/// The detection reported for a decode of the grid sampled along `quad`:
/// the quad in marker order and the rotation relative to it, 0. The one
/// place the decoders apply the decoded rotation; sub-pixel corners go
/// through [`marker_order`] with the same `decoded.rotation`.
#[inline]
pub(crate) fn marker_detection(decoded: DecodedMarker, quad: ArucoQuad) -> ArucoDetection2d {
    ArucoDetection2d {
        id: decoded.id,
        rotation: 0,
        hamming_distance: decoded.hamming_distance,
        quad: ArucoQuad {
            corners: marker_order(quad.corners, decoded.rotation),
        },
    }
}
