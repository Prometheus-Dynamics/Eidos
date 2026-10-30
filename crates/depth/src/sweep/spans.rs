//! Row spans: a set of pixels as, per row, ascending disjoint runs `[x0, x1)`.
//! The fine plane loop works on the spans of each plane's active pixels and
//! the pixels their census and box sums read, not on whole frames.

use alloc::vec::Vec;

/// Per row, the spans of a pixel set (see the module docs).
#[derive(Clone, Debug, Default)]
pub(crate) struct RowSpans {
    /// Row `y`'s spans are `spans[rows[y]..rows[y + 1]]`.
    rows: Vec<usize>,
    spans: Vec<(usize, usize)>,
}

impl RowSpans {
    /// Empties the set, to be filled row by row (`push` then `end_row`).
    pub(crate) fn clear(&mut self) {
        self.rows.clear();
        self.rows.push(0);
        self.spans.clear();
    }

    pub(crate) fn push(&mut self, span: (usize, usize)) {
        self.spans.push(span);
    }

    pub(crate) fn end_row(&mut self) {
        self.rows.push(self.spans.len());
    }

    pub(crate) fn row(&self, y: usize) -> &[(usize, usize)] {
        &self.spans[self.rows[y]..self.rows[y + 1]]
    }

    /// The pixels of the set.
    pub(crate) fn pixels(&self) -> usize {
        self.spans.iter().map(|&(a, b)| b - a).sum()
    }

    /// The spans of the tiles marked in `tile_on` (`tiles_x` across, `tile`
    /// pixels a side), one row at a time.
    pub(crate) fn set_tiles(
        &mut self,
        tile_on: &[bool],
        tiles_x: usize,
        tile: usize,
        width: usize,
        height: usize,
    ) {
        self.clear();
        for y in 0..height {
            let on = &tile_on[(y / tile) * tiles_x..][..tiles_x];
            let mut tx = 0;
            while tx < tiles_x {
                if !on[tx] {
                    tx += 1;
                    continue;
                }
                let first = tx;
                while tx < tiles_x && on[tx] {
                    tx += 1;
                }
                self.push((first * tile, (tx * tile).min(width)));
            }
            self.end_row();
        }
    }

    /// The pixels within `rows` rows and `cols` columns of `src`'s (the
    /// Chebyshev dilation), clipped to the frame; `scratch` is kept between
    /// calls.
    pub(crate) fn dilate_from(
        &mut self,
        src: &RowSpans,
        rows: usize,
        cols: usize,
        width: usize,
        height: usize,
        scratch: &mut Vec<(usize, usize)>,
    ) {
        self.clear();
        for y in 0..height {
            // A window whose entering row is the one that left holds the same
            // rows as the last: the same spans (tiles make this the rule).
            if y > rows && y + rows < height && src.row(y + rows) == src.row(y - rows - 1) {
                let last = self.rows[y - 1]..self.rows[y];
                self.spans.extend_from_within(last);
                self.end_row();
                continue;
            }
            scratch.clear();
            for yy in y.saturating_sub(rows)..=(y + rows).min(height - 1) {
                for &(a, b) in src.row(yy) {
                    scratch.push((a.saturating_sub(cols), (b + cols).min(width)));
                }
            }
            scratch.sort_unstable();
            let mut current: Option<(usize, usize)> = None;
            for &(a, b) in scratch.iter() {
                current = match current {
                    Some((ca, cb)) if a <= cb => Some((ca, cb.max(b))),
                    Some(c) => {
                        self.push(c);
                        Some((a, b))
                    }
                    None => Some((a, b)),
                };
            }
            if let Some(c) = current {
                self.push(c);
            }
            self.end_row();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_become_runs_per_row() {
        // 3 x 2 tiles of 4 pixels on a 10 x 7 frame: the last column and the
        // last row of tiles are clipped. Tile row 0 is on, off, off; tile row
        // 1 is off, on, on.
        let tile_on = [true, false, false, false, true, true];
        let mut spans = RowSpans::default();
        spans.set_tiles(&tile_on, 3, 4, 10, 7);
        assert_eq!(spans.row(0), &[(0, 4)][..]);
        assert_eq!(spans.row(3), &[(0, 4)][..]);
        assert_eq!(spans.row(4), &[(4, 10)][..]);
        assert_eq!(spans.row(6), &[(4, 10)][..]);
        assert_eq!(spans.pixels(), 4 * 4 + 3 * 6);
    }

    #[test]
    fn dilation_grows_merges_and_clips() {
        let mut src = RowSpans::default();
        src.clear();
        src.push((2, 3));
        src.end_row();
        src.push((6, 7));
        src.end_row();
        src.end_row();
        let mut out = RowSpans::default();
        let mut scratch = Vec::new();
        // One row up and down, two columns across: (2, 3) grows to (0, 5)
        // and (6, 7) to (4, 9), which overlap, so row 0 and row 1 hold one
        // span; row 2 sees only row 1's span.
        out.dilate_from(&src, 1, 2, 10, 3, &mut scratch);
        assert_eq!(out.row(0), &[(0, 9)][..]);
        assert_eq!(out.row(1), &[(0, 9)][..]);
        assert_eq!(out.row(2), &[(4, 9)][..]);
    }

    #[test]
    fn dilation_of_tiles_matches_the_pixel_mask() {
        // Tiles of 4 on a 37 x 29 frame, on at random: the dilated spans are
        // the pixels within the rows and columns of an on pixel.
        let (width, height, tile) = (37usize, 29usize, 4usize);
        let (tiles_x, tiles_y) = (width.div_ceil(tile), height.div_ceil(tile));
        let mut seed = 0x2545_f491_u32;
        for _ in 0..20 {
            let tile_on: Vec<bool> = (0..tiles_x * tiles_y)
                .map(|_| {
                    seed ^= seed << 13;
                    seed ^= seed >> 17;
                    seed ^= seed << 5;
                    seed.is_multiple_of(3)
                })
                .collect();
            let mut src = RowSpans::default();
            src.set_tiles(&tile_on, tiles_x, tile, width, height);
            for (rows, cols) in [(0, 0), (2, 2), (3, 5), (5, 3)] {
                let mut out = RowSpans::default();
                out.dilate_from(&src, rows, cols, width, height, &mut Vec::new());
                for y in 0..height {
                    for x in 0..width {
                        let expected =
                            (y.saturating_sub(rows)..=(y + rows).min(height - 1)).any(|yy| {
                                (x.saturating_sub(cols)..=(x + cols).min(width - 1))
                                    .any(|xx| tile_on[(yy / tile) * tiles_x + xx / tile])
                            });
                        let got = out.row(y).iter().any(|&(a, b)| a <= x && x < b);
                        assert_eq!(got, expected, "({x}, {y}) rows {rows} cols {cols}");
                    }
                }
            }
        }
    }
}
