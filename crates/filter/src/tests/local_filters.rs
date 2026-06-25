use super::*;

#[test]
fn local_filters_cover_rank_min_max_mean_and_range_modes() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[10, 30, 90]));
    let mut min = luma_dst(3, 1, 0);
    let mut max = luma_dst(3, 1, 0);
    let mut mean = luma_dst(3, 1, 0);
    let mut range = luma_dst(3, 1, 0);
    let mut rank = luma_dst(3, 1, 0);

    for (mode, dst) in [
        (LocalFilterMode::Min, &mut min),
        (LocalFilterMode::Max, &mut max),
        (LocalFilterMode::Mean, &mut mean),
        (LocalFilterMode::Range, &mut range),
        (LocalFilterMode::Rank { rank: 100 }, &mut rank),
    ] {
        LocalFilter::new(LocalFilterConfig {
            radius: 1,
            mode,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs { src: &src, dst })
        .expect("local filter");
    }

    assert_eq!(
        min.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[10, 10, 30]
    );
    assert_eq!(
        max.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[30, 90, 90]
    );
    assert_eq!(
        mean.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[17, 43, 70]
    );
    assert_eq!(
        range
            .as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[20, 80, 60]
    );
    assert_eq!(
        rank.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[30, 90, 90]
    );
}

#[test]
fn local_filter_metrics_report_native_path_and_scratch() {
    let src = luma_src(3, 1, 0, &[10, 30, 90]);
    let mut dst = luma_dst(3, 1, 0);
    let mut filter = LocalFilter::new(LocalFilterConfig {
        radius: 1,
        mode: LocalFilterMode::Range,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    filter
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("local filter");

    let metrics = filter.metrics();
    assert_eq!(metrics.operation_id, CvOperationId::FilterLocal);
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 3);
    assert_eq!(metrics.counters.output_pixels_written, 3);
    assert_eq!(metrics.counters.input_bytes_read, 3);
    assert_eq!(metrics.counters.output_bytes_written, 3);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        filter.scratch_capacity_pixels()
    );
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2]
    );
}

#[test]
fn local_filters_match_full_frame_clamp_oracles() {
    let source = [
        5, 30, 80, 120, 160, 20, 45, 90, 140, 180, 15, 60, 110, 150, 210, 35, 70, 100, 170, 220,
    ];
    let src = luma_src(5, 4, 2, &source);

    for mode in [
        LocalFilterMode::Min,
        LocalFilterMode::Max,
        LocalFilterMode::Mean,
        LocalFilterMode::Range,
        LocalFilterMode::Median,
        LocalFilterMode::Rank { rank: 75 },
    ] {
        let mut dst = luma_dst(5, 4, 3);
        LocalFilter::new(LocalFilterConfig {
            radius: 1,
            mode,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("local filter");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), 5, 4),
            local_filter_clamp_oracle(&source, 5, 4, 1, mode),
            "mode {mode:?}"
        );
    }
}

#[test]
fn generic_local_min_max_mean_range_stream_without_window_scratch() {
    let source = [
        5, 30, 80, 120, 160, 20, 45, 90, 140, 180, 15, 60, 110, 150, 210, 35, 70, 100, 170, 220,
    ];
    let src = luma_src(5, 4, 2, &source);

    for mode in [
        LocalFilterMode::Min,
        LocalFilterMode::Max,
        LocalFilterMode::Mean,
        LocalFilterMode::Range,
    ] {
        let mut dst = luma_dst(5, 4, 3);
        let mut filter = LocalFilter::new(LocalFilterConfig {
            radius: 2,
            mode,
            border: BorderMode::Clamp,
        });
        filter
            .apply(FrameToFrameArgs {
                src: &src,
                dst: &mut dst,
            })
            .expect("local filter");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), 5, 4),
            local_filter_clamp_oracle(&source, 5, 4, 2, mode),
            "mode {mode:?}"
        );
        if mode == LocalFilterMode::Mean {
            assert_eq!(filter.scratch_capacity_pixels(), 0);
        } else {
            assert!(filter.scratch_capacity_pixels() <= 10 * 5 + 5 * std::mem::size_of::<usize>());
        }
    }
}

#[test]
fn large_local_min_max_range_use_separable_clamp_path() {
    let source = [
        5, 30, 80, 120, 160, 200, 240, 20, 45, 90, 140, 180, 210, 230, 15, 60, 110, 150, 190, 215,
        235, 35, 70, 100, 170, 220, 225, 245, 10, 55, 95, 135, 175, 205, 250, 25, 65, 105, 145,
        185, 195, 255,
    ];
    let src = luma_src(7, 6, 2, &source);

    for mode in [
        LocalFilterMode::Min,
        LocalFilterMode::Max,
        LocalFilterMode::Range,
    ] {
        let mut dst = luma_dst(7, 6, 3);
        let mut filter = LocalFilter::new(LocalFilterConfig {
            radius: 3,
            mode,
            border: BorderMode::Clamp,
        });
        filter
            .apply(FrameToFrameArgs {
                src: &src,
                dst: &mut dst,
            })
            .expect("large local min/max filter");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), 7, 6),
            local_filter_clamp_oracle(&source, 7, 6, 3, mode),
            "mode {mode:?}"
        );
        assert!(
            filter.scratch_capacity_pixels()
                <= source.len() * 4 + 13 * std::mem::size_of::<usize>(),
            "unexpected retained scratch for mode {mode:?}: {}",
            filter.scratch_capacity_pixels()
        );
    }
}

#[test]
fn local_window_filters_match_oracles_for_one_row_and_one_column() {
    let one_row = [9, 80, 12, 200, 33];
    let row_src = luma_src(5, 1, 2, &one_row);
    let mut gaussian_row = luma_dst(5, 1, 1);
    GaussianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &row_src,
        dst: &mut gaussian_row,
    })
    .expect("one-row gaussian blur");
    assert_eq!(
        visible_luma_bytes(gaussian_row.as_frame(), 5, 1),
        gaussian_3x3_clamp_oracle(&one_row, 5, 1)
    );

    let mut local_row = luma_dst(5, 1, 1);
    LocalFilter::new(LocalFilterConfig {
        radius: 1,
        mode: LocalFilterMode::Range,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &row_src,
        dst: &mut local_row,
    })
    .expect("one-row local range");
    assert_eq!(
        visible_luma_bytes(local_row.as_frame(), 5, 1),
        local_filter_clamp_oracle(&one_row, 5, 1, 1, LocalFilterMode::Range)
    );

    let one_column = [9, 80, 12, 200, 33];
    let column_src = luma_src(1, 5, 2, &one_column);
    let mut median_column = luma_dst(1, 5, 2);
    MedianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &column_src,
        dst: &mut median_column,
    })
    .expect("one-column median blur");
    assert_eq!(
        visible_luma_bytes(median_column.as_frame(), 1, 5),
        median_blur_oracle(&one_column, 1, 5, 1)
    );
}
