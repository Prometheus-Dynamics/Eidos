//! Model-input resampling that writes RGB8 straight into a tensor-sized buffer: an area
//! (box) resize of the whole frame ([`AreaResize`]), and a supersampled bilinear remap through
//! a per-pixel source map ([`RemapTaps`], for example an undistort-to-pinhole map of a fisheye
//! frame's centre).
//!
//! Both read the frame's plane in place, one source pixel at a time: no decoded or converted
//! copy of the frame is made. Grey input is averaged once per pixel and replicated to the three
//! channels. Both are exact integer arithmetic (no float per pixel), so a result is the same on
//! every target and can be checked bit for bit.
//!
//! The formats are those [`crate::vision::letterbox_frame_ref_to_rgb_u8`] reads: `RG24`/`RGB3`,
//! `BGR3`, `RGBA`, `BGRA`, `YUYV`, `UYVY` (each pixel converted with the same integer BT.601
//! terms), and anything else as luma in plane 0 (`GREY`, `R8`, the Y plane of `NV12`/`I420`).

use alloc::vec::Vec;

use crate::backend::MlError;

/// How one source pixel reads as RGB: `CH` channels accumulated (1 for luma, replicated at the
/// end), `BPP` bytes per pixel in a row.
trait Pixel {
    const CH: usize;
    const BPP: usize;
    fn rgb(row: &[u8], x: usize) -> [u8; 3];
}

struct Luma;
impl Pixel for Luma {
    const CH: usize = 1;
    const BPP: usize = 1;
    #[inline(always)]
    fn rgb(row: &[u8], x: usize) -> [u8; 3] {
        [row[x]; 3]
    }
}

/// A packed format whose pixel holds red, green and blue at byte offsets `R`, `G`, `B`.
#[cfg(feature = "frame")]
struct Packed<const R: usize, const G: usize, const B: usize, const N: usize>;
#[cfg(feature = "frame")]
impl<const R: usize, const G: usize, const B: usize, const N: usize> Pixel for Packed<R, G, B, N> {
    const CH: usize = 3;
    const BPP: usize = N;
    #[inline(always)]
    fn rgb(row: &[u8], x: usize) -> [u8; 3] {
        let o = x * N;
        [row[o + R], row[o + G], row[o + B]]
    }
}

/// `YUYV` (`Y0 U Y1 V`) or, with `UYVY` true, `UYVY` (`U Y0 V Y1`).
#[cfg(feature = "frame")]
struct Yuv422<const UYVY: bool>;
#[cfg(feature = "frame")]
impl<const UYVY: bool> Pixel for Yuv422<UYVY> {
    const CH: usize = 3;
    const BPP: usize = 2;
    #[inline(always)]
    fn rgb(row: &[u8], x: usize) -> [u8; 3] {
        let pair = (x & !1) * 2;
        let (y, u, v) = if UYVY {
            (row[x * 2 + 1], row[pair], row[pair + 2])
        } else {
            (row[x * 2], row[pair + 1], row[pair + 3])
        };
        yuv_to_rgb(i32::from(y), i32::from(u) - 128, i32::from(v) - 128)
    }
}

/// The integer BT.601 terms the letterbox uses.
#[cfg(feature = "frame")]
#[inline(always)]
fn yuv_to_rgb(y: i32, u: i32, v: i32) -> [u8; 3] {
    let r = (y + ((359 * v) >> 8)).clamp(0, 255) as u8;
    let g = (y - ((88 * u + 183 * v) >> 8)).clamp(0, 255) as u8;
    let b = (y + ((454 * u) >> 8)).clamp(0, 255) as u8;
    [r, g, b]
}

/// One source plane: its bytes, row stride and visible size.
#[derive(Clone, Copy)]
struct Plane<'a> {
    data: &'a [u8],
    stride: usize,
    width: usize,
    height: usize,
}

impl<'a> Plane<'a> {
    /// The plane, when `data` holds `height` rows of `width` pixels of `bpp` bytes.
    fn new(
        data: &'a [u8],
        stride: usize,
        width: usize,
        height: usize,
        bpp: usize,
    ) -> Result<Self, MlError> {
        let row = width
            .checked_mul(bpp)
            .ok_or(MlError::ShapeMismatch("source row overflowed"))?;
        let need = height
            .checked_sub(1)
            .and_then(|h| h.checked_mul(stride))
            .and_then(|b| b.checked_add(row));
        match need {
            Some(need) if width > 0 && stride >= row && data.len() >= need => Ok(Self {
                data,
                stride,
                width,
                height,
            }),
            _ => Err(MlError::ShapeMismatch(
                "source plane smaller than its size and stride",
            )),
        }
    }

    #[inline(always)]
    fn row(&self, y: usize) -> &'a [u8] {
        &self.data[y * self.stride..]
    }
}

/// Runs `$body` with `$P` the [`Pixel`] reader of `$code` (a frame's fourcc).
#[cfg(feature = "frame")]
macro_rules! with_pixel {
    ($code:expr, $P:ident => $body:expr) => {{
        use eidos_core::FourCc;
        match $code {
            FourCc::RG24 | FourCc::RGB3 => {
                type $P = Packed<0, 1, 2, 3>;
                $body
            }
            FourCc::BGR3 => {
                type $P = Packed<2, 1, 0, 3>;
                $body
            }
            FourCc::RGBA => {
                type $P = Packed<0, 1, 2, 4>;
                $body
            }
            FourCc::BGRA => {
                type $P = Packed<2, 1, 0, 4>;
                $body
            }
            FourCc::YUYV => {
                type $P = Yuv422<false>;
                $body
            }
            FourCc::UYVY => {
                type $P = Yuv422<true>;
                $body
            }
            _ => {
                type $P = Luma;
                $body
            }
        }
    }};
}

/// The weights of one axis of an area resize from `src` to `dst` pixels. In units where a
/// source pixel `i` spans `[i * dst, (i + 1) * dst)` and an output pixel `o` spans
/// `[o * src, (o + 1) * src)`, a weight is the integer overlap of the two, so an output pixel's
/// weights sum to `src`: exact, with no rounding in the weights.
fn area_axis(src: u32, dst: u32, spans: &mut Vec<[u32; 3]>, weights: &mut Vec<u32>) {
    spans.clear();
    weights.clear();
    let (s, d) = (u64::from(src), u64::from(dst));
    for o in 0..d {
        let (lo, hi) = (o * s, (o + 1) * s);
        let first = lo / d;
        let end = hi.div_ceil(d).min(s);
        spans.push([first as u32, (end - first) as u32, weights.len() as u32]);
        for i in first..end {
            let w = hi.min((i + 1) * d) - lo.max(i * d);
            weights.push(w as u32);
        }
    }
}

/// An area (box) resize into RGB8: each output pixel is the mean of the source area it covers,
/// fractional edge pixels weighted by their overlap, rounded to nearest. It is the area
/// average of `cv::INTER_AREA` and PIL's `BOX` filter, in exact integers (the last bit of a
/// pixel may differ from either). Enlarging is the same rule (an output pixel covers part of
/// one or two source pixels).
///
/// The weight tables are built when the sizes change and kept, so a warm resize allocates
/// nothing.
#[derive(Clone, Debug, Default)]
pub struct AreaResize {
    size: (u32, u32, u32, u32),
    x_spans: Vec<[u32; 3]>,
    x_weights: Vec<u32>,
    y_spans: Vec<[u32; 3]>,
    y_weights: Vec<u32>,
    acc: Vec<u64>,
}

impl AreaResize {
    pub fn new() -> Self {
        Self::default()
    }

    fn prepare(&mut self, src_w: u32, src_h: u32, dst_w: u32, dst_h: u32) {
        let size = (src_w, src_h, dst_w, dst_h);
        if self.size == size && !self.x_spans.is_empty() {
            return;
        }
        area_axis(src_w, dst_w, &mut self.x_spans, &mut self.x_weights);
        area_axis(src_h, dst_h, &mut self.y_spans, &mut self.y_weights);
        self.acc.clear();
        self.acc.resize(dst_w as usize * 3, 0);
        self.size = size;
    }

    /// Resizes a frame (any format the module reads) into `dst_rgb`, `dst_h` rows of `dst_w`
    /// RGB8 pixels with no padding (a `[dst_h, dst_w, 3]` uint8 tensor).
    #[cfg(feature = "frame")]
    pub fn frame_ref_to_rgb_u8(
        &mut self,
        frame: eidos_core::FrameRef<'_>,
        dst_w: u32,
        dst_h: u32,
        dst_rgb: &mut [u8],
    ) -> Result<(), MlError> {
        let fmt = frame.format();
        let (w, h) = (fmt.resolution.width.get(), fmt.resolution.height.get());
        let planes = frame.planes();
        let p0 = planes
            .first()
            .ok_or(MlError::InvalidFormat("input frame has no planes"))?;
        with_pixel!(fmt.code, P => {
            let plane = Plane::new(p0.data(), p0.stride(), w as usize, h as usize, P::BPP)?;
            self.run::<P>(plane, dst_w, dst_h, dst_rgb)
        })
    }

    /// Resizes a luma plane (`height` rows of `width` bytes, `stride` apart) into `dst_rgb` as
    /// [`Self::frame_ref_to_rgb_u8`] does a grey frame.
    pub fn grey_to_rgb_u8(
        &mut self,
        src: &[u8],
        width: u32,
        height: u32,
        stride: usize,
        dst_w: u32,
        dst_h: u32,
        dst_rgb: &mut [u8],
    ) -> Result<(), MlError> {
        let plane = Plane::new(src, stride, width as usize, height as usize, Luma::BPP)?;
        self.run::<Luma>(plane, dst_w, dst_h, dst_rgb)
    }

    fn run<P: Pixel>(
        &mut self,
        src: Plane<'_>,
        dst_w: u32,
        dst_h: u32,
        dst_rgb: &mut [u8],
    ) -> Result<(), MlError> {
        let (dw, dh) = (dst_w as usize, dst_h as usize);
        if dw == 0 || dh == 0 || dst_rgb.len() < dw * dh * 3 {
            return Err(MlError::ShapeMismatch(
                "area resize destination empty or too small",
            ));
        }
        let (sw, sh) = (src.width as u32, src.height as u32);
        self.prepare(sw, sh, dst_w, dst_h);
        let total = u64::from(sw) * u64::from(sh);
        let half = total / 2;
        let acc = &mut self.acc[..dw * P::CH];
        for (oy, dst_row) in dst_rgb[..dw * dh * 3]
            .as_chunks_mut::<3>()
            .0
            .chunks_exact_mut(dw)
            .enumerate()
        {
            acc.fill(0);
            let [y0, ny, yw] = self.y_spans[oy];
            let y_weights = &self.y_weights[yw as usize..(yw + ny) as usize];
            for (k, &wy) in y_weights.iter().enumerate() {
                let row = src.row(y0 as usize + k);
                let wy = u64::from(wy);
                for (span, out) in self.x_spans.iter().zip(acc.chunks_exact_mut(P::CH)) {
                    let [x0, nx, xw] = *span;
                    let x_weights = &self.x_weights[xw as usize..(xw + nx) as usize];
                    let mut sum = [0u32; 3];
                    for (j, &wx) in x_weights.iter().enumerate() {
                        let px = P::rgb(row, x0 as usize + j);
                        for c in 0..P::CH {
                            sum[c] += wx * u32::from(px[c]);
                        }
                    }
                    for c in 0..P::CH {
                        out[c] += wy * u64::from(sum[c]);
                    }
                }
            }
            for (px, sums) in dst_row.iter_mut().zip(acc.chunks_exact(P::CH)) {
                for c in 0..3 {
                    px[c] = ((sums[c.min(P::CH - 1)] + half) / total) as u8;
                }
            }
        }
        Ok(())
    }
}

/// One bilinear sample of a [`RemapTaps`]: the top-left source pixel and the fractions toward
/// the next column and row, in 256ths.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Tap {
    x: u16,
    y: u16,
    ax: u16,
    ay: u16,
}

/// Most samples per output pixel side ([`RemapTaps::from_points`]'s `supersample`).
pub const MAX_SUPERSAMPLE: u32 = 4;

/// A remap into RGB8 through a source map, supersampled: each output pixel is the mean of
/// `supersample x supersample` bilinear samples of the source, at the map's points. Built
/// once from the map (fixed-point taps, clamped to the source), then run per frame with no
/// allocation and integer arithmetic only.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RemapTaps {
    src: (u32, u32),
    dst: (u32, u32),
    supersample: u32,
    taps: Vec<Tap>,
}

impl RemapTaps {
    /// The taps of a map whose `points` are the source `(x, y)` (pixel centres at integers) of
    /// a `dst_w * supersample` by `dst_h * supersample` grid, row-major: output pixel `(x, y)`
    /// averages the grid's points `(x * s + a, y * s + b)` for `a, b` in `0..s`. A point outside
    /// the source (or not finite) reads the nearest edge. `None` when a size is zero, the source
    /// is over 65535 pixels on a side, `supersample` is not in `1..=MAX_SUPERSAMPLE`, or
    /// `points` has the wrong length.
    pub fn from_points(
        points: &[[f32; 2]],
        dst_w: u32,
        dst_h: u32,
        supersample: u32,
        src_w: u32,
        src_h: u32,
    ) -> Option<Self> {
        let s = supersample as usize;
        let (dw, dh) = (dst_w as usize, dst_h as usize);
        if dw == 0 || dh == 0 || src_w == 0 || src_h == 0 {
            return None;
        }
        if src_w > u32::from(u16::MAX) || src_h > u32::from(u16::MAX) {
            return None;
        }
        if !(1..=MAX_SUPERSAMPLE).contains(&supersample) || points.len() != dw * s * dh * s {
            return None;
        }
        let axis = |v: f32, n: u32| -> (u16, u16) {
            let v = if v.is_finite() { v } else { 0.0 };
            let v = v.clamp(0.0, (n - 1) as f32);
            let i = (v as u32).min(n - 1);
            // The fraction is in [0, 1). Keep one extra bit, then round half
            // steps up to the nearest 1/256 without needing std's f32::round.
            let half_steps = ((v - i as f32) * 512.0) as u16;
            (i as u16, half_steps.div_ceil(2))
        };
        let grid_w = dw * s;
        let mut taps = Vec::with_capacity(points.len());
        for y in 0..dh {
            for x in 0..dw {
                for b in 0..s {
                    for a in 0..s {
                        let [px, py] = points[(y * s + b) * grid_w + x * s + a];
                        let (tx, ax) = axis(px, src_w);
                        let (ty, ay) = axis(py, src_h);
                        taps.push(Tap {
                            x: tx,
                            y: ty,
                            ax,
                            ay,
                        });
                    }
                }
            }
        }
        Some(Self {
            src: (src_w, src_h),
            dst: (dst_w, dst_h),
            supersample,
            taps,
        })
    }

    /// The source size the taps read.
    pub fn source_size(&self) -> (u32, u32) {
        self.src
    }

    /// The output size the taps write.
    pub fn output_size(&self) -> (u32, u32) {
        self.dst
    }

    /// Samples a frame of the taps' source size into `dst_rgb` (`[dst_h, dst_w, 3]` uint8).
    #[cfg(feature = "frame")]
    pub fn frame_ref_to_rgb_u8(
        &self,
        frame: eidos_core::FrameRef<'_>,
        dst_rgb: &mut [u8],
    ) -> Result<(), MlError> {
        let fmt = frame.format();
        let (w, h) = (fmt.resolution.width.get(), fmt.resolution.height.get());
        if (w, h) != self.src {
            return Err(MlError::ShapeMismatch(
                "frame size differs from the remap's source",
            ));
        }
        let planes = frame.planes();
        let p0 = planes
            .first()
            .ok_or(MlError::InvalidFormat("input frame has no planes"))?;
        with_pixel!(fmt.code, P => {
            let plane = Plane::new(p0.data(), p0.stride(), w as usize, h as usize, P::BPP)?;
            self.run::<P>(plane, dst_rgb)
        })
    }

    /// Samples a luma plane of the taps' source size as [`Self::frame_ref_to_rgb_u8`] does a
    /// grey frame.
    pub fn grey_to_rgb_u8(
        &self,
        src: &[u8],
        stride: usize,
        dst_rgb: &mut [u8],
    ) -> Result<(), MlError> {
        let plane = Plane::new(
            src,
            stride,
            self.src.0 as usize,
            self.src.1 as usize,
            Luma::BPP,
        )?;
        self.run::<Luma>(plane, dst_rgb)
    }

    fn run<P: Pixel>(&self, src: Plane<'_>, dst_rgb: &mut [u8]) -> Result<(), MlError> {
        let n = (self.dst.0 as usize) * (self.dst.1 as usize);
        let per = (self.supersample * self.supersample) as usize;
        if dst_rgb.len() < n * 3 || self.taps.len() != n * per {
            return Err(MlError::ShapeMismatch(
                "remap destination too small for the taps",
            ));
        }
        let (last_x, last_y) = (src.width - 1, src.height - 1);
        // Each tap's four weights sum to 65536, so a pixel's sum is at most
        // 255 * 65536 * 16 < 2^32.
        let total = (per as u32) << 16;
        let half = total / 2;
        for (px, taps) in dst_rgb[..n * 3]
            .as_chunks_mut::<3>()
            .0
            .iter_mut()
            .zip(self.taps.chunks_exact(per))
        {
            let mut sum = [0u32; 3];
            for t in taps {
                let (x0, y0) = (usize::from(t.x), usize::from(t.y));
                let (x1, y1) = ((x0 + 1).min(last_x), (y0 + 1).min(last_y));
                let (ax, ay) = (u32::from(t.ax), u32::from(t.ay));
                let (r0, r1) = (src.row(y0), src.row(y1));
                let w = [
                    (256 - ax) * (256 - ay),
                    ax * (256 - ay),
                    (256 - ax) * ay,
                    ax * ay,
                ];
                let p = [
                    P::rgb(r0, x0),
                    P::rgb(r0, x1),
                    P::rgb(r1, x0),
                    P::rgb(r1, x1),
                ];
                for c in 0..P::CH {
                    sum[c] += w[0] * u32::from(p[0][c])
                        + w[1] * u32::from(p[1][c])
                        + w[2] * u32::from(p[2][c])
                        + w[3] * u32::from(p[3][c]);
                }
            }
            for c in 0..3 {
                px[c] = ((sum[c.min(P::CH - 1)] + half) / total) as u8;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The area mean by its definition: every source pixel's overlap with the output pixel, in
    /// the scaled units, over the whole source.
    fn area_reference(src: &[u8], sw: usize, sh: usize, dw: usize, dh: usize) -> Vec<u8> {
        let overlap = |i: usize, o: usize, s: usize, d: usize| -> u64 {
            let (lo, hi) = ((o * s) as u64, ((o + 1) * s) as u64);
            let (a, b) = ((i * d) as u64, ((i + 1) * d) as u64);
            hi.min(b).saturating_sub(lo.max(a))
        };
        let total = (sw * sh) as u64;
        let mut out = Vec::new();
        for oy in 0..dh {
            for ox in 0..dw {
                let mut sum = 0u64;
                for y in 0..sh {
                    let wy = overlap(y, oy, sh, dh);
                    for x in 0..sw {
                        sum += wy * overlap(x, ox, sw, dw) * u64::from(src[y * sw + x]);
                    }
                }
                let v = ((sum + total / 2) / total) as u8;
                out.extend_from_slice(&[v, v, v]);
            }
        }
        out
    }

    fn pattern(w: usize, h: usize) -> Vec<u8> {
        (0..w * h)
            .map(|i| ((i * 37 + (i / w) * 11) % 256) as u8)
            .collect()
    }

    #[test]
    fn the_area_resize_is_the_area_mean_for_shrinks_stretches_and_enlargements() {
        let mut resize = AreaResize::new();
        for (sw, sh, dw, dh) in [
            (40, 25, 8, 8),
            (37, 23, 16, 9),
            (16, 16, 16, 16),
            (5, 7, 13, 11),
            (64, 40, 1, 1),
        ] {
            let src = pattern(sw, sh);
            let mut dst = vec![0u8; dw * dh * 3];
            resize
                .grey_to_rgb_u8(
                    &src, sw as u32, sh as u32, sw, dw as u32, dh as u32, &mut dst,
                )
                .unwrap();
            assert_eq!(
                dst,
                area_reference(&src, sw, sh, dw, dh),
                "{sw}x{sh} -> {dw}x{dh}"
            );
        }
    }

    #[test]
    fn an_integer_shrink_averages_whole_blocks_and_a_padded_stride_is_skipped() {
        // 4x2 -> 2x1: each output pixel is a 2x2 block's mean, rounded.
        let src = [10u8, 20, 30, 41, 99, 9, 1, 2, 3, 4, 99, 9];
        let mut dst = [0u8; 6];
        AreaResize::new()
            .grey_to_rgb_u8(&src, 4, 2, 6, 2, 1, &mut dst)
            .unwrap();
        assert_eq!(dst, [8, 8, 8, 20, 20, 20]);
    }

    #[test]
    fn remap_weights_round_up_at_each_half_step() {
        for lower in 0..256u16 {
            let mid = (f32::from(lower) + 0.5) / 256.0;
            let below = f32::from_bits(mid.to_bits() - 1);
            let above = f32::from_bits(mid.to_bits() + 1);
            let map = RemapTaps::from_points(&[[below, mid], [mid, above]], 2, 1, 1, 2, 2).unwrap();
            assert_eq!((map.taps[0].ax, map.taps[0].ay), (lower, lower + 1));
            assert_eq!((map.taps[1].ax, map.taps[1].ay), (lower + 1, lower + 1));
        }
    }

    #[test]
    fn a_remap_at_pixel_centres_copies_and_a_half_step_averages() {
        let (sw, sh) = (6u32, 4u32);
        let src = pattern(sw as usize, sh as usize);
        // Identity at the centres, supersample 1.
        let points: Vec<[f32; 2]> = (0..sh)
            .flat_map(|y| (0..sw).map(move |x| [x as f32, y as f32]))
            .collect();
        let taps = RemapTaps::from_points(&points, sw, sh, 1, sw, sh).unwrap();
        let mut dst = vec![0u8; (sw * sh * 3) as usize];
        taps.grey_to_rgb_u8(&src, sw as usize, &mut dst).unwrap();
        let grey: Vec<u8> = dst.chunks(3).map(|p| p[0]).collect();
        assert_eq!(grey, src);
        // One output pixel from 2x2 samples at the corners of pixel (1, 1)'s neighbours: the
        // mean of the four pixels, as a bilinear sample at (1.5, 1.5) gives.
        let points = [[1.0, 1.0], [2.0, 1.0], [1.0, 2.0], [2.0, 2.0]];
        let taps = RemapTaps::from_points(&points, 1, 1, 2, sw, sh).unwrap();
        let mut px = [0u8; 3];
        taps.grey_to_rgb_u8(&src, sw as usize, &mut px).unwrap();
        let at = |x: usize, y: usize| u32::from(src[y * sw as usize + x]);
        let mean = (at(1, 1) + at(2, 1) + at(1, 2) + at(2, 2) + 2) / 4;
        assert_eq!(u32::from(px[0]), mean);
        // Points outside read the edge.
        let taps = RemapTaps::from_points(&[[-50.0, 1e9]], 1, 1, 1, sw, sh).unwrap();
        taps.grey_to_rgb_u8(&src, sw as usize, &mut px).unwrap();
        assert_eq!(u32::from(px[0]), at(0, sh as usize - 1));
        assert!(RemapTaps::from_points(&points, 1, 1, 5, sw, sh).is_none());
    }
}
