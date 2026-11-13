use super::*;
use eidos_frame::row_execution::{self, RowExecutionPolicy, RowExecutionReport};
use eidos_frame::vector::{I16x, Lane1, U8Kernel, U8x, dispatch};

/// Downscales `src` into `dst` on the row executor and returns its report;
/// the rows note their backend. The destination is `factor^2` times smaller
/// than what the rows read, so Rayon is chosen from the source's size.
// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
pub(super) fn downscale_mask_rows(
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::FrameLease,
    factor: usize,
) -> EidosResult<RowExecutionReport> {
    let src_width = src.row_bytes();
    let src_height = src.len();
    let policy = if row_execution::auto_prefers_rayon_with_hint(
        src_height,
        src_width.saturating_mul(src_height),
        crate::MASK_PIXEL_WORK_HINT,
    ) {
        RowExecutionPolicy::Rayon
    } else {
        RowExecutionPolicy::Serial
    };
    let dst_shape = dst.plane_shape(0)?;
    let (dst_width, dst_height) = (dst_shape.row_bytes, dst_shape.height);
    let full_blocks =
        dst_width.saturating_mul(2) <= src_width && dst_height.saturating_mul(2) <= src_height;
    // x86 and NEON keep the eidos-frame rows; `wide` sums pairs on the
    // vector layer where it measured faster (0.21-0.22x of the scalar rows on
    // an x86-64 host; 1.04-1.06x on the CM5, which keeps the scalar rows).
    let vector = crate::luma_vector::portable_simd_selected() && !cfg!(target_arch = "aarch64");
    let row = |y: usize| {
        src.row(y)
            .map(|row| row.data())
            .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                reason: "downscale source row is outside mask data",
            })
    };
    row_execution::for_each_visible_row_mut_with_policy(dst, 0, policy, |dy, dst| {
        let dst = &mut dst[..dst_width];
        if factor != 2 {
            for (dx, dst_pixel) in dst.iter_mut().enumerate() {
                let (sx0, sy0) = (dx * factor, dy * factor);
                let mut sum = 0u32;
                let mut count = 0u32;
                for sy in sy0..(sy0 + factor).min(src_height) {
                    let src_row = row(sy)?;
                    for sx in sx0..(sx0 + factor).min(src_width) {
                        sum += u32::from(src_row[sx]);
                        count += 1;
                    }
                }
                *dst_pixel = sum.checked_div(count).unwrap_or(0) as u8;
            }
            eidos_frame::backend_tally::note(CvBackendKind::Scalar, dst_width);
            return Ok(());
        }
        let sy = dy * 2;
        let row0 = row(sy)?;
        if sy + 1 >= src_height {
            if full_blocks {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "downscale source row is outside mask data",
                });
            }
            for (dx, dst_pixel) in dst.iter_mut().enumerate() {
                let sx = dx * 2;
                let mut sum = u32::from(row0[sx]);
                let mut count = 1u32;
                if sx + 1 < src_width {
                    sum += u32::from(row0[sx + 1]);
                    count += 1;
                }
                *dst_pixel = (sum / count) as u8;
            }
            eidos_frame::backend_tally::note(CvBackendKind::Scalar, dst_width);
            return Ok(());
        }
        let row1 = row(sy + 1)?;
        if full_blocks && vector {
            let backend = downscale_2x2_vector_row(row0, row1, dst);
            eidos_frame::backend_tally::note(backend, dst_width);
            return Ok(());
        }
        if full_blocks {
            let backend = eidos_frame::downscale_2x2_u8_row_with_backend(row0, row1, dst);
            eidos_frame::backend_tally::note(backend, dst_width);
            return Ok(());
        }
        for (dx, dst_pixel) in dst.iter_mut().enumerate() {
            let sx = dx * 2;
            let mut sum = u32::from(row0[sx]);
            let mut count = 1u32;
            if sx + 1 < src_width {
                sum += u32::from(row0[sx + 1]);
                count += 1;
            }
            sum += u32::from(row1[sx]);
            count += 1;
            if sx + 1 < src_width {
                sum += u32::from(row1[sx + 1]);
                count += 1;
            }
            *dst_pixel = (sum / count) as u8;
        }
        eidos_frame::backend_tally::note(CvBackendKind::Scalar, dst_width);
        Ok(())
    })
}

/// `(a + b + c + d) >> 2` over each 2x2 block of `row0`/`row1` (each at
/// least `2 * dst.len()` long) on the vector layer: [`U8x::pair_sums`] adds
/// each row's column pairs in 16-bit lanes. Returns the backend.
fn downscale_2x2_vector_row(row0: &[u8], row1: &[u8], dst: &mut [u8]) -> CvBackendKind {
    struct Rows<'a> {
        rows: [&'a [u8]; 2],
        dst: &'a mut [u8],
    }
    impl U8Kernel for Rows<'_> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            let Self { rows, dst } = self;
            let full = dst.len() / V::LANES * V::LANES;
            for x in (0..full).step_by(V::LANES) {
                block_sums::<V>(rows, x, dst);
            }
            for x in full..dst.len() {
                block_sums::<Lane1>(rows, x, dst);
            }
        }
    }
    let count = dst.len();
    dispatch(Rows {
        rows: [&row0[..2 * count], &row1[..2 * count]],
        dst,
    })
    .1
}

#[inline(always)]
fn block_sums<V: U8x>([top, bottom]: [&[u8]; 2], x: usize, dst: &mut [u8]) {
    let lanes = V::LANES;
    let pairs = 2 * x..2 * x + lanes;
    let next = 2 * x + lanes..2 * (x + lanes);
    let top = V::load(&top[pairs.clone()]).pair_sums(V::load(&top[next.clone()]));
    let bottom = V::load(&bottom[pairs]).pair_sums(V::load(&bottom[next]));
    V::narrow_sat([
        top[0].wrapping_add(bottom[0]).shr::<2>(),
        top[1].wrapping_add(bottom[1]).shr::<2>(),
    ])
    .store(&mut dst[x..x + lanes]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vector_blocks_match_the_frame_row_for_every_tail_and_edge_value() {
        crate::accel::conform_all(
            &[
                ("eidos.mask.downscale", daedalus_accel::Backend::Neon32),
                ("eidos.mask.downscale", daedalus_accel::Backend::Rvv),
                ("eidos.mask.downscale", daedalus_accel::Backend::Neon64),
                ("eidos.mask.downscale", daedalus_accel::Backend::X86Avx2),
                ("eidos.mask.downscale", daedalus_accel::Backend::X86Sse2),
            ],
            || {
                for count in (0..70).chain([257, 1000]) {
                    let row = |seed: usize| -> Vec<u8> {
                        (0..2 * count)
                            .map(|i| match (i + seed) % 9 {
                                0 => 0,
                                1 | 2 => 255,
                                _ => (i * 37 + seed * 11) as u8,
                            })
                            .collect()
                    };
                    let (row0, row1) = (row(0), row(5));
                    let mut expected = vec![0u8; count];
                    eidos_frame::downscale_2x2_u8_row_with_backend(&row0, &row1, &mut expected);
                    let mut actual = vec![7u8; count];
                    downscale_2x2_vector_row(&row0, &row1, &mut actual);
                    assert_eq!(actual, expected, "count={count}");
                }
            },
        );
    }
}
