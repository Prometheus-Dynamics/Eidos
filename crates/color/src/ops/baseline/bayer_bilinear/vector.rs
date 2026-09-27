//! Interior Bayer demosaic rows on the shared vector lanes.
//!
//! Each register covers `V::LANES` consecutive interior pixels of one row.
//! The three source rows are read at offsets `x - 1`, `x` and `x + 1`, and
//! the two sample sites of the row alternate lane by lane: the "primary"
//! site carries red or blue, the other carries green. The averages are the
//! scalar tables' `(sum + n / 2) / n`, so every backend is byte-identical to
//! the scalar rows.

use eidos_core::CvBackendKind;
use eidos_frame::PackedChannels;
use eidos_frame::vector::{I16x, I32x, U8Kernel, U8x, dispatch};

use crate::rows::store_rgb;

/// Alternating lane masks; loading from offset 0 marks even lanes, from
/// offset 1 odd lanes.
const PARITY: [u8; 64] = {
    let mut pattern = [0u8; 64];
    let mut index = 0;
    while index < pattern.len() {
        if index % 2 == 0 {
            pattern[index] = u8::MAX;
        }
        index += 1;
    }
    pattern
};

/// Demosaics interior pixels of one row from `x` in full registers while
/// their right neighbors stay inside the row. Returns where the scalar loop
/// resumes, which keeps `x`'s parity, and the backend when a register ran.
///
/// `primary_even` says whether even columns hold the primary site, and
/// `red_on_primary` whether that site is red (else blue).
pub(crate) fn demosaic_row<const BGR: bool, const BPP: usize, const GREEN_SMOOTHED: bool>(
    rows: [&[u8]; 3],
    dst: &mut [u8],
    width: usize,
    x: usize,
    primary_even: bool,
    red_on_primary: bool,
) -> (usize, Option<CvBackendKind>) {
    struct Row<'a, const BGR: bool, const BPP: usize, const GREEN_SMOOTHED: bool> {
        rows: [&'a [u8]; 3],
        dst: &'a mut [u8],
        width: usize,
        x: usize,
        primary_even: bool,
        red_on_primary: bool,
    }
    impl<const BGR: bool, const BPP: usize, const GREEN_SMOOTHED: bool> U8Kernel
        for Row<'_, BGR, BPP, GREEN_SMOOTHED>
    {
        type Output = usize;
        #[inline(always)]
        fn run<V: U8x>(self) -> usize {
            let channels = match (BGR, BPP) {
                (false, 3) => PackedChannels::Rgb,
                (true, 3) => PackedChannels::Bgr,
                (false, _) => PackedChannels::Rgba,
                (true, _) => PackedChannels::Bgra,
            };
            // Lanes step by an even count, so every register starts on the
            // same parity as `x`.
            let lane0_even = self.x.is_multiple_of(2);
            let primary = V::load(&PARITY[usize::from(lane0_even != self.primary_even)..]);
            let mut x = self.x;
            while x + V::LANES < self.width {
                let rgb =
                    demosaic_block::<V, GREEN_SMOOTHED>(self.rows, x, primary, self.red_on_primary);
                store_rgb(channels, &mut self.dst[x * BPP..], rgb, None);
                x += V::LANES;
            }
            x
        }
    }
    let start = x;
    let (next, backend) = dispatch(Row::<BGR, BPP, GREEN_SMOOTHED> {
        rows,
        dst,
        width,
        x,
        primary_even,
        red_on_primary,
    });
    (next, (next > start).then_some(backend))
}

#[inline(always)]
fn demosaic_block<V: U8x, const GREEN_SMOOTHED: bool>(
    [top, center, bottom]: [&[u8]; 3],
    x: usize,
    primary: V,
    red_on_primary: bool,
) -> [V; 3] {
    let [top_left, top_mid, top_right] = neighbors::<V>(top, x);
    let [center_left, center_mid, center_right] = neighbors::<V>(center, x);
    let [bottom_left, bottom_mid, bottom_right] = neighbors::<V>(bottom, x);
    let horizontal_sum = sum2::<V>(center_left, center_right);
    let vertical_sum = sum2::<V>(top_mid, bottom_mid);
    let diagonal_sum = [
        sum2::<V>(top_left, top_right),
        sum2::<V>(bottom_left, bottom_right),
    ];
    let horizontal = average2::<V>(horizontal_sum);
    let vertical = average2::<V>(vertical_sum);
    let cross = average4::<V>(horizontal_sum, vertical_sum);
    let diagonal = average4::<V>(diagonal_sum[0], diagonal_sum[1]);
    let green_site = if GREEN_SMOOTHED {
        smoothed_green::<V>(center_mid, diagonal_sum)
    } else {
        center_mid
    };
    // The primary color sits at primary sites and left/right of the others;
    // the other of red and blue sits diagonally from primary sites and
    // above/below the others.
    let primary_color = V::select(primary, center_mid, horizontal);
    let other_color = V::select(primary, diagonal, vertical);
    let green = V::select(primary, cross, green_site);
    if red_on_primary {
        [primary_color, green, other_color]
    } else {
        [other_color, green, primary_color]
    }
}

/// The registers at `x - 1`, `x` and `x + 1`.
#[inline(always)]
fn neighbors<V: U8x>(row: &[u8], x: usize) -> [V; 3] {
    [
        V::load(&row[x - 1..]),
        V::load(&row[x..]),
        V::load(&row[x + 1..]),
    ]
}

/// `a + b` as two 16-bit halves.
#[inline(always)]
fn sum2<V: U8x>(a: V, b: V) -> [V::I16; 2] {
    let (a, b) = (a.widen(), b.widen());
    [a[0].wrapping_add(b[0]), a[1].wrapping_add(b[1])]
}

/// `(sum + 1) >> 1` of a pair sum.
#[inline(always)]
fn average2<V: U8x>(sum: [V::I16; 2]) -> V {
    let one = <V::I16 as I16x>::splat(1);
    V::narrow_sat([
        sum[0].wrapping_add(one).shr::<1>(),
        sum[1].wrapping_add(one).shr::<1>(),
    ])
}

/// `(a + b + 2) >> 2` of two pair sums.
#[inline(always)]
fn average4<V: U8x>(a: [V::I16; 2], b: [V::I16; 2]) -> V {
    let two = <V::I16 as I16x>::splat(2);
    V::narrow_sat([
        a[0].wrapping_add(b[0]).wrapping_add(two).shr::<2>(),
        a[1].wrapping_add(b[1]).wrapping_add(two).shr::<2>(),
    ])
}

/// `(center + diagonals + 2) / 5`, with `n / 5 == (n * 3277) >> 14` for the
/// sums up to `5 * 255 + 2` that occur here.
#[inline(always)]
fn smoothed_green<V: U8x>(center: V, diagonal_sum: [[V::I16; 2]; 2]) -> V {
    let two = <V::I16 as I16x>::splat(2);
    let center = center.widen();
    V::narrow_sat([
        divide5::<V::I16>(
            center[0]
                .wrapping_add(diagonal_sum[0][0])
                .wrapping_add(diagonal_sum[1][0])
                .wrapping_add(two),
        ),
        divide5::<V::I16>(
            center[1]
                .wrapping_add(diagonal_sum[0][1])
                .wrapping_add(diagonal_sum[1][1])
                .wrapping_add(two),
        ),
    ])
}

#[inline(always)]
fn divide5<I: I16x>(sum: I) -> I {
    let [low, high] = sum.widen();
    let k = <I::I32 as I32x>::splat(3277);
    I::narrow_sat([
        low.wrapping_mul(k).shr::<14>(),
        high.wrapping_mul(k).shr::<14>(),
    ])
}
