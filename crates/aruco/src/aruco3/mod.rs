use crate::ArucoQuad;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aruco3SegmentationConfig {
    pub image_width: usize,
    pub image_height: usize,
    pub min_side_length_canonical_img: usize,
    pub min_marker_length_ratio_original_img_tau_i: f32,
}

pub fn aruco3_segmentation_scale(config: Aruco3SegmentationConfig) -> f32 {
    let tau_i = config.min_marker_length_ratio_original_img_tau_i;
    if tau_i <= 0.0 {
        return 1.0;
    }
    let canonical = config.min_side_length_canonical_img.max(1) as f32;
    canonical / (canonical + config.image_width.max(config.image_height) as f32 * tau_i)
}

pub fn quad_manhattan_perimeter(quad: &ArucoQuad) -> usize {
    let mut perimeter = 0usize;
    for index in 0..4 {
        let a = quad.corners[index];
        let b = quad.corners[(index + 1) & 3];
        perimeter =
            perimeter.saturating_add(a.x.abs_diff(b.x).saturating_add(a.y.abs_diff(b.y)) as usize);
    }
    perimeter
}

pub fn aruco3_best_decode_level_by_width<I>(
    level_widths: I,
    segmentation_width: usize,
    candidate_perimeter: usize,
    min_perimeter: usize,
) -> usize
where
    I: IntoIterator<Item = usize>,
{
    let mut best = 0usize;
    let mut best_dist = f32::MAX;
    for (level, width) in level_widths.into_iter().enumerate() {
        let scale = width as f32 / segmentation_width.max(1) as f32;
        let perimeter = candidate_perimeter as f32 * scale;
        let dist = perimeter - min_perimeter as f32;
        if dist > 0.0 && dist < best_dist {
            best_dist = dist;
            best = level;
        }
    }
    best
}

pub fn scale_coord_between_levels(coord: i32, dst_extent: usize, src_extent: usize) -> i32 {
    if src_extent == 0 {
        return coord;
    }
    let numerator = i64::from(coord).saturating_mul(dst_extent as i64);
    let rounded = if numerator >= 0 {
        numerator.saturating_add((src_extent / 2) as i64)
    } else {
        numerator.saturating_sub((src_extent / 2) as i64)
    };
    (rounded / src_extent as i64).clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}
