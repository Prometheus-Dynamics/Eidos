//! Node state helpers: reused outputs, cached stages, error mapping.

use std::sync::Arc;

use daedalus_cpu_author::{Ctx, Fault};
use eidos_core::{EidosError, FrameLease, FrameRef, MediaFormat};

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

    #[inline]
    pub(crate) fn push_f32_fixed(out: &mut String, raw: f32, decimals: u8) {
        push_f64_fixed(
            out,
            f64::from(if raw.is_finite() { raw } else { 0.0 }),
            decimals,
        );
    }
}
