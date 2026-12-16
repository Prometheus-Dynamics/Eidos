use super::scalar::{normalize_tile, prop_cutoff_u8, ravg_u8};
use super::*;
use crate::types::RowRun;
use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FrameLease, FramePool, MediaFormat,
    Resolution, packed_layouts,
};

fn make_grey(w: usize, h: usize, data: &[u8]) -> FrameLease {
    let format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(w as u32, h as u32).unwrap(),
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let layouts = packed_layouts(FourCc::GREY, w as u32, h as u32, None, None).unwrap();
    let pool = FramePool::host(1, BufferSize::new(w * h, 0)).unwrap();
    let mut frame = pool
        .acquire(FrameEntry::new(0, 0, format, layouts))
        .unwrap();
    frame.write().unwrap().plane(0).unwrap().data[..w * h].copy_from_slice(data);
    frame
}

#[test]
fn fused_box2_matches_downscaled_luma_bit_for_bit() {
    let mut seed = 0x1234_5678u32;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 24) as u8
    };
    for (w, h) in [(136, 98), (320, 240), (194, 130)] {
        let mut pixels = vec![0u8; w * h];
        for y in 0..h {
            for x in 0..w {
                pixels[y * w + x] = if x < w / 3 {
                    120 + (next() & 3)
                } else if ((x / 16) ^ (y / 16)) & 1 == 0 {
                    30 + (next() & 15)
                } else {
                    210 + (next() & 15)
                };
            }
        }
        let src = make_grey(w, h, &pixels);
        let half = eidos_frame::pyramid::box_downscale_luma(&src, 1).unwrap();
        for tile in [2usize, 4, 8] {
            for mode in [
                TileCutoffMode::Extrema {
                    frac_16: 6,
                    bias: -2,
                },
                TileCutoffMode::GaussianMean { offset: 7 },
                TileCutoffMode::GaussianMean { offset: 5 },
                TileCutoffMode::AdaptiveMean {
                    offset: 7,
                    range_shift: 3,
                },
            ] {
                let cfg = TileExtremaConfig {
                    tile,
                    min_contrast: 12,
                    mode,
                };
                let mut a = TileExtremaThreshold::new(cfg);
                let mut b = TileExtremaThreshold::new(cfg);
                let mut c = TileExtremaThreshold::new(cfg);
                let mut runs_a = CompactRunImage::default();
                let mut runs_b = CompactRunImage::default();
                let mut runs_c = CompactRunImage::default();
                a.apply_compact_runs(&half, &mut runs_a, ThresholdPolarity::BinaryInv)
                    .unwrap();
                b.apply_box_downscaled_compact_runs_with_executor(
                    &src,
                    1,
                    false,
                    &mut runs_b,
                    ThresholdPolarity::BinaryInv,
                    &eidos_core::InlineExecutor,
                )
                .unwrap();
                assert_eq!(runs_a, runs_b, "w={w} h={h} tile={tile} mode={mode:?}");

                struct SplitBandExec(usize);
                impl eidos_core::BandExecutor for SplitBandExec {
                    fn worker_count(&self) -> usize {
                        self.0
                    }
                    fn run_bands<F>(&self, total: usize, f: F)
                    where
                        F: Fn(usize, core::ops::Range<usize>) + Sync,
                    {
                        let bands = self.0.min(total).max(1);
                        for b in 0..bands {
                            let s = (b * total) / bands;
                            let e = ((b + 1) * total) / bands;
                            f(b, s..e);
                        }
                    }
                    fn run_bands_mut<F>(
                        &self,
                        total: usize,
                        dst_stride: usize,
                        dst: &mut [u8],
                        f: F,
                    ) where
                        F: Fn(usize, core::ops::Range<usize>, &mut [u8]) + Sync,
                    {
                        let bands = self.0.min(total).max(1);
                        let mut rest = dst;
                        let mut start = 0usize;
                        for b in 0..bands {
                            let end = ((b + 1) * total) / bands;
                            let bytes = (end - start) * dst_stride;
                            let (chunk, tail) = rest.split_at_mut(bytes);
                            f(b, start..end, chunk);
                            rest = tail;
                            start = end;
                        }
                    }
                }
                c.apply_box_downscaled_compact_runs_with_executor(
                    &src,
                    1,
                    false,
                    &mut runs_c,
                    ThresholdPolarity::BinaryInv,
                    &SplitBandExec(4),
                )
                .unwrap();
                assert_eq!(
                    (
                        runs_b.width(),
                        runs_b.height(),
                        runs_b.runs(),
                        runs_b.row_offsets(),
                    ),
                    (
                        runs_c.width(),
                        runs_c.height(),
                        runs_c.runs(),
                        runs_c.row_offsets(),
                    ),
                    "4-band parity mismatch w={w} h={h} tile={tile} mode={mode:?}"
                );
            }
        }
    }
}

#[test]
fn empty_uniform_frame_produces_zero_runs() {
    let pixels = vec![128u8; 320 * 240];
    let src = make_grey(320, 240, &pixels);
    let mut t = TileExtremaThreshold::new(TileExtremaConfig::default());
    let mut runs = CompactRunImage::default();
    t.apply_box_downscaled_compact_runs_with_executor(
        &src,
        1,
        false,
        &mut runs,
        ThresholdPolarity::BinaryInv,
        &eidos_core::InlineExecutor,
    )
    .unwrap();
    assert!(runs.runs().is_empty());
}

fn scalar_reference_runs(
    pixels: &[u8],
    w: usize,
    h: usize,
    cfg: TileExtremaConfig,
    polarity: ThresholdPolarity,
) -> CompactRunImage {
    let tile = normalize_tile(cfg.tile);
    let tw = w.div_ceil(tile);
    let th = h.div_ceil(tile);
    let need_mean = !matches!(cfg.mode, TileCutoffMode::Extrema { .. });
    let mut raw_min = vec![0u8; tw * th];
    let mut raw_max = vec![0u8; tw * th];
    let mut raw_mean = vec![0u8; tw * th];
    for ty in 0..th {
        let y0 = ty * tile;
        let y1 = (y0 + tile).min(h);
        for tx in 0..tw {
            let x0 = tx * tile;
            let x1 = (x0 + tile).min(w);
            let mut mn = u8::MAX;
            let mut mx = 0u8;
            let mut sum = 0u32;
            for y in y0..y1 {
                for x in x0..x1 {
                    let px = pixels[y * w + x];
                    mn = mn.min(px);
                    mx = mx.max(px);
                    sum += u32::from(px);
                }
            }
            raw_min[ty * tw + tx] = mn;
            raw_max[ty * tw + tx] = mx;
            if need_mean {
                let cnt = ((x1 - x0) * (y1 - y0)) as u32;
                raw_mean[ty * tw + tx] = ((sum + (cnt >> 1)) / cnt.max(1)) as u8;
            }
        }
    }
    let mut h_min = vec![0u8; tw * th];
    let mut h_max = vec![0u8; tw * th];
    let mut h_mean = vec![0u8; tw * th];
    for ty in 0..th {
        let off = ty * tw;
        for tx in 0..tw {
            let l = tx.saturating_sub(1);
            let r = (tx + 1).min(tw - 1);
            h_min[off + tx] = raw_min[off + l]
                .min(raw_min[off + tx])
                .min(raw_min[off + r]);
            h_max[off + tx] = raw_max[off + l]
                .max(raw_max[off + tx])
                .max(raw_max[off + r]);
            if need_mean {
                h_mean[off + tx] = ravg_u8(
                    ravg_u8(raw_mean[off + l], raw_mean[off + r]),
                    raw_mean[off + tx],
                );
            }
        }
    }
    let min_c = cfg.min_contrast.max(1);
    let invert = polarity == ThresholdPolarity::BinaryInv;
    let mut dst = CompactRunImage::default();
    dst.reset_dimensions(w as u32, h as u32).unwrap();
    let mut cut = vec![0u8; tw];
    for ty in 0..th {
        let ta = ty.saturating_sub(1) * tw;
        let tb = ty * tw;
        let tc = (ty + 1).min(th - 1) * tw;
        for tx in 0..tw {
            let nmin = h_min[ta + tx].min(h_min[tb + tx]).min(h_min[tc + tx]);
            let nmax = h_max[ta + tx].max(h_max[tb + tx]).max(h_max[tc + tx]);
            let range = nmax.wrapping_sub(nmin);
            cut[tx] = if range >= min_c {
                match cfg.mode {
                    TileCutoffMode::GaussianMean { offset } => {
                        let bg =
                            ravg_u8(ravg_u8(h_mean[ta + tx], h_mean[tc + tx]), h_mean[tb + tx]);
                        if bg >= offset {
                            bg.saturating_sub(offset).saturating_add(1)
                        } else {
                            0
                        }
                    }
                    TileCutoffMode::AdaptiveMean {
                        offset,
                        range_shift,
                    } => {
                        let bg =
                            ravg_u8(ravg_u8(h_mean[ta + tx], h_mean[tc + tx]), h_mean[tb + tx]);
                        let eff_off = offset.min(bg >> range_shift.min(7));
                        if bg >= eff_off {
                            bg.saturating_sub(eff_off).saturating_add(1)
                        } else {
                            0
                        }
                    }
                    TileCutoffMode::HybridMeanMid {
                        offset,
                        range_shift,
                    } => {
                        let mid = ravg_u8(nmin, nmax);
                        let bg =
                            ravg_u8(ravg_u8(h_mean[ta + tx], h_mean[tc + tx]), h_mean[tb + tx]);
                        let base = ravg_u8(mid, bg);
                        let eff_off = offset.min(range >> range_shift.min(7));
                        if base >= eff_off {
                            base.saturating_sub(eff_off).saturating_add(1)
                        } else {
                            0
                        }
                    }
                    TileCutoffMode::Extrema { frac_16, bias } => {
                        let base = prop_cutoff_u8(nmin, nmax, frac_16);
                        if bias > 0 {
                            base.saturating_add(bias as u8)
                        } else if bias < 0 {
                            base.saturating_sub(bias.unsigned_abs()).max(1)
                        } else {
                            base.max(1)
                        }
                    }
                }
            } else {
                0
            };
        }
        let y0 = ty * tile;
        let y1 = (y0 + tile).min(h);
        for y in y0..y1 {
            dst.begin_row(y);
            let row = &pixels[y * w..(y + 1) * w];
            let mut start = usize::MAX;
            for (x, &px) in row.iter().enumerate() {
                let c = cut[x / tile];
                let fg = c != 0 && if invert { px < c } else { px >= c };
                if fg {
                    if start == usize::MAX {
                        start = x;
                    }
                } else if start != usize::MAX {
                    dst.push_run_reserved(RowRun {
                        start_x: start as u16,
                        end_x: x as u16,
                    });
                    start = usize::MAX;
                }
            }
            if start != usize::MAX {
                dst.push_run_reserved(RowRun {
                    start_x: start as u16,
                    end_x: w as u16,
                });
            }
            dst.end_row(y);
        }
    }
    dst.finish_rows();
    dst
}

#[test]
fn tile_extrema_active_backend_matches_scalar_reference_bit_for_bit() {
    let mut seed = 0x9E37_79B9u32;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 24) as u8
    };
    for (w, h) in [(37usize, 29usize), (64, 48), (131, 67), (160, 82)] {
        let mut pixels = vec![120u8; w * h];
        for y in 0..h {
            for x in 0..w {
                pixels[y * w + x] = if y < h / 4 {
                    // Flat top band exercises zero-block / flat-band skip.
                    128
                } else if y < h / 2 && x < w / 2 {
                    // Sparse dark square inside bright border.
                    if (x % 23) < 10 && (y % 19) < 9 {
                        22 + (next() & 7)
                    } else {
                        215 + (next() & 7)
                    }
                } else if x >= (w * 3) / 4 {
                    // Low-intensity region to exercise saturation & `bg < offset`.
                    next() & 15
                } else {
                    next()
                };
            }
        }
        let src = make_grey(w, h, &pixels);
        for tile in [2usize, 4, 8] {
            for mode in [
                TileCutoffMode::GaussianMean { offset: 7 },
                TileCutoffMode::AdaptiveMean {
                    offset: 7,
                    range_shift: 3,
                },
                TileCutoffMode::HybridMeanMid {
                    offset: 6,
                    range_shift: 2,
                },
                TileCutoffMode::Extrema {
                    frac_16: 6,
                    bias: -2,
                },
                TileCutoffMode::Extrema {
                    frac_16: 8,
                    bias: 3,
                },
            ] {
                let cfg = TileExtremaConfig {
                    tile,
                    min_contrast: 12,
                    mode,
                };
                for polarity in [ThresholdPolarity::BinaryInv, ThresholdPolarity::Binary] {
                    let want = scalar_reference_runs(&pixels, w, h, cfg, polarity);
                    let mut op = TileExtremaThreshold::new(cfg);
                    let mut got = CompactRunImage::default();
                    op.apply_compact_runs(&src, &mut got, polarity).unwrap();
                    assert_eq!(
                        (got.width(), got.height(), got.runs(), got.row_offsets()),
                        (want.width(), want.height(), want.runs(), want.row_offsets()),
                        "SIMD vs scalar mismatch w={w} h={h} tile={tile} mode={mode:?} pol={polarity:?}"
                    );
                }
            }
        }
    }
}
