//! Tile adjustments against their per-tile scalar definitions.

use super::*;

fn frame_of(width: usize, height: usize, seed: usize) -> (LumaFrame, Vec<Vec<u8>>) {
    let size = FixtureSize {
        width: width as u32,
        height: height as u32,
    };
    let mut frame = FrameFixture::new(size)
        .stride_padding(5)
        .build()
        .expect("frame");
    let mut luma = vec![vec![0u8; width]; height];
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..width].iter_mut().enumerate() {
                // Tiles alternate between flat, narrow and full-range content.
                *value = match (x / 7 + y / 5 + seed) % 4 {
                    0 => 90,
                    1 => 100 + ((x * 3 + y) % 9) as u8,
                    _ => (x * 37 + y * 101 + seed * 11) as u8,
                };
                luma[y][x] = *value;
            }
        });
    (LumaFrame::from_frame_unchecked(frame), luma)
}

fn rows_of(frame: &LumaFrame, width: usize) -> Vec<Vec<u8>> {
    let rows = frame.as_frame().visible_rows(0).expect("rows");
    (0..rows.len())
        .map(|y| rows.row(y).expect("row").data()[..width].to_vec())
        .collect()
}

/// Maps every tile of `luma` through `map(tile pixels)(value)`.
fn per_tile(
    luma: &[Vec<u8>],
    (tile_width, tile_height): (usize, usize),
    map: impl Fn(&[u8]) -> Box<dyn Fn(u8) -> u8>,
) -> Vec<Vec<u8>> {
    let mut out = luma.to_vec();
    let (height, width) = (luma.len(), luma[0].len());
    for y0 in (0..height).step_by(tile_height) {
        for x0 in (0..width).step_by(tile_width) {
            let (y1, x1) = ((y0 + tile_height).min(height), (x0 + tile_width).min(width));
            let pixels: Vec<u8> = (y0..y1)
                .flat_map(|y| luma[y][x0..x1].iter().copied())
                .collect();
            let f = map(&pixels);
            for row in &mut out[y0..y1] {
                for value in &mut row[x0..x1] {
                    *value = f(*value);
                }
            }
        }
    }
    out
}

fn moments(pixels: &[u8]) -> (u64, u64, usize) {
    let sum = pixels.iter().map(|&v| u64::from(v)).sum();
    let squares = pixels.iter().map(|&v| u64::from(v) * u64::from(v)).sum();
    (sum, squares, pixels.len())
}

const TILES: [(usize, usize); 6] = [(1, 1), (3, 2), (16, 5), (32, 32), (33, 7), (100, 100)];

fn sizes() -> impl Iterator<Item = (usize, usize)> {
    (1..70).map(|w| (w, 1 + w % 13)).chain([(257, 40)])
}

#[test]
fn tile_normalizers_match_their_per_tile_formulas() {
    let config = |(w, h): (usize, usize)| TileMeanStddevNormalizeConfig {
        tile_width: w as u32,
        tile_height: h as u32,
        target_mean: 128,
        target_stddev: 48,
        min_stddev: 4,
    };
    for (width, height) in sizes() {
        for tile in TILES {
            let (mut frame, luma) = frame_of(width, height, tile.0);
            TileMeanStddevNormalize::new(config(tile))
                .apply(LumaInPlaceArgs { frame: &mut frame })
                .expect("f32");
            let expected = per_tile(&luma, tile, |pixels| {
                let (sum, squares, count) = moments(pixels);
                let count = count as f32;
                let mean = sum as f32 / count;
                let variance = (squares as f32 / count) - mean * mean;
                let scale = 48.0 / variance.max(0.0).sqrt().max(4.0);
                Box::new(move |v| {
                    (((v as f32 - mean) * scale) + 128.0)
                        .round()
                        .clamp(0.0, 255.0) as u8
                })
            });
            assert_eq!(
                rows_of(&frame, width),
                expected,
                "f32 {width}x{height} {tile:?}"
            );

            let (mut frame, luma) = frame_of(width, height, tile.1);
            TileMeanStddevFixedPointNormalize::new(config(tile))
                .apply(LumaInPlaceArgs { frame: &mut frame })
                .expect("fixed point");
            let expected = per_tile(&luma, tile, |pixels| {
                let (sum, squares, count) = moments(pixels);
                let count = count as f64;
                let mean = sum as f64 / count;
                let variance = ((squares as f64 / count) - mean * mean).max(0.0);
                let stddev = variance.sqrt().max(4.0);
                let scale = ((48.0 / stddev) * 65_536.0).round() as i64;
                let offset = ((128.0 * 65_536.0) - mean * scale as f64).round() as i64;
                Box::new(move |v| {
                    ((i64::from(v) * scale + offset + 32_768) >> 16).clamp(0, 255) as u8
                })
            });
            assert_eq!(
                rows_of(&frame, width),
                expected,
                "q16 {width}x{height} {tile:?}"
            );
        }
    }
}

#[test]
fn tile_gain_and_percentile_maps_match_their_per_tile_formulas() {
    for (width, height) in sizes() {
        for tile in TILES {
            let (mut frame, luma) = frame_of(width, height, tile.0 + 1);
            TileMeanGainMapCorrection::new(TileMeanGainMapConfig {
                tile_width: tile.0 as u32,
                tile_height: tile.1 as u32,
                target_mean: 128,
                min_mean: 8,
                max_gain_milli: 4000,
            })
            .apply(LumaInPlaceArgs { frame: &mut frame })
            .expect("gain map");
            let expected = per_tile(&luma, tile, |pixels| {
                let (sum, _, count) = moments(pixels);
                let count = count as u64;
                let mean = ((sum + count / 2) / count).max(8);
                let gain = (128_000 / mean).min(4000) as u32;
                Box::new(move |v| ((u32::from(v) * gain + 500) / 1000).min(255) as u8)
            });
            assert_eq!(
                rows_of(&frame, width),
                expected,
                "gain {width}x{height} {tile:?}"
            );

            let (mut frame, luma) = frame_of(width, height, tile.1 + 2);
            TilePercentileContrastStretch::new(TilePercentileContrastConfig {
                tile_width: tile.0 as u32,
                tile_height: tile.1 as u32,
                low_percentile_milli: 20,
                high_percentile_milli: 980,
            })
            .apply(LumaInPlaceArgs { frame: &mut frame })
            .expect("percentile");
            let expected = per_tile(&luma, tile, |pixels| {
                let mut sorted = pixels.to_vec();
                sorted.sort_unstable();
                let rank = |milli: usize| sorted[(sorted.len() - 1) * milli / 1000];
                let (low, high) = (i32::from(rank(20)), i32::from(rank(980)));
                Box::new(move |v| {
                    if low >= high {
                        return v;
                    }
                    let range = high - low;
                    (((i32::from(v) - low) * 255 + range / 2) / range).clamp(0, 255) as u8
                })
            });
            assert_eq!(
                rows_of(&frame, width),
                expected,
                "percentile {width}x{height} {tile:?}"
            );
        }
    }
}
