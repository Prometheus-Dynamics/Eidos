//! Cubic and Lanczos3 resize, warps and remaps against references written
//! straight from the kernel definitions, plus `cv2.resize(INTER_CUBIC)`
//! outputs (OpenCV 4.13) for a few shapes.

use super::*;

const A: f64 = -0.75;

/// Keys' cubic kernel at distance `d`.
fn cubic(d: f64) -> f64 {
    let d = d.abs();
    if d <= 1.0 {
        ((A + 2.0) * d - (A + 3.0)) * d * d + 1.0
    } else if d < 2.0 {
        ((A * d - 5.0 * A) * d + 8.0 * A) * d - 4.0 * A
    } else {
        0.0
    }
}

fn sinc(t: f64) -> f64 {
    if t == 0.0 {
        1.0
    } else {
        (core::f64::consts::PI * t).sin() / (core::f64::consts::PI * t)
    }
}

/// `(first tap, weights)` for a source coordinate `f`.
fn reference_taps(kernel: Interpolation, f: f64) -> (i64, Vec<f64>) {
    let s = f.floor();
    let x = f - s;
    match kernel {
        Interpolation::Cubic => (
            s as i64 - 1,
            (0..4).map(|i| cubic(x + 1.0 - i as f64)).collect(),
        ),
        Interpolation::Lanczos3 => {
            let raw = (0..6)
                .map(|i| {
                    let t = x + 2.0 - i as f64;
                    sinc(t) * sinc(t / 3.0)
                })
                .collect::<Vec<_>>();
            let sum: f64 = raw.iter().sum();
            (s as i64 - 2, raw.iter().map(|w| w / sum).collect())
        }
        _ => unreachable!(),
    }
}

fn pattern(width: usize, height: usize, bpp: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(width * height * bpp);
    for y in 0..height {
        for x in 0..width {
            for channel in 0..bpp {
                out.push(((x * 37 + y * 91 + x * y * 13 + channel * 71) % 256) as u8);
            }
        }
    }
    out
}

fn smooth(width: usize, height: usize, bpp: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(width * height * bpp);
    for y in 0..height {
        for x in 0..width {
            for channel in 0..bpp {
                let v = 128.0
                    + 90.0 * ((x as f64 * 0.7 + channel as f64).sin() * (y as f64 * 0.45).cos());
                out.push(v.round() as u8);
            }
        }
    }
    out
}

fn format_for(bpp: usize) -> FixtureFormat {
    match bpp {
        1 => FixtureFormat::Grey,
        3 => FixtureFormat::Rgb3,
        4 => FixtureFormat::Rgba,
        _ => unreachable!(),
    }
}

fn packed_frame(width: usize, height: usize, bpp: usize, bytes: &[u8]) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .format(format_for(bpp))
    .stride_padding(3)
    .build()
    .expect("frame");
    let row_bytes = width * bpp;
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[..row_bytes].copy_from_slice(&bytes[y * row_bytes..(y + 1) * row_bytes]);
        });
    frame
}

fn blank_frame(width: usize, height: usize, bpp: usize) -> FrameLease {
    FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .format(format_for(bpp))
    .stride_padding(3)
    .build()
    .expect("frame")
}

/// OpenCV's resize: `f32` half-pixel coordinates, edge-repeated taps,
/// weights rounded to 1/2048, integer sums, `(sum + 2^21) >> 22`.
fn resize_reference(
    src: &[u8],
    src_width: usize,
    roi: RectI,
    dst_width: usize,
    dst_height: usize,
    bpp: usize,
    kernel: Interpolation,
) -> Vec<u8> {
    let axis = |src_len: usize, dst_len: usize, d: usize| {
        let scale = 1.0 / (dst_len as f64 / src_len as f64);
        let f = ((d as f64 + 0.5) * scale - 0.5) as f32;
        let s = f.floor();
        // The weights are evaluated from the f32 fraction, as OpenCV does.
        let (first, weights) = reference_taps(kernel, f64::from(f - s) + f64::from(s));
        weights
            .iter()
            .enumerate()
            .map(|(k, w)| {
                let tap = (first + k as i64).clamp(0, src_len as i64 - 1) as usize;
                (tap, (*w as f32 * 2048.0).round_ties_even() as i64)
            })
            .collect::<Vec<_>>()
    };
    let mut out = vec![0; dst_width * dst_height * bpp];
    for dy in 0..dst_height {
        let ys = axis(roi.height as usize, dst_height, dy);
        for dx in 0..dst_width {
            let xs = axis(roi.width as usize, dst_width, dx);
            for channel in 0..bpp {
                let mut sum = 0i64;
                for &(y, beta) in &ys {
                    let mut row = 0i64;
                    for &(x, alpha) in &xs {
                        let sx = roi.x as usize + x;
                        let sy = roi.y as usize + y;
                        row += i64::from(src[(sy * src_width + sx) * bpp + channel]) * alpha;
                    }
                    sum += row * beta;
                }
                out[(dy * dst_width + dx) * bpp + channel] =
                    ((sum + (1 << 21)) >> 22).clamp(0, 255) as u8;
            }
        }
    }
    out
}

fn run_resize(
    src: &[u8],
    src_width: usize,
    src_height: usize,
    roi: Option<RectI>,
    dst_width: usize,
    dst_height: usize,
    bpp: usize,
    interpolation: Interpolation,
) -> Vec<u8> {
    let src = packed_frame(src_width, src_height, bpp, src);
    let mut dst = blank_frame(dst_width, dst_height, bpp);
    let mut op = NearestResizer::new();
    match roi {
        None => op.apply(ResizeArgs {
            src: (&src).into(),
            dst: &mut dst,
            interpolation,
        }),
        Some(src_roi) => op.apply_roi(ResizeRoiArgs {
            src: (&src).into(),
            dst: &mut dst,
            src_roi,
            interpolation,
        }),
    }
    .expect("resize");
    assert_padding_bytes(&dst, dst_width * bpp, dst_height, 3);
    visible_plane_bytes(&dst, dst_width * bpp, dst_height)
}

#[test]
fn cubic_resize_matches_opencv_outputs() {
    #[rustfmt::skip]
    let up: [u8; 88] = [
        0, 5, 32, 52, 76, 99, 136, 172, 190, 217, 233,
        28, 45, 80, 117, 163, 177, 117, 86, 122, 167, 197,
        95, 119, 156, 176, 223, 240, 106, 27, 82, 114, 130,
        173, 217, 228, 119, 89, 144, 141, 164, 206, 123, 37,
        133, 180, 201, 105, 87, 145, 146, 180, 236, 163, 79,
        15, 49, 106, 145, 214, 243, 123, 65, 140, 191, 217,
        48, 97, 141, 104, 127, 184, 166, 113, 74, 129, 191,
        108, 173, 197, 58, 20, 107, 208, 182, 41, 65, 130,
    ];
    let down: [u8; 12] = [73, 222, 110, 148, 57, 251, 156, 45, 89, 220, 177, 165];
    assert_eq!(
        run_resize(
            &pattern(7, 5, 1),
            7,
            5,
            None,
            11,
            8,
            1,
            Interpolation::Cubic
        ),
        up
    );
    assert_eq!(
        run_resize(&pattern(9, 7, 1), 9, 7, None, 4, 3, 1, Interpolation::Cubic),
        down
    );
    // The first two output rows of `cv2.resize` on the 6x5 RGB pattern.
    #[rustfmt::skip]
    let rgb_rows: [u8; 54] = [
        0, 61, 130, 7, 77, 160, 36, 110, 200, 57, 145, 220, 81, 176, 255, 111, 204, 231,
        146, 244, 55, 180, 111, 18, 196, 0, 62, 39, 108, 223, 58, 162, 142, 99, 171, 73,
        143, 68, 108, 197, 57, 168, 184, 106, 189, 83, 136, 135, 77, 124, 144, 114, 98, 176,
    ];
    let rgb = run_resize(&pattern(6, 5, 3), 6, 5, None, 9, 7, 3, Interpolation::Cubic);
    assert_eq!(&rgb[..54], rgb_rows);
}

#[test]
fn kernel_resize_matches_reference_for_whole_frames_and_rois() {
    crate::accel::conform_scalar(
        &[
            "eidos.geometry.resize_cubic",
            "eidos.geometry.resize_lanczos3",
        ],
        || {
            for interpolation in [Interpolation::Cubic, Interpolation::Lanczos3] {
                for bpp in [1usize, 3, 4] {
                    for (sw, sh, dw, dh) in
                        [(7, 5, 11, 8), (9, 7, 4, 3), (13, 6, 5, 17), (5, 5, 5, 5)]
                    {
                        let src = pattern(sw, sh, bpp);
                        let whole = RectI {
                            x: 0,
                            y: 0,
                            width: sw as u32,
                            height: sh as u32,
                        };
                        assert_eq!(
                            run_resize(&src, sw, sh, None, dw, dh, bpp, interpolation),
                            resize_reference(&src, sw, whole, dw, dh, bpp, interpolation),
                            "{interpolation:?} bpp={bpp} {sw}x{sh}->{dw}x{dh}"
                        );
                    }
                    let src = pattern(12, 9, bpp);
                    let roi = RectI {
                        x: 3,
                        y: 2,
                        width: 6,
                        height: 5,
                    };
                    assert_eq!(
                        run_resize(&src, 12, 9, Some(roi), 10, 7, bpp, interpolation),
                        resize_reference(&src, 12, roi, 10, 7, bpp, interpolation),
                        "{interpolation:?} ROI bpp={bpp}"
                    );
                }
            }
        },
    );
}

/// The vector-layer resize rows against the OpenCV-arithmetic reference,
/// byte for byte: one, three and four channels, up- and downscales whose
/// interior runs end at every register tail, and a 0/255 checkerboard
/// whose sums reach both clamps.
#[test]
fn kernel_resize_lanes_match_the_reference_exactly() {
    use daedalus_accel::Backend;
    let mut pairs = Vec::new();
    for op in [
        "eidos.geometry.resize_cubic",
        "eidos.geometry.resize_lanczos3",
    ] {
        for backend in [
            Backend::Neon32,
            Backend::Neon64,
            Backend::Rvv,
            Backend::X86Avx2,
            Backend::X86Sse2,
        ] {
            pairs.push((op, backend));
        }
    }
    crate::accel::conform_all(&pairs, || {
        for interpolation in [Interpolation::Cubic, Interpolation::Lanczos3] {
            for bpp in [1usize, 3, 4] {
                for (sw, sh, dw, dh) in [
                    (40, 9, 17, 5),
                    (40, 9, 77, 6),
                    (130, 7, 61, 4),
                    (64, 8, 64, 8),
                    (33, 5, 100, 5),
                    (21, 6, 22, 4),
                    (9, 6, 30, 3),
                ] {
                    let checker = (0..sw * sh * bpp)
                        .map(|i| {
                            if ((i / bpp) % sw + (i / bpp) / sw) % 2 == 0 {
                                255
                            } else {
                                0
                            }
                        })
                        .collect::<Vec<u8>>();
                    for src in [pattern(sw, sh, bpp), checker] {
                        let whole = RectI {
                            x: 0,
                            y: 0,
                            width: sw as u32,
                            height: sh as u32,
                        };
                        assert_eq!(
                            run_resize(&src, sw, sh, None, dw, dh, bpp, interpolation),
                            resize_reference(&src, sw, whole, dw, dh, bpp, interpolation),
                            "{interpolation:?} bpp={bpp} {sw}x{sh}->{dw}x{dh}"
                        );
                    }
                }
                let src = pattern(90, 9, bpp);
                let roi = RectI {
                    x: 7,
                    y: 2,
                    width: 70,
                    height: 6,
                };
                assert_eq!(
                    run_resize(&src, 90, 9, Some(roi), 45, 5, bpp, interpolation),
                    resize_reference(&src, 90, roi, 45, 5, bpp, interpolation),
                    "{interpolation:?} ROI bpp={bpp}"
                );
            }
        }
    });
}

#[test]
fn kernel_resize_keeps_flat_frames_flat() {
    for interpolation in [Interpolation::Cubic, Interpolation::Lanczos3] {
        let src = vec![201u8; 10 * 7 * 3];
        let out = run_resize(&src, 10, 7, None, 23, 4, 3, interpolation);
        assert!(out.iter().all(|&v| v == 201), "{interpolation:?}");
    }
}

/// One sample at `point`, taps per `border`, summed in `f64`.
fn sample_reference(
    src: &[u8],
    width: usize,
    height: usize,
    bpp: usize,
    border: BorderMode,
    point: PointF,
    kernel: Interpolation,
) -> [u8; 4] {
    let (x0, wx) = reference_taps(kernel, f64::from(point.x));
    let (y0, wy) = reference_taps(kernel, f64::from(point.y));
    let mut out = [0u8; 4];
    for channel in 0..bpp {
        let mut sum = 0.0f64;
        for (ky, by) in wy.iter().enumerate() {
            for (kx, bx) in wx.iter().enumerate() {
                let x = (x0 + kx as i64) as i32;
                let y = (y0 + ky as i64) as i32;
                let value = match border_coord(border, width, height, x, y) {
                    Some((x, y)) => src[(y * width + x) * bpp + channel],
                    None => match border {
                        BorderMode::Constant(value) => value,
                        _ => 0,
                    },
                };
                sum += f64::from(value) * bx * by;
            }
        }
        out[channel] = sum.round().clamp(0.0, 255.0) as u8;
    }
    out
}

/// Floating-point sums may round the other way within a hair of a half.
fn assert_close(actual: &[u8], expected: &[u8], what: &str) {
    assert_eq!(actual.len(), expected.len(), "{what}");
    let mut exact = 0usize;
    for (index, (a, e)) in actual.iter().zip(expected).enumerate() {
        assert!(a.abs_diff(*e) <= 1, "{what}: byte {index} {a} vs {e}");
        exact += usize::from(a == e);
    }
    assert!(
        exact * 100 >= actual.len() * 98,
        "{what}: {exact}/{} exact",
        actual.len()
    );
}

fn map_reference(
    src: &[u8],
    width: usize,
    height: usize,
    bpp: usize,
    border: BorderMode,
    map: &[PointF],
    kernel: Interpolation,
) -> Vec<u8> {
    map.iter()
        .flat_map(|point| {
            sample_reference(src, width, height, bpp, border, *point, kernel)[..bpp].to_vec()
        })
        .collect()
}

const BORDERS: [BorderMode; 4] = [
    BorderMode::Clamp,
    BorderMode::Constant(17),
    BorderMode::Reflect101,
    BorderMode::Mirror,
];

#[test]
fn kernel_warp_affine_and_perspective_match_reference() {
    crate::accel::conform_scalar(
        &[
            "eidos.geometry.warp_affine_cubic",
            "eidos.geometry.warp_affine_lanczos3",
            "eidos.geometry.warp_perspective_cubic",
            "eidos.geometry.warp_perspective_lanczos3",
        ],
        || {
            let (sw, sh, dw, dh) = (14usize, 11usize, 12usize, 10usize);
            let affine = AffineTransform::new([[0.83, 0.21, -0.7], [-0.17, 0.91, 1.3]]);
            let perspective = PerspectiveTransform::new([
                [0.9, 0.12, 0.4],
                [-0.08, 1.05, -0.6],
                [0.004, -0.006, 1.0],
            ]);
            for interpolation in [Interpolation::Cubic, Interpolation::Lanczos3] {
                for bpp in [1usize, 3, 4] {
                    let src_bytes = smooth(sw, sh, bpp);
                    let src = packed_frame(sw, sh, bpp, &src_bytes);
                    for border in BORDERS {
                        let mut dst = blank_frame(dw, dh, bpp);
                        FrameWarper::new()
                            .warp_affine(WarpAffineArgs {
                                src: (&src).into(),
                                dst: &mut dst,
                                dst_to_src: affine,
                                interpolation,
                                border,
                            })
                            .expect("affine warp");
                        let map = (0..dh)
                            .flat_map(|y| {
                                (0..dw).map(move |x| {
                                    affine.apply(PointF {
                                        x: x as f32,
                                        y: y as f32,
                                    })
                                })
                            })
                            .collect::<Vec<_>>();
                        assert_close(
                            &visible_plane_bytes(&dst, dw * bpp, dh),
                            &map_reference(&src_bytes, sw, sh, bpp, border, &map, interpolation),
                            &format!("affine {interpolation:?} bpp={bpp} {border:?}"),
                        );
                        assert_padding_bytes(&dst, dw * bpp, dh, 3);

                        let mut dst = blank_frame(dw, dh, bpp);
                        FrameWarper::new()
                            .warp_perspective(WarpPerspectiveArgs {
                                src: (&src).into(),
                                dst: &mut dst,
                                dst_to_src: perspective,
                                interpolation,
                                border,
                            })
                            .expect("perspective warp");
                        let map = (0..dh)
                            .flat_map(|y| {
                                (0..dw).map(move |x| {
                                    perspective
                                        .apply(PointF {
                                            x: x as f32,
                                            y: y as f32,
                                        })
                                        .expect("finite")
                                })
                            })
                            .collect::<Vec<_>>();
                        assert_close(
                            &visible_plane_bytes(&dst, dw * bpp, dh),
                            &map_reference(&src_bytes, sw, sh, bpp, border, &map, interpolation),
                            &format!("perspective {interpolation:?} bpp={bpp} {border:?}"),
                        );
                    }
                }
            }
        },
    );
}

#[test]
fn kernel_remap_and_windows_match_reference() {
    crate::accel::conform_scalar(
        &[
            "eidos.geometry.remap_cubic",
            "eidos.geometry.remap_lanczos3",
        ],
        || {
            let (sw, sh, dw, dh) = (10usize, 9usize, 8usize, 7usize);
            let map = (0..dh)
                .flat_map(|y| {
                    (0..dw).map(move |x| PointF {
                        x: x as f32 * 1.13 - 0.8 + (y as f32 * 0.37).sin(),
                        y: y as f32 * 1.21 - 0.4 + (x as f32 * 0.29).cos(),
                    })
                })
                .collect::<Vec<_>>();
            for interpolation in [Interpolation::Cubic, Interpolation::Lanczos3] {
                for bpp in [1usize, 3, 4] {
                    let src_bytes = smooth(sw, sh, bpp);
                    let src = packed_frame(sw, sh, bpp, &src_bytes);
                    for border in BORDERS {
                        let expected =
                            map_reference(&src_bytes, sw, sh, bpp, border, &map, interpolation);
                        let mut dst = blank_frame(dw, dh, bpp);
                        Remapper::new()
                            .apply(RemapArgs {
                                src: (&src).into(),
                                dst: &mut dst,
                                map: &map,
                                interpolation,
                                border,
                            })
                            .expect("remap");
                        let what = format!("remap {interpolation:?} bpp={bpp} {border:?}");
                        assert_close(&visible_plane_bytes(&dst, dw * bpp, dh), &expected, &what);

                        // A window writes only its own pixels.
                        let window = RectI {
                            x: 2,
                            y: 1,
                            width: 4,
                            height: 3,
                        };
                        let window_map = (1..4)
                            .flat_map(|y| (2..6).map(move |x| (x, y)))
                            .map(|(x, y)| map[y * dw + x])
                            .collect::<Vec<_>>();
                        let mut dst = blank_frame(dw, dh, bpp);
                        Remapper::new()
                            .apply_window(RemapWindowArgs {
                                src: (&src).into(),
                                dst: &mut dst,
                                dst_window: window,
                                map: &window_map,
                                interpolation,
                                border,
                            })
                            .expect("remap window");
                        let actual = visible_plane_bytes(&dst, dw * bpp, dh);
                        for y in 0..dh {
                            for x in 0..dw {
                                let at = (y * dw + x) * bpp;
                                let inside = (2..6).contains(&x) && (1..4).contains(&y);
                                if inside {
                                    for channel in 0..bpp {
                                        assert!(
                                            actual[at + channel].abs_diff(expected[at + channel])
                                                <= 1,
                                            "{what} window ({x},{y})"
                                        );
                                    }
                                } else {
                                    assert!(
                                        actual[at..at + bpp].iter().all(|&v| v == 0),
                                        "{what} outside window ({x},{y})"
                                    );
                                }
                            }
                        }
                    }
                }
            }
        },
    );
}

#[test]
fn kernel_warps_reproduce_integer_translations_and_skip_fails() {
    let (sw, sh) = (9usize, 8usize);
    let src_bytes = pattern(sw, sh, 1);
    let src = packed_frame(sw, sh, 1, &src_bytes);
    for interpolation in [Interpolation::Cubic, Interpolation::Lanczos3] {
        let mut dst = blank_frame(sw, sh, 1);
        FrameWarper::new()
            .warp_affine(WarpAffineArgs {
                src: (&src).into(),
                dst: &mut dst,
                dst_to_src: AffineTransform::IDENTITY,
                interpolation,
                border: BorderMode::Clamp,
            })
            .expect("identity warp");
        assert_eq!(visible_plane_bytes(&dst, sw, sh), src_bytes);

        let mut dst = blank_frame(sw, sh, 1);
        let err = FrameWarper::new()
            .warp_affine(WarpAffineArgs {
                src: (&src).into(),
                dst: &mut dst,
                dst_to_src: AffineTransform::new([[1.0, 0.0, 0.5], [0.0, 1.0, 0.0]]),
                interpolation,
                border: BorderMode::Skip,
            })
            .expect_err("taps past the edge are skipped");
        assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
    }
}

/// The vector-layer route against the scalar sampler, bit for bit: one,
/// three and four channels, rotated and scaled maps that cross the source edges (so batches
/// break around border pixels), destination widths around every register
/// and batch tail, every border mode.
#[test]
fn kernel_remap_lanes_match_the_scalar_sampler_exactly() {
    use daedalus_accel::Backend;
    let mut pairs = Vec::new();
    for op in [
        "eidos.geometry.remap_cubic",
        "eidos.geometry.remap_lanczos3",
        "eidos.geometry.warp_affine_cubic",
        "eidos.geometry.warp_affine_lanczos3",
        "eidos.geometry.warp_perspective_cubic",
        "eidos.geometry.warp_perspective_lanczos3",
    ] {
        for backend in [
            Backend::Neon32,
            Backend::Neon64,
            Backend::Rvv,
            Backend::X86Avx2,
            Backend::X86Sse2,
        ] {
            pairs.push((op, backend));
        }
    }
    crate::accel::conform_all(&pairs, || {
        let (sw, sh) = (61usize, 37usize);
        for bpp in [1usize, 3, 4] {
            let src_bytes = pattern(sw, sh, bpp);
            let src = packed_frame(sw, sh, bpp, &src_bytes);
            let rows = src.visible_rows(0).expect("source rows");
            for interpolation in [Interpolation::Cubic, Interpolation::Lanczos3] {
                let kernel =
                    crate::interp_weights::SeparableKernel::from_interpolation(interpolation)
                        .expect("separable kernel");
                for dw in (1..=20).chain([63, 64, 65, 129, 200]) {
                    // Rows 0-2 rotate and scale; row 3 puts the fractions on and
                    // next to the integers, where a Lanczos3 tap sits on (or
                    // within 1e-8 of) zero and the lanes hand the pixel to the
                    // scalar weights.
                    let dh = 4usize;
                    let (angle, scale) = (0.3 + dw as f32 * 0.01, 0.31 + (dw % 7) as f32 * 0.05);
                    let (sin, cos) = angle.sin_cos();
                    const NEAR_INTEGER: [f32; 11] = [
                        0.0,
                        1e-12,
                        1e-10,
                        1e-9,
                        5e-9,
                        1e-8,
                        2e-8,
                        0.5,
                        0.999_999_9,
                        0.999_999_94,
                        0.75,
                    ];
                    let map = (0..dh)
                        .flat_map(|y| {
                            (0..dw).map(move |x| {
                                if y == 3 {
                                    let n = NEAR_INTEGER.len();
                                    return PointF {
                                        x: 20.0 + (x % 7) as f32 + NEAR_INTEGER[x % n],
                                        y: 15.0 + NEAR_INTEGER[(x / 2 + 3) % n],
                                    };
                                }
                                let (u, v) = (x as f32 - dw as f32 * 0.4, y as f32 * 7.0 - 7.0);
                                PointF {
                                    x: 30.0 + scale * (cos * u - sin * v) + 0.37,
                                    y: 18.0 + scale * (sin * u + cos * v) - 0.21,
                                }
                            })
                        })
                        .collect::<Vec<_>>();
                    for border in BORDERS {
                        let mut dst = blank_frame(dw, dh, bpp);
                        Remapper::new()
                            .apply(RemapArgs {
                                src: (&src).into(),
                                dst: &mut dst,
                                map: &map,
                                interpolation,
                                border,
                            })
                            .expect("remap");
                        let actual = visible_plane_bytes(&dst, dw * bpp, dh);
                        for (i, point) in map.iter().enumerate() {
                            let expected = crate::warp::sample_kernel_scalar(
                                rows.slice(),
                                sw,
                                sh,
                                bpp,
                                border,
                                *point,
                                kernel,
                            )
                            .expect("scalar sample");
                            assert_eq!(
                                actual[i * bpp..i * bpp + bpp],
                                expected[..bpp],
                                "{interpolation:?} bpp={bpp} {border:?} dw={dw} pixel {i} at {point:?}"
                            );
                        }
                    }
                }
            }
        }
    });
}
