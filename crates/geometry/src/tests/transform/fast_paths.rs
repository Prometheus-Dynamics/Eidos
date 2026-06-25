use super::*;

#[test]
fn warp_affine_linear_translation_clamps_with_direct_luma_path() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let values = if y == 0 { [10, 30, 50] } else { [90, 110, 130] };
            row.data()[0..3].copy_from_slice(&values);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .build()
    .expect("dst");

    FrameWarper::new()
        .warp_affine(WarpAffineArgs {
            src: &src,
            dst: &mut dst,
            dst_to_src: AffineTransform::translation(0.5, 0.5),
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("warp");

    assert_eq!(
        visible_luma_bytes(&dst, 4, 3),
        vec![60, 80, 90, 90, 100, 120, 130, 130, 100, 120, 130, 130]
    );
}

#[test]
fn warp_affine_linear_translation_luma_fast_path_matches_clamp_oracle_for_odd_width() {
    let source = [
        10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150,
    ];
    let src = luma_frame(5, 3, 2, &source);
    let mut dst = luma_frame(7, 2, 3, &[0; 14]);
    let transform = AffineTransform::translation(0.5, 0.5);

    FrameWarper::new()
        .warp_affine(WarpAffineArgs {
            src: &src,
            dst: &mut dst,
            dst_to_src: transform,
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("warp");

    let map = (0..2)
        .flat_map(|y| {
            (0..7).map(move |x| {
                transform.apply(PointF {
                    x: x as f32,
                    y: y as f32,
                })
            })
        })
        .collect::<Vec<_>>();
    assert_eq!(
        visible_luma_bytes(&dst, 7, 2),
        remap_linear_luma_oracle(&source, 5, 3, &map, BorderMode::Clamp)
    );
    assert_padding_bytes(&dst, 7, 2, 3);
}

#[test]
fn warp_affine_linear_translation_clamps_with_direct_packed_path() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let values = if y == 0 {
                [0, 10, 20, 30, 40, 50, 60, 70]
            } else {
                [80, 90, 100, 110, 120, 130, 140, 150]
            };
            row.data()[0..8].copy_from_slice(&values);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("dst");

    FrameWarper::new()
        .warp_affine(WarpAffineArgs {
            src: &src,
            dst: &mut dst,
            dst_to_src: AffineTransform::translation(0.5, 0.5),
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("warp");

    assert_eq!(
        visible_luma_bytes(&dst, 12, 2),
        vec![
            60, 70, 80, 90, 80, 90, 100, 110, 80, 90, 100, 110, 100, 110, 120, 130, 120, 130, 140,
            150, 120, 130, 140, 150,
        ]
    );
}

#[test]
fn warp_affine_linear_translation_packed4_fast_path_matches_clamp_oracle_for_odd_width() {
    let source = [
        0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150, 160, 170, 180, 190,
        200, 210, 220, 230,
    ];
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(2)
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0..12].copy_from_slice(&source[y * 12..y * 12 + 12]);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 5,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(3)
    .build()
    .expect("dst");

    FrameWarper::new()
        .warp_affine(WarpAffineArgs {
            src: &src,
            dst: &mut dst,
            dst_to_src: AffineTransform::translation(0.5, 0.5),
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("warp");

    assert_eq!(
        visible_plane_bytes(&dst, 20, 1),
        packed4_linear_clamp_oracle(&source, 3, 2, 5, 1, 0.5, 0.5)
    );
    assert_padding_bytes(&dst, 20, 1, 3);
}

#[test]
fn warp_affine_linear_translation_packed3_fast_path_matches_clamp_oracle_for_odd_width() {
    let source = [
        0, 10, 20, 40, 50, 60, 80, 90, 100, 120, 130, 140, 160, 170, 180, 200, 210, 220,
    ];
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Rgb3)
    .stride_padding(2)
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0..9].copy_from_slice(&source[y * 9..y * 9 + 9]);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 5,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .stride_padding(3)
    .build()
    .expect("dst");

    FrameWarper::new()
        .warp_affine(WarpAffineArgs {
            src: &src,
            dst: &mut dst,
            dst_to_src: AffineTransform::translation(0.5, 0.5),
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("warp");

    assert_eq!(
        visible_plane_bytes(&dst, 15, 1),
        packed3_linear_clamp_oracle(&source, 3, 2, 5, 1, 0.5, 0.5)
    );
    assert_padding_bytes(&dst, 15, 1, 3);
}

#[test]
fn warp_perspective_supports_constant_border_for_unmappable_points() {
    let src = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .build()
    .expect("src");
    let mut dst = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .build()
    .expect("dst");

    FrameWarper::new()
        .warp_perspective(WarpPerspectiveArgs {
            src: &src,
            dst: &mut dst,
            dst_to_src: PerspectiveTransform::new([
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0],
            ]),
            interpolation: Interpolation::Nearest,
            border: BorderMode::Constant(42),
        })
        .expect("warp");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(plane.data()[0], 42);
}

#[test]
fn affine_and_perspective_warp_cover_packed_color_and_reject_multiplane_writes() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("packed src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[0..6].copy_from_slice(&[1, 2, 3, 4, 5, 6]));
    let mut affine = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("affine dst");
    let mut perspective = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("perspective dst");

    FrameWarper::new()
        .warp_affine(WarpAffineArgs {
            src: &src,
            dst: &mut affine,
            dst_to_src: AffineTransform::IDENTITY,
            interpolation: Interpolation::Nearest,
            border: BorderMode::Clamp,
        })
        .expect("packed affine");
    FrameWarper::new()
        .warp_perspective(WarpPerspectiveArgs {
            src: &src,
            dst: &mut perspective,
            dst_to_src: PerspectiveTransform::IDENTITY,
            interpolation: Interpolation::Nearest,
            border: BorderMode::Clamp,
        })
        .expect("packed perspective");

    assert_eq!(
        &affine.planes().pop().expect("affine plane").data()[0..6],
        &[1, 2, 3, 4, 5, 6]
    );
    assert_eq!(
        &perspective
            .planes()
            .pop()
            .expect("perspective plane")
            .data()[0..6],
        &[1, 2, 3, 4, 5, 6]
    );

    let nv12 = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Nv12)
    .build()
    .expect("nv12 src");
    let mut nv12_dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Nv12)
    .build()
    .expect("nv12 dst");
    assert!(
        FrameWarper::new()
            .warp_affine(WarpAffineArgs {
                src: &nv12,
                dst: &mut nv12_dst,
                dst_to_src: AffineTransform::IDENTITY,
                interpolation: Interpolation::Nearest,
                border: BorderMode::Clamp,
            })
            .is_err()
    );
}
