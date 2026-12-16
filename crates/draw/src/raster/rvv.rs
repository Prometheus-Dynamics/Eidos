//! The plain one-pixel strokes on riscv64: the Bresenham lines (marker
//! edges, flow arrows) and the rectangle outlines (component bounds), on
//! packed and luma targets, in RVV 1.0 lanes (opt-in `rvv` feature; the
//! asm is `eidos_frame::rvv::paint_run`, this crate has no unsafe code).
//! Written, untested on board.
//!
//! The scalar strokes write one pixel per row pass (`draw_point`). Here the
//! same Bresenham walk collects each row's contiguous run of stroke pixels
//! and writes the run in one pass, as a vector strip: the channels
//! deinterleave (`vlseg3e8` / `vlseg4e8`), each takes the scalar per-pixel
//! colour rule (`write_pixel`, `write_luma_pixel`): the colour, the
//! source-over blend `(s * a + d * (255 - a) + 127) / 255` with alpha 255, or
//! the saturating add of `(s * a + 127) / 255` with alpha 255, the division
//! by 255 as `(x + (x >> 8) + 1) >> 8`, exact for every `x <= 255 * 255 +
//! 127`; and interleave back. A stroke never writes a pixel twice, so every
//! pixel is the scalar one. A target with a row shorter than the frame (the
//! scalar error paths) stays scalar.

use super::{DrawRows, EidosResult, PointI, RectI, Rgba8};
use crate::BlendMode;
use eidos_frame::PackedChannels;

/// Per-strip work: set every channel, blend it, or add to it.
const SET: usize = 0;
const BLEND: usize = 1;
const ADD: usize = 2;

/// One stroke colour in a target's byte layout.
#[derive(Clone, Copy)]
pub(crate) struct Paint {
    bpp: usize,
    mode: usize,
    /// Per byte-order channel: the value (`SET`), `s * a + 127` (`BLEND`)
    /// or `(s * a + 127) / 255` (`ADD`).
    k: [usize; 3],
    inv: usize,
    alpha: usize,
}

impl Paint {
    /// The paint of `color` under `blend` on `channels` (`None`: luma).
    pub(crate) fn new(channels: Option<PackedChannels>, color: Rgba8, blend: BlendMode) -> Self {
        let a = usize::from(color.a);
        let (bpp, values, mode) = match channels {
            None => {
                // `rgba_luma`; luma replace is the source-over blend.
                let luma = (usize::from(color.r) * 77
                    + usize::from(color.g) * 150
                    + usize::from(color.b) * 29
                    + 128)
                    >> 8;
                let mode = if blend == BlendMode::Additive {
                    ADD
                } else {
                    BLEND
                };
                (1, [luma, 0, 0], mode)
            }
            Some(channels) => {
                let (r, g, b) = (
                    usize::from(color.r),
                    usize::from(color.g),
                    usize::from(color.b),
                );
                let values = match channels {
                    PackedChannels::Rgb | PackedChannels::Rgba => [r, g, b],
                    PackedChannels::Bgr | PackedChannels::Bgra => [b, g, r],
                };
                let mode = match blend {
                    BlendMode::Replace => SET,
                    BlendMode::SourceOver => BLEND,
                    BlendMode::Additive => ADD,
                };
                (channels.bytes_per_pixel(), values, mode)
            }
        };
        let k = values.map(|s| match mode {
            SET => s,
            BLEND => s * a + 127,
            _ => (s * a + 127) / 255,
        });
        let alpha = if mode == SET { a } else { 255 };
        Self {
            bpp,
            mode,
            k,
            inv: 255 - a,
            alpha,
        }
    }
}

/// Every row the stroke can touch holds `width` pixels; `false` without V
/// or for a short row (the scalar path reports it).
fn ready(rows: &mut DrawRows<'_>, bpp: usize, width: i32, height: i32) -> bool {
    if !eidos_frame::rvv::available() || width <= 0 || height <= 0 {
        return false;
    }
    let need = width as usize * bpp;
    let mut fits = true;
    rows.for_each_row_mut(|y, mut row| {
        if y < height as usize && row.data().len() < need {
            fits = false;
        }
    });
    fits
}

/// Writes pixels `x0..=x1` of row `y`, clipped to the frame.
fn run(rows: &mut DrawRows<'_>, paint: Paint, width: i32, height: i32, y: i32, x0: i32, x1: i32) {
    let (lo, hi) = (x0.min(x1).max(0), x0.max(x1).min(width - 1));
    if y < 0 || y >= height || lo > hi {
        return;
    }
    let (y, lo, n) = (y as usize, lo as usize, (hi - lo + 1) as usize);
    rows.for_each_row_mut(|index, mut row| {
        if index == y {
            paint_pixels(
                &mut row.data()[lo * paint.bpp..(lo + n) * paint.bpp],
                paint,
                n,
            );
        }
    });
    rows.record(eidos_core::CvBackendKind::Rvv, n as u64);
}

/// `draw_line` / `draw_luma_line` for a plain stroke; `Ok(false)` leaves it
/// to the scalar walk.
#[allow(clippy::too_many_arguments)]
pub(crate) fn line(
    rows: &mut DrawRows<'_>,
    channels: Option<PackedChannels>,
    width: i32,
    height: i32,
    start: PointI,
    end: PointI,
    color: Rgba8,
    blend: BlendMode,
) -> EidosResult<bool> {
    let paint = Paint::new(channels, color, blend);
    if !ready(rows, paint.bpp, width, height) {
        return Ok(false);
    }
    // The scalar walk, flushing each row's run.
    let (mut x0, mut y0, x1, y1) = (start.x, start.y, end.x, end.y);
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    let mut first = x0;
    loop {
        if x0 == x1 && y0 == y1 {
            run(rows, paint, width, height, y0, first, x0);
            return Ok(true);
        }
        let e2 = err.saturating_mul(2);
        let last = x0;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            run(rows, paint, width, height, y0, first, last);
            y0 += sy;
            first = x0;
        }
    }
}

/// The plain `draw_rect` outline on packed rows; `Ok(false)` leaves it to
/// the scalar points.
pub(crate) fn rect_outline(
    rows: &mut DrawRows<'_>,
    channels: PackedChannels,
    width: i32,
    height: i32,
    rect: RectI,
    color: Rgba8,
    blend: BlendMode,
) -> EidosResult<bool> {
    let paint = Paint::new(Some(channels), color, blend);
    if !ready(rows, paint.bpp, width, height) {
        return Ok(false);
    }
    let x0 = rect.x;
    let y0 = rect.y;
    let x1 = rect.x.saturating_add(rect.width as i32).saturating_sub(1);
    let y1 = rect.y.saturating_add(rect.height as i32).saturating_sub(1);
    run(rows, paint, width, height, y0, x0, x1);
    if y1 != y0 {
        run(rows, paint, width, height, y1, x0, x1);
    }
    // The sides, both in one pass.
    let (top, bottom) = (y0.saturating_add(1), y1);
    let side = |x: i32| (0..width).contains(&x).then_some(x as usize);
    let (left, right) = (side(x0), if x1 != x0 { side(x1) } else { None });
    if top < bottom && (left.is_some() || right.is_some()) {
        let bpp = paint.bpp;
        rows.for_each_row_mut(|y, mut row| {
            let y = y as i64;
            if y < i64::from(top) || y >= i64::from(bottom) || y >= i64::from(height) {
                return;
            }
            for x in [left, right].into_iter().flatten() {
                paint_pixels(&mut row.data()[x * bpp..(x + 1) * bpp], paint, 1);
            }
        });
    }
    Ok(true)
}

/// Paints the `n` pixels of `pixels` (`n * bpp` bytes).
fn paint_pixels(pixels: &mut [u8], paint: Paint, n: usize) {
    let painted = eidos_frame::rvv::paint_run(
        pixels,
        n,
        paint.bpp,
        paint.mode,
        paint.k,
        paint.inv,
        paint.alpha,
    );
    assert!(painted, "V is present (`ready`)");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitive::draw_luma_point;
    use crate::raster::draw_point;
    use crate::{DrawConfig, pixels::DrawRows};
    use eidos_core::FrameLease;
    use eidos_core::FrameLeaseCompat as _;
    use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};
    use std::vec::Vec;

    /// The lane says whether V is present (`RVV_EXPECT_V`).
    #[test]
    fn lane_v_state_is_the_expected_one() {
        let Ok(expect) = std::env::var("RVV_EXPECT_V") else {
            return;
        };
        assert_eq!(eidos_frame::rvv::available(), expect == "1");
    }

    const FORMATS: [(FixtureFormat, Option<PackedChannels>); 5] = [
        (FixtureFormat::Rgb3, Some(PackedChannels::Rgb)),
        (FixtureFormat::Bgr3, Some(PackedChannels::Bgr)),
        (FixtureFormat::Rgba, Some(PackedChannels::Rgba)),
        (FixtureFormat::Bgra, Some(PackedChannels::Bgra)),
        (FixtureFormat::Grey, None),
    ];

    fn frame(format: FixtureFormat, width: u32, height: u32, seed: u32) -> FrameLease {
        FrameFixture::new(FixtureSize { width, height })
            .format(format)
            .deterministic_noise(seed, 0, 255)
            .build()
            .expect("frame")
    }

    fn bytes(frame: &FrameLease) -> Vec<Vec<u8>> {
        frame.planes().iter().map(|p| p.data().to_vec()).collect()
    }

    fn point(
        rows: &mut DrawRows<'_>,
        channels: Option<PackedChannels>,
        w: i32,
        h: i32,
        p: PointI,
        color: Rgba8,
        config: DrawConfig,
    ) {
        match channels {
            Some(c) => draw_point(rows, c, w, h, p, color, config).expect("point"),
            None => draw_luma_point(rows, w, h, p, color, config).expect("point"),
        }
    }

    /// The scalar `draw_line` walk (the shared one dispatches here in an rvv
    /// build), one `draw_point` per pixel.
    #[allow(clippy::too_many_arguments)]
    fn scalar_line(
        rows: &mut DrawRows<'_>,
        channels: Option<PackedChannels>,
        w: i32,
        h: i32,
        start: PointI,
        end: PointI,
        color: Rgba8,
        config: DrawConfig,
    ) {
        let (mut x0, mut y0, x1, y1) = (start.x, start.y, end.x, end.y);
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            point(rows, channels, w, h, PointI { x: x0, y: y0 }, color, config);
            if x0 == x1 && y0 == y1 {
                return;
            }
            let e2 = err.saturating_mul(2);
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }

    /// The scalar plain `draw_rect` outline.
    fn scalar_rect(
        rows: &mut DrawRows<'_>,
        channels: PackedChannels,
        w: i32,
        h: i32,
        rect: RectI,
        color: Rgba8,
        config: DrawConfig,
    ) {
        let c = Some(channels);
        let (x0, y0) = (rect.x, rect.y);
        let x1 = rect.x.saturating_add(rect.width as i32).saturating_sub(1);
        let y1 = rect.y.saturating_add(rect.height as i32).saturating_sub(1);
        for x in x0..=x1 {
            point(rows, c, w, h, PointI { x, y: y0 }, color, config);
            if y1 != y0 {
                point(rows, c, w, h, PointI { x, y: y1 }, color, config);
            }
        }
        for y in y0.saturating_add(1)..y1 {
            point(rows, c, w, h, PointI { x: x0, y }, color, config);
            if x1 != x0 {
                point(rows, c, w, h, PointI { x: x1, y }, color, config);
            }
        }
    }

    fn colors() -> [Rgba8; 5] {
        [
            Rgba8 {
                r: 255,
                g: 0,
                b: 0,
                a: 255,
            },
            Rgba8 {
                r: 12,
                g: 200,
                b: 99,
                a: 0,
            },
            Rgba8 {
                r: 77,
                g: 128,
                b: 250,
                a: 1,
            },
            Rgba8 {
                r: 201,
                g: 3,
                b: 140,
                a: 128,
            },
            Rgba8 {
                r: 255,
                g: 255,
                b: 255,
                a: 254,
            },
        ]
    }

    const BLENDS: [BlendMode; 3] = [
        BlendMode::Replace,
        BlendMode::SourceOver,
        BlendMode::Additive,
    ];

    #[test]
    fn rvv_strokes_match_scalar() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.draw.draw_component_labels",
                    daedalus_accel::Backend::Rvv,
                ),
                ("eidos.draw.draw_detections", daedalus_accel::Backend::Rvv),
                ("eidos.draw.draw_flow_vectors", daedalus_accel::Backend::Rvv),
            ],
            || {
                if !eidos_frame::rvv::available() {
                    return;
                }
                // 300 wide: runs up to the frame width, past m1 strips at VLEN 512.
                let (w, h) = (300i32, 23i32);
                let mut ends: Vec<(PointI, PointI)> = Vec::new();
                // Every run length 0..=70 plus odd ones, flat and shallow.
                for len in (0..=70).chain([95, 127, 128, 129, 257, 299]) {
                    ends.push((PointI { x: 3, y: 4 }, PointI { x: 3 + len, y: 5 }));
                    ends.push((PointI { x: 2 + len, y: 20 }, PointI { x: 1, y: 2 }));
                }
                // Steep, diagonal, single points, and clipped on every side.
                ends.extend([
                    (PointI { x: 5, y: 0 }, PointI { x: 9, y: 22 }),
                    (PointI { x: 40, y: 40 }, PointI { x: 18, y: -18 }),
                    (PointI { x: 7, y: 7 }, PointI { x: 7, y: 7 }),
                    (PointI { x: -50, y: -3 }, PointI { x: 350, y: 30 }),
                    (PointI { x: 310, y: 2 }, PointI { x: -20, y: 9 }),
                    (PointI { x: -5, y: 11 }, PointI { x: -1, y: 15 }),
                ]);
                let rects = [
                    RectI {
                        x: 1,
                        y: 1,
                        width: 3,
                        height: 3,
                    },
                    RectI {
                        x: 0,
                        y: 0,
                        width: 300,
                        height: 23,
                    },
                    RectI {
                        x: -4,
                        y: -2,
                        width: 77,
                        height: 9,
                    },
                    RectI {
                        x: 290,
                        y: 20,
                        width: 40,
                        height: 9,
                    },
                    RectI {
                        x: 5,
                        y: 5,
                        width: 1,
                        height: 1,
                    },
                    RectI {
                        x: 5,
                        y: 5,
                        width: 1,
                        height: 9,
                    },
                    RectI {
                        x: 5,
                        y: 5,
                        width: 129,
                        height: 2,
                    },
                    RectI {
                        x: 9,
                        y: 3,
                        width: 0,
                        height: 4,
                    },
                ];
                for (index, (format, channels)) in FORMATS.into_iter().enumerate() {
                    for color in colors() {
                        for blend in BLENDS {
                            let config = DrawConfig {
                                blend,
                                ..DrawConfig::default()
                            };
                            let mut want = frame(format, w as u32, h as u32, 9 + index as u32);
                            let mut got = frame(format, w as u32, h as u32, 9 + index as u32);
                            {
                                let mut want_rows =
                                    DrawRows::new(want.visible_rows_mut(0).expect("rows"));
                                let mut got_rows =
                                    DrawRows::new(got.visible_rows_mut(0).expect("rows"));
                                for &(start, end) in &ends {
                                    scalar_line(
                                        &mut want_rows,
                                        channels,
                                        w,
                                        h,
                                        start,
                                        end,
                                        color,
                                        config,
                                    );
                                    assert!(
                                        line(
                                            &mut got_rows,
                                            channels,
                                            w,
                                            h,
                                            start,
                                            end,
                                            color,
                                            blend
                                        )
                                        .expect("line")
                                    );
                                }
                                if let Some(c) = channels {
                                    for rect in rects {
                                        if rect.width == 0 || rect.height == 0 {
                                            continue;
                                        }
                                        scalar_rect(&mut want_rows, c, w, h, rect, color, config);
                                        assert!(
                                            rect_outline(
                                                &mut got_rows,
                                                c,
                                                w,
                                                h,
                                                rect,
                                                color,
                                                blend
                                            )
                                            .expect("rect")
                                        );
                                    }
                                }
                            }
                            assert!(
                                bytes(&got) == bytes(&want),
                                "{format:?} {color:?} {blend:?}"
                            );
                        }
                    }
                }
            },
        );
    }
}
