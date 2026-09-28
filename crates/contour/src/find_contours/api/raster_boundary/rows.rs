//! Boundary flags of one mask row on the shared vector lanes.

use eidos_core::CvBackendKind;
use eidos_frame::vector::{Lane1, U8Kernel, U8x, dispatch};

/// Writes `0xFF` into `flags[x]` where pixel `(x, y)` is a 4-connected
/// boundary pixel ([`crate::find_contours::is_boundary_at`]), `0` elsewhere,
/// and returns the backend that wrote them.
pub(super) fn boundary_flags(
    mask_rows: &[&[u8]],
    width: usize,
    height: usize,
    y: usize,
    flags: &mut [u8],
) -> CvBackendKind {
    struct Row<'a> {
        /// Rows above, at and below `y`; `None` on the first and last rows,
        /// where every set pixel is a boundary pixel.
        rows: Option<[&'a [u8]; 3]>,
        row: &'a [u8],
        flags: &'a mut [u8],
    }
    impl U8Kernel for Row<'_> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            let Self { rows, row, flags } = self;
            let width = flags.len();
            let Some(rows) = rows.filter(|_| width >= 3) else {
                let full = width / V::LANES * V::LANES;
                for x in (0..full).step_by(V::LANES) {
                    set::<V>(&row[x..]).store(&mut flags[x..]);
                }
                for x in full..width {
                    flags[x] = set::<Lane1>(&row[x..]).0;
                }
                return;
            };
            flags[0] = set::<Lane1>(row).0;
            flags[width - 1] = set::<Lane1>(&row[width - 1..]).0;
            let mut x = 1;
            while x + V::LANES < width {
                interior::<V>(rows, x).store(&mut flags[x..]);
                x += V::LANES;
            }
            for x in x..width - 1 {
                flags[x] = interior::<Lane1>(rows, x).0;
            }
        }
    }
    let row = &mask_rows[y][..width];
    let rows = (y > 0 && y + 1 < height)
        .then(|| [&mask_rows[y - 1][..width], row, &mask_rows[y + 1][..width]]);
    dispatch(Row {
        rows,
        row,
        flags: &mut flags[..width],
    })
    .1
}

/// All-ones lanes where the mask is set.
#[inline(always)]
fn set<V: U8x>(row: &[u8]) -> V {
    V::load(row).eq_mask(V::splat(0)).not()
}

/// Set pixels from `x` with a clear left, right, upper or lower neighbor.
#[inline(always)]
fn interior<V: U8x>([up, row, down]: [&[u8]; 3], x: usize) -> V {
    let zero = V::splat(0);
    let clear_neighbor = V::load(&row[x - 1..])
        .eq_mask(zero)
        .or(V::load(&row[x + 1..]).eq_mask(zero))
        .or(V::load(&up[x..]).eq_mask(zero))
        .or(V::load(&down[x..]).eq_mask(zero));
    set::<V>(&row[x..]).and(clear_neighbor)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::find_contours::is_boundary_at;

    #[test]
    fn flags_match_scalar_boundary_test() {
        for width in (0..70).chain([127, 128, 129, 257]) {
            for height in 1..5 {
                let mask: Vec<u8> = (0..width * height)
                    .map(|index| match (index * 7 + width) % 5 {
                        0 | 1 => 0,
                        2 => 1,
                        _ => 255,
                    })
                    .collect();
                let rows: Vec<&[u8]> = if width == 0 {
                    vec![&[][..]; height]
                } else {
                    mask.chunks_exact(width).collect()
                };
                let mut flags = vec![0xa5; width];
                for y in 0..height {
                    boundary_flags(&rows, width, height, y, &mut flags);
                    for (x, &flag) in flags.iter().enumerate() {
                        let expected = is_boundary_at(&rows, width, height, x, y);
                        assert_eq!(
                            flag,
                            if expected { 0xFF } else { 0 },
                            "{width}x{height} ({x}, {y})"
                        );
                    }
                }
            }
        }
    }
}
