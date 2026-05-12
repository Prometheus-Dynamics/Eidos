pub(crate) use super::*;
pub(crate) fn primitive_points(primitive: &DrawPrimitive) -> Vec<(PointI, Rgba8)> {
    match primitive {
        DrawPrimitive::Point { point, color } => vec![(*point, *color)],
        DrawPrimitive::Points { points, color } => {
            points.iter().map(|point| (*point, *color)).collect()
        }
        DrawPrimitive::Keypoint {
            point,
            radius,
            color,
        } => {
            let arm = *radius as i32;
            vec![
                (*point, *color),
                (
                    PointI {
                        x: point.x - arm,
                        y: point.y,
                    },
                    *color,
                ),
                (
                    PointI {
                        x: point.x + arm,
                        y: point.y,
                    },
                    *color,
                ),
                (
                    PointI {
                        x: point.x,
                        y: point.y - arm,
                    },
                    *color,
                ),
                (
                    PointI {
                        x: point.x,
                        y: point.y + arm,
                    },
                    *color,
                ),
            ]
        }
        DrawPrimitive::Circle {
            center,
            radius,
            color,
            ..
        } => circle_points(*center, *radius, *color),
        _ => Vec::new(),
    }
}

pub(crate) fn polyline_segments(
    points: &[PointI],
    closed: bool,
    color: Rgba8,
) -> Vec<(PointI, PointI, Rgba8)> {
    if points.len() < 2 {
        return Vec::new();
    }
    let mut segments = points
        .windows(2)
        .map(|points| (points[0], points[1], color))
        .collect::<Vec<_>>();
    if closed {
        segments.push((
            *points.last().expect("points is non-empty"),
            points[0],
            color,
        ));
    }
    segments
}

pub(crate) fn circle_points(center: PointI, radius: u32, color: Rgba8) -> Vec<(PointI, Rgba8)> {
    let radius = radius as i32;
    let mut points = Vec::new();
    for y in center.y - radius..=center.y + radius {
        for x in center.x - radius..=center.x + radius {
            let dx = x - center.x;
            let dy = y - center.y;
            let d2 = dx.saturating_mul(dx).saturating_add(dy.saturating_mul(dy));
            if d2 <= radius.saturating_mul(radius)
                && d2 >= (radius - 1).max(0).saturating_mul((radius - 1).max(0))
            {
                points.push((PointI { x, y }, color));
            }
        }
    }
    points
}
