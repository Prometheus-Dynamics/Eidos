//! Motion highlighting on the shared vector lanes.
//!
//! Masked pixels (mask byte nonzero) blend their color channels with the
//! highlight color; alpha and unmasked pixels are left as they were. Each
//! blend is the scalar rule lane by lane, so every backend is byte-identical
//! to `eidos_frame`'s packed highlight rows.

use crate::{HighlightColor, MotionHighlightBlendMode};
use eidos_core::CvBackendKind;
use eidos_frame::PackedChannels;
use eidos_frame::vector::{I16x, Lane1, MAX_LANES, U8Kernel, U8x, dispatch};

/// A per-channel blend of a pixel value with the highlight color.
trait Blend: Copy {
    fn apply<W: U8x>(self, value: W, color: W) -> W;
}

#[derive(Clone, Copy)]
struct Replace;

impl Blend for Replace {
    #[inline(always)]
    fn apply<W: U8x>(self, _value: W, color: W) -> W {
        color
    }
}

/// `(value + color) / 2`, rounded down.
#[derive(Clone, Copy)]
struct Average;

impl Blend for Average {
    #[inline(always)]
    fn apply<W: U8x>(self, value: W, color: W) -> W {
        let [v0, v1] = value.widen();
        let [c0, c1] = color.widen();
        W::narrow_sat([
            v0.wrapping_add(c0).shr::<1>(),
            v1.wrapping_add(c1).shr::<1>(),
        ])
    }
}

#[derive(Clone, Copy)]
struct Additive;

impl Blend for Additive {
    #[inline(always)]
    fn apply<W: U8x>(self, value: W, color: W) -> W {
        value.saturating_add(color)
    }
}

/// Highlights `width` pixels of one packed row of `BPP`-byte pixels.
///
/// Every blend is per byte, so the pixels need no channel split: the mask
/// spreads to each pixel's color bytes (never alpha), and the row's bytes
/// blend with the color pattern in memory order.
struct Row<'a, M, const BPP: usize> {
    blend: M,
    /// The color bytes of `MAX_LANES` pixels in memory order, alpha zero.
    pattern: [u8; 4 * MAX_LANES],
    width: usize,
    mask: &'a [u8],
    row: &'a mut [u8],
}

impl<M: Blend, const BPP: usize> Row<'_, M, BPP> {
    /// Blends `W::LANES` pixels from pixel `x`.
    #[inline(always)]
    fn block<W: U8x>(&mut self, x: usize) {
        let active = W::load(&self.mask[x..]).eq_mask(W::splat(0)).not();
        let row = &mut self.row[x * BPP..];
        let mut spread = [0u8; 4 * MAX_LANES];
        if BPP == 3 {
            W::store3([active; 3], &mut spread);
        } else {
            W::store4([active, active, active, W::splat(0)], &mut spread);
        }
        for k in 0..BPP {
            let lanes = &mut row[k * W::LANES..];
            let value = W::load(lanes);
            let color = W::load(&self.pattern[k * W::LANES..]);
            let mask = W::load(&spread[k * W::LANES..]);
            W::select(mask, self.blend.apply(value, color), value).store(lanes);
        }
    }
}

impl<M: Blend, const BPP: usize> U8Kernel for Row<'_, M, BPP> {
    type Output = ();
    #[inline(always)]
    fn run<V: U8x>(mut self) {
        // No overlapping last register: blends are not idempotent in place.
        let full = self.width / V::LANES * V::LANES;
        let mut x = 0;
        while x < full {
            self.block::<V>(x);
            x += V::LANES;
        }
        while x < self.width {
            self.block::<Lane1>(x);
            x += 1;
        }
    }
}

/// Highlights the first `width` pixels of `row` where `mask` is nonzero and
/// returns the backend that ran. `mask` and `row` must hold `width` pixels.
pub(crate) fn highlight_row(
    channels: PackedChannels,
    blend: MotionHighlightBlendMode,
    color: HighlightColor,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
) -> CvBackendKind {
    let bpp = channels.bytes_per_pixel();
    let (red, blue) = match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => (0, 2),
        PackedChannels::Bgr | PackedChannels::Bgra => (2, 0),
    };
    let mut pattern = [0u8; 4 * MAX_LANES];
    for pixel in pattern.chunks_exact_mut(bpp) {
        pixel[red] = color.r;
        pixel[1] = color.g;
        pixel[blue] = color.b;
    }
    macro_rules! run {
        ($blend:expr) => {
            if bpp == 3 {
                run!($blend, 3)
            } else {
                run!($blend, 4)
            }
        };
        ($blend:expr, $bpp:literal) => {
            dispatch(Row::<_, $bpp> {
                blend: $blend,
                pattern,
                width,
                mask: &mask[..width],
                row: &mut row[..width * $bpp],
            })
            .1
        };
    }
    match blend {
        MotionHighlightBlendMode::Replace => run!(Replace),
        MotionHighlightBlendMode::SourceOver => run!(Average),
        MotionHighlightBlendMode::Additive => run!(Additive),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lane_highlight_matches_packed_plans_for_every_layout_blend_and_width() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.motion.highlight_motion",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.motion.highlight_motion",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.motion.highlight_motion",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.motion.highlight_motion",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.motion.highlight_motion",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                let layouts = [
                    PackedChannels::Rgb,
                    PackedChannels::Bgr,
                    PackedChannels::Rgba,
                    PackedChannels::Bgra,
                ];
                let blends = [
                    MotionHighlightBlendMode::Replace,
                    MotionHighlightBlendMode::SourceOver,
                    MotionHighlightBlendMode::Additive,
                ];
                let colors = [
                    HighlightColor { r: 255, g: 0, b: 7 },
                    HighlightColor {
                        r: 0,
                        g: 255,
                        b: 128,
                    },
                    HighlightColor {
                        r: 255,
                        g: 255,
                        b: 255,
                    },
                ];
                for channels in layouts {
                    let bpp = channels.bytes_per_pixel();
                    for width in (0..70).chain([127, 257, 1000]) {
                        let mask: Vec<u8> = (0..width)
                            .map(|x| match (x * 7 + x / 5) % 4 {
                                0 => 0,
                                1 => 1,
                                2 => 255,
                                _ => 0,
                            })
                            .collect();
                        let row: Vec<u8> = (0..width * bpp)
                            .map(|index| match index % 9 {
                                0 => 0,
                                1 => 255,
                                _ => (index * 61 + width) as u8,
                            })
                            .collect();
                        for blend in blends {
                            for color in colors {
                                let mut expected = row.clone();
                                let plan = match blend {
                                    MotionHighlightBlendMode::Replace => {
                                        eidos_frame::MaskHighlightPackedRowPlan::replace
                                    }
                                    MotionHighlightBlendMode::SourceOver => {
                                        eidos_frame::MaskHighlightPackedRowPlan::average
                                    }
                                    MotionHighlightBlendMode::Additive => {
                                        eidos_frame::MaskHighlightPackedRowPlan::additive
                                    }
                                }(
                                    channels, width, color.r, color.g, color.b
                                );
                                plan.apply(&mask, &mut expected);
                                let mut actual = row.clone();
                                highlight_row(channels, blend, color, width, &mask, &mut actual);
                                assert_eq!(
                                    actual, expected,
                                    "{channels:?} {blend:?} width {width}"
                                );
                            }
                        }
                    }
                }
            },
        );
    }
}
