use super::*;

#[test]
fn creates_luma_source_for_packed_color_without_copy() {
    let frame = frame(FourCc::BGR3, 4, 2, 12);
    let source = luma_source(&frame, LumaPolicy::PreferNative).expect("luma source");
    assert_eq!(
        source.kind(),
        LumaSourceKind::PackedColor(PackedChannels::Bgr)
    );
    assert_eq!(source.first_plane().expect("plane").stride(), 12);
}

#[test]
fn creates_luma_sources_for_every_first_class_format() {
    let nv12 = FrameLease::allocate_host_owned(
        MediaFormat::new(
            FourCc::NV12,
            Resolution::new(4, 2).expect("resolution"),
            ColorSpace::Unknown,
        ),
        0,
    )
    .expect("nv12");
    nv12.validate_plane_layouts().expect("nv12 layout");

    let cases = [
        (frame(FourCc::R8, 2, 1, 2), LumaSourceKind::Native),
        (frame(FourCc::GREY, 2, 1, 2), LumaSourceKind::Native),
        (
            frame(FourCc::RG24, 2, 1, 6),
            LumaSourceKind::PackedColor(PackedChannels::Rgb),
        ),
        (
            frame(FourCc::BGR3, 2, 1, 6),
            LumaSourceKind::PackedColor(PackedChannels::Bgr),
        ),
        (
            frame(FourCc::RGBA, 2, 1, 8),
            LumaSourceKind::PackedColor(PackedChannels::Rgba),
        ),
        (
            frame(FourCc::BGRA, 2, 1, 8),
            LumaSourceKind::PackedColor(PackedChannels::Bgra),
        ),
        (frame(FourCc::YUYV, 2, 1, 4), LumaSourceKind::Yuyv),
        (nv12, LumaSourceKind::Nv12),
    ];

    for (frame, expected) in cases {
        let source = luma_source(&frame, LumaPolicy::PreferNative).expect("luma source");
        assert_eq!(source.kind(), expected);
    }
}

#[test]
fn native_gray_and_nv12_luma_rows_borrow_plane_data_without_copy() {
    for fourcc in [FourCc::R8, FourCc::GREY] {
        let mut frame = frame(fourcc, 4, 2, 8);
        frame
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|y, mut row| {
                row.data()
                    .copy_from_slice(&[1 + y as u8, 2 + y as u8, 3 + y as u8, 4 + y as u8]);
            });
        let plane = frame.planes().pop().expect("plane");
        let plane_ptr = plane.data().as_ptr();
        let row = luma_source(&frame, LumaPolicy::PreferNative)
            .expect("source")
            .rows()
            .expect("rows")
            .row(0)
            .expect("row");

        assert_eq!(row.kind(), LumaSourceKind::Native);
        assert_eq!(row.data().as_ptr(), plane_ptr);
        assert_eq!(row.data(), &[1, 2, 3, 4]);
    }

    let mut nv12 = FrameLease::allocate_host_owned(
        MediaFormat::new(
            FourCc::NV12,
            Resolution::new(4, 2).expect("resolution"),
            ColorSpace::Unknown,
        ),
        0,
    )
    .expect("nv12");
    nv12.visible_rows_mut(0)
        .expect("y rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[10, 20, 30, 40]));
    let y_plane = nv12.planes().into_iter().next().expect("y plane");
    let y_ptr = y_plane.data().as_ptr();
    let row = luma_source(&nv12, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows")
        .row(0)
        .expect("row");

    assert_eq!(row.kind(), LumaSourceKind::Nv12);
    assert_eq!(row.data().as_ptr(), y_ptr);
    assert_eq!(row.data(), &[10, 20, 30, 40]);
}

#[test]
fn packed_and_planar_row_borrow_apis_expose_original_plane_storage() {
    let mut bgr = frame(FourCc::BGR3, 2, 1, 8);
    bgr.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[3, 5, 7, 11, 13, 17]));
    let packed_ptr = bgr
        .planes()
        .into_iter()
        .next()
        .expect("plane")
        .data()
        .as_ptr();
    let packed_rows = packed_color_source(&bgr)
        .expect("source")
        .rows()
        .expect("rows");
    let packed_row = packed_rows.row(0).expect("row");

    assert_eq!(packed_rows.channels(), PackedChannels::Bgr);
    assert_eq!(packed_row.data().as_ptr(), packed_ptr);
    assert_eq!(packed_row.data(), &[3, 5, 7, 11, 13, 17]);

    {
        let sink = packed_color_sink(&mut bgr).expect("sink");
        let mut rows = sink.rows_mut().expect("rows");
        rows.for_each_row_mut(|_, mut row| {
            assert_eq!(row.channels(), PackedChannels::Bgr);
            assert_eq!(row.data_mut().len(), 6);
            row.data_mut()[0] = 23;
        });
    }
    assert_eq!(
        bgr.visible_rows(0)
            .expect("rows")
            .row(0)
            .expect("row")
            .data()[0],
        23
    );
    {
        let mut raw_rows = plane_rows_mut(&mut bgr, 0).expect("raw packed plane rows");
        assert_eq!(raw_rows.width_bytes(), 6);
        raw_rows.for_each_row_mut(|_, mut row| row.data_mut()[1] = 29);
    }
    assert_eq!(
        plane_rows(&bgr, 0)
            .expect("raw packed plane rows")
            .width_bytes(),
        6
    );
    assert_eq!(
        bgr.visible_rows(0)
            .expect("rows")
            .row(0)
            .expect("row")
            .data()[1],
        29
    );

    let mut nv12 = FrameLease::allocate_host_owned(
        MediaFormat::new(
            FourCc::NV12,
            Resolution::new(4, 2).expect("resolution"),
            ColorSpace::Unknown,
        ),
        0,
    )
    .expect("nv12");
    nv12.visible_rows_mut(0)
        .expect("y rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[1, 2, 3, 4]));
    nv12.visible_rows_mut(1)
        .expect("uv rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[90, 91, 92, 93]));
    let (y_ptr, uv_ptr) = {
        let planes = nv12.planes();
        (planes[0].data().as_ptr(), planes[1].data().as_ptr())
    };

    let y_rows = plane_rows(&nv12, 0).expect("y rows");
    let uv_rows = plane_rows(&nv12, 1).expect("uv rows");
    assert_eq!(y_rows.plane_index(), 0);
    assert_eq!(uv_rows.plane_index(), 1);
    assert_eq!(y_rows.row(0).expect("y row").data().as_ptr(), y_ptr);
    assert_eq!(uv_rows.row(0).expect("uv row").data().as_ptr(), uv_ptr);

    {
        let mut uv_rows = plane_rows_mut(&mut nv12, 1).expect("uv rows mut");
        uv_rows.for_each_row_mut(|_, mut row| {
            assert_eq!(row.plane_index(), 1);
            assert_eq!(row.width_bytes(), 4);
            row.data_mut()[1] = 77;
        });
    }
    assert_eq!(
        nv12.visible_rows(1)
            .expect("uv rows")
            .row(0)
            .expect("uv row")
            .data()[1],
        77
    );
}

#[test]
fn luma_row_copy_uses_shared_layout_rules() {
    let mut native = frame(FourCc::R8, 3, 1, 5);
    native
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data().copy_from_slice(&[7, 11, 13]);
        });
    let row = luma_source(&native, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows")
        .row(0)
        .expect("row");
    let mut dst = [0u8; 5];
    assert_eq!(row.copy_luma_to(&mut dst).expect("copy"), 3);
    assert_eq!(&dst, &[7, 11, 13, 0, 0]);

    let mut yuyv = frame(FourCc::YUYV, 3, 1, 8);
    yuyv.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data().copy_from_slice(&[10, 90, 20, 91, 30, 92]);
        });
    let row = luma_source(&yuyv, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows")
        .row(0)
        .expect("row");
    let mut dst = [0u8; 4];
    assert_eq!(row.copy_luma_to(&mut dst).expect("copy"), 3);
    assert_eq!(&dst, &[10, 20, 30, 0]);

    let mut bgr = frame(FourCc::BGR3, 2, 1, 8);
    bgr.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data().copy_from_slice(&[3, 5, 7, 11, 13, 17]);
        });
    let row = luma_source(&bgr, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows")
        .row(0)
        .expect("row");
    let expected = [
        rgb8_luma(Rgb8 { r: 7, g: 5, b: 3 }),
        rgb8_luma(Rgb8 {
            r: 17,
            g: 13,
            b: 11,
        }),
        0,
    ];
    let mut dst = [0u8; 3];
    assert_eq!(row.copy_luma_to(&mut dst).expect("copy"), 2);
    assert_eq!(dst, expected);
}

#[test]
fn luma_row_ring_fill_reuses_tagged_slots_across_formats() {
    let mut bgr = frame(FourCc::BGR3, 2, 3, 8);
    bgr.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let base = y as u8 * 20;
            row.data().copy_from_slice(&[
                3 + base,
                5 + base,
                7 + base,
                11 + base,
                13 + base,
                17 + base,
            ]);
        });
    let rows = luma_source(&bgr, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    let mut ring = vec![0u8; rows.width() * 2];
    let mut tags = vec![usize::MAX; 2];

    let expected_row_1 = [
        rgb8_luma(Rgb8 {
            r: 27,
            g: 25,
            b: 23,
        }),
        rgb8_luma(Rgb8 {
            r: 37,
            g: 33,
            b: 31,
        }),
    ];
    let row = ensure_luma_row_ring_row(rows, 1, &mut ring, &mut tags).expect("fill row 1");
    assert_eq!(row, expected_row_1);
    assert_eq!(tags, &[usize::MAX, 1]);

    let row = ensure_luma_row_ring_row(rows, 1, &mut ring, &mut tags).expect("reuse row 1");
    assert_eq!(row, expected_row_1);
    assert_eq!(tags, &[usize::MAX, 1]);

    let expected_row_2 = [
        rgb8_luma(Rgb8 {
            r: 47,
            g: 45,
            b: 43,
        }),
        rgb8_luma(Rgb8 {
            r: 57,
            g: 53,
            b: 51,
        }),
    ];
    let row = ensure_luma_row_ring_row(rows, 2, &mut ring, &mut tags).expect("fill row 2");
    assert_eq!(row, expected_row_2);
    assert_eq!(tags, &[2, 1]);

    assert!(ensure_luma_row_ring_row(rows, 0, &mut [], &mut []).is_err());
    assert!(ensure_luma_row_ring_row(rows, 0, &mut [0], &mut [usize::MAX; 2]).is_err());
}

#[test]
fn packed_luma_helpers_preserve_truncate_and_rounding_policies() {
    let r = 10;
    let g = 20;
    let b = 30;
    let sum = 77u16 * u16::from(r) + 150u16 * u16::from(g) + 29u16 * u16::from(b);
    assert_eq!(packed_luma_sum(r, g, b), sum);
    assert_eq!(packed_luma_rgb(r, g, b), (sum >> 8) as u8);
    assert_eq!(packed_luma_rgb_rounded(r, g, b), ((sum + 128) >> 8) as u8);
    assert_eq!(rgb8_luma(Rgb8 { r, g, b }), packed_luma_rgb(r, g, b));
}

#[test]
fn luma_row_pair_sum_abs_diff_uses_shared_layout_rules() {
    let mut prev = frame(FourCc::R8, 3, 1, 3);
    let mut current = frame(FourCc::R8, 3, 1, 3);
    prev.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[2, 20, 200]));
    current
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[5, 15, 10]));
    let prev_source = luma_source(&prev, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    let current_source = luma_source(&current, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    assert_eq!(
        sum_abs_diff_luma_rows(
            prev_source.row(0).expect("prev"),
            current_source.row(0).expect("current")
        )
        .expect("sum"),
        198
    );

    let mut prev = frame(FourCc::YUYV, 2, 1, 4);
    let mut current = frame(FourCc::YUYV, 2, 1, 4);
    prev.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[10, 80, 200, 90]));
    current
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[30, 81, 150, 91]));
    let prev_source = luma_source(&prev, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    let current_source = luma_source(&current, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    assert_eq!(
        sum_abs_diff_luma_rows(
            prev_source.row(0).expect("prev"),
            current_source.row(0).expect("current")
        )
        .expect("sum"),
        70
    );

    let mut prev = frame(FourCc::BGR3, 2, 1, 6);
    let mut current = frame(FourCc::RGBA, 2, 1, 8);
    prev.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[3, 5, 7, 11, 13, 17]));
    current
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data().copy_from_slice(&[7, 5, 3, 255, 17, 13, 11, 255]);
        });
    let prev_source = luma_source(&prev, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    let current_source = luma_source(&current, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    assert_eq!(
        sum_abs_diff_luma_rows(
            prev_source.row(0).expect("prev"),
            current_source.row(0).expect("current")
        )
        .expect("sum"),
        0
    );
}

#[test]
fn luma_row_pair_delta_stats_use_shared_layout_rules() {
    let mut prev = frame(FourCc::R8, 3, 1, 3);
    let mut current = frame(FourCc::R8, 3, 1, 3);
    prev.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[2, 20, 200]));
    current
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[5, 15, 10]));
    let prev_source = luma_source(&prev, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    let current_source = luma_source(&current, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    let stats = luma_row_pair_delta_histogram_stats(
        prev_source.row(0).expect("prev"),
        current_source.row(0).expect("current"),
        4,
    )
    .expect("stats");
    assert_eq!(
        stats.stats,
        LumaRowPairDeltaStats {
            changed_pixels: 2,
            high_delta_pixels: 1,
            delta_sum: 198,
            max_delta: 190,
        }
    );
    assert_eq!(stats.histogram[0], 2);
    assert_eq!(stats.histogram[11], 1);
    assert_eq!(stats.histogram.iter().sum::<usize>(), 3);
}

#[test]
fn luma_histogram_rows_use_shared_layout_rules() {
    let mut bgr = frame(FourCc::BGR3, 3, 1, 12);
    bgr.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data()
                .copy_from_slice(&[3, 5, 7, 11, 13, 17, 19, 23, 29]);
        });
    let rows = luma_source(&bgr, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    let mut histogram = [0u32; 256];
    build_luma_histogram_rows(rows, &mut histogram).expect("histogram");
    assert_eq!(histogram.iter().sum::<u32>(), 3);
    assert_eq!(histogram[rgb8_luma(Rgb8 { r: 7, g: 5, b: 3 }) as usize], 1);
    assert_eq!(
        histogram[rgb8_luma(Rgb8 {
            r: 17,
            g: 13,
            b: 11,
        }) as usize],
        1
    );
    assert_eq!(
        histogram[rgb8_luma(Rgb8 {
            r: 29,
            g: 23,
            b: 19,
        }) as usize],
        1
    );
}

#[test]
fn min_max_luma_rows_use_shared_layout_rules() {
    let mut bgr = frame(FourCc::BGR3, 3, 1, 12);
    bgr.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data()
                .copy_from_slice(&[3, 5, 7, 11, 13, 17, 19, 23, 29]);
        });
    let rows = luma_source(&bgr, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    let expected = [
        rgb8_luma(Rgb8 { r: 7, g: 5, b: 3 }),
        rgb8_luma(Rgb8 {
            r: 17,
            g: 13,
            b: 11,
        }),
        rgb8_luma(Rgb8 {
            r: 29,
            g: 23,
            b: 19,
        }),
    ];
    assert_eq!(
        min_max_luma_rows(rows).expect("min max"),
        (
            *expected.iter().min().expect("min"),
            *expected.iter().max().expect("max")
        )
    );
}

#[test]
fn packed_channel_histogram_rows_use_shared_layout_rules() {
    let mut bgra = frame(FourCc::BGRA, 2, 1, 12);
    bgra.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data().copy_from_slice(&[3, 5, 7, 11, 13, 17, 19, 23]);
        });
    let rows = bgra.visible_rows(0).expect("rows");
    let mut histogram = [[0u32; 256]; 4];
    let count = packed_channel_histogram_rows(PackedChannels::Bgra, 2, rows, &mut histogram)
        .expect("histogram");

    assert_eq!(count, 2);
    assert_eq!(histogram[0][7], 1);
    assert_eq!(histogram[1][5], 1);
    assert_eq!(histogram[2][3], 1);
    assert_eq!(histogram[3][11], 1);
    assert_eq!(histogram[0][19], 1);
    assert_eq!(histogram[1][17], 1);
    assert_eq!(histogram[2][13], 1);
    assert_eq!(histogram[3][23], 1);
    assert_eq!(histogram[0].iter().sum::<u32>(), 2);
    assert_eq!(histogram[3].iter().sum::<u32>(), 2);
}

#[test]
fn packed_channel_row_helpers_use_shared_layout_rules() {
    let bgra = [3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41];
    let mut red = [0u8; 3];
    let mut alpha_mask = [0u8; 3];

    assert_eq!(
        packed_channel_row(
            PackedChannels::Bgra,
            PackedColorChannel::Red,
            3,
            &bgra,
            &mut red,
        )
        .expect("channel row"),
        3
    );
    assert_eq!(red, [7, 19, 37]);

    assert_eq!(
        packed_channel_range_mask_row(
            PackedChannels::Bgra,
            PackedColorChannel::Alpha,
            20,
            40,
            3,
            &bgra,
            &mut alpha_mask,
        )
        .expect("range mask"),
        3
    );
    assert_eq!(alpha_mask, [0, 255, 0]);
}

#[test]
fn packed_channel_alpha_helpers_treat_rgb_as_opaque() {
    let rgb = [3, 5, 7, 11, 13, 17];
    let mut alpha = [0u8; 2];
    let mut alpha_mask = [0u8; 2];

    packed_channel_row(
        PackedChannels::Rgb,
        PackedColorChannel::Alpha,
        2,
        &rgb,
        &mut alpha,
    )
    .expect("alpha row");
    assert_eq!(alpha, [255, 255]);

    packed_channel_range_mask_row(
        PackedChannels::Rgb,
        PackedColorChannel::Alpha,
        255,
        255,
        2,
        &rgb,
        &mut alpha_mask,
    )
    .expect("alpha mask");
    assert_eq!(alpha_mask, [255, 255]);
}

#[test]
fn packed_channel_stats_rows_use_shared_layout_rules() {
    let mut bgr = frame(FourCc::BGR3, 2, 1, 8);
    bgr.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data().copy_from_slice(&[3, 5, 7, 11, 13, 17]);
        });
    let rows = bgr.visible_rows(0).expect("rows");
    let stats = packed_channel_stats_rows(PackedChannels::Bgr, 2, rows).expect("stats");

    assert_eq!(stats.channel_count, 3);
    assert_eq!(stats.count, 2);
    assert_eq!(stats.sum[0], 24);
    assert_eq!(stats.sum[1], 18);
    assert_eq!(stats.sum[2], 14);
    assert_eq!(stats.sum_sq[0], 338);
    assert_eq!(stats.min[0], 7);
    assert_eq!(stats.max[2], 11);
}

#[test]
fn packed_channel_joint_histogram_rows_use_shared_layout_rules() {
    let mut rgba = frame(FourCc::RGBA, 2, 1, 8);
    rgba.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data().copy_from_slice(&[3, 5, 7, 11, 13, 17, 19, 23]);
        });
    let rows = rgba.visible_rows(0).expect("rows");
    let mut bins = vec![0u32; 256 * 256];
    packed_channel_joint_histogram_rows(PackedChannels::Rgba, 2, rows, &mut bins)
        .expect("joint histogram");

    assert_eq!(bins[3 * 256 + 5], 1);
    assert_eq!(bins[13 * 256 + 17], 1);
    assert_eq!(bins.iter().sum::<u32>(), 2);
}

#[test]
fn exposes_format_policy_for_chroma_and_alpha() {
    let rgba = frame(FourCc::RGBA, 2, 1, 8);
    let policy = format_policy(&rgba);
    assert_eq!(
        policy.format_class,
        FrameFormatClass::PackedColor(PackedChannels::Rgba)
    );
    assert_eq!(policy.alpha.policy, AlphaPolicy::Straight);
    assert!(policy.alpha.has_alpha);
    assert_eq!(policy.chroma, ChromaPolicy::NONE);

    let nv12 = FrameLease::allocate_host_owned(
        MediaFormat::new(
            FourCc::NV12,
            Resolution::new(4, 4).expect("resolution"),
            ColorSpace::Unknown,
        ),
        0,
    )
    .expect("nv12");
    let policy = format_policy(&nv12);
    assert_eq!(policy.chroma, ChromaPolicy::NV12_420);
    assert_eq!(policy.alpha.policy, AlphaPolicy::None);
}
