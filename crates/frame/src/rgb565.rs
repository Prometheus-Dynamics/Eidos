//! Zero-allocation `no_std` RGB565 pixel, row, and frame packing helpers.
//!
//! Intended for embedded displays (SPI panels such as ST7789 that expect
//! big-endian RGB565 byte streams, and parallel RGB565 framebuffers that use
//! little-endian `u16` words) without allocating intermediate buffers.

use crate::{EidosError, EidosResult, FourCc, FrameLease, PlaneRows, plane_rows};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// Byte order for serialized 16-bit RGB565 pixel bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rgb565ByteOrder {
    /// Little-endian (`[lo, hi]`): native on LE MCUs and parallel RGB565 framebuffers.
    LittleEndian,
    /// Big-endian (`[hi, lo]`): wire order for SPI displays such as ST7789.
    BigEndian,
}

impl Rgb565ByteOrder {
    /// Serializes one RGB565 pixel into two bytes in `self` byte order.
    #[inline]
    pub const fn to_bytes(self, pixel: u16) -> [u8; 2] {
        match self {
            Self::LittleEndian => pixel.to_le_bytes(),
            Self::BigEndian => pixel.to_be_bytes(),
        }
    }

    /// Reads one RGB565 pixel from two bytes in `self` byte order.
    #[inline]
    pub const fn from_bytes(self, bytes: [u8; 2]) -> u16 {
        match self {
            Self::LittleEndian => u16::from_le_bytes(bytes),
            Self::BigEndian => u16::from_be_bytes(bytes),
        }
    }
}

/// 256-entry RGB565 lookup table for mapping `R8`/`GREY` luma or edge values
/// to grayscale or false-colour display pixels.
///
/// Constructors are `const fn`, so tables live in flash (`.rodata`) with zero
/// runtime initialization or heap allocation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rgb565Lut([u16; 256]);

impl Rgb565Lut {
    /// Identity grayscale LUT (`y -> pack_luma8(y)`).
    pub const GRAYSCALE: Self = Self::grayscale();

    /// Thermal false-colour LUT (`0 -> black`, indigo, crimson, amber, `255 -> white`).
    pub const HEAT: Self = Self::heat();

    /// Wraps 256 pre-packed RGB565 pixels.
    #[inline]
    pub const fn new(entries: [u16; 256]) -> Self {
        Self(entries)
    }

    /// Builds a LUT from 256 8-bit `[r, g, b]` triplets.
    pub const fn from_rgb8(entries: &[[u8; 3]; 256]) -> Self {
        let mut packed = [0u16; 256];
        let mut i = 0;
        while i < 256 {
            let [r, g, b] = entries[i];
            packed[i] = pack_rgb888(r, g, b);
            i += 1;
        }
        Self(packed)
    }

    /// Builds an identity grayscale RGB565 LUT.
    pub const fn grayscale() -> Self {
        let mut packed = [0u16; 256];
        let mut i = 0;
        while i < 256 {
            packed[i] = pack_luma8(i as u8);
            i += 1;
        }
        Self(packed)
    }

    /// Builds a smooth integer false-colour thermal LUT suitable for edge
    /// magnitudes, heat maps, and depth/intensity visualization on small screens.
    pub const fn heat() -> Self {
        const STOPS: [(usize, [u8; 3]); 5] = [
            (0, [0, 0, 0]),
            (64, [48, 0, 144]),
            (128, [200, 24, 32]),
            (192, [255, 168, 0]),
            (255, [255, 255, 255]),
        ];
        let mut packed = [0u16; 256];
        let mut seg = 0;
        while seg + 1 < STOPS.len() {
            let (x0, c0) = STOPS[seg];
            let (x1, c1) = STOPS[seg + 1];
            let span = (x1 - x0) as i32;
            let mut x = x0;
            while x <= x1 {
                let t = (x - x0) as i32;
                let r = lerp_u8(c0[0], c1[0], t, span);
                let g = lerp_u8(c0[1], c1[1], t, span);
                let b = lerp_u8(c0[2], c1[2], t, span);
                packed[x] = pack_rgb888(r, g, b);
                x += 1;
            }
            seg += 1;
        }
        Self(packed)
    }

    /// Raw packed RGB565 entries.
    #[inline]
    pub const fn entries(&self) -> &[u16; 256] {
        &self.0
    }

    /// Looks up the packed RGB565 value for an 8-bit luma/intensity byte.
    #[inline]
    pub const fn lookup(&self, value: u8) -> u16 {
        self.0[value as usize]
    }
}

#[inline]
const fn lerp_u8(a: u8, b: u8, t: i32, span: i32) -> u8 {
    let delta = b as i32 - a as i32;
    let num = delta * t;
    let rounded = if num >= 0 {
        (num + span / 2) / span
    } else {
        (num - span / 2) / span
    };
    (a as i32 + rounded) as u8
}

/// Packs 8-bit RGB channels into a 16-bit RGB565 value (`RRRRR_GGGGGG_BBBBB`).
#[inline]
pub const fn pack_rgb888(r: u8, g: u8, b: u8) -> u16 {
    (((r as u16) & 0xF8) << 8) | (((g as u16) & 0xFC) << 3) | ((b as u16) >> 3)
}

/// Packs an 8-bit grayscale value into a 16-bit RGB565 value.
#[inline]
pub const fn pack_luma8(y: u8) -> u16 {
    pack_rgb888(y, y, y)
}

/// Unpacks a 16-bit RGB565 pixel to 8-bit `[r, g, b]` by replicating top bits
/// into the low bits so `0x0000 -> [0, 0, 0]` and `0xFFFF -> [255, 255, 255]`.
#[inline]
pub const fn unpack_rgb565(pixel: u16) -> [u8; 3] {
    let r5 = ((pixel >> 11) & 0x1F) as u8;
    let g6 = ((pixel >> 5) & 0x3F) as u8;
    let b5 = (pixel & 0x1F) as u8;
    [
        (r5 << 3) | (r5 >> 2),
        (g6 << 2) | (g6 >> 4),
        (b5 << 3) | (b5 >> 2),
    ]
}

/// Fast integer BT.601 luma from a 16-bit RGB565 pixel:
/// `(r * 77 + g * 150 + b * 29) >> 8` after expanding 5/6/5 channels to 8-bit.
///
/// Maps `0x0000 -> 0`, `0xFFFF -> 255`, and every grayscale `pack_luma8(y)`
/// to `y` with zero floating point or division.
#[inline(always)]
pub const fn rgb565_to_luma_u8(pixel: u16) -> u8 {
    let r5 = ((pixel >> 11) & 0x1F) as u32;
    let g6 = ((pixel >> 5) & 0x3F) as u32;
    let b5 = (pixel & 0x1F) as u32;
    let r = (r5 << 3) | (r5 >> 2);
    let g = (g6 << 2) | (g6 >> 4);
    let b = (b5 << 3) | (b5 >> 2);
    ((r * 77 + g * 150 + b * 29) >> 8) as u8
}

fn check_row_len_u16(pixels: usize, dst: &[u16]) -> EidosResult<()> {
    if dst.len() != pixels {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "RGB565 u16 destination length does not match source pixel count",
        });
    }
    Ok(())
}

fn check_row_len_bytes(pixels: usize, dst: &[u8]) -> EidosResult<()> {
    if dst.len() != pixels.saturating_mul(2) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "RGB565 byte destination length does not match source pixel count",
        });
    }
    Ok(())
}

fn check_src_stride(src: &[u8], bpp: usize) -> EidosResult<usize> {
    if !src.len().is_multiple_of(bpp) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "source row byte length is not a multiple of bytes per pixel",
        });
    }
    Ok(src.len() / bpp)
}

#[inline]
fn write_pixel_bytes(order: Rgb565ByteOrder, pixel: u16, out: &mut [u8]) {
    let bytes = order.to_bytes(pixel);
    out[0] = bytes[0];
    out[1] = bytes[1];
}

/// Packs one `R8`/`GREY` row into RGB565 `u16` pixels.
pub fn pack_r8_row_u16(src: &[u8], dst: &mut [u16]) -> EidosResult<()> {
    check_row_len_u16(src.len(), dst)?;
    for (&y, out) in src.iter().zip(dst.iter_mut()) {
        *out = pack_luma8(y);
    }
    Ok(())
}

/// Packs one `R8`/`GREY` row into RGB565 bytes in `order`.
pub fn pack_r8_row_bytes(src: &[u8], order: Rgb565ByteOrder, dst: &mut [u8]) -> EidosResult<()> {
    check_row_len_bytes(src.len(), dst)?;
    // Direct byte formulas for `pack_luma8(y)`:
    //   hi = (y & 0xF8) | (y >> 5)          (r5 | g_hi3)
    //   lo = ((y & 0x1C) << 3) | (y >> 3)   (g_lo3 | b5)
    // Avoids 16-bit reassembly + byte-swap overhead on 32-bit MCUs.
    match order {
        Rgb565ByteOrder::BigEndian => {
            for (&y, out) in src.iter().zip(dst.chunks_exact_mut(2)) {
                out[0] = (y & 0xF8) | (y >> 5);
                out[1] = ((y & 0x1C) << 3) | (y >> 3);
            }
        }
        Rgb565ByteOrder::LittleEndian => {
            for (&y, out) in src.iter().zip(dst.chunks_exact_mut(2)) {
                out[0] = ((y & 0x1C) << 3) | (y >> 3);
                out[1] = (y & 0xF8) | (y >> 5);
            }
        }
    }
    Ok(())
}

/// Packs one `R8`/`GREY` row through `lut` into RGB565 `u16` pixels.
pub fn pack_r8_row_lut_u16(src: &[u8], lut: &Rgb565Lut, dst: &mut [u16]) -> EidosResult<()> {
    check_row_len_u16(src.len(), dst)?;
    for (&y, out) in src.iter().zip(dst.iter_mut()) {
        *out = lut.lookup(y);
    }
    Ok(())
}

/// Packs one `R8`/`GREY` row through `lut` into RGB565 bytes in `order`.
pub fn pack_r8_row_lut_bytes(
    src: &[u8],
    lut: &Rgb565Lut,
    order: Rgb565ByteOrder,
    dst: &mut [u8],
) -> EidosResult<()> {
    check_row_len_bytes(src.len(), dst)?;
    for (&y, out) in src.iter().zip(dst.chunks_exact_mut(2)) {
        write_pixel_bytes(order, lut.lookup(y), out);
    }
    Ok(())
}

/// Packs one `RGB3`/`RG24` row into RGB565 `u16` pixels.
pub fn pack_rgb3_row_u16(src: &[u8], dst: &mut [u16]) -> EidosResult<()> {
    let pixels = check_src_stride(src, 3)?;
    check_row_len_u16(pixels, dst)?;
    for (px, out) in src.chunks_exact(3).zip(dst.iter_mut()) {
        *out = pack_rgb888(px[0], px[1], px[2]);
    }
    Ok(())
}

/// Packs one `RGB3`/`RG24` row into RGB565 bytes in `order`.
pub fn pack_rgb3_row_bytes(src: &[u8], order: Rgb565ByteOrder, dst: &mut [u8]) -> EidosResult<()> {
    let pixels = check_src_stride(src, 3)?;
    check_row_len_bytes(pixels, dst)?;
    for (px, out) in src.chunks_exact(3).zip(dst.chunks_exact_mut(2)) {
        write_pixel_bytes(order, pack_rgb888(px[0], px[1], px[2]), out);
    }
    Ok(())
}

/// Packs one `BGR3`/`BG24` row into RGB565 `u16` pixels.
pub fn pack_bgr3_row_u16(src: &[u8], dst: &mut [u16]) -> EidosResult<()> {
    let pixels = check_src_stride(src, 3)?;
    check_row_len_u16(pixels, dst)?;
    for (px, out) in src.chunks_exact(3).zip(dst.iter_mut()) {
        *out = pack_rgb888(px[2], px[1], px[0]);
    }
    Ok(())
}

/// Packs one `BGR3`/`BG24` row into RGB565 bytes in `order`.
pub fn pack_bgr3_row_bytes(src: &[u8], order: Rgb565ByteOrder, dst: &mut [u8]) -> EidosResult<()> {
    let pixels = check_src_stride(src, 3)?;
    check_row_len_bytes(pixels, dst)?;
    for (px, out) in src.chunks_exact(3).zip(dst.chunks_exact_mut(2)) {
        write_pixel_bytes(order, pack_rgb888(px[2], px[1], px[0]), out);
    }
    Ok(())
}

/// Packs one `RGBA` row (ignoring alpha) into RGB565 `u16` pixels.
pub fn pack_rgba_row_u16(src: &[u8], dst: &mut [u16]) -> EidosResult<()> {
    let pixels = check_src_stride(src, 4)?;
    check_row_len_u16(pixels, dst)?;
    for (px, out) in src.chunks_exact(4).zip(dst.iter_mut()) {
        *out = pack_rgb888(px[0], px[1], px[2]);
    }
    Ok(())
}

/// Packs one `RGBA` row (ignoring alpha) into RGB565 bytes in `order`.
pub fn pack_rgba_row_bytes(src: &[u8], order: Rgb565ByteOrder, dst: &mut [u8]) -> EidosResult<()> {
    let pixels = check_src_stride(src, 4)?;
    check_row_len_bytes(pixels, dst)?;
    for (px, out) in src.chunks_exact(4).zip(dst.chunks_exact_mut(2)) {
        write_pixel_bytes(order, pack_rgb888(px[0], px[1], px[2]), out);
    }
    Ok(())
}

/// Packs one `BGRA` row (ignoring alpha) into RGB565 `u16` pixels.
pub fn pack_bgra_row_u16(src: &[u8], dst: &mut [u16]) -> EidosResult<()> {
    let pixels = check_src_stride(src, 4)?;
    check_row_len_u16(pixels, dst)?;
    for (px, out) in src.chunks_exact(4).zip(dst.iter_mut()) {
        *out = pack_rgb888(px[2], px[1], px[0]);
    }
    Ok(())
}

/// Packs one `BGRA` row (ignoring alpha) into RGB565 bytes in `order`.
pub fn pack_bgra_row_bytes(src: &[u8], order: Rgb565ByteOrder, dst: &mut [u8]) -> EidosResult<()> {
    let pixels = check_src_stride(src, 4)?;
    check_row_len_bytes(pixels, dst)?;
    for (px, out) in src.chunks_exact(4).zip(dst.chunks_exact_mut(2)) {
        write_pixel_bytes(order, pack_rgb888(px[2], px[1], px[0]), out);
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum PackSourceFormat {
    Luma,
    Rgb3,
    Bgr3,
    Rgba,
    Bgra,
}

fn resolve_pack_format(fourcc: FourCc) -> EidosResult<PackSourceFormat> {
    match fourcc {
        FourCc::R8 | FourCc::GREY => Ok(PackSourceFormat::Luma),
        FourCc::RGB3 | FourCc::RG24 => Ok(PackSourceFormat::Rgb3),
        FourCc::BGR3 | FourCc::BG24 => Ok(PackSourceFormat::Bgr3),
        FourCc::RGBA => Ok(PackSourceFormat::Rgba),
        FourCc::BGRA => Ok(PackSourceFormat::Bgra),
        _ => Err(EidosError::UnsupportedFormat { fourcc }),
    }
}

fn pack_typed_row_u16(
    kind: PackSourceFormat,
    src: &[u8],
    luma_lut: Option<&Rgb565Lut>,
    dst: &mut [u16],
) -> EidosResult<()> {
    match kind {
        PackSourceFormat::Luma => match luma_lut {
            Some(lut) => pack_r8_row_lut_u16(src, lut, dst),
            None => pack_r8_row_u16(src, dst),
        },
        PackSourceFormat::Rgb3 => pack_rgb3_row_u16(src, dst),
        PackSourceFormat::Bgr3 => pack_bgr3_row_u16(src, dst),
        PackSourceFormat::Rgba => pack_rgba_row_u16(src, dst),
        PackSourceFormat::Bgra => pack_bgra_row_u16(src, dst),
    }
}

fn pack_typed_row_bytes(
    kind: PackSourceFormat,
    src: &[u8],
    order: Rgb565ByteOrder,
    luma_lut: Option<&Rgb565Lut>,
    dst: &mut [u8],
) -> EidosResult<()> {
    match kind {
        PackSourceFormat::Luma => match luma_lut {
            Some(lut) => pack_r8_row_lut_bytes(src, lut, order, dst),
            None => pack_r8_row_bytes(src, order, dst),
        },
        PackSourceFormat::Rgb3 => pack_rgb3_row_bytes(src, order, dst),
        PackSourceFormat::Bgr3 => pack_bgr3_row_bytes(src, order, dst),
        PackSourceFormat::Rgba => pack_rgba_row_bytes(src, order, dst),
        PackSourceFormat::Bgra => pack_bgra_row_bytes(src, order, dst),
    }
}

/// Pre-validated zero-allocation frame view for streaming rows into RGB565
/// scanline buffers (e.g. SPI DMA) without re-validating the frame descriptor
/// and plane layout on every row.
pub struct Rgb565FramePacker<'a> {
    kind: PackSourceFormat,
    rows: PlaneRows<'a>,
    width: usize,
}

impl<'a> Rgb565FramePacker<'a> {
    /// Validates `frame` once and prepares it for row-by-row or full-frame
    /// RGB565 packing.
    pub fn new(frame: &'a FrameLease) -> EidosResult<Self> {
        let kind = resolve_pack_format(frame.format().code)?;
        let rows = plane_rows(frame, 0)?;
        let width = frame.format().resolution.width.get() as usize;
        Ok(Self { kind, rows, width })
    }

    /// Visible frame width in pixels.
    #[inline]
    pub fn width(&self) -> usize {
        self.width
    }

    /// Visible frame height in rows.
    #[inline]
    pub fn height(&self) -> usize {
        self.rows.len()
    }

    /// Packs visible row `row` into RGB565 `u16` pixels (`dst.len() == width`).
    pub fn pack_row_u16(
        &self,
        row: usize,
        luma_lut: Option<&Rgb565Lut>,
        dst: &mut [u16],
    ) -> EidosResult<()> {
        let src_row = self.rows.row(row)?;
        pack_typed_row_u16(self.kind, src_row.data(), luma_lut, dst)
    }

    /// Packs visible row `row` into RGB565 bytes in `order` (`dst.len() == width * 2`).
    pub fn pack_row_bytes(
        &self,
        row: usize,
        order: Rgb565ByteOrder,
        luma_lut: Option<&Rgb565Lut>,
        dst: &mut [u8],
    ) -> EidosResult<()> {
        let src_row = self.rows.row(row)?;
        pack_typed_row_bytes(self.kind, src_row.data(), order, luma_lut, dst)
    }

    /// Packs all visible rows into tightly packed RGB565 `u16` pixels.
    pub fn pack_all_u16(&self, luma_lut: Option<&Rgb565Lut>, dst: &mut [u16]) -> EidosResult<()> {
        let height = self.rows.len();
        let expected =
            self.width
                .checked_mul(height)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "RGB565 pixel count overflows",
                })?;
        check_row_len_u16(expected, dst)?;
        for y in 0..height {
            let src_row = self.rows.row(y)?;
            let out_row = &mut dst[y * self.width..(y + 1) * self.width];
            pack_typed_row_u16(self.kind, src_row.data(), luma_lut, out_row)?;
        }
        Ok(())
    }

    /// Packs all visible rows into tightly packed RGB565 bytes in `order`.
    pub fn pack_all_bytes(
        &self,
        order: Rgb565ByteOrder,
        luma_lut: Option<&Rgb565Lut>,
        dst: &mut [u8],
    ) -> EidosResult<()> {
        let height = self.rows.len();
        let expected_pixels =
            self.width
                .checked_mul(height)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "RGB565 pixel count overflows",
                })?;
        check_row_len_bytes(expected_pixels, dst)?;
        let row_bytes = self.width * 2;
        for y in 0..height {
            let src_row = self.rows.row(y)?;
            let out_row = &mut dst[y * row_bytes..(y + 1) * row_bytes];
            pack_typed_row_bytes(self.kind, src_row.data(), order, luma_lut, out_row)?;
        }
        Ok(())
    }
}

/// Packs one visible row (`row`) of a host-readable `R8`/`GREY`, `RGB3`/`RG24`,
/// `BGR3`/`BG24`, `RGBA`, or `BGRA` frame into RGB565 `u16` pixels.
///
/// `luma_lut` is applied when `frame` is `R8`/`GREY` and ignored for color formats.
/// When streaming many rows of the same frame, prefer [`Rgb565FramePacker`] to
/// avoid re-validating the frame descriptor on every row.
pub fn pack_frame_row_u16(
    frame: &FrameLease,
    row: usize,
    luma_lut: Option<&Rgb565Lut>,
    dst: &mut [u16],
) -> EidosResult<()> {
    Rgb565FramePacker::new(frame)?.pack_row_u16(row, luma_lut, dst)
}

/// Packs one visible row (`row`) of a host-readable `R8`/`GREY`, `RGB3`/`RG24`,
/// `BGR3`/`BG24`, `RGBA`, or `BGRA` frame into RGB565 bytes in `order`.
///
/// Useful for streaming scanlines directly into a small SPI DMA buffer without
/// allocating a full RGB565 framebuffer. When streaming many rows of the same
/// frame, prefer [`Rgb565FramePacker`] to validate the frame once.
pub fn pack_frame_row_bytes(
    frame: &FrameLease,
    row: usize,
    order: Rgb565ByteOrder,
    luma_lut: Option<&Rgb565Lut>,
    dst: &mut [u8],
) -> EidosResult<()> {
    Rgb565FramePacker::new(frame)?.pack_row_bytes(row, order, luma_lut, dst)
}

/// Packs an entire host-readable `R8`/`GREY`, `RGB3`/`RG24`, `BGR3`/`BG24`,
/// `RGBA`, or `BGRA` frame into tightly packed RGB565 `u16` pixels
/// (`width * height` elements).
pub fn pack_frame_u16(
    frame: &FrameLease,
    luma_lut: Option<&Rgb565Lut>,
    dst: &mut [u16],
) -> EidosResult<()> {
    Rgb565FramePacker::new(frame)?.pack_all_u16(luma_lut, dst)
}

/// Packs an entire host-readable `R8`/`GREY`, `RGB3`/`RG24`, `BGR3`/`BG24`,
/// `RGBA`, or `BGRA` frame into tightly packed RGB565 bytes in `order`
/// (`width * height * 2` bytes).
pub fn pack_frame_bytes(
    frame: &FrameLease,
    order: Rgb565ByteOrder,
    luma_lut: Option<&Rgb565Lut>,
    dst: &mut [u8],
) -> EidosResult<()> {
    Rgb565FramePacker::new(frame)?.pack_all_bytes(order, luma_lut, dst)
}
