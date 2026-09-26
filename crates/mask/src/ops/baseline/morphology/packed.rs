use crate::{BitMaskImage, EidosResult};
use eidos_core::EidosError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PackedRectMode {
    Erode,
    Dilate,
}

/// Applies a radius-1 or radius-2 rectangular operation directly to packed
/// mask words. The source is treated as zero outside its visible extent, which
/// matches the byte-mask border contract for both dilation and erosion.
pub(crate) fn morphology_rect_packed_pass(
    src: &BitMaskImage,
    dst: &mut BitMaskImage,
    radius: usize,
    mode: PackedRectMode,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    validate_packed_rect_radius(radius)?;
    dst.reset_dimensions_for_overwrite(src.width, src.height);

    match (radius, mode) {
        (1, PackedRectMode::Erode) => morphology_rect_packed_pass_impl::<1, false>(src, dst),
        (1, PackedRectMode::Dilate) => morphology_rect_packed_pass_impl::<1, true>(src, dst),
        (2, PackedRectMode::Erode) => morphology_rect_packed_pass_impl::<2, false>(src, dst),
        (2, PackedRectMode::Dilate) => morphology_rect_packed_pass_impl::<2, true>(src, dst),
        _ => unreachable!("packed morphology radius was validated"),
    }

    Ok(eidos_frame::row_execution::ExecutionSummary::serial())
}

fn morphology_rect_packed_pass_impl<const RADIUS: usize, const DILATE: bool>(
    src: &BitMaskImage,
    dst: &mut BitMaskImage,
) {
    debug_assert!((1..=2).contains(&RADIUS));

    let row_words = src.row_words;
    let height = src.height as usize;
    if row_words == 0 || height == 0 {
        return;
    }

    let tail_mask = packed_tail_mask(src.width as usize);
    for y in 0..height {
        let dst_start = y * row_words;
        morphology_rect_packed_row_const::<RADIUS, DILATE>(
            src,
            y,
            tail_mask,
            &mut dst.words[dst_start..dst_start + row_words],
        );
    }
}

/// Computes `dilate(src) - erode(src)` while each packed source word is hot.
pub(crate) fn morphology_rect_packed_gradient(
    src: &BitMaskImage,
    dst: &mut BitMaskImage,
    radius: usize,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    validate_packed_rect_radius(radius)?;
    dst.reset_dimensions_for_overwrite(src.width, src.height);

    match radius {
        1 => morphology_rect_packed_gradient_impl::<1>(src, dst),
        2 => morphology_rect_packed_gradient_impl::<2>(src, dst),
        _ => unreachable!("packed morphology radius was validated"),
    }

    Ok(eidos_frame::row_execution::ExecutionSummary::serial())
}

fn morphology_rect_packed_gradient_impl<const RADIUS: usize>(
    src: &BitMaskImage,
    dst: &mut BitMaskImage,
) {
    debug_assert!((1..=2).contains(&RADIUS));

    let row_words = src.row_words;
    let height = src.height as usize;
    if row_words == 0 || height == 0 {
        return;
    }

    let tail_mask = packed_tail_mask(src.width as usize);
    for y in 0..height {
        let dst_start = y * row_words;
        morphology_rect_packed_gradient_row_const::<RADIUS>(
            src,
            y,
            tail_mask,
            &mut dst.words[dst_start..dst_start + row_words],
        );
    }
}

/// Computes the binary-mask subtraction `lhs - rhs` into a reusable packed
/// destination. All three images must be logically distinct at the call site.
pub(crate) fn subtract_packed_masks(
    lhs: &BitMaskImage,
    rhs: &BitMaskImage,
    dst: &mut BitMaskImage,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    validate_same_packed_dimensions(lhs, rhs)?;
    dst.reset_dimensions_for_overwrite(lhs.width, lhs.height);
    for index in 0..lhs.words.len() {
        dst.words[index] = lhs.words[index] & !rhs.words[index];
    }
    // `lhs` is already tail-canonical, and subtraction can only clear its
    // bits, so a separate per-row tail masking pass cannot change the result.
    Ok(eidos_frame::row_execution::ExecutionSummary::serial())
}

#[inline]
fn morphology_rect_packed_row_const<const RADIUS: usize, const DILATE: bool>(
    src: &BitMaskImage,
    y: usize,
    tail_mask: u64,
    dst: &mut [u64],
) {
    let row_words = src.row_words;
    debug_assert_eq!(dst.len(), row_words);
    if row_words == 0 {
        return;
    }

    let mut previous = 0;
    let mut current = vertical_reduce_const::<RADIUS, DILATE>(src, y, 0);
    let mut next = if row_words > 1 {
        vertical_reduce_const::<RADIUS, DILATE>(src, y, 1)
    } else {
        0
    };
    for word_index in 0..row_words {
        let mut value = horizontal_reduce_const::<RADIUS, DILATE>(previous, current, next);
        if word_index + 1 == row_words {
            value &= tail_mask;
        }
        dst[word_index] = value;

        previous = current;
        current = next;
        next = if word_index + 2 < row_words {
            vertical_reduce_const::<RADIUS, DILATE>(src, y, word_index + 2)
        } else {
            0
        };
    }
}

#[inline]
fn morphology_rect_packed_gradient_row_const<const RADIUS: usize>(
    src: &BitMaskImage,
    y: usize,
    tail_mask: u64,
    dst: &mut [u64],
) {
    let row_words = src.row_words;
    debug_assert_eq!(dst.len(), row_words);
    if row_words == 0 {
        return;
    }

    let mut previous = (0, 0);
    let mut current = vertical_extrema_const::<RADIUS>(src, y, 0);
    let mut next = if row_words > 1 {
        vertical_extrema_const::<RADIUS>(src, y, 1)
    } else {
        (0, 0)
    };
    for word_index in 0..row_words {
        let dilated = horizontal_reduce_const::<RADIUS, true>(previous.0, current.0, next.0);
        let eroded = horizontal_reduce_const::<RADIUS, false>(previous.1, current.1, next.1);
        let mut value = dilated & !eroded;
        if word_index + 1 == row_words {
            value &= tail_mask;
        }
        dst[word_index] = value;

        previous = current;
        current = next;
        next = if word_index + 2 < row_words {
            vertical_extrema_const::<RADIUS>(src, y, word_index + 2)
        } else {
            (0, 0)
        };
    }
}

#[inline(always)]
fn vertical_reduce_const<const RADIUS: usize, const DILATE: bool>(
    src: &BitMaskImage,
    y: usize,
    word_index: usize,
) -> u64 {
    let height = src.height as usize;
    if !DILATE && (y < RADIUS || y + RADIUS >= height) {
        return 0;
    }

    let center = src.words[y * src.row_words + word_index];
    if DILATE {
        let mut value = center;
        if y >= 1 {
            value |= src.words[(y - 1) * src.row_words + word_index];
        }
        if y + 1 < height {
            value |= src.words[(y + 1) * src.row_words + word_index];
        }
        if RADIUS == 2 {
            if y >= 2 {
                value |= src.words[(y - 2) * src.row_words + word_index];
            }
            if y + 2 < height {
                value |= src.words[(y + 2) * src.row_words + word_index];
            }
        }
        value
    } else {
        let mut value = center
            & src.words[(y - 1) * src.row_words + word_index]
            & src.words[(y + 1) * src.row_words + word_index];
        if RADIUS == 2 {
            value &= src.words[(y - 2) * src.row_words + word_index]
                & src.words[(y + 2) * src.row_words + word_index];
        }
        value
    }
}

/// Returns vertical dilation and erosion values together, sharing source loads.
#[inline(always)]
fn vertical_extrema_const<const RADIUS: usize>(
    src: &BitMaskImage,
    y: usize,
    word_index: usize,
) -> (u64, u64) {
    (
        vertical_reduce_const::<RADIUS, true>(src, y, word_index),
        vertical_reduce_const::<RADIUS, false>(src, y, word_index),
    )
}

#[inline(always)]
fn horizontal_reduce_const<const RADIUS: usize, const DILATE: bool>(
    previous: u64,
    current: u64,
    next: u64,
) -> u64 {
    let left_one = (current << 1) | (previous >> 63);
    let right_one = (current >> 1) | (next << 63);
    let mut value = if DILATE {
        current | left_one | right_one
    } else {
        current & left_one & right_one
    };
    if RADIUS == 2 {
        let left_two = (current << 2) | (previous >> 62);
        let right_two = (current >> 2) | (next << 62);
        if DILATE {
            value |= left_two | right_two;
        } else {
            value &= left_two & right_two;
        }
    }
    value
}

#[inline]
fn packed_tail_mask(width: usize) -> u64 {
    let tail_bits = width & 63;
    if tail_bits == 0 {
        u64::MAX
    } else {
        (1u64 << tail_bits) - 1
    }
}

fn validate_packed_rect_radius(radius: usize) -> EidosResult<()> {
    if (1..=2).contains(&radius) {
        Ok(())
    } else {
        Err(EidosError::InvalidFrameDescriptor {
            reason: "packed rectangular morphology supports radius one or two",
        })
    }
}

fn validate_same_packed_dimensions(lhs: &BitMaskImage, rhs: &BitMaskImage) -> EidosResult<()> {
    if lhs.width == rhs.width
        && lhs.height == rhs.height
        && lhs.row_words == rhs.row_words
        && lhs.words.len() == rhs.words.len()
    {
        Ok(())
    } else {
        Err(EidosError::IncompatibleFrames {
            reason: "packed morphology mask dimensions differ",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn packed(width: usize, height: usize, active: impl Fn(usize, usize) -> bool) -> BitMaskImage {
        let mut image = BitMaskImage::new(width as u32, height as u32);
        for y in 0..height {
            for x in 0..width {
                if active(x, y) {
                    image.words[y * image.row_words + (x >> 6)] |= 1u64 << (x & 63);
                }
            }
        }
        image
    }

    fn bit(image: &BitMaskImage, x: usize, y: usize) -> bool {
        image.words[y * image.row_words + (x >> 6)] & (1u64 << (x & 63)) != 0
    }

    fn oracle(src: &BitMaskImage, x: usize, y: usize, radius: usize, dilate: bool) -> bool {
        let width = src.width as usize;
        let height = src.height as usize;
        if !dilate && (x < radius || y < radius || x + radius >= width || y + radius >= height) {
            return false;
        }
        let mut result = !dilate;
        for yy in y.saturating_sub(radius)..=(y + radius).min(height - 1) {
            for xx in x.saturating_sub(radius)..=(x + radius).min(width - 1) {
                if dilate {
                    result |= bit(src, xx, yy);
                } else {
                    result &= bit(src, xx, yy);
                }
            }
        }
        result
    }

    #[test]
    fn packed_rect_pass_matches_oracle_across_word_tails() {
        for width in [1usize, 2, 3, 63, 64, 65, 66, 127, 128, 129] {
            let height = 9;
            let src = packed(width, height, |x, y| {
                (x * 7 + y * 11) % 13 != 0 && (x + y * 5) % 17 != 3
            });
            for radius in [1usize, 2] {
                for (mode, dilate) in [
                    (PackedRectMode::Erode, false),
                    (PackedRectMode::Dilate, true),
                ] {
                    let mut dst = BitMaskImage::default();
                    morphology_rect_packed_pass(&src, &mut dst, radius, mode)
                        .expect("packed morphology");
                    for y in 0..height {
                        for x in 0..width {
                            assert_eq!(
                                bit(&dst, x, y),
                                oracle(&src, x, y, radius, dilate),
                                "width={width} radius={radius} dilate={dilate} x={x} y={y}"
                            );
                        }
                    }
                    if width % 64 != 0 {
                        for y in 0..height {
                            let invalid =
                                dst.words[y * dst.row_words + dst.row_words - 1] >> (width % 64);
                            assert_eq!(invalid, 0, "tail width {width}, row {y}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn packed_gradient_and_subtraction_match_boolean_algebra() {
        let width = 129;
        let height = 11;
        let src = packed(width, height, |x, y| (x + y * 19) % 7 < 4);
        for radius in [1usize, 2] {
            let mut eroded = BitMaskImage::default();
            let mut dilated = BitMaskImage::default();
            let mut expected = BitMaskImage::default();
            let mut gradient = BitMaskImage::default();
            morphology_rect_packed_pass(&src, &mut eroded, radius, PackedRectMode::Erode)
                .expect("erode");
            morphology_rect_packed_pass(&src, &mut dilated, radius, PackedRectMode::Dilate)
                .expect("dilate");
            subtract_packed_masks(&dilated, &eroded, &mut expected).expect("subtract");
            morphology_rect_packed_gradient(&src, &mut gradient, radius).expect("gradient");
            assert_eq!(gradient, expected, "radius {radius}");
        }
    }
}
