//! Packed RGB pixels on the shared vector lanes.
//!
//! Loads split `V::LANES` packed pixels into logical `(r, g, b)` registers
//! plus alpha, whatever the byte order; stores merge them back, writing
//! opaque alpha when the source had none. Converted rows use the same rule
//! as the scalar rows: destination alpha is the source alpha when there is
//! one, otherwise 255.

use eidos_core::{CvBackendKind, EidosError, EidosResult};
use eidos_frame::PackedChannels;
use eidos_frame::vector::{I32Of, Lane1, U8Kernel, U8x, dispatch, map3_i32};

/// Loads `V::LANES` pixels as `[r, g, b]` and the alpha register, if any.
#[inline(always)]
pub(super) fn load_rgb<V: U8x>(channels: PackedChannels, src: &[u8]) -> ([V; 3], Option<V>) {
    match channels {
        PackedChannels::Rgb => (V::load3(src), None),
        PackedChannels::Bgr => {
            let [b, g, r] = V::load3(src);
            ([r, g, b], None)
        }
        PackedChannels::Rgba => {
            let [r, g, b, a] = V::load4(src);
            ([r, g, b], Some(a))
        }
        PackedChannels::Bgra => {
            let [b, g, r, a] = V::load4(src);
            ([r, g, b], Some(a))
        }
    }
}

/// Stores `[r, g, b]` as `V::LANES` pixels, with `alpha` or opaque alpha.
#[inline(always)]
pub(super) fn store_rgb<V: U8x>(
    channels: PackedChannels,
    dst: &mut [u8],
    [r, g, b]: [V; 3],
    alpha: Option<V>,
) {
    let alpha = alpha.unwrap_or_else(|| V::splat(u8::MAX));
    match channels {
        PackedChannels::Rgb => V::store3([r, g, b], dst),
        PackedChannels::Bgr => V::store3([b, g, r], dst),
        PackedChannels::Rgba => V::store4([r, g, b, alpha], dst),
        PackedChannels::Bgra => V::store4([b, g, r, alpha], dst),
    }
}

/// A per-pixel three-channel transform at 32-bit precision, written once
/// for every lane type.
pub(super) trait PixelMap: Copy {
    fn map<V: U8x>(self, rgb: [I32Of<V>; 3]) -> [I32Of<V>; 3];
}

/// Converts one row of `width` pixels with `map`, on the best available
/// backend, and returns the backend that ran.
pub(super) fn map_rgb_row<M: PixelMap>(
    map: M,
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<CvBackendKind> {
    let (src_bpp, dst_bpp) = (
        src_channels.bytes_per_pixel(),
        dst_channels.bytes_per_pixel(),
    );
    if src.len() < width * src_bpp || dst.len() < width * dst_bpp {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "packed color row is shorter than its width",
        });
    }
    struct Row<'a, M> {
        map: M,
        src_channels: PackedChannels,
        dst_channels: PackedChannels,
        width: usize,
        src: &'a [u8],
        dst: &'a mut [u8],
    }
    impl<M: PixelMap> U8Kernel for Row<'_, M> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            let (src_bpp, dst_bpp) = (
                self.src_channels.bytes_per_pixel(),
                self.dst_channels.bytes_per_pixel(),
            );
            let full = self.width / V::LANES * V::LANES;
            for start in (0..full).step_by(V::LANES) {
                map_block::<V, M>(
                    self.map,
                    self.src_channels,
                    self.dst_channels,
                    &self.src[start * src_bpp..],
                    &mut self.dst[start * dst_bpp..],
                );
            }
            for pixel in full..self.width {
                map_block::<Lane1, M>(
                    self.map,
                    self.src_channels,
                    self.dst_channels,
                    &self.src[pixel * src_bpp..],
                    &mut self.dst[pixel * dst_bpp..],
                );
            }
        }
    }
    let ((), backend) = dispatch(Row {
        map,
        src_channels,
        dst_channels,
        width,
        src,
        dst,
    });
    Ok(backend)
}

/// [`map_rgb_row`] over every visible row, returning the backend that ran.
/// A frame without rows reports `ScalarSpecialized`.
pub(super) fn map_rgb_rows<M: PixelMap>(
    map: M,
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<CvBackendKind> {
    let mut result = Ok(CvBackendKind::ScalarSpecialized);
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        result = match src.row(y) {
            Some(src_row) => map_rgb_row(
                map,
                src_channels,
                dst_channels,
                width,
                src_row.data(),
                dst_row.data(),
            ),
            None => Err(EidosError::InvalidFrameDescriptor {
                reason: "packed color conversion source row is outside frame data",
            }),
        };
    });
    result
}

#[inline(always)]
fn map_block<V: U8x, M: PixelMap>(
    map: M,
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    src: &[u8],
    dst: &mut [u8],
) {
    let (rgb, alpha) = load_rgb::<V>(src_channels, src);
    let converted = map3_i32(rgb, |channels| map.map::<V>(channels));
    store_rgb(dst_channels, dst, converted, alpha);
}
