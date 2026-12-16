use super::*;
use eidos_core::{
    CvBackendKind, CvInstrumentedOp, CvMetricsLevel, CvOperationCounters, CvParallelismKind,
    CvPathKind, EidosError, FrameLease, FrameLeaseCompat as _, Rgba8,
};
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

#[test]
fn motion_highlighter_applies_mask_to_packed_frame_without_touching_padding() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Bgr3)
    .stride_padding(2)
    .build()
    .expect("frame");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("mask rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1] = 255;
            }
        });

    MotionHighlighter::new(HighlightMotionConfig {
        color: HighlightColor { r: 9, g: 8, b: 7 },
    })
    .apply(HighlightMotionArgs {
        frame: &mut frame,
        mask: &mask,
    })
    .expect("highlight");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..9], &[0; 9]);
    assert_eq!(&plane.data()[9..11], &[0xA5, 0xA5]);
    assert_eq!(&plane.data()[11..14], &[0, 0, 0]);
    assert_eq!(&plane.data()[14..17], &[7, 8, 9]);
    assert_eq!(&plane.data()[17..20], &[0, 0, 0]);
    assert_eq!(&plane.data()[20..22], &[0xA5, 0xA5]);
}

#[test]
fn motion_highlighter_rejects_read_only_overlay_destination() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .read_only()
    .build()
    .expect("frame");
    let mask = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .build_mask()
    .expect("mask");

    let err = MotionHighlighter::new(HighlightMotionConfig::default())
        .apply(HighlightMotionArgs {
            frame: &mut frame,
            mask: &mask,
        })
        .expect_err("read-only frame should fail");

    assert!(matches!(err, EidosError::FrameNotWritable { .. }));
}

#[test]
fn motion_highlighter_rejects_overlapping_shared_external_backing() {
    use eidos_core::{
        BufferMemory, BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FramePool,
        HostMemory, Layouts, MaskFrame, MediaFormat, MemoryKind, PlaneLayout, Resolution,
    };
    use std::sync::Arc;

    struct HostBacking(Arc<HostMemory>);

    // SAFETY: `HostBacking` forwards directly to `Arc<HostMemory>`, keeping the
    // underlying host allocation live at a stable address for as long as the
    // backing object lives.
    #[allow(unsafe_code)]
    unsafe impl BufferMemory for HostBacking {
        fn kind(&self) -> MemoryKind {
            MemoryKind::Host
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

    const WIDTH: usize = 3;
    const HEIGHT: usize = 2;
    let resolution =
        Resolution::new(WIDTH as u32, HEIGHT as u32).expect("highlight alias resolution");
    let shared = Arc::new(HostMemory::new(WIDTH * HEIGHT * 3));
    let frame_pool: FramePool<()> = FramePool::new(
        BufferSize::new(WIDTH * HEIGHT * 3, 0),
        [Box::new(HostBacking(shared.clone())) as Box<dyn BufferMemory>],
    )
    .expect("frame pool");
    let mask_pool: FramePool<()> = FramePool::new(
        BufferSize::new(WIDTH * HEIGHT * 3, 0),
        [Box::new(HostBacking(shared)) as Box<dyn BufferMemory>],
    )
    .expect("mask pool");
    let frame_layouts =
        Layouts::new(&[PlaneLayout::new(0, WIDTH * 3, WIDTH * HEIGHT * 3)]).expect("layouts");
    let mask_layouts =
        Layouts::new(&[PlaneLayout::new(0, WIDTH, WIDTH * HEIGHT)]).expect("layouts");
    let mut frame = frame_pool
        .acquire(FrameEntry::new(
            0,
            0,
            MediaFormat::new(
                FourCc::RGB3,
                resolution,
                ColorSpace::Srgb,
                ColorRange::Unknown,
            ),
            frame_layouts,
        ))
        .expect("frame");
    let mask = MaskFrame::try_from_frame(
        mask_pool
            .acquire(FrameEntry::new(
                0,
                0,
                MediaFormat::new(
                    FourCc::R8,
                    resolution,
                    ColorSpace::Unknown,
                    ColorRange::Unknown,
                ),
                mask_layouts,
            ))
            .expect("mask"),
    )
    .expect("shared-backing mask");

    let err = MotionHighlighter::new(HighlightMotionConfig::default())
        .apply(HighlightMotionArgs {
            frame: &mut frame,
            mask: &mask,
        })
        .expect_err("shared highlight backing must be rejected");

    assert!(matches!(
        err,
        EidosError::IncompatibleFrames {
            reason: "source and destination frames alias but this operation requires separate storage"
        }
    ));
}

#[test]
fn motion_highlighter_supports_draw_aligned_additive_blend() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[10, 20, 30]));

    let mut mask = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("mask rows")
        .for_each_row_mut(|_, mut row| row.data()[0] = 255);

    let alignment = draw_blend_alignment();
    assert_eq!(alignment.additive, MotionHighlightBlendMode::Additive);

    MotionHighlighter::new(HighlightMotionConfig {
        color: HighlightColor { r: 9, g: 8, b: 7 },
    })
    .apply_with_blend(
        HighlightMotionArgs {
            frame: &mut frame,
            mask: &mask,
        },
        alignment.additive,
    )
    .expect("highlight");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[19, 28, 37]);
}

#[test]
fn motion_highlighter_blend_modes_match_packed_layout_oracles() {
    let pixels = [
        Rgba8 {
            r: 10,
            g: 20,
            b: 30,
            a: 40,
        },
        Rgba8 {
            r: 100,
            g: 110,
            b: 120,
            a: 130,
        },
        Rgba8 {
            r: 200,
            g: 210,
            b: 220,
            a: 230,
        },
        Rgba8 {
            r: 250,
            g: 245,
            b: 240,
            a: 235,
        },
    ];
    let color = HighlightColor {
        r: 20,
        g: 30,
        b: 40,
    };
    let mask = highlight_mask();

    for format in [
        FixtureFormat::Rgb3,
        FixtureFormat::Rgb3FourCc,
        FixtureFormat::Bgr3,
        FixtureFormat::Bg24,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
    ] {
        for blend in [
            MotionHighlightBlendMode::Replace,
            MotionHighlightBlendMode::SourceOver,
            MotionHighlightBlendMode::Additive,
        ] {
            let mut frame = packed_frame(format, &pixels);
            MotionHighlighter::new(HighlightMotionConfig { color })
                .apply_with_blend(
                    HighlightMotionArgs {
                        frame: &mut frame,
                        mask: &mask,
                    },
                    blend,
                )
                .expect("highlight");

            assert_eq!(
                visible_packed_bytes(&frame, format, 2, 2),
                highlight_oracle_bytes(format, &pixels, color, blend),
                "format {format:?} blend {blend:?}"
            );
            assert_packed_padding(&frame, format, 2, 2, 3);
        }
    }
}

#[test]
fn motion_highlighter_small_serial_routes_report_exact_metrics() {
    const WIDTH: usize = 3;
    const HEIGHT: usize = 2;
    const PIXELS: u64 = (WIDTH * HEIGHT) as u64;

    for format in [FixtureFormat::Rgb3, FixtureFormat::Bgra] {
        let bpp = packed_bpp(format);
        for blend in [
            MotionHighlightBlendMode::Replace,
            MotionHighlightBlendMode::SourceOver,
            MotionHighlightBlendMode::Additive,
        ] {
            let mut frame = FrameFixture::new(FixtureSize {
                width: WIDTH as u32,
                height: HEIGHT as u32,
            })
            .format(format)
            .stride_padding(5)
            .build()
            .expect("metrics frame");
            let mut mask = FrameFixture::new(FixtureSize {
                width: WIDTH as u32,
                height: HEIGHT as u32,
            })
            .stride_padding(3)
            .build_mask()
            .expect("metrics mask");
            mask.as_frame_mut()
                .visible_rows_mut(0)
                .expect("metrics mask rows")
                .for_each_row_mut(|y, mut row| {
                    for (x, value) in row.data().iter_mut().enumerate() {
                        *value = if (x + y) % 2 == 0 { 17 } else { 0 };
                    }
                });
            let mask_before = mask
                .as_frame()
                .planes()
                .pop()
                .expect("metrics mask plane")
                .data()
                .to_vec();

            let mut op = MotionHighlighter::new(HighlightMotionConfig {
                color: HighlightColor { r: 9, g: 19, b: 29 },
            })
            .with_metrics_level(CvMetricsLevel::Summary);
            op.apply_with_blend(
                HighlightMotionArgs {
                    frame: &mut frame,
                    mask: &mask,
                },
                blend,
            )
            .expect("metrics highlight");

            assert_eq!(op.metrics().selected_path, CvPathKind::Native);
            assert_eq!(
                op.metrics().selected_backend,
                if bpp == 3 {
                    expected_packed3_highlight_backend(blend)
                } else {
                    expected_packed4_highlight_backend(WIDTH, blend)
                }
            );
            assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Serial);
            assert_eq!(op.metrics().worker_threads, 1);
            assert_eq!(
                op.metrics().counters,
                CvOperationCounters {
                    input_pixels_read: PIXELS * 2,
                    output_pixels_written: PIXELS,
                    input_bytes_read: PIXELS * (bpp as u64 + 1),
                    output_bytes_written: PIXELS * bpp as u64,
                    ..CvOperationCounters::default()
                }
            );
            assert_eq!(
                mask.as_frame()
                    .planes()
                    .pop()
                    .expect("metrics mask plane after")
                    .data(),
                mask_before
            );
        }
    }
}

#[test]
fn motion_highlighter_tight_plane_matches_strided_routes_and_exact_metrics() {
    const WIDTH: usize = 3;
    const HEIGHT: usize = 6;
    const PIXELS: usize = WIDTH * HEIGHT;
    const MASK_VALUES: [u8; PIXELS] = [
        0, 1, 2, 17, 127, 128, 254, 255, 0, 3, 64, 192, 0, 9, 99, 201, 253, 255,
    ];

    let source: Vec<Rgba8> = (0..PIXELS)
        .map(|index| Rgba8 {
            r: ((index * 31 + 7) & 0xff) as u8,
            g: ((index * 17 + 19) & 0xff) as u8,
            b: ((index * 47 + 29) & 0xff) as u8,
            a: ((index * 13 + 101) & 0xff) as u8,
        })
        .collect();
    let color = HighlightColor {
        r: 239,
        g: 71,
        b: 193,
    };

    for format in [
        FixtureFormat::Rgb3,
        FixtureFormat::Rgb3FourCc,
        FixtureFormat::Bgr3,
        FixtureFormat::Bg24,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
    ] {
        let bpp = packed_bpp(format);
        for blend in [
            MotionHighlightBlendMode::Replace,
            MotionHighlightBlendMode::SourceOver,
            MotionHighlightBlendMode::Additive,
        ] {
            let expected =
                masked_highlight_oracle_bytes(format, &source, &MASK_VALUES, color, blend);

            // Exercise the flattened route plus each one-sided strided fallback.
            for (frame_padding, mask_padding) in [(0usize, 0usize), (5, 0), (0, 3)] {
                let mut frame =
                    packed_frame_with_padding(format, WIDTH, HEIGHT, frame_padding, &source);
                let mask = highlight_mask_with_padding(WIDTH, HEIGHT, mask_padding, &MASK_VALUES);
                let mask_before = mask
                    .as_frame()
                    .planes()
                    .pop()
                    .expect("route mask plane")
                    .data()
                    .to_vec();

                let mut op = MotionHighlighter::new(HighlightMotionConfig { color })
                    .with_metrics_level(CvMetricsLevel::Summary);
                op.apply_with_blend(
                    HighlightMotionArgs {
                        frame: &mut frame,
                        mask: &mask,
                    },
                    blend,
                )
                .expect("tight/strided highlight");

                assert_eq!(
                    visible_packed_bytes(&frame, format, WIDTH, HEIGHT),
                    expected,
                    "format={format:?}, blend={blend:?}, frame_padding={frame_padding}, mask_padding={mask_padding}"
                );
                assert_eq!(
                    mask.as_frame()
                        .planes()
                        .pop()
                        .expect("route mask after")
                        .data(),
                    mask_before,
                    "mask must remain immutable"
                );
                if frame_padding != 0 {
                    assert_packed_padding(&frame, format, WIDTH, HEIGHT, frame_padding);
                }

                let kernel_width = if frame_padding == 0 && mask_padding == 0 {
                    PIXELS
                } else {
                    WIDTH
                };
                let expected_backend = if bpp == 4 {
                    expected_packed4_highlight_backend(kernel_width, blend)
                } else {
                    expected_packed3_highlight_backend(blend)
                };
                assert_eq!(op.metrics().selected_path, CvPathKind::Native);
                assert_eq!(op.metrics().selected_backend, expected_backend);
                assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Serial);
                assert_eq!(op.metrics().worker_threads, 1);
                assert_eq!(
                    op.metrics().counters,
                    CvOperationCounters {
                        input_pixels_read: (PIXELS * 2) as u64,
                        output_pixels_written: PIXELS as u64,
                        input_bytes_read: (PIXELS * (bpp + 1)) as u64,
                        output_bytes_written: (PIXELS * bpp) as u64,
                        ..CvOperationCounters::default()
                    }
                );
            }
        }
    }
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
#[test]
fn motion_highlighter_x86_backend_fenceposts_match_executed_leaf() {
    for width in [3usize, 4] {
        for blend in [
            MotionHighlightBlendMode::Replace,
            MotionHighlightBlendMode::SourceOver,
            MotionHighlightBlendMode::Additive,
        ] {
            assert_motion_highlight_bgra_backend(width, blend);
        }
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn motion_highlighter_neon_backend_fenceposts_match_executed_leaf() {
    for width in [15usize, 16] {
        for blend in [
            MotionHighlightBlendMode::Replace,
            MotionHighlightBlendMode::SourceOver,
            MotionHighlightBlendMode::Additive,
        ] {
            assert_motion_highlight_bgra_backend(width, blend);
        }
    }
}

#[cfg(feature = "rayon")]
#[test]
fn motion_highlighter_parallel_bgra_rows_match_oracle_and_preserve_padding() {
    let width = 512usize;
    let height = 256usize;
    let mut frame = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .format(FixtureFormat::Bgra)
    .stride_padding(11)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("frame rows")
        .for_each_row_mut(|y, mut row| {
            for (x, pixel) in row.data().chunks_exact_mut(4).enumerate() {
                pixel.copy_from_slice(&[
                    ((x * 3 + y) & 0xff) as u8,
                    ((x + y * 5) & 0xff) as u8,
                    ((x * 7 + y * 11) & 0xff) as u8,
                    ((x * 13 + y * 17) & 0xff) as u8,
                ]);
            }
        });
    let mut mask = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .stride_padding(7)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("mask rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data().iter_mut().enumerate() {
                *value = if (x + y * 3) % 7 == 0 { 255 } else { 0 };
            }
        });
    let source_rows = frame.visible_rows(0).expect("source rows");
    let mask_rows = mask.as_frame().visible_rows(0).expect("mask rows");
    let mut expected = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        let source = source_rows.row(y).expect("source row");
        let mask = mask_rows.row(y).expect("mask row");
        for (pixel, active) in source.data().chunks_exact(4).zip(mask.data()) {
            if *active == 0 {
                expected.extend_from_slice(pixel);
            } else {
                expected.extend_from_slice(&[29, 19, 9, pixel[3]]);
            }
        }
    }
    drop(source_rows);
    drop(mask_rows);

    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("pool");
    let mut op = MotionHighlighter::new(HighlightMotionConfig {
        color: HighlightColor { r: 9, g: 19, b: 29 },
    })
    .with_metrics_level(CvMetricsLevel::Summary);
    pool.install(|| {
        op.apply(HighlightMotionArgs {
            frame: &mut frame,
            mask: &mask,
        })
    })
    .expect("highlight");

    let plane = frame.planes().pop().expect("frame plane");
    let stride = width * 4 + 11;
    let mut actual = Vec::with_capacity(expected.len());
    for row in plane.data().chunks_exact(stride) {
        actual.extend_from_slice(&row[..width * 4]);
        assert!(row[width * 4..].iter().all(|value| *value == 0xa5));
    }
    assert_eq!(actual, expected);
    assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Rayon);
    assert_eq!(op.metrics().worker_threads, 2);
    assert_eq!(
        op.metrics().selected_backend,
        expected_packed4_highlight_backend(width, MotionHighlightBlendMode::Replace)
    );
}

#[cfg(feature = "rayon")]
#[test]
fn motion_highlighter_auto_rayon_keeps_tight_planes_on_row_executor() {
    const WIDTH: usize = 512;
    const HEIGHT: usize = 256;
    let mut frame = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .format(FixtureFormat::Bgra)
    .build()
    .expect("tight rayon frame");
    let mut mask = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .build_mask()
    .expect("tight rayon mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("tight rayon mask rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data().iter_mut().enumerate() {
                *value = if (x + y) % 5 == 0 { 17 } else { 0 };
            }
        });

    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("tight rayon pool");
    let mut op = MotionHighlighter::new(HighlightMotionConfig {
        color: HighlightColor { r: 9, g: 19, b: 29 },
    })
    .with_metrics_level(CvMetricsLevel::Summary);
    pool.install(|| {
        op.apply(HighlightMotionArgs {
            frame: &mut frame,
            mask: &mask,
        })
    })
    .expect("tight rayon highlight");

    let data = frame
        .try_as_contiguous_visible_plane(0)
        .expect("tight rayon frame layout")
        .expect("tight rayon frame plane");
    assert_eq!(&data[0..4], &[29, 19, 9, 0]);
    assert_eq!(&data[4..8], &[0, 0, 0, 0]);
    let row_boundary = WIDTH * 4;
    assert_eq!(&data[row_boundary..row_boundary + 4], &[0, 0, 0, 0]);
    assert_eq!(
        &data[row_boundary + 4 * 4..row_boundary + 5 * 4],
        &[29, 19, 9, 0]
    );
    assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Rayon);
    assert_eq!(op.metrics().worker_threads, 2);
}

#[cfg(any(
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
    all(feature = "neon", target_arch = "aarch64")
))]
fn assert_motion_highlight_bgra_backend(width: usize, blend: MotionHighlightBlendMode) {
    const HEIGHT: usize = 2;
    let mut frame = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: HEIGHT as u32,
    })
    .format(FixtureFormat::Bgra)
    .stride_padding(5)
    .build()
    .expect("fence frame");
    frame
        .visible_rows_mut(0)
        .expect("fence frame rows")
        .for_each_row_mut(|y, mut row| {
            for (x, pixel) in row.data().chunks_exact_mut(4).enumerate() {
                pixel.copy_from_slice(&[
                    ((x * 31 + y * 7) & 0xff) as u8,
                    ((x * 13 + y * 29) & 0xff) as u8,
                    ((x * 47 + y * 3) & 0xff) as u8,
                    ((x * 19 + y * 23) & 0xff) as u8,
                ]);
            }
        });
    let mut mask = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: HEIGHT as u32,
    })
    .stride_padding(3)
    .build_mask()
    .expect("fence mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("fence mask rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data().iter_mut().enumerate() {
                *value = if (x + y) % 3 == 1 { 0 } else { 17 };
            }
        });

    let color = HighlightColor {
        r: 239,
        g: 71,
        b: 193,
    };
    let mut expected = visible_packed_bytes(&frame, FixtureFormat::Bgra, width, HEIGHT);
    let mask_rows = mask.as_frame().visible_rows(0).expect("fence mask rows");
    for y in 0..HEIGHT {
        let mask_row = mask_rows.row(y).expect("fence mask row");
        for (x, active) in mask_row.data().iter().copied().enumerate() {
            if active == 0 {
                continue;
            }
            let offset = (y * width + x) * 4;
            let pixel = Rgba8 {
                r: expected[offset + 2],
                g: expected[offset + 1],
                b: expected[offset],
                a: expected[offset + 3],
            };
            let highlighted = highlight_pixel_oracle(pixel, color, blend);
            expected[offset..offset + 4].copy_from_slice(&[
                highlighted.b,
                highlighted.g,
                highlighted.r,
                highlighted.a,
            ]);
        }
    }

    let mut op = MotionHighlighter::new(HighlightMotionConfig { color })
        .with_metrics_level(CvMetricsLevel::Summary);
    op.apply_with_blend(
        HighlightMotionArgs {
            frame: &mut frame,
            mask: &mask,
        },
        blend,
    )
    .expect("fence highlight");

    assert_eq!(
        op.metrics().selected_backend,
        expected_packed4_highlight_backend(width, blend),
        "width={width}, blend={blend:?}"
    );
    assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Serial);
    assert_eq!(
        visible_packed_bytes(&frame, FixtureFormat::Bgra, width, HEIGHT),
        expected
    );
    assert_packed_padding(&frame, FixtureFormat::Bgra, width, HEIGHT, 5);
}

/// Three-byte pixels run on the vector lanes where their route takes them.
fn expected_packed3_highlight_backend(blend: MotionHighlightBlendMode) -> CvBackendKind {
    if crate::highlight::highlight_on_lanes(eidos_frame::PackedChannels::Rgb, blend) {
        super::vector_backend()
    } else {
        CvBackendKind::ScalarSpecialized
    }
}

/// Four-byte pixels run on the vector lanes where their route takes them,
/// else on `eidos_frame`'s plans, whose vector kernels need a whole register.
fn expected_packed4_highlight_backend(
    width: usize,
    blend: MotionHighlightBlendMode,
) -> CvBackendKind {
    if crate::highlight::highlight_on_lanes(eidos_frame::PackedChannels::Bgra, blend) {
        return super::vector_backend();
    }
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        )
    )))]
    let _ = width;
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    if width >= 16 && eidos_frame::neon_ready() {
        return eidos_frame::NEON_BACKEND;
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    if width >= 4 && eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Ssse3) {
        return CvBackendKind::X86Ssse3;
    }
    CvBackendKind::ScalarSpecialized
}

fn packed_frame(format: FixtureFormat, pixels: &[Rgba8]) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(format)
    .stride_padding(3)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let bpp = packed_bpp(format);
            for x in 0..2 {
                let pixel = pixels[y * 2 + x];
                let start = x * bpp;
                encode_pixel(format, pixel, &mut row.data()[start..start + bpp]);
            }
        });
    frame
}

fn packed_frame_with_padding(
    format: FixtureFormat,
    width: usize,
    height: usize,
    padding: usize,
    pixels: &[Rgba8],
) -> FrameLease {
    assert_eq!(pixels.len(), width * height);
    let mut frame = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .format(format)
    .stride_padding(padding)
    .build()
    .expect("patterned packed frame");
    frame
        .visible_rows_mut(0)
        .expect("patterned packed rows")
        .for_each_row_mut(|y, mut row| {
            let bpp = packed_bpp(format);
            for x in 0..width {
                let start = x * bpp;
                encode_pixel(
                    format,
                    pixels[y * width + x],
                    &mut row.data()[start..start + bpp],
                );
            }
        });
    frame
}

fn highlight_mask() -> eidos_core::MaskFrame {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0] = if y == 0 { 1 } else { 0 };
            row.data()[1] = if y == 0 { 0 } else { 254 };
        });
    mask
}

fn highlight_mask_with_padding(
    width: usize,
    height: usize,
    padding: usize,
    values: &[u8],
) -> eidos_core::MaskFrame {
    assert_eq!(values.len(), width * height);
    let mut mask = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .stride_padding(padding)
    .build_mask()
    .expect("patterned highlight mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("patterned highlight mask rows")
        .for_each_row_mut(|y, mut row| {
            row.data()
                .copy_from_slice(&values[y * width..(y + 1) * width]);
        });
    mask
}

fn visible_packed_bytes(
    frame: &FrameLease,
    format: FixtureFormat,
    width: usize,
    height: usize,
) -> Vec<u8> {
    let bpp = packed_bpp(format);
    let row_bytes = width * bpp;
    let plane = frame.planes().pop().expect("plane");
    let stride = plane.stride();
    let mut out = Vec::with_capacity(row_bytes * height);
    for y in 0..height {
        out.extend_from_slice(&plane.data()[y * stride..y * stride + row_bytes]);
    }
    out
}

fn assert_packed_padding(
    frame: &FrameLease,
    format: FixtureFormat,
    width: usize,
    height: usize,
    padding: usize,
) {
    let row_bytes = width * packed_bpp(format);
    let plane = frame.planes().pop().expect("plane");
    assert_eq!(plane.stride(), row_bytes + padding);
    for row in plane.data().chunks_exact(plane.stride()).take(height) {
        assert!(row[row_bytes..].iter().all(|value| *value == 0xA5));
    }
}

fn highlight_oracle_bytes(
    format: FixtureFormat,
    pixels: &[Rgba8],
    color: HighlightColor,
    blend: MotionHighlightBlendMode,
) -> Vec<u8> {
    let mut out = Vec::with_capacity(pixels.len() * packed_bpp(format));
    for (index, &pixel) in pixels.iter().enumerate() {
        let highlighted = index == 0 || index == 3;
        let pixel = if highlighted {
            highlight_pixel_oracle(pixel, color, blend)
        } else {
            pixel
        };
        let start = out.len();
        out.resize(start + packed_bpp(format), 0);
        encode_pixel(format, pixel, &mut out[start..]);
    }
    out
}

fn masked_highlight_oracle_bytes(
    format: FixtureFormat,
    pixels: &[Rgba8],
    mask: &[u8],
    color: HighlightColor,
    blend: MotionHighlightBlendMode,
) -> Vec<u8> {
    assert_eq!(pixels.len(), mask.len());
    let mut out = Vec::with_capacity(pixels.len() * packed_bpp(format));
    for (&pixel, &active) in pixels.iter().zip(mask) {
        let pixel = if active == 0 {
            pixel
        } else {
            highlight_pixel_oracle(pixel, color, blend)
        };
        let start = out.len();
        out.resize(start + packed_bpp(format), 0);
        encode_pixel(format, pixel, &mut out[start..]);
    }
    out
}

fn highlight_pixel_oracle(
    pixel: Rgba8,
    color: HighlightColor,
    blend: MotionHighlightBlendMode,
) -> Rgba8 {
    match blend {
        MotionHighlightBlendMode::Replace => Rgba8 {
            r: color.r,
            g: color.g,
            b: color.b,
            a: pixel.a,
        },
        MotionHighlightBlendMode::SourceOver => Rgba8 {
            r: ((u16::from(pixel.r) + u16::from(color.r)) / 2) as u8,
            g: ((u16::from(pixel.g) + u16::from(color.g)) / 2) as u8,
            b: ((u16::from(pixel.b) + u16::from(color.b)) / 2) as u8,
            a: pixel.a,
        },
        MotionHighlightBlendMode::Additive => Rgba8 {
            r: pixel.r.saturating_add(color.r),
            g: pixel.g.saturating_add(color.g),
            b: pixel.b.saturating_add(color.b),
            a: pixel.a,
        },
    }
}

fn encode_pixel(format: FixtureFormat, pixel: Rgba8, dst: &mut [u8]) {
    match format {
        FixtureFormat::Rgb3 | FixtureFormat::Rgb3FourCc => {
            dst.copy_from_slice(&[pixel.r, pixel.g, pixel.b]);
        }
        FixtureFormat::Bgr3 | FixtureFormat::Bg24 => {
            dst.copy_from_slice(&[pixel.b, pixel.g, pixel.r]);
        }
        FixtureFormat::Rgba => dst.copy_from_slice(&[pixel.r, pixel.g, pixel.b, pixel.a]),
        FixtureFormat::Bgra => dst.copy_from_slice(&[pixel.b, pixel.g, pixel.r, pixel.a]),
        _ => unreachable!("test only uses packed color formats"),
    }
}

fn packed_bpp(format: FixtureFormat) -> usize {
    match format {
        FixtureFormat::Rgb3
        | FixtureFormat::Rgb3FourCc
        | FixtureFormat::Bgr3
        | FixtureFormat::Bg24 => 3,
        FixtureFormat::Rgba | FixtureFormat::Bgra => 4,
        _ => unreachable!("test only uses packed color formats"),
    }
}
