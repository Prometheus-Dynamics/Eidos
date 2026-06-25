use super::*;

#[test]
fn combines_masks_without_touching_padding() {
    let lhs = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .pattern(FixturePattern::Checkerboard {
        tile: 1,
        low: 0,
        high: 255,
    })
    .build_mask()
    .expect("lhs");
    let rhs = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .pattern(FixturePattern::Checkerboard {
        tile: 2,
        low: 0,
        high: 255,
    })
    .build_mask()
    .expect("rhs");
    let mut dst = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .stride_padding(2)
    .build_mask()
    .expect("dst");

    MaskCombine::new(MaskCombineOp::Or)
        .apply(MaskCombineArgs {
            lhs: &lhs,
            rhs: &rhs,
            dst: &mut dst,
        })
        .expect("combine");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..4], &[0, 255, 255, 255]);
    assert_eq!(&plane.data()[4..6], &[0xA5, 0xA5]);
}

#[test]
fn combine_modes_preserve_padding_on_one_column_frames() {
    let lhs = mask_frame(1, 5, 2, &[0, 255, 255, 0, 128]);
    let rhs = mask_frame(1, 5, 3, &[0, 0, 255, 255, 64]);
    let cases = [
        (MaskCombineOp::And, vec![0, 0, 255, 0, 255]),
        (MaskCombineOp::Or, vec![0, 255, 255, 255, 255]),
        (MaskCombineOp::Xor, vec![0, 255, 0, 255, 0]),
        (MaskCombineOp::Subtract, vec![0, 255, 0, 0, 0]),
        (MaskCombineOp::Replace, vec![0, 255, 255, 0, 255]),
    ];

    for (op, expected) in cases {
        let mut dst = mask_frame(1, 5, 2, &[0xA5; 5]);
        MaskCombine::new(op)
            .apply(MaskCombineArgs {
                lhs: &lhs,
                rhs: &rhs,
                dst: &mut dst,
            })
            .expect("combine");

        assert_eq!(visible_mask_bytes(&dst, 1, 5), expected, "op {op:?}");
        let plane = dst.as_frame().planes().pop().expect("dst plane");
        let stride = plane.stride();
        for y in 0..5 {
            assert_eq!(
                &plane.data()[y * stride + 1..y * stride + stride],
                &[0xA5; 2],
                "op {op:?} row {y}"
            );
        }
    }
}

#[test]
fn invert_copy_and_fill_preserve_padding_on_degenerate_rows() {
    let mut one_row = FrameFixture::new(FixtureSize {
        width: 5,
        height: 1,
    })
    .stride_padding(3)
    .build_mask()
    .expect("one row");
    one_row
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("one-row rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[0, 1, 127, 254, 255]));

    InvertMask::new()
        .apply(InvertMaskArgs { mask: &mut one_row })
        .expect("invert one row");
    let plane = one_row.as_frame().planes().pop().expect("one-row plane");
    assert_eq!(&plane.data()[0..5], &[255, 254, 128, 1, 0]);
    assert_eq!(&plane.data()[5..8], &[0xA5, 0xA5, 0xA5]);

    let mut one_col_src = FrameFixture::new(FixtureSize {
        width: 1,
        height: 4,
    })
    .stride_padding(2)
    .build_mask()
    .expect("one-col src");
    one_col_src
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("one-col src rows")
        .for_each_row_mut(|y, mut row| row.data()[0] = [0, 64, 128, 255][y]);
    let mut one_col_dst = FrameFixture::new(FixtureSize {
        width: 1,
        height: 4,
    })
    .pattern(FixturePattern::Solid(7))
    .stride_padding(2)
    .build_mask()
    .expect("one-col dst");

    MaskCopy::new()
        .apply(MaskCopyArgs {
            src: &one_col_src,
            dst: &mut one_col_dst,
            roi: Some(FrameRoi {
                x: 0,
                y: 1,
                width: 1,
                height: 2,
            }),
        })
        .expect("copy one-col roi");
    MaskFill::new()
        .apply(MaskFillArgs {
            mask: &mut one_col_dst,
            value: 200,
            roi: Some(FrameRoi {
                x: 0,
                y: 3,
                width: 1,
                height: 1,
            }),
        })
        .expect("fill one-col roi");

    let plane = one_col_dst
        .as_frame()
        .planes()
        .pop()
        .expect("one-col plane");
    assert_eq!(
        plane.data(),
        &[
            7, 0xA5, 0xA5, 64, 0xA5, 0xA5, 128, 0xA5, 0xA5, 255, 0xA5, 0xA5
        ]
    );
}

#[test]
fn mask_copy_fill_and_sparse_apply_support_roi_workflows() {
    let src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build_mask()
    .expect("src");
    let mut dst = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .pattern(FixturePattern::Solid(0))
    .stride_padding(3)
    .build_mask()
    .expect("dst");

    MaskCopy::new()
        .apply(MaskCopyArgs {
            src: &src,
            dst: &mut dst,
            roi: Some(FrameRoi {
                x: 1,
                y: 1,
                width: 3,
                height: 1,
            }),
        })
        .expect("copy roi");
    let rows = dst.as_frame().visible_rows(0).expect("rows");
    assert_eq!(rows.row(1).unwrap().data(), &[0, 1, 2, 3, 0]);

    MaskFill::new()
        .apply(MaskFillArgs {
            mask: &mut dst,
            value: 255,
            roi: Some(FrameRoi {
                x: 2,
                y: 0,
                width: 2,
                height: 2,
            }),
        })
        .expect("fill roi");
    let rows = dst.as_frame().visible_rows(0).expect("rows");
    assert_eq!(rows.row(0).unwrap().data(), &[0, 0, 255, 255, 0]);
    assert_eq!(rows.row(1).unwrap().data(), &[0, 1, 255, 255, 0]);
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    for y in 0..3 {
        let padding = &plane.data()[y * 8 + 5..y * 8 + 8];
        assert_eq!(padding, &[0xA5, 0xA5, 0xA5]);
    }

    let mut applied = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .build_mask()
    .expect("applied");
    let changed = MaskSparseApply::new()
        .apply(MaskSparseApplyArgs {
            src: &dst,
            dst: &mut applied,
            value: 255,
        })
        .expect("sparse apply");
    assert_eq!(changed, 5);
    assert_eq!(
        applied
            .as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[0, 0, 255, 255, 0]
    );
}

#[test]
fn sparse_apply_preserves_padding_on_one_column_frames() {
    let src = mask_frame(1, 5, 2, &[0, 255, 128, 0, 255]);
    let mut dst = mask_frame(1, 5, 3, &[0xA5; 5]);

    let changed = MaskSparseApply::new()
        .apply(MaskSparseApplyArgs {
            src: &src,
            dst: &mut dst,
            value: 7,
        })
        .expect("sparse apply one-column");

    assert_eq!(changed, 3);
    assert_eq!(
        visible_mask_bytes(&dst, 1, 5),
        vec![0xA5, 255, 255, 0xA5, 255]
    );
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    let stride = plane.stride();
    for y in 0..5 {
        assert_eq!(
            &plane.data()[y * stride + 1..y * stride + stride],
            &[0xA5; 3]
        );
    }
}

#[test]
fn grayscale_arithmetic_writes_raw_and_thresholded_mask_outputs() {
    let lhs = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("lhs");
    let rhs = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .pattern(FixturePattern::Solid(2))
    .build()
    .expect("rhs");
    let mut raw = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .build_mask()
    .expect("raw");
    let mut thresholded = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .build_mask()
    .expect("thresholded");

    GrayscaleArithmetic::new(GrayscaleArithmeticConfig {
        op: GrayscaleArithmeticOp::AbsDiff,
        threshold: None,
    })
    .apply(GrayscaleArithmeticArgs {
        lhs: &lhs,
        rhs: &rhs,
        dst: &mut raw,
    })
    .expect("raw abs diff");

    GrayscaleArithmetic::new(GrayscaleArithmeticConfig {
        op: GrayscaleArithmeticOp::SaturatingAdd,
        threshold: Some(4),
    })
    .apply(GrayscaleArithmeticArgs {
        lhs: &lhs,
        rhs: &rhs,
        dst: &mut thresholded,
    })
    .expect("thresholded add");

    assert_eq!(
        raw.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[2, 1, 0, 1]
    );
    assert_eq!(
        thresholded
            .as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[0, 0, 255, 255]
    );
}

#[test]
fn grayscale_arithmetic_metrics_report_pair_io_bytes() {
    let lhs = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(4))
    .build()
    .expect("lhs");
    let rhs = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .pattern(FixturePattern::Solid(2))
    .build()
    .expect("rhs");
    let mut dst = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .build_mask()
    .expect("dst");
    let mut op = GrayscaleArithmetic::new(GrayscaleArithmeticConfig {
        op: GrayscaleArithmeticOp::AbsDiff,
        threshold: Some(1),
    })
    .with_metrics_level(CvMetricsLevel::Summary);

    op.apply(GrayscaleArithmeticArgs {
        lhs: &lhs,
        rhs: &rhs,
        dst: &mut dst,
    })
    .expect("grayscale arithmetic");

    let metrics = op.metrics();
    assert_eq!(metrics.selected_path, CvPathKind::DerivedLuma);
    assert_eq!(metrics.counters.input_pixels_read, 12);
    assert_eq!(metrics.counters.output_pixels_written, 6);
    assert_eq!(metrics.counters.previous_input_bytes_read, 18);
    assert_eq!(metrics.counters.input_bytes_read, 24);
    assert_eq!(metrics.counters.output_bytes_written, 6);
}

#[test]
fn grayscale_arithmetic_same_packed_absdiff_uses_luma_oracle() {
    let mut lhs = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("lhs");
    lhs.visible_rows_mut(0)
        .expect("lhs rows")
        .for_each_row_mut(|_, mut row| {
            row.data()[0..12]
                .copy_from_slice(&[10, 20, 30, 255, 80, 90, 100, 255, 200, 120, 40, 255]);
        });
    let mut rhs = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("rhs");
    rhs.visible_rows_mut(0)
        .expect("rhs rows")
        .for_each_row_mut(|_, mut row| {
            row.data()[0..12].copy_from_slice(&[40, 30, 20, 255, 70, 60, 50, 255, 10, 20, 30, 255]);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .build_mask()
    .expect("dst");

    GrayscaleArithmetic::new(GrayscaleArithmeticConfig {
        op: GrayscaleArithmeticOp::AbsDiff,
        threshold: None,
    })
    .apply(GrayscaleArithmeticArgs {
        lhs: &lhs,
        rhs: &rhs,
        dst: &mut dst,
    })
    .expect("packed absdiff");

    let expected = [
        eidos_frame::packed_luma_rgb(10, 20, 30).abs_diff(eidos_frame::packed_luma_rgb(40, 30, 20)),
        eidos_frame::packed_luma_rgb(80, 90, 100)
            .abs_diff(eidos_frame::packed_luma_rgb(70, 60, 50)),
        eidos_frame::packed_luma_rgb(200, 120, 40)
            .abs_diff(eidos_frame::packed_luma_rgb(10, 20, 30)),
    ];
    assert_eq!(
        dst.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &expected
    );
}

#[test]
fn grayscale_arithmetic_packed_absdiff_threshold_matches_ge_semantics() {
    let lhs = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(4))
    .build()
    .expect("lhs");
    let rhs = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .pattern(FixturePattern::Solid(2))
    .build()
    .expect("rhs");
    let mut ge_threshold = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .build_mask()
    .expect("ge threshold");
    let mut gt_threshold = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .build_mask()
    .expect("gt threshold");

    GrayscaleArithmetic::new(GrayscaleArithmeticConfig {
        op: GrayscaleArithmeticOp::AbsDiff,
        threshold: Some(2),
    })
    .apply(GrayscaleArithmeticArgs {
        lhs: &lhs,
        rhs: &rhs,
        dst: &mut ge_threshold,
    })
    .expect("GE packed abs diff");

    GrayscaleArithmetic::new(GrayscaleArithmeticConfig {
        op: GrayscaleArithmeticOp::AbsDiff,
        threshold: Some(3),
    })
    .apply(GrayscaleArithmeticArgs {
        lhs: &lhs,
        rhs: &rhs,
        dst: &mut gt_threshold,
    })
    .expect("GT packed abs diff");

    assert_eq!(
        ge_threshold
            .as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[255, 255, 255, 255]
    );
    assert_eq!(
        gt_threshold
            .as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[0, 0, 0, 0]
    );
}

#[test]
fn grayscale_arithmetic_preserves_padding_on_one_column_frames() {
    let lhs = mask_frame(1, 5, 2, &[10, 250, 40, 0, 128]);
    let rhs = mask_frame(1, 5, 3, &[20, 10, 100, 4, 200]);
    let mut dst = mask_frame(1, 5, 2, &[0xA5; 5]);

    GrayscaleArithmetic::new(GrayscaleArithmeticConfig {
        op: GrayscaleArithmeticOp::SaturatingSubtract,
        threshold: None,
    })
    .apply(GrayscaleArithmeticArgs {
        lhs: lhs.as_frame(),
        rhs: rhs.as_frame(),
        dst: &mut dst,
    })
    .expect("one-column grayscale arithmetic");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    let stride = plane.stride();
    assert_eq!(visible_mask_bytes(&dst, 1, 5), vec![0, 240, 0, 0, 0]);
    for y in 0..5 {
        assert_eq!(
            &plane.data()[y * stride + 1..y * stride + stride],
            &[0xA5; 2]
        );
    }
}
