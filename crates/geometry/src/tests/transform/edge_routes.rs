//! Routes at their edges: fixed-point sums that saturate, identity copies
//! between frames of different sizes, and non-finite translations. Each
//! route must agree with the general route it shortcuts.

use super::*;

const SOURCE: [u8; 12] = [1, 2, 3, 4, 11, 12, 13, 14, 21, 22, 23, 24];

/// The nearest Clamp sample of the 4x3 `SOURCE` at `(x, y)`.
fn clamp_sample(x: f64, y: f64) -> u8 {
    let column = x.round().clamp(0.0, 3.0) as usize;
    let row = y.round().clamp(0.0, 2.0) as usize;
    SOURCE[row * 4 + column]
}

#[test]
fn nearest_window_warp_with_a_saturated_fixed_point_sum_clamps() {
    let src = luma_frame(4, 3, 1, &SOURCE);
    // Eight columns: the x sum leaves i64 from the fifth on.
    let mut dst = luma_frame(8, 3, 1, &[99; 24]);
    let transform = AffineTransform::new([[4.0e13, 0.0, 1.0], [0.0, 4.0e13, 0.0]]);

    FrameWarper::new()
        .warp_affine_window(WarpAffineWindowArgs {
            src: (&src).into(),
            dst: &mut dst,
            dst_window: RectI {
                x: 0,
                y: 0,
                width: 8,
                height: 3,
            },
            dst_to_src: transform,
            interpolation: Interpolation::Nearest,
            border: BorderMode::Clamp,
        })
        .expect("saturating window warp");

    let expected: Vec<u8> = (0..24)
        .map(|i| {
            let (x, y) = ((i % 8) as f64, (i / 8) as f64);
            clamp_sample(4.0e13 * x + 1.0, 4.0e13 * y)
        })
        .collect();
    assert_eq!(visible_luma_bytes(&dst, 8, 3), expected);
}

/// The general route's answer for an identity transform: each destination
/// pixel clamped into the source.
fn identity_clamp(width: usize, height: usize) -> Vec<u8> {
    (0..width * height)
        .map(|i| clamp_sample((i % width) as f64, (i / width) as f64))
        .collect()
}

#[test]
fn identity_warp_and_remap_clamp_into_destinations_of_any_size() {
    let src = luma_frame(4, 3, 1, &SOURCE);
    for (width, height) in [(4, 3), (6, 3), (2, 3), (4, 5), (4, 2), (7, 4)] {
        let mut warped = luma_frame(width as u32, height as u32, 2, &vec![99; width * height]);
        FrameWarper::new()
            .warp_affine(WarpAffineArgs {
                src: (&src).into(),
                dst: &mut warped,
                dst_to_src: AffineTransform::IDENTITY,
                interpolation: Interpolation::Nearest,
                border: BorderMode::Clamp,
            })
            .expect("identity warp");
        assert_eq!(
            visible_luma_bytes(&warped, width, height),
            identity_clamp(width, height),
            "warp {width}x{height}"
        );

        let map: Vec<PointF> = (0..width * height)
            .map(|i| PointF {
                x: (i % width) as f32,
                y: (i / width) as f32,
            })
            .collect();
        let mut remapped = luma_frame(width as u32, height as u32, 2, &vec![99; width * height]);
        Remapper::new()
            .apply(RemapArgs {
                src: (&src).into(),
                dst: &mut remapped,
                map: &map,
                interpolation: Interpolation::Nearest,
                border: BorderMode::Clamp,
            })
            .expect("identity remap");
        assert_eq!(
            visible_luma_bytes(&remapped, width, height),
            identity_clamp(width, height),
            "remap {width}x{height}"
        );
    }
}

#[test]
fn prepared_translation_refuses_non_finite_offsets_on_every_route() {
    let src = luma_frame(4, 3, 1, &SOURCE);
    for (dx, dy) in [
        (f32::NAN, 0.0),
        (0.5, f32::INFINITY),
        (f32::NEG_INFINITY, 1.0),
    ] {
        let plan = PreparedRemapPlan::from_translation(4, 3, dx, dy);
        for interpolation in [
            Interpolation::Nearest,
            Interpolation::Linear,
            Interpolation::LinearFixedPoint,
            Interpolation::Cubic,
        ] {
            let mut dst = luma_frame(4, 3, 1, &[99; 12]);
            let full = Remapper::new().apply_prepared(PreparedRemapArgs {
                src: (&src).into(),
                dst: &mut dst,
                plan: &plan,
                interpolation,
                border: BorderMode::Clamp,
            });
            assert!(
                full.is_err(),
                "full frame {interpolation:?} ({dx}, {dy}) was not refused"
            );
            let window = Remapper::new().apply_prepared_window(PreparedRemapWindowArgs {
                src: (&src).into(),
                dst: &mut dst,
                dst_window: RectI {
                    x: 0,
                    y: 0,
                    width: 4,
                    height: 3,
                },
                plan: &plan,
                interpolation,
                border: BorderMode::Clamp,
            });
            assert!(
                window.is_err(),
                "window {interpolation:?} ({dx}, {dy}) was not refused"
            );
        }
    }
}
