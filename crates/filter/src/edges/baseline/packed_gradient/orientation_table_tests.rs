use super::{gradient_orientation, gradient_orientation_atan2};

/// The four-quadrant evaluation the orientation tables were built from:
/// every sign pattern computed directly from its quadrant's formula.
fn four_quadrant_reference(gx: i16, gy: i16) -> u8 {
    if gy == 0 || gx == 0 {
        return gradient_orientation_atan2(gx, gy);
    }
    let scale = 255.0 / (core::f32::consts::PI * 2.0);
    let theta = (gy.unsigned_abs() as f32).atan2(gx.unsigned_abs() as f32);
    let pi = core::f32::consts::PI;
    match (gx > 0, gy > 0) {
        (true, true) => ((theta + pi) * scale).round() as u8,
        (true, false) => ((pi - theta) * scale).round() as u8,
        (false, true) => ((pi * 2.0 - theta) * scale).round() as u8,
        (false, false) => (theta * scale).round() as u8,
    }
}

/// Every gradient pair in the bucket table's domain, both signs, against
/// the four-quadrant reference (axes and origin included). This is the
/// proof that the bucket table is exact on the target the test runs on.
#[test]
fn bucket_table_matches_four_quadrant_evaluation_on_full_domain() {
    for gy in -1020i16..=1020 {
        for gx in -1020i16..=1020 {
            assert_eq!(
                gradient_orientation(gx, gy),
                four_quadrant_reference(gx, gy),
                "orientation differs at gx={gx} gy={gy}",
            );
        }
    }
}

/// Outside the table the direct evaluation applies.
#[test]
fn orientation_outside_table_uses_direct_atan2() {
    for (gx, gy) in [
        (1021i16, 3i16),
        (-1500, -2),
        (7, -2000),
        (i16::MAX, i16::MIN),
    ] {
        assert_eq!(
            gradient_orientation(gx, gy),
            gradient_orientation_atan2(gx, gy),
            "gx={gx} gy={gy}",
        );
    }
}
