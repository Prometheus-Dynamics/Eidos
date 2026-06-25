use super::*;
use crate::analysis::baseline::normalized_central;

pub fn contour_spatial_moments(contour: &Contour) -> SpatialMoments {
    let mut moments = SpatialMoments::default();
    for point in &contour.points {
        let x = point.x as f64;
        let y = point.y as f64;
        moments.m00 += 1.0;
        moments.m10 += x;
        moments.m01 += y;
        moments.m20 += x * x;
        moments.m11 += x * y;
        moments.m02 += y * y;
        moments.m30 += x * x * x;
        moments.m21 += x * x * y;
        moments.m12 += x * y * y;
        moments.m03 += y * y * y;
    }
    moments
}

pub fn contour_hu_moments(contour: &Contour) -> HuMoments {
    let m = contour_spatial_moments(contour);
    if m.m00 <= f64::EPSILON {
        return HuMoments::default();
    }
    let cx = m.m10 / m.m00;
    let cy = m.m01 / m.m00;
    let mut mu20 = 0.0;
    let mut mu11 = 0.0;
    let mut mu02 = 0.0;
    let mut mu30 = 0.0;
    let mut mu21 = 0.0;
    let mut mu12 = 0.0;
    let mut mu03 = 0.0;
    for point in &contour.points {
        let x = point.x as f64 - cx;
        let y = point.y as f64 - cy;
        mu20 += x * x;
        mu11 += x * y;
        mu02 += y * y;
        mu30 += x * x * x;
        mu21 += x * x * y;
        mu12 += x * y * y;
        mu03 += y * y * y;
    }
    let n20 = normalized_central(mu20, m.m00, 2);
    let n11 = normalized_central(mu11, m.m00, 2);
    let n02 = normalized_central(mu02, m.m00, 2);
    let n30 = normalized_central(mu30, m.m00, 3);
    let n21 = normalized_central(mu21, m.m00, 3);
    let n12 = normalized_central(mu12, m.m00, 3);
    let n03 = normalized_central(mu03, m.m00, 3);
    HuMoments {
        values: [
            n20 + n02,
            (n20 - n02).powi(2) + 4.0 * n11.powi(2),
            (n30 - 3.0 * n12).powi(2) + (3.0 * n21 - n03).powi(2),
            (n30 + n12).powi(2) + (n21 + n03).powi(2),
            (n30 - 3.0 * n12) * (n30 + n12) * ((n30 + n12).powi(2) - 3.0 * (n21 + n03).powi(2))
                + (3.0 * n21 - n03)
                    * (n21 + n03)
                    * (3.0 * (n30 + n12).powi(2) - (n21 + n03).powi(2)),
            (n20 - n02) * ((n30 + n12).powi(2) - (n21 + n03).powi(2))
                + 4.0 * n11 * (n30 + n12) * (n21 + n03),
            (3.0 * n21 - n03) * (n30 + n12) * ((n30 + n12).powi(2) - 3.0 * (n21 + n03).powi(2))
                - (n30 - 3.0 * n12)
                    * (n21 + n03)
                    * (3.0 * (n30 + n12).powi(2) - (n21 + n03).powi(2)),
        ],
    }
}
