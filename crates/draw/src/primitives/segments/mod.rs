pub(crate) use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
pub(crate) fn point_f_to_i(point: PointF) -> PointI {
    PointI {
        x: point.x.round() as i32,
        y: point.y.round() as i32,
    }
}

pub(crate) fn frustum_edges(corners: &[PointI; 8]) -> impl Iterator<Item = (PointI, PointI)> + '_ {
    const EDGES: [(usize, usize); 12] = [
        (0, 1),
        (1, 2),
        (2, 3),
        (3, 0),
        (4, 5),
        (5, 6),
        (6, 7),
        (7, 4),
        (0, 4),
        (1, 5),
        (2, 6),
        (3, 7),
    ];
    EDGES
        .into_iter()
        .map(|(start, end)| (corners[start], corners[end]))
}
