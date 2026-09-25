use super::*;

#[test]
fn output_helper_tracks_borrowed_and_allocated_destinations() {
    let mut borrowed = 3u32;
    let mut borrowed_output = Output::Borrowed(&mut borrowed);
    *borrowed_output.as_mut() = 4;
    assert!(borrowed_output.into_allocated().is_none());
    assert_eq!(borrowed, 4);

    let mut allocated_output = Output::Allocated(7u32);
    *allocated_output.as_mut() = 8;
    assert_eq!(allocated_output.into_allocated(), Some(8));
}

#[test]
fn allocate_frame_like_reuses_resolution_and_allocation_policy() {
    let src = frame(FourCc::R8, 5, 3, 5);
    let dst = allocate_frame_like(AllocateFrameLike {
        src: &src,
        fourcc: FourCc::RGBA,
        color_space: Some(ColorSpace::Srgb),
        timestamp: 42,
        stride_alignment: Some(8),
        plane_alignment: None,
    })
    .expect("allocated frame");

    let descriptor = dst.descriptor();
    assert_eq!(descriptor.width, 5);
    assert_eq!(descriptor.height, 3);
    assert_eq!(descriptor.fourcc, FourCc::RGBA);
    assert!(descriptor.planes[0].stride.is_multiple_of(8));
}

#[test]
fn rejects_read_only_frame_as_writable_destination() {
    let mut frame = frame_with_mutability(FourCc::R8, 2, 1, 2, FrameMutability::ReadOnly);

    let err = match validate_writable(&mut frame) {
        Ok(_) => panic!("read-only frame should fail"),
        Err(err) => err,
    };

    assert!(matches!(err, EidosError::FrameNotWritable { .. }));
}

#[test]
fn rejects_zero_dimensions_before_descriptor_creation() {
    let err = validate_nonzero_dimensions(0, 2).expect_err("zero width should fail");
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));

    let err = validate_nonzero_dimensions(2, 0).expect_err("zero height should fail");
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
}

#[test]
fn rejects_plane_count_mismatch_for_claimed_nv12() {
    let resolution = Resolution::new(4, 4).expect("resolution");
    let format = MediaFormat::new(FourCc::NV12, resolution, ColorSpace::Unknown);
    let frame = FrameLease::from_external(
        FrameMeta::new(format, 0),
        smallvec![PlaneLayout {
            offset: 0,
            len: 16,
            stride: 4,
        }],
        Arc::new(GpuOnlyBacking),
    );

    let err = match validate_frame_layout(&frame) {
        Ok(_) => panic!("NV12 with one plane should fail"),
        Err(err) => err,
    };

    assert!(matches!(err, EidosError::InvalidFrameLayout { .. }));
}

#[test]
fn rejects_malformed_nv12_odd_dimensions_or_uv_stride() {
    let resolution = Resolution::new(3, 3).expect("resolution");
    let format = MediaFormat::new(FourCc::NV12, resolution, ColorSpace::Unknown);
    let odd = FrameLease::from_external(
        FrameMeta::new(format, 0),
        smallvec![
            PlaneLayout {
                offset: 0,
                len: 9,
                stride: 3,
            },
            PlaneLayout {
                offset: 9,
                len: 6,
                stride: 3,
            },
        ],
        Arc::new(GpuOnlyBacking),
    );

    let err = match validate_frame_layout(&odd) {
        Ok(_) => panic!("odd NV12 dimensions should fail"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::InvalidFrameLayout { .. }));

    let resolution = Resolution::new(4, 4).expect("resolution");
    let format = MediaFormat::new(FourCc::NV12, resolution, ColorSpace::Unknown);
    let bad_uv_stride = FrameLease::from_external(
        FrameMeta::new(format, 0),
        smallvec![
            PlaneLayout {
                offset: 0,
                len: 16,
                stride: 4,
            },
            PlaneLayout {
                offset: 16,
                len: 4,
                stride: 2,
            },
        ],
        Arc::new(GpuOnlyBacking),
    );

    let err = match validate_frame_layout(&bad_uv_stride) {
        Ok(_) => panic!("NV12 UV stride mismatch should fail"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::InvalidFrameLayout { .. }));
}

#[test]
fn rejects_gpu_only_frames_as_not_host_readable() {
    let resolution = Resolution::new(2, 2).expect("resolution");
    let format = MediaFormat::new(FourCc::BGR3, resolution, ColorSpace::Srgb);
    let frame = FrameLease::from_external(
        FrameMeta::new(format, 0),
        smallvec![PlaneLayout {
            offset: 0,
            len: 12,
            stride: 6,
        }],
        Arc::new(GpuOnlyBacking),
    );

    let err = match validate_readable(&frame) {
        Ok(_) => panic!("GPU-only frame should fail"),
        Err(err) => err,
    };

    assert!(matches!(
        err,
        EidosError::FrameNotReadable {
            residency: FrameResidency::GpuTexture
        }
    ));
}

#[test]
fn rejects_compressed_frames_as_not_host_readable() {
    let frame = frame(FourCc::MJPG, 2, 2, 0);

    let err = match validate_readable(&frame) {
        Ok(_) => panic!("compressed frame should fail"),
        Err(err) => err,
    };

    assert!(matches!(
        err,
        EidosError::FrameNotReadable {
            residency: FrameResidency::CompressedPacket
        }
    ));
}

#[test]
fn row_kernel_scalar_facade_matches_frame_owned_helpers() {
    let src = [1, 9, 17, 25, 33];
    let mut copied = [0; 7];
    let copied_len = crate::row_kernels::scalar::copy_u8(5, &src, &mut copied).expect("copy");
    assert_eq!(copied_len, 5);
    assert_eq!(&copied[..5], &src);
    assert_eq!(copied[5], 0);

    crate::row_kernels::scalar::fill_u8(4, &mut copied, 3);
    assert_eq!(&copied[..4], &[3, 3, 3, 3]);
    assert_eq!(copied[4], 33);

    crate::row_kernels::scalar::saturating_sub_constant_u8(5, &mut copied, 2);
    assert_eq!(&copied[..5], &[1, 1, 1, 1, 31]);

    let mask = [0, 255, 0, 255, 255];
    crate::row_kernels::scalar::masked_saturating_add_else_sub_u8(5, &mask, &mut copied, 4, 3);
    assert_eq!(&copied[..5], &[0, 5, 0, 5, 35]);

    let mut threshold = [0; 5];
    crate::row_kernels::scalar::threshold_luma(16, &src, &mut threshold);
    assert_eq!(threshold, [0, 0, 255, 255, 255]);

    let mut diff = [0; 5];
    crate::row_kernels::scalar::absdiff_u8(5, &src, &[5, 5, 20, 20, 40], &mut diff)
        .expect("absdiff");
    assert_eq!(diff, [4, 4, 3, 5, 7]);
}

#[test]
fn row_prefix_helpers_validate_visible_width_and_packed_bytes() {
    let row = [1, 2, 3, 4, 5, 6];
    assert_eq!(row_prefix(&row, 3, "short").expect("prefix"), &[1, 2, 3]);
    assert!(matches!(
        row_prefix(&row, 7, "short"),
        Err(EidosError::InvalidFrameDescriptor { reason: "short" })
    ));
    assert_eq!(
        packed_row_prefix(&row, 2, 3, "packed").expect("packed"),
        &[1, 2, 3, 4, 5, 6]
    );
    assert!(matches!(
        packed_row_prefix(&row, 3, 3, "packed"),
        Err(EidosError::InvalidFrameDescriptor { reason: "packed" })
    ));
}

#[test]
fn row_kernel_scalar_facade_exposes_blend_and_mask_writes() {
    let mask = [0, 255, 255];
    let mut row = [10, 20, 30, 40, 50, 60, 70, 80, 90];
    assert!(crate::row_kernels::scalar::mask_highlight_replace_packed(
        PackedChannels::Rgb,
        3,
        &mask,
        &mut row,
        1,
        2,
        3
    ));
    assert_eq!(row, [10, 20, 30, 1, 2, 3, 1, 2, 3]);

    assert!(crate::row_kernels::scalar::mask_highlight_average_packed(
        PackedChannels::Rgb,
        3,
        &mask,
        &mut row,
        9,
        8,
        7
    ));
    assert_eq!(row, [10, 20, 30, 5, 5, 5, 5, 5, 5]);

    assert!(crate::row_kernels::scalar::mask_highlight_additive_packed(
        PackedChannels::Rgb,
        3,
        &mask,
        &mut row,
        250,
        8,
        7
    ));
    assert_eq!(row, [10, 20, 30, 255, 13, 12, 255, 13, 12]);

    let src = [200, 0, 0, 128, 0, 200, 0, 255];
    let mut dst = [0, 100, 0, 255, 0, 0, 100, 255];
    assert!(crate::row_kernels::scalar::source_over_packed4(
        PackedChannels::Rgba,
        PackedChannels::Rgba,
        2,
        &src,
        &mut dst,
    ));
    assert_eq!(&dst[4..8], &[0, 200, 0, 255]);
}

#[test]
fn packed_overlay_row_matches_expected_layout_and_blend_semantics() {
    let src_rgb = [10, 20, 30, 40, 50, 60];
    let mut dst_bgra = [1, 2, 3, 4, 5, 6, 7, 8];
    overlay_packed_row(
        PackedChannels::Rgb,
        PackedChannels::Bgra,
        2,
        &src_rgb,
        &mut dst_bgra,
        PackedOverlayBlendMode::Replace,
    )
    .expect("replace");
    assert_eq!(dst_bgra, [30, 20, 10, 255, 60, 50, 40, 255]);

    let src_rgba = [100, 40, 20, 128, 5, 10, 15, 255];
    let mut dst_rgba = [10, 20, 30, 40, 10, 20, 30, 40];
    overlay_packed_row(
        PackedChannels::Rgba,
        PackedChannels::Rgba,
        2,
        &src_rgba,
        &mut dst_rgba,
        PackedOverlayBlendMode::SourceOver,
    )
    .expect("source-over");
    assert_eq!(dst_rgba, [55, 30, 25, 255, 5, 10, 15, 255]);

    let src_bgr = [30, 20, 10, 60, 50, 40];
    let mut dst_bgr = [1, 2, 3, 250, 250, 250];
    crate::row_kernels::scalar::overlay_packed(
        PackedChannels::Bgr,
        PackedChannels::Bgr,
        2,
        &src_bgr,
        &mut dst_bgr,
        PackedOverlayBlendMode::Additive,
    )
    .expect("additive");
    assert_eq!(dst_bgr, [31, 22, 13, 255, 255, 255]);
}

#[test]
fn temporal_byte_rows_match_scalar_oracles_for_tail_widths() {
    for width in [0usize, 1, 2, 3, 4, 5, 15, 16, 17, 31, 32, 33, 63, 64, 65] {
        let mut decay: Vec<u8> = (0..width).map(|x| ((x * 17 + 9) & 0xff) as u8).collect();
        let mut expected_decay = decay.clone();
        saturating_sub_constant_u8_row(width, &mut decay, 21);
        for value in &mut expected_decay {
            *value = value.saturating_sub(21);
        }
        assert_eq!(decay, expected_decay, "decay width {width}");

        let mask: Vec<u8> = (0..width)
            .map(|x| if x % 2 == 0 || x % 7 == 0 { 255 } else { 0 })
            .collect();
        let mut trail: Vec<u8> = (0..width).map(|x| ((x * 29 + 3) & 0xff) as u8).collect();
        let mut expected_trail = trail.clone();
        masked_saturating_add_else_sub_u8_row(width, &mask, &mut trail, 19, 11);
        for (value, &mask) in expected_trail.iter_mut().zip(mask.iter()) {
            if mask != 0 {
                *value = value.saturating_add(19);
            } else {
                *value = value.saturating_sub(11);
            }
        }
        assert_eq!(trail, expected_trail, "trail width {width}");
    }
}

#[test]
fn masked_trail_row_matches_nonbinary_mask_oracle_at_swar_and_tail_boundaries() {
    const WIDTHS: &[usize] = &[
        0, 1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65,
    ];
    const MASK_VALUES: &[u8] = &[0, 1, 2, 17, 127, 128, 254, 255];
    const PIXEL_VALUES: &[u8] = &[0, 1, 3, 4, 31, 32, 127, 223, 224, 251, 252, 254, 255];
    const DELTAS: &[u8] = &[0, 1, 4, 32, 127, 254, 255];

    for &width in WIDTHS {
        let mask: Vec<u8> = (0..width + 5)
            .map(|x| MASK_VALUES[(x * 5 + width) % MASK_VALUES.len()])
            .collect();
        for &add_value in DELTAS {
            for &sub_value in DELTAS {
                let mut row = vec![0xA5; width + 9];
                for (x, value) in row[..width].iter_mut().enumerate() {
                    *value =
                        PIXEL_VALUES[(x * 7 + usize::from(add_value) + usize::from(sub_value))
                            % PIXEL_VALUES.len()];
                }
                let mut expected = row.clone();
                for x in 0..width {
                    expected[x] = if mask[x] == 0 {
                        expected[x].saturating_sub(sub_value)
                    } else {
                        expected[x].saturating_add(add_value)
                    };
                }

                masked_saturating_add_else_sub_u8_row(width, &mask, &mut row, add_value, sub_value);

                assert_eq!(
                    row, expected,
                    "width={width}, add={add_value}, sub={sub_value}"
                );
            }
        }
    }
}

#[test]
fn masked_trail_row_uniform_and_mixed_words_match_exhaustive_byte_oracles() {
    let mask = [
        0, 0, 0, 0, 0, 0, 0, 0, // all inactive
        1, 2, 17, 127, 128, 254, 255, 1, // all active, including nonbinary values
        0, 255, 0, 1, 0, 128, 0, 2, // mixed
    ];

    for delta in u8::MIN..=u8::MAX {
        for input in u8::MIN..=u8::MAX {
            let mut row = [input; 24];
            let expected = core::array::from_fn(|x| {
                if mask[x] == 0 {
                    input.saturating_sub(delta)
                } else {
                    input.saturating_add(delta)
                }
            });
            masked_saturating_add_else_sub_u8_row(24, &mask, &mut row, delta, delta);
            assert_eq!(row, expected, "input={input}, delta={delta}");
        }
    }

    for width in [7usize, 8, 9, 15, 16, 17, 23, 24] {
        let mut row: Vec<u8> = (0..29).map(|x| ((x * 37 + 11) & 0xff) as u8).collect();
        let mut expected = row.clone();
        for x in 0..width {
            expected[x] = if mask[x] == 0 {
                expected[x].saturating_sub(251)
            } else {
                expected[x].saturating_add(254)
            };
        }
        masked_saturating_add_else_sub_u8_row(width, &mask, &mut row, 254, 251);
        assert_eq!(row, expected, "width={width}");
    }
}

#[test]
fn mask_highlight_blend_packed_rows_match_scalar_oracles_for_tail_widths() {
    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        for width in [0usize, 1, 2, 3, 4, 5, 15, 16, 17, 31, 32, 33] {
            let bpp = channels.bytes_per_pixel();
            let mut average: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 23 + 5) & 0xff) as u8)
                .collect();
            let mut additive = average.clone();
            let mut expected_average = average.clone();
            let mut expected_additive = additive.clone();
            let mask: Vec<u8> = (0..width)
                .map(|x| if x % 3 == 1 || x % 5 == 0 { 255 } else { 0 })
                .collect();
            let color = Rgba8 {
                r: 29,
                g: 71,
                b: 193,
                a: 255,
            };

            mask_highlight_average_packed_row(
                channels,
                width,
                &mask,
                &mut average,
                color.r,
                color.g,
                color.b,
            );
            mask_highlight_additive_packed_row(
                channels,
                width,
                &mask,
                &mut additive,
                color.r,
                color.g,
                color.b,
            );

            for (x, &mask) in mask.iter().enumerate() {
                if mask == 0 {
                    continue;
                }
                let offset = x * bpp;
                let current = read_rgba8(&expected_average[offset..offset + bpp], channels);
                write_rgba8(
                    &mut expected_average[offset..offset + bpp],
                    channels,
                    Rgba8 {
                        r: ((u16::from(current.r) + u16::from(color.r)) / 2) as u8,
                        g: ((u16::from(current.g) + u16::from(color.g)) / 2) as u8,
                        b: ((u16::from(current.b) + u16::from(color.b)) / 2) as u8,
                        a: current.a,
                    },
                );
                let current = read_rgba8(&expected_additive[offset..offset + bpp], channels);
                write_rgba8(
                    &mut expected_additive[offset..offset + bpp],
                    channels,
                    Rgba8 {
                        r: current.r.saturating_add(color.r),
                        g: current.g.saturating_add(color.g),
                        b: current.b.saturating_add(color.b),
                        a: current.a,
                    },
                );
            }

            assert_eq!(
                average, expected_average,
                "{channels:?} average width {width}"
            );
            assert_eq!(
                additive, expected_additive,
                "{channels:?} additive width {width}"
            );
        }
    }
}

#[test]
fn row_kernel_scalar_facade_exposes_packed_pair_motion_rows() {
    let prev = [10, 20, 30, 100, 110, 120];
    let current = [30, 20, 10, 120, 110, 100, 255, 30];
    let expected = [
        packed_luma_rgb(current[2], current[1], current[0])
            .abs_diff(packed_luma_rgb(prev[0], prev[1], prev[2])),
        packed_luma_rgb(current[6], current[5], current[4])
            .abs_diff(packed_luma_rgb(prev[3], prev[4], prev[5])),
    ];
    let mut diff = [0; 2];
    crate::row_kernels::scalar::absdiff_packed_luma_pair(
        PackedChannels::Rgb,
        PackedChannels::Bgra,
        2,
        &prev,
        &current,
        &mut diff,
    );
    assert_eq!(diff, expected);
    assert_eq!(
        crate::row_kernels::scalar::sum_absdiff_packed_luma_pair(
            PackedChannels::Rgb,
            PackedChannels::Bgra,
            2,
            &prev,
            &current,
        ),
        u64::from(expected[0]) + u64::from(expected[1])
    );
    let mut state = [0; 2];
    crate::row_kernels::scalar::threshold_state_packed_luma_pair(
        3,
        4,
        PackedChannels::Rgb,
        PackedChannels::Bgra,
        2,
        &prev,
        &current,
        &mut state,
    );
    assert_eq!(
        state,
        expected.map(|delta| {
            if delta >= 4 {
                2
            } else if delta >= 3 {
                1
            } else {
                0
            }
        })
    );
}
