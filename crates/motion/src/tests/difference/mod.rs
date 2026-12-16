use super::*;
use eidos_core::CvBackendKind;
use eidos_core::{
    CvEventKind, CvInstrumentedOp, CvMetricsLevel, CvParallelismKind, CvPathKind, CvPathPolicy,
    EidosError, FourCc, FrameLease, FrameLeaseCompat as _, MotionMask, Rgb8, cv_path_declaration,
};
use eidos_geometry::{PointF, RectI};
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};
mod packed_sources;
mod threshold_hysteresis;

#[test]
fn frame_difference_identical_frames_produce_empty_mask() {
    let prev = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::Solid(42))
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::Solid(42))
    .build()
    .expect("current");
    let mut dst = motion_mask(4, 2, 2);

    FrameDifference::new(FrameDifferenceConfig {
        threshold: 0,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: (&prev).into(),
        current: (&current).into(),
        dst: &mut dst,
    })
    .expect("difference");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..4], &[0, 0, 0, 0]);
    assert_eq!(&plane.data()[4..6], &[0xA5, 0xA5]);
    assert_eq!(&plane.data()[6..10], &[0, 0, 0, 0]);
    assert_eq!(&plane.data()[10..12], &[0xA5, 0xA5]);
}

#[test]
fn frame_difference_marks_changed_region() {
    let prev = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .build()
    .expect("prev");
    let mut current = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .build()
    .expect("current");
    current
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[2..=3].fill(80);
            }
        });
    let mut dst = motion_mask(5, 3, 1);

    FrameDifference::new(FrameDifferenceConfig {
        threshold: 10,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: (&prev).into(),
        current: (&current).into(),
        dst: &mut dst,
    })
    .expect("difference");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..5], &[0, 0, 0, 0, 0]);
    assert_eq!(&plane.data()[6..11], &[0, 0, 255, 255, 0]);
    assert_eq!(&plane.data()[12..17], &[0, 0, 0, 0, 0]);
    assert_eq!(&plane.data()[5..6], &[0xA5]);
}

#[test]
fn difference_rows_preserve_padding_on_one_column_frames() {
    let prev_values = [10, 80, 200, 60, 30];
    let current_values = [10, 110, 150, 100, 90];
    let mut prev = FrameFixture::new(FixtureSize {
        width: 1,
        height: 5,
    })
    .stride_padding(3)
    .pattern(FixturePattern::Zero)
    .build()
    .expect("prev");
    prev.visible_rows_mut(0)
        .expect("prev rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0] = prev_values[y];
        });
    let mut current = FrameFixture::new(FixtureSize {
        width: 1,
        height: 5,
    })
    .stride_padding(4)
    .pattern(FixturePattern::Zero)
    .build()
    .expect("current");
    current
        .visible_rows_mut(0)
        .expect("current rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0] = current_values[y];
        });

    let mut mask = motion_mask(1, 5, 2);
    FrameDifference::new(FrameDifferenceConfig {
        threshold: 30,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: (&prev).into(),
        current: (&current).into(),
        dst: &mut mask,
    })
    .expect("frame difference one-column");
    let expected_mask = [0, 0, 255, 255, 255];
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    let stride = plane.stride();
    for (y, &expected) in expected_mask.iter().enumerate() {
        assert_eq!(plane.data()[y * stride], expected, "mask row {y}");
        assert_eq!(
            &plane.data()[y * stride + 1..y * stride + stride],
            &[0xA5; 2],
            "mask row {y} padding"
        );
    }

    let mut diff = heatmap(1, 5, 2);
    AbsoluteDifference::new(eidos_frame::LumaPolicy::PreferNative)
        .apply(AbsoluteDifferenceArgs {
            prev: (&prev).into(),
            current: (&current).into(),
            dst: &mut diff,
        })
        .expect("absolute difference one-column");
    let expected_diff = [0, 30, 50, 40, 60];
    let plane = diff.as_frame().planes().pop().expect("diff plane");
    let stride = plane.stride();
    for (y, &expected) in expected_diff.iter().enumerate() {
        assert_eq!(plane.data()[y * stride], expected, "diff row {y}");
        assert_eq!(
            &plane.data()[y * stride + 1..y * stride + stride],
            &[0xA5; 2],
            "diff row {y} padding"
        );
    }
}

#[test]
fn frame_difference_metrics_report_native_path_and_roi() {
    let prev = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::Solid(10))
    .build()
    .expect("prev");
    let mut current = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::Solid(10))
    .build()
    .expect("current");
    current
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data()[2] = 80;
        });
    let mut dst = motion_mask(4, 2, 0);
    let mut op = FrameDifference::new(FrameDifferenceConfig {
        threshold: 20,
        ..FrameDifferenceConfig::default()
    })
    .with_metrics_level(CvMetricsLevel::Summary);

    op.apply_roi(FrameDifferenceRoiArgs {
        prev: (&prev).into(),
        current: (&current).into(),
        dst: &mut dst,
        roi: eidos_frame::FrameRoi {
            x: 2,
            y: 0,
            width: 2,
            height: 2,
        },
    })
    .expect("roi difference");

    let metrics = op.metrics();
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.roi_dimensions.expect("roi").width, 2);
    assert_eq!(metrics.counters.input_pixels_read, 8);
    assert_eq!(metrics.counters.output_pixels_written, 4);
    assert_eq!(metrics.counters.previous_input_bytes_read, 4);
    assert_eq!(metrics.counters.input_bytes_read, 4);
    assert_eq!(metrics.counters.output_bytes_written, 4);
    assert_eq!(metrics.selected_parallelism, CvParallelismKind::Serial);
    assert_eq!(metrics.worker_threads, 1);
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
#[test]
fn frame_difference_x86_metrics_match_the_kernel_selected_for_each_source_kind() {
    fn selected_backend(
        prev_format: FixtureFormat,
        current_format: FixtureFormat,
        threshold: u8,
    ) -> CvBackendKind {
        let size = FixtureSize {
            width: 34,
            height: 6,
        };
        let prev = FrameFixture::new(size)
            .format(prev_format)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x51ce_5005,
                low: 0,
                high: 255,
            })
            .build()
            .expect("previous frame");
        let current = FrameFixture::new(size)
            .format(current_format)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x51ce_6006,
                low: 0,
                high: 255,
            })
            .build()
            .expect("current frame");
        let mut dst = motion_mask(size.width, size.height, 0);
        let mut op = FrameDifference::new(FrameDifferenceConfig {
            threshold,
            ..FrameDifferenceConfig::default()
        })
        .with_metrics_level(CvMetricsLevel::Summary);
        op.apply(FrameDifferenceArgs {
            prev: (&prev).into(),
            current: (&current).into(),
            dst: &mut dst,
        })
        .expect("frame difference");
        op.metrics().selected_backend
    }

    // Native and mixed native/packed pairs run on the vector lanes; packed
    // pairs too where the backend splits channels natively (AVX2), else on
    // eidos-frame's packed rows (SSSE3 shuffles, or scalar on the SSE2
    // baseline a no_std build without target features selects); YUYV
    // pairs keep the SSE2 stride-2 row.
    let vector = super::vector_backend();
    let packed = if crate::lanes::packed_lanes(cfg!(target_arch = "x86_64")) {
        vector
    } else if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Ssse3) {
        CvBackendKind::X86Ssse3
    } else {
        CvBackendKind::ScalarSpecialized
    };
    assert_eq!(
        selected_backend(FixtureFormat::R8, FixtureFormat::Nv12, 16),
        vector
    );
    assert_eq!(
        selected_backend(FixtureFormat::Rgb3, FixtureFormat::Bgr3, 16),
        packed
    );
    assert_eq!(
        selected_backend(FixtureFormat::Rgba, FixtureFormat::Bgra, 16),
        packed
    );
    assert_eq!(
        selected_backend(FixtureFormat::Yuyv, FixtureFormat::Yuyv, 16),
        CvBackendKind::X86Sse2
    );
    assert_eq!(
        selected_backend(FixtureFormat::Yuyv, FixtureFormat::Yuyv, u8::MAX),
        CvBackendKind::ScalarSpecialized
    );
    assert_eq!(
        selected_backend(FixtureFormat::R8, FixtureFormat::Bgr3, 16),
        vector
    );
    assert_eq!(
        selected_backend(FixtureFormat::R8, FixtureFormat::Yuyv, 16),
        vector
    );
    assert_eq!(
        selected_backend(FixtureFormat::Yuyv, FixtureFormat::R8, 16),
        vector
    );
}

/// A YUYV frame paired with a stored native luma row, the pair the
/// absolute-difference and frame-difference nodes form from their previous
/// frame, runs on the vector lanes at every even width: below one register,
/// across a register boundary and in a ragged tail. YUYV rows need even
/// widths.
#[cfg(any(
    feature = "simd",
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
    all(feature = "neon", target_arch = "aarch64"),
))]
#[test]
fn mixed_yuyv_and_native_luma_pairs_report_the_vector_lanes_at_every_width() {
    use threshold_hysteresis::luma_encoded_frame;
    let vector = super::vector_backend();
    for (prev_format, current_format) in [
        (FixtureFormat::R8, FixtureFormat::Yuyv),
        (FixtureFormat::Yuyv, FixtureFormat::R8),
    ] {
        for width in (2..=40).step_by(2).chain([66, 130, 258]) {
            let height = 2;
            let luma = |seed: usize| -> Vec<u8> {
                (0..width * height)
                    .map(|index| ((index * 37 + seed * 11) % 251) as u8)
                    .collect()
            };
            let prev = luma_encoded_frame(prev_format, width, height, 0, &luma(3));
            let current = luma_encoded_frame(current_format, width, height, 0, &luma(8));
            let mut heat = heatmap(width as u32, height as u32, 0);
            let mut absolute = AbsoluteDifference::new(eidos_frame::LumaPolicy::PreferNative)
                .with_metrics_level(CvMetricsLevel::Summary);
            absolute
                .apply(AbsoluteDifferenceArgs {
                    prev: (&prev).into(),
                    current: (&current).into(),
                    dst: &mut heat,
                })
                .expect("absolute difference");
            assert_eq!(
                absolute.metrics().selected_backend,
                vector,
                "abs {prev_format:?}->{current_format:?} width {width}"
            );
            let mut mask = motion_mask(width as u32, height as u32, 0);
            let mut frame = FrameDifference::new(FrameDifferenceConfig {
                threshold: 16,
                ..FrameDifferenceConfig::default()
            })
            .with_metrics_level(CvMetricsLevel::Summary);
            frame
                .apply(FrameDifferenceArgs {
                    prev: (&prev).into(),
                    current: (&current).into(),
                    dst: &mut mask,
                })
                .expect("frame difference");
            assert_eq!(
                frame.metrics().selected_backend,
                vector,
                "frame {prev_format:?}->{current_format:?} width {width}"
            );
        }
    }
}

#[cfg(feature = "rayon")]
#[test]
fn frame_difference_parallel_native_rows_match_oracle_and_preserve_padding() {
    let size = FixtureSize {
        width: 512,
        height: 512,
    };
    let prev = FrameFixture::new(size)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0xd1ff_2026,
            low: 0,
            high: 255,
        })
        .build()
        .expect("prev");
    let current = FrameFixture::new(size)
        .stride_padding(9)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0xd2ff_2026,
            low: 0,
            high: 255,
        })
        .build()
        .expect("current");
    let prev_rows = prev.visible_rows(0).expect("prev rows");
    let current_rows = current.visible_rows(0).expect("current rows");
    let mut expected = Vec::with_capacity(512 * 512);
    let mut expected_abs = Vec::with_capacity(512 * 512);
    for y in 0..512 {
        for (prev, current) in prev_rows
            .row(y)
            .expect("prev row")
            .data()
            .iter()
            .zip(current_rows.row(y).expect("current row").data())
        {
            let difference = current.abs_diff(*prev);
            expected.push(0u8.wrapping_sub((difference > 31) as u8));
            expected_abs.push(difference);
        }
    }
    let mut dst = motion_mask(512, 512, 5);
    let mut op = FrameDifference::new(FrameDifferenceConfig {
        threshold: 31,
        ..FrameDifferenceConfig::default()
    })
    .with_metrics_level(CvMetricsLevel::Summary);
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("pool");

    pool.install(|| {
        op.apply(FrameDifferenceArgs {
            prev: (&prev).into(),
            current: (&current).into(),
            dst: &mut dst,
        })
    })
    .expect("frame difference");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    let mut actual = Vec::with_capacity(expected.len());
    for row in plane.data().chunks_exact(517) {
        actual.extend_from_slice(&row[..512]);
        assert!(row[512..].iter().all(|value| *value == 0xa5));
    }
    assert_eq!(actual, expected);
    assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Rayon);
    assert_eq!(op.metrics().worker_threads, 2);
    assert_eq!(op.metrics().selected_backend, super::vector_backend());

    let mut heatmap = heatmap(512, 512, 5);
    let mut absolute = AbsoluteDifference::new(eidos_frame::LumaPolicy::PreferNative)
        .with_metrics_level(CvMetricsLevel::Summary);
    pool.install(|| {
        absolute.apply(AbsoluteDifferenceArgs {
            prev: (&prev).into(),
            current: (&current).into(),
            dst: &mut heatmap,
        })
    })
    .expect("absolute difference");
    let plane = heatmap.as_frame().planes().pop().expect("heatmap plane");
    let mut actual_abs = Vec::with_capacity(expected_abs.len());
    for row in plane.data().chunks_exact(517) {
        actual_abs.extend_from_slice(&row[..512]);
        assert!(row[512..].iter().all(|value| *value == 0xa5));
    }
    assert_eq!(actual_abs, expected_abs);
    assert_eq!(
        absolute.metrics().selected_parallelism,
        CvParallelismKind::Rayon
    );
    assert_eq!(absolute.metrics().worker_threads, 2);
    assert_eq!(absolute.metrics().selected_backend, super::vector_backend());
}

#[cfg(feature = "rayon")]
#[test]
fn frame_difference_large_tight_planes_keep_rayon_selection_for_every_mode() {
    // Large enough for the light luma-pair gate on two workers.
    let size = FixtureSize {
        width: 512,
        height: 2048,
    };
    let prev = FrameFixture::new(size)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x71ff_2026,
            low: 0,
            high: 255,
        })
        .build()
        .expect("tight previous frame");
    let current = FrameFixture::new(size)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x72ff_2026,
            low: 0,
            high: 255,
        })
        .build()
        .expect("tight current frame");
    let prev_data = prev
        .try_as_contiguous_visible_plane(0)
        .expect("previous plane")
        .expect("tight previous data");
    let current_data = current
        .try_as_contiguous_visible_plane(0)
        .expect("current plane")
        .expect("tight current data");
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("pool");

    for mode in [
        DifferenceMode::Absolute,
        DifferenceMode::CurrentBrighter,
        DifferenceMode::CurrentDarker,
    ] {
        let expected: Vec<_> = prev_data
            .iter()
            .zip(current_data.iter())
            .map(|(prev, current)| {
                let delta = match mode {
                    DifferenceMode::Absolute => current.abs_diff(*prev),
                    DifferenceMode::CurrentBrighter => current.saturating_sub(*prev),
                    DifferenceMode::CurrentDarker => prev.saturating_sub(*current),
                };
                0u8.wrapping_sub((delta > 31) as u8)
            })
            .collect();
        let mut dst = motion_mask(512, 2048, 0);
        let mut op = FrameDifference::new(FrameDifferenceConfig {
            threshold: 31,
            mode,
            ..FrameDifferenceConfig::default()
        })
        .with_metrics_level(CvMetricsLevel::Summary);

        pool.install(|| {
            op.apply(FrameDifferenceArgs {
                prev: (&prev).into(),
                current: (&current).into(),
                dst: &mut dst,
            })
        })
        .expect("parallel tight frame difference");

        assert_eq!(
            dst.as_frame()
                .try_as_contiguous_visible_plane(0)
                .expect("destination plane")
                .expect("tight destination"),
            expected
        );
        assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Rayon);
        assert_eq!(op.metrics().worker_threads, 2);
    }
}

#[test]
fn absolute_roi_threshold_and_heatmap_trail_primitives_work() {
    crate::accel::conform_scalar(&["eidos.motion.heat_map_fade"], || {
        let prev = FrameFixture::new(FixtureSize {
            width: 4,
            height: 2,
        })
        .pattern(FixturePattern::Solid(10))
        .build()
        .expect("prev");
        let mut current = FrameFixture::new(FixtureSize {
            width: 4,
            height: 2,
        })
        .pattern(FixturePattern::Solid(10))
        .build()
        .expect("current");
        current
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|y, mut row| {
                if y == 0 {
                    row.data()[1] = 60;
                    row.data()[2] = 80;
                }
                if y == 1 {
                    row.data()[2] = 40;
                }
            });

        let mut diff = heatmap(4, 2, 1);
        AbsoluteDifference::new(eidos_frame::LumaPolicy::PreferNative)
            .apply(AbsoluteDifferenceArgs {
                prev: (&prev).into(),
                current: (&current).into(),
                dst: &mut diff,
            })
            .expect("absolute difference");
        let plane = diff.as_frame().planes().pop().expect("diff plane");
        assert_eq!(&plane.data()[0..4], &[0, 50, 70, 0]);

        let mut roi_diff = heatmap(4, 2, 1);
        let mut roi_absolute = AbsoluteDifference::new(eidos_frame::LumaPolicy::PreferNative)
            .with_metrics_level(CvMetricsLevel::Summary);
        roi_absolute
            .apply_roi(AbsoluteDifferenceRoiArgs {
                prev: (&prev).into(),
                current: (&current).into(),
                dst: &mut roi_diff,
                roi: eidos_frame::FrameRoi {
                    x: 2,
                    y: 0,
                    width: 2,
                    height: 2,
                },
            })
            .expect("roi absolute difference");
        let plane = roi_diff.as_frame().planes().pop().expect("roi diff plane");
        assert_eq!(&plane.data()[0..4], &[0, 0, 70, 0]);
        assert_eq!(plane.data()[4], 0xA5);
        assert_eq!(&plane.data()[5..9], &[0, 0, 30, 0]);
        assert_eq!(
            roi_absolute.metrics().selected_backend,
            super::vector_backend()
        );
        assert_eq!(
            roi_absolute.metrics().selected_parallelism,
            CvParallelismKind::Serial
        );

        let mut roi_mask = motion_mask(4, 2, 0);
        let mut roi_difference = FrameDifference::new(FrameDifferenceConfig {
            threshold: 20,
            ..FrameDifferenceConfig::default()
        })
        .with_metrics_level(CvMetricsLevel::Summary);
        roi_difference
            .apply_roi(FrameDifferenceRoiArgs {
                prev: (&prev).into(),
                current: (&current).into(),
                dst: &mut roi_mask,
                roi: eidos_frame::FrameRoi {
                    x: 2,
                    y: 0,
                    width: 2,
                    height: 2,
                },
            })
            .expect("roi difference");
        let plane = roi_mask.as_frame().planes().pop().expect("roi plane");
        assert_eq!(&plane.data()[0..8], &[0, 0, 255, 0, 0, 0, 255, 0]);
        // ROI rows run the same vector kernel as whole rows.
        assert_eq!(
            roi_difference.metrics().selected_backend,
            super::vector_backend()
        );

        let mut hysteresis = motion_mask(4, 2, 0);
        let mut threshold = ThresholdDifference::new(ThresholdDifferenceConfig {
            low: 25,
            high: 60,
            ..ThresholdDifferenceConfig::default()
        })
        .with_metrics_level(CvMetricsLevel::Summary);
        threshold
            .apply(FrameDifferenceArgs {
                prev: (&prev).into(),
                current: (&current).into(),
                dst: &mut hysteresis,
            })
            .expect("hysteresis");
        let scratch_capacity = threshold.scratch_capacity_bytes();
        threshold
            .apply(FrameDifferenceArgs {
                prev: (&prev).into(),
                current: (&current).into(),
                dst: &mut hysteresis,
            })
            .expect("hysteresis reuse");
        assert_eq!(threshold.scratch_capacity_bytes(), scratch_capacity);
        assert_eq!(threshold.metrics().selected_path, CvPathKind::Native);
        assert_eq!(
            threshold.metrics().selected_backend,
            super::vector_backend()
        );
        assert_eq!(
            threshold.metrics().selected_parallelism,
            CvParallelismKind::Serial
        );
        assert_eq!(threshold.metrics().worker_threads, 1);
        assert_eq!(
            threshold.metrics().counters.scratch_high_water_bytes,
            scratch_capacity
        );
        let plane = hysteresis
            .as_frame()
            .planes()
            .pop()
            .expect("hysteresis plane");
        assert_eq!(&plane.data()[0..8], &[0, 255, 255, 0, 0, 0, 255, 0]);

        let mut trail = heatmap(4, 2, 0);
        MotionTrail::new(MotionTrailConfig {
            active_increment: 10,
            inactive_decay: 1,
        })
        .apply(MotionTrailArgs {
            mask: &hysteresis,
            heatmap: &mut trail,
        })
        .expect("trail");
        HeatMapFade::new(HeatMapFadeConfig { decay: 4 })
            .apply(HeatMapFadeArgs {
                heatmap: &mut trail,
            })
            .expect("fade");
        let plane = trail.as_frame().planes().pop().expect("trail plane");
        assert_eq!(&plane.data()[0..8], &[0, 6, 6, 0, 0, 0, 6, 0]);
    });
}

#[test]
fn motion_trail_accepts_every_nonzero_mask_byte_and_preserves_both_paddings() {
    crate::accel::conform_scalar(&["eidos.motion.trail_motion"], || {
        let width = 17usize;
        let height = 3usize;
        let mut mask = motion_mask(width as u32, height as u32, 5);
        mask.as_frame_mut()
            .visible_rows_mut(0)
            .expect("mask rows")
            .for_each_row_mut(|y, mut row| {
                const MASK_VALUES: [u8; 8] = [0, 1, 2, 17, 127, 128, 254, 255];
                for (x, value) in row.data().iter_mut().enumerate() {
                    *value = MASK_VALUES[(x * 5 + y * 3) % MASK_VALUES.len()];
                }
            });
        let mask_before = mask
            .as_frame()
            .planes()
            .pop()
            .expect("mask plane")
            .data()
            .to_vec();

        let mut heatmap = heatmap(width as u32, height as u32, 7);
        heatmap
            .as_frame_mut()
            .visible_rows_mut(0)
            .expect("heatmap rows")
            .for_each_row_mut(|y, mut row| {
                for (x, value) in row.data().iter_mut().enumerate() {
                    *value = ((x * 37 + y * 53 + 3) & 0xff) as u8;
                }
            });

        let mask_rows = mask.as_frame().visible_rows(0).expect("mask rows");
        let heat_rows = heatmap.as_frame().visible_rows(0).expect("heatmap rows");
        let mut expected = Vec::with_capacity(width * height);
        for y in 0..height {
            for (&active, &value) in mask_rows
                .row(y)
                .expect("mask row")
                .data()
                .iter()
                .zip(heat_rows.row(y).expect("heatmap row").data())
            {
                expected.push(if active == 0 {
                    value.saturating_sub(4)
                } else {
                    value.saturating_add(32)
                });
            }
        }
        drop(heat_rows);
        drop(mask_rows);

        MotionTrail::new(MotionTrailConfig {
            active_increment: 32,
            inactive_decay: 4,
        })
        .apply(MotionTrailArgs {
            mask: &mask,
            heatmap: &mut heatmap,
        })
        .expect("trail");

        let plane = heatmap.as_frame().planes().pop().expect("heatmap plane");
        let stride = width + 7;
        let mut actual = Vec::with_capacity(expected.len());
        for row in plane.data().chunks_exact(stride) {
            actual.extend_from_slice(&row[..width]);
            assert!(row[width..].iter().all(|value| *value == 0xA5));
        }
        assert_eq!(actual, expected);
        assert_eq!(
            mask.as_frame().planes().pop().expect("mask plane").data(),
            mask_before
        );
    });
}

#[cfg(feature = "rayon")]
#[test]
fn trail_and_fade_parallel_rows_match_oracle_and_preserve_padding() {
    let width = 512usize;
    let height = 512usize;
    let mut mask = motion_mask(width as u32, height as u32, 7);
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("mask rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data().iter_mut().enumerate() {
                *value = if (x.wrapping_mul(17) + y.wrapping_mul(31)) % 5 == 0 {
                    255
                } else {
                    0
                };
            }
        });
    let mut heatmap = heatmap(width as u32, height as u32, 9);
    heatmap
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("heatmap rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data().iter_mut().enumerate() {
                *value = ((x * 11 + y * 23 + 7) & 0xff) as u8;
            }
        });
    let mask_rows = mask.as_frame().visible_rows(0).expect("mask rows");
    let heat_rows = heatmap.as_frame().visible_rows(0).expect("heatmap rows");
    let mut expected = Vec::with_capacity(width * height);
    for y in 0..height {
        let mask_row = mask_rows.row(y).expect("mask row");
        let heat_row = heat_rows.row(y).expect("heat row");
        for (mask, value) in mask_row.data().iter().zip(heat_row.data()) {
            let trailed = if *mask == 0 {
                value.saturating_sub(13)
            } else {
                value.saturating_add(37)
            };
            expected.push(trailed.saturating_sub(5));
        }
    }
    drop(heat_rows);
    drop(mask_rows);

    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("pool");
    let mut trail = MotionTrail::new(MotionTrailConfig {
        active_increment: 37,
        inactive_decay: 13,
    })
    .with_metrics_level(CvMetricsLevel::Summary);
    pool.install(|| {
        trail.apply(MotionTrailArgs {
            mask: &mask,
            heatmap: &mut heatmap,
        })
    })
    .expect("trail");

    let mut fade = HeatMapFade::new(HeatMapFadeConfig { decay: 5 })
        .with_metrics_level(CvMetricsLevel::Summary);
    pool.install(|| {
        fade.apply(HeatMapFadeArgs {
            heatmap: &mut heatmap,
        })
    })
    .expect("fade");
    let plane = heatmap.as_frame().planes().pop().expect("heatmap plane");
    let mut actual = Vec::with_capacity(expected.len());
    for row in plane.data().chunks_exact(width + 9) {
        actual.extend_from_slice(&row[..width]);
        assert!(row[width..].iter().all(|value| *value == 0xa5));
    }
    assert_eq!(actual, expected);
    assert_eq!(
        trail.metrics().selected_parallelism,
        CvParallelismKind::Rayon
    );
    assert_eq!(trail.metrics().worker_threads, 2);
    assert!(matches!(
        trail.metrics().selected_backend,
        CvBackendKind::ScalarSpecialized
            | CvBackendKind::PortableSimd
            | CvBackendKind::X86Sse2
            | CvBackendKind::Neon
    ));
    assert_eq!(
        fade.metrics().selected_parallelism,
        CvParallelismKind::Rayon
    );
    assert_eq!(fade.metrics().worker_threads, 2);
}

#[test]
fn frame_difference_cleanup_removes_isolated_motion() {
    let prev = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .build()
    .expect("prev");
    let mut current = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .build()
    .expect("current");
    current
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1] = 255;
            }
        });
    let mut dst = motion_mask(3, 3, 0);

    let mut op = FrameDifference::new(FrameDifferenceConfig {
        threshold: 1,
        cleanup: Some(MotionCleanupConfig { min_neighbors: 1 }),
        ..FrameDifferenceConfig::default()
    })
    .with_metrics_level(CvMetricsLevel::Summary);

    op.apply(FrameDifferenceArgs {
        prev: (&prev).into(),
        current: (&current).into(),
        dst: &mut dst,
    })
    .expect("difference");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..9], &[0; 9]);
    assert_eq!(op.metrics().counters.materializations, 1);
    assert_eq!(op.metrics().counters.temporary_bytes_allocated, 9);
    assert_eq!(op.metrics().counters.fallback_paths, 1);
    assert!(
        op.metrics()
            .events
            .iter()
            .any(|event| event.kind == CvEventKind::AllocatedTemporary)
    );
    assert!(
        op.metrics()
            .events
            .iter()
            .any(|event| event.kind == CvEventKind::FallbackPath)
    );
}

#[test]
fn frame_difference_reads_first_class_luma_sources() {
    for format in [
        FixtureFormat::Rgb3,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
        FixtureFormat::Yuyv,
        FixtureFormat::Nv12,
    ] {
        let prev = FrameFixture::new(FixtureSize {
            width: 2,
            height: 2,
        })
        .format(format)
        .pattern(FixturePattern::Solid(0))
        .build()
        .expect("prev");
        let current = FrameFixture::new(FixtureSize {
            width: 2,
            height: 2,
        })
        .format(format)
        .pattern(FixturePattern::Solid(255))
        .build()
        .expect("current");
        let mut dst = motion_mask(2, 2, 0);

        FrameDifference::new(FrameDifferenceConfig {
            threshold: 100,
            ..FrameDifferenceConfig::default()
        })
        .apply(FrameDifferenceArgs {
            prev: (&prev).into(),
            current: (&current).into(),
            dst: &mut dst,
        })
        .expect("difference");

        let plane = dst.as_frame().planes().pop().expect("dst plane");
        assert_eq!(&plane.data()[0..4], &[255, 255, 255, 255]);
    }
}

#[test]
fn frame_difference_rejects_mismatched_sizes_and_compressed_sources() {
    let prev = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .build()
    .expect("current");
    let mut dst = motion_mask(2, 1, 0);

    let err = FrameDifference::new(FrameDifferenceConfig {
        threshold: 1,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: (&prev).into(),
        current: (&current).into(),
        dst: &mut dst,
    })
    .expect_err("mismatched size should fail");
    assert!(matches!(err, EidosError::IncompatibleFrames { .. }));

    let compressed = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Mjpg)
    .build()
    .expect("compressed");
    let current = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build()
    .expect("current");
    let mut dst = motion_mask(2, 1, 0);
    let err = FrameDifference::new(FrameDifferenceConfig {
        threshold: 1,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: (&compressed).into(),
        current: (&current).into(),
        dst: &mut dst,
    })
    .expect_err("compressed source should fail");
    assert!(matches!(err, EidosError::FrameNotReadable { .. }));
}

#[test]
fn frame_difference_rejects_wrong_destination_format() {
    let prev = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build()
    .expect("current");
    let mut dst = MotionMask::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .format(FixtureFormat::Bgr3)
        .build()
        .expect("dst"),
    );

    let err = FrameDifference::new(FrameDifferenceConfig {
        threshold: 1,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: (&prev).into(),
        current: (&current).into(),
        dst: &mut dst,
    })
    .expect_err("destination format should fail");

    assert!(matches!(
        err,
        EidosError::InvalidRasterRole {
            fourcc: FourCc::BGR3,
            ..
        }
    ));
}

/// Whole-frame and ROI difference and absolute difference against a
/// per-pixel luma oracle, for every source format pair class, width and
/// mode, on tight and strided destinations.
#[test]
fn luma_pair_rows_and_rois_match_oracle_for_every_format_width_and_mode() {
    use threshold_hysteresis::{luma_encoded_frame, visible_luma_plane};
    let pairs = [
        (FixtureFormat::R8, FixtureFormat::Nv12),
        (FixtureFormat::Yuyv, FixtureFormat::Yuyv),
        (FixtureFormat::Rgb3, FixtureFormat::Rgb3),
        (FixtureFormat::Bgr3, FixtureFormat::Rgba),
        (FixtureFormat::Bgra, FixtureFormat::Bgra),
        (FixtureFormat::R8, FixtureFormat::Bgr3),
        (FixtureFormat::Yuyv, FixtureFormat::R8),
    ];
    let height = 4;
    for (prev_format, current_format) in pairs {
        for width in (2..72).step_by(2).chain([130, 258]) {
            let luma = |seed: usize| -> Vec<u8> {
                (0..width * height)
                    .map(|index| match (index * 5 + seed) % 7 {
                        0 => 0,
                        1 => 255,
                        _ => (index * 53 + seed * 17) as u8,
                    })
                    .collect()
            };
            let (prev_luma, current_luma) = (luma(2), luma(9));
            let prev = luma_encoded_frame(prev_format, width, height, 3, &prev_luma);
            let current = luma_encoded_frame(current_format, width, height, 0, &current_luma);
            let roi = eidos_frame::FrameRoi {
                x: 1,
                y: 1,
                width: (width as u32).saturating_sub(2).max(1),
                height: 2,
            };
            let in_roi = |index: usize| {
                let (x, y) = (index % width, index / width);
                (1..=2).contains(&y) && x >= 1 && x < 1 + roi.width as usize
            };
            for padding in [0, 5] {
                let mut heat = heatmap(width as u32, height as u32, padding);
                let mut absolute = AbsoluteDifference::new(eidos_frame::LumaPolicy::PreferNative);
                absolute
                    .apply(AbsoluteDifferenceArgs {
                        prev: (&prev).into(),
                        current: (&current).into(),
                        dst: &mut heat,
                    })
                    .expect("absolute difference");
                let expected: Vec<u8> = prev_luma
                    .iter()
                    .zip(&current_luma)
                    .map(|(&prev, &current)| current.abs_diff(prev))
                    .collect();
                assert_eq!(
                    visible_luma_plane(heat.as_frame(), width, height),
                    expected,
                    "abs {prev_format:?}->{current_format:?} width {width}"
                );
                absolute
                    .apply_roi(AbsoluteDifferenceRoiArgs {
                        prev: (&prev).into(),
                        current: (&current).into(),
                        dst: &mut heat,
                        roi,
                    })
                    .expect("ROI absolute difference");
                let roi_expected: Vec<u8> = expected
                    .iter()
                    .enumerate()
                    .map(|(index, &value)| if in_roi(index) { value } else { 0 })
                    .collect();
                assert_eq!(
                    visible_luma_plane(heat.as_frame(), width, height),
                    roi_expected,
                    "ROI abs {prev_format:?}->{current_format:?} width {width}"
                );

                for mode in [
                    DifferenceMode::Absolute,
                    DifferenceMode::CurrentBrighter,
                    DifferenceMode::CurrentDarker,
                ] {
                    for threshold in [0, 40, 255] {
                        let expected: Vec<u8> = prev_luma
                            .iter()
                            .zip(&current_luma)
                            .map(|(&prev, &current)| {
                                let delta = match mode {
                                    DifferenceMode::Absolute => current.abs_diff(prev),
                                    DifferenceMode::CurrentBrighter => current.saturating_sub(prev),
                                    DifferenceMode::CurrentDarker => prev.saturating_sub(current),
                                };
                                if delta > threshold { 255 } else { 0 }
                            })
                            .collect();
                        let mut mask = motion_mask(width as u32, height as u32, padding);
                        let mut op = FrameDifference::new(FrameDifferenceConfig {
                            threshold,
                            mode,
                            ..FrameDifferenceConfig::default()
                        });
                        op.apply(FrameDifferenceArgs {
                            prev: (&prev).into(),
                            current: (&current).into(),
                            dst: &mut mask,
                        })
                        .expect("frame difference");
                        assert_eq!(
                            visible_luma_plane(mask.as_frame(), width, height),
                            expected,
                            "{mode:?}/{threshold} {prev_format:?}->{current_format:?} width {width}"
                        );
                        op.apply_roi(FrameDifferenceRoiArgs {
                            prev: (&prev).into(),
                            current: (&current).into(),
                            dst: &mut mask,
                            roi,
                        })
                        .expect("ROI frame difference");
                        let roi_expected: Vec<u8> = expected
                            .iter()
                            .enumerate()
                            .map(|(index, &value)| if in_roi(index) { value } else { 0 })
                            .collect();
                        assert_eq!(
                            visible_luma_plane(mask.as_frame(), width, height),
                            roi_expected,
                            "ROI {mode:?}/{threshold} {prev_format:?}->{current_format:?} width {width}"
                        );
                    }
                }
            }
        }
    }
}

/// The heat-map fade and the trail rows (eidos-frame's NEON rows in a
/// `neon` build) against their byte oracles, over every tail width.
#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[test]
fn neon_fade_and_trail_rows_match_byte_oracles() {
    let backend = if cfg!(target_arch = "aarch64") {
        daedalus_accel::Backend::Neon64
    } else {
        daedalus_accel::Backend::Neon32
    };
    let pairs = [
        ("eidos.motion.heat_map_fade", backend),
        ("eidos.motion.trail_motion", backend),
    ];
    crate::accel::conform_all(&pairs, || {
        let byte = |i: usize, seed: usize| {
            (i.wrapping_mul(2_654_435_761).wrapping_add(seed * 40_503) >> 9) as u8
        };
        for width in (0..70).chain([127, 128, 129, 1280]) {
            for value in [1u8, 7, 128, 255] {
                let row: Vec<u8> = (0..width).map(|i| byte(i, value as usize)).collect();
                let mut got = row.clone();
                eidos_frame::saturating_sub_constant_u8_row(width, &mut got, value);
                let want: Vec<u8> = row.iter().map(|&v| v.saturating_sub(value)).collect();
                assert_eq!(got, want, "fade width {width} value {value}");

                let mask: Vec<u8> = (0..width)
                    .map(|i| {
                        if byte(i, 3).is_multiple_of(3) {
                            0
                        } else {
                            byte(i, 5) | 1
                        }
                    })
                    .collect();
                let (add, sub) = (value, value.wrapping_mul(3) | 1);
                let mut got = row.clone();
                eidos_frame::masked_saturating_add_else_sub_u8_row(
                    width, &mask, &mut got, add, sub,
                );
                let want: Vec<u8> = row
                    .iter()
                    .zip(&mask)
                    .map(|(&v, &m)| {
                        if m != 0 {
                            v.saturating_add(add)
                        } else {
                            v.saturating_sub(sub)
                        }
                    })
                    .collect();
                assert_eq!(got, want, "trail width {width} value {value}");
            }
        }
    });
}
