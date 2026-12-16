//! Node state helpers: reused outputs, cached stages, error mapping.

use std::sync::Arc;

use daedalus_cpu_author::{Ctx, Fault};
use eidos_core::{
    BufferSize, ColorRange, ColorSpace, EidosError, FourCc, FrameEntry, FrameLease, FramePool,
    FrameRef, MediaFormat, Resolution, allocate_host_frame, eidos_packed_layouts,
};
use eidos_frame::BorrowedLuma;

use crate::frames::{StyxFrame, styx_frame};
use crate::types::FrameStamp;

/// Most outputs a node keeps for reuse; more in flight than this and the
/// oldest is replaced instead of kept.
const MAX_POOLED_OUTPUTS: usize = 4;

/// Output values a node hands to the graph as `Arc`s and reuses across
/// frames.
///
/// A payload keeps its `Arc` until every consumer drops it. When the next
/// frame comes, an `Arc` no payload holds any more is written in place, so
/// a steady stream allocates nothing; a new value is built only while every
/// pooled one is still in flight.
pub(crate) struct OutputPool<T> {
    slots: Vec<Arc<T>>,
    next_replace: usize,
}

impl<T> Default for OutputPool<T> {
    fn default() -> Self {
        Self {
            slots: Vec::new(),
            next_replace: 0,
        }
    }
}

impl<T> OutputPool<T> {
    /// Fills a free output with `fill` and returns it to share. `make`
    /// builds a new one when none is free.
    pub(crate) fn fill<E>(
        &mut self,
        make: impl FnOnce() -> Result<T, E>,
        fill: impl FnOnce(&mut T) -> Result<(), E>,
    ) -> Result<Arc<T>, E> {
        let index = match self
            .slots
            .iter_mut()
            .position(|slot| Arc::get_mut(slot).is_some())
        {
            Some(index) => index,
            None if self.slots.len() < MAX_POOLED_OUTPUTS => {
                self.slots.push(Arc::new(make()?));
                self.slots.len() - 1
            }
            None => {
                let index = self.next_replace % MAX_POOLED_OUTPUTS;
                self.next_replace = self.next_replace.wrapping_add(1);
                self.slots[index] = Arc::new(make()?);
                index
            }
        };
        let slot = &mut self.slots[index];
        if let Some(value) = Arc::get_mut(slot) {
            fill(value)?;
        }
        Ok(Arc::clone(slot))
    }
}

/// A stage object built from a node's config, rebuilt only when the config
/// changes.
pub(crate) struct CachedStage<C, S> {
    built: Option<(C, S)>,
}

impl<C, S> Default for CachedStage<C, S> {
    fn default() -> Self {
        Self { built: None }
    }
}

impl<C, S> CachedStage<C, S> {
    /// The stage object last built, if any.
    pub(crate) fn peek(&self) -> Option<&S> {
        self.built.as_ref().map(|(_, stage)| stage)
    }
}

impl<C: Copy + PartialEq, S> CachedStage<C, S> {
    pub(crate) fn get(&mut self, config: C, build: impl FnOnce(&C) -> S) -> &mut S {
        let built = match self.built.take() {
            Some((built_for, stage)) if built_for == config => (built_for, stage),
            _ => (config, build(&config)),
        };
        &mut self.built.insert(built).1
    }
}

/// A fault with dynamic detail written to `ctx`.
#[allow(dead_code)]
pub(crate) fn detail_fault(ctx: &Ctx, reason: &'static str, detail: &str) -> Fault {
    ctx.detail(detail);
    Fault { code: 1, reason }
}

/// An Eidos error as a node fault: its variant's stable code and reason
/// ([`crate::faults::fault_of`]).
pub(crate) fn node_error(error: EidosError) -> Fault {
    crate::faults::fault_of(&error)
}

/// A frame whose visible size [`frame_size`] reads: an Eidos lease or a
/// borrowed [`FrameRef`].
pub(crate) trait FrameFormat {
    fn media_format(&self) -> &MediaFormat;
}

impl FrameFormat for FrameLease {
    fn media_format(&self) -> &MediaFormat {
        self.format()
    }
}

impl FrameFormat for FrameRef<'_> {
    fn media_format(&self) -> &MediaFormat {
        self.format()
    }
}

impl<T: FrameFormat + ?Sized> FrameFormat for &T {
    fn media_format(&self) -> &MediaFormat {
        (**self).media_format()
    }
}

impl<T: FrameFormat + ?Sized> FrameFormat for Arc<T> {
    fn media_format(&self) -> &MediaFormat {
        (**self).media_format()
    }
}

/// Visible size of `frame` in pixels.
pub(crate) fn frame_size(frame: &impl FrameFormat) -> (u32, u32) {
    let resolution = frame.media_format().resolution;
    (resolution.width.get(), resolution.height.get())
}

/// The pass of a looping replay camera a frame belongs to: `sequence / every`,
/// counting from frame 0. `None` when `every` is 0 (restarts are off).
pub(crate) fn pass_of(sequence: u64, every: u64) -> Option<u64> {
    (every > 0).then(|| sequence / every)
}

/// Records a frame's pass in `last` and says whether the run starts over: the
/// pass is higher than the last one seen. The first pass only sets `last`, so
/// a replay that starts mid-loop (a skipped first frame) restarts at its first
/// new pass, and a pass number is never seen twice.
pub(crate) fn pass_advanced(last: &mut Option<u64>, pass: Option<u64>) -> bool {
    let Some(pass) = pass else {
        return false;
    };
    match *last {
        Some(seen) if pass > seen => {
            *last = Some(pass);
            true
        }
        Some(_) => false,
        None => {
            *last = Some(pass);
            false
        }
    }
}

/// Zero-allocation stack-buffer JSON/scalar formatters backed by Rust 1.100
/// `core::fmt::NumBuffer`, eliminating `core::fmt::Write` dispatch on hot
/// per-frame IPC JSON exporters (`apriltag_json`, `depth_json`, `map_json`,
/// `detections_2d_json`, `imu_fuse`).
pub(crate) mod fast_fmt {
    use core::fmt::{NumBuffer, Write as _};

    #[inline]
    pub(crate) fn push_u64(out: &mut String, v: u64) {
        let mut buf = NumBuffer::new();
        out.push_str(v.format_into(&mut buf));
    }

    #[inline]
    pub(crate) fn push_u32(out: &mut String, v: u32) {
        let mut buf = NumBuffer::new();
        out.push_str(v.format_into(&mut buf));
    }

    #[inline]
    pub(crate) fn push_u8(out: &mut String, v: u8) {
        let mut buf = NumBuffer::new();
        out.push_str(v.format_into(&mut buf));
    }

    #[inline]
    pub(crate) fn push_json_str(out: &mut String, s: &str) {
        out.push('"');
        if !s.bytes().any(|b| b < 0x20 || b == b'"' || b == b'\\') {
            out.push_str(s);
            out.push('"');
            return;
        }
        for ch in s.chars() {
            match ch {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                c if (c as u32) < 0x20 => {
                    let _ = write!(out, "\\u{:04x}", c as u32);
                }
                c => out.push(c),
            }
        }
        out.push('"');
    }

    #[inline]
    pub(crate) fn push_f64_fixed(out: &mut String, raw: f64, decimals: u8) {
        let v = if raw.is_finite() { raw } else { 0.0 };
        let (scale_f, scale_u, d): (f64, u64, usize) = match decimals {
            2 => (100.0, 100, 2),
            3 => (1_000.0, 1_000, 3),
            4 => (10_000.0, 10_000, 4),
            5 => (100_000.0, 100_000, 5),
            6 => (1_000_000.0, 1_000_000, 6),
            _ => (10_000_000.0, 10_000_000, 7),
        };
        if v.abs() > 9.0e9 {
            let _ = write!(out, "{v:.d$}");
            return;
        }
        let scaled = (v * scale_f).round() as i64;
        let abs = if scaled < 0 {
            out.push('-');
            scaled.unsigned_abs()
        } else {
            scaled as u64
        };
        let int_part = abs / scale_u;
        let mut frac = (abs % scale_u) as usize;
        let mut num = NumBuffer::new();
        out.push_str(int_part.format_into(&mut num));
        let mut fbuf = [b'0'; 8];
        fbuf[0] = b'.';
        for i in (1..=d).rev() {
            fbuf[i] = b'0' + (frac % 10) as u8;
            frac /= 10;
        }
        if let Ok(s) = core::str::from_utf8(&fbuf[..=d]) {
            out.push_str(s);
        }
    }

    /// `raw` with the fewest digits that read back as the same `f64`, as
    /// serde_json writes it (`1.25e-7`, `-300.0`, `0.0`): a JSON number that
    /// keeps its full relative precision at any magnitude, where fixed
    /// decimals would round a small variance to 0. A non-finite value is
    /// written as `0.0`. No `fmt` dispatch: about a third of `{:e}`'s cost.
    #[inline]
    pub(crate) fn push_f64_shortest(out: &mut String, raw: f64) {
        use serde_json::ser::{CompactFormatter, Formatter as _};
        let v = if raw.is_finite() { raw } else { 0.0 };
        // The longest shortest form is 24 bytes ("-2.2250738585072014e-308").
        let mut buf = [0u8; 32];
        let mut rest: &mut [u8] = &mut buf;
        if CompactFormatter.write_f64(&mut rest, v).is_err() {
            return;
        }
        let len = 32 - rest.len();
        if let Ok(s) = core::str::from_utf8(&buf[..len]) {
            out.push_str(s);
        }
    }

    #[inline]
    pub(crate) fn push_f32_fixed(out: &mut String, raw: f32, decimals: u8) {
        push_f64_fixed(
            out,
            f64::from(if raw.is_finite() { raw } else { 0.0 }),
            decimals,
        );
    }

    #[cfg(test)]
    mod tests {
        use super::push_f64_shortest;

        #[test]
        fn shortest_form_is_json_and_reads_back_exactly() {
            for v in [
                0.0,
                -0.0,
                1.0,
                -2.5,
                1e-12,
                3.7e-13,
                -4.123_456_789_012_345e-9,
                0.1 + 0.2,
                6.02e23,
                f64::MIN_POSITIVE,
                f64::MAX,
            ] {
                let mut out = String::new();
                push_f64_shortest(&mut out, v);
                let json: serde_json::Value = serde_json::from_str(&out)
                    .unwrap_or_else(|e| panic!("{out:?} is not JSON: {e}"));
                assert!(json.is_number(), "{out}");
                // Rust's parser is correctly rounded (serde_json's default
                // one is not), so it checks that the digits are exact.
                let parsed: f64 = out.parse().expect("f64");
                assert_eq!(parsed.to_bits(), v.to_bits(), "{out}");
            }
            for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut out = String::new();
                push_f64_shortest(&mut out, v);
                assert_eq!(out, "0.0");
            }
        }
    }
}

/// Pooled host frame allocator keyed by `(FourCc, width, height)`, reusing
/// up to 4 frames per shape so steady-state preview rendering does zero heap
/// allocations.
#[derive(Default)]
pub(crate) struct SizedFramePool {
    pool: Option<((FourCc, u32, u32), FramePool<()>)>,
}

impl SizedFramePool {
    pub(crate) fn acquire(
        &mut self,
        fourcc: FourCc,
        w: u32,
        h: u32,
        stamp: FrameStamp,
    ) -> Result<FrameLease, EidosError> {
        let res = Resolution::new(w, h).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "preview frame requires non-zero resolution",
        })?;
        let format = MediaFormat::new(fourcc, res, ColorSpace::Unknown, ColorRange::Full);
        let layouts = eidos_packed_layouts(fourcc, w, h, None, None)?;
        let span = layouts.span().ok_or(EidosError::InvalidFrameDescriptor {
            reason: "preview frame layout span overflowed",
        })?;
        let need_new = self
            .pool
            .as_ref()
            .is_none_or(|(key, _)| *key != (fourcc, w, h));
        if need_new {
            let pool = FramePool::host(4, BufferSize::new(span.max(1), 0))?;
            self.pool = Some(((fourcc, w, h), pool));
        }
        let entry = FrameEntry::new(stamp.sequence, stamp.timestamp_ns, format, layouts);
        if let Some((_, pool)) = self.pool.as_ref()
            && let Ok(lease) = pool.acquire(entry)
        {
            return Ok(lease);
        }
        allocate_host_frame(format, stamp.timestamp_ns, None, None)
    }

    pub(crate) fn wrap_styx(lease: FrameLease) -> Result<StyxFrame, Fault> {
        styx_frame(lease).ok_or(Fault {
            code: 1,
            reason: "failed to wrap preview frame as styx:frame",
        })
    }
}

/// Copies a luma view into an RGB24 plane buffer (`w * h`), setting `R=G=B=Y`.
pub(crate) fn copy_luma_to_rgb24(src: &BorrowedLuma<'_>, dst: &mut [u8], stride: usize) {
    let w = src.width();
    let h = src.height();
    for y in 0..h {
        let srow = &src.line(y)[..w];
        let drow = &mut dst[y * stride..y * stride + w * 3];
        let (pixels, _) = drow.as_chunks_mut::<3>();
        for (px, &l) in pixels.iter_mut().zip(srow.iter()) {
            *px = [l, l, l];
        }
    }
}

/// Writes one pixel `(x, y)` into an RGB24 buffer, clipping to `0..w`, `0..h`.
#[inline]
pub(crate) fn draw_rgb24_pixel(
    buf: &mut [u8],
    stride: usize,
    w: usize,
    h: usize,
    x: i32,
    y: i32,
    rgb: [u8; 3],
) {
    if x < 0 || y < 0 {
        return;
    }
    let (ux, uy) = (x as usize, y as usize);
    if ux >= w || uy >= h {
        return;
    }
    let off = uy * stride + ux * 3;
    if off + 2 < buf.len() {
        buf[off] = rgb[0];
        buf[off + 1] = rgb[1];
        buf[off + 2] = rgb[2];
    }
}

/// Draws a small crosshair of half-size `radius` at `(cx, cy)` on an RGB24 buffer.
pub(crate) fn draw_rgb24_cross(
    buf: &mut [u8],
    stride: usize,
    w: usize,
    h: usize,
    cx: i32,
    cy: i32,
    radius: i32,
    rgb: [u8; 3],
) {
    for d in -radius..=radius {
        draw_rgb24_pixel(buf, stride, w, h, cx + d, cy, rgb);
        draw_rgb24_pixel(buf, stride, w, h, cx, cy + d, rgb);
    }
}

/// Draws a 1px Bresenham line from `(x0, y0)` to `(x1, y1)` on an RGB24 buffer.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_rgb24_line(
    buf: &mut [u8],
    stride: usize,
    w: usize,
    h: usize,
    mut x0: i32,
    mut y0: i32,
    x1: i32,
    y1: i32,
    rgb: [u8; 3],
) {
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    let max_steps = (dx - dy + 2).min(4096);
    for _ in 0..max_steps {
        draw_rgb24_pixel(buf, stride, w, h, x0, y0, rgb);
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
}

/// Colorizes a millimetre depth map into a pooled RGB24 [`StyxFrame`].
pub(crate) fn render_depth_preview(
    pool: &mut SizedFramePool,
    depth_mm: &[u16],
    w: usize,
    h: usize,
    min_depth_m: f64,
    max_depth_m: f64,
    stamp: FrameStamp,
) -> Result<Option<StyxFrame>, Fault> {
    if w == 0 || h == 0 || depth_mm.len() != w * h {
        return Ok(None);
    }
    let min_m = min_depth_m.max(0.05);
    let max_m = max_depth_m.max(min_m + 0.05);
    let (far, near) = (1.0 / max_m, 1.0 / min_m);
    let span = (near - far).max(1e-9);
    let mut lease = pool
        .acquire(FourCc::RG24, w as u32, h as u32, stamp)
        .map_err(node_error)?;
    {
        let mut planes = lease.write().ok_or(Fault {
            code: 1,
            reason: "depth preview frame is not writable",
        })?;
        let plane = planes.plane(0).ok_or(Fault {
            code: 1,
            reason: "depth preview missing plane 0",
        })?;
        let stride = plane.stride;
        for y in 0..h {
            let src_row = &depth_mm[y * w..(y + 1) * w];
            let dst_row = &mut plane.data[y * stride..y * stride + w * 3];
            for (x, &mm) in src_row.iter().enumerate() {
                let idx = if mm == 0 {
                    0u8
                } else {
                    let inv_z = 1000.0 / f64::from(mm);
                    let t = ((inv_z - far) / span).clamp(0.0, 1.0);
                    (1.0 + 254.0 * t).round() as u8
                };
                let rgb = crate::stereo_export::depth_colormap_rgb(idx);
                let off = x * 3;
                dst_row[off] = rgb[0];
                dst_row[off + 1] = rgb[1];
                dst_row[off + 2] = rgb[2];
            }
        }
    }
    SizedFramePool::wrap_styx(lease).map(Some)
}
