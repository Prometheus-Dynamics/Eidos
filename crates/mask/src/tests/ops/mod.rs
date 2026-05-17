use super::*;
use eidos_core::{CvInstrumentedOp, CvMetricsLevel, CvPathKind, MaskFrame};
use eidos_frame::FrameRoi;
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};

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

#[test]
fn morphology_erodes_and_dilates_padded_masks() {
    let src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .pattern(FixturePattern::Checkerboard {
        tile: 10,
        low: 255,
        high: 255,
    })
    .build_mask()
    .expect("src");
    let mut eroded = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .stride_padding(2)
    .build_mask()
    .expect("eroded");
    let mut dilated = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .stride_padding(2)
    .build_mask()
    .expect("dilated");

    Morphology::new(MorphologyConfig {
        op: MorphologyOp::Erode,
        radius: 1,
    })
    .apply(MorphologyArgs {
        src: &src,
        dst: &mut eroded,
    })
    .expect("erode");
    Morphology::new(MorphologyConfig {
        op: MorphologyOp::Dilate,
        radius: 1,
    })
    .apply(MorphologyArgs {
        src: &eroded,
        dst: &mut dilated,
    })
    .expect("dilate");

    let eroded_plane = eroded.as_frame().planes().pop().expect("eroded plane");
    assert_eq!(&eroded_plane.data()[0..5], &[0, 0, 0, 0, 0]);
    assert_eq!(&eroded_plane.data()[7..12], &[0, 255, 255, 255, 0]);
    assert_eq!(&eroded_plane.data()[14..19], &[0, 0, 0, 0, 0]);
    assert_eq!(&eroded_plane.data()[5..7], &[0xA5, 0xA5]);

    let dilated_plane = dilated.as_frame().planes().pop().expect("dilated plane");
    assert_eq!(&dilated_plane.data()[0..5], &[255, 255, 255, 255, 255]);
    assert_eq!(&dilated_plane.data()[7..12], &[255, 255, 255, 255, 255]);
    assert_eq!(&dilated_plane.data()[14..19], &[255, 255, 255, 255, 255]);
    assert_eq!(&dilated_plane.data()[5..7], &[0xA5, 0xA5]);
}

#[test]
fn morphology_supports_cross_ellipse_and_binary_kernels() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("src");
    src.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[2] = 255;
            if y == 2 {
                row.data().fill(255);
            }
        });
    let mut cross = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("cross");
    let mut ellipse = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("ellipse");
    let mut binary = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("binary");

    let mut morph = Morphology::new(MorphologyConfig {
        op: MorphologyOp::Erode,
        radius: 1,
    });
    morph
        .apply_kernel(
            MorphologyArgs {
                src: &src,
                dst: &mut cross,
            },
            &MorphologyKernelConfig {
                op: MorphologyOp::Erode,
                kernel: MorphologyKernel::cross(1),
            },
        )
        .expect("cross erode");
    assert_eq!(
        cross
            .as_frame()
            .visible_rows(0)
            .unwrap()
            .row(2)
            .unwrap()
            .data()[2],
        255
    );
    assert_eq!(
        cross
            .as_frame()
            .visible_rows(0)
            .unwrap()
            .row(1)
            .unwrap()
            .data()[2],
        0
    );

    morph
        .apply_kernel(
            MorphologyArgs {
                src: &src,
                dst: &mut ellipse,
            },
            &MorphologyKernelConfig {
                op: MorphologyOp::Dilate,
                kernel: MorphologyKernel::ellipse(1),
            },
        )
        .expect("ellipse dilate");
    assert_eq!(
        ellipse
            .as_frame()
            .visible_rows(0)
            .unwrap()
            .row(1)
            .unwrap()
            .data()[2],
        255
    );

    morph
        .apply_kernel(
            MorphologyArgs {
                src: &src,
                dst: &mut binary,
            },
            &MorphologyKernelConfig {
                op: MorphologyOp::Erode,
                kernel: MorphologyKernel::Binary {
                    width: 3,
                    height: 3,
                    anchor_x: 1,
                    anchor_y: 1,
                    values: vec![0, 1, 0, 1, 1, 1, 0, 1, 0],
                },
            },
        )
        .expect("binary erode");
    assert_eq!(
        binary
            .as_frame()
            .visible_rows(0)
            .unwrap()
            .row(2)
            .unwrap()
            .data()[2],
        255
    );
}

#[test]
fn configurable_morphology_reuses_kernel_offset_storage() {
    let src = mask_frame(5, 5, 0, &[255; 25]);
    let mut dst = mask_frame(5, 5, 0, &[0; 25]);
    let mut morph = Morphology::new(MorphologyConfig {
        op: MorphologyOp::Erode,
        radius: 1,
    });

    morph
        .apply_kernel(
            MorphologyArgs {
                src: &src,
                dst: &mut dst,
            },
            &MorphologyKernelConfig {
                op: MorphologyOp::Erode,
                kernel: MorphologyKernel::rect(2),
            },
        )
        .expect("large kernel");
    let capacity = morph.kernel_offsets.capacity();

    morph
        .apply_kernel(
            MorphologyArgs {
                src: &src,
                dst: &mut dst,
            },
            &MorphologyKernelConfig {
                op: MorphologyOp::Dilate,
                kernel: MorphologyKernel::cross(1),
            },
        )
        .expect("small kernel");

    assert_eq!(morph.kernel_offsets.capacity(), capacity);
}

#[test]
fn rectangular_morphology_modes_match_full_mask_oracles() {
    let source = [
        0, 0, 255, 0, 0, 0, 0, 0, 255, 255, 255, 0, 255, 0, 255, 255, 255, 255, 255, 0, 0, 0, 255,
        255, 255, 0, 0, 0, 0, 0, 255, 0, 0, 0, 0,
    ];
    let src = mask_frame(7, 5, 2, &source);
    let ops = [
        MorphologyOp::Erode,
        MorphologyOp::Dilate,
        MorphologyOp::Open,
        MorphologyOp::Close,
        MorphologyOp::Gradient,
        MorphologyOp::TopHat,
        MorphologyOp::BlackHat,
    ];

    for op in ops {
        let mut dst = mask_frame(7, 5, 3, &[0; 35]);
        Morphology::new(MorphologyConfig { op, radius: 1 })
            .apply(MorphologyArgs {
                src: &src,
                dst: &mut dst,
            })
            .expect("morphology");

        assert_eq!(
            visible_mask_bytes(&dst, 7, 5),
            morphology_rect_oracle(&source, 7, 5, op, 1),
            "op {op:?}"
        );
    }
}

#[test]
fn separable_rect_radius2_morphology_matches_full_mask_oracles() {
    let source = [
        0, 0, 255, 0, 0, 255, 0, 0, 255, 255, 255, 0, 255, 0, 255, 255, 255, 255, 255, 0, 0, 0,
        255, 255, 255, 0, 0, 255, 0, 255, 255, 0, 0, 0, 0, 255, 0, 255, 255, 0, 0, 0,
    ];
    let src = mask_frame(7, 6, 2, &source);

    for op in [MorphologyOp::Erode, MorphologyOp::Dilate] {
        let mut morphology = Morphology::new(MorphologyConfig { op, radius: 2 });
        let mut dst = mask_frame(7, 6, 3, &[0xA5; 42]);
        morphology
            .apply(MorphologyArgs {
                src: &src,
                dst: &mut dst,
            })
            .expect("separable morphology");

        assert_eq!(
            visible_mask_bytes(&dst, 7, 6),
            morphology_rect_oracle(&source, 7, 6, op, 2),
            "op {op:?}"
        );
        assert_mask_padding(&dst, 7, 6, 3);
        assert!(morphology.scratch_capacity_bytes() >= 7 * 6);
    }
}

#[test]
fn van_herk_gil_werman_rect_morphology_matches_oracles_across_fixture_patterns() {
    let width = 17usize;
    let height = 13usize;
    let size = FixtureSize {
        width: width as u32,
        height: height as u32,
    };
    let patterns = [
        (
            "gradient",
            FixturePattern::SubpixelGradient {
                origin: 17,
                x_step: 19,
                y_step: 23,
            },
        ),
        (
            "random",
            FixturePattern::DeterministicNoise {
                seed: 0xE1D0_2026,
                low: 0,
                high: 255,
            },
        ),
        (
            "sparse",
            FixturePattern::CalibrationGrid {
                rows: 3,
                cols: 3,
                spacing: 5,
                dot_radius: 1,
                foreground: 255,
                background: 0,
            },
        ),
        (
            "dense",
            FixturePattern::Checkerboard {
                tile: 2,
                low: 0,
                high: 255,
            },
        ),
        (
            "equal_rows",
            FixturePattern::SubpixelGradient {
                origin: 31,
                x_step: 0,
                y_step: 29,
            },
        ),
        ("flat", FixturePattern::Solid(127)),
        (
            "camera_frame",
            FixturePattern::HoughLines {
                value: 220,
                background: 24,
            },
        ),
    ];

    for radius in [2usize, 3, 4] {
        for op in [MorphologyOp::Erode, MorphologyOp::Dilate] {
            for (pattern_name, pattern) in patterns {
                let mut src = FrameFixture::new(size)
                    .stride_padding(2)
                    .pattern(pattern)
                    .build_mask()
                    .expect("source");
                binarize_mask(&mut src, 128);
                let source = visible_mask_bytes(&src, width, height);
                let mut dst = FrameFixture::new(size)
                    .stride_padding(3)
                    .pattern(FixturePattern::Solid(0xA5))
                    .build_mask()
                    .expect("dst");
                let mut morphology = Morphology::new(MorphologyConfig { op, radius });

                morphology
                    .apply(MorphologyArgs {
                        src: &src,
                        dst: &mut dst,
                    })
                    .expect("morphology");

                assert_eq!(
                    visible_mask_bytes(&dst, width, height),
                    morphology_rect_oracle(&source, width, height, op, radius),
                    "{pattern_name} {op:?} radius {radius}"
                );
                assert_mask_padding(&dst, width, height, 3);
                assert!(morphology.scratch_capacity_bytes() >= width * height);
            }
        }
    }
}

#[test]
fn compound_morphology_reuses_temp_masks_between_frames() {
    let first = mask_frame(
        7,
        5,
        2,
        &[
            0, 0, 255, 0, 0, 0, 0, 0, 255, 255, 255, 0, 255, 0, 255, 255, 255, 255, 255, 0, 0, 0,
            255, 255, 255, 0, 0, 0, 0, 0, 255, 0, 0, 0, 0,
        ],
    );
    let second = mask_frame(
        7,
        5,
        2,
        &[
            0, 0, 0, 0, 0, 0, 0, 0, 255, 255, 255, 0, 0, 0, 0, 255, 255, 255, 0, 0, 0, 0, 255, 255,
            255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ],
    );
    let mut dst = mask_frame(7, 5, 2, &[0; 35]);
    let mut morphology = Morphology::new(MorphologyConfig {
        op: MorphologyOp::BlackHat,
        radius: 1,
    });

    morphology
        .apply(MorphologyArgs {
            src: &first,
            dst: &mut dst,
        })
        .expect("first blackhat");
    let temp_a_ptr = morphology
        .temp_a
        .as_ref()
        .and_then(|mask| mask.as_frame().planes().pop())
        .map(|plane| plane.data().as_ptr())
        .expect("temp a");
    let temp_b_ptr = morphology
        .temp_b
        .as_ref()
        .and_then(|mask| mask.as_frame().planes().pop())
        .map(|plane| plane.data().as_ptr())
        .expect("temp b");

    morphology
        .apply(MorphologyArgs {
            src: &second,
            dst: &mut dst,
        })
        .expect("second blackhat");

    assert_eq!(
        morphology
            .temp_a
            .as_ref()
            .and_then(|mask| mask.as_frame().planes().pop())
            .map(|plane| plane.data().as_ptr()),
        Some(temp_a_ptr)
    );
    assert_eq!(
        morphology
            .temp_b
            .as_ref()
            .and_then(|mask| mask.as_frame().planes().pop())
            .map(|plane| plane.data().as_ptr()),
        Some(temp_b_ptr)
    );
}

fn mask_frame(width: u32, height: u32, stride_padding: usize, pixels: &[u8]) -> MaskFrame {
    let mut mask = FrameFixture::new(FixtureSize { width, height })
        .stride_padding(stride_padding)
        .build_mask()
        .expect("mask");
    {
        let mut planes = mask.as_frame_mut().planes_mut();
        let mut plane = planes.pop().expect("plane");
        let stride = plane.stride();
        let width = width as usize;
        for (index, value) in pixels.iter().enumerate() {
            let y = index / width;
            let x = index % width;
            plane.data()[y * stride + x] = *value;
        }
    }
    mask
}

fn visible_mask_bytes(mask: &MaskFrame, width: usize, height: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(width * height);
    let plane = mask.as_frame().planes().pop().expect("plane");
    let stride = plane.stride();
    for y in 0..height {
        let start = y * stride;
        out.extend_from_slice(&plane.data()[start..start + width]);
    }
    out
}

fn binarize_mask(mask: &mut MaskFrame, threshold: u8) {
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            for byte in row.data() {
                *byte = if *byte >= threshold { 255 } else { 0 };
            }
        });
}

fn assert_mask_padding(mask: &MaskFrame, width: usize, height: usize, padding: usize) {
    let plane = mask.as_frame().planes().pop().expect("plane");
    let expected = vec![0xA5; padding];
    for y in 0..height {
        let row_padding = &plane.data()[y * plane.stride() + width..(y + 1) * plane.stride()];
        assert_eq!(row_padding, expected.as_slice());
    }
}

fn morphology_rect_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    op: MorphologyOp,
    radius: usize,
) -> Vec<u8> {
    match op {
        MorphologyOp::Erode => erode_rect_oracle(src, width, height, radius),
        MorphologyOp::Dilate => dilate_rect_oracle(src, width, height, radius),
        MorphologyOp::Open => {
            let eroded = erode_rect_oracle(src, width, height, radius);
            dilate_rect_oracle(&eroded, width, height, radius)
        }
        MorphologyOp::Close => {
            let dilated = dilate_rect_oracle(src, width, height, radius);
            erode_rect_oracle(&dilated, width, height, radius)
        }
        MorphologyOp::Gradient => {
            let eroded = erode_rect_oracle(src, width, height, radius);
            let dilated = dilate_rect_oracle(src, width, height, radius);
            subtract_mask_oracle(&dilated, &eroded)
        }
        MorphologyOp::TopHat => {
            let opened = morphology_rect_oracle(src, width, height, MorphologyOp::Open, radius);
            subtract_mask_oracle(src, &opened)
        }
        MorphologyOp::BlackHat => {
            let closed = morphology_rect_oracle(src, width, height, MorphologyOp::Close, radius);
            subtract_mask_oracle(&closed, src)
        }
    }
}

fn neighborhood_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    config: NeighborhoodConfig,
    majority: bool,
) -> Vec<u8> {
    let radius = config.radius as usize;
    if radius == 0 {
        return src.to_vec();
    }
    let mut out = vec![0; width * height];
    for y in 0..height {
        for x in 0..width {
            let x0 = x.saturating_sub(radius);
            let y0 = y.saturating_sub(radius);
            let x1 = x.saturating_add(radius).min(width.saturating_sub(1));
            let y1 = y.saturating_add(radius).min(height.saturating_sub(1));
            let mut sum = 0u32;
            for ny in y0..=y1 {
                for nx in x0..=x1 {
                    sum += u32::from(src[ny * width + nx] != 0);
                }
            }
            let current = src[y * width + x];
            out[y * width + x] = if majority {
                let threshold = if config.threshold == 0 {
                    (((x1 - x0 + 1) * (y1 - y0 + 1)) / 2 + 1) as u32
                } else {
                    config.threshold
                };
                if sum >= threshold { 255 } else { 0 }
            } else if current != 0 && sum <= config.threshold.max(1) {
                0
            } else {
                current
            };
        }
    }
    out
}

fn erode_rect_oracle(src: &[u8], width: usize, height: usize, radius: usize) -> Vec<u8> {
    let mut out = vec![0; width * height];
    for y in 0..height {
        for x in 0..width {
            if x < radius || y < radius || x + radius >= width || y + radius >= height {
                continue;
            }
            let mut keep = true;
            for yy in y - radius..=y + radius {
                for xx in x - radius..=x + radius {
                    keep &= src[yy * width + xx] != 0;
                }
            }
            out[y * width + x] = if keep { 255 } else { 0 };
        }
    }
    out
}

fn dilate_rect_oracle(src: &[u8], width: usize, height: usize, radius: usize) -> Vec<u8> {
    let mut out = vec![0; width * height];
    for y in 0..height {
        let y_min = y.saturating_sub(radius);
        let y_max = (y + radius).min(height - 1);
        for x in 0..width {
            let x_min = x.saturating_sub(radius);
            let x_max = (x + radius).min(width - 1);
            let mut set = false;
            for yy in y_min..=y_max {
                for xx in x_min..=x_max {
                    set |= src[yy * width + xx] != 0;
                }
            }
            out[y * width + x] = if set { 255 } else { 0 };
        }
    }
    out
}

fn subtract_mask_oracle(lhs: &[u8], rhs: &[u8]) -> Vec<u8> {
    lhs.iter()
        .zip(rhs)
        .map(|(lhs, rhs)| lhs.saturating_sub(*rhs))
        .collect()
}

fn downscale_average_oracle(src: &[u8], width: usize, height: usize, factor: usize) -> Vec<u8> {
    let dst_width = (width / factor).max(1);
    let dst_height = (height / factor).max(1);
    let mut out = vec![0; dst_width * dst_height];
    for dy in 0..dst_height {
        for dx in 0..dst_width {
            let mut sum = 0u32;
            let mut count = 0u32;
            for sy in dy * factor..(dy * factor + factor).min(height) {
                for sx in dx * factor..(dx * factor + factor).min(width) {
                    sum += u32::from(src[sy * width + sx]);
                    count += 1;
                }
            }
            out[dy * dst_width + dx] = if count == 0 { 0 } else { (sum / count) as u8 };
        }
    }
    out
}

fn distance_transform_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    metric: DistanceMetric,
) -> Vec<u8> {
    let background: Vec<(usize, usize)> = src
        .iter()
        .enumerate()
        .filter_map(|(index, &value)| (value == 0).then_some((index % width, index / width)))
        .collect();
    if background.is_empty() {
        return vec![255; width * height];
    }

    let mut out = vec![0; width * height];
    for y in 0..height {
        for x in 0..width {
            let index = y * width + x;
            if src[index] == 0 {
                continue;
            }
            let best = background
                .iter()
                .map(|&(bx, by)| metric_distance(x, y, bx, by, metric))
                .min()
                .unwrap_or(255);
            out[index] = best.min(255) as u8;
        }
    }
    out
}

fn signed_l2_bias128_oracle(src: &[u8], width: usize, height: usize) -> Vec<u8> {
    let inside = distance_transform_oracle(src, width, height, DistanceMetric::L2);
    let inverted = src
        .iter()
        .map(|&value| if value == 0 { 255 } else { 0 })
        .collect::<Vec<_>>();
    let outside = distance_transform_oracle(&inverted, width, height, DistanceMetric::L2);
    src.iter()
        .enumerate()
        .map(|(index, &value)| {
            if value == 0 {
                128u8.saturating_sub(outside[index].min(128))
            } else {
                128u8.saturating_add(inside[index].min(127))
            }
        })
        .collect()
}

fn metric_distance(x: usize, y: usize, bx: usize, by: usize, metric: DistanceMetric) -> u32 {
    let dx = x.abs_diff(bx) as u32;
    let dy = y.abs_diff(by) as u32;
    match metric {
        DistanceMetric::L1 => dx + dy,
        DistanceMetric::Chessboard => dx.max(dy),
        DistanceMetric::L2 | DistanceMetric::SignedL2Bias128 => {
            (((dx * dx + dy * dy) as f64).sqrt().round()) as u32
        }
    }
}

fn seeded_flood_fill_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    seed_x: usize,
    seed_y: usize,
    fill: u8,
) -> (Vec<u8>, u32) {
    let mut out = src.to_vec();
    let fill_value = if fill == 0 { 0 } else { 255 };
    let target_on = src[seed_y * width + seed_x] != 0;
    if target_on == (fill_value != 0) {
        return (out, 0);
    }

    let mut visited = vec![false; width * height];
    let mut queue = std::collections::VecDeque::from([(seed_x, seed_y)]);
    visited[seed_y * width + seed_x] = true;
    let mut count = 0u32;
    while let Some((x, y)) = queue.pop_front() {
        let index = y * width + x;
        if (src[index] != 0) != target_on {
            continue;
        }
        out[index] = fill_value;
        count += 1;

        let neighbors = [
            x.checked_sub(1).map(|nx| (nx, y)),
            (x + 1 < width).then_some((x + 1, y)),
            y.checked_sub(1).map(|ny| (x, ny)),
            (y + 1 < height).then_some((x, y + 1)),
        ];
        for neighbor in neighbors.into_iter().flatten() {
            let index = neighbor.1 * width + neighbor.0;
            if !visited[index] {
                visited[index] = true;
                queue.push_back(neighbor);
            }
        }
    }
    (out, count)
}

fn hole_fill_oracle(src: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut out = src.to_vec();
    let mut visited = vec![false; width * height];
    for y in 0..height {
        for x in 0..width {
            let index = y * width + x;
            if src[index] != 0 || visited[index] {
                continue;
            }
            let region = four_connected_region(src, width, height, x, y, false, &mut visited);
            let touches_border = region
                .iter()
                .any(|&(x, y)| x == 0 || y == 0 || x + 1 == width || y + 1 == height);
            if !touches_border {
                for (x, y) in region {
                    out[y * width + x] = 255;
                }
            }
        }
    }
    out
}

fn border_clear_oracle(src: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut out = src.to_vec();
    let mut visited = vec![false; width * height];
    for y in 0..height {
        for x in 0..width {
            let index = y * width + x;
            if src[index] == 0 || visited[index] {
                continue;
            }
            let region = four_connected_region(src, width, height, x, y, true, &mut visited);
            let touches_border = region
                .iter()
                .any(|&(x, y)| x == 0 || y == 0 || x + 1 == width || y + 1 == height);
            if touches_border {
                for (x, y) in region {
                    out[y * width + x] = 0;
                }
            }
        }
    }
    out
}

fn remove_small_noise_oracle(src: &[u8], width: usize, height: usize, max_area: u32) -> Vec<u8> {
    let mut out = src.to_vec();
    let mut visited = vec![false; width * height];
    for y in 0..height {
        for x in 0..width {
            let index = y * width + x;
            if src[index] == 0 || visited[index] {
                continue;
            }
            let region = four_connected_region(src, width, height, x, y, true, &mut visited);
            if region.len() as u32 <= max_area {
                for (x, y) in region {
                    out[y * width + x] = 0;
                }
            }
        }
    }
    out
}

fn remove_small_holes_oracle(src: &[u8], width: usize, height: usize, max_area: u32) -> Vec<u8> {
    let mut out = src.to_vec();
    let mut visited = vec![false; width * height];
    for y in 0..height {
        for x in 0..width {
            let index = y * width + x;
            if src[index] != 0 || visited[index] {
                continue;
            }
            let region = four_connected_region(src, width, height, x, y, false, &mut visited);
            let touches_border = region
                .iter()
                .any(|&(x, y)| x == 0 || y == 0 || x + 1 == width || y + 1 == height);
            if !touches_border && region.len() as u32 <= max_area {
                for (x, y) in region {
                    out[y * width + x] = 255;
                }
            }
        }
    }
    out
}

fn four_connected_region(
    src: &[u8],
    width: usize,
    height: usize,
    seed_x: usize,
    seed_y: usize,
    target_on: bool,
    visited: &mut [bool],
) -> Vec<(usize, usize)> {
    let mut region = Vec::new();
    let mut queue = std::collections::VecDeque::from([(seed_x, seed_y)]);
    visited[seed_y * width + seed_x] = true;
    while let Some((x, y)) = queue.pop_front() {
        if (src[y * width + x] != 0) != target_on {
            continue;
        }
        region.push((x, y));
        let neighbors = [
            x.checked_sub(1).map(|nx| (nx, y)),
            (x + 1 < width).then_some((x + 1, y)),
            y.checked_sub(1).map(|ny| (x, ny)),
            (y + 1 < height).then_some((x, y + 1)),
        ];
        for neighbor in neighbors.into_iter().flatten() {
            let index = neighbor.1 * width + neighbor.0;
            if !visited[index] {
                visited[index] = true;
                queue.push_back(neighbor);
            }
        }
    }
    region
}

#[test]
fn hit_or_miss_matches_foreground_background_kernel() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("src");
    src.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 2 {
                row.data()[1..=3].fill(255);
            }
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("dst");

    HitOrMiss::new(HitOrMissKernel::new(
        3,
        3,
        1,
        1,
        vec![
            HitOrMissValue::Any,
            HitOrMissValue::Background,
            HitOrMissValue::Any,
            HitOrMissValue::Foreground,
            HitOrMissValue::Foreground,
            HitOrMissValue::Foreground,
            HitOrMissValue::Any,
            HitOrMissValue::Background,
            HitOrMissValue::Any,
        ],
    ))
    .apply(HitOrMissArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("hit or miss");

    let rows = dst.as_frame().visible_rows(0).expect("rows");
    assert_eq!(rows.row(2).unwrap().data(), &[0, 0, 255, 0, 0]);
    assert!(rows.row(1).unwrap().data().iter().all(|value| *value == 0));
}

#[test]
fn morphological_reconstruction_expands_marker_under_mask_connectivity() {
    let mut marker = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("marker");
    marker
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 2 {
                row.data()[1] = 255;
            }
        });
    let mut mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 2 {
                row.data()[1..=3].fill(255);
            }
            if y == 3 {
                row.data()[4] = 255;
            }
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("dst");

    MorphologicalReconstruction::new(Connectivity::Four)
        .apply(MorphologicalReconstructionArgs {
            marker: &marker,
            mask: &mask,
            dst: &mut dst,
        })
        .expect("reconstruction");

    let rows = dst.as_frame().visible_rows(0).expect("rows");
    assert_eq!(rows.row(2).unwrap().data(), &[0, 255, 255, 255, 0]);
    assert_eq!(rows.row(3).unwrap().data(), &[0, 0, 0, 0, 0]);
}

#[test]
fn morphological_reconstruction_reuses_frontier_buffers_between_frames() {
    let mut marker = mask_frame(4, 4, 0, &[0, 0, 0, 0, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let mut mask = mask_frame(
        4,
        4,
        0,
        &[0, 255, 0, 0, 255, 255, 255, 0, 0, 255, 0, 0, 0, 0, 0, 0],
    );
    let mut dst = mask_frame(4, 4, 0, &[0; 16]);
    let mut reconstruction = MorphologicalReconstruction::new(Connectivity::Four);

    reconstruction
        .apply(MorphologicalReconstructionArgs {
            marker: &marker,
            mask: &mask,
            dst: &mut dst,
        })
        .expect("first reconstruction");
    let current_capacity = reconstruction.current.capacity();
    let queue_capacity = reconstruction.queue.capacity();
    assert!(current_capacity >= 16);
    assert!(queue_capacity >= 4);
    assert_eq!(
        reconstruction.scratch_capacity_bytes(),
        current_capacity + queue_capacity * std::mem::size_of::<u32>()
    );

    marker = mask_frame(4, 4, 0, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255, 0, 0, 0, 0, 0]);
    mask = mask_frame(4, 4, 0, &[0; 16]);
    reconstruction
        .apply(MorphologicalReconstructionArgs {
            marker: &marker,
            mask: &mask,
            dst: &mut dst,
        })
        .expect("second reconstruction");

    assert_eq!(reconstruction.current.capacity(), current_capacity);
    assert_eq!(reconstruction.queue.capacity(), queue_capacity);
    assert_eq!(visible_mask_bytes(&dst, 4, 4), vec![0; 16]);
}

#[test]
fn morphological_reconstruction_identical_marker_mask_uses_zero_scratch_copy() {
    let marker = mask_frame(4, 3, 0, &[0, 255, 0, 0, 255, 255, 255, 0, 0, 255, 0, 0]);
    let mask = mask_frame(4, 3, 0, &[0, 255, 0, 0, 255, 255, 255, 0, 0, 255, 0, 0]);
    let mut dst = mask_frame(4, 3, 0, &[0; 12]);
    let mut reconstruction = MorphologicalReconstruction::new(Connectivity::Four);

    reconstruction
        .apply(MorphologicalReconstructionArgs {
            marker: &marker,
            mask: &mask,
            dst: &mut dst,
        })
        .expect("reconstruction");

    assert_eq!(
        visible_mask_bytes(&dst, 4, 3),
        vec![0, 255, 0, 0, 255, 255, 255, 0, 0, 255, 0, 0]
    );
    assert_eq!(reconstruction.scratch_capacity_bytes(), 0);
}

#[test]
fn morphology_open_removes_isolated_pixel() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("src");
    src.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 2 {
                row.data()[2] = 255;
            }
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("dst");

    Morphology::new(MorphologyConfig {
        op: MorphologyOp::Open,
        radius: 1,
    })
    .apply(MorphologyArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("open");

    assert!(
        dst.as_frame()
            .planes()
            .pop()
            .expect("dst plane")
            .data()
            .iter()
            .all(|value| *value == 0)
    );
}

#[test]
fn gradient_gate_reuses_work_masks_between_frames() {
    let gray = mask_frame(
        4,
        4,
        0,
        &[0, 0, 0, 0, 0, 255, 255, 0, 0, 255, 255, 0, 0, 0, 0, 0],
    );
    let mut mask = mask_frame(4, 4, 0, &[255; 16]);
    let mut gate = GradientGate::new(GradientGateConfig {
        radius: 2,
        min_gradient: 8,
    });

    gate.apply(GradientGateArgs {
        mask: &mut mask,
        gray: gray.as_frame(),
    })
    .expect("gradient gate");
    let gray_ptr = gate
        .gray_mask
        .as_ref()
        .expect("gray mask")
        .as_frame()
        .planes()
        .pop()
        .expect("gray plane")
        .data()
        .as_ptr();
    let gradient_ptr = gate
        .gradient
        .as_ref()
        .expect("gradient")
        .as_frame()
        .planes()
        .pop()
        .expect("gradient plane")
        .data()
        .as_ptr();
    let eroded_ptr = gate
        .morphology
        .temp_a
        .as_ref()
        .expect("eroded")
        .as_frame()
        .planes()
        .pop()
        .expect("eroded plane")
        .data()
        .as_ptr();
    let dilated_ptr = gate
        .morphology
        .temp_b
        .as_ref()
        .expect("dilated")
        .as_frame()
        .planes()
        .pop()
        .expect("dilated plane")
        .data()
        .as_ptr();
    assert!(gate.scratch_capacity_bytes() >= 64);

    let mut next_mask = mask_frame(4, 4, 0, &[255; 16]);
    gate.apply(GradientGateArgs {
        mask: &mut next_mask,
        gray: gray.as_frame(),
    })
    .expect("second gradient gate");

    assert_eq!(
        gate.gray_mask
            .as_ref()
            .expect("gray mask")
            .as_frame()
            .planes()
            .pop()
            .expect("gray plane")
            .data()
            .as_ptr(),
        gray_ptr
    );
    assert_eq!(
        gate.gradient
            .as_ref()
            .expect("gradient")
            .as_frame()
            .planes()
            .pop()
            .expect("gradient plane")
            .data()
            .as_ptr(),
        gradient_ptr
    );
    assert_eq!(
        gate.morphology
            .temp_a
            .as_ref()
            .expect("eroded")
            .as_frame()
            .planes()
            .pop()
            .expect("eroded plane")
            .data()
            .as_ptr(),
        eroded_ptr
    );
    assert_eq!(
        gate.morphology
            .temp_b
            .as_ref()
            .expect("dilated")
            .as_frame()
            .planes()
            .pop()
            .expect("dilated plane")
            .data()
            .as_ptr(),
        dilated_ptr
    );
}

#[test]
fn gradient_gate_applies_thresholded_local_gradient_mask() {
    let gray = mask_frame(
        5,
        5,
        0,
        &[
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ],
    );
    let mut mask = mask_frame(5, 5, 0, &[255; 25]);

    GradientGate::new(GradientGateConfig {
        radius: 1,
        min_gradient: 8,
    })
    .apply(GradientGateArgs {
        mask: &mut mask,
        gray: gray.as_frame(),
    })
    .expect("gradient gate");

    assert_eq!(
        visible_mask_bytes(&mask, 5, 5),
        vec![
            255, 255, 255, 255, 255, 255, 0, 0, 0, 255, 255, 0, 0, 0, 255, 255, 0, 0, 0, 255, 255,
            255, 255, 255, 255,
        ]
    );
}

#[test]
fn hole_fill_fills_enclosed_zero_regions_without_touching_border_background() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (1..=3).contains(&y) {
                row.data()[1..=3].fill(255);
            }
            if y == 2 {
                row.data()[2] = 0;
            }
        });

    let mut fill = HoleFill::new();
    fill.apply(MaskInPlaceArgs { mask: &mut mask })
        .expect("hole fill");

    assert_eq!(fill.scratch_diagnostics().named_regions, 1);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..5], &[0, 0, 0, 0, 0]);
    assert_eq!(&plane.data()[5..6], &[0xA5]);
    assert_eq!(&plane.data()[6..11], &[0, 255, 255, 255, 0]);
    assert_eq!(&plane.data()[12..17], &[0, 255, 255, 255, 0]);
    assert_eq!(&plane.data()[18..23], &[0, 255, 255, 255, 0]);
    assert_eq!(&plane.data()[24..29], &[0, 0, 0, 0, 0]);
}

#[test]
fn hole_fill_uses_zero_scratch_when_border_has_no_background() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .pattern(FixturePattern::Solid(255))
    .stride_padding(1)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 2 {
                row.data()[2] = 0;
            }
        });

    let mut fill = HoleFill::new();
    fill.apply(MaskInPlaceArgs { mask: &mut mask })
        .expect("hole fill");

    assert_eq!(fill.scratch_diagnostics().peak_capacity_bytes, 0);
    assert!(
        visible_mask_bytes(&mask, 5, 5)
            .iter()
            .all(|&value| value == 255)
    );
}

#[test]
fn hole_fill_preserves_background_connected_to_border() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1..=2].fill(255);
            }
        });

    HoleFill::new()
        .apply(MaskInPlaceArgs { mask: &mut mask })
        .expect("hole fill");

    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(plane.data(), &[0, 0, 0, 0, 0, 255, 255, 0, 0, 0, 0, 0]);
}

#[test]
fn border_clear_removes_foreground_connected_to_border() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 4,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| match y {
            0 => row.data()[0..=2].fill(255),
            1 => {
                row.data()[1] = 255;
                row.data()[3] = 255;
            }
            2 => row.data()[3] = 255,
            _ => {}
        });

    let mut clear = BorderClear::new();
    clear
        .apply(MaskInPlaceArgs { mask: &mut mask })
        .expect("border clear");

    assert_eq!(clear.scratch_diagnostics().named_regions, 1);
    assert_eq!(
        clear.scratch_capacity_bytes(),
        clear.scratch_diagnostics().peak_capacity_bytes
    );
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..5], &[0, 0, 0, 0, 0]);
    assert_eq!(&plane.data()[5..6], &[0xA5]);
    assert_eq!(&plane.data()[6..11], &[0, 0, 0, 255, 0]);
    assert_eq!(&plane.data()[12..17], &[0, 0, 0, 255, 0]);
    assert_eq!(&plane.data()[18..23], &[0, 0, 0, 0, 0]);
}

#[test]
fn border_clear_uses_four_connected_border_policy() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 0 {
                row.data()[0] = 255;
            }
            if y == 1 {
                row.data()[1] = 255;
            }
        });

    BorderClear::new()
        .apply(MaskInPlaceArgs { mask: &mut mask })
        .expect("border clear");

    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(plane.data(), &[0, 0, 0, 0, 255, 0, 0, 0, 0]);
}

#[test]
fn hole_fill_matches_full_mask_four_connected_oracle() {
    let source = [
        0, 0, 0, 0, 0, 0, 0, 255, 255, 255, 0, 255, 0, 255, 0, 255, 0, 255, 0, 255, 255, 255, 255,
        255, 0, 0, 0, 0, 0, 0,
    ];
    let mut mask = mask_frame(6, 5, 2, &source);

    HoleFill::new()
        .apply(MaskInPlaceArgs { mask: &mut mask })
        .expect("hole fill");

    assert_eq!(
        visible_mask_bytes(&mask, 6, 5),
        hole_fill_oracle(&source, 6, 5)
    );
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[6..8], &[0xA5, 0xA5]);
}

#[test]
fn border_clear_matches_full_mask_four_connected_oracle() {
    let source = [
        255, 255, 0, 0, 0, 255, 0, 255, 0, 255, 255, 0, 0, 255, 0, 0, 255, 0, 0, 0, 255, 255, 255,
        0, 255, 0, 0, 0, 0, 0,
    ];
    let mut mask = mask_frame(6, 5, 2, &source);

    BorderClear::new()
        .apply(MaskInPlaceArgs { mask: &mut mask })
        .expect("border clear");

    assert_eq!(
        visible_mask_bytes(&mask, 6, 5),
        border_clear_oracle(&source, 6, 5)
    );
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[38..40], &[0xA5, 0xA5]);
}

#[test]
fn mask_topology_and_morphology_edge_cases_match_oracles() {
    let empty = [0; 12];
    let mut empty_holes = mask_frame(4, 3, 2, &empty);
    HoleFill::new()
        .apply(MaskInPlaceArgs {
            mask: &mut empty_holes,
        })
        .expect("empty hole fill");
    assert_eq!(
        visible_mask_bytes(&empty_holes, 4, 3),
        hole_fill_oracle(&empty, 4, 3)
    );

    let full = [255; 12];
    let mut full_clear = mask_frame(4, 3, 2, &full);
    BorderClear::new()
        .apply(MaskInPlaceArgs {
            mask: &mut full_clear,
        })
        .expect("full border clear");
    assert_eq!(
        visible_mask_bytes(&full_clear, 4, 3),
        border_clear_oracle(&full, 4, 3)
    );

    let one_row = [0, 255, 0, 255, 255];
    let row_src = mask_frame(5, 1, 2, &one_row);
    for op in [MorphologyOp::Dilate, MorphologyOp::Erode] {
        let mut dst = mask_frame(5, 1, 1, &[0; 5]);
        Morphology::new(MorphologyConfig { op, radius: 1 })
            .apply(MorphologyArgs {
                src: &row_src,
                dst: &mut dst,
            })
            .expect("one-row morphology");
        assert_eq!(
            visible_mask_bytes(&dst, 5, 1),
            morphology_rect_oracle(&one_row, 5, 1, op, 1),
            "one-row {op:?}"
        );
    }

    let one_column = [0, 255, 0, 255, 255];
    let column_src = mask_frame(1, 5, 2, &one_column);
    for op in [MorphologyOp::Dilate, MorphologyOp::Erode] {
        let mut dst = mask_frame(1, 5, 1, &[0; 5]);
        Morphology::new(MorphologyConfig { op, radius: 1 })
            .apply(MorphologyArgs {
                src: &column_src,
                dst: &mut dst,
            })
            .expect("one-column morphology");
        assert_eq!(
            visible_mask_bytes(&dst, 1, 5),
            morphology_rect_oracle(&one_column, 1, 5, op, 1),
            "one-column {op:?}"
        );
    }
}

#[test]
fn neighborhood_filters_reuse_output_storage_between_frames() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 8,
        height: 4,
    })
    .pattern(FixturePattern::Checkerboard {
        tile: 1,
        low: 0,
        high: 255,
    })
    .build_mask()
    .expect("mask");
    let mut majority = MajorityFilter::new(NeighborhoodConfig {
        radius: 1,
        threshold: 0,
    });

    majority
        .apply(MaskInPlaceArgs { mask: &mut mask })
        .expect("majority first");
    let integral_capacity = majority.integral.capacity();
    let output_capacity = majority.output.capacity();

    majority
        .apply(MaskInPlaceArgs { mask: &mut mask })
        .expect("majority second");

    assert_eq!(majority.integral.capacity(), integral_capacity);
    assert_eq!(majority.output.capacity(), output_capacity);
    assert_eq!(
        majority.scratch_capacity_bytes(),
        integral_capacity * std::mem::size_of::<u32>() + output_capacity
    );
    assert_eq!(majority.output.len(), 16);

    let mut sparse = SparsePruner::new(NeighborhoodConfig {
        radius: 1,
        threshold: 2,
    });
    sparse
        .apply(MaskInPlaceArgs { mask: &mut mask })
        .expect("sparse pruner");
    assert_eq!(
        sparse.scratch_capacity_bytes(),
        sparse.integral.capacity() * std::mem::size_of::<u32>() + sparse.output.capacity()
    );
    assert_eq!(sparse.output.len(), 16);
}

#[test]
fn neighborhood_filters_match_oracles_across_bench_fixture_patterns() {
    let width = 16usize;
    let height = 12usize;
    let size = FixtureSize {
        width: width as u32,
        height: height as u32,
    };
    let patterns = [
        (
            "gradient",
            FixturePattern::SubpixelGradient {
                origin: 17,
                x_step: 19,
                y_step: 23,
            },
        ),
        (
            "random",
            FixturePattern::DeterministicNoise {
                seed: 0xE1D0_2026,
                low: 0,
                high: 255,
            },
        ),
        (
            "sparse",
            FixturePattern::CalibrationGrid {
                rows: 2,
                cols: 2,
                spacing: 5,
                dot_radius: 1,
                foreground: 255,
                background: 0,
            },
        ),
        (
            "dense",
            FixturePattern::Checkerboard {
                tile: 2,
                low: 0,
                high: 255,
            },
        ),
        (
            "equal_rows",
            FixturePattern::SubpixelGradient {
                origin: 31,
                x_step: 0,
                y_step: 29,
            },
        ),
        ("flat", FixturePattern::Solid(127)),
        (
            "camera_frame",
            FixturePattern::HoughLines {
                value: 220,
                background: 24,
            },
        ),
    ];
    let majority_config = NeighborhoodConfig {
        radius: 1,
        threshold: 0,
    };
    let sparse_config = NeighborhoodConfig {
        radius: 1,
        threshold: 2,
    };

    for (pattern_name, pattern) in patterns {
        let mut majority = FrameFixture::new(size)
            .stride_padding(2)
            .pattern(pattern)
            .build_mask()
            .expect("majority");
        binarize_mask(&mut majority, 128);
        let majority_source = visible_mask_bytes(&majority, width, height);
        let expected_majority =
            neighborhood_oracle(&majority_source, width, height, majority_config, true);

        MajorityFilter::new(majority_config)
            .apply(MaskInPlaceArgs {
                mask: &mut majority,
            })
            .expect("majority");

        assert_eq!(
            visible_mask_bytes(&majority, width, height),
            expected_majority,
            "{pattern_name} majority"
        );
        assert_mask_padding(&majority, width, height, 2);

        let mut sparse = FrameFixture::new(size)
            .stride_padding(3)
            .pattern(pattern)
            .build_mask()
            .expect("sparse");
        binarize_mask(&mut sparse, 128);
        let sparse_source = visible_mask_bytes(&sparse, width, height);
        let expected_sparse =
            neighborhood_oracle(&sparse_source, width, height, sparse_config, false);

        SparsePruner::new(sparse_config)
            .apply(MaskInPlaceArgs { mask: &mut sparse })
            .expect("sparse");

        assert_eq!(
            visible_mask_bytes(&sparse, width, height),
            expected_sparse,
            "{pattern_name} sparse"
        );
        assert_mask_padding(&sparse, width, height, 3);
    }
}

#[test]
fn downscale_factor_two_averages_visible_blocks_without_padding() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .stride_padding(1)
    .build_mask()
    .expect("src");
    src.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..4 {
                row.data()[x] = (y * 40 + x * 10) as u8;
            }
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .stride_padding(1)
    .build_mask()
    .expect("dst");

    MaskDownscale::new(MaskDownscaleConfig { factor: 2 })
        .apply(MaskDownscaleArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("downscale");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..2], &[25, 45]);
    assert_eq!(plane.data()[2], 0xA5);
    assert_eq!(&plane.data()[3..5], &[105, 125]);
    assert_eq!(plane.data()[5], 0xA5);
}

#[test]
fn downscale_matches_block_average_oracles_for_factor_modes() {
    let source = [
        3, 17, 29, 43, 61, 71, 83, 97, 109, 127, 139, 149, 163, 181, 193, 211, 223, 227, 239, 251,
        5, 15, 25, 35, 45, 55, 65, 75, 85, 95, 105, 115, 125, 135, 145,
    ];
    let src = mask_frame(7, 5, 4, &source);

    for (factor, dst_width, dst_height) in [(2, 3, 2), (3, 2, 1)] {
        let mut dst = mask_frame(
            dst_width as u32,
            dst_height as u32,
            3,
            &vec![0; dst_width * dst_height],
        );
        MaskDownscale::new(MaskDownscaleConfig { factor })
            .apply(MaskDownscaleArgs {
                src: &src,
                dst: &mut dst,
            })
            .expect("downscale");

        assert_eq!(
            visible_mask_bytes(&dst, dst_width, dst_height),
            downscale_average_oracle(&source, 7, 5, factor as usize),
            "factor {factor}"
        );
    }
}

#[test]
fn downscale_preserves_padding_on_one_column_odd_factor_frames() {
    let source = [9, 30, 60, 90, 120];
    let src = mask_frame(1, 5, 3, &source);
    let mut dst = mask_frame(1, 1, 4, &[0xA5]);

    MaskDownscale::new(MaskDownscaleConfig { factor: 3 })
        .apply(MaskDownscaleArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("downscale one-column odd factor");

    assert_eq!(
        visible_mask_bytes(&dst, 1, 1),
        downscale_average_oracle(&source, 1, 5, 3)
    );
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[1..plane.stride()], &[0xA5; 4]);
}

#[test]
fn seeded_flood_fill_replaces_connected_seed_region_only() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| match y {
            0 => row.data()[0..=1].fill(255),
            1 => {
                row.data()[1] = 255;
                row.data()[3] = 255;
            }
            _ => row.data()[3] = 255,
        });

    let mut flood = SeededFloodFill::new(SeededFloodFillConfig { fill: 0 });
    let filled = flood
        .apply(SeededFloodFillArgs {
            mask: &mut mask,
            seed_x: 1,
            seed_y: 0,
        })
        .expect("flood fill");

    assert_eq!(filled, 3);
    assert_eq!(flood.diagnostics().filled_pixels, 3);
    assert!(flood.diagnostics().queue_high_water > 0);
    assert_eq!(flood.scratch_diagnostics().named_regions, 1);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..5], &[0, 0, 0, 0, 0]);
    assert_eq!(&plane.data()[5..6], &[0xA5]);
    assert_eq!(&plane.data()[6..11], &[0, 0, 0, 255, 0]);
    assert_eq!(&plane.data()[12..17], &[0, 0, 0, 255, 0]);
}

#[test]
fn seeded_flood_fill_can_fill_background_region() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[2] = 255;
            if y == 1 {
                row.data()[0] = 255;
            }
        });

    let filled = SeededFloodFill::new(SeededFloodFillConfig { fill: 255 })
        .apply(SeededFloodFillArgs {
            mask: &mut mask,
            seed_x: 0,
            seed_y: 0,
        })
        .expect("flood fill");

    assert_eq!(filled, 5);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(
        plane.data(),
        &[255, 255, 255, 0, 255, 255, 255, 0, 255, 255, 255, 0]
    );
}

#[test]
fn seeded_flood_fill_roi_limits_connected_region_to_window() {
    let source = [255; 15];
    let mut mask = mask_frame(5, 3, 1, &source);

    let mut flood = SeededFloodFill::new(SeededFloodFillConfig { fill: 0 });
    let filled = flood
        .apply_roi(SeededFloodFillRoiArgs {
            mask: &mut mask,
            seed_x: 2,
            seed_y: 1,
            roi: FrameRoi {
                x: 1,
                y: 1,
                width: 3,
                height: 1,
            },
        })
        .expect("roi flood fill");

    assert_eq!(filled, 3);
    assert_eq!(
        visible_mask_bytes(&mask, 5, 3),
        vec![
            255, 255, 255, 255, 255, 255, 0, 0, 0, 255, 255, 255, 255, 255, 255,
        ]
    );
    assert_eq!(flood.diagnostics().filled_pixels, 3);
}

#[test]
fn seeded_flood_fill_roi_rejects_seed_outside_window() {
    let source = [255; 9];
    let mut mask = mask_frame(3, 3, 0, &source);

    let result =
        SeededFloodFill::new(SeededFloodFillConfig { fill: 0 }).apply_roi(SeededFloodFillRoiArgs {
            mask: &mut mask,
            seed_x: 0,
            seed_y: 0,
            roi: FrameRoi {
                x: 1,
                y: 1,
                width: 1,
                height: 1,
            },
        });

    assert!(matches!(
        result,
        Err(EidosError::InvalidFrameDescriptor {
            reason: "flood fill seed is outside ROI bounds",
        })
    ));
}

#[test]
fn seeded_flood_fill_matches_full_mask_four_connected_oracle() {
    let source = [
        255, 255, 0, 0, 255, 0, 0, 255, 0, 255, 255, 0, 255, 0, 0, 0, 255, 0, 255, 255, 0, 255, 0,
        0, 0, 255, 255, 255, 0, 255,
    ];
    let mut mask = mask_frame(6, 5, 2, &source);
    let (expected, expected_count) = seeded_flood_fill_oracle(&source, 6, 5, 4, 0, 0);

    let filled = SeededFloodFill::new(SeededFloodFillConfig { fill: 0 })
        .apply(SeededFloodFillArgs {
            mask: &mut mask,
            seed_x: 4,
            seed_y: 0,
        })
        .expect("flood fill");

    assert_eq!(filled, expected_count);
    assert_eq!(visible_mask_bytes(&mask, 6, 5), expected);

    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[6..8], &[0xA5, 0xA5]);
    assert_eq!(&plane.data()[38..40], &[0xA5, 0xA5]);
}

#[test]
fn flood_fill_output_modes_write_fill_copy_and_mask_results() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .build_mask()
    .expect("src");
    src.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y <= 1 {
                row.data()[0..=1].fill(255);
            }
            row.data()[3] = 255;
        });
    let mut fill = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .build_mask()
    .expect("fill");
    let mut copy = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .build_mask()
    .expect("copy");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .build_mask()
    .expect("mask");
    let mut flood = SeededFloodFill::new(SeededFloodFillConfig { fill: 0 });

    assert_eq!(
        flood
            .apply_output(
                FloodFillOutputMode::Fill { value: 0 },
                FloodFillOutputArgs {
                    src: &src,
                    dst: &mut fill,
                    seed_x: 0,
                    seed_y: 0,
                },
            )
            .expect("fill output"),
        4
    );
    flood
        .apply_output(
            FloodFillOutputMode::Copy,
            FloodFillOutputArgs {
                src: &src,
                dst: &mut copy,
                seed_x: 0,
                seed_y: 0,
            },
        )
        .expect("copy output");
    flood
        .apply_output(
            FloodFillOutputMode::Mask,
            FloodFillOutputArgs {
                src: &src,
                dst: &mut mask,
                seed_x: 0,
                seed_y: 0,
            },
        )
        .expect("mask output");

    assert_eq!(
        fill.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[0, 0, 0, 0]
    );
    assert_eq!(
        copy.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[255, 255, 0, 0]
    );
    assert_eq!(
        mask.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[255, 255, 0, 0]
    );
}

#[test]
fn flood_fill_copy_paths_use_bitset_visited_scratch() {
    let width = 17u32;
    let height = 9u32;
    let mut src = FrameFixture::new(FixtureSize { width, height })
        .build_mask()
        .expect("src");
    src.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (2..=6).contains(&y) {
                row.data()[3..=13].fill(255);
            }
        });
    let mut dst = FrameFixture::new(FixtureSize { width, height })
        .build_mask()
        .expect("dst");
    let mut flood = SeededFloodFill::new(SeededFloodFillConfig { fill: 0 });

    let filled = flood
        .apply_output(
            FloodFillOutputMode::Copy,
            FloodFillOutputArgs {
                src: &src,
                dst: &mut dst,
                seed_x: 3,
                seed_y: 2,
            },
        )
        .expect("copy output");

    assert_eq!(filled, 55);
    assert_eq!(flood.diagnostics().filled_pixels, 55);
    assert_eq!(flood.diagnostics().queue_high_water, 5);
    let diagnostics = flood.scratch_diagnostics();
    let visited = diagnostics
        .named_region_details
        .iter()
        .find(|region| region.name == "seeded-flood-fill-output-visited-bitset")
        .expect("visited bitset region");
    assert_eq!(
        visited.live_bytes,
        (width as usize).div_ceil(8) * height as usize
    );
}

#[test]
fn tolerance_luma_flood_fill_uses_frame_luma_policy() {
    let frame = FrameFixture::new(FixtureSize {
        width: 5,
        height: 1,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("frame");
    let mut dst = FrameFixture::new(FixtureSize {
        width: 5,
        height: 1,
    })
    .build_mask()
    .expect("dst");
    let mut flood = ToleranceLumaFloodFill::new(LumaFloodFillConfig {
        tolerance: 1,
        output: FloodFillOutputMode::Copy,
    });

    let filled = flood
        .apply(LumaFloodFillArgs {
            src: &frame,
            dst: &mut dst,
            seed_x: 1,
            seed_y: 0,
        })
        .expect("luma flood");

    assert_eq!(filled, 3);
    assert_eq!(flood.diagnostics().filled_pixels, 3);
    assert_eq!(flood.diagnostics().queue_high_water, 1);
    assert_eq!(
        dst.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[0, 1, 2, 0, 0]
    );
    for fourcc in [
        eidos_core::FourCc::RGGB,
        eidos_core::FourCc::BGGR,
        eidos_core::FourCc::GBRG,
        eidos_core::FourCc::GRBG,
    ] {
        assert_eq!(
            MaskLumaFormatPolicy::for_fourcc(fourcc),
            MaskLumaFormatPolicy::UnsupportedBayer,
            "{fourcc:?}"
        );
    }
    for fourcc in [
        eidos_core::FourCc::R16,
        eidos_core::FourCc::D32F,
        eidos_core::FourCc::RG48,
        eidos_core::FourCc::BG48,
    ] {
        assert_eq!(
            MaskLumaFormatPolicy::for_fourcc(fourcc),
            MaskLumaFormatPolicy::UnsupportedHighBitDepth,
            "{fourcc:?}"
        );
    }
    assert_eq!(
        MaskLumaFormatPolicy::for_fourcc(eidos_core::FourCc::BGR3),
        MaskLumaFormatPolicy::SupportedLumaAccess
    );
}

#[test]
fn distance_transform_writes_l1_distances_for_foreground() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("src");
    src.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (1..=3).contains(&y) {
                row.data()[1..=3].fill(255);
            }
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .stride_padding(1)
    .build_mask()
    .expect("dst");

    let mut distance = DistanceTransform::new();
    distance
        .apply(DistanceTransformArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("distance transform");

    assert_eq!(distance.scratch_diagnostics().named_regions, 1);
    assert_eq!(distance.scratch_diagnostics().peak_capacity_bytes, 25);
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..5], &[0, 0, 0, 0, 0]);
    assert_eq!(&plane.data()[5..6], &[0xA5]);
    assert_eq!(&plane.data()[6..11], &[0, 1, 1, 1, 0]);
    assert_eq!(&plane.data()[12..17], &[0, 1, 2, 1, 0]);
    assert_eq!(&plane.data()[18..23], &[0, 1, 1, 1, 0]);
    assert_eq!(&plane.data()[24..29], &[0, 0, 0, 0, 0]);
}

#[test]
fn distance_transform_l1_reuses_contiguous_output_as_u8_storage() {
    let source = [
        0, 255, 255, 0, 255, 255, 255, 255, 0, 255, 255, 255, 0, 255, 255, 255, 255, 255, 255, 255,
        0, 255, 255, 255, 255, 255, 255, 0, 255, 255,
    ];
    let src = mask_frame(6, 5, 0, &source);
    let mut dst = mask_frame(6, 5, 0, &[0xA5; 30]);

    let mut distance = DistanceTransform::new();
    distance
        .apply_metric(
            DistanceMetric::L1,
            DistanceTransformArgs {
                src: &src,
                dst: &mut dst,
            },
        )
        .expect("distance transform");

    assert_eq!(distance.scratch_diagnostics().peak_capacity_bytes, 0);
    assert_eq!(
        visible_mask_bytes(&dst, 6, 5),
        distance_transform_oracle(&source, 6, 5, DistanceMetric::L1)
    );
}

#[test]
fn distance_transform_supports_chessboard_and_l2_metrics_and_label_policy() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("src");
    src.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (1..=3).contains(&y) {
                row.data()[1..=3].fill(255);
            }
        });
    let mut chess = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("chess");
    let mut l2 = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("l2");

    let mut distance = DistanceTransform::new();
    assert_eq!(distance.label_policy(), DistanceLabelPolicy::NotProduced);
    distance
        .apply_metric(
            DistanceMetric::Chessboard,
            DistanceTransformArgs {
                src: &src,
                dst: &mut chess,
            },
        )
        .expect("chessboard");
    distance
        .apply_metric(
            DistanceMetric::L2,
            DistanceTransformArgs {
                src: &src,
                dst: &mut l2,
            },
        )
        .expect("l2");

    assert_eq!(
        chess
            .as_frame()
            .visible_rows(0)
            .unwrap()
            .row(2)
            .unwrap()
            .data()[2],
        2
    );
    assert_eq!(
        l2.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(2)
            .unwrap()
            .data()[2],
        2
    );
}

#[test]
fn distance_transform_uses_zero_scratch_for_constant_masks() {
    for (pattern, expected) in [
        (FixturePattern::Solid(0), 0),
        (FixturePattern::Solid(255), 255),
    ] {
        for metric in [
            DistanceMetric::L1,
            DistanceMetric::Chessboard,
            DistanceMetric::L2,
        ] {
            let src = FrameFixture::new(FixtureSize {
                width: 5,
                height: 4,
            })
            .pattern(pattern)
            .build_mask()
            .expect("src");
            let mut dst = FrameFixture::new(FixtureSize {
                width: 5,
                height: 4,
            })
            .stride_padding(2)
            .build_mask()
            .expect("dst");

            let mut distance = DistanceTransform::new();
            distance
                .apply_metric(
                    metric,
                    DistanceTransformArgs {
                        src: &src,
                        dst: &mut dst,
                    },
                )
                .expect("distance transform");

            assert_eq!(distance.scratch_diagnostics().peak_capacity_bytes, 0);
            assert_eq!(visible_mask_bytes(&dst, 5, 4), vec![expected; 20]);
        }
    }
}

#[test]
fn distance_transform_metrics_match_full_mask_oracles() {
    let source = [
        0, 255, 255, 0, 255, 255, 255, 255, 0, 255, 255, 255, 0, 255, 255, 255, 255, 255, 255, 255,
        0, 255, 255, 255, 255, 255, 255, 0, 255, 255,
    ];
    let src = mask_frame(6, 5, 2, &source);
    let mut distance = DistanceTransform::new();

    for metric in [
        DistanceMetric::L1,
        DistanceMetric::Chessboard,
        DistanceMetric::L2,
    ] {
        let mut dst = mask_frame(6, 5, 3, &[0; 30]);
        distance
            .apply_metric(
                metric,
                DistanceTransformArgs {
                    src: &src,
                    dst: &mut dst,
                },
            )
            .expect("distance transform");

        assert_eq!(
            visible_mask_bytes(&dst, 6, 5),
            distance_transform_oracle(&source, 6, 5, metric),
            "metric {metric:?}"
        );
    }
}

#[test]
fn distance_transform_l2_rounds_exact_euclidean_distances() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .pattern(FixturePattern::Solid(255))
    .build_mask()
    .expect("src");
    src.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 2 {
                row.data()[2] = 0;
            }
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("dst");

    DistanceTransform::new()
        .apply_metric(
            DistanceMetric::L2,
            DistanceTransformArgs {
                src: &src,
                dst: &mut dst,
            },
        )
        .expect("l2");

    let rows = dst.as_frame().visible_rows(0).expect("rows");
    assert_eq!(rows.row(0).unwrap().data(), &[3, 2, 2, 2, 3]);
    assert_eq!(rows.row(1).unwrap().data(), &[2, 1, 1, 1, 2]);
    assert_eq!(rows.row(2).unwrap().data(), &[2, 1, 0, 1, 2]);
    assert_eq!(rows.row(3).unwrap().data(), &[2, 1, 1, 1, 2]);
    assert_eq!(rows.row(4).unwrap().data(), &[3, 2, 2, 2, 3]);
}

#[test]
fn signed_distance_transform_l2_bias128_encodes_inside_and_outside() {
    let source = [
        0, 0, 0, 0, 0, 0, 255, 255, 255, 0, 0, 255, 255, 255, 0, 0, 255, 255, 255, 0, 0, 0, 0, 0, 0,
    ];
    let src = mask_frame(5, 5, 0, &source);
    let mut dst = mask_frame(5, 5, 2, &[0xA5; 25]);

    let mut distance = DistanceTransform::new();
    distance
        .apply_metric(
            DistanceMetric::SignedL2Bias128,
            DistanceTransformArgs {
                src: &src,
                dst: &mut dst,
            },
        )
        .expect("signed l2");

    assert!(distance.signed_inverted.is_some());
    assert!(distance.signed_inside.is_some());
    assert_eq!(distance.retained_temp_capacity_bytes(), 50);
    assert_eq!(
        visible_mask_bytes(&dst, 5, 5),
        signed_l2_bias128_oracle(&source, 5, 5)
    );
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    for y in 0..5 {
        let padding = y * 7 + 5;
        assert_eq!(&plane.data()[padding..padding + 2], &[0xA5, 0xA5]);
    }
}

#[test]
fn distance_transform_l2_matches_oracle_across_bench_fixture_patterns() {
    let width = 15usize;
    let height = 11usize;
    let size = FixtureSize {
        width: width as u32,
        height: height as u32,
    };
    let patterns = [
        (
            "gradient",
            FixturePattern::SubpixelGradient {
                origin: 17,
                x_step: 19,
                y_step: 23,
            },
        ),
        (
            "random",
            FixturePattern::DeterministicNoise {
                seed: 0xE1D0_2026,
                low: 0,
                high: 255,
            },
        ),
        (
            "sparse",
            FixturePattern::CalibrationGrid {
                rows: 2,
                cols: 2,
                spacing: 5,
                dot_radius: 1,
                foreground: 255,
                background: 0,
            },
        ),
        (
            "dense",
            FixturePattern::Checkerboard {
                tile: 2,
                low: 0,
                high: 255,
            },
        ),
        (
            "equal_rows",
            FixturePattern::SubpixelGradient {
                origin: 31,
                x_step: 0,
                y_step: 29,
            },
        ),
        ("flat", FixturePattern::Solid(127)),
        (
            "camera_frame",
            FixturePattern::HoughLines {
                value: 220,
                background: 24,
            },
        ),
    ];

    for (pattern_name, pattern) in patterns {
        let mut src = FrameFixture::new(size)
            .stride_padding(2)
            .pattern(pattern)
            .build_mask()
            .expect("src");
        binarize_mask(&mut src, 128);
        let source = visible_mask_bytes(&src, width, height);
        let expected = distance_transform_oracle(&source, width, height, DistanceMetric::L2);
        let mut dst = FrameFixture::new(size)
            .stride_padding(3)
            .build_mask()
            .expect("dst");

        DistanceTransform::new()
            .apply_metric(
                DistanceMetric::L2,
                DistanceTransformArgs {
                    src: &src,
                    dst: &mut dst,
                },
            )
            .expect("l2");

        assert_eq!(
            visible_mask_bytes(&dst, width, height),
            expected,
            "{pattern_name}"
        );
        assert_mask_padding(&dst, width, height, 3);
    }
}

#[test]
fn cleanup_removes_small_noise_and_small_holes() {
    let mut noise = FrameFixture::new(FixtureSize {
        width: 6,
        height: 3,
    })
    .build_mask()
    .expect("noise");
    noise
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 0 {
                row.data()[0] = 255;
            }
            if y >= 1 {
                row.data()[3..=4].fill(255);
            }
        });
    let mut remove_noise = RemoveSmallNoise::new(AreaCleanupConfig { max_area: 1 });
    remove_noise
        .apply(MaskInPlaceArgs { mask: &mut noise })
        .expect("remove noise");
    let rows = noise.as_frame().visible_rows(0).expect("rows");
    assert_eq!(rows.row(0).unwrap().data(), &[0, 0, 0, 0, 0, 0]);
    assert_eq!(rows.row(1).unwrap().data(), &[0, 0, 0, 255, 255, 0]);
    assert_eq!(remove_noise.components.labels.capacity(), 0);
    assert_eq!(remove_noise.components.diagnostics().label_bytes, 0);
    assert_eq!(remove_noise.selected_labels.capacity(), 0);
    assert!(
        remove_noise.scratch_capacity_bytes()
            >= remove_noise
                .components
                .runs
                .capacity()
                .saturating_mul(std::mem::size_of::<crate::types::ComponentRun>())
    );

    let mut holes = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .pattern(FixturePattern::Solid(255))
    .build_mask()
    .expect("holes");
    holes
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 2 {
                row.data()[2] = 0;
            }
            row.data()[4] = 0;
        });
    let mut remove = RemoveSmallHoles::new(AreaCleanupConfig { max_area: 1 });
    remove
        .apply(MaskInPlaceArgs { mask: &mut holes })
        .expect("remove holes");
    let rows = holes.as_frame().visible_rows(0).expect("rows");
    assert_eq!(rows.row(2).unwrap().data()[2], 255);
    assert_eq!(rows.row(2).unwrap().data()[4], 0);
    let mut next_holes = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .pattern(FixturePattern::Solid(255))
    .build_mask()
    .expect("next holes");
    next_holes
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1] = 0;
            }
        });
    remove
        .apply(MaskInPlaceArgs {
            mask: &mut next_holes,
        })
        .expect("remove next holes");
    assert!(remove.background.is_none());
    assert_eq!(remove.components.labels.capacity(), 0);
    assert!(remove.selected_labels.capacity() <= 16);
    assert!(remove.scratch_diagnostics().named_regions >= 1);
    assert!(remove.scratch_capacity_bytes() >= remove.scratch_diagnostics().peak_capacity_bytes);
}

#[test]
fn cleanup_area_thresholds_match_full_mask_component_oracles() {
    let noise_source = [
        255, 0, 0, 255, 255, 255, 0, 255, 0, 255, 255, 255, 0, 255, 0, 0, 0, 255, 255, 0, 0, 255,
        255, 0, 0, 0, 0, 0, 0, 255,
    ];
    let mut noise = mask_frame(6, 5, 2, &noise_source);

    RemoveSmallNoise::new(AreaCleanupConfig { max_area: 2 })
        .apply(MaskInPlaceArgs { mask: &mut noise })
        .expect("remove noise");

    assert_eq!(
        visible_mask_bytes(&noise, 6, 5),
        remove_small_noise_oracle(&noise_source, 6, 5, 2)
    );

    let holes_source = [
        0, 0, 0, 0, 0, 0, 0, 255, 255, 255, 255, 0, 0, 255, 0, 255, 255, 0, 0, 255, 255, 0, 255, 0,
        0, 255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0,
    ];
    let mut holes = mask_frame(6, 6, 2, &holes_source);

    RemoveSmallHoles::new(AreaCleanupConfig { max_area: 1 })
        .apply(MaskInPlaceArgs { mask: &mut holes })
        .expect("remove holes");

    assert_eq!(
        visible_mask_bytes(&holes, 6, 6),
        remove_small_holes_oracle(&holes_source, 6, 6, 1)
    );
}

#[test]
fn cleanup_area_thresholds_match_oracles_across_bench_fixture_patterns() {
    let width = 16usize;
    let height = 12usize;
    let size = FixtureSize {
        width: width as u32,
        height: height as u32,
    };
    let patterns = [
        (
            "gradient",
            FixturePattern::SubpixelGradient {
                origin: 17,
                x_step: 19,
                y_step: 23,
            },
        ),
        (
            "random",
            FixturePattern::DeterministicNoise {
                seed: 0xE1D0_2026,
                low: 0,
                high: 255,
            },
        ),
        (
            "sparse",
            FixturePattern::CalibrationGrid {
                rows: 2,
                cols: 2,
                spacing: 5,
                dot_radius: 1,
                foreground: 255,
                background: 0,
            },
        ),
        (
            "dense",
            FixturePattern::Checkerboard {
                tile: 2,
                low: 0,
                high: 255,
            },
        ),
        (
            "equal_rows",
            FixturePattern::SubpixelGradient {
                origin: 31,
                x_step: 0,
                y_step: 29,
            },
        ),
        ("flat", FixturePattern::Solid(127)),
        (
            "camera_frame",
            FixturePattern::HoughLines {
                value: 220,
                background: 24,
            },
        ),
    ];

    for (pattern_name, pattern) in patterns {
        let mut noise = FrameFixture::new(size)
            .stride_padding(2)
            .pattern(pattern)
            .build_mask()
            .expect("noise");
        binarize_mask(&mut noise, 128);
        let noise_source = visible_mask_bytes(&noise, width, height);
        let expected_noise = remove_small_noise_oracle(&noise_source, width, height, 2);

        RemoveSmallNoise::new(AreaCleanupConfig { max_area: 2 })
            .apply(MaskInPlaceArgs { mask: &mut noise })
            .expect("remove noise");

        assert_eq!(
            visible_mask_bytes(&noise, width, height),
            expected_noise,
            "{pattern_name} remove_small_noise"
        );
        assert_mask_padding(&noise, width, height, 2);

        let mut holes = FrameFixture::new(size)
            .stride_padding(3)
            .pattern(pattern)
            .build_mask()
            .expect("holes");
        binarize_mask(&mut holes, 128);
        let holes_source = visible_mask_bytes(&holes, width, height);
        let expected_holes = remove_small_holes_oracle(&holes_source, width, height, 2);

        RemoveSmallHoles::new(AreaCleanupConfig { max_area: 2 })
            .apply(MaskInPlaceArgs { mask: &mut holes })
            .expect("remove holes");

        assert_eq!(
            visible_mask_bytes(&holes, width, height),
            expected_holes,
            "{pattern_name} remove_small_holes"
        );
        assert_mask_padding(&holes, width, height, 3);
    }
}

#[test]
fn watershed_prep_keeps_only_distance_seeds() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("src");
    src.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (1..=3).contains(&y) {
                row.data()[1..=3].fill(255);
            }
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("dst");

    WatershedPrep::new(WatershedPrepConfig::exact_l2(2))
        .apply(DistanceTransformArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("watershed prep");

    let rows = dst.as_frame().visible_rows(0).expect("rows");
    assert_eq!(rows.row(2).unwrap().data(), &[0, 0, 255, 0, 0]);
}

#[test]
fn watershed_prep_uses_zero_scratch_for_constant_masks() {
    for (fill, expected) in [(0, 0), (255, 255)] {
        let mut src = FrameFixture::new(FixtureSize {
            width: 5,
            height: 5,
        })
        .build_mask()
        .expect("src");
        src.as_frame_mut()
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|_, mut row| row.data().fill(fill));
        let mut dst = FrameFixture::new(FixtureSize {
            width: 5,
            height: 5,
        })
        .build_mask()
        .expect("dst");

        let mut prep = WatershedPrep::new(WatershedPrepConfig::exact_l2(2));
        prep.apply(DistanceTransformArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("watershed prep");

        assert_eq!(prep.scratch_diagnostics().peak_capacity_bytes, 0);
        for value in visible_mask_bytes(&dst, 5, 5) {
            assert_eq!(value, expected);
        }
    }
}

#[test]
fn watershed_prep_matches_l2_threshold_oracle_for_mixed_masks() {
    let width = 7usize;
    let height = 5usize;
    let source = [
        255, 255, 0, 255, 255, 255, 0, 255, 255, 255, 255, 0, 255, 255, 0, 255, 255, 255, 255, 255,
        255, 255, 255, 255, 0, 255, 255, 255, 255, 0, 255, 255, 255, 0, 255,
    ];
    let src = mask_frame(width as u32, height as u32, 1, &source);
    let mut dst = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .build_mask()
    .expect("dst");

    WatershedPrep::new(WatershedPrepConfig::exact_l2(3))
        .apply(DistanceTransformArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("watershed prep");

    let expected = distance_transform_oracle(&source, width, height, DistanceMetric::L2)
        .into_iter()
        .map(|distance| if distance >= 3 { 255 } else { 0 })
        .collect::<Vec<_>>();
    assert_eq!(visible_mask_bytes(&dst, width, height), expected);
}

#[test]
fn skeletonize_reduces_thick_component_to_centerline_without_touching_padding() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("src");
    src.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (1..=3).contains(&y) {
                row.data()[1..=3].fill(255);
            }
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .stride_padding(2)
    .build_mask()
    .expect("dst");

    Skeletonize::new()
        .apply(MorphologyArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("skeletonize");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..5], &[0, 0, 0, 0, 0]);
    assert_eq!(&plane.data()[5..7], &[0xA5, 0xA5]);
    assert_eq!(&plane.data()[7..12], &[0, 0, 0, 0, 0]);
    assert_eq!(&plane.data()[14..19], &[0, 0, 255, 0, 0]);
    assert_eq!(&plane.data()[21..26], &[0, 0, 0, 0, 0]);
    assert_eq!(&plane.data()[28..33], &[0, 0, 0, 0, 0]);
}

#[test]
fn iterative_skeletonize_full_rectangle_matches_final_erosion_skeleton() {
    let src = FrameFixture::new(FixtureSize {
        width: 6,
        height: 4,
    })
    .pattern(FixturePattern::Solid(255))
    .build_mask()
    .expect("src");
    let mut dst = FrameFixture::new(FixtureSize {
        width: 6,
        height: 4,
    })
    .stride_padding(1)
    .build_mask()
    .expect("dst");
    let mut skeletonize = Skeletonize::new();

    skeletonize
        .apply(MorphologyArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("skeletonize");

    assert_eq!(skeletonize.scratch_capacity_bytes(), 0);
    assert_eq!(
        visible_mask_bytes(&dst, 6, 4),
        vec![
            0, 0, 0, 0, 0, 0, //
            0, 255, 255, 255, 255, 0, //
            0, 255, 255, 255, 255, 0, //
            0, 0, 0, 0, 0, 0,
        ]
    );
}

#[test]
fn iterative_skeletonize_full_width_sparse_band_matches_centerline() {
    let width = 11usize;
    let height = 9usize;
    let mut source = vec![0; width * height];
    for y in 3..=5 {
        source[y * width..(y + 1) * width].fill(255);
    }
    let src = mask_frame(width as u32, height as u32, 0, &source);
    let mut dst = mask_frame(width as u32, height as u32, 2, &vec![0; width * height]);

    Skeletonize::new()
        .apply(MorphologyArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("skeletonize");

    let mut expected = vec![0; width * height];
    expected[4 * width + 1..4 * width + width - 1].fill(255);
    assert_eq!(visible_mask_bytes(&dst, width, height), expected);
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    let stride = plane.stride();
    for y in 0..height {
        assert_eq!(
            &plane.data()[y * stride + width..(y + 1) * stride],
            &[0xA5; 2],
            "row {y} padding"
        );
    }
}

#[test]
fn skeletonize_algorithm_modes_are_named_and_preserve_thin_crosses() {
    assert_eq!(
        SkeletonizeAlgorithm::IterativeMorphology.name(),
        "iterative binary morphology skeletonization"
    );
    assert_eq!(
        SkeletonizeAlgorithm::ZhangSuenThinning.name(),
        "Zhang-Suen binary thinning"
    );

    let source = [
        0, 0, 255, 0, 0, 0, 0, 255, 0, 0, 255, 255, 255, 255, 255, 0, 0, 255, 0, 0, 0, 0, 255, 0, 0,
    ];
    let src = mask_frame(5, 5, 1, &source);
    let mut dst = mask_frame(5, 5, 2, &[0; 25]);
    let mut skeletonize = Skeletonize::with_config(SkeletonizeConfig::zhang_suen());

    assert_eq!(
        skeletonize.algorithm(),
        SkeletonizeAlgorithm::ZhangSuenThinning
    );
    skeletonize
        .apply(MorphologyArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("Zhang-Suen skeletonize");

    assert_eq!(visible_mask_bytes(&dst, 5, 5), source);
    assert!(skeletonize.scratch_capacity_bytes() >= 25);
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[5..7], &[0xA5, 0xA5]);

    let mut contiguous_dst = mask_frame(5, 5, 0, &[0; 25]);
    let mut contiguous_skeletonize = Skeletonize::with_config(SkeletonizeConfig::zhang_suen());
    contiguous_skeletonize
        .apply(MorphologyArgs {
            src: &src,
            dst: &mut contiguous_dst,
        })
        .expect("contiguous Zhang-Suen skeletonize");
    assert_eq!(visible_mask_bytes(&contiguous_dst, 5, 5), source);
    assert_eq!(contiguous_skeletonize.zhang_suen_current.capacity(), 0);
    assert!(contiguous_skeletonize.scratch_capacity_bytes() < 1024);

    let thick_source = [
        0, 0, 0, 0, 0, //
        0, 255, 255, 255, 0, //
        0, 255, 255, 255, 0, //
        0, 255, 255, 255, 0, //
        0, 0, 0, 0, 0,
    ];
    let thick_src = mask_frame(5, 5, 0, &thick_source);
    let mut thick_dst = mask_frame(5, 5, 0, &[0; 25]);
    let mut metrics_skeletonize = Skeletonize::with_config(SkeletonizeConfig::zhang_suen())
        .with_metrics_level(CvMetricsLevel::Summary);
    metrics_skeletonize
        .apply(MorphologyArgs {
            src: &thick_src,
            dst: &mut thick_dst,
        })
        .expect("metrics Zhang-Suen skeletonize");
    assert!(metrics_skeletonize.metrics().counters.iterations > 0);
    assert!(metrics_skeletonize.metrics().counters.active_pixels > 0);
    assert!(metrics_skeletonize.metrics().counters.changed_pixels > 0);
    assert_eq!(
        metrics_skeletonize
            .metrics()
            .counters
            .scratch_high_water_bytes,
        metrics_skeletonize.scratch_capacity_bytes()
    );
}

fn zhang_suen_oracle(source: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut current = source
        .iter()
        .map(|value| u8::from(*value != 0))
        .collect::<Vec<_>>();
    if width < 3 || height < 3 {
        return current
            .into_iter()
            .map(|value| if value != 0 { 255 } else { 0 })
            .collect();
    }

    loop {
        let mut changed = false;
        for second in [false, true] {
            let mut marks = Vec::new();
            for y in 1..height - 1 {
                for x in 1..width - 1 {
                    let index = y * width + x;
                    if current[index] == 0 {
                        continue;
                    }
                    let p2 = current[index - width];
                    let p3 = current[index - width + 1];
                    let p4 = current[index + 1];
                    let p5 = current[index + width + 1];
                    let p6 = current[index + width];
                    let p7 = current[index + width - 1];
                    let p8 = current[index - 1];
                    let p9 = current[index - width - 1];
                    let neighbors = p2 + p3 + p4 + p5 + p6 + p7 + p8 + p9;
                    if !(2..=6).contains(&neighbors) {
                        continue;
                    }
                    let transitions = u8::from(p2 == 0 && p3 != 0)
                        + u8::from(p3 == 0 && p4 != 0)
                        + u8::from(p4 == 0 && p5 != 0)
                        + u8::from(p5 == 0 && p6 != 0)
                        + u8::from(p6 == 0 && p7 != 0)
                        + u8::from(p7 == 0 && p8 != 0)
                        + u8::from(p8 == 0 && p9 != 0)
                        + u8::from(p9 == 0 && p2 != 0);
                    if transitions != 1 {
                        continue;
                    }
                    let should_delete = if second {
                        p2 * p4 * p8 == 0 && p2 * p6 * p8 == 0
                    } else {
                        p2 * p4 * p6 == 0 && p4 * p6 * p8 == 0
                    };
                    if should_delete {
                        marks.push(index);
                    }
                }
            }
            changed |= !marks.is_empty();
            for index in marks {
                current[index] = 0;
            }
        }
        if !changed {
            break;
        }
    }

    current
        .into_iter()
        .map(|value| if value != 0 { 255 } else { 0 })
        .collect()
}

#[test]
fn zhang_suen_matches_oracle_on_topology_fixtures() {
    let mut thin_line = vec![0; 49];
    for x in 1..=5 {
        thin_line[3 * 7 + x] = 255;
    }

    let mut ring = vec![0; 49];
    for x in 1..=5 {
        ring[7 + x] = 255;
        ring[5 * 7 + x] = 255;
    }
    for y in 1..=5 {
        ring[y * 7 + 1] = 255;
        ring[y * 7 + 5] = 255;
    }

    let mut dense_block = vec![0; 49];
    for y in 1..=5 {
        for x in 1..=5 {
            dense_block[y * 7 + x] = 255;
        }
    }

    let mut diagonal_chain = vec![0; 49];
    for i in 1..=5 {
        diagonal_chain[i * 7 + i] = 255;
    }

    let mut checkerboard = vec![0; 49];
    for y in 1..=5 {
        for x in 1..=5 {
            if (x + y) % 2 == 0 {
                checkerboard[y * 7 + x] = 255;
            }
        }
    }

    let noisy_random = vec![
        0, 0, 0, 0, 0, 0, 0, 0, //
        0, 255, 255, 0, 255, 0, 255, 0, //
        0, 255, 0, 255, 255, 255, 0, 0, //
        0, 0, 255, 255, 0, 255, 255, 0, //
        0, 255, 255, 0, 255, 0, 255, 0, //
        0, 0, 255, 255, 255, 255, 0, 0, //
        0, 0, 0, 0, 0, 0, 0, 0,
    ];

    for (name, width, height, source) in [
        ("thin line", 7usize, 7usize, thin_line),
        ("ring", 7, 7, ring),
        ("dense block", 7, 7, dense_block),
        ("diagonal chain", 7, 7, diagonal_chain),
        ("checkerboard", 7, 7, checkerboard),
        ("noisy random", 8, 7, noisy_random),
    ] {
        let src = mask_frame(width as u32, height as u32, 0, &source);
        let mut dst = mask_frame(width as u32, height as u32, 1, &vec![0; width * height]);
        let mut skeletonize = Skeletonize::with_config(SkeletonizeConfig::zhang_suen());

        skeletonize
            .apply(MorphologyArgs {
                src: &src,
                dst: &mut dst,
            })
            .expect("Zhang-Suen skeletonize");

        assert_eq!(
            visible_mask_bytes(&dst, width, height),
            zhang_suen_oracle(&source, width, height),
            "{name}"
        );
    }
}

#[test]
fn zhang_suen_asymmetric_fixture_is_stride_independent() {
    let width = 7usize;
    let height = 6usize;
    let source = [
        0, 0, 255, 255, 0, 0, 0, //
        0, 255, 255, 255, 255, 0, 0, //
        0, 0, 255, 255, 255, 255, 0, //
        0, 255, 255, 255, 0, 255, 0, //
        0, 0, 255, 255, 255, 0, 0, //
        0, 0, 0, 255, 0, 0, 0,
    ];

    let tight_src = mask_frame(width as u32, height as u32, 0, &source);
    let padded_src = mask_frame(width as u32, height as u32, 3, &source);
    let mut tight_dst = mask_frame(width as u32, height as u32, 0, &[0; 42]);
    let mut padded_dst = mask_frame(width as u32, height as u32, 5, &[255; 42]);

    Skeletonize::with_config(SkeletonizeConfig::zhang_suen())
        .apply(MorphologyArgs {
            src: &tight_src,
            dst: &mut tight_dst,
        })
        .expect("tight Zhang-Suen skeletonize");
    Skeletonize::with_config(SkeletonizeConfig::zhang_suen())
        .apply(MorphologyArgs {
            src: &padded_src,
            dst: &mut padded_dst,
        })
        .expect("padded Zhang-Suen skeletonize");

    let expected = zhang_suen_oracle(&source, width, height);
    assert_eq!(visible_mask_bytes(&tight_dst, width, height), expected);
    assert_eq!(visible_mask_bytes(&padded_dst, width, height), expected);
}

#[test]
fn iterative_skeletonize_reuses_work_masks_between_frames() {
    let source = [
        0, 0, 0, 0, 0, 0, 255, 255, 255, 0, 0, 255, 255, 255, 0, 0, 255, 255, 255, 0, 0, 0, 0, 0, 0,
    ];
    let src = mask_frame(5, 5, 0, &source);
    let mut dst = mask_frame(5, 5, 0, &[0; 25]);
    let mut skeletonize = Skeletonize::new();

    skeletonize
        .apply(MorphologyArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("first skeletonize");
    let first_capacity = skeletonize.scratch_capacity_bytes();

    skeletonize
        .apply(MorphologyArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("second skeletonize");

    assert_eq!(skeletonize.scratch_capacity_bytes(), first_capacity);
}
