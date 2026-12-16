use super::*;
use eidos_core::FourCc;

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

    let mut op = MaskCombine::new(MaskCombineOp::Or).with_metrics_level(CvMetricsLevel::Summary);
    op.apply(MaskCombineArgs {
        lhs: &lhs,
        rhs: &rhs,
        dst: &mut dst,
    })
    .expect("combine");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..4], &[0, 255, 255, 255]);
    assert_eq!(&plane.data()[4..6], &[0xA5, 0xA5]);
    assert_eq!(op.metrics().selected_path, CvPathKind::Native);
    assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Serial);
    assert_eq!(op.metrics().worker_threads, 1);
}

#[cfg(feature = "rayon")]
#[test]
fn combine_and_invert_parallel_rows_match_oracle_and_preserve_padding() {
    let size = FixtureSize {
        width: 512,
        height: 1024,
    };
    let lhs = FrameFixture::new(size)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0xc011_2026,
            low: 0,
            high: 255,
        })
        .build_mask()
        .expect("lhs");
    let rhs = FrameFixture::new(size)
        .stride_padding(9)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0xc022_2026,
            low: 0,
            high: 255,
        })
        .build_mask()
        .expect("rhs");
    let lhs_values = visible_mask_bytes(&lhs, 512, 1024);
    let rhs_values = visible_mask_bytes(&rhs, 512, 1024);
    let expected = lhs_values
        .iter()
        .zip(&rhs_values)
        .map(|(lhs, rhs)| if (*lhs != 0) ^ (*rhs != 0) { 0 } else { 255 })
        .collect::<Vec<_>>();
    let mut dst = FrameFixture::new(size)
        .stride_padding(5)
        .build_mask()
        .expect("dst");
    let mut combine =
        MaskCombine::new(MaskCombineOp::Xor).with_metrics_level(CvMetricsLevel::Summary);
    let mut invert = InvertMask::new().with_metrics_level(CvMetricsLevel::Summary);
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("pool");

    pool.install(|| {
        combine.apply(MaskCombineArgs {
            lhs: &lhs,
            rhs: &rhs,
            dst: &mut dst,
        })?;
        invert.apply(InvertMaskArgs { mask: &mut dst })
    })
    .expect("combine and invert");

    assert_eq!(visible_mask_bytes(&dst, 512, 1024), expected);
    assert_padding_bytes(dst.as_frame(), 512, 1024, 5);
    assert_eq!(
        combine.metrics().selected_parallelism,
        CvParallelismKind::Rayon
    );
    assert_eq!(combine.metrics().worker_threads, 2);
    assert_eq!(
        invert.metrics().selected_parallelism,
        CvParallelismKind::Rayon
    );
    assert_eq!(invert.metrics().worker_threads, 2);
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
fn mask_combine_tight_planes_cover_format_aliases_modes_and_cross_row_tails() {
    for width in [1, 15, 16, 17, 31, 32, 33] {
        let size = FixtureSize { width, height: 3 };
        for lhs_format in [FixtureFormat::R8, FixtureFormat::Grey] {
            let lhs = patterned_mask_frame(size, lhs_format, 0, 1);
            let lhs_before = visible_mask_bytes(&lhs, width as usize, 3);
            for rhs_format in [FixtureFormat::R8, FixtureFormat::Grey] {
                let rhs = patterned_mask_frame(size, rhs_format, 0, 4);
                let rhs_before = visible_mask_bytes(&rhs, width as usize, 3);
                for dst_format in [FixtureFormat::R8, FixtureFormat::Grey] {
                    for mode in [
                        MaskCombineOp::And,
                        MaskCombineOp::Or,
                        MaskCombineOp::Xor,
                        MaskCombineOp::Subtract,
                        MaskCombineOp::Replace,
                    ] {
                        let expected = mask_combine_oracle(mode, &lhs_before, &rhs_before);
                        let frame = FrameFixture::new(size)
                            .format(dst_format)
                            .build()
                            .expect("tight destination frame");
                        let mut dst =
                            MaskFrame::try_from_frame(frame).expect("tight destination mask");
                        let mut op =
                            MaskCombine::new(mode).with_metrics_level(CvMetricsLevel::Summary);

                        op.apply(MaskCombineArgs {
                            lhs: &lhs,
                            rhs: &rhs,
                            dst: &mut dst,
                        })
                        .expect("tight mask combine");

                        assert_eq!(
                            visible_mask_bytes(&dst, width as usize, 3),
                            expected,
                            "width={width}, lhs={lhs_format:?}, rhs={rhs_format:?}, \
                             dst={dst_format:?}, mode={mode:?}"
                        );
                        assert_eq!(dst.as_frame().descriptor().fourcc, dst_format.fourcc());
                        assert_eq!(op.metrics().selected_path, CvPathKind::Native);
                        assert_eq!(
                            op.metrics().selected_backend,
                            expected_mask_combine_backend()
                        );
                        assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Serial);
                        assert_eq!(op.metrics().worker_threads, 1);
                    }
                }
                assert_eq!(
                    visible_mask_bytes(&rhs, width as usize, 3),
                    rhs_before,
                    "right source changed"
                );
            }
            assert_eq!(
                visible_mask_bytes(&lhs, width as usize, 3),
                lhs_before,
                "left source changed"
            );
        }
    }
}

#[test]
fn mask_combine_strided_fallback_preserves_sources_and_all_padding() {
    let size = FixtureSize {
        width: 17,
        height: 3,
    };
    let lhs = patterned_mask_frame(size, FixtureFormat::R8, 3, 2);
    let rhs = patterned_mask_frame(size, FixtureFormat::Grey, 5, 5);
    let lhs_before = visible_mask_bytes(&lhs, 17, 3);
    let rhs_before = visible_mask_bytes(&rhs, 17, 3);

    for mode in [
        MaskCombineOp::And,
        MaskCombineOp::Or,
        MaskCombineOp::Xor,
        MaskCombineOp::Subtract,
        MaskCombineOp::Replace,
    ] {
        let frame = FrameFixture::new(size)
            .format(FixtureFormat::Grey)
            .stride_padding(7)
            .build()
            .expect("strided destination frame");
        let mut dst = MaskFrame::try_from_frame(frame).expect("strided destination mask");

        MaskCombine::new(mode)
            .apply(MaskCombineArgs {
                lhs: &lhs,
                rhs: &rhs,
                dst: &mut dst,
            })
            .expect("strided mask combine");

        assert_eq!(
            visible_mask_bytes(&dst, 17, 3),
            mask_combine_oracle(mode, &lhs_before, &rhs_before),
            "mode={mode:?}"
        );
        assert_mask_padding(&dst, 17, 3, 7);
    }

    assert_eq!(visible_mask_bytes(&lhs, 17, 3), lhs_before);
    assert_eq!(visible_mask_bytes(&rhs, 17, 3), rhs_before);
    assert_mask_padding(&lhs, 17, 3, 3);
    assert_mask_padding(&rhs, 17, 3, 5);
}

#[test]
fn mask_combine_rejects_either_tight_source_aliasing_destination() {
    let size = FixtureSize {
        width: 8,
        height: 2,
    };
    let resolution = eidos_core::Resolution::new(size.width, size.height).expect("resolution");
    let format = eidos_core::MediaFormat::new(
        FourCc::R8,
        resolution,
        eidos_core::ColorSpace::Unknown,
        eidos_core::ColorRange::Unknown,
    );
    let layouts =
        eidos_core::Layouts::new(&[eidos_core::PlaneLayout::new(0, 8, 16)]).expect("layouts");

    for alias_lhs in [true, false] {
        let shared = std::sync::Arc::new(eidos_core::HostMemory::new(16));
        let aliased_pool: eidos_core::FramePool<()> = eidos_core::FramePool::new(
            eidos_core::BufferSize::new(16, 0),
            [Box::new(GrayscaleArithmeticAliasBacking(shared.clone()))
                as Box<dyn eidos_core::BufferMemory>],
        )
        .expect("aliased pool");
        let dst_pool: eidos_core::FramePool<()> = eidos_core::FramePool::new(
            eidos_core::BufferSize::new(16, 0),
            [Box::new(GrayscaleArithmeticAliasBacking(shared))
                as Box<dyn eidos_core::BufferMemory>],
        )
        .expect("dst pool");
        let mut aliased_frame = aliased_pool
            .acquire(eidos_core::FrameEntry::new(0, 0, format, layouts))
            .expect("aliased frame");
        aliased_frame
            .write()
            .expect("write")
            .plane(0)
            .expect("plane")
            .data
            .fill(0x5a);
        let aliased = MaskFrame::try_from_frame(aliased_frame).expect("aliased source mask");
        let mut dst = MaskFrame::try_from_frame(
            dst_pool
                .acquire(eidos_core::FrameEntry::new(0, 0, format, layouts))
                .expect("dst frame"),
        )
        .expect("aliased destination mask");
        let other_shared = std::sync::Arc::new(eidos_core::HostMemory::new(16));
        let other_pool: eidos_core::FramePool<()> = eidos_core::FramePool::new(
            eidos_core::BufferSize::new(16, 0),
            [Box::new(GrayscaleArithmeticAliasBacking(other_shared))
                as Box<dyn eidos_core::BufferMemory>],
        )
        .expect("other pool");
        let mut other_frame = other_pool
            .acquire(eidos_core::FrameEntry::new(0, 0, format, layouts))
            .expect("other frame");
        other_frame
            .write()
            .expect("write")
            .plane(0)
            .expect("plane")
            .data
            .fill(0x33);
        let other = MaskFrame::try_from_frame(other_frame).expect("separate external source mask");
        let (lhs, rhs) = if alias_lhs {
            (&aliased, &other)
        } else {
            (&other, &aliased)
        };

        let error = MaskCombine::new(MaskCombineOp::Or)
            .apply(MaskCombineArgs {
                lhs,
                rhs,
                dst: &mut dst,
            })
            .expect_err("source/destination alias must be rejected");

        assert!(
            matches!(error, EidosError::IncompatibleFrames { .. }),
            "alias_lhs={alias_lhs}, error={error:?}"
        );
    }
}

#[cfg(feature = "rayon")]
#[test]
fn mask_combine_large_tight_plane_keeps_auto_rayon_route() {
    let size = FixtureSize {
        width: 512,
        height: 1024,
    };
    let lhs = patterned_mask_frame(size, FixtureFormat::R8, 0, 1);
    let rhs = patterned_mask_frame(size, FixtureFormat::Grey, 0, 4);
    let lhs_values = visible_mask_bytes(&lhs, 512, 1024);
    let rhs_values = visible_mask_bytes(&rhs, 512, 1024);
    let frame = FrameFixture::new(size)
        .format(FixtureFormat::Grey)
        .build()
        .expect("tight destination frame");
    let mut dst = MaskFrame::try_from_frame(frame).expect("tight destination mask");
    let mut op =
        MaskCombine::new(MaskCombineOp::Subtract).with_metrics_level(CvMetricsLevel::Summary);
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("pool");

    pool.install(|| {
        op.apply(MaskCombineArgs {
            lhs: &lhs,
            rhs: &rhs,
            dst: &mut dst,
        })
    })
    .expect("parallel tight mask combine");

    assert_eq!(
        visible_mask_bytes(&dst, 512, 1024),
        mask_combine_oracle(MaskCombineOp::Subtract, &lhs_values, &rhs_values)
    );
    assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Rayon);
    assert_eq!(op.metrics().worker_threads, 2);
}

fn patterned_mask_frame(
    size: FixtureSize,
    format: FixtureFormat,
    stride_padding: usize,
    phase: usize,
) -> MaskFrame {
    const VALUES: [u8; 9] = [0, 1, 127, 128, 254, 255, 2, 64, 192];

    let frame = FrameFixture::new(size)
        .format(format)
        .stride_padding(stride_padding)
        .build()
        .expect("mask frame");
    let mut mask = MaskFrame::try_from_frame(frame).expect("mask-compatible frame");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("mask rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data().iter_mut().enumerate() {
                *value = VALUES[(phase + y * size.width as usize + x) % VALUES.len()];
            }
        });
    mask
}

fn mask_combine_oracle(mode: MaskCombineOp, lhs: &[u8], rhs: &[u8]) -> Vec<u8> {
    lhs.iter()
        .copied()
        .zip(rhs.iter().copied())
        .map(|(lhs, rhs)| {
            let lhs = lhs != 0;
            let rhs = rhs != 0;
            let active = match mode {
                MaskCombineOp::And => lhs && rhs,
                MaskCombineOp::Or => lhs || rhs,
                MaskCombineOp::Xor => lhs ^ rhs,
                MaskCombineOp::Subtract => lhs && !rhs,
                MaskCombineOp::Replace => lhs,
            };
            0u8.wrapping_sub(active as u8)
        })
        .collect()
}

/// Combine rows run on the vector layer with native lanes, else scalar.
fn expected_mask_combine_backend() -> eidos_core::CvBackendKind {
    crate::luma_vector::native_or_scalar_backend()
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
    crate::accel::conform_scalar(&["eidos.mask.copy", "eidos.mask.fill"], || {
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
        {
            let rows = dst.as_frame().visible_rows(0).expect("rows");
            assert_eq!(rows.row(1).unwrap().data(), &[0, 1, 2, 3, 0]);
        }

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
    });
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
        lhs: (&lhs).into(),
        rhs: (&rhs).into(),
        dst: &mut raw,
    })
    .expect("raw abs diff");

    GrayscaleArithmetic::new(GrayscaleArithmeticConfig {
        op: GrayscaleArithmeticOp::SaturatingAdd,
        threshold: Some(4),
    })
    .apply(GrayscaleArithmeticArgs {
        lhs: (&lhs).into(),
        rhs: (&rhs).into(),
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
        lhs: (&lhs).into(),
        rhs: (&rhs).into(),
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
    assert_eq!(metrics.selected_parallelism, CvParallelismKind::Serial);
    assert_eq!(metrics.worker_threads, 1);
    assert_eq!(GrayscaleArithmetic::supported_paths().len(), 20);
    assert!(GrayscaleArithmetic::supported_paths().iter().any(|path| {
        path.input_format == FourCc::NV12
            && path.output_format == FourCc::GREY
            && path.path_kind == CvPathKind::Native
    }));
    assert!(GrayscaleArithmetic::supported_paths().iter().any(|path| {
        path.input_format == FourCc::BGRA
            && path.output_format == FourCc::R8
            && path.path_kind == CvPathKind::DerivedLuma
    }));
}

fn reported_backend_for_grayscale_arithmetic(
    lhs_format: FixtureFormat,
    rhs_format: FixtureFormat,
    config: GrayscaleArithmeticConfig,
) -> eidos_core::CvBackendKind {
    let size = FixtureSize {
        width: 32,
        height: 2,
    };
    let lhs = FrameFixture::new(size)
        .format(lhs_format)
        .pattern(FixturePattern::Solid(40))
        .build()
        .expect("lhs");
    let rhs = FrameFixture::new(size)
        .format(rhs_format)
        .pattern(FixturePattern::Solid(10))
        .build()
        .expect("rhs");
    let mut dst = FrameFixture::new(size).build_mask().expect("dst");
    let mut op = GrayscaleArithmetic::new(config).with_metrics_level(CvMetricsLevel::Summary);

    op.apply(GrayscaleArithmeticArgs {
        lhs: (&lhs).into(),
        rhs: (&rhs).into(),
        dst: &mut dst,
    })
    .expect("grayscale arithmetic");

    op.metrics().selected_backend
}

#[test]
fn grayscale_arithmetic_routes_report_the_backend_that_wrote_them() {
    let scalar = eidos_core::CvBackendKind::ScalarSpecialized;
    // Native pairs run on the vector layer on `wide` and AVX2; SSE2 and
    // NEON keep their hand-written rows.
    let vector = match crate::luma_vector::selected_backend() {
        backend
        @ (eidos_core::CvBackendKind::PortableSimd | eidos_core::CvBackendKind::X86Avx2) => backend,
        _ => scalar,
    };
    // Same-layout derived pairs take the vector rows where their route says.
    let packed = if crate::derived_luma_vector::arithmetic_route(
        eidos_frame::LumaSourceKind::PackedColor(eidos_frame::PackedChannels::Rgba),
    ) {
        crate::luma_vector::selected_backend()
    } else {
        scalar
    };
    for (label, lhs, rhs, config, expected) in [
        (
            "packed saturating add",
            FixtureFormat::Rgba,
            FixtureFormat::Rgba,
            GrayscaleArithmeticConfig {
                op: GrayscaleArithmeticOp::SaturatingAdd,
                threshold: None,
            },
            packed,
        ),
        (
            "mixed native and YUYV",
            FixtureFormat::R8,
            FixtureFormat::Yuyv,
            GrayscaleArithmeticConfig {
                op: GrayscaleArithmeticOp::AbsDiff,
                threshold: Some(10),
            },
            scalar,
        ),
        (
            "raw packed absdiff with different channel layouts",
            FixtureFormat::Rgba,
            FixtureFormat::Bgra,
            GrayscaleArithmeticConfig {
                op: GrayscaleArithmeticOp::AbsDiff,
                threshold: None,
            },
            scalar,
        ),
        (
            "zero threshold fill",
            FixtureFormat::R8,
            FixtureFormat::Grey,
            GrayscaleArithmeticConfig {
                op: GrayscaleArithmeticOp::AbsDiff,
                threshold: Some(0),
            },
            vector,
        ),
    ] {
        assert_eq!(
            reported_backend_for_grayscale_arithmetic(lhs, rhs, config),
            expected,
            "{label}"
        );
    }
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
#[test]
fn grayscale_arithmetic_x86_metrics_match_dispatched_kernel_tiers() {
    let features = eidos_core::detected_x86_features();
    let scalar = eidos_core::CvBackendKind::ScalarSpecialized;
    let native = if features.supports(eidos_core::X86Feature::Sse2) {
        eidos_core::CvBackendKind::X86Sse2
    } else {
        scalar
    };
    let packed3 = if features.supports(eidos_core::X86Feature::Ssse3) {
        eidos_core::CvBackendKind::X86Ssse3
    } else {
        scalar
    };
    let packed4 = if features.supports(eidos_core::X86Feature::Ssse3) {
        if features.supports(eidos_core::X86Feature::Avx2) {
            eidos_core::CvBackendKind::X86Avx2
        } else {
            eidos_core::CvBackendKind::X86Ssse3
        }
    } else {
        scalar
    };
    // Same-layout derived pairs run the vector rows on AVX2.
    let avx2 = crate::luma_vector::selected_backend() == eidos_core::CvBackendKind::X86Avx2;
    let same_layout = |rows| {
        if avx2 {
            eidos_core::CvBackendKind::X86Avx2
        } else {
            rows
        }
    };

    for (label, lhs, rhs, config, expected) in [
        (
            "native",
            FixtureFormat::R8,
            FixtureFormat::Nv12,
            GrayscaleArithmeticConfig {
                op: GrayscaleArithmeticOp::Max,
                threshold: None,
            },
            same_layout(native),
        ),
        (
            "YUYV",
            FixtureFormat::Yuyv,
            FixtureFormat::Yuyv,
            GrayscaleArithmeticConfig {
                op: GrayscaleArithmeticOp::SaturatingSubtract,
                threshold: Some(20),
            },
            same_layout(native),
        ),
        (
            "raw RGB absdiff",
            FixtureFormat::Rgb3,
            FixtureFormat::Rgb3,
            GrayscaleArithmeticConfig {
                op: GrayscaleArithmeticOp::AbsDiff,
                threshold: None,
            },
            same_layout(packed3),
        ),
        (
            "thresholded mixed-size packed absdiff",
            FixtureFormat::Rgb3,
            FixtureFormat::Bgra,
            GrayscaleArithmeticConfig {
                op: GrayscaleArithmeticOp::AbsDiff,
                threshold: Some(20),
            },
            packed3,
        ),
        (
            "raw RGBA absdiff",
            FixtureFormat::Rgba,
            FixtureFormat::Rgba,
            GrayscaleArithmeticConfig {
                op: GrayscaleArithmeticOp::AbsDiff,
                threshold: None,
            },
            same_layout(packed4),
        ),
        (
            "thresholded RGBA/BGRA absdiff",
            FixtureFormat::Rgba,
            FixtureFormat::Bgra,
            GrayscaleArithmeticConfig {
                op: GrayscaleArithmeticOp::AbsDiff,
                threshold: Some(20),
            },
            packed4,
        ),
    ] {
        assert_eq!(
            reported_backend_for_grayscale_arithmetic(lhs, rhs, config),
            expected,
            "{label}"
        );
    }
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[test]
fn grayscale_arithmetic_neon_metrics_cover_accelerated_routes() {
    let expected = if eidos_frame::neon_ready() {
        eidos_frame::NEON_BACKEND
    } else {
        eidos_core::CvBackendKind::ScalarSpecialized
    };
    for (label, lhs, rhs, config) in [
        (
            "native",
            FixtureFormat::R8,
            FixtureFormat::Nv12,
            GrayscaleArithmeticConfig {
                op: GrayscaleArithmeticOp::Min,
                threshold: None,
            },
        ),
        (
            "YUYV",
            FixtureFormat::Yuyv,
            FixtureFormat::Yuyv,
            GrayscaleArithmeticConfig {
                op: GrayscaleArithmeticOp::Max,
                threshold: Some(20),
            },
        ),
        (
            "raw packed absdiff",
            FixtureFormat::Bgra,
            FixtureFormat::Bgra,
            GrayscaleArithmeticConfig {
                op: GrayscaleArithmeticOp::AbsDiff,
                threshold: None,
            },
        ),
        (
            "thresholded packed absdiff",
            FixtureFormat::Rgb3,
            FixtureFormat::Bgra,
            GrayscaleArithmeticConfig {
                op: GrayscaleArithmeticOp::AbsDiff,
                threshold: Some(20),
            },
        ),
    ] {
        assert_eq!(
            reported_backend_for_grayscale_arithmetic(lhs, rhs, config),
            expected,
            "{label}"
        );
    }
}

#[cfg(feature = "rayon")]
#[test]
fn grayscale_arithmetic_parallel_native_rows_match_oracle_and_preserve_padding() {
    let size = FixtureSize {
        width: 512,
        height: 1024,
    };
    let lhs = FrameFixture::new(size)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0xa11c_2026,
            low: 0,
            high: 255,
        })
        .build()
        .expect("lhs");
    let rhs = FrameFixture::new(size)
        .stride_padding(9)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0xb22d_2026,
            low: 0,
            high: 255,
        })
        .build()
        .expect("rhs");
    let lhs_rows = lhs.visible_rows(0).expect("lhs rows");
    let rhs_rows = rhs.visible_rows(0).expect("rhs rows");
    let mut expected = Vec::with_capacity(512 * 1024);
    for y in 0..1024 {
        expected.extend(
            lhs_rows
                .row(y)
                .expect("lhs row")
                .data()
                .iter()
                .zip(rhs_rows.row(y).expect("rhs row").data())
                .map(|(lhs, rhs)| lhs.abs_diff(*rhs)),
        );
    }
    let mut dst = FrameFixture::new(size)
        .stride_padding(5)
        .build_mask()
        .expect("dst");
    let mut op = GrayscaleArithmetic::new(GrayscaleArithmeticConfig {
        op: GrayscaleArithmeticOp::AbsDiff,
        threshold: None,
    })
    .with_metrics_level(CvMetricsLevel::Summary);
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("pool");

    pool.install(|| {
        op.apply(GrayscaleArithmeticArgs {
            lhs: (&lhs).into(),
            rhs: (&rhs).into(),
            dst: &mut dst,
        })
    })
    .expect("grayscale arithmetic");

    assert_eq!(visible_mask_bytes(&dst, 512, 1024), expected);
    assert_padding_bytes(dst.as_frame(), 512, 1024, 5);
    assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Rayon);
    assert_eq!(op.metrics().worker_threads, 2);
    assert!(matches!(
        op.metrics().selected_backend,
        CvBackendKind::ScalarSpecialized
            | CvBackendKind::X86Sse2
            | CvBackendKind::X86Avx2
            | eidos_frame::NEON_BACKEND
            | CvBackendKind::PortableSimd
    ));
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
        lhs: (&lhs).into(),
        rhs: (&rhs).into(),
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
fn grayscale_arithmetic_yuyv_and_packed_routes_match_luma_oracle_and_preserve_padding() {
    let size = FixtureSize {
        width: 18,
        height: 5,
    };
    for format in [
        FixtureFormat::Yuyv,
        FixtureFormat::Rgb3,
        FixtureFormat::Rgb3FourCc,
        FixtureFormat::Bgr3,
        FixtureFormat::Bg24,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
    ] {
        let lhs = FrameFixture::new(size)
            .format(format)
            .stride_padding(7)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x1a2b_3000 + format as u32,
                low: 0,
                high: 255,
            })
            .build()
            .expect("lhs");
        let rhs = FrameFixture::new(size)
            .format(format)
            .stride_padding(11)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x4c5d_6000 + format as u32,
                low: 0,
                high: 255,
            })
            .build()
            .expect("rhs");
        let lhs_rows = eidos_frame::luma_source(&lhs, eidos_frame::LumaPolicy::PreferNative)
            .expect("lhs luma")
            .rows()
            .expect("lhs rows");
        let rhs_rows = eidos_frame::luma_source(&rhs, eidos_frame::LumaPolicy::PreferNative)
            .expect("rhs luma")
            .rows()
            .expect("rhs rows");
        let mut lhs_luma = Vec::with_capacity(18 * 5);
        let mut rhs_luma = Vec::with_capacity(18 * 5);
        for y in 0..5 {
            let lhs_row = lhs_rows.row(y).expect("lhs row");
            let rhs_row = rhs_rows.row(y).expect("rhs row");
            for x in 0..18 {
                lhs_luma.push(lhs_row.value(x).expect("lhs value"));
                rhs_luma.push(rhs_row.value(x).expect("rhs value"));
            }
        }

        for arithmetic_op in [
            GrayscaleArithmeticOp::AbsDiff,
            GrayscaleArithmeticOp::SaturatingAdd,
            GrayscaleArithmeticOp::SaturatingSubtract,
            GrayscaleArithmeticOp::Min,
            GrayscaleArithmeticOp::Max,
        ] {
            for threshold in [None, Some(127u8)] {
                let expected = lhs_luma
                    .iter()
                    .copied()
                    .zip(rhs_luma.iter().copied())
                    .map(|(lhs, rhs)| {
                        let value = match arithmetic_op {
                            GrayscaleArithmeticOp::AbsDiff => lhs.abs_diff(rhs),
                            GrayscaleArithmeticOp::SaturatingAdd => lhs.saturating_add(rhs),
                            GrayscaleArithmeticOp::SaturatingSubtract => lhs.saturating_sub(rhs),
                            GrayscaleArithmeticOp::Min => lhs.min(rhs),
                            GrayscaleArithmeticOp::Max => lhs.max(rhs),
                        };
                        threshold.map_or(value, |threshold| {
                            0u8.wrapping_sub((value >= threshold) as u8)
                        })
                    })
                    .collect::<Vec<_>>();
                let mut dst = FrameFixture::new(size)
                    .stride_padding(5)
                    .build_mask()
                    .expect("dst");

                GrayscaleArithmetic::new(GrayscaleArithmeticConfig {
                    op: arithmetic_op,
                    threshold,
                })
                .apply(GrayscaleArithmeticArgs {
                    lhs: (&lhs).into(),
                    rhs: (&rhs).into(),
                    dst: &mut dst,
                })
                .expect("grayscale arithmetic");

                assert_eq!(
                    visible_mask_bytes(&dst, 18, 5),
                    expected,
                    "format {format:?}, op {arithmetic_op:?}, threshold {threshold:?}"
                );
                assert_mask_padding(&dst, 18, 5, 5);
            }
        }
    }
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
        lhs: (&lhs).into(),
        rhs: (&rhs).into(),
        dst: &mut ge_threshold,
    })
    .expect("GE packed abs diff");

    GrayscaleArithmetic::new(GrayscaleArithmeticConfig {
        op: GrayscaleArithmeticOp::AbsDiff,
        threshold: Some(3),
    })
    .apply(GrayscaleArithmeticArgs {
        lhs: (&lhs).into(),
        rhs: (&rhs).into(),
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
        lhs: lhs.as_frame().into(),
        rhs: rhs.as_frame().into(),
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
fn grayscale_arithmetic_tight_native_planes_cover_all_ops_thresholds_and_mask_aliases() {
    let cases = [
        (
            FixtureFormat::R8,
            FixtureFormat::R8,
            FixtureSize {
                width: 19,
                height: 3,
            },
        ),
        (
            FixtureFormat::Grey,
            FixtureFormat::Grey,
            FixtureSize {
                width: 19,
                height: 3,
            },
        ),
        (
            FixtureFormat::Nv12,
            FixtureFormat::Nv12,
            FixtureSize {
                width: 18,
                height: 2,
            },
        ),
        (
            FixtureFormat::R8,
            FixtureFormat::Nv12,
            FixtureSize {
                width: 18,
                height: 2,
            },
        ),
        (
            FixtureFormat::Nv12,
            FixtureFormat::Grey,
            FixtureSize {
                width: 18,
                height: 2,
            },
        ),
    ];

    for (case_index, (lhs_format, rhs_format, size)) in cases.into_iter().enumerate() {
        let lhs = FrameFixture::new(size)
            .format(lhs_format)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x51a7_0000 ^ case_index as u32,
                low: 0,
                high: 255,
            })
            .build()
            .expect("lhs");
        let rhs = FrameFixture::new(size)
            .format(rhs_format)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x92b6_0000 ^ case_index as u32,
                low: 0,
                high: 255,
            })
            .build()
            .expect("rhs");
        let lhs_values = grayscale_arithmetic_luma_bytes(&lhs);
        let rhs_values = grayscale_arithmetic_luma_bytes(&rhs);
        let lhs_uv_before = grayscale_arithmetic_plane_bytes(&lhs, 1);
        let rhs_uv_before = grayscale_arithmetic_plane_bytes(&rhs, 1);

        for output_format in [FixtureFormat::R8, FixtureFormat::Grey] {
            for op_kind in [
                GrayscaleArithmeticOp::AbsDiff,
                GrayscaleArithmeticOp::SaturatingAdd,
                GrayscaleArithmeticOp::SaturatingSubtract,
                GrayscaleArithmeticOp::Min,
                GrayscaleArithmeticOp::Max,
            ] {
                for threshold in [None, Some(137), Some(0)] {
                    let expected =
                        grayscale_arithmetic_oracle(op_kind, threshold, &lhs_values, &rhs_values);
                    let frame = FrameFixture::new(size)
                        .format(output_format)
                        .build()
                        .expect("destination frame");
                    let mut dst = MaskFrame::try_from_frame(frame).expect("destination mask");
                    let mut op = GrayscaleArithmetic::new(GrayscaleArithmeticConfig {
                        op: op_kind,
                        threshold,
                    })
                    .with_metrics_level(CvMetricsLevel::Summary);

                    op.apply(GrayscaleArithmeticArgs {
                        lhs: (&lhs).into(),
                        rhs: (&rhs).into(),
                        dst: &mut dst,
                    })
                    .expect("tight grayscale arithmetic");

                    assert_eq!(
                        visible_mask_bytes(&dst, size.width as usize, size.height as usize),
                        expected,
                        "lhs={lhs_format:?}, rhs={rhs_format:?}, output={output_format:?}, \
                         op={op_kind:?}, threshold={threshold:?}"
                    );
                    assert_eq!(dst.as_frame().descriptor().fourcc, output_format.fourcc());
                    assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Serial);
                    assert_eq!(op.metrics().worker_threads, 1);
                    assert_eq!(
                        grayscale_arithmetic_plane_bytes(&lhs, 1),
                        lhs_uv_before,
                        "lhs NV12 UV changed"
                    );
                    assert_eq!(
                        grayscale_arithmetic_plane_bytes(&rhs, 1),
                        rhs_uv_before,
                        "rhs NV12 UV changed"
                    );
                }
            }
        }
    }
}

#[test]
fn grayscale_arithmetic_strided_native_fallback_preserves_padding() {
    let size = FixtureSize {
        width: 17,
        height: 3,
    };
    let lhs = FrameFixture::new(size)
        .format(FixtureFormat::R8)
        .stride_padding(3)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x5171_0001,
            low: 0,
            high: 255,
        })
        .build()
        .expect("lhs");
    let rhs = FrameFixture::new(size)
        .format(FixtureFormat::Grey)
        .stride_padding(5)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x5171_0002,
            low: 0,
            high: 255,
        })
        .build()
        .expect("rhs");
    let lhs_values = grayscale_arithmetic_luma_bytes(&lhs);
    let rhs_values = grayscale_arithmetic_luma_bytes(&rhs);

    for op in [
        GrayscaleArithmeticOp::AbsDiff,
        GrayscaleArithmeticOp::SaturatingAdd,
        GrayscaleArithmeticOp::SaturatingSubtract,
        GrayscaleArithmeticOp::Min,
        GrayscaleArithmeticOp::Max,
    ] {
        for threshold in [None, Some(127), Some(0)] {
            let frame = FrameFixture::new(size)
                .format(FixtureFormat::Grey)
                .stride_padding(7)
                .build()
                .expect("destination frame");
            let mut dst = MaskFrame::try_from_frame(frame).expect("destination mask");

            GrayscaleArithmetic::new(GrayscaleArithmeticConfig { op, threshold })
                .apply(GrayscaleArithmeticArgs {
                    lhs: (&lhs).into(),
                    rhs: (&rhs).into(),
                    dst: &mut dst,
                })
                .expect("strided grayscale arithmetic");

            assert_eq!(
                visible_mask_bytes(&dst, 17, 3),
                grayscale_arithmetic_oracle(op, threshold, &lhs_values, &rhs_values),
                "op={op:?}, threshold={threshold:?}"
            );
            assert_mask_padding(&dst, 17, 3, 7);
        }
    }
}

#[test]
fn grayscale_arithmetic_rejects_tight_source_destination_alias_before_dispatch() {
    let size = FixtureSize {
        width: 8,
        height: 2,
    };
    let resolution = eidos_core::Resolution::new(size.width, size.height).expect("resolution");
    let format = eidos_core::MediaFormat::new(
        FourCc::R8,
        resolution,
        eidos_core::ColorSpace::Unknown,
        eidos_core::ColorRange::Unknown,
    );
    let layouts =
        eidos_core::Layouts::new(&[eidos_core::PlaneLayout::new(0, 8, 16)]).expect("layouts");
    let shared = std::sync::Arc::new(eidos_core::HostMemory::new(16));
    let lhs_pool: eidos_core::FramePool<()> = eidos_core::FramePool::new(
        eidos_core::BufferSize::new(16, 0),
        [Box::new(GrayscaleArithmeticAliasBacking(shared.clone()))
            as Box<dyn eidos_core::BufferMemory>],
    )
    .expect("lhs pool");
    let dst_pool: eidos_core::FramePool<()> = eidos_core::FramePool::new(
        eidos_core::BufferSize::new(16, 0),
        [Box::new(GrayscaleArithmeticAliasBacking(shared)) as Box<dyn eidos_core::BufferMemory>],
    )
    .expect("dst pool");
    let mut lhs = lhs_pool
        .acquire(eidos_core::FrameEntry::new(0, 0, format, layouts))
        .expect("lhs");
    lhs.write()
        .expect("write")
        .plane(0)
        .expect("plane")
        .data
        .fill(0x5a);
    let dst_frame = dst_pool
        .acquire(eidos_core::FrameEntry::new(0, 0, format, layouts))
        .expect("dst");
    let mut dst = MaskFrame::try_from_frame(dst_frame).expect("destination mask");
    let rhs = FrameFixture::new(size).build().expect("rhs");

    let error = GrayscaleArithmetic::new(GrayscaleArithmeticConfig {
        op: GrayscaleArithmeticOp::AbsDiff,
        threshold: None,
    })
    .apply(GrayscaleArithmeticArgs {
        lhs: (&lhs).into(),
        rhs: (&rhs).into(),
        dst: &mut dst,
    })
    .expect_err("aliased source and destination must be rejected");

    assert!(matches!(error, EidosError::IncompatibleFrames { .. }));
}

#[cfg(feature = "rayon")]
#[test]
fn grayscale_arithmetic_large_tight_native_plane_keeps_auto_rayon_route() {
    let size = FixtureSize {
        width: 512,
        height: 1024,
    };
    let lhs = FrameFixture::new(size)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x71a0_0001,
            low: 0,
            high: 255,
        })
        .build()
        .expect("lhs");
    let rhs = FrameFixture::new(size)
        .format(FixtureFormat::Grey)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x71a0_0002,
            low: 0,
            high: 255,
        })
        .build()
        .expect("rhs");
    let lhs_values = grayscale_arithmetic_luma_bytes(&lhs);
    let rhs_values = grayscale_arithmetic_luma_bytes(&rhs);
    let frame = FrameFixture::new(size)
        .format(FixtureFormat::Grey)
        .build()
        .expect("destination frame");
    let mut dst = MaskFrame::try_from_frame(frame).expect("destination mask");
    let mut op = GrayscaleArithmetic::new(GrayscaleArithmeticConfig {
        op: GrayscaleArithmeticOp::Max,
        threshold: Some(173),
    })
    .with_metrics_level(CvMetricsLevel::Summary);
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("pool");

    pool.install(|| {
        op.apply(GrayscaleArithmeticArgs {
            lhs: (&lhs).into(),
            rhs: (&rhs).into(),
            dst: &mut dst,
        })
    })
    .expect("parallel grayscale arithmetic");

    assert_eq!(
        visible_mask_bytes(&dst, 512, 1024),
        grayscale_arithmetic_oracle(
            GrayscaleArithmeticOp::Max,
            Some(173),
            &lhs_values,
            &rhs_values,
        )
    );
    assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Rayon);
    assert_eq!(op.metrics().worker_threads, 2);
}

fn grayscale_arithmetic_luma_bytes(frame: &eidos_core::FrameLease) -> Vec<u8> {
    let rows = eidos_frame::luma_source(frame, eidos_frame::LumaPolicy::PreferNative)
        .expect("luma source")
        .rows()
        .expect("luma rows");
    let mut values = Vec::with_capacity(rows.width().saturating_mul(rows.len()));
    for y in 0..rows.len() {
        let row = rows.row(y).expect("luma row");
        for x in 0..rows.width() {
            values.push(row.value(x).expect("luma value"));
        }
    }
    values
}

fn grayscale_arithmetic_plane_bytes(
    frame: &eidos_core::FrameLease,
    plane_index: usize,
) -> Option<Vec<u8>> {
    frame
        .planes()
        .get(plane_index)
        .map(|plane| plane.data().to_vec())
}

fn grayscale_arithmetic_oracle(
    op: GrayscaleArithmeticOp,
    threshold: Option<u8>,
    lhs: &[u8],
    rhs: &[u8],
) -> Vec<u8> {
    lhs.iter()
        .copied()
        .zip(rhs.iter().copied())
        .map(|(lhs, rhs)| {
            let value = match op {
                GrayscaleArithmeticOp::AbsDiff => lhs.abs_diff(rhs),
                GrayscaleArithmeticOp::SaturatingAdd => lhs.saturating_add(rhs),
                GrayscaleArithmeticOp::SaturatingSubtract => lhs.saturating_sub(rhs),
                GrayscaleArithmeticOp::Min => lhs.min(rhs),
                GrayscaleArithmeticOp::Max => lhs.max(rhs),
            };
            threshold.map_or(value, |level| 0u8.wrapping_sub((value >= level) as u8))
        })
        .collect()
}

#[derive(Debug)]
struct GrayscaleArithmeticAliasBacking(std::sync::Arc<eidos_core::HostMemory>);

// SAFETY: delegates every `BufferMemory` invariant to the wrapped `HostMemory`
// allocation, which remains valid and CPU-writable for the lifetime of this handle.
#[allow(unsafe_code)]
unsafe impl eidos_core::BufferMemory for GrayscaleArithmeticAliasBacking {
    fn kind(&self) -> eidos_core::MemoryKind {
        eidos_core::MemoryKind::Host
    }

    fn len(&self) -> usize {
        self.0.len()
    }

    fn cpu_ptr(&self) -> Option<core::ptr::NonNull<u8>> {
        self.0.cpu_ptr()
    }

    fn cpu_writable(&self) -> bool {
        true
    }
}

/// Invert over widths that reach every register tail and past two
/// registers, with and without stride padding: every byte is complemented
/// (0 and 255 swap), and the padding is untouched.
#[test]
fn invert_rows_match_the_mask_rule_at_every_width_and_tail() {
    crate::accel::conform_all(
        &[
            ("eidos.mask.invert", daedalus_accel::Backend::Neon32),
            ("eidos.mask.invert", daedalus_accel::Backend::Rvv),
            ("eidos.mask.invert", daedalus_accel::Backend::Neon64),
            ("eidos.mask.invert", daedalus_accel::Backend::X86Avx2),
            ("eidos.mask.invert", daedalus_accel::Backend::X86Sse2),
        ],
        || {
            for width in (1u32..=70).chain([95, 96, 97, 127, 128, 129, 257, 1001]) {
                for (height, padding) in [(1u32, 0usize), (3, 0), (2, 5)] {
                    let size = FixtureSize { width, height };
                    let mut mask = FrameFixture::new(size)
                        .stride_padding(padding)
                        .pattern(FixturePattern::DeterministicNoise {
                            seed: 0x1a7e_0000 ^ width,
                            low: 0,
                            high: 3,
                        })
                        .build_mask()
                        .expect("mask");
                    let (w, h) = (width as usize, height as usize);
                    let values = visible_mask_bytes(&mask, w, h);
                    let expected: Vec<u8> = values.iter().map(|&value| !value).collect();
                    InvertMask::new()
                        .apply(InvertMaskArgs { mask: &mut mask })
                        .expect("invert");
                    assert_eq!(
                        visible_mask_bytes(&mask, w, h),
                        expected,
                        "{width}x{height} padding {padding}"
                    );
                    if padding > 0 {
                        assert_padding_bytes(mask.as_frame(), w, h, padding);
                    }
                }
            }
        },
    );
}

/// Mask fills run eidos-frame's RVV fill rows where the core has V.
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
#[test]
fn rvv_mask_fill_runs_the_rvv_fill_rows() {
    crate::accel::conform("eidos.mask.fill", daedalus_accel::Backend::Rvv, || {
        mask_copy_fill_and_sparse_apply_support_roi_workflows();
        for width in [1usize, 15, 16, 17, 33, 257, 1283] {
            let mut row = vec![7u8; width + 3];
            let backend = eidos_frame::fill_u8_row_with_backend(width, &mut row, 255);
            assert_eq!(
                backend == eidos_core::CvBackendKind::Rvv,
                eidos_frame::rvv::available(),
                "width {width}"
            );
            assert!(row[..width].iter().all(|&v| v == 255), "width {width}");
            assert!(row[width..].iter().all(|&v| v == 7), "width {width}");
        }
    });
}
