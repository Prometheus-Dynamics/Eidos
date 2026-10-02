//! Packed-pixel blends on the vector layer.
//!
//! A constant color over a span is a byte pattern with the pixel's period,
//! so spans run on raw bytes on every backend. Per-pixel inputs (a mask, a
//! source alpha) need the pixels split into channel registers, which pays
//! off with the AVX2/NEON shuffles and the `wide` splits
//! ([`packed_vector_route`]).

use crate::Rgba8;
use eidos_core::CvBackendKind;
use eidos_frame::vector::{I16x, Lane1, U8Kernel, U8x, dispatch};
use eidos_frame::{PackedChannels, write_rgba8};

/// The backend [`dispatch`] selects, for routes that are only faster on some
/// backends.
pub(crate) fn dispatched_backend() -> CvBackendKind {
    struct Probe;
    impl U8Kernel for Probe {
        type Output = ();
        fn run<V: U8x>(self) {}
    }
    dispatch(Probe).1
}

/// Whether per-pixel packed blends (mask overlays, heat and label maps) run
/// on the vector layer this frame: with the AVX2 and NEON channel shuffles,
/// and on `wide` where the caller's rule (`wide`) says its split measured
/// faster. SSE2 and the portable arrays keep the scalar pixel writes.
pub(crate) fn packed_vector_route(wide: bool) -> bool {
    match dispatched_backend() {
        CvBackendKind::X86Avx2 | CvBackendKind::Neon => true,
        CvBackendKind::PortableSimd => wide,
        _ => false,
    }
}

/// Lanes of the widest register.
const MAX_LANES: usize = 32;

/// `floor(x / 255)` for `x` in `0..=65534` held as wrapping 16-bit lanes,
/// exact through the rounded blends' largest numerator, 65152.
#[inline(always)]
fn div255<I: I16x>(x: I) -> I {
    let low_byte = I::splat(0xFF);
    let t = x
        .wrapping_add(x.shr::<8>().and(low_byte))
        .wrapping_add(I::splat(1));
    t.shr::<8>().and(low_byte)
}

/// One lane-wise combination of a destination register with a color
/// register. `opaque` is all-ones where the output is forced to 255 (the
/// alpha byte of blended four-channel pixels).
pub(crate) trait ColorOp: Copy {
    /// Whether applying twice equals applying once, so a span's tail can be
    /// one register block overlapping the blocks before it.
    const IDEMPOTENT: bool = false;
    fn apply<V: U8x>(self, dst: V, color: V, opaque: V) -> V;
}

/// Writes the color.
#[derive(Clone, Copy)]
pub(crate) struct Fill;

impl ColorOp for Fill {
    const IDEMPOTENT: bool = true;
    #[inline(always)]
    fn apply<V: U8x>(self, _dst: V, color: V, _opaque: V) -> V {
        color
    }
}

/// Adds the precomputed alpha-weighted color with saturation.
#[derive(Clone, Copy)]
pub(crate) struct Add;

impl ColorOp for Add {
    #[inline(always)]
    fn apply<V: U8x>(self, dst: V, color: V, opaque: V) -> V {
        dst.saturating_add(color).or(opaque)
    }
}

/// `(color * alpha + dst * (255 - alpha) + 127) / 255`.
#[derive(Clone, Copy)]
pub(crate) struct Blend {
    pub(super) alpha: i16,
}

impl ColorOp for Blend {
    #[inline(always)]
    fn apply<V: U8x>(self, dst: V, color: V, opaque: V) -> V {
        let alpha = V::I16::splat(self.alpha);
        let inv = V::I16::splat(255 - self.alpha);
        let round = V::I16::splat(127);
        let [c0, c1] = color.widen();
        let [d0, d1] = dst.widen();
        let out0 = div255(
            c0.wrapping_mul(alpha)
                .wrapping_add(d0.wrapping_mul(inv))
                .wrapping_add(round),
        );
        let out1 = div255(
            c1.wrapping_mul(alpha)
                .wrapping_add(d1.wrapping_mul(inv))
                .wrapping_add(round),
        );
        V::narrow_sat([out0, out1]).or(opaque)
    }
}

/// How a constant color combines with the destination, as the scalar
/// `write_pixel` blends define it.
#[derive(Clone, Copy)]
pub(crate) enum ColorBlend {
    /// Writes every channel, alpha included.
    Replace,
    /// Blends RGB by the color's alpha and writes alpha 255. The color is
    /// neither transparent nor opaque; callers handle those as a no-op and a
    /// replace.
    SourceOver,
    /// Adds the alpha-weighted RGB and writes alpha 255. The color is not
    /// transparent.
    Additive,
}

/// A constant-color operation prepared for one packed layout: the byte
/// pattern of the pixel it writes, and which bytes are forced to 255.
#[derive(Clone, Copy)]
pub(crate) struct PixelPattern {
    bpp: usize,
    color: [u8; 4],
    opaque: [u8; 4],
    blend: ColorBlend,
    alpha: u8,
}

impl PixelPattern {
    pub(crate) fn new(channels: PackedChannels, color: Rgba8, blend: ColorBlend) -> Self {
        let bpp = channels.bytes_per_pixel();
        let mut pixel = [0u8; 4];
        let mut opaque = [0u8; 4];
        match blend {
            ColorBlend::Replace | ColorBlend::SourceOver => {
                write_rgba8(&mut pixel[..bpp], channels, color);
            }
            ColorBlend::Additive => {
                let weighted =
                    |value: u8| ((u16::from(value) * u16::from(color.a) + 127) / 255) as u8;
                let addend = Rgba8 {
                    r: weighted(color.r),
                    g: weighted(color.g),
                    b: weighted(color.b),
                    a: 0,
                };
                write_rgba8(&mut pixel[..bpp], channels, addend);
            }
        }
        if bpp == 4 && !matches!(blend, ColorBlend::Replace) {
            opaque[3] = u8::MAX;
        }
        Self {
            bpp,
            color: pixel,
            opaque,
            blend,
            alpha: color.a,
        }
    }

    /// `pixel` repeated over `N` bytes, whole pixels only.
    #[inline(always)]
    fn repeated<const BPP: usize, const N: usize>(bytes: [u8; 4]) -> [u8; N] {
        let mut pixel = [0u8; BPP];
        pixel.copy_from_slice(&bytes[..BPP]);
        let mut out = [0u8; N];
        for chunk in out.as_chunks_mut::<BPP>().0 {
            *chunk = pixel;
        }
        out
    }
}

/// Applies `pattern` to the first `width` pixels of `row` on the dispatched
/// backend, and returns that backend.
#[inline(never)]
pub(crate) fn pattern_span(pattern: PixelPattern, width: usize, row: &mut [u8]) -> CvBackendKind {
    struct Job<'a> {
        pattern: PixelPattern,
        row: &'a mut [u8],
    }
    impl U8Kernel for Job<'_> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            let Self { pattern, row } = self;
            let blend = Blend {
                alpha: i16::from(pattern.alpha),
            };
            match (pattern.blend, pattern.bpp) {
                (ColorBlend::Replace, 3) => pattern_span_lanes::<V, _, 3>(Fill, pattern, row),
                (ColorBlend::Replace, _) => pattern_span_lanes::<V, _, 4>(Fill, pattern, row),
                (ColorBlend::Additive, 3) => pattern_span_lanes::<V, _, 3>(Add, pattern, row),
                (ColorBlend::Additive, _) => pattern_span_lanes::<V, _, 4>(Add, pattern, row),
                (ColorBlend::SourceOver, 3) => pattern_span_lanes::<V, _, 3>(blend, pattern, row),
                (ColorBlend::SourceOver, _) => pattern_span_lanes::<V, _, 4>(blend, pattern, row),
            }
        }
    }
    let bytes = width.saturating_mul(pattern.bpp).min(row.len());
    let bytes = bytes / pattern.bpp * pattern.bpp;
    dispatch(Job {
        pattern,
        row: &mut row[..bytes],
    })
    .1
}

/// [`pattern_span`] on an already selected lane type. A block of `bpp`
/// registers holds a whole number of pixels, so register `k` of every block
/// sees the same pattern bytes.
#[inline(always)]
fn pattern_span_lanes<V: U8x, O: ColorOp, const BPP: usize>(
    op: O,
    pattern: PixelPattern,
    row: &mut [u8],
) {
    let block = BPP * V::LANES;
    let has_block = row.len() >= block;
    let has_tail = !row.len().is_multiple_of(block);
    let mut blocks = row.chunks_exact_mut(block);
    // Spans shorter than one block skip building the pattern registers. Four
    // bytes divide every register, so four-byte pixels need one register;
    // three-byte pixels repeat every three registers and have no alpha.
    if has_block && BPP == 4 {
        let color = V::load(&PixelPattern::repeated::<4, MAX_LANES>(pattern.color));
        let opaque = V::load(&PixelPattern::repeated::<4, MAX_LANES>(pattern.opaque));
        for block in &mut blocks {
            for lanes in block.chunks_exact_mut(V::LANES) {
                op.apply(V::load(lanes), color, opaque).store(lanes);
            }
        }
    } else if has_block {
        let colors = PixelPattern::repeated::<3, { 3 * MAX_LANES }>(pattern.color);
        let color_regs = [
            V::load(&colors),
            V::load(&colors[V::LANES..]),
            V::load(&colors[2 * V::LANES..]),
        ];
        let opaque = V::splat(0);
        for block in &mut blocks {
            for (k, lanes) in block.chunks_exact_mut(V::LANES).enumerate() {
                op.apply(V::load(lanes), color_regs[k], opaque).store(lanes);
            }
        }
        // A whole-pixel tail of an idempotent op is one last block ending
        // at the span's end: it starts on a pixel, so the pattern lines up.
        if O::IDEMPOTENT && has_tail {
            let start = row.len() - block;
            for (k, lanes) in row[start..].chunks_exact_mut(V::LANES).enumerate() {
                op.apply(V::load(lanes), color_regs[k], opaque).store(lanes);
            }
            return;
        }
    }
    for pixel in blocks.into_remainder().as_chunks_mut::<BPP>().0 {
        for ((value, &color), &opaque) in pixel.iter_mut().zip(&pattern.color).zip(&pattern.opaque)
        {
            *value = op.apply(Lane1(*value), Lane1(color), Lane1(opaque)).0;
        }
    }
}

/// Applies `pattern` to the pixels of `row` whose `mask` byte is nonzero,
/// over the first `width` pixels, and returns the backend that ran.
///
/// Callers take this route only where [`packed_vector_route`] holds.
#[inline(never)]
pub(crate) fn masked_pattern_row(
    pattern: PixelPattern,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
) -> CvBackendKind {
    struct Job<'a> {
        pattern: PixelPattern,
        mask: &'a [u8],
        row: &'a mut [u8],
    }
    impl U8Kernel for Job<'_> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            let Self { pattern, mask, row } = self;
            match (pattern.blend, pattern.bpp) {
                (ColorBlend::Replace, 3) => masked_lanes::<V, _, 3>(Fill, pattern, mask, row),
                (ColorBlend::Replace, _) => masked_lanes::<V, _, 4>(Fill, pattern, mask, row),
                (ColorBlend::Additive, 3) => masked_lanes::<V, _, 3>(Add, pattern, mask, row),
                (ColorBlend::Additive, _) => masked_lanes::<V, _, 4>(Add, pattern, mask, row),
                (ColorBlend::SourceOver, bpp) => {
                    let op = Blend {
                        alpha: i16::from(pattern.alpha),
                    };
                    if bpp == 3 {
                        masked_lanes::<V, _, 3>(op, pattern, mask, row);
                    } else {
                        masked_lanes::<V, _, 4>(op, pattern, mask, row);
                    }
                }
            }
        }
    }
    let pixels = width.min(mask.len()).min(row.len() / pattern.bpp);
    dispatch(Job {
        pattern,
        mask: &mask[..pixels],
        row: &mut row[..pixels * pattern.bpp],
    })
    .1
}

#[inline(always)]
fn masked_lanes<V: U8x, O: ColorOp, const BPP: usize>(
    op: O,
    pattern: PixelPattern,
    mask: &[u8],
    row: &mut [u8],
) {
    let full = mask.len() / V::LANES * V::LANES;
    let (mask_blocks, mask_tail) = mask.split_at(full);
    let (row_blocks, row_tail) = row.split_at_mut(full * BPP);
    for (mask, pixels) in mask_blocks
        .chunks_exact(V::LANES)
        .zip(row_blocks.chunks_exact_mut(BPP * V::LANES))
    {
        masked_block::<V, O, BPP>(op, pattern, V::load(mask), pixels);
    }
    for (mask, pixel) in mask_tail.iter().zip(row_tail.chunks_exact_mut(BPP)) {
        masked_block::<Lane1, O, BPP>(op, pattern, Lane1(*mask), pixel);
    }
}

#[inline(always)]
fn masked_block<V: U8x, O: ColorOp, const BPP: usize>(
    op: O,
    pattern: PixelPattern,
    mask: V,
    pixels: &mut [u8],
) {
    let set = mask.eq_mask(V::splat(0)).not();
    let [c, o] = [pattern.color, pattern.opaque];
    if BPP == 3 {
        let [p0, p1, p2] = V::load3(pixels);
        let out = [
            V::select(set, op.apply(p0, V::splat(c[0]), V::splat(o[0])), p0),
            V::select(set, op.apply(p1, V::splat(c[1]), V::splat(o[1])), p1),
            V::select(set, op.apply(p2, V::splat(c[2]), V::splat(o[2])), p2),
        ];
        V::store3(out, pixels);
    } else {
        let [p0, p1, p2, p3] = V::load4(pixels);
        let out = [
            V::select(set, op.apply(p0, V::splat(c[0]), V::splat(o[0])), p0),
            V::select(set, op.apply(p1, V::splat(c[1]), V::splat(o[1])), p1),
            V::select(set, op.apply(p2, V::splat(c[2]), V::splat(o[2])), p2),
            V::select(set, op.apply(p3, V::splat(c[3]), V::splat(o[3])), p3),
        ];
        V::store4(out, pixels);
    }
}

/// Adds `src` to `dst` byte by byte with saturation, over their common
/// length, and returns the backend that ran: a same-layout additive overlay
/// of opaque three-byte pixels.
#[inline(never)]
pub(crate) fn saturating_add_row(src: &[u8], dst: &mut [u8]) -> CvBackendKind {
    struct Job<'a> {
        src: &'a [u8],
        dst: &'a mut [u8],
    }
    impl U8Kernel for Job<'_> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            let mut dst_blocks = self.dst.chunks_exact_mut(V::LANES);
            let mut src_blocks = self.src.chunks_exact(V::LANES);
            for (dst, src) in dst_blocks.by_ref().zip(src_blocks.by_ref()) {
                V::load(dst).saturating_add(V::load(src)).store(dst);
            }
            for (dst, src) in dst_blocks
                .into_remainder()
                .iter_mut()
                .zip(src_blocks.remainder())
            {
                *dst = dst.saturating_add(*src);
            }
        }
    }
    let len = src.len().min(dst.len());
    dispatch(Job {
        src: &src[..len],
        dst: &mut dst[..len],
    })
    .1
}

/// `(src * alpha + 127) / 255`.
#[inline(always)]
pub(super) fn weighted<V: U8x>(src: V, alpha: [V::I16; 2]) -> V {
    let round = V::I16::splat(127);
    let [s0, s1] = src.widen();
    V::narrow_sat([
        div255(s0.wrapping_mul(alpha[0]).wrapping_add(round)),
        div255(s1.wrapping_mul(alpha[1]).wrapping_add(round)),
    ])
}
