//! Vector-layer blends against the scalar row kernels they replace, at every
//! width that reaches a register tail.
use crate::pixels::{
    ColorBlend, PixelPattern, masked_pattern_row, pattern_span, saturating_add_row,
};
use eidos_core::FrameLeaseCompat as _;
use eidos_frame::PackedChannels;

const CHANNELS: [PackedChannels; 4] = [
    PackedChannels::Rgb,
    PackedChannels::Bgr,
    PackedChannels::Rgba,
    PackedChannels::Bgra,
];
const ALPHAS: [u8; 7] = [0, 1, 127, 128, 200, 254, 255];

fn widths() -> impl Iterator<Item = usize> {
    (0..=70).chain([95, 96, 97, 255, 256, 257, 1000])
}

fn row_bytes(len: usize, seed: usize) -> Vec<u8> {
    (0..len)
        .map(|index| match (index + seed) % 11 {
            0 => 0,
            1 => 255,
            _ => (index * 37 + seed * 11) as u8,
        })
        .collect()
}

fn mask_bytes(len: usize, seed: usize) -> Vec<u8> {
    (0..len)
        .map(|index| match (index * 7 + seed) % 5 {
            0 | 3 => 0,
            1 => 255,
            _ => (index + 1) as u8,
        })
        .collect()
}

fn colors() -> impl Iterator<Item = eidos_core::Rgba8> {
    ALPHAS
        .into_iter()
        .enumerate()
        .map(|(index, a)| eidos_core::Rgba8 {
            r: [255, 0, 200, 13, 128, 1, 99][index],
            g: [0, 255, 7, 250, 64, 254, 100][index],
            b: [128, 3, 255, 0, 190, 77, 101][index],
            a,
        })
}

/// The scalar constant-color span the vector route replaces.
fn scalar_span(
    channels: PackedChannels,
    color: eidos_core::Rgba8,
    blend: ColorBlend,
    row: &mut [u8],
) {
    let width = row.len() / channels.bytes_per_pixel();
    match blend {
        ColorBlend::Replace => {
            eidos_frame::fill_rgba8_row_with_backend(channels, width, row, color);
        }
        ColorBlend::SourceOver => {
            eidos_frame::source_over_rgba_packed_row_with_backend(channels, width, row, color);
        }
        ColorBlend::Additive => {
            eidos_frame::additive_rgba_packed_row(channels, width, row, color);
        }
    }
}

fn scalar_masked(
    channels: PackedChannels,
    color: eidos_core::Rgba8,
    blend: ColorBlend,
    mask: &[u8],
    row: &mut [u8],
) {
    let width = mask.len();
    match blend {
        ColorBlend::Replace => {
            eidos_frame::mask_apply_rgba_replace_packed_row_with_backend(
                channels, width, mask, row, color,
            );
        }
        ColorBlend::SourceOver => {
            eidos_frame::mask_apply_rgba_source_over_packed_row(channels, width, mask, row, color);
        }
        ColorBlend::Additive => {
            eidos_frame::mask_apply_rgba_additive_packed_row(channels, width, mask, row, color);
        }
    }
}

/// The vector blend for `color`, or `None` where the scalar kernels write
/// nothing (transparent source-over and additive colors).
fn vector_blend(color: eidos_core::Rgba8, blend: ColorBlend) -> Option<ColorBlend> {
    match blend {
        ColorBlend::Replace => Some(ColorBlend::Replace),
        _ if color.a == 0 => None,
        ColorBlend::SourceOver if color.a == 255 => Some(ColorBlend::Replace),
        blend => Some(blend),
    }
}

const BLENDS: [ColorBlend; 3] = [
    ColorBlend::Replace,
    ColorBlend::SourceOver,
    ColorBlend::Additive,
];

#[test]
fn pattern_spans_match_scalar_span_kernels() {
    crate::accel::conform_all(
        &[
            ("eidos.draw.draw_contours", daedalus_accel::Backend::Neon32),
            ("eidos.draw.draw_contours", daedalus_accel::Backend::Rvv),
            ("eidos.draw.draw_contours", daedalus_accel::Backend::Neon64),
            ("eidos.draw.draw_contours", daedalus_accel::Backend::X86Avx2),
            ("eidos.draw.draw_contours", daedalus_accel::Backend::X86Sse2),
            (
                "eidos.draw.draw_primitives",
                daedalus_accel::Backend::Neon32,
            ),
            ("eidos.draw.draw_primitives", daedalus_accel::Backend::Rvv),
            (
                "eidos.draw.draw_primitives",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.draw.draw_primitives",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.draw.draw_primitives",
                daedalus_accel::Backend::X86Sse2,
            ),
            ("eidos.draw.draw_pose_axes", daedalus_accel::Backend::Neon32),
            ("eidos.draw.draw_pose_axes", daedalus_accel::Backend::Rvv),
            ("eidos.draw.draw_pose_axes", daedalus_accel::Backend::Neon64),
            (
                "eidos.draw.draw_pose_axes",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.draw.draw_pose_axes",
                daedalus_accel::Backend::X86Sse2,
            ),
        ],
        || {
            for channels in CHANNELS {
                let bpp = channels.bytes_per_pixel();
                for color in colors() {
                    for blend in BLENDS {
                        let Some(vector) = vector_blend(color, blend) else {
                            continue;
                        };
                        for width in widths() {
                            let source = row_bytes(width * bpp + 5, width);
                            let mut expected = source.clone();
                            scalar_span(channels, color, blend, &mut expected[..width * bpp]);
                            let mut actual = source.clone();
                            pattern_span(
                                PixelPattern::new(channels, color, vector),
                                width,
                                &mut actual,
                            );
                            assert_eq!(
                                actual,
                                expected,
                                "{channels:?} {color:?} {} width={width}",
                                blend_name(blend)
                            );
                        }
                    }
                }
            }
        },
    );
}

#[test]
fn masked_patterns_match_scalar_mask_kernels() {
    crate::accel::conform_all(
        &[
            (
                "eidos.draw.overlay_mask_replace",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.draw.overlay_mask_replace",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.draw.overlay_mask_replace",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.draw.overlay_mask_replace",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.draw.overlay_mask_replace",
                daedalus_accel::Backend::X86Sse2,
            ),
            (
                "eidos.draw.overlay_mask_source_over",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.draw.overlay_mask_source_over",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.draw.overlay_mask_source_over",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.draw.overlay_mask_source_over",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.draw.overlay_mask_source_over",
                daedalus_accel::Backend::X86Sse2,
            ),
            ("eidos.draw.overlay_mask", daedalus_accel::Backend::Neon32),
            ("eidos.draw.overlay_mask", daedalus_accel::Backend::Rvv),
            ("eidos.draw.overlay_mask", daedalus_accel::Backend::Neon64),
            ("eidos.draw.overlay_mask", daedalus_accel::Backend::X86Avx2),
            ("eidos.draw.overlay_mask", daedalus_accel::Backend::X86Sse2),
        ],
        || {
            for channels in CHANNELS {
                let bpp = channels.bytes_per_pixel();
                for color in colors() {
                    for blend in BLENDS {
                        let Some(vector) = vector_blend(color, blend) else {
                            continue;
                        };
                        for width in widths() {
                            let mask = mask_bytes(width, width);
                            let source = row_bytes(width * bpp + 5, width + 3);
                            let mut expected = source.clone();
                            scalar_masked(channels, color, blend, &mask, &mut expected);
                            let mut actual = source.clone();
                            masked_pattern_row(
                                PixelPattern::new(channels, color, vector),
                                width,
                                &mask,
                                &mut actual,
                            );
                            assert_eq!(
                                actual,
                                expected,
                                "{channels:?} {color:?} {} width={width}",
                                blend_name(blend)
                            );
                        }
                    }
                }
            }
        },
    );
}

fn blend_name(blend: ColorBlend) -> &'static str {
    match blend {
        ColorBlend::Replace => "replace",
        ColorBlend::SourceOver => "source-over",
        ColorBlend::Additive => "additive",
    }
}

fn time<F: FnMut()>(samples: usize, mut work: F) -> f64 {
    let mut best = f64::MAX;
    for _ in 0..5 {
        let start = std::time::Instant::now();
        for _ in 0..samples {
            work();
        }
        best = best.min(start.elapsed().as_secs_f64() * 1e9 / samples as f64);
    }
    best
}

/// Prints scalar and vector timings per row; run with `--ignored --nocapture`.
#[test]
#[ignore]
#[allow(clippy::print_stdout)]
fn time_span_and_mask_kernels() {
    let color = eidos_core::Rgba8 {
        r: 255,
        g: 0,
        b: 0,
        a: 128,
    };
    for channels in [PackedChannels::Rgb, PackedChannels::Rgba] {
        let bpp = channels.bytes_per_pixel();
        for width in [12usize, 32, 40, 48, 63, 64, 96, 640] {
            let samples = 200_000 / width.max(1) * 10;
            let mask = mask_bytes(width, 1);
            let mut row = row_bytes(width * bpp, 0);
            for blend in BLENDS {
                let pattern = PixelPattern::new(channels, color, blend);
                let scalar_span_ns = time(samples, || {
                    scalar_span(channels, color, blend, std::hint::black_box(&mut row[..]));
                });
                let vector_span_ns = time(samples, || {
                    pattern_span(pattern, width, std::hint::black_box(&mut row[..]));
                });
                let scalar_mask_ns = time(samples, || {
                    scalar_masked(
                        channels,
                        color,
                        blend,
                        &mask,
                        std::hint::black_box(&mut row[..]),
                    );
                });
                let vector_mask_ns = time(samples, || {
                    masked_pattern_row(pattern, width, &mask, std::hint::black_box(&mut row[..]));
                });
                println!(
                    "{channels:?} width={width:4} {:11}: span {scalar_span_ns:8.1} -> {vector_span_ns:8.1} ns, mask {scalar_mask_ns:8.1} -> {vector_mask_ns:8.1} ns",
                    blend_name(blend)
                );
            }
        }
    }
}

#[test]
fn saturating_add_rows_match_scalar_additive_overlay_rows() {
    crate::accel::conform_all(
        &[
            (
                "eidos.draw.overlay_frame_additive",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.draw.overlay_frame_additive",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.draw.overlay_frame_additive",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.draw.overlay_frame_additive",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.draw.overlay_frame_additive",
                daedalus_accel::Backend::X86Sse2,
            ),
            (
                "eidos.draw.overlay_mask_additive",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.draw.overlay_mask_additive",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.draw.overlay_mask_additive",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.draw.overlay_mask_additive",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.draw.overlay_mask_additive",
                daedalus_accel::Backend::X86Sse2,
            ),
        ],
        || {
            for channels in [PackedChannels::Rgb, PackedChannels::Bgr] {
                for width in widths() {
                    let src = row_bytes(width * 3, width + 7);
                    let source = row_bytes(width * 3 + 5, width);
                    let mut expected = source.clone();
                    eidos_frame::overlay_packed_row_with_backend(
                        channels,
                        channels,
                        width,
                        &src,
                        &mut expected,
                        eidos_frame::PackedOverlayBlendMode::Additive,
                    )
                    .expect("scalar overlay");
                    let mut actual = source.clone();
                    saturating_add_row(&src, &mut actual[..width * 3]);
                    assert_eq!(actual, expected, "{channels:?} width={width}");
                }
            }
        },
    );
}

const FORMATS: [(eidos_test_fixtures::FixtureFormat, PackedChannels); 4] = [
    (
        eidos_test_fixtures::FixtureFormat::Rgb3,
        PackedChannels::Rgb,
    ),
    (
        eidos_test_fixtures::FixtureFormat::Bgr3,
        PackedChannels::Bgr,
    ),
    (
        eidos_test_fixtures::FixtureFormat::Rgba,
        PackedChannels::Rgba,
    ),
    (
        eidos_test_fixtures::FixtureFormat::Bgra,
        PackedChannels::Bgra,
    ),
];
const DRAW_BLENDS: [crate::BlendMode; 3] = [
    crate::BlendMode::Replace,
    crate::BlendMode::SourceOver,
    crate::BlendMode::Additive,
];

fn filled_frame(
    format: eidos_test_fixtures::FixtureFormat,
    width: usize,
    height: usize,
) -> eidos_core::FrameLease {
    let mut frame = eidos_test_fixtures::FrameFixture::new(eidos_test_fixtures::FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .format(format)
    .stride_padding(3)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let bytes = row_bytes(row.data().len(), y);
            row.data().copy_from_slice(&bytes);
        });
    frame
}

/// Applies `color_at(y, x)` to every pixel of a copy of `frame` with the
/// scalar pixel writer.
fn scalar_colorized(
    frame: &eidos_core::FrameLease,
    channels: PackedChannels,
    blend: crate::BlendMode,
    mut color_at: impl FnMut(usize, usize) -> Option<eidos_core::Rgba8>,
) -> Vec<Vec<u8>> {
    let bpp = channels.bytes_per_pixel();
    let rows = frame.visible_rows(0).expect("rows");
    (0..frame.descriptor().height as usize)
        .map(|y| {
            let mut row = rows.row(y).expect("row").data().to_vec();
            for (x, pixel) in row.chunks_exact_mut(bpp).enumerate() {
                if let Some(color) = color_at(y, x) {
                    crate::pixels::write_pixel(pixel, channels, color, blend);
                }
            }
            row
        })
        .collect()
}

fn visible(frame: &eidos_core::FrameLease) -> Vec<Vec<u8>> {
    let rows = frame.visible_rows(0).expect("rows");
    (0..frame.descriptor().height as usize)
        .map(|y| rows.row(y).expect("row").data().to_vec())
        .collect()
}

#[test]
fn heat_and_label_maps_match_scalar_pixel_writes() {
    crate::accel::conform_all(
        &[
            ("eidos.draw.draw_heat_map", daedalus_accel::Backend::Neon32),
            ("eidos.draw.draw_heat_map", daedalus_accel::Backend::Rvv),
            ("eidos.draw.draw_heat_map", daedalus_accel::Backend::Neon64),
            ("eidos.draw.draw_heat_map", daedalus_accel::Backend::X86Avx2),
            ("eidos.draw.draw_heat_map", daedalus_accel::Backend::X86Sse2),
            ("eidos.draw.draw_label_map", daedalus_accel::Backend::Neon32),
            ("eidos.draw.draw_label_map", daedalus_accel::Backend::Rvv),
            ("eidos.draw.draw_label_map", daedalus_accel::Backend::Neon64),
            (
                "eidos.draw.draw_label_map",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.draw.draw_label_map",
                daedalus_accel::Backend::X86Sse2,
            ),
        ],
        || {
            let height = 2usize;
            for (format, channels) in FORMATS {
                for width in widths().filter(|&width| width > 0) {
                    for blend in DRAW_BLENDS {
                        let config = crate::DrawConfig {
                            blend,
                            ..crate::DrawConfig::default()
                        };
                        for alpha in [0u8, 128, 255] {
                            for color_map in [
                                crate::HeatMapColorMap::Grayscale,
                                crate::HeatMapColorMap::BlueRed,
                            ] {
                                let style = crate::HeatMapStyle {
                                    color_map,
                                    alpha,
                                    ..crate::HeatMapStyle::default()
                                };
                                let values = row_bytes(width * height, width + 1);
                                let mut heat = eidos_test_fixtures::FrameFixture::new(
                                    eidos_test_fixtures::FixtureSize {
                                        width: width as u32,
                                        height: height as u32,
                                    },
                                )
                                .build()
                                .expect("heat");
                                heat.visible_rows_mut(0)
                                    .expect("heat rows")
                                    .for_each_row_mut(|y, mut row| {
                                        row.data()[..width]
                                            .copy_from_slice(&values[y * width..(y + 1) * width]);
                                    });
                                let heat =
                                    eidos_core::HeatMapFrame::try_from_frame(heat).expect("heat");
                                let mut frame = filled_frame(format, width, height);
                                let expected = scalar_colorized(&frame, channels, blend, |y, x| {
                                    Some(
                                        crate::HeatMapDrawer::new(style, config)
                                            .color_for_value(values[y * width + x]),
                                    )
                                });
                                crate::HeatMapDrawer::new(style, config)
                                    .apply(crate::HeatMapDrawArgs {
                                        frame: &mut frame,
                                        heatmap: &heat,
                                    })
                                    .expect("heat map");
                                assert_eq!(
                                    visible(&frame),
                                    expected,
                                    "heat {channels:?} {color_map:?} alpha={alpha} {} width={width}",
                                    blend_name_of(blend)
                                );
                            }

                            let style = crate::LabelMapStyle {
                                background: None,
                                alpha,
                            };
                            // Zero, small, and full 32-bit labels.
                            let labels: Vec<u32> = (0..width * height)
                                .map(|index| match index % 4 {
                                    0 => 0,
                                    1 => index as u32,
                                    2 => u32::MAX - index as u32,
                                    _ => (index as u32).wrapping_mul(0x0101_0101),
                                })
                                .collect();
                            let mut frame = filled_frame(format, width, height);
                            let expected = scalar_colorized(&frame, channels, blend, |y, x| {
                                crate::LabelMapDrawer::new(style, config)
                                    .color_for_label(labels[y * width + x])
                            });
                            crate::LabelMapDrawer::new(style, config)
                                .apply(crate::LabelMapDrawArgs {
                                    frame: &mut frame,
                                    labels: crate::LabelMapView {
                                        labels: &labels,
                                        width: width as u32,
                                        height: height as u32,
                                    },
                                })
                                .expect("label map");
                            assert_eq!(
                                visible(&frame),
                                expected,
                                "labels {channels:?} alpha={alpha} {} width={width}",
                                blend_name_of(blend)
                            );
                        }
                    }
                }
            }
        },
    );
}

fn blend_name_of(blend: crate::BlendMode) -> &'static str {
    match blend {
        crate::BlendMode::Replace => "replace",
        crate::BlendMode::SourceOver => "source-over",
        crate::BlendMode::Additive => "additive",
    }
}

/// Prints heat- and label-map timings at 640x480; run with `--ignored
/// --nocapture`.
#[test]
#[ignore]
#[allow(clippy::print_stdout)]
fn time_heat_and_label_maps() {
    let (width, height) = (640usize, 480usize);
    let heat = eidos_core::HeatMapFrame::try_from_frame(
        eidos_test_fixtures::FrameFixture::new(eidos_test_fixtures::FixtureSize {
            width: width as u32,
            height: height as u32,
        })
        .build()
        .expect("heat"),
    )
    .expect("heat");
    let labels: Vec<u32> = (0..width * height)
        .map(|index| (index / 7) as u32)
        .collect();
    for (format, channels) in FORMATS {
        let mut frame = filled_frame(format, width, height);
        for blend in DRAW_BLENDS {
            let config = crate::DrawConfig {
                blend,
                ..crate::DrawConfig::default()
            };
            let mut heat_drawer = crate::HeatMapDrawer::new(crate::HeatMapStyle::default(), config);
            let heat_ns = time(20, || {
                heat_drawer
                    .apply(crate::HeatMapDrawArgs {
                        frame: &mut frame,
                        heatmap: &heat,
                    })
                    .expect("heat");
            });
            let mut label_drawer =
                crate::LabelMapDrawer::new(crate::LabelMapStyle::default(), config);
            let label_ns = time(20, || {
                label_drawer
                    .apply(crate::LabelMapDrawArgs {
                        frame: &mut frame,
                        labels: crate::LabelMapView {
                            labels: &labels,
                            width: width as u32,
                            height: height as u32,
                        },
                    })
                    .expect("labels");
            });
            println!(
                "{channels:?} {}: heat {:.1}us labels {:.1}us",
                blend_name_of(blend),
                heat_ns / 1e3,
                label_ns / 1e3
            );
        }
    }
}
