use super::*;

pub(super) fn contour_analysis_oracle(points: &[PointI]) -> ContourAnalysis {
    let bounds = if points.is_empty() {
        RectI {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
        }
    } else {
        let min_x = points.iter().map(|point| point.x).min().expect("min x");
        let min_y = points.iter().map(|point| point.y).min().expect("min y");
        let max_x = points.iter().map(|point| point.x).max().expect("max x");
        let max_y = points.iter().map(|point| point.y).max().expect("max y");
        RectI {
            x: min_x,
            y: min_y,
            width: (max_x - min_x + 1) as u32,
            height: (max_y - min_y + 1) as u32,
        }
    };
    ContourAnalysis {
        bounds,
        point_count: points.len(),
        area: shoelace_area_oracle(points),
        perimeter: closed_perimeter_oracle(points),
        shape: match points.len() {
            0 => PolygonShape::Empty,
            3 => PolygonShape::Triangle,
            4 => PolygonShape::Quadrilateral,
            5 => PolygonShape::Pentagon,
            6 => PolygonShape::Hexagon,
            _ => PolygonShape::Polygon,
        },
    }
}

fn shoelace_area_oracle(points: &[PointI]) -> f32 {
    if points.len() < 3 {
        return 0.0;
    }
    let mut sum = 0i64;
    for index in 0..points.len() {
        let a = points[index];
        let b = points[(index + 1) % points.len()];
        sum += i64::from(a.x) * i64::from(b.y) - i64::from(b.x) * i64::from(a.y);
    }
    sum.unsigned_abs() as f32 * 0.5
}

fn closed_perimeter_oracle(points: &[PointI]) -> f32 {
    if points.len() < 2 {
        return 0.0;
    }
    let mut sum = 0.0;
    for index in 0..points.len() {
        let a = points[index];
        let b = points[(index + 1) % points.len()];
        let dx = (a.x - b.x) as f32;
        let dy = (a.y - b.y) as f32;
        sum += (dx * dx + dy * dy).sqrt();
    }
    sum
}
