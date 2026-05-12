pub(crate) use super::*;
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

pub(crate) fn primitive_segments(primitive: &DrawPrimitive) -> Vec<(PointI, PointI, Rgba8)> {
    match primitive {
        DrawPrimitive::Line { start, end, color }
        | DrawPrimitive::Arrow {
            start, end, color, ..
        } => vec![(*start, *end, *color)],
        DrawPrimitive::Track {
            previous,
            current,
            color,
            ..
        } => vec![(*previous, *current, *color)],
        DrawPrimitive::Vector {
            start,
            dx,
            dy,
            color,
            ..
        } => vec![(
            *start,
            PointI {
                x: start.x.saturating_add(*dx),
                y: start.y.saturating_add(*dy),
            },
            *color,
        )],
        DrawPrimitive::Crosshair { center, arm, color } => {
            let arm = *arm as i32;
            vec![
                (
                    PointI {
                        x: center.x - arm,
                        y: center.y,
                    },
                    PointI {
                        x: center.x + arm,
                        y: center.y,
                    },
                    *color,
                ),
                (
                    PointI {
                        x: center.x,
                        y: center.y - arm,
                    },
                    PointI {
                        x: center.x,
                        y: center.y + arm,
                    },
                    *color,
                ),
            ]
        }
        DrawPrimitive::Polyline {
            points,
            closed,
            color,
        } => polyline_segments(points, *closed, *color),
        DrawPrimitive::Polygon {
            points,
            color,
            filled: _,
        } => polyline_segments(points, true, *color),
        DrawPrimitive::Quad { quad, color, .. } => {
            let points = quad.corners.map(point_f_to_i);
            polyline_segments(&points, true, *color)
        }
        DrawPrimitive::RotatedRect { rect, color, .. } => {
            let points = rect.corners().map(point_f_to_i);
            polyline_segments(&points, true, *color)
        }
        DrawPrimitive::Rect {
            rect,
            color,
            filled: _,
        } => {
            let x0 = rect.x;
            let y0 = rect.y;
            let x1 = rect.x.saturating_add(rect.width as i32).saturating_sub(1);
            let y1 = rect.y.saturating_add(rect.height as i32).saturating_sub(1);
            polyline_segments(
                &[
                    PointI { x: x0, y: y0 },
                    PointI { x: x1, y: y0 },
                    PointI { x: x1, y: y1 },
                    PointI { x: x0, y: y1 },
                ],
                true,
                *color,
            )
        }
        DrawPrimitive::Frustum { corners, color } => frustum_edges(corners)
            .map(|(start, end)| (start, end, *color))
            .collect(),
        _ => Vec::new(),
    }
}
