use super::vector::{vector_reduction, yuyv_luma_and_downsample_rows};
use super::{copy_yuyv_luma_row, downsample_2x2_row, pack_u8_from_u16_lanes};
use crate::{EidosResult, LumaFrame};
use eidos_core::CvBackendKind;
use eidos_core::EidosError;
use eidos_core::FrameLeaseCompat as _;
use eidos_frame::{LumaRow, LumaRows, LumaSourceKind};

/// Builds levels zero and one together when both destinations are tight,
/// on Rayon bands of row pairs when `parallel`.
///
/// The public pyramid remains modular: this only fuses the two private row
/// traversals so level zero is not written to memory and then read back cold.
/// Padded or degenerate destinations retain the regular two-stage path.
pub(super) fn try_build_first_two_levels(
    src: &LumaRows<'_>,
    level_zero: &mut LumaFrame,
    level_one: &mut LumaFrame,
    parallel: bool,
) -> EidosResult<bool> {
    let width = src.width();
    let height = src.len();
    if width < 2 || height < 2 {
        return Ok(false);
    }

    let reduced_width = width / 2;
    let reduced_height = height / 2;
    let level_zero_len = width
        .checked_mul(height)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "image pyramid level-zero size overflowed",
        })?;
    let level_one_len =
        reduced_width
            .checked_mul(reduced_height)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "image pyramid level-one size overflowed",
            })?;

    let Some(mut level_zero_data) = level_zero
        .as_frame_mut()
        .try_as_contiguous_visible_plane_mut(0)?
    else {
        return Ok(false);
    };
    let Some(mut level_one_data) = level_one
        .as_frame_mut()
        .try_as_contiguous_visible_plane_mut(0)?
    else {
        return Ok(false);
    };
    let level_zero_data = level_zero_data.data();
    let level_one_data = level_one_data.data();
    if level_zero_data.len() != level_zero_len || level_one_data.len() != level_one_len {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "fused image pyramid destination dimensions do not match the source",
        });
    }

    match src.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => fuse_row_pairs(
            src,
            level_zero_data,
            level_one_data,
            parallel,
            fuse_native_pair,
        )?,
        LumaSourceKind::Yuyv => fuse_row_pairs(
            src,
            level_zero_data,
            level_one_data,
            parallel,
            fuse_yuyv_pair,
        )?,
        LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_) => fuse_row_pairs(
            src,
            level_zero_data,
            level_one_data,
            parallel,
            fuse_packed_pair,
        )?,
    }

    if !height.is_multiple_of(2) {
        let src_row = src.row(height - 1)?;
        let dst_start = (height - 1) * width;
        copy_luma_row(src_row, &mut level_zero_data[dst_start..dst_start + width])?;
    }
    Ok(true)
}

/// Runs `kernel` over every source row pair: the two level-zero rows and
/// the level-one row it writes. With `parallel`, contiguous bands of pairs
/// run on Rayon (each band's rows are disjoint in both levels); the rows
/// note their backends into the caller's tally either way.
fn fuse_row_pairs<F>(
    src: &LumaRows<'_>,
    level_zero: &mut [u8],
    level_one: &mut [u8],
    parallel: bool,
    kernel: F,
) -> EidosResult<()>
where
    F: Fn(LumaRow<'_>, LumaRow<'_>, &mut [u8], &mut [u8], &mut [u8]) -> EidosResult<()> + Sync,
{
    let width = src.width();
    let reduced_width = width / 2;
    let pairs = src.len() / 2;
    let zero = &mut level_zero[..pairs * 2 * width];
    let one = &mut level_one[..pairs * reduced_width];
    let band = |first_pair: usize, zero: &mut [u8], one: &mut [u8]| -> EidosResult<()> {
        for (offset, (pair, reduced_dst)) in zero
            .chunks_mut(2 * width)
            .zip(one.chunks_mut(reduced_width))
            .enumerate()
        {
            let source_y = (first_pair + offset) * 2;
            let (top_dst, bottom_dst) = pair.split_at_mut(width);
            kernel(
                src.row(source_y)?,
                src.row(source_y + 1)?,
                top_dst,
                bottom_dst,
                reduced_dst,
            )?;
        }
        Ok(())
    };
    #[cfg(feature = "rayon")]
    if parallel && pairs > 1 {
        use rayon::prelude::*;
        let band_pairs = pairs
            .div_ceil(rayon::current_num_threads().saturating_mul(4).max(1))
            .max(1);
        let tally = eidos_frame::backend_tally::capture();
        return zero
            .par_chunks_mut(band_pairs * 2 * width)
            .zip(one.par_chunks_mut(band_pairs * reduced_width))
            .enumerate()
            .try_for_each_init(
                || tally.enter(),
                |_tally, (index, (zero, one))| band(index * band_pairs, zero, one),
            );
    }
    let _ = parallel;
    band(0, zero, one)
}

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
fn fuse_native_pair(
    top: LumaRow<'_>,
    bottom: LumaRow<'_>,
    top_dst: &mut [u8],
    bottom_dst: &mut [u8],
    reduced_dst: &mut [u8],
) -> EidosResult<()> {
    let width = top_dst.len();
    let top = top
        .data()
        .get(..width)
        .ok_or_else(|| EidosError::InvalidFrameDescriptor {
            reason: "native luma row is shorter than pyramid level width",
        })?;
    let bottom = bottom
        .data()
        .get(..width)
        .ok_or_else(|| EidosError::InvalidFrameDescriptor {
            reason: "native luma row is shorter than pyramid level width",
        })?;
    if vector_reduction() {
        top_dst.copy_from_slice(top);
        bottom_dst.copy_from_slice(bottom);
        downsample_2x2_row(top, bottom, width, reduced_dst);
    } else {
        copy_and_downsample_native_pair(top, bottom, top_dst, bottom_dst, reduced_dst);
        eidos_frame::backend_tally::note(CvBackendKind::ScalarSpecialized, reduced_dst.len());
    }
    Ok(())
}

#[inline]
fn copy_and_downsample_native_pair(
    top: &[u8],
    bottom: &[u8],
    top_dst: &mut [u8],
    bottom_dst: &mut [u8],
    reduced_dst: &mut [u8],
) {
    const EVEN_BYTES: u64 = 0x00ff_00ff_00ff_00ff;
    const ROUNDING_BIAS: u64 = 0x0002_0002_0002_0002;

    let width = top_dst.len();
    let word_end = width / 8 * 8;
    let mut x = 0usize;
    while x < word_end {
        let top_word =
            u64::from_le_bytes(top[x..x + 8].try_into().expect("eight-byte top luma block"));
        let bottom_word = u64::from_le_bytes(
            bottom[x..x + 8]
                .try_into()
                .expect("eight-byte bottom luma block"),
        );
        top_dst[x..x + 8].copy_from_slice(&top_word.to_le_bytes());
        bottom_dst[x..x + 8].copy_from_slice(&bottom_word.to_le_bytes());

        let sums = (top_word & EVEN_BYTES)
            + ((top_word >> 8) & EVEN_BYTES)
            + (bottom_word & EVEN_BYTES)
            + ((bottom_word >> 8) & EVEN_BYTES)
            + ROUNDING_BIAS;
        let packed = pack_u8_from_u16_lanes((sums >> 2) & EVEN_BYTES);
        let reduced_x = x / 2;
        reduced_dst[reduced_x..reduced_x + 4].copy_from_slice(&packed.to_le_bytes());
        x += 8;
    }

    top_dst[x..].copy_from_slice(&top[x..width]);
    bottom_dst[x..].copy_from_slice(&bottom[x..width]);
    for (reduced_x, out) in reduced_dst.iter_mut().enumerate().skip(x / 2) {
        let source_x = reduced_x * 2;
        let sum = u32::from(top[source_x])
            + u32::from(top[source_x + 1])
            + u32::from(bottom[source_x])
            + u32::from(bottom[source_x + 1]);
        *out = ((sum + 2) / 4) as u8;
    }
}

fn fuse_yuyv_pair(
    top: LumaRow<'_>,
    bottom: LumaRow<'_>,
    top_dst: &mut [u8],
    bottom_dst: &mut [u8],
    reduced_dst: &mut [u8],
) -> EidosResult<()> {
    let width = top_dst.len();
    let required = width
        .checked_mul(2)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "YUYV luma row byte count overflowed",
        })?;
    let top = top
        .data()
        .get(..required)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "YUYV row is shorter than pyramid level width",
        })?;
    let bottom = bottom
        .data()
        .get(..required)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "YUYV row is shorter than pyramid level width",
        })?;
    if vector_reduction() {
        let (columns, backend) =
            yuyv_luma_and_downsample_rows(top, bottom, top_dst, bottom_dst, reduced_dst);
        crate::backend::note_vector_row(backend, reduced_dst.len(), columns);
    } else {
        copy_and_downsample_yuyv_pair(top, bottom, top_dst, bottom_dst, reduced_dst);
        eidos_frame::backend_tally::note(CvBackendKind::ScalarSpecialized, reduced_dst.len());
    }
    Ok(())
}

#[inline]
fn copy_and_downsample_yuyv_pair(
    top: &[u8],
    bottom: &[u8],
    top_dst: &mut [u8],
    bottom_dst: &mut [u8],
    reduced_dst: &mut [u8],
) {
    const EVEN_BYTES: u64 = 0x00ff_00ff_00ff_00ff;
    const TWO_LANES: u64 = 0x0000_0000_00ff_00ff;
    const ROUNDING_BIAS: u64 = 0x0000_0000_0002_0002;

    let width = top_dst.len();
    let word_end = width / 4 * 4;
    let mut x = 0usize;
    while x < word_end {
        let source_x = x * 2;
        let top_word = u64::from_le_bytes(
            top[source_x..source_x + 8]
                .try_into()
                .expect("eight-byte top YUYV block"),
        );
        let bottom_word = u64::from_le_bytes(
            bottom[source_x..source_x + 8]
                .try_into()
                .expect("eight-byte bottom YUYV block"),
        );
        let top_luma = pack_u8_from_u16_lanes(top_word & EVEN_BYTES);
        let bottom_luma = pack_u8_from_u16_lanes(bottom_word & EVEN_BYTES);
        top_dst[x..x + 4].copy_from_slice(&top_luma.to_le_bytes());
        bottom_dst[x..x + 4].copy_from_slice(&bottom_luma.to_le_bytes());

        let top_luma = u64::from(top_luma);
        let bottom_luma = u64::from(bottom_luma);
        let sums = (top_luma & TWO_LANES)
            + ((top_luma >> 8) & TWO_LANES)
            + (bottom_luma & TWO_LANES)
            + ((bottom_luma >> 8) & TWO_LANES)
            + ROUNDING_BIAS;
        let packed = pack_u8_from_u16_lanes((sums >> 2) & TWO_LANES) as u16;
        let reduced_x = x / 2;
        reduced_dst[reduced_x..reduced_x + 2].copy_from_slice(&packed.to_le_bytes());
        x += 4;
    }

    for pixel in x..width {
        top_dst[pixel] = top[pixel * 2];
        bottom_dst[pixel] = bottom[pixel * 2];
    }
    for (reduced_x, out) in reduced_dst.iter_mut().enumerate().skip(x / 2) {
        let source_x = reduced_x * 4;
        let sum = u32::from(top[source_x])
            + u32::from(top[source_x + 2])
            + u32::from(bottom[source_x])
            + u32::from(bottom[source_x + 2]);
        *out = ((sum + 2) / 4) as u8;
    }
}

fn fuse_packed_pair(
    top: LumaRow<'_>,
    bottom: LumaRow<'_>,
    top_dst: &mut [u8],
    bottom_dst: &mut [u8],
    reduced_dst: &mut [u8],
) -> EidosResult<()> {
    copy_luma_row(top, top_dst)?;
    copy_luma_row(bottom, bottom_dst)?;
    downsample_2x2_row(top_dst, bottom_dst, top_dst.len(), reduced_dst);
    Ok(())
}

fn copy_luma_row(src: LumaRow<'_>, dst: &mut [u8]) -> EidosResult<()> {
    if src.width() != dst.len() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "pyramid luma row width does not match its destination",
        });
    }
    match src.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            let src = src
                .data()
                .get(..dst.len())
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "native luma row is shorter than pyramid level width",
                })?;
            dst.copy_from_slice(src);
        }
        LumaSourceKind::Yuyv => {
            let required = dst
                .len()
                .checked_mul(2)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "YUYV luma row byte count overflowed",
                })?;
            let src = src
                .data()
                .get(..required)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "YUYV row is shorter than pyramid level width",
                })?;
            copy_yuyv_luma_row(src, dst);
        }
        LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_) => {
            let copied = src.copy_luma_to(dst)?;
            if copied != dst.len() {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "derived luma row is shorter than pyramid level width",
                });
            }
        }
    }
    Ok(())
}
