//! Canny edge detection, as OpenCV's `Canny`: 3x3 Sobel (or Scharr)
//! derivatives with the replicated border, an L1 or L2 gradient magnitude,
//! non-maximum suppression along the gradient quantized to four directions,
//! and hysteresis between the two thresholds over 8-connected pixels.
//!
//! Rows stream through two three-row rings: luma widened to `i16`, and the
//! derivatives of the rows the suppression reads. The derivative and
//! suppression rows run on the vector layer over `i16` lanes loaded in
//! register order, so a lane's neighbours are its neighbouring columns on
//! every backend; the suppression widens them to `i32` for the magnitudes.
//! Hysteresis runs on a full state map, a pixel stack seeded with the strong
//! pixels.

use super::*;
use crate::{CannyAperture, CannyConfig};
use eidos_core::CvRun;
use eidos_frame::vector::{I16x, I32x, Lane1, U8Kernel, U8x, dispatch};

edge_filter_paths!(CANNY_PATHS, canny_path, CvOperationId::FilterCanny);

/// No edge: below the low threshold or not a local maximum.
const STATE_NONE: u8 = 0;
/// A local maximum between the thresholds: an edge if connected to a strong
/// pixel.
const STATE_WEAK: u8 = 1;
/// A local maximum above the high threshold, or a weak pixel connected to
/// one.
const STATE_STRONG: u8 = 2;

/// `tan(22.5°)` in Q15, as OpenCV's `TG22`.
const TG22_Q15: i32 = 13_573;

/// Rows and the state map a [`Canny`] keeps across calls.
#[derive(Default)]
pub(crate) struct CannyScratch {
    /// One decoded luma row.
    luma_bytes: Vec<u8>,
    /// Three luma rows widened to `i16`, slot `y % 3`, and the row each
    /// holds.
    luma: Vec<i16>,
    luma_tags: [usize; 3],
    /// Three rows of `x` and `y` derivatives, slot `y % 3`, each `width + 2`
    /// wide with a zero column on either side, then one zero row.
    dx: Vec<i16>,
    dy: Vec<i16>,
    /// One row of suppression states.
    states: Vec<i16>,
    /// `(width + 2) x (height + 2)` states with a border of
    /// [`STATE_NONE`].
    map: Vec<u8>,
    /// Map indices of strong pixels whose neighbours are not yet visited.
    stack: Vec<u32>,
}

impl CannyScratch {
    fn capacity_bytes(&self) -> usize {
        self.luma_bytes.capacity()
            + (self.luma.capacity() + self.dx.capacity() + self.dy.capacity())
                * core::mem::size_of::<i16>()
            + self.states.capacity() * core::mem::size_of::<i16>()
            + self.map.capacity()
            + self.stack.capacity() * core::mem::size_of::<u32>()
    }
}

impl Canny {
    pub fn new(config: CannyConfig) -> Self {
        Self {
            config,
            scratch: CannyScratch::default(),
            metrics: CvMetricsState::new(CvOperationId::FilterCanny),
        }
    }

    pub fn config(&self) -> CannyConfig {
        self.config
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.scratch.capacity_bytes()
    }

    /// Writes the binary edge map of the luma of `args.src`: 255 on edges,
    /// 0 elsewhere.
    pub fn apply(&mut self, args: EdgeArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let output_format = args.dst.as_frame().descriptor().fourcc;
        let config = self.config;
        let policy = self.path_policy();
        let scratch = &mut self.scratch;
        self.metrics.measure(
            descriptor.fourcc,
            output_format,
            CvDimensions::from(&descriptor),
            || {
                validate_same_dimensions_ref(args.src, args.dst.as_frame())?;
                validate_edge_dst(args.dst)?;
                validate_no_alias_if_required_ref(args.src, args.dst.as_frame())?;
                validate_writable(args.dst.as_frame_mut())?;
                let kernel = luma_filter_kernel(descriptor.fourcc, output_format)?;
                let src = luma_source_ref(args.src, LumaPolicy::PreferNative)?;
                let path = crate::blur::luma_source_path(src.kind());
                if policy == CvPathPolicy::RequireNative && !path.is_native() {
                    return Err(EidosError::OperationFailed {
                        context: "eidos-filter::canny".to_owned(),
                        reason: "selected Canny path is not native".to_owned(),
                    });
                }
                let rows = src.rows()?;
                let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
                let ((), backend) = crate::backend::noted_route(pixels, || {
                    canny_rows(config, &rows, args.dst.as_frame_mut(), scratch)
                        .map(|backend| ((), backend))
                })?;
                let run = CvRun::new(path, backend)
                    .with_pixels(pixels, pixels)
                    .with_io_bytes(
                        luma_filter_input_bytes(
                            kernel.input_format,
                            descriptor.width,
                            descriptor.height,
                        ),
                        luma_filter_output_bytes(descriptor.width, descriptor.height),
                    );
                Ok(((), run))
            },
        )
    }
}

eidos_core::impl_cv_instrumented_op!(Canny, CvOperationId::FilterCanny, paths = CANNY_PATHS);

/// Integer magnitude thresholds as OpenCV derives them: squared for the L2
/// magnitude (after clamping to `i16`), floored, and ordered.
fn integer_thresholds(config: CannyConfig) -> (i32, i32) {
    let (mut low, mut high) = (
        f64::from(config.low_threshold),
        f64::from(config.high_threshold),
    );
    if config.l2_gradient {
        low = low.min(32_767.0);
        high = high.min(32_767.0);
        if low > 0.0 {
            low *= low;
        }
        if high > 0.0 {
            high *= high;
        }
    }
    let (low, high) = (floor_i32(low), floor_i32(high));
    if low > high { (high, low) } else { (low, high) }
}

fn floor_i32(value: f64) -> i32 {
    let truncated = value as i32;
    if (truncated as f64) > value {
        truncated - 1
    } else {
        truncated
    }
}

fn canny_rows(
    config: CannyConfig,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
    scratch: &mut CannyScratch,
) -> EidosResult<CvBackendKind> {
    let width = src.width();
    let height = src.len();
    let padded = width + 2;
    let (low, high) = integer_thresholds(config);
    if width == 0 || height == 0 {
        return Ok(CvBackendKind::ScalarSpecialized);
    }
    scratch.luma_bytes.resize(width, 0);
    scratch.luma.resize(width * 3, 0);
    scratch.luma_tags = [usize::MAX; 3];
    scratch.dx.clear();
    scratch.dx.resize(padded * 4, 0);
    scratch.dy.clear();
    scratch.dy.resize(padded * 4, 0);
    scratch.states.resize(width, 0);
    scratch.map.clear();
    scratch.map.resize(padded * (height + 2), STATE_NONE);
    scratch.stack.clear();
    let mut backend = CvBackendKind::ScalarSpecialized;

    for y in 0..height {
        if y == 0 {
            gradient_row(config.aperture, src, 0, scratch)?;
        }
        if y + 1 < height {
            gradient_row(config.aperture, src, y + 1, scratch)?;
        }
        let slot = |row: usize| row % 3 * padded..row % 3 * padded + padded;
        let zero = 3 * padded..4 * padded;
        let prev = if y > 0 { slot(y - 1) } else { zero.clone() };
        let next = if y + 1 < height { slot(y + 1) } else { zero };
        let current = slot(y);
        let (vector, row_backend) = dispatch(SuppressRow {
            dx: [
                &scratch.dx[prev.clone()],
                &scratch.dx[current.clone()],
                &scratch.dx[next.clone()],
            ],
            dy: [
                &scratch.dy[prev],
                &scratch.dy[current.clone()],
                &scratch.dy[next],
            ],
            l2: config.l2_gradient,
            low,
            high,
            states: &mut scratch.states,
        });
        crate::backend::note_vector_row(row_backend, width, vector);
        if vector > 0 {
            backend = row_backend;
        }
        let map_row = (y + 1) * padded;
        for (x, &state) in scratch.states.iter().enumerate() {
            let index = map_row + x + 1;
            scratch.map[index] = state as u8;
            if state as u8 == STATE_STRONG {
                scratch.stack.push(index as u32);
            }
        }
    }

    // Hysteresis: weak pixels 8-connected to strong ones become strong.
    let offsets = [
        -(padded as isize) - 1,
        -(padded as isize),
        -(padded as isize) + 1,
        -1,
        1,
        padded as isize - 1,
        padded as isize,
        padded as isize + 1,
    ];
    while let Some(index) = scratch.stack.pop() {
        for offset in offsets {
            // The map's border keeps every neighbour in bounds.
            let neighbour = (index as isize + offset) as usize;
            if scratch.map[neighbour] == STATE_WEAK {
                scratch.map[neighbour] = STATE_STRONG;
                scratch.stack.push(neighbour as u32);
            }
        }
    }

    let map = &scratch.map;
    dst.visible_rows_mut(0)?.for_each_row_mut(|y, mut row| {
        let states = &map[(y + 1) * padded + 1..(y + 1) * padded + 1 + width];
        for (out, &state) in row.data()[..width].iter_mut().zip(states) {
            *out = if state == STATE_STRONG { 255 } else { 0 };
        }
    });
    Ok(backend)
}

/// Loads luma row `y` into its ring slot unless it already holds it.
fn load_luma_row(src: &LumaRows<'_>, y: usize, scratch: &mut CannyScratch) -> EidosResult<()> {
    let slot = y % 3;
    if scratch.luma_tags[slot] == y {
        return Ok(());
    }
    let width = src.width();
    src.row(y)?.copy_luma_to(&mut scratch.luma_bytes)?;
    for (wide, &byte) in scratch.luma[slot * width..slot * width + width]
        .iter_mut()
        .zip(&scratch.luma_bytes)
    {
        *wide = i16::from(byte);
    }
    scratch.luma_tags[slot] = y;
    Ok(())
}

/// The derivatives of row `y` into its slot of the derivative ring, with the
/// replicated border.
fn gradient_row(
    aperture: CannyAperture,
    src: &LumaRows<'_>,
    y: usize,
    scratch: &mut CannyScratch,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    let rows = [y.saturating_sub(1), y, (y + 1).min(height - 1)];
    for row in rows {
        load_luma_row(src, row, scratch)?;
    }
    let padded = width + 2;
    let luma = &scratch.luma;
    let [top, middle, bottom] = rows.map(|row| &luma[row % 3 * width..row % 3 * width + width]);
    let slot = y % 3 * padded;
    let dx = &mut scratch.dx[slot + 1..slot + 1 + width];
    let dy = &mut scratch.dy[slot + 1..slot + 1 + width];
    let (side, center) = match aperture {
        CannyAperture::Sobel => (1, 2),
        CannyAperture::Scharr => (3, 10),
    };
    // Border columns repeat the edge pixel.
    let border = |x: usize, dx: &mut [i16], dy: &mut [i16]| {
        let left = x.saturating_sub(1);
        let right = (x + 1).min(width - 1);
        let diff = |row: &[i16]| row[right] - row[left];
        let sum = |row: &[i16]| side * (row[left] + row[right]) + center * row[x];
        dx[x] = side * (diff(top) + diff(bottom)) + center * diff(middle);
        dy[x] = sum(bottom) - sum(top);
    };
    border(0, dx, dy);
    if width > 1 {
        border(width - 1, dx, dy);
    }
    if width > 2 {
        dispatch(GradientRow {
            rows: [top, middle, bottom],
            side,
            center,
            dx: &mut dx[1..width - 1],
            dy: &mut dy[1..width - 1],
        });
    }
    Ok(())
}

/// Interior derivatives of one row: output column `x` reads columns `x`,
/// `x + 1` and `x + 2` of the three luma rows.
struct GradientRow<'a> {
    rows: [&'a [i16]; 3],
    side: i16,
    center: i16,
    dx: &'a mut [i16],
    dy: &'a mut [i16],
}

impl GradientRow<'_> {
    #[inline(always)]
    fn step<I: I16x>(&mut self, x: usize) {
        // Straight-line loads and arithmetic, no closures: AVX2 intrinsics
        // only inline into the dispatch entry when nothing wraps them
        // (`scripts/check-inlined-intrinsics.sh`).
        let lanes = x..x + I::LANES;
        let [top, middle, bottom] = self.rows;
        let side = I::splat(self.side);
        let center = I::splat(self.center);
        let (top0, top1, top2) = (
            I::load(&top[x..]),
            I::load(&top[x + 1..]),
            I::load(&top[x + 2..]),
        );
        let (middle0, middle2) = (I::load(&middle[x..]), I::load(&middle[x + 2..]));
        let (bottom0, bottom1, bottom2) = (
            I::load(&bottom[x..]),
            I::load(&bottom[x + 1..]),
            I::load(&bottom[x + 2..]),
        );
        let diff_top = top2.wrapping_sub(top0);
        let diff_middle = middle2.wrapping_sub(middle0);
        let diff_bottom = bottom2.wrapping_sub(bottom0);
        diff_top
            .wrapping_add(diff_bottom)
            .wrapping_mul(side)
            .wrapping_add(diff_middle.wrapping_mul(center))
            .store(&mut self.dx[lanes.clone()]);
        let sum_top = top0
            .wrapping_add(top2)
            .wrapping_mul(side)
            .wrapping_add(top1.wrapping_mul(center));
        let sum_bottom = bottom0
            .wrapping_add(bottom2)
            .wrapping_mul(side)
            .wrapping_add(bottom1.wrapping_mul(center));
        sum_bottom.wrapping_sub(sum_top).store(&mut self.dy[lanes]);
    }
}

impl U8Kernel for GradientRow<'_> {
    type Output = ();

    #[inline(always)]
    fn run<V: U8x>(mut self) {
        let count = self.dx.len();
        for row in self.rows {
            assert!(row.len() >= count + 2);
        }
        assert_eq!(self.dy.len(), count);
        let mut x = 0;
        while x + <V::I16 as I16x>::LANES <= count {
            self.step::<V::I16>(x);
            x += <V::I16 as I16x>::LANES;
        }
        while x < count {
            self.step::<<Lane1 as U8x>::I16>(x);
            x += 1;
        }
    }
}

/// Suppression states of one row: pixel `x` sits at column `x + 1` of the
/// padded derivative rows above, at and below it.
struct SuppressRow<'a> {
    dx: [&'a [i16]; 3],
    dy: [&'a [i16]; 3],
    l2: bool,
    low: i32,
    high: i32,
    states: &'a mut [i16],
}

impl SuppressRow<'_> {
    #[inline(always)]
    fn step<I: I16x>(&mut self, x: usize) {
        let lanes = x..x + I::LANES;
        // `taps[row][column]`: the derivatives of the 3x3 neighbourhood,
        // widened to two `i32` halves. Loaded one by one, not through a
        // closure or `array::map`, so the AVX2 intrinsics inline into the
        // dispatch entry (`scripts/check-inlined-intrinsics.sh`).
        let [dx0, dx1, dx2] = self.dx;
        let [dy0, dy1, dy2] = self.dy;
        let dx = [
            [
                I::load(&dx0[x..]).widen(),
                I::load(&dx0[x + 1..]).widen(),
                I::load(&dx0[x + 2..]).widen(),
            ],
            [
                I::load(&dx1[x..]).widen(),
                I::load(&dx1[x + 1..]).widen(),
                I::load(&dx1[x + 2..]).widen(),
            ],
            [
                I::load(&dx2[x..]).widen(),
                I::load(&dx2[x + 1..]).widen(),
                I::load(&dx2[x + 2..]).widen(),
            ],
        ];
        let dy = [
            [
                I::load(&dy0[x..]).widen(),
                I::load(&dy0[x + 1..]).widen(),
                I::load(&dy0[x + 2..]).widen(),
            ],
            [
                I::load(&dy1[x..]).widen(),
                I::load(&dy1[x + 1..]).widen(),
                I::load(&dy1[x + 2..]).widen(),
            ],
            [
                I::load(&dy2[x..]).widen(),
                I::load(&dy2[x + 1..]).widen(),
                I::load(&dy2[x + 2..]).widen(),
            ],
        ];
        let halves = [0, 1].map(|half| {
            suppress_half(
                [0, 1, 2].map(|row| [0, 1, 2].map(|column| dx[row][column][half])),
                [0, 1, 2].map(|row| [0, 1, 2].map(|column| dy[row][column][half])),
                self.l2,
                self.low,
                self.high,
            )
        });
        I::narrow_sat(halves).store(&mut self.states[lanes]);
    }
}

impl U8Kernel for SuppressRow<'_> {
    /// Pixels written by full registers.
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(mut self) -> usize {
        let width = self.states.len();
        for row in self.dx.iter().chain(&self.dy) {
            assert_eq!(row.len(), width + 2);
        }
        let mut x = 0;
        while x + <V::I16 as I16x>::LANES <= width {
            self.step::<V::I16>(x);
            x += <V::I16 as I16x>::LANES;
        }
        let vector = if <V::I16 as I16x>::LANES > 1 { x } else { 0 };
        while x < width {
            self.step::<<Lane1 as U8x>::I16>(x);
            x += 1;
        }
        vector
    }
}

/// Suppression state of the centre of 3x3 derivative neighbourhoods, as
/// OpenCV's: the gradient direction is horizontal below 22.5°, vertical
/// above 67.5° and diagonal between, and the centre's magnitude must beat
/// the two neighbours along it (strictly the first; strictly both on a
/// diagonal).
#[inline(always)]
fn suppress_half<J: I32x>(dx: [[J; 3]; 3], dy: [[J; 3]; 3], l2: bool, low: i32, high: i32) -> J {
    let zero = J::splat(0);
    let abs = |value: J| value.max(zero.wrapping_sub(value));
    let magnitude = |row: usize, column: usize| {
        let (gx, gy) = (dx[row][column], dy[row][column]);
        if l2 {
            gx.wrapping_mul(gx).wrapping_add(gy.wrapping_mul(gy))
        } else {
            abs(gx).wrapping_add(abs(gy))
        }
    };
    let m = magnitude(1, 1);
    let (gx, gy) = (dx[1][1], dy[1][1]);
    let ax = abs(gx);
    let ay_q15 = abs(gy).wrapping_mul(J::splat(1 << 15));
    let tg22x = ax.wrapping_mul(J::splat(TG22_Q15));
    let tg67x = ax.wrapping_mul(J::splat(TG22_Q15 + (1 << 16)));
    let horizontal = tg22x.gt_mask(ay_q15);
    let vertical = ay_q15.gt_mask(tg67x);
    let diagonal = horizontal.or(vertical).xor(J::all_ones());
    // Opposite signs: the gradient runs up-right, so the diagonal
    // neighbours are top-right and bottom-left.
    let anti = zero.gt_mask(gx.xor(gy));
    let first = J::select(
        horizontal,
        magnitude(1, 0),
        J::select(
            vertical,
            magnitude(0, 1),
            J::select(anti, magnitude(0, 2), magnitude(0, 0)),
        ),
    );
    let second = J::select(
        horizontal,
        magnitude(1, 2),
        J::select(
            vertical,
            magnitude(2, 1),
            J::select(anti, magnitude(2, 0), magnitude(2, 2)),
        ),
    );
    let beats_second = J::select(
        diagonal,
        m.gt_mask(second),
        second.gt_mask(m).xor(J::all_ones()),
    );
    let candidate = m
        .gt_mask(J::splat(low))
        .and(m.gt_mask(first))
        .and(beats_second);
    let strong = candidate.and(m.gt_mask(J::splat(high)));
    candidate
        .and(J::splat(i32::from(STATE_WEAK)))
        .wrapping_add(strong.and(J::splat(i32::from(STATE_STRONG - STATE_WEAK))))
}
