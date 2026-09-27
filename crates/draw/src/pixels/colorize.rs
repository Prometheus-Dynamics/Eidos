//! Per-pixel pseudo-coloring on the vector layer: heat maps and label maps
//! computed in registers, then blended like a constant color.
//!
//! Both split packed pixels into channel registers, so callers take these
//! routes only where [`eidos_frame::vector::fast_channel_split`] holds.

use super::vector::{Blend, ColorBlend, ColorOp, Fill, weighted};
use crate::HeatMapColorMap;
use eidos_core::CvBackendKind;
use eidos_frame::PackedChannels;
use eidos_frame::vector::{I16x, I32x, Lane1, U8Kernel, U8x, dispatch};

/// Adds `(color * alpha + 127) / 255` with saturation and forces `opaque`.
#[derive(Clone, Copy)]
struct AddWeighted {
    alpha: i16,
}

impl ColorOp for AddWeighted {
    #[inline(always)]
    fn apply<V: U8x>(self, dst: V, color: V, opaque: V) -> V {
        let alpha = V::I16::splat(self.alpha);
        dst.saturating_add(weighted::<V>(color, [alpha, alpha]))
            .or(opaque)
    }
}

/// How computed colors land in one packed layout.
#[derive(Clone, Copy)]
pub(crate) struct Colorize {
    /// For each of the first three pixel bytes, which of `[r, g, b]` it holds.
    order: [usize; 3],
    bpp: usize,
    blend: ColorBlend,
    /// The alpha of every computed color.
    alpha: u8,
}

impl Colorize {
    pub(crate) fn new(channels: PackedChannels, blend: ColorBlend, alpha: u8) -> Self {
        let order = match channels {
            PackedChannels::Rgb | PackedChannels::Rgba => [0, 1, 2],
            PackedChannels::Bgr | PackedChannels::Bgra => [2, 1, 0],
        };
        Self {
            order,
            bpp: channels.bytes_per_pixel(),
            blend,
            alpha,
        }
    }
}

/// A source of per-lane `[r, g, b]` colors, and which lanes are written.
trait ColorSource: Copy {
    /// Bytes of source data per pixel.
    const BYTES: usize;
    /// The colors of one register of pixels, and a mask of the pixels to
    /// write, or `None` to write all of them.
    fn colors<V: U8x>(self, src: &[u8]) -> ([V; 3], Option<V>);
}

/// Colorizes the first `width` pixels of `row` from `src` and returns the
/// backend that ran.
fn colorize_row<S: ColorSource>(
    source: S,
    colorize: Colorize,
    width: usize,
    src: &[u8],
    row: &mut [u8],
) -> CvBackendKind {
    struct Job<'a, S> {
        source: S,
        colorize: Colorize,
        src: &'a [u8],
        row: &'a mut [u8],
    }
    impl<S: ColorSource> U8Kernel for Job<'_, S> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            let Self {
                source,
                colorize,
                src,
                row,
            } = self;
            let alpha = i16::from(colorize.alpha);
            match (colorize.blend, colorize.bpp) {
                (ColorBlend::Replace, 3) => {
                    colorize_lanes::<V, S, _, 3>(source, Fill, colorize, src, row);
                }
                (ColorBlend::Replace, _) => {
                    colorize_lanes::<V, S, _, 4>(source, Fill, colorize, src, row);
                }
                (ColorBlend::SourceOver, 3) => {
                    colorize_lanes::<V, S, _, 3>(source, Blend { alpha }, colorize, src, row);
                }
                (ColorBlend::SourceOver, _) => {
                    colorize_lanes::<V, S, _, 4>(source, Blend { alpha }, colorize, src, row);
                }
                (ColorBlend::Additive, 3) => {
                    colorize_lanes::<V, S, _, 3>(source, AddWeighted { alpha }, colorize, src, row);
                }
                (ColorBlend::Additive, _) => {
                    colorize_lanes::<V, S, _, 4>(source, AddWeighted { alpha }, colorize, src, row);
                }
            }
        }
    }
    let pixels = width
        .min(src.len() / S::BYTES)
        .min(row.len() / colorize.bpp);
    dispatch(Job {
        source,
        colorize,
        src: &src[..pixels * S::BYTES],
        row: &mut row[..pixels * colorize.bpp],
    })
    .1
}

#[inline(always)]
fn colorize_lanes<V: U8x, S: ColorSource, O: ColorOp, const BPP: usize>(
    source: S,
    op: O,
    colorize: Colorize,
    src: &[u8],
    row: &mut [u8],
) {
    let full = src.len() / (S::BYTES * V::LANES) * V::LANES;
    let (src_blocks, src_tail) = src.split_at(full * S::BYTES);
    let (row_blocks, row_tail) = row.split_at_mut(full * BPP);
    for (src, pixels) in src_blocks
        .chunks_exact(S::BYTES * V::LANES)
        .zip(row_blocks.chunks_exact_mut(BPP * V::LANES))
    {
        colorize_block::<V, S, O, BPP>(source, op, colorize, src, pixels);
    }
    for (src, pixel) in src_tail
        .chunks_exact(S::BYTES)
        .zip(row_tail.chunks_exact_mut(BPP))
    {
        colorize_block::<Lane1, S, O, BPP>(source, op, colorize, src, pixel);
    }
}

#[inline(always)]
fn colorize_block<V: U8x, S: ColorSource, O: ColorOp, const BPP: usize>(
    source: S,
    op: O,
    colorize: Colorize,
    src: &[u8],
    pixels: &mut [u8],
) {
    let (rgb, write) = source.colors::<V>(src);
    let [c0, c1, c2] = [
        rgb[colorize.order[0]],
        rgb[colorize.order[1]],
        rgb[colorize.order[2]],
    ];
    // A replace writes the color's alpha; the blends force alpha to 255.
    let replace = matches!(colorize.blend, ColorBlend::Replace);
    let (alpha, opaque) = if replace {
        (V::splat(colorize.alpha), V::splat(0))
    } else {
        (V::splat(0), V::splat(u8::MAX))
    };
    let zero = V::splat(0);
    if BPP == 3 {
        let [d0, d1, d2] = if replace && write.is_none() {
            [zero; 3]
        } else {
            V::load3(pixels)
        };
        let mut out = [
            op.apply(d0, c0, zero),
            op.apply(d1, c1, zero),
            op.apply(d2, c2, zero),
        ];
        if let Some(write) = write {
            out = [
                V::select(write, out[0], d0),
                V::select(write, out[1], d1),
                V::select(write, out[2], d2),
            ];
        }
        V::store3(out, pixels);
    } else {
        let [d0, d1, d2, d3] = if replace && write.is_none() {
            [zero; 4]
        } else {
            V::load4(pixels)
        };
        let mut out = [
            op.apply(d0, c0, zero),
            op.apply(d1, c1, zero),
            op.apply(d2, c2, zero),
            op.apply(d3, alpha, opaque),
        ];
        if let Some(write) = write {
            out = [
                V::select(write, out[0], d0),
                V::select(write, out[1], d1),
                V::select(write, out[2], d2),
                V::select(write, out[3], d3),
            ];
        }
        V::store4(out, pixels);
    }
}

/// Heat-map values that are already normalized (`min_value` 0, `max_value`
/// 255), colored by one color map.
#[derive(Clone, Copy)]
struct HeatColors(HeatMapColorMap);

impl ColorSource for HeatColors {
    const BYTES: usize = 1;

    #[inline(always)]
    fn colors<V: U8x>(self, src: &[u8]) -> ([V; 3], Option<V>) {
        let value = V::load(src);
        let colors = match self.0 {
            HeatMapColorMap::Grayscale => [value, value, value],
            HeatMapColorMap::BlueRed => [value, V::splat(0), value.not()],
        };
        (colors, None)
    }
}

/// Colorizes one heat-map row whose style normalizes values to themselves.
#[inline(never)]
pub(crate) fn heat_map_row(
    color_map: HeatMapColorMap,
    colorize: Colorize,
    width: usize,
    heat: &[u8],
    row: &mut [u8],
) -> CvBackendKind {
    colorize_row(HeatColors(color_map), colorize, width, heat, row)
}

/// Nonzero labels hashed to colors; label 0 is left untouched.
#[derive(Clone, Copy)]
struct LabelColors;

impl ColorSource for LabelColors {
    const BYTES: usize = 4;

    #[inline(always)]
    fn colors<V: U8x>(self, src: &[u8]) -> ([V; 3], Option<V>) {
        let [b0, b1, b2, b3] = V::load4(src);
        let labelled = b0.or(b1).or(b2).or(b3).eq_mask(V::splat(0)).not();
        let [b0_low, b0_high] = b0.widen();
        let [b1_low, b1_high] = b1.widen();
        let [b2_low, b2_high] = b2.widen();
        let [b3_low, b3_high] = b3.widen();
        let low = half_rgb([b0_low, b1_low, b2_low, b3_low]);
        let high = half_rgb([b0_high, b1_high, b2_high, b3_high]);
        let floor = V::splat(32);
        let rgb = [
            V::narrow_sat([low[0], high[0]]).max(floor),
            V::narrow_sat([low[1], high[1]]).max(floor),
            V::narrow_sat([low[2], high[2]]).max(floor),
        ];
        (rgb, Some(labelled))
    }
}

/// [`label_rgb`] over one widened half of a register.
#[inline(always)]
fn half_rgb<I: I16x>(bytes: [I; 4]) -> [I; 3] {
    let [b0_low, b0_high] = bytes[0].widen();
    let [b1_low, b1_high] = bytes[1].widen();
    let [b2_low, b2_high] = bytes[2].widen();
    let [b3_low, b3_high] = bytes[3].widen();
    let low = label_rgb([b0_low, b1_low, b2_low, b3_low]);
    let high = label_rgb([b0_high, b1_high, b2_high, b3_high]);
    [
        I::narrow_sat([low[0], high[0]]),
        I::narrow_sat([low[1], high[1]]),
        I::narrow_sat([low[2], high[2]]),
    ]
}

/// The `[r, g, b]` of `label_color` for little-endian label bytes, before
/// the floor of 32.
#[inline(always)]
fn label_rgb<I: I32x>(bytes: [I; 4]) -> [I; 3] {
    let label = bytes[0]
        .or(bytes[1].shl::<8>())
        .or(bytes[2].shl::<16>())
        .or(bytes[3].shl::<24>());
    let value = label.wrapping_mul(I::splat(0x9E37_79B9_u32 as i32));
    let low_byte = I::splat(0xFF);
    [
        value.shr::<16>().and(low_byte),
        value.shr::<8>().xor(value.shr::<24>()).and(low_byte),
        value.xor(value.shr::<16>()).and(low_byte),
    ]
}

/// Colorizes one row of labels, given as little-endian bytes.
#[inline(never)]
pub(crate) fn label_map_row(
    colorize: Colorize,
    width: usize,
    labels: &[u8],
    row: &mut [u8],
) -> CvBackendKind {
    colorize_row(LabelColors, colorize, width, labels, row)
}
