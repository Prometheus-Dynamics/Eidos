//! Sample points of a destination row as the vector lanes read them: from a
//! dense map, or generated from the fixed-point affine and perspective
//! coefficients exactly as the scalar rows form them.

use super::{FixedAffine2d, FixedPerspective3d};
use eidos_frame::vector::{F32Of, F32x, I32Of, I32x, U8x};

/// Points below this magnitude floor exactly through `i32` truncation.
pub(crate) const LANE_COORDINATE_LIMIT: f32 = 8_388_608.0;

/// The x and y coordinates of a block of points, in the lane order of
/// [`U8x::load_f32_wide`].
pub(crate) type PointQuarters<V> = [[[F32Of<V>; 2]; 2]; 2];

/// The sample points of a row, as the vector lanes read them.
pub(crate) trait LanePoints: Copy {
    /// Whether the points are perspective quotients.
    const PERSPECTIVE: bool = false;
    /// The number of points.
    fn len(&self) -> usize;
    /// `[xs, ys]` of points `index..index + V::LANES`. Each is finite, or
    /// the row source says what else it may hold.
    fn load<V: U8x>(&self, index: usize) -> PointQuarters<V>;
    /// `[xs, ys]` of points `index..index + F32Of::<V>::LANES`, in register
    /// order, as [`LanePoints::load`] forms them.
    fn quarter<V: U8x>(&self, index: usize) -> [F32Of<V>; 2];
}

/// Points held as separate x and y spans.
#[derive(Clone, Copy)]
pub(crate) struct SpanPoints<'a> {
    pub(crate) xs: &'a [f32],
    pub(crate) ys: &'a [f32],
}

impl LanePoints for SpanPoints<'_> {
    #[inline(always)]
    fn len(&self) -> usize {
        self.xs.len().min(self.ys.len())
    }

    #[inline(always)]
    fn load<V: U8x>(&self, index: usize) -> PointQuarters<V> {
        [
            V::load_f32_wide(&self.xs[index..]),
            V::load_f32_wide(&self.ys[index..]),
        ]
    }

    #[inline(always)]
    fn quarter<V: U8x>(&self, index: usize) -> [F32Of<V>; 2] {
        [
            F32Of::<V>::load(&self.xs[index..]),
            F32Of::<V>::load(&self.ys[index..]),
        ]
    }
}

/// One fixed-point coordinate along a row, `start + k * step` at point `k`,
/// with the steps of a block's lanes precomputed.
#[derive(Clone, Copy)]
struct FixedAxis {
    start: i32,
    step: i32,
    /// `k * step` for lane `k` of a block.
    lanes: [i32; 32],
}

impl FixedAxis {
    /// The axis when every value of the `len`-point row, computed in `i64`
    /// as the scalar rows do (never saturating), fits `i32`. Lane values
    /// then wrap to the same integers and convert to the same floats.
    fn new(start: i64, step: i64, len: usize) -> Option<Self> {
        let last = step
            .checked_mul(i64::try_from(len.max(1) - 1).ok()?)
            .and_then(|span| start.checked_add(span))?;
        let (start, step, _) = (
            i32::try_from(start).ok()?,
            i32::try_from(step).ok()?,
            i32::try_from(last).ok()?,
        );
        let mut lanes = [0i32; 32];
        for (lane, value) in lanes.iter_mut().enumerate() {
            *value = step.wrapping_mul(lane as i32);
        }
        Some(Self { start, step, lanes })
    }

    /// The fixed-point values of points `index..index + V::LANES`.
    #[inline(always)]
    fn load<V: U8x>(&self, index: usize) -> [[I32Of<V>; 2]; 2] {
        let base = I32Of::<V>::splat(
            self.start
                .wrapping_add(self.step.wrapping_mul(index as i32)),
        );
        let [[l0, l1], [l2, l3]] = V::load_i32_wide(&self.lanes);
        [
            [base.wrapping_add(l0), base.wrapping_add(l1)],
            [base.wrapping_add(l2), base.wrapping_add(l3)],
        ]
    }

    /// The fixed-point values of points `index..index + I32Of::<V>::LANES`,
    /// in register order.
    #[inline(always)]
    fn quarter<V: U8x>(&self, index: usize) -> I32Of<V> {
        I32Of::<V>::splat(
            self.start
                .wrapping_add(self.step.wrapping_mul(index as i32)),
        )
        .wrapping_add(I32Of::<V>::load(&self.lanes))
    }
}

/// The points of an affine fixed-point row: point `k` is
/// `fixed_affine_point(x + k * m00, y + k * m10)`, below 2^15 in magnitude.
#[derive(Clone, Copy)]
pub(crate) struct AffineRowPoints {
    len: usize,
    x: FixedAxis,
    y: FixedAxis,
}

impl AffineRowPoints {
    /// The row's points, or `None` where a fixed-point value leaves `i32`.
    pub(crate) fn new(len: usize, x: i64, y: i64, fixed: FixedAffine2d) -> Option<Self> {
        Some(Self {
            len,
            x: FixedAxis::new(x, fixed.m00, len)?,
            y: FixedAxis::new(y, fixed.m10, len)?,
        })
    }

    /// The fixed-point `[x, y]` of points `index..index + V::LANES`.
    #[inline(always)]
    pub(crate) fn fixed<V: U8x>(&self, index: usize) -> [[[I32Of<V>; 2]; 2]; 2] {
        [self.x.load::<V>(index), self.y.load::<V>(index)]
    }
}

impl LanePoints for AffineRowPoints {
    #[inline(always)]
    fn len(&self) -> usize {
        self.len
    }

    /// Division by the power-of-two scale is exact, as in the scalar row.
    #[inline(always)]
    fn load<V: U8x>(&self, index: usize) -> PointQuarters<V> {
        let scale = F32Of::<V>::splat(1.0 / super::AFFINE_FIXED_SCALE);
        let [[x0, x1], [x2, x3], [y0, y1], [y2, y3]] = {
            let [x, y] = self.fixed::<V>(index);
            [x[0], x[1], y[0], y[1]]
        };
        [
            [
                [x0.to_f32().mul(scale), x1.to_f32().mul(scale)],
                [x2.to_f32().mul(scale), x3.to_f32().mul(scale)],
            ],
            [
                [y0.to_f32().mul(scale), y1.to_f32().mul(scale)],
                [y2.to_f32().mul(scale), y3.to_f32().mul(scale)],
            ],
        ]
    }

    #[inline(always)]
    fn quarter<V: U8x>(&self, index: usize) -> [F32Of<V>; 2] {
        let scale = F32Of::<V>::splat(1.0 / super::AFFINE_FIXED_SCALE);
        [
            self.x.quarter::<V>(index).to_f32().mul(scale),
            self.y.quarter::<V>(index).to_f32().mul(scale),
        ]
    }
}

/// The points of a perspective fixed-point row: point `k` is
/// `fixed_perspective_point(x + k * m00, y + k * m10, w + k * m20)`, with
/// every coordinate clamped to `±2^23`. The denominator never reaches zero
/// along the row, so every point is finite.
#[derive(Clone, Copy)]
pub(crate) struct PerspectiveRowPoints {
    len: usize,
    x: FixedAxis,
    y: FixedAxis,
    w: FixedAxis,
}

impl PerspectiveRowPoints {
    /// The row's points, or `None` where a fixed-point value leaves `i32` or
    /// the denominator changes sign or is zero at an end.
    pub(crate) fn new(
        len: usize,
        x: i64,
        y: i64,
        w: i64,
        fixed: FixedPerspective3d,
    ) -> Option<Self> {
        let last_w = w.checked_add(fixed.m20.checked_mul(len.max(1) as i64 - 1)?)?;
        if w == 0 || last_w == 0 || (w < 0) != (last_w < 0) {
            return None;
        }
        Some(Self {
            len,
            x: FixedAxis::new(x, fixed.m00, len)?,
            y: FixedAxis::new(y, fixed.m10, len)?,
            w: FixedAxis::new(w, fixed.m20, len)?,
        })
    }

    /// The `[x, y]` quotients of points `index..index + V::LANES`, before
    /// any clamping; each is finite.
    #[inline(always)]
    pub(crate) fn quotients<V: U8x>(&self, index: usize) -> PointQuarters<V> {
        let [[x0, x1], [x2, x3]] = self.x.load::<V>(index);
        let [[y0, y1], [y2, y3]] = self.y.load::<V>(index);
        let [[w0, w1], [w2, w3]] = self.w.load::<V>(index);
        let (w0, w1, w2, w3) = (w0.to_f32(), w1.to_f32(), w2.to_f32(), w3.to_f32());
        [
            [
                [x0.to_f32().div(w0), x1.to_f32().div(w1)],
                [x2.to_f32().div(w2), x3.to_f32().div(w3)],
            ],
            [
                [y0.to_f32().div(w0), y1.to_f32().div(w1)],
                [y2.to_f32().div(w2), y3.to_f32().div(w3)],
            ],
        ]
    }
}

impl LanePoints for PerspectiveRowPoints {
    const PERSPECTIVE: bool = true;

    #[inline(always)]
    fn len(&self) -> usize {
        self.len
    }

    /// Clamping to `±2^23` keeps every sample: from `2^23` on, coordinates
    /// are integers, and those past a frame edge clamp to it either way.
    #[inline(always)]
    fn load<V: U8x>(&self, index: usize) -> PointQuarters<V> {
        let [xs, ys] = self.quotients::<V>(index);
        [clamp_quarters::<V>(xs), clamp_quarters::<V>(ys)]
    }

    #[inline(always)]
    fn quarter<V: U8x>(&self, index: usize) -> [F32Of<V>; 2] {
        let w = self.w.quarter::<V>(index).to_f32();
        [
            clamp_coordinate::<V>(self.x.quarter::<V>(index).to_f32().div(w)),
            clamp_coordinate::<V>(self.y.quarter::<V>(index).to_f32().div(w)),
        ]
    }
}

#[inline(always)]
fn clamp_quarters<V: U8x>([[a, b], [c, d]]: [[F32Of<V>; 2]; 2]) -> [[F32Of<V>; 2]; 2] {
    [
        [clamp_coordinate::<V>(a), clamp_coordinate::<V>(b)],
        [clamp_coordinate::<V>(c), clamp_coordinate::<V>(d)],
    ]
}

/// A finite coordinate clamped to `±2^23`.
#[inline(always)]
fn clamp_coordinate<V: U8x>(value: F32Of<V>) -> F32Of<V> {
    value
        .max(F32Of::<V>::splat(-LANE_COORDINATE_LIMIT))
        .min(F32Of::<V>::splat(LANE_COORDINATE_LIMIT))
}

/// Nearest-neighbour source pixels of a row, as the vector lanes compute
/// them: the rounded, Clamp-bordered column and row of each point.
pub(crate) trait NearestLanePoints: Copy {
    /// Whether the points are float coordinates rather than fixed-point.
    const FLOAT: bool = true;
    /// The number of points.
    fn len(&self) -> usize;
    /// `[columns, rows]` of points `index..index + V::LANES`, clamped to
    /// `0..=last_x` and `0..=last_y`, in the lane order of
    /// [`U8x::load_i32_wide`].
    fn pixels<V: U8x>(&self, index: usize, last_x: i32, last_y: i32) -> [[[I32Of<V>; 2]; 2]; 2];
}

/// Half a 16.16 fixed-point unit.
const ROUNDING_BIAS: i32 = 1 << (super::AFFINE_FIXED_SHIFT - 1);

impl AffineRowPoints {
    /// The row's points for nearest sampling, or `None` where a fixed-point
    /// value leaves `i32` or its rounding bias would overflow it.
    pub(crate) fn nearest(len: usize, x: i64, y: i64, fixed: FixedAffine2d) -> Option<Self> {
        let points = Self::new(len, x, y, fixed)?;
        let limit = i64::from(i32::MAX - ROUNDING_BIAS);
        let last = len.max(1) as i64 - 1;
        (x.max(x + fixed.m00 * last) <= limit && y.max(y + fixed.m10 * last) <= limit)
            .then_some(points)
    }
}

impl NearestLanePoints for AffineRowPoints {
    const FLOAT: bool = false;

    #[inline(always)]
    fn len(&self) -> usize {
        self.len
    }

    /// `fixed_round_to_i32` rounds half away from zero; every negative
    /// value clamps to zero either way, so adding half a unit and shifting
    /// arithmetically (rounding half up) gives the same clamped pixel.
    #[inline(always)]
    fn pixels<V: U8x>(&self, index: usize, last_x: i32, last_y: i32) -> [[[I32Of<V>; 2]; 2]; 2] {
        let [[x0, x1], [x2, x3]] = self.x.load::<V>(index);
        let [[y0, y1], [y2, y3]] = self.y.load::<V>(index);
        let (last_x, last_y) = (I32Of::<V>::splat(last_x), I32Of::<V>::splat(last_y));
        [
            [
                [round_fixed::<V>(x0, last_x), round_fixed::<V>(x1, last_x)],
                [round_fixed::<V>(x2, last_x), round_fixed::<V>(x3, last_x)],
            ],
            [
                [round_fixed::<V>(y0, last_y), round_fixed::<V>(y1, last_y)],
                [round_fixed::<V>(y2, last_y), round_fixed::<V>(y3, last_y)],
            ],
        ]
    }
}

/// A 16.16 value rounded half up and clamped to `0..=last`.
#[inline(always)]
fn round_fixed<V: U8x>(value: I32Of<V>, last: I32Of<V>) -> I32Of<V> {
    value
        .wrapping_add(I32Of::<V>::splat(ROUNDING_BIAS))
        .shr::<{ super::AFFINE_FIXED_SHIFT }>()
        .max(I32Of::<V>::splat(0))
        .min(last)
}

impl NearestLanePoints for PerspectiveRowPoints {
    #[inline(always)]
    fn len(&self) -> usize {
        self.len
    }

    #[inline(always)]
    fn pixels<V: U8x>(&self, index: usize, last_x: i32, last_y: i32) -> [[[I32Of<V>; 2]; 2]; 2] {
        let [[[x0, x1], [x2, x3]], [[y0, y1], [y2, y3]]] = self.quotients::<V>(index);
        let (last_x, last_y) = (
            F32Of::<V>::splat(last_x as f32),
            F32Of::<V>::splat(last_y as f32),
        );
        [
            [
                [
                    round_clamped::<V>(x0, last_x),
                    round_clamped::<V>(x1, last_x),
                ],
                [
                    round_clamped::<V>(x2, last_x),
                    round_clamped::<V>(x3, last_x),
                ],
            ],
            [
                [
                    round_clamped::<V>(y0, last_y),
                    round_clamped::<V>(y1, last_y),
                ],
                [
                    round_clamped::<V>(y2, last_y),
                    round_clamped::<V>(y3, last_y),
                ],
            ],
        ]
    }
}

/// A finite coordinate clamped to `0..=last` (below 2^23) and rounded half
/// away from zero, like the scalar sampler's round-then-clamp. Clamping
/// first commutes with the monotonic rounding; on the non-negative clamped
/// values truncation and the fraction are exact.
#[inline(always)]
pub(crate) fn round_clamped<V: U8x>(value: F32Of<V>, last: F32Of<V>) -> I32Of<V> {
    let clamped = value.max(F32Of::<V>::splat(0.0)).min(last);
    let whole = clamped.to_i32_trunc();
    // Masks are -1 where set.
    whole.wrapping_sub(clamped.sub(whole.to_f32()).ge_mask(F32Of::<V>::splat(0.5)))
}

impl NearestLanePoints for SpanPoints<'_> {
    #[inline(always)]
    fn len(&self) -> usize {
        LanePoints::len(self)
    }

    /// Every coordinate must be finite.
    #[inline(always)]
    fn pixels<V: U8x>(&self, index: usize, last_x: i32, last_y: i32) -> [[[I32Of<V>; 2]; 2]; 2] {
        let [[[x0, x1], [x2, x3]], [[y0, y1], [y2, y3]]] = LanePoints::load::<V>(self, index);
        let (last_x, last_y) = (
            F32Of::<V>::splat(last_x as f32),
            F32Of::<V>::splat(last_y as f32),
        );
        [
            [
                [
                    round_clamped::<V>(x0, last_x),
                    round_clamped::<V>(x1, last_x),
                ],
                [
                    round_clamped::<V>(x2, last_x),
                    round_clamped::<V>(x3, last_x),
                ],
            ],
            [
                [
                    round_clamped::<V>(y0, last_y),
                    round_clamped::<V>(y1, last_y),
                ],
                [
                    round_clamped::<V>(y2, last_y),
                    round_clamped::<V>(y3, last_y),
                ],
            ],
        ]
    }
}
