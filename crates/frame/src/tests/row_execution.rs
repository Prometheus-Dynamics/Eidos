use super::*;
use crate::row_execution::{
    RowExecutionMode, RowExecutionPolicy, auto_prefers_rayon, copy_visible_plane,
    copy_visible_plane_window, copy_visible_plane_window_with_policy,
    fold_visible_rows_with_policy, for_each_visible_row_mut, for_each_visible_row_mut_with_policy,
    for_each_visible_row_mut_with_policy_and_aux, for_each_visible_row_mut_with_policy_and_state,
    for_each_visible_row_mut_with_policy_and_two_aux, for_each_visible_row_pair_mut_with_state,
};
#[cfg(feature = "rayon")]
use crate::row_execution::{
    RowExecutionWorkHint, auto_prefers_rayon_with_hint,
    for_each_visible_row_mut_with_policy_and_hint,
};

#[test]
fn serial_executor_visits_tightly_packed_visible_rows() {
    let mut dst = frame(FourCc::R8, 7, 4, 7);

    let report =
        for_each_visible_row_mut_with_policy(&mut dst, 0, RowExecutionPolicy::Serial, |y, row| {
            assert_eq!(row.len(), 7);
            row.fill((y + 1) as u8);
            Ok(())
        })
        .expect("serial rows");

    assert_eq!(report.mode(), RowExecutionMode::Serial);
    assert!(!report.used_rayon());
    assert_eq!(report.worker_threads(), 1);
    assert_eq!(report.rows(), 4);
    assert_eq!(report.visible_bytes(), 28);
    let rows = dst.visible_rows(0).expect("visible rows");
    for y in 0..4 {
        assert_eq!(rows.row(y).expect("row").data(), &[(y + 1) as u8; 7]);
    }
}

#[test]
fn serial_executor_preserves_stride_padding() {
    const PADDING: u8 = 0xa5;
    let mut dst = frame(FourCc::R8, 5, 3, 9);
    {
        let mut planes = dst.planes_mut();
        planes[0].data().fill(PADDING);
    }

    for_each_visible_row_mut_with_policy(&mut dst, 0, RowExecutionPolicy::Serial, |y, row| {
        row.fill(10 + y as u8);
        Ok(())
    })
    .expect("strided rows");

    let planes = dst.planes();
    let data = planes[0].data();
    for (y, storage_row) in data.chunks_exact(9).enumerate() {
        assert_eq!(&storage_row[..5], &[10 + y as u8; 5]);
        assert_eq!(&storage_row[5..], &[PADDING; 4]);
    }
}

#[test]
fn paired_executor_visits_odd_tail_once_and_preserves_stride_padding() {
    const WIDTH: usize = 5;
    const HEIGHT: usize = 5;
    const STRIDE: usize = 9;
    const PADDING: u8 = 0xa5;
    let mut dst = frame(FourCc::R8, WIDTH as u32, HEIGHT as u32, STRIDE);
    dst.planes_mut()[0].data().fill(PADDING);

    let report = for_each_visible_row_pair_mut_with_state(
        &mut dst,
        0,
        Vec::<usize>::new,
        |visited, first_y, first, second| {
            visited.push(first_y);
            first.fill((first_y + 1) as u8);
            if let Some(second) = second {
                second.fill((first_y + 2) as u8);
            } else {
                assert_eq!(first_y, HEIGHT - 1);
            }
            Ok(())
        },
    )
    .expect("paired serial rows");

    assert_eq!(report.mode(), RowExecutionMode::Serial);
    assert_eq!(report.worker_threads(), 1);
    assert_eq!(report.rows(), HEIGHT);
    assert_eq!(report.visible_bytes(), WIDTH * HEIGHT);
    for (y, storage_row) in dst.planes()[0].data().chunks_exact(STRIDE).enumerate() {
        assert_eq!(&storage_row[..WIDTH], &[(y + 1) as u8; WIDTH]);
        assert_eq!(&storage_row[WIDTH..], &[PADDING; STRIDE - WIDTH]);
    }
}

#[test]
fn visible_plane_copy_handles_tight_and_strided_rows_without_touching_padding() {
    for (src_stride, dst_stride) in [(5usize, 5usize), (9, 11)] {
        let mut src = frame(FourCc::R8, 5, 3, src_stride);
        let mut dst = frame(FourCc::R8, 5, 3, dst_stride);
        src.planes_mut()[0].data().fill(0x3c);
        dst.planes_mut()[0].data().fill(0xa5);
        src.visible_rows_mut(0)
            .expect("source rows")
            .for_each_row_mut(|y, mut row| row.data().fill((y + 7) as u8));

        let report = copy_visible_plane(&src, &mut dst, 0).expect("visible plane copy");
        assert_eq!(report.mode(), RowExecutionMode::Serial);
        assert_eq!(report.rows(), 3);
        assert_eq!(report.visible_bytes(), 15);

        for (y, storage_row) in dst.planes()[0].data().chunks_exact(dst_stride).enumerate() {
            assert_eq!(&storage_row[..5], &[(y + 7) as u8; 5]);
            assert!(storage_row[5..].iter().all(|value| *value == 0xa5));
        }
    }
}

#[test]
fn visible_plane_window_serial_covers_all_direct_layout_aliases_and_strides() {
    const SOURCE_WIDTH: usize = 7;
    const SOURCE_HEIGHT: usize = 5;
    const WINDOW_X: usize = 2;
    const WINDOW_Y: usize = 1;
    const WINDOW_WIDTH: usize = 3;
    const WINDOW_HEIGHT: usize = 3;
    const SOURCE_GUARD: u8 = 0xd1;
    const DESTINATION_GUARD: u8 = 0xa5;

    for (fourcc, bytes_per_pixel) in [
        (FourCc::R8, 1usize),
        (FourCc::GREY, 1),
        (FourCc::RG24, 3),
        (FourCc::RGB3, 3),
        (FourCc::BGR3, 3),
        (FourCc::BG24, 3),
        (FourCc::RGBA, 4),
        (FourCc::BGRA, 4),
    ] {
        let source_row_bytes = SOURCE_WIDTH * bytes_per_pixel;
        let destination_row_bytes = WINDOW_WIDTH * bytes_per_pixel;
        for (source_padding, destination_padding) in [(0usize, 0usize), (0, 5), (7, 0), (7, 11)] {
            let source_stride = source_row_bytes + source_padding;
            let destination_stride = destination_row_bytes + destination_padding;
            let mut source = frame(
                fourcc,
                SOURCE_WIDTH as u32,
                SOURCE_HEIGHT as u32,
                source_stride,
            );
            let mut destination = frame(
                fourcc,
                WINDOW_WIDTH as u32,
                WINDOW_HEIGHT as u32,
                destination_stride,
            );
            source.planes_mut()[0].data().fill(SOURCE_GUARD);
            destination.planes_mut()[0].data().fill(DESTINATION_GUARD);
            source
                .visible_rows_mut(0)
                .expect("source rows")
                .for_each_row_mut(|y, mut row| {
                    for (x, value) in row.data().iter_mut().enumerate() {
                        *value = (y * 67 + x * 13 + bytes_per_pixel) as u8;
                    }
                });
            let source_before = source.planes()[0].data().to_vec();

            let report = copy_visible_plane_window_with_policy(
                &source,
                &mut destination,
                0,
                WINDOW_X * bytes_per_pixel,
                WINDOW_Y,
                RowExecutionPolicy::Serial,
            )
            .expect("serial visible window");

            assert_eq!(report.mode(), RowExecutionMode::Serial);
            assert_eq!(report.worker_threads(), 1);
            assert_eq!(report.rows(), WINDOW_HEIGHT);
            assert_eq!(
                report.visible_bytes(),
                destination_row_bytes * WINDOW_HEIGHT
            );
            for (dy, storage_row) in destination.planes()[0]
                .data()
                .chunks_exact(destination_stride)
                .enumerate()
            {
                let source_start = (WINDOW_Y + dy) * source_stride + WINDOW_X * bytes_per_pixel;
                assert_eq!(
                    &storage_row[..destination_row_bytes],
                    &source_before[source_start..source_start + destination_row_bytes],
                    "format={fourcc}, source_padding={source_padding}, destination_padding={destination_padding}"
                );
                assert!(
                    storage_row[destination_row_bytes..]
                        .iter()
                        .all(|value| *value == DESTINATION_GUARD)
                );
            }
            assert_eq!(
                source.planes()[0].data(),
                source_before,
                "source changed for {fourcc}"
            );
        }
    }
}

#[test]
fn visible_plane_window_handles_tiny_windows_at_zero_and_last_edges() {
    let mut source = frame(FourCc::R8, 2, 2, 5);
    source.planes_mut()[0].data().fill(0xd1);
    source
        .visible_rows_mut(0)
        .expect("source rows")
        .for_each_row_mut(|y, mut row| {
            row.data()
                .copy_from_slice(if y == 0 { &[3, 7] } else { &[11, 19] });
        });

    for (source_x, source_y, expected) in [(0usize, 0usize, 3u8), (1, 1, 19)] {
        let mut destination = frame(FourCc::R8, 1, 1, 4);
        destination.planes_mut()[0].data().fill(0xa5);
        let report = copy_visible_plane_window(&source, &mut destination, 0, source_x, source_y)
            .expect("tiny visible window");
        assert_eq!(report.mode(), RowExecutionMode::Serial);
        assert_eq!(
            destination.planes()[0].data(),
            &[expected, 0xa5, 0xa5, 0xa5]
        );
    }
}

#[test]
fn visible_plane_window_rejects_alias_bounds_and_overflow_without_writes() {
    let source = frame(FourCc::R8, 5, 4, 8);
    for (source_x, source_y) in [(3usize, 0usize), (0, 3), (usize::MAX, 0), (0, usize::MAX)] {
        let mut destination = frame(FourCc::R8, 3, 2, 7);
        destination.planes_mut()[0].data().fill(0xa5);
        let before = destination.planes()[0].data().to_vec();
        let error = copy_visible_plane_window_with_policy(
            &source,
            &mut destination,
            0,
            source_x,
            source_y,
            RowExecutionPolicy::Serial,
        )
        .expect_err("invalid visible window");
        assert!(matches!(error, EidosError::InvalidFrameDescriptor { .. }));
        assert_eq!(destination.planes()[0].data(), before);
    }

    let format = MediaFormat::new(
        FourCc::R8,
        Resolution::new(2, 2).expect("resolution"),
        ColorSpace::Unknown,
    );
    let layouts = smallvec![PlaneLayout {
        offset: 0,
        len: 4,
        stride: 2,
    }];
    let backing: Arc<dyn ExternalBacking> = Arc::new(GpuOnlyBacking);
    let source =
        FrameLease::from_external(FrameMeta::new(format, 0), layouts.clone(), backing.clone());
    let mut destination = FrameLease::from_external(FrameMeta::new(format, 0), layouts, backing);
    assert!(matches!(
        copy_visible_plane_window(&source, &mut destination, 0, 0, 0),
        Err(EidosError::IncompatibleFrames { .. })
    ));
}

#[test]
fn executor_propagates_row_errors_and_stops_serial_work() {
    let mut dst = frame(FourCc::R8, 4, 3, 4);

    let error =
        for_each_visible_row_mut_with_policy(&mut dst, 0, RowExecutionPolicy::Serial, |y, row| {
            if y == 1 {
                return Err(EidosError::OperationFailed {
                    context: "row-test".to_owned(),
                    reason: "sentinel".to_owned(),
                });
            }
            row.fill(9);
            Ok(())
        })
        .expect_err("row error");

    assert!(matches!(
        error,
        EidosError::OperationFailed { context, reason }
            if context == "row-test" && reason == "sentinel"
    ));
    let rows = dst.visible_rows(0).expect("visible rows");
    assert_eq!(rows.row(0).expect("row 0").data(), &[9; 4]);
    assert_eq!(rows.row(1).expect("row 1").data(), &[0; 4]);
    assert_eq!(rows.row(2).expect("row 2").data(), &[0; 4]);
}

#[test]
fn auto_policy_keeps_small_work_serial() {
    assert!(!auto_prefers_rayon(4, 32));
    let mut dst = frame(FourCc::R8, 8, 4, 8);
    let report = for_each_visible_row_mut(&mut dst, 0, |_, row| {
        row.fill(3);
        Ok(())
    })
    .expect("small traversal");

    assert_eq!(report.mode(), RowExecutionMode::Serial);
    assert_eq!(report.worker_threads(), 1);
}

#[cfg(all(feature = "rayon", not(target_arch = "aarch64")))]
#[test]
fn work_hints_preserve_the_historical_auto_gate_off_aarch64() {
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("local Rayon pool");
    pool.install(|| {
        for hint in [
            RowExecutionWorkHint::Balanced,
            RowExecutionWorkHint::LightNative,
            RowExecutionWorkHint::ComputeHeavy,
        ] {
            assert!(auto_prefers_rayon_with_hint(512, 512 * 512, hint));
        }
        // Bandwidth-bound work also needs the light-kernel total (512 KiB).
        let bandwidth = RowExecutionWorkHint::BandwidthBound;
        assert!(!auto_prefers_rayon_with_hint(512, 512 * 512, bandwidth));
        assert!(!auto_prefers_rayon_with_hint(511, 511 * 1024, bandwidth));
        assert!(auto_prefers_rayon_with_hint(512, 512 * 1024, bandwidth));
    });
}

#[cfg(all(feature = "rayon", target_arch = "aarch64"))]
#[test]
fn aarch64_work_hints_keep_myra_light_work_serial_but_compute_parallel() {
    const WIDTH: usize = 2160;
    const HEIGHT: usize = 2880;
    const VISIBLE_BYTES: usize = WIDTH * HEIGHT;
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(4)
        .build()
        .expect("local Rayon pool");
    pool.install(|| {
        assert!(!auto_prefers_rayon_with_hint(
            HEIGHT,
            VISIBLE_BYTES,
            RowExecutionWorkHint::BandwidthBound,
        ));
        assert!(!auto_prefers_rayon_with_hint(
            HEIGHT,
            VISIBLE_BYTES,
            RowExecutionWorkHint::LightNative,
        ));
        assert!(auto_prefers_rayon_with_hint(
            HEIGHT,
            VISIBLE_BYTES,
            RowExecutionWorkHint::ComputeHeavy,
        ));
    });
}

#[cfg(feature = "rayon")]
#[test]
fn explicit_policies_override_work_hints() {
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("local Rayon pool");
    let mut forced_parallel = frame(FourCc::R8, 8, 4, 8);
    let parallel = pool
        .install(|| {
            for_each_visible_row_mut_with_policy_and_hint(
                &mut forced_parallel,
                0,
                RowExecutionPolicy::Rayon,
                RowExecutionWorkHint::BandwidthBound,
                |_, row| {
                    row.fill(1);
                    Ok(())
                },
            )
        })
        .expect("forced hinted Rayon rows");
    assert_eq!(parallel.mode(), RowExecutionMode::Rayon);
    assert_eq!(parallel.worker_threads(), 2);

    let mut forced_serial = frame(FourCc::R8, 512, 512, 512);
    let serial = pool
        .install(|| {
            for_each_visible_row_mut_with_policy_and_hint(
                &mut forced_serial,
                0,
                RowExecutionPolicy::Serial,
                RowExecutionWorkHint::ComputeHeavy,
                |_, row| {
                    row.fill(2);
                    Ok(())
                },
            )
        })
        .expect("forced hinted serial rows");
    assert_eq!(serial.mode(), RowExecutionMode::Serial);
    assert_eq!(serial.worker_threads(), 1);
}

#[test]
fn serial_stateful_rows_reuse_one_scratch_and_fold_ignores_padding() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    const WIDTH: usize = 17;
    const HEIGHT: usize = 9;
    const STRIDE: usize = 24;
    const PADDING: u8 = 0xee;
    let mut frame = frame(FourCc::R8, WIDTH as u32, HEIGHT as u32, STRIDE);
    frame.planes_mut()[0].data().fill(PADDING);
    let initializations = AtomicUsize::new(0);
    let report = for_each_visible_row_mut_with_policy_and_state(
        &mut frame,
        0,
        RowExecutionPolicy::Serial,
        || {
            initializations.fetch_add(1, Ordering::Relaxed);
            vec![0u8; WIDTH]
        },
        |scratch, y, row| {
            scratch.fill((y * 17) as u8);
            row.copy_from_slice(scratch);
            Ok(())
        },
    )
    .expect("stateful serial rows");
    assert_eq!(report.mode(), RowExecutionMode::Serial);
    assert_eq!(initializations.load(Ordering::Relaxed), 1);

    let (histogram, fold_report) = fold_visible_rows_with_policy(
        &frame,
        0,
        RowExecutionPolicy::Serial,
        || [0u64; 256],
        |histogram, _, row| {
            for value in row {
                histogram[usize::from(*value)] += 1;
            }
            Ok(())
        },
        |histogram, other| {
            for (value, other) in histogram.iter_mut().zip(other) {
                *value += other;
            }
            Ok(())
        },
    )
    .expect("serial histogram fold");
    assert_eq!(fold_report.mode(), RowExecutionMode::Serial);
    assert_eq!(histogram.iter().sum::<u64>(), (WIDTH * HEIGHT) as u64);
    for y in 0..HEIGHT {
        assert_eq!(histogram[y * 17], WIDTH as u64);
    }
    assert_eq!(histogram[usize::from(PADDING)], 0);
    for storage_row in frame.planes()[0].data().chunks_exact(STRIDE) {
        assert_eq!(&storage_row[WIDTH..], &[PADDING; STRIDE - WIDTH]);
    }
}

#[test]
fn serial_auxiliary_rows_are_typed_aligned_and_preserve_frame_padding() {
    const WIDTH: usize = 5;
    const HEIGHT: usize = 3;
    const STRIDE: usize = 9;
    const AUX_WIDTH: usize = 4;
    let mut frame = frame(FourCc::R8, WIDTH as u32, HEIGHT as u32, STRIDE);
    frame.planes_mut()[0].data().fill(0xa5);
    let mut auxiliary = vec![0i32; AUX_WIDTH * HEIGHT];

    let report = for_each_visible_row_mut_with_policy_and_aux(
        &mut frame,
        0,
        RowExecutionPolicy::Serial,
        &mut auxiliary,
        AUX_WIDTH,
        |y, frame_row, auxiliary_row| {
            frame_row.fill((y + 11) as u8);
            for (x, value) in auxiliary_row.iter_mut().enumerate() {
                *value = (y * 100 + x) as i32;
            }
            Ok(())
        },
    )
    .expect("serial auxiliary rows");

    assert_eq!(report.mode(), RowExecutionMode::Serial);
    assert_eq!(report.worker_threads(), 1);
    assert_eq!(
        auxiliary,
        vec![0, 1, 2, 3, 100, 101, 102, 103, 200, 201, 202, 203]
    );
    for (y, storage_row) in frame.planes()[0].data().chunks_exact(STRIDE).enumerate() {
        assert_eq!(&storage_row[..WIDTH], &[(y + 11) as u8; WIDTH]);
        assert_eq!(&storage_row[WIDTH..], &[0xa5; STRIDE - WIDTH]);
    }
}

#[test]
fn auxiliary_row_layout_validation_rejects_zero_width_and_mismatched_lengths() {
    let mut frame = frame(FourCc::R8, 5, 3, 8);
    let mut short = vec![0u16; 14];
    let error = for_each_visible_row_mut_with_policy_and_aux(
        &mut frame,
        0,
        RowExecutionPolicy::Serial,
        &mut short,
        5,
        |_, _, _| Ok(()),
    )
    .expect_err("short auxiliary storage");
    assert!(matches!(error, EidosError::InvalidFrameLayout { .. }));

    let mut empty = Vec::<u16>::new();
    let error = for_each_visible_row_mut_with_policy_and_aux(
        &mut frame,
        0,
        RowExecutionPolicy::Serial,
        &mut empty,
        0,
        |_, _, _| Ok(()),
    )
    .expect_err("zero-width auxiliary rows");
    assert!(matches!(error, EidosError::InvalidFrameDescriptor { .. }));

    let mut first = vec![0u16; 15];
    let mut second = vec![0f32; 12];
    let error = for_each_visible_row_mut_with_policy_and_two_aux(
        &mut frame,
        0,
        RowExecutionPolicy::Serial,
        &mut first,
        5,
        &mut second,
        5,
        |_, _, _, _| Ok(()),
    )
    .expect_err("short second auxiliary storage");
    assert!(matches!(error, EidosError::InvalidFrameLayout { .. }));
}

#[cfg(not(feature = "rayon"))]
#[test]
fn forced_rayon_reports_missing_feature() {
    let mut dst = frame(FourCc::R8, 8, 4, 8);
    let error =
        for_each_visible_row_mut_with_policy(&mut dst, 0, RowExecutionPolicy::Rayon, |_, _| Ok(()))
            .expect_err("missing Rayon feature");

    assert!(matches!(
        error,
        EidosError::OperationFailed { context, reason }
            if context == "eidos-frame::row_execution"
                && reason.contains("without the eidos-frame rayon feature")
    ));

    let source = frame(FourCc::R8, 8, 4, 8);
    let mut destination = frame(FourCc::R8, 4, 2, 4);
    let error = copy_visible_plane_window_with_policy(
        &source,
        &mut destination,
        0,
        2,
        1,
        RowExecutionPolicy::Rayon,
    )
    .expect_err("window copy missing Rayon feature");
    assert!(matches!(
        error,
        EidosError::OperationFailed { context, reason }
            if context == "eidos-frame::row_execution"
                && reason.contains("without the eidos-frame rayon feature")
    ));
}

#[cfg(feature = "rayon")]
#[test]
fn auto_policy_uses_active_local_rayon_pool() {
    use std::sync::{
        Barrier,
        atomic::{AtomicUsize, Ordering},
    };

    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("local Rayon pool");
    let mut dst = frame(FourCc::R8, 512, 512, 520);
    {
        let mut planes = dst.planes_mut();
        planes[0].data().fill(0x7b);
    }
    let arrivals = AtomicUsize::new(0);
    let seen_workers = AtomicUsize::new(0);
    let first_two = Barrier::new(2);

    let report = pool
        .install(|| {
            assert!(auto_prefers_rayon(512, 512 * 512));
            for_each_visible_row_mut(&mut dst, 0, |y, row| {
                if let Some(worker) = rayon::current_thread_index() {
                    seen_workers.fetch_or(1usize << worker, Ordering::Relaxed);
                }
                if arrivals.fetch_add(1, Ordering::Relaxed) < 2 {
                    first_two.wait();
                }
                row.fill((y & 0xff) as u8);
                Ok(())
            })
        })
        .expect("Rayon rows");

    assert_eq!(report.mode(), RowExecutionMode::Rayon);
    assert!(report.used_rayon());
    assert_eq!(report.worker_threads(), 2);
    assert_eq!(seen_workers.load(Ordering::Relaxed).count_ones(), 2);

    let rows = dst.visible_rows(0).expect("visible rows");
    for y in 0..512 {
        assert_eq!(rows.row(y).expect("row").data(), &[(y & 0xff) as u8; 512]);
    }
    let planes = dst.planes();
    for storage_row in planes[0].data().chunks_exact(520) {
        assert_eq!(&storage_row[512..], &[0x7b; 8]);
    }
}

#[cfg(feature = "rayon")]
#[test]
fn visible_plane_window_forced_rayon_preserves_rows_padding_and_source() {
    const SOURCE_WIDTH: usize = 65;
    const SOURCE_HEIGHT: usize = 33;
    const SOURCE_STRIDE: usize = 72;
    const WINDOW_WIDTH: usize = 31;
    const WINDOW_HEIGHT: usize = 17;
    const DESTINATION_STRIDE: usize = 37;
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("local Rayon pool");
    let mut source = frame(
        FourCc::R8,
        SOURCE_WIDTH as u32,
        SOURCE_HEIGHT as u32,
        SOURCE_STRIDE,
    );
    source.planes_mut()[0].data().fill(0xd1);
    source
        .visible_rows_mut(0)
        .expect("source rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data().iter_mut().enumerate() {
                *value = (y * 29 + x * 11) as u8;
            }
        });
    let source_before = source.planes()[0].data().to_vec();
    let mut destination = frame(
        FourCc::R8,
        WINDOW_WIDTH as u32,
        WINDOW_HEIGHT as u32,
        DESTINATION_STRIDE,
    );
    destination.planes_mut()[0].data().fill(0xa5);

    let report = pool
        .install(|| {
            copy_visible_plane_window_with_policy(
                &source,
                &mut destination,
                0,
                7,
                9,
                RowExecutionPolicy::Rayon,
            )
        })
        .expect("forced Rayon visible window");

    assert_eq!(report.mode(), RowExecutionMode::Rayon);
    assert_eq!(report.worker_threads(), 2);
    for (dy, destination_row) in destination.planes()[0]
        .data()
        .chunks_exact(DESTINATION_STRIDE)
        .enumerate()
    {
        let source_start = (9 + dy) * SOURCE_STRIDE + 7;
        assert_eq!(
            &destination_row[..WINDOW_WIDTH],
            &source_before[source_start..source_start + WINDOW_WIDTH]
        );
        assert!(
            destination_row[WINDOW_WIDTH..]
                .iter()
                .all(|value| *value == 0xa5)
        );
    }
    assert_eq!(source.planes()[0].data(), source_before);
}

#[cfg(feature = "rayon")]
#[test]
fn forced_rayon_stateful_rows_and_read_only_fold_match_serial() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    const WIDTH: usize = 257;
    const HEIGHT: usize = 96;
    const STRIDE: usize = 269;
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("local Rayon pool");
    let mut frame = frame(FourCc::R8, WIDTH as u32, HEIGHT as u32, STRIDE);
    frame.planes_mut()[0].data().fill(0xa5);
    let initializations = AtomicUsize::new(0);
    let report = pool
        .install(|| {
            for_each_visible_row_mut_with_policy_and_state(
                &mut frame,
                0,
                RowExecutionPolicy::Rayon,
                || {
                    initializations.fetch_add(1, Ordering::Relaxed);
                    vec![0u8; WIDTH]
                },
                |scratch, y, row| {
                    for (x, value) in scratch.iter_mut().enumerate() {
                        *value = (x.wrapping_mul(13).wrapping_add(y * 29) & 0xff) as u8;
                    }
                    row.copy_from_slice(scratch);
                    Ok(())
                },
            )
        })
        .expect("stateful Rayon rows");
    assert_eq!(report.mode(), RowExecutionMode::Rayon);
    assert_eq!(report.worker_threads(), 2);
    assert!(initializations.load(Ordering::Relaxed) >= 1);

    let fold = |policy| {
        pool.install(|| {
            fold_visible_rows_with_policy(
                &frame,
                0,
                policy,
                || [0u64; 256],
                |histogram, _, row| {
                    for value in row {
                        histogram[usize::from(*value)] += 1;
                    }
                    Ok(())
                },
                |histogram, other| {
                    for (value, other) in histogram.iter_mut().zip(other) {
                        *value += other;
                    }
                    Ok(())
                },
            )
        })
        .expect("histogram fold")
    };
    let (serial, serial_report) = fold(RowExecutionPolicy::Serial);
    let (parallel, parallel_report) = fold(RowExecutionPolicy::Rayon);
    assert_eq!(serial_report.mode(), RowExecutionMode::Serial);
    assert_eq!(parallel_report.mode(), RowExecutionMode::Rayon);
    assert_eq!(parallel_report.worker_threads(), 2);
    assert_eq!(parallel, serial);
    assert_eq!(parallel.iter().sum::<u64>(), (WIDTH * HEIGHT) as u64);
    for storage_row in frame.planes()[0].data().chunks_exact(STRIDE) {
        assert_eq!(&storage_row[WIDTH..], &[0xa5; STRIDE - WIDTH]);
    }
}

#[cfg(feature = "rayon")]
#[test]
fn forced_rayon_two_auxiliary_rows_update_disjoint_typed_models() {
    const WIDTH: usize = 257;
    const HEIGHT: usize = 96;
    const STRIDE: usize = 269;
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("local Rayon pool");
    let mut frame = frame(FourCc::R8, WIDTH as u32, HEIGHT as u32, STRIDE);
    frame.planes_mut()[0].data().fill(0xa5);
    let mut first = vec![0f32; WIDTH * HEIGHT];
    let mut second = vec![0u32; WIDTH * HEIGHT];

    let report = pool
        .install(|| {
            for_each_visible_row_mut_with_policy_and_two_aux(
                &mut frame,
                0,
                RowExecutionPolicy::Rayon,
                &mut first,
                WIDTH,
                &mut second,
                WIDTH,
                |y, dst, first_row, second_row| {
                    for x in 0..WIDTH {
                        let value = y * WIDTH + x;
                        first_row[x] = value as f32 + 0.5;
                        second_row[x] = value as u32;
                        dst[x] = (value & 0xff) as u8;
                    }
                    Ok(())
                },
            )
        })
        .expect("Rayon two-auxiliary rows");

    assert_eq!(report.mode(), RowExecutionMode::Rayon);
    assert_eq!(report.worker_threads(), 2);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let index = y * WIDTH + x;
            assert_eq!(first[index], index as f32 + 0.5);
            assert_eq!(second[index], index as u32);
        }
    }
    for (y, storage_row) in frame.planes()[0].data().chunks_exact(STRIDE).enumerate() {
        for (x, value) in storage_row[..WIDTH].iter().enumerate() {
            assert_eq!(*value, ((y * WIDTH + x) & 0xff) as u8);
        }
        assert_eq!(&storage_row[WIDTH..], &[0xa5; STRIDE - WIDTH]);
    }
}

#[cfg(feature = "rayon")]
#[test]
fn planned_parallelism_is_the_executor_decision() {
    use crate::row_execution::planned_parallelism;
    use eidos_core::CvParallelismKind;
    for threads in [1, 2, 4] {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .expect("local Rayon pool");
        pool.install(|| {
            for hint in [
                RowExecutionWorkHint::Balanced,
                RowExecutionWorkHint::BandwidthBound,
                RowExecutionWorkHint::LightNative,
                RowExecutionWorkHint::ComputeHeavy,
            ] {
                for (rows, width) in [(4, 64), (480, 640), (1080, 1920), (2880, 2160)] {
                    let bytes = rows * width;
                    let auto = planned_parallelism(RowExecutionPolicy::Auto, hint, rows, bytes)
                        .expect("auto plan");
                    let expected = if auto_prefers_rayon_with_hint(rows, bytes, hint) {
                        CvParallelismKind::Rayon
                    } else {
                        CvParallelismKind::Serial
                    };
                    assert_eq!(auto, expected, "{threads} threads {hint:?} {width}x{rows}");
                    for (policy, kind) in [
                        (RowExecutionPolicy::Serial, CvParallelismKind::Serial),
                        (RowExecutionPolicy::Rayon, CvParallelismKind::Rayon),
                    ] {
                        let planned = planned_parallelism(policy, hint, rows, bytes).expect("plan");
                        assert_eq!(planned, kind);
                    }
                }
            }
        });
    }
}
