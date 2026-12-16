use super::*;

#[test]
fn remap_grid_supports_roi_origin_and_camera_model_generation() {
    let grid = RemapGrid::from_affine_with_origin(
        1,
        1,
        CoordinateOrigin {
            src: PointF { x: 10.0, y: 20.0 },
            dst: PointF { x: 2.0, y: 3.0 },
        },
        AffineTransform::translation(10.0, 20.0),
    )
    .expect("origin grid");
    assert_eq!(grid.point(0, 0).unwrap(), PointF { x: 2.0, y: 3.0 });

    struct IdentityCamera;
    impl CameraMapModel for IdentityCamera {
        fn map_pixel(&self, dst: PointF) -> Option<PointF> {
            Some(PointF {
                x: dst.x + 1.0,
                y: dst.y + 2.0,
            })
        }
    }

    let camera = RemapGrid::from_camera_model(1, 1, &IdentityCamera).expect("camera map");
    assert_eq!(camera.point(0, 0).unwrap(), PointF { x: 1.0, y: 2.0 });
}

#[test]
fn remapper_uses_coordinate_map_with_linear_interpolation() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let values = if y == 0 { [0, 100] } else { [150, 250] };
            row.data()[0..2].copy_from_slice(&values);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .build()
    .expect("dst");
    let map = [PointF { x: 0.5, y: 0.5 }];

    Remapper::new()
        .apply(RemapArgs {
            src: (&src).into(),
            dst: &mut dst,
            map: &map,
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("remap");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(plane.data()[0], 125);
}

#[test]
fn remapper_window_updates_only_requested_destination_region() {
    let source = [1, 2, 3, 4, 11, 12, 13, 14, 21, 22, 23, 24];
    let src = luma_frame(4, 3, 1, &source);
    let mut dst = luma_frame(4, 3, 1, &[77; 12]);
    let map = [PointF { x: 2.0, y: 1.0 }, PointF { x: 3.0, y: 1.0 }];

    Remapper::new()
        .apply_window(RemapWindowArgs {
            src: (&src).into(),
            dst: &mut dst,
            dst_window: RectI {
                x: 1,
                y: 1,
                width: 2,
                height: 1,
            },
            map: &map,
            interpolation: Interpolation::Nearest,
            border: BorderMode::Clamp,
        })
        .expect("windowed remap");

    assert_eq!(
        visible_luma_bytes(&dst, 4, 3),
        vec![77, 77, 77, 77, 77, 13, 14, 77, 77, 77, 77, 77]
    );
}

#[test]
fn remap_linear_matches_coordinate_oracle_with_constant_border() {
    crate::accel::conform_scalar(&["eidos.geometry.remap"], || {
        let source = [5, 20, 35, 50, 65, 80, 95, 110, 125, 140, 155, 170];
        let src = luma_frame(4, 3, 2, &source);
        let mut dst = luma_frame(3, 3, 4, &[0; 9]);
        let map = [
            PointF { x: -0.25, y: 0.0 },
            PointF { x: 0.5, y: 0.5 },
            PointF { x: 3.2, y: 1.0 },
            PointF { x: 1.25, y: 1.75 },
            PointF { x: 2.0, y: 2.0 },
            PointF { x: 1.5, y: -0.5 },
            PointF { x: 0.0, y: 2.25 },
            PointF { x: 2.7, y: 1.4 },
            PointF { x: 4.0, y: 3.0 },
        ];

        Remapper::new()
            .apply(RemapArgs {
                src: (&src).into(),
                dst: &mut dst,
                map: &map,
                interpolation: Interpolation::Linear,
                border: BorderMode::Constant(9),
            })
            .expect("remap");

        assert_eq!(
            visible_luma_bytes(&dst, 3, 3),
            remap_linear_constant_oracle(&source, 4, 3, &map, 9)
        );
    });
}

#[test]
fn remap_nearest_luma_matches_border_mode_matrix() {
    let source = [10, 20, 30, 40, 50, 60];
    let src = luma_frame(3, 2, 1, &source);
    let map = [
        PointF { x: -1.0, y: 0.0 },
        PointF { x: 3.0, y: 1.0 },
        PointF { x: 1.0, y: -1.0 },
        PointF { x: 1.0, y: 2.0 },
        PointF { x: 2.4, y: 0.49 },
        PointF { x: -2.0, y: -1.0 },
    ];
    let modes = [
        BorderMode::Clamp,
        BorderMode::Mirror,
        BorderMode::Repeat,
        BorderMode::Reflect101,
        BorderMode::Constant(7),
        BorderMode::Transparent,
    ];

    for border in modes {
        let mut dst = luma_frame(map.len() as u32, 1, 2, &vec![0; map.len()]);
        Remapper::new()
            .apply(RemapArgs {
                src: (&src).into(),
                dst: &mut dst,
                map: &map,
                interpolation: Interpolation::Nearest,
                border,
            })
            .expect("remap");

        assert_eq!(
            visible_luma_bytes(&dst, map.len(), 1),
            remap_nearest_luma_oracle(&source, 3, 2, &map, border),
            "border mode {border:?}"
        );
    }

    let mut dst = luma_frame(1, 1, 0, &[0]);
    let err = Remapper::new()
        .apply(RemapArgs {
            src: (&src).into(),
            dst: &mut dst,
            map: &[PointF { x: -1.0, y: 0.0 }],
            interpolation: Interpolation::Nearest,
            border: BorderMode::Skip,
        })
        .expect_err("skip border should reject skipped samples");
    assert!(err.to_string().contains("skipped by border policy"));
}

#[test]
fn remap_linear_fractional_offsets_match_reflect101_oracle() {
    let source = [5, 20, 35, 50, 65, 80, 95, 110, 125, 140, 155, 170];
    let src = luma_frame(4, 3, 2, &source);
    let map = [
        PointF { x: -0.25, y: 0.25 },
        PointF { x: 0.5, y: 0.5 },
        PointF { x: 3.2, y: 1.4 },
        PointF { x: 1.25, y: 2.25 },
        PointF { x: 2.7, y: -0.4 },
    ];
    let mut dst = luma_frame(map.len() as u32, 1, 3, &vec![0; map.len()]);

    Remapper::new()
        .apply(RemapArgs {
            src: (&src).into(),
            dst: &mut dst,
            map: &map,
            interpolation: Interpolation::Linear,
            border: BorderMode::Reflect101,
        })
        .expect("remap");

    assert_eq!(
        visible_luma_bytes(&dst, map.len(), 1),
        remap_linear_luma_oracle(&source, 4, 3, &map, BorderMode::Reflect101)
    );
}

#[test]
fn remap_nearest_preserves_packed_bgra_groups_and_constant_border() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Bgra)
    .stride_padding(2)
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let values = match y {
                0 => [30, 20, 10, 1, 60, 50, 40, 2],
                1 => [90, 80, 70, 3, 120, 110, 100, 4],
                _ => unreachable!(),
            };
            row.data()[0..8].copy_from_slice(&values);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Bgra)
    .stride_padding(1)
    .build()
    .expect("dst");
    let map = [
        PointF { x: 1.0, y: 0.0 },
        PointF { x: 0.0, y: 1.0 },
        PointF { x: -1.0, y: 0.0 },
        PointF { x: 0.49, y: 0.49 },
        PointF { x: 1.0, y: 1.0 },
        PointF { x: 2.0, y: 2.0 },
    ];

    Remapper::new()
        .apply(RemapArgs {
            src: (&src).into(),
            dst: &mut dst,
            map: &map,
            interpolation: Interpolation::Nearest,
            border: BorderMode::Constant(7),
        })
        .expect("remap");

    assert_eq!(
        visible_plane_bytes(&dst, 12, 2),
        vec![
            60, 50, 40, 2, 90, 80, 70, 3, 7, 7, 7, 7, 30, 20, 10, 1, 120, 110, 100, 4, 7, 7, 7, 7,
        ]
    );
    let plane = dst.planes().pop().expect("plane");
    assert_eq!(plane.data()[12], 0xA5);
    assert_eq!(plane.data()[25], 0xA5);
}

#[test]
fn remap_nearest_clamp_matches_oracle_for_every_direct_format() {
    let formats = direct_remap_formats();
    let src_width = 5usize;
    let src_height = 4usize;
    let dst_width = 6usize;
    let dst_height = 4usize;
    let map = nearest_clamp_edge_map(src_width, src_height);
    assert_eq!(map.len(), dst_width * dst_height);

    for (format, bpp) in formats {
        let src = patterned_direct_frame(src_width as u32, src_height as u32, format, bpp, 7, 11);
        let source = visible_plane_bytes(&src, src_width * bpp, src_height);
        let mut dst =
            patterned_direct_frame(dst_width as u32, dst_height as u32, format, bpp, 5, 197);

        Remapper::new()
            .apply(RemapArgs {
                src: (&src).into(),
                dst: &mut dst,
                map: &map,
                interpolation: Interpolation::Nearest,
                border: BorderMode::Clamp,
            })
            .expect("nearest Clamp direct remap");

        assert_eq!(
            visible_plane_bytes(&dst, dst_width * bpp, dst_height),
            nearest_clamp_packed_oracle(&source, src_width, src_height, bpp, &map),
            "format {format:?}"
        );
        assert_padding_bytes(&src, src_width * bpp, src_height, 7);
        assert_padding_bytes(&dst, dst_width * bpp, dst_height, 5);
    }
}

#[test]
fn remap_nearest_clamp_covers_tiny_axes_for_every_direct_format() {
    let sizes = [(1usize, 1usize), (1, 4), (4, 1), (2, 2)];
    for (format, bpp) in direct_remap_formats() {
        for (src_width, src_height) in sizes {
            let src =
                patterned_direct_frame(src_width as u32, src_height as u32, format, bpp, 3, 29);
            let source = visible_plane_bytes(&src, src_width * bpp, src_height);
            let map = [
                PointF {
                    x: -f32::MAX,
                    y: -f32::MAX,
                },
                PointF { x: -0.5, y: 0.5 },
                PointF { x: 0.49, y: 0.49 },
                PointF {
                    x: src_width as f32 - 0.5,
                    y: src_height as f32 - 0.5,
                },
                PointF {
                    x: f32::MAX,
                    y: f32::MAX,
                },
            ];
            let mut dst = patterned_direct_frame(5, 1, format, bpp, 4, 211);

            Remapper::new()
                .apply(RemapArgs {
                    src: (&src).into(),
                    dst: &mut dst,
                    map: &map,
                    interpolation: Interpolation::Nearest,
                    border: BorderMode::Clamp,
                })
                .expect("tiny nearest Clamp remap");

            assert_eq!(
                visible_plane_bytes(&dst, 5 * bpp, 1),
                nearest_clamp_packed_oracle(&source, src_width, src_height, bpp, &map,),
                "format {format:?}, source {src_width}x{src_height}"
            );
            assert_padding_bytes(&src, src_width * bpp, src_height, 3);
            assert_padding_bytes(&dst, 5 * bpp, 1, 4);
        }
    }
}

#[test]
fn remap_nearest_clamp_window_preserves_outside_and_padding_for_every_direct_format() {
    let src_width = 4usize;
    let src_height = 3usize;
    let dst_width = 6usize;
    let dst_height = 4usize;
    let window = RectI {
        x: 1,
        y: 1,
        width: 4,
        height: 2,
    };
    let map = [
        PointF { x: -3.0, y: -2.0 },
        PointF { x: -0.49, y: 0.49 },
        PointF { x: 0.5, y: 0.5 },
        PointF { x: 3.5, y: 2.5 },
        PointF { x: 1.49, y: 1.49 },
        PointF { x: 1.5, y: 1.5 },
        PointF { x: 99.0, y: 1.0 },
        PointF { x: 2.0, y: 99.0 },
    ];

    for (format, bpp) in direct_remap_formats() {
        let src = patterned_direct_frame(src_width as u32, src_height as u32, format, bpp, 6, 43);
        let source = visible_plane_bytes(&src, src_width * bpp, src_height);
        let mut dst =
            patterned_direct_frame(dst_width as u32, dst_height as u32, format, bpp, 9, 173);
        let mut expected = visible_plane_bytes(&dst, dst_width * bpp, dst_height);
        let window_pixels = nearest_clamp_packed_oracle(&source, src_width, src_height, bpp, &map);
        for wy in 0..window.height as usize {
            for wx in 0..window.width as usize {
                let src_start = (wy * window.width as usize + wx) * bpp;
                let dst_start =
                    ((window.y as usize + wy) * dst_width + window.x as usize + wx) * bpp;
                expected[dst_start..dst_start + bpp]
                    .copy_from_slice(&window_pixels[src_start..src_start + bpp]);
            }
        }

        Remapper::new()
            .apply_window(RemapWindowArgs {
                src: (&src).into(),
                dst: &mut dst,
                dst_window: window,
                map: &map,
                interpolation: Interpolation::Nearest,
                border: BorderMode::Clamp,
            })
            .expect("windowed nearest Clamp direct remap");

        assert_eq!(
            visible_plane_bytes(&dst, dst_width * bpp, dst_height),
            expected,
            "format {format:?}"
        );
        assert_padding_bytes(&dst, dst_width * bpp, dst_height, 9);
    }
}

#[test]
fn remap_nearest_clamp_nonfinite_errors_preserve_serial_prefix() {
    let source = [11, 22];
    let src = luma_frame(2, 1, 3, &source);
    let invalid = [
        PointF {
            x: f32::NAN,
            y: 0.0,
        },
        PointF {
            x: 0.0,
            y: f32::NAN,
        },
        PointF {
            x: f32::INFINITY,
            y: 0.0,
        },
        PointF {
            x: 0.0,
            y: f32::NEG_INFINITY,
        },
    ];

    for point in invalid {
        let mut dst = luma_frame(4, 1, 5, &[77; 4]);
        let map = [
            PointF { x: 1.0, y: 0.0 },
            point,
            PointF::default(),
            PointF::default(),
        ];
        let err = Remapper::new()
            .apply(RemapArgs {
                src: (&src).into(),
                dst: &mut dst,
                map: &map,
                interpolation: Interpolation::Nearest,
                border: BorderMode::Clamp,
            })
            .expect_err("nonfinite nearest Clamp coordinate must fail");

        assert!(
            err.to_string()
                .contains("warp source coordinate is outside a sampleable frame")
        );
        assert_eq!(visible_luma_bytes(&dst, 4, 1), vec![22, 77, 77, 77]);
        assert_padding_bytes(&dst, 4, 1, 5);
    }
}

#[test]
fn remap_linear_clamp_covers_exhaustive_fraction_grid_tiny_axes_and_direct_formats() {
    for (src_width, src_height) in [(1usize, 1usize), (1, 5), (6, 1), (5, 4)] {
        let map = linear_clamp_fraction_grid(src_width, src_height);
        for (format, bpp) in direct_remap_formats() {
            let src =
                patterned_direct_frame(src_width as u32, src_height as u32, format, bpp, 13, 37);
            let source = visible_plane_bytes(&src, src_width * bpp, src_height);
            let mut dst = patterned_direct_frame(map.len() as u32, 1, format, bpp, 9, 211);

            Remapper::new()
                .apply(RemapArgs {
                    src: (&src).into(),
                    dst: &mut dst,
                    map: &map,
                    interpolation: Interpolation::Linear,
                    border: BorderMode::Clamp,
                })
                .expect("linear Clamp fraction-grid remap");

            assert_eq!(
                visible_plane_bytes(&dst, map.len() * bpp, 1),
                linear_clamp_packed_oracle(&source, src_width, src_height, bpp, &map),
                "format {format:?}, source {src_width}x{src_height}"
            );
            assert_padding_bytes(&src, src_width * bpp, src_height, 13);
            assert_padding_bytes(&dst, map.len() * bpp, 1, 9);
        }
    }
}

#[test]
fn remap_linear_clamp_window_preserves_outside_and_padding_for_every_direct_format() {
    let src_width = 5usize;
    let src_height = 4usize;
    let dst_width = 8usize;
    let dst_height = 6usize;
    let window = RectI {
        x: 2,
        y: 1,
        width: 5,
        height: 3,
    };
    let map = (0..window.height as usize)
        .flat_map(|y| {
            (0..window.width as usize).map(move |x| PointF {
                x: ((x * 3 + y * 5) % 9) as f32 * 0.5 - 1.25,
                y: ((x * 7 + y * 2) % 8) as f32 * 0.5 - 1.75,
            })
        })
        .collect::<Vec<_>>();

    for (format, bpp) in direct_remap_formats() {
        let src = patterned_direct_frame(src_width as u32, src_height as u32, format, bpp, 7, 19);
        let source = visible_plane_bytes(&src, src_width * bpp, src_height);
        let mut dst =
            patterned_direct_frame(dst_width as u32, dst_height as u32, format, bpp, 11, 173);
        let mut expected = visible_plane_bytes(&dst, dst_width * bpp, dst_height);
        let window_pixels = linear_clamp_packed_oracle(&source, src_width, src_height, bpp, &map);
        for wy in 0..window.height as usize {
            for wx in 0..window.width as usize {
                let source_start = (wy * window.width as usize + wx) * bpp;
                let destination_start =
                    ((window.y as usize + wy) * dst_width + window.x as usize + wx) * bpp;
                expected[destination_start..destination_start + bpp]
                    .copy_from_slice(&window_pixels[source_start..source_start + bpp]);
            }
        }

        Remapper::new()
            .apply_window(RemapWindowArgs {
                src: (&src).into(),
                dst: &mut dst,
                dst_window: window,
                map: &map,
                interpolation: Interpolation::Linear,
                border: BorderMode::Clamp,
            })
            .expect("windowed linear Clamp remap");

        assert_eq!(
            visible_plane_bytes(&dst, dst_width * bpp, dst_height),
            expected,
            "format {format:?}"
        );
        assert_padding_bytes(&src, src_width * bpp, src_height, 7);
        assert_padding_bytes(&dst, dst_width * bpp, dst_height, 11);
    }
}

#[test]
fn remap_linear_clamp_rejects_aliasing_before_sampling() {
    let resolution = eidos_core::Resolution::new(2, 2).expect("resolution");
    let format = eidos_core::MediaFormat::new(
        eidos_core::FourCc::R8,
        resolution,
        eidos_core::ColorSpace::Unknown,
        eidos_core::ColorRange::Unknown,
    );
    let layout = eidos_core::PlaneLayout::new(0, 2, 4);
    let layouts = eidos_core::Layouts::new(&[layout]).expect("layouts");
    let shared = std::sync::Arc::new(eidos_core::HostMemory::new(4));
    let src_pool: eidos_core::FramePool<()> = eidos_core::FramePool::new(
        eidos_core::BufferSize::new(4, 0),
        [Box::new(LinearClampAliasBacking(shared.clone())) as Box<dyn eidos_core::BufferMemory>],
    )
    .expect("src pool");
    let dst_pool: eidos_core::FramePool<()> = eidos_core::FramePool::new(
        eidos_core::BufferSize::new(4, 0),
        [Box::new(LinearClampAliasBacking(shared)) as Box<dyn eidos_core::BufferMemory>],
    )
    .expect("dst pool");
    let mut src = src_pool
        .acquire(eidos_core::FrameEntry::new(0, 0, format, layouts))
        .expect("src");
    src.write()
        .expect("write")
        .plane(0)
        .expect("plane")
        .data
        .copy_from_slice(&[11, 22, 33, 44]);
    let mut dst = dst_pool
        .acquire(eidos_core::FrameEntry::new(0, 0, format, layouts))
        .expect("dst");
    let map = [PointF { x: 0.25, y: 0.5 }; 4];

    assert!(matches!(
        Remapper::new().apply(RemapArgs {
            src: (&src).into(),
            dst: &mut dst,
            map: &map,
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        }),
        Err(eidos_core::EidosError::IncompatibleFrames { .. })
    ));
}

struct LinearClampAliasBacking(std::sync::Arc<eidos_core::HostMemory>);

// SAFETY: `self.0` is an `Arc<HostMemory>` whose pointer stays valid for the lifetime of the
// backing; used strictly in aliasing-rejection tests where no concurrent write occurs.
#[allow(unsafe_code)]
unsafe impl eidos_core::BufferMemory for LinearClampAliasBacking {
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

fn direct_remap_formats() -> [(FixtureFormat, usize); 8] {
    [
        (FixtureFormat::R8, 1),
        (FixtureFormat::Grey, 1),
        (FixtureFormat::Rgb3, 3),
        (FixtureFormat::Rgb3FourCc, 3),
        (FixtureFormat::Bgr3, 3),
        (FixtureFormat::Bg24, 3),
        (FixtureFormat::Rgba, 4),
        (FixtureFormat::Bgra, 4),
    ]
}

fn patterned_direct_frame(
    width: u32,
    height: u32,
    format: FixtureFormat,
    bpp: usize,
    stride_padding: usize,
    seed: u8,
) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize { width, height })
        .format(format)
        .stride_padding(stride_padding)
        .build()
        .expect("direct-format frame");
    frame
        .visible_rows_mut(0)
        .expect("direct-format rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..width as usize {
                for channel in 0..bpp {
                    row.data()[x * bpp + channel] = seed
                        .wrapping_add((y * 67) as u8)
                        .wrapping_add((x * 29) as u8)
                        .wrapping_add((channel * 83) as u8);
                }
            }
        });
    frame
}

fn nearest_clamp_edge_map(width: usize, height: usize) -> Vec<PointF> {
    let width = width as f32;
    let height = height as f32;
    vec![
        PointF {
            x: -f32::MAX,
            y: -f32::MAX,
        },
        PointF {
            x: f32::MAX,
            y: f32::MAX,
        },
        PointF { x: -9.0, y: 1.0 },
        PointF { x: 9.0, y: -9.0 },
        PointF { x: -0.49, y: -0.49 },
        PointF { x: -0.5, y: -0.5 },
        PointF { x: 0.49, y: 0.49 },
        PointF { x: 0.5, y: 0.5 },
        PointF { x: 1.49, y: 1.49 },
        PointF { x: 1.5, y: 1.5 },
        PointF { x: -1.49, y: 2.49 },
        PointF { x: -1.5, y: 2.5 },
        PointF {
            x: width - 1.51,
            y: height - 1.51,
        },
        PointF {
            x: width - 1.5,
            y: height - 1.5,
        },
        PointF {
            x: width - 0.51,
            y: height - 0.51,
        },
        PointF {
            x: width - 0.5,
            y: height - 0.5,
        },
        PointF {
            x: width + 0.49,
            y: height + 0.49,
        },
        PointF {
            x: width + 19.0,
            y: height + 23.0,
        },
        PointF { x: -0.0, y: 2.0 },
        PointF { x: 2.0, y: -0.0 },
        PointF { x: 2.4, y: 1.4 },
        PointF { x: 2.6, y: 1.6 },
        PointF { x: 3.25, y: 0.75 },
        PointF { x: 0.75, y: 2.25 },
    ]
}

fn linear_clamp_fraction_grid(width: usize, height: usize) -> Vec<PointF> {
    let fractions = [0.0f32, 0.25, 0.5, 0.75];
    let mut map = Vec::new();
    for y in -2..=height as i32 + 1 {
        for fy in fractions {
            for x in -2..=width as i32 + 1 {
                for fx in fractions {
                    map.push(PointF {
                        x: x as f32 + fx,
                        y: y as f32 + fy,
                    });
                }
            }
        }
    }
    map.extend([
        PointF {
            x: -f32::MAX,
            y: -f32::MAX,
        },
        PointF {
            x: f32::MAX,
            y: f32::MAX,
        },
        PointF {
            x: -f32::MAX,
            y: f32::MAX,
        },
        PointF {
            x: f32::MAX,
            y: -f32::MAX,
        },
    ]);
    map
}

fn linear_clamp_packed_oracle(
    source: &[u8],
    width: usize,
    height: usize,
    bpp: usize,
    map: &[PointF],
) -> Vec<u8> {
    let mut output = Vec::with_capacity(map.len() * bpp);
    for point in map {
        assert!(point.x.is_finite() && point.y.is_finite());
        let x0f = point.x.floor();
        let y0f = point.y.floor();
        let wx = point.x - x0f;
        let wy = point.y - y0f;
        let x0i = x0f as i32;
        let y0i = y0f as i32;
        let clamp = |value: i32, len: usize| {
            if value <= 0 {
                0
            } else {
                (value as usize).min(len - 1)
            }
        };
        let x0 = clamp(x0i, width);
        let x1 = clamp(x0i.saturating_add(1), width);
        let y0 = clamp(y0i, height);
        let y1 = clamp(y0i.saturating_add(1), height);
        for channel in 0..bpp {
            let p00 = source[(y0 * width + x0) * bpp + channel] as f32;
            let p10 = source[(y0 * width + x1) * bpp + channel] as f32;
            let p01 = source[(y1 * width + x0) * bpp + channel] as f32;
            let p11 = source[(y1 * width + x1) * bpp + channel] as f32;
            let top = p00.mul_add(1.0 - wx, p10 * wx);
            let bottom = p01.mul_add(1.0 - wx, p11 * wx);
            output.push(top.mul_add(1.0 - wy, bottom * wy).round().clamp(0.0, 255.0) as u8);
        }
    }
    output
}

fn nearest_clamp_packed_oracle(
    source: &[u8],
    width: usize,
    height: usize,
    bpp: usize,
    map: &[PointF],
) -> Vec<u8> {
    let mut output = Vec::with_capacity(map.len() * bpp);
    for point in map {
        assert!(point.x.is_finite() && point.y.is_finite());
        let x = point.x.round() as i32;
        let y = point.y.round() as i32;
        let x = if x <= 0 {
            0
        } else {
            (x as usize).min(width - 1)
        };
        let y = if y <= 0 {
            0
        } else {
            (y as usize).min(height - 1)
        };
        let start = (y * width + x) * bpp;
        output.extend_from_slice(&source[start..start + bpp]);
    }
    output
}

/// Warps packed frames by transforms whose every output row is a horizontal
/// translation of the source row (the integer-translation row route), at
/// widths below and above a vector, and with source points outside the frame
/// on both sides. Each output must equal the Clamp bilinear oracle.
#[test]
fn warp_perspective_packed_translation_rows_match_clamp_oracle() {
    let transforms = [
        [[1.0, 0.25, -3.25], [0.0, 1.0, 4.5], [0.0, 0.0, 1.0]],
        [[1.0, 0.0, 1.0], [0.0, 1.0, 0.5], [0.0, 0.0, 1.0]],
        [[1.0, 0.0, 0.75], [0.0, 1.0, -2.25], [0.0, 0.0, 1.0]],
        [[1.0, 0.0, 0.3], [0.0, 1.0, 0.7], [0.0, 0.0, 1.0]],
    ];
    for (format, bpp) in [
        (FixtureFormat::R8, 1),
        (FixtureFormat::Rgb3, 3),
        (FixtureFormat::Rgba, 4),
    ] {
        for (src_width, src_height) in [(1, 1), (2, 3), (6, 5)] {
            let mut src = FrameFixture::new(FixtureSize {
                width: src_width,
                height: src_height,
            })
            .format(format)
            .build()
            .expect("src");
            let row_bytes = src_width as usize * bpp;
            let source = (0..src_height as usize * row_bytes)
                .map(|i| ((i * 37 + 11) % 251) as u8)
                .collect::<Vec<_>>();
            src.visible_rows_mut(0)
                .expect("rows")
                .for_each_row_mut(|y, mut row| {
                    row.data()[..row_bytes]
                        .copy_from_slice(&source[y * row_bytes..(y + 1) * row_bytes]);
                });
            for matrix in transforms {
                for (dst_width, dst_height) in [(1, 1), (2, 2), (3, 1), (5, 4), (9, 3), (33, 2)] {
                    let mut dst = FrameFixture::new(FixtureSize {
                        width: dst_width,
                        height: dst_height,
                    })
                    .format(format)
                    .build()
                    .expect("dst");
                    let transform = PerspectiveTransform::new(matrix);
                    FrameWarper::new()
                        .warp_perspective(WarpPerspectiveArgs {
                            src: (&src).into(),
                            dst: &mut dst,
                            dst_to_src: transform,
                            interpolation: Interpolation::Linear,
                            border: BorderMode::Clamp,
                        })
                        .expect("warp");
                    let map = (0..dst_height)
                        .flat_map(|dy| {
                            (0..dst_width).map(move |dx| {
                                transform
                                    .apply(PointF {
                                        x: dx as f32,
                                        y: dy as f32,
                                    })
                                    .expect("finite transform")
                            })
                        })
                        .collect::<Vec<_>>();
                    assert_eq!(
                        visible_plane_bytes(&dst, dst_width as usize * bpp, dst_height as usize),
                        linear_clamp_packed_oracle(
                            &source,
                            src_width as usize,
                            src_height as usize,
                            bpp,
                            &map
                        ),
                        "{format:?} src {src_width}x{src_height} dst {dst_width}x{dst_height} {matrix:?}"
                    );
                }
            }
        }
    }
}
