use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy)]
pub(crate) struct FixedAffine2d {
    pub(crate) m00: i64,
    pub(crate) m01: i64,
    pub(crate) m02: i64,
    pub(crate) m10: i64,
    pub(crate) m11: i64,
    pub(crate) m12: i64,
}

impl FixedAffine2d {
    pub(crate) fn from_transform(transform: crate::AffineTransform) -> Option<Self> {
        Some(Self {
            m00: fixed_coeff(transform.m[0][0])?,
            m01: fixed_coeff(transform.m[0][1])?,
            m02: fixed_coeff(transform.m[0][2])?,
            m10: fixed_coeff(transform.m[1][0])?,
            m11: fixed_coeff(transform.m[1][1])?,
            m12: fixed_coeff(transform.m[1][2])?,
        })
    }
}

#[derive(Clone, Copy)]
pub(crate) struct FixedPerspective3d {
    pub(crate) m00: i64,
    pub(crate) m01: i64,
    pub(crate) m02: i64,
    pub(crate) m10: i64,
    pub(crate) m11: i64,
    pub(crate) m12: i64,
    pub(crate) m20: i64,
    pub(crate) m21: i64,
    pub(crate) m22: i64,
}

impl FixedPerspective3d {
    pub(crate) fn from_transform(transform: crate::PerspectiveTransform) -> Option<Self> {
        Some(Self {
            m00: fixed_coeff(transform.m[0][0])?,
            m01: fixed_coeff(transform.m[0][1])?,
            m02: fixed_coeff(transform.m[0][2])?,
            m10: fixed_coeff(transform.m[1][0])?,
            m11: fixed_coeff(transform.m[1][1])?,
            m12: fixed_coeff(transform.m[1][2])?,
            m20: fixed_coeff(transform.m[2][0])?,
            m21: fixed_coeff(transform.m[2][1])?,
            m22: fixed_coeff(transform.m[2][2])?,
        })
    }
}

pub(crate) fn fixed_coeff(value: f32) -> Option<i64> {
    if !value.is_finite() {
        return None;
    }
    let scaled = value * AFFINE_FIXED_SCALE;
    if !scaled.is_finite() || scaled < i64::MIN as f32 || scaled > i64::MAX as f32 {
        return None;
    }
    let rounded = scaled.round();
    ((scaled - rounded).abs() <= 0.000_976_562_5).then_some(rounded as i64)
}

#[inline(always)]
pub(crate) fn fixed_affine_point(x_fixed: i64, y_fixed: i64) -> PointF {
    PointF {
        x: x_fixed as f32 / AFFINE_FIXED_SCALE,
        y: y_fixed as f32 / AFFINE_FIXED_SCALE,
    }
}

#[inline(always)]
pub(crate) fn fixed_perspective_point(x_num: i64, y_num: i64, w_den: i64) -> PointF {
    if w_den.unsigned_abs() <= (f32::EPSILON * AFFINE_FIXED_SCALE) as u64 {
        return PointF {
            x: f32::NAN,
            y: f32::NAN,
        };
    }
    let w = w_den as f32;
    PointF {
        x: x_num as f32 / w,
        y: y_num as f32 / w,
    }
}

/// A 16.16 value rounded half away from zero and clamped to `i32`. The
/// magnitude is rounded as a `u64`, so the saturated sums of the row walks
/// (`i64::MAX`, `i64::MIN`) cannot overflow the bias.
#[inline(always)]
pub(crate) fn fixed_round_to_i32(value: i64) -> i32 {
    let magnitude =
        ((value.unsigned_abs() + (1u64 << (AFFINE_FIXED_SHIFT - 1))) >> AFFINE_FIXED_SHIFT) as i64;
    let rounded = if value >= 0 { magnitude } else { -magnitude };
    rounded.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_rounding_clamps_saturated_sums() {
        let half = 1i64 << (AFFINE_FIXED_SHIFT - 1);
        assert_eq!(fixed_round_to_i32(i64::MAX), i32::MAX);
        assert_eq!(fixed_round_to_i32(i64::MAX - half), i32::MAX);
        assert_eq!(fixed_round_to_i32(i64::MIN), i32::MIN);
        assert_eq!(fixed_round_to_i32(i64::MIN + 1), i32::MIN);
        assert_eq!(fixed_round_to_i32(0), 0);
        assert_eq!(fixed_round_to_i32(half), 1);
        assert_eq!(fixed_round_to_i32(half - 1), 0);
        assert_eq!(fixed_round_to_i32(-half), -1);
        assert_eq!(fixed_round_to_i32(-half + 1), 0);
        assert_eq!(fixed_round_to_i32(3 << AFFINE_FIXED_SHIFT), 3);
        assert_eq!(fixed_round_to_i32(-(3 << AFFINE_FIXED_SHIFT)), -3);
    }
}
