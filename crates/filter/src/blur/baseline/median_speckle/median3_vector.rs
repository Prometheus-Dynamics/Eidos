//! The clamp-border 3x3 median on the vector layer.
//!
//! A column-sorted network in two passes per row: the first sorts every
//! vertical triple once into `low`, `middle` and `high` rows on the stack,
//! the second takes the median of the largest low, the median middle and
//! the smallest high of three adjacent columns (6 + 12 min/max per register,
//! against 19 compare-exchanges for the full network over nine loads). The
//! sorted rows are cache-line aligned, which alone made the second pass 1.35x
//! faster on AVX2, and clamping is folded into them, so the output stores are
//! aligned and no column runs as scalar code.

use crate::lanes::{LaneStep, run_lanes, shifted_views};
use eidos_frame::vector::{Lane1, U8Kernel, U8x, dispatch};

/// Whether the 3x3 median rows run on this vector layer: on every native
/// backend (AVX2, SSE2, NEON), where the column-sorted network needs fewer
/// operations than the frame's full-network rows, and on `wide`, where 1080p
/// frames measured 1.1-2.1x faster than the frame's `wide` rows on x86-64.
/// The portable arrays keep the scalar column network: they measured 10x
/// slower there.
pub(crate) fn median_3x3_vector_route() -> bool {
    crate::lanes::vector_route(true, false)
}

/// Columns of a `width`-wide row the full registers write.
pub(crate) fn median_3x3_vector_columns(width: usize, lanes: usize) -> usize {
    width / CHUNK * CHUNK + width % CHUNK / lanes * lanes
}

/// Writes one clamp 3x3 median row; returns the columns full registers
/// wrote and the backend that ran.
pub(crate) fn median_3x3_row_vector(
    rows: [&[u8]; 3],
    width: usize,
    dst: &mut [u8],
) -> (usize, eidos_core::CvBackendKind) {
    dispatch(Median3x3 {
        rows: rows.map(|row| &row[..width]),
        dst: &mut dst[..width],
    })
}

/// Output columns per chunk; the chunk's sorted columns stay on the stack.
const CHUNK: usize = 512;

/// A chunk's sorted `[low, middle, high]` rows. Column `start + i` of a
/// chunk sits at `SORTED_AT + i`, cache-line aligned so the first pass's
/// stores and the second pass's centre loads never split a line; its left
/// neighbour sits just before.
const SORTED_AT: usize = 64;
const SORTED_ROW: usize = SORTED_AT + CHUNK + 64;

#[repr(C, align(64))]
struct SortedRows([[u8; SORTED_ROW]; 3]);

struct Median3x3<'a> {
    /// The three source rows, as long as `dst`.
    rows: [&'a [u8]; 3],
    dst: &'a mut [u8],
}

/// Pass 1: sorts every vertical triple of a chunk into `low`, `middle` and
/// `high` rows.
struct SortColumns<'a> {
    rows: [&'a [u8]; 3],
    sorted: [&'a mut [u8]; 3],
}

impl LaneStep for SortColumns<'_> {
    #[inline(always)]
    fn step<V: U8x>(&mut self, x: usize) {
        let lanes = x..x + V::LANES;
        let [top, middle, bottom] = self.rows;
        let [low, mid, high] = sort3(
            V::load(&top[lanes.clone()]),
            V::load(&middle[lanes.clone()]),
            V::load(&bottom[lanes.clone()]),
        );
        low.store(&mut self.sorted[0][lanes.clone()]);
        mid.store(&mut self.sorted[1][lanes.clone()]);
        high.store(&mut self.sorted[2][lanes]);
    }
}

/// Pass 2: the median of three adjacent sorted columns.
struct MedianOfColumns<'a> {
    /// `sorted[rank][dx]`: the sorted rows shifted by `dx` columns.
    sorted: [[&'a [u8]; 3]; 3],
    dst: &'a mut [u8],
}

impl LaneStep for MedianOfColumns<'_> {
    #[inline(always)]
    fn step<V: U8x>(&mut self, x: usize) {
        let lanes = x..x + V::LANES;
        let [low, mid, high] = self.sorted;
        let max_low = V::load(&low[0][lanes.clone()])
            .max(V::load(&low[1][lanes.clone()]))
            .max(V::load(&low[2][lanes.clone()]));
        let median_middle = median3(
            V::load(&mid[0][lanes.clone()]),
            V::load(&mid[1][lanes.clone()]),
            V::load(&mid[2][lanes.clone()]),
        );
        let min_high = V::load(&high[0][lanes.clone()])
            .min(V::load(&high[1][lanes.clone()]))
            .min(V::load(&high[2][lanes.clone()]));
        median3(max_low, median_middle, min_high).store(&mut self.dst[lanes]);
    }
}

impl U8Kernel for Median3x3<'_> {
    /// Columns written by full registers.
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(self) -> usize {
        let mut sorted = SortedRows([[0; SORTED_ROW]; 3]);
        median_row::<V>(self.rows, self.dst, &mut sorted)
    }
}

/// Every row of a tight `width`-wide frame, in one dispatch.
struct Median3x3Frame<'a> {
    src: &'a [u8],
    dst: &'a mut [u8],
    width: usize,
}

impl U8Kernel for Median3x3Frame<'_> {
    type Output = ();

    #[inline(always)]
    fn run<V: U8x>(self) {
        let width = self.width;
        let height = self.src.len() / width;
        let mut sorted = SortedRows([[0; SORTED_ROW]; 3]);
        for (y, dst) in self.dst.chunks_exact_mut(width).enumerate() {
            let row = |yy: usize| &self.src[yy * width..][..width];
            let rows = [
                row(y.saturating_sub(1)),
                row(y),
                row((y + 1).min(height - 1)),
            ];
            median_row::<V>(rows, dst, &mut sorted);
        }
    }
}

/// Writes the clamp 3x3 median of every row of a tight frame of `width`
/// columns, `src.len() / width` rows; returns the backend that ran. Needs
/// `width >= 1`.
pub(crate) fn median_3x3_frame_vector(
    src: &[u8],
    dst: &mut [u8],
    width: usize,
) -> eidos_core::CvBackendKind {
    debug_assert!(width >= 1 && src.len() == dst.len() && src.len().is_multiple_of(width));
    dispatch(Median3x3Frame { src, dst, width }).1
}

/// The two passes over one row, a chunk at a time; returns the columns
/// full registers wrote. Clamping is folded into the sorted rows: the
/// first and last columns' missing neighbours are copies of themselves.
#[inline(always)]
fn median_row<V: U8x>(rows: [&[u8]; 3], dst: &mut [u8], sorted: &mut SortedRows) -> usize {
    let width = dst.len();
    let mut vector = 0;
    for (chunk, dst) in dst.chunks_mut(CHUNK).enumerate() {
        let start = chunk * CHUNK;
        let n = dst.len();
        // Sorted columns `start..end`, plus the right neighbour when there
        // is one.
        let end = (start + n + 1).min(width);
        let [low, mid, high] = &mut sorted.0;
        let at = SORTED_AT;
        let mut pass1 = SortColumns {
            rows: [
                &rows[0][start..end],
                &rows[1][start..end],
                &rows[2][start..end],
            ],
            sorted: [
                &mut low[at..at + end - start],
                &mut mid[at..at + end - start],
                &mut high[at..at + end - start],
            ],
        };
        run_lanes::<V, _>(&mut pass1, 0, end - start);
        let left = if start == 0 {
            [low[at], mid[at], high[at]]
        } else {
            let c = start - 1;
            sort3(Lane1(rows[0][c]), Lane1(rows[1][c]), Lane1(rows[2][c])).map(|v| v.0)
        };
        (low[at - 1], mid[at - 1], high[at - 1]) = (left[0], left[1], left[2]);
        if end == start + n {
            let last = at + n - 1;
            (low[last + 1], mid[last + 1], high[last + 1]) = (low[last], mid[last], high[last]);
        }
        let mut pass2 = MedianOfColumns {
            sorted: [
                shifted_views(&low[at - 1..at + n + 1], n),
                shifted_views(&mid[at - 1..at + n + 1], n),
                shifted_views(&high[at - 1..at + n + 1], n),
            ],
            dst,
        };
        vector += run_lanes::<V, _>(&mut pass2, 0, n);
    }
    vector
}

/// `[low, middle, high]` of three values.
#[inline(always)]
fn sort3<V: U8x>(a: V, b: V, c: V) -> [V; 3] {
    let (low, high) = (a.min(b), a.max(b));
    [low.min(c), low.max(high.min(c)), high.max(c)]
}

#[inline(always)]
fn median3<V: U8x>(a: V, b: V, c: V) -> V {
    a.min(b).max(a.max(b).min(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn oracle(src: &[u8], width: usize, height: usize) -> Vec<u8> {
        let mut out = vec![0; width * height];
        for y in 0..height {
            for x in 0..width {
                let mut window = Vec::with_capacity(9);
                for yy in [y.saturating_sub(1), y, (y + 1).min(height - 1)] {
                    for xx in [x.saturating_sub(1), x, (x + 1).min(width - 1)] {
                        window.push(src[yy * width + xx]);
                    }
                }
                window.sort_unstable();
                out[y * width + x] = window[4];
            }
        }
        out
    }

    /// Rows and whole frames against a sorting oracle at every register and
    /// chunk tail, on noise and on the byte extremes.
    #[test]
    fn median_rows_and_frames_match_the_sorting_oracle() {
        crate::accel::conform_all(
            &[
                ("eidos.filter.blur_median", daedalus_accel::Backend::Neon32),
                ("eidos.filter.blur_median", daedalus_accel::Backend::Rvv),
                ("eidos.filter.blur_median", daedalus_accel::Backend::Neon64),
                ("eidos.filter.blur_median", daedalus_accel::Backend::X86Avx2),
                ("eidos.filter.blur_median", daedalus_accel::Backend::X86Sse2),
            ],
            || {
                let widths = (1..=70).chain([511, 512, 513, 514, 1023, 1025, 1030, 1920]);
                for width in widths {
                    for height in [1, 2, 3, 5] {
                        for pattern in 0..4u32 {
                            let src: Vec<u8> = (0..width * height)
                                .map(|i| match pattern {
                                    0 => ((i as u32).wrapping_mul(2_654_435_761) >> 13) as u8,
                                    1 => 0,
                                    2 => 255,
                                    _ => {
                                        if (i * 7 + i / width) % 3 == 0 {
                                            255
                                        } else {
                                            0
                                        }
                                    }
                                })
                                .collect();
                            let expected = oracle(&src, width, height);
                            let mut frame = vec![0xA5; width * height];
                            median_3x3_frame_vector(&src, &mut frame, width);
                            assert_eq!(frame, expected, "frame {width}x{height} pattern {pattern}");
                            let mut rows = vec![0xA5; width * height + 3];
                            for y in 0..height {
                                let row = |yy: usize| &src[yy * width..][..width];
                                median_3x3_row_vector(
                                    [
                                        row(y.saturating_sub(1)),
                                        row(y),
                                        row((y + 1).min(height - 1)),
                                    ],
                                    width,
                                    &mut rows[y * width..],
                                );
                            }
                            assert_eq!(&rows[..width * height], expected, "rows {width}x{height}");
                            assert_eq!(&rows[width * height..], [0xA5; 3]);
                        }
                    }
                }
            },
        );
    }

    /// Lanes against the frame rows on a 1080p frame, interleaved; minimums
    /// are printed. `-- --ignored --nocapture`.
    #[test]
    #[ignore = "timing"]
    #[allow(clippy::print_stdout, reason = "the timing report")]
    fn time_median_lanes_against_the_frame_rows() {
        let (width, height) = (1920, 1080);
        let src: Vec<u8> = (0..width * height)
            .map(|i: usize| (i.wrapping_mul(2_654_435_761) >> 13) as u8)
            .collect();
        let mut dst = vec![0u8; width * height];
        let mut best = [u128::MAX; 2];
        for _ in 0..30 {
            for (route, best) in best.iter_mut().enumerate() {
                let start = std::time::Instant::now();
                for y in 0..height {
                    let row = |yy: usize| &src[yy * width..][..width];
                    let rows = [
                        row(y.saturating_sub(1)),
                        row(y),
                        row((y + 1).min(height - 1)),
                    ];
                    let out = &mut dst[y * width..][..width];
                    if route == 0 {
                        eidos_frame::median_3x3_u8_clamp_row(rows[0], rows[1], rows[2], width, out);
                    } else {
                        median_3x3_row_vector(rows, width, out);
                    }
                }
                core::hint::black_box(&dst);
                *best = (*best).min(start.elapsed().as_micros());
            }
        }
        println!(
            "median 1080p us: frame rows {} lane rows {}",
            best[0], best[1]
        );
        let mut whole = u128::MAX;
        for _ in 0..30 {
            let start = std::time::Instant::now();
            median_3x3_frame_vector(&src, &mut dst, width);
            core::hint::black_box(&dst);
            whole = whole.min(start.elapsed().as_micros());
        }
        println!("frame kernel us: {whole}");
    }
}
