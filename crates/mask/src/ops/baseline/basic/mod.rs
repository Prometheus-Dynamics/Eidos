pub(crate) use super::*;
use crate::luma_vector::nonzero;
use eidos_core::FrameLeaseCompat as _;
use eidos_frame::row_execution::{self, ExecutionSummary};
use eidos_frame::vector::{U8Kernel, U8x, dispatch};
/// Copies the ROI (or the whole mask) on the row executor and returns the
/// ROI copied and the executor.
pub(crate) fn copy_mask_rows(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    roi: Option<eidos_frame::FrameRoi>,
) -> EidosResult<(eidos_frame::FrameRoi, ExecutionSummary)> {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if let Some(result) = crate::ops::rvv::copy_mask_rows(src, dst, roi) {
        return result;
    }
    let src_rows = src.as_frame().visible_rows(0)?;
    let bounds = eidos_frame::FrameRoi {
        x: 0,
        y: 0,
        width: src_rows.row_bytes() as u32,
        height: src_rows.len() as u32,
    };
    let Some(roi) = roi.filter(|&roi| roi != bounds) else {
        let policy = row_execution::light_kernel_policy(src_rows.row_bytes() * src_rows.len());
        let report = row_execution::copy_visible_plane_with_policy(
            src.as_frame(),
            dst.as_frame_mut(),
            0,
            policy,
        )?;
        return Ok((bounds, report.into()));
    };
    validate_roi(bounds, roi)?;
    let (x0, width) = (roi.x as usize, roi.width as usize);
    let rows = roi.y as usize..(roi.y + roi.height) as usize;
    let report = row_execution::for_each_visible_row_mut_with_hint(
        dst.as_frame_mut(),
        0,
        crate::MASK_PIXEL_WORK_HINT,
        |y, dst_row| {
            if !rows.contains(&y) {
                return Ok(());
            }
            let src_row = src_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "mask copy source row is outside data",
            })?;
            eidos_frame::copy_u8_row(width, &src_row.data()[x0..], &mut dst_row[x0..]).map(|_| ())
        },
    )?;
    Ok((roi, report.into()))
}

/// Fills the ROI (or the whole mask) on the row executor and returns the ROI
/// filled and the executor; the row fills note their backend.
pub(crate) fn fill_mask_rows(
    mask: &mut MaskFrame,
    value: u8,
    roi: Option<eidos_frame::FrameRoi>,
) -> EidosResult<(eidos_frame::FrameRoi, ExecutionSummary)> {
    let shape = mask.as_frame().plane_shape(0)?;
    let bounds = eidos_frame::FrameRoi {
        x: 0,
        y: 0,
        width: shape.row_bytes as u32,
        height: shape.height as u32,
    };
    let roi = roi.unwrap_or(bounds);
    validate_roi(bounds, roi)?;
    let value = if value == 0 { 0 } else { 255 };
    let (x0, width) = (roi.x as usize, roi.width as usize);
    let rows = roi.y as usize..(roi.y + roi.height) as usize;
    let report = row_execution::for_each_visible_row_mut_with_hint(
        mask.as_frame_mut(),
        0,
        crate::MASK_PIXEL_WORK_HINT,
        |y, row| {
            if rows.contains(&y) {
                let backend = eidos_frame::fill_u8_row_with_backend(width, &mut row[x0..], value);
                eidos_frame::backend_tally::note(backend, width);
            }
            Ok(())
        },
    )?;
    Ok((roi, report.into()))
}

/// Writes `value` where `src` is set on the row executor and returns the
/// number of pixels written and the executor; the rows note their backend.
// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
pub(crate) fn sparse_apply_mask_rows(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    value: u8,
) -> EidosResult<(u32, ExecutionSummary)> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let width = src_rows.row_bytes();
    let value = if value == 0 { 0 } else { 255 };
    let changed = eidos_core::sync::AtomicU64::new(0);
    let report = row_execution::for_each_visible_row_mut_with_hint(
        dst.as_frame_mut(),
        0,
        crate::MASK_PIXEL_WORK_HINT,
        |y, dst_row| {
            let src_row = src_rows
                .row(y)
                .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                    reason: "sparse apply source row is outside data",
                })?;
            let (row_changed, _) =
                sparse_apply_row(&src_row.data()[..width], &mut dst_row[..width], value);
            changed.fetch_add(u64::from(row_changed), eidos_core::sync::Ordering::Relaxed);
            Ok(())
        },
    )?;
    let changed = changed.into_inner().min(u64::from(u32::MAX)) as u32;
    Ok((changed, report.into()))
}

/// Writes `value` where `src` is nonzero and returns how many bytes it wrote
/// and the backend that ran. Set lanes are counted in byte lanes and folded
/// into the total before any lane can saturate.
pub(crate) fn sparse_apply_row(src: &[u8], dst: &mut [u8], value: u8) -> (u32, CvBackendKind) {
    struct Row<'a> {
        src: &'a [u8],
        dst: &'a mut [u8],
        value: u8,
    }
    impl U8Kernel for Row<'_> {
        type Output = u32;
        #[inline(always)]
        fn run<V: U8x>(self) -> u32 {
            let len = self.src.len().min(self.dst.len());
            let full = len / V::LANES * V::LANES;
            let (zero, one, value) = (V::splat(0), V::splat(1), V::splat(self.value));
            let mut changed = 0u32;
            let mut counts = zero;
            for (block, (src, dst)) in self.src[..full]
                .chunks_exact(V::LANES)
                .zip(self.dst[..full].chunks_exact_mut(V::LANES))
                .enumerate()
            {
                let set = nonzero(V::load(src));
                V::select(set, value, V::load(dst)).store(dst);
                counts = counts.saturating_add(set.and(one));
                if block % 255 == 254 {
                    changed += counts.sum_abs_diff(zero);
                    counts = zero;
                }
            }
            changed += counts.sum_abs_diff(zero);
            for (&src, dst) in self.src[full..len].iter().zip(&mut self.dst[full..len]) {
                if src != 0 {
                    *dst = self.value;
                    changed += 1;
                }
            }
            changed
        }
    }
    let pixels = src.len().min(dst.len());
    let (changed, backend) = dispatch(Row { src, dst, value });
    eidos_frame::backend_tally::note(backend, pixels);
    (changed, backend)
}

pub(crate) fn validate_roi(
    bounds: eidos_frame::FrameRoi,
    roi: eidos_frame::FrameRoi,
) -> EidosResult<()> {
    if roi.width == 0 || roi.height == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "mask ROI must have non-zero dimensions",
        });
    }
    if roi.x.saturating_add(roi.width) > bounds.width
        || roi.y.saturating_add(roi.height) > bounds.height
    {
        return Err(EidosError::IncompatibleFrames {
            reason: "mask ROI is outside mask bounds",
        });
    }
    Ok(())
}

#[cfg(test)]
mod vector_tests {
    use super::*;

    #[test]
    fn sparse_apply_rows_match_the_scalar_rule_and_count() {
        crate::accel::conform_all(
            &[
                ("eidos.mask.apply_sparse", daedalus_accel::Backend::Neon32),
                ("eidos.mask.apply_sparse", daedalus_accel::Backend::Rvv),
                ("eidos.mask.apply_sparse", daedalus_accel::Backend::Neon64),
                ("eidos.mask.apply_sparse", daedalus_accel::Backend::X86Avx2),
                ("eidos.mask.apply_sparse", daedalus_accel::Backend::X86Sse2),
            ],
            || {
                // The last width runs more than 255 registers through one lane count.
                for width in (0..70).chain([257, 1000, 255 * 32 + 17]) {
                    let src: Vec<u8> = (0..width)
                        .map(|i| [0u8, 1, 255, 0, 128][(i * 7 + i / 5) % 5])
                        .collect();
                    let base: Vec<u8> = (0..width).map(|i| (i * 13) as u8).collect();
                    for value in [0u8, 255] {
                        let mut expected = base.clone();
                        let mut count = 0u32;
                        for (dst, &src) in expected.iter_mut().zip(&src) {
                            if src != 0 {
                                *dst = value;
                                count += 1;
                            }
                        }
                        let mut actual = base.clone();
                        let (changed, _) = sparse_apply_row(&src, &mut actual, value);
                        assert_eq!(actual, expected, "width={width} value={value}");
                        assert_eq!(changed, count, "width={width} value={value}");
                    }
                }
                // All-set rows saturate every lane count.
                let src = vec![255u8; 255 * 64 + 5];
                let mut dst = vec![0u8; src.len()];
                assert_eq!(sparse_apply_row(&src, &mut dst, 255).0, src.len() as u32);
            },
        );
    }
}
