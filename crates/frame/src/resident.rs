//! Host copies of a frame's luma plane.
//!
//! [`ResidentLuma::host_copy`] copies a frame's luma plane into a host GREY
//! frame with the source's stride, timestamp and metadata, bit for bit the
//! source's luma plane, in one sequential pass (128-byte loads on NEON64,
//! the platform memcpy elsewhere). [`ResidentLuma::refill`] makes a copy
//! from an earlier frame of the same size the copy of a new one, in place,
//! so a stream of frames of one size allocates nothing after the first.
//!
//! Styx `next` exposes [`FrameLease::is_cpu_uncached`] (`B3`) so multi-pass
//! CPU consumers can copy sequentially once into cached host memory via
//! [`ResidentLuma::ensure_cached`] and read cached frames directly in place.
//!
//! Measured on a Cortex-A76 (CM5), one 640x400 level (256 KB) per frame:
//! the copy runs at the memory's speed, about 1.6 GB/s from an uncached
//! V4L2 buffer (155 us) and 2.3 GB/s from cold cached memory (110 us).
//! Wider or more loads in flight (ldp/ldnp of q registers, 128 to 512 bytes
//! per step) do not read uncached memory faster.

#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{BufferSize, FourCc, FrameEntry, FramePool, Layouts, MediaFormat, PlaneLayout};

use crate::{EidosError, EidosResult, FrameLease, FrameMutability};

/// Host copies of luma planes: [`ResidentLuma::host_copy`] and
/// [`ResidentLuma::refill`].
pub struct ResidentLuma;

impl ResidentLuma {
    /// Whether `frame`'s CPU mapping is uncached or write-combined (Styx B3
    /// hint), meaning multi-pass CPU consumers should copy sequentially once.
    #[inline]
    pub fn is_uncached(frame: &FrameLease) -> bool {
        frame.is_cpu_uncached()
    }

    /// Returns `frame` directly when its CPU mapping is cached, or copies its
    /// luma plane once into `slot` (reusing `slot`'s buffer via [`Self::refill`]
    /// with zero steady-state heap allocations) when [`Self::is_uncached`] is
    /// `true`.
    pub fn ensure_cached<'a>(
        slot: &'a mut Option<FrameLease>,
        frame: &'a FrameLease,
    ) -> EidosResult<&'a FrameLease> {
        if !Self::is_uncached(frame) {
            return Ok(frame);
        }
        let reused = match slot.as_mut() {
            Some(existing) => Self::refill(existing, frame)?,
            None => false,
        };
        if !reused {
            *slot = Some(Self::host_copy(frame)?);
        }
        Ok(slot.as_ref().expect("slot filled above"))
    }

    /// A host copy of `frame`'s luma plane (all rows), bit for bit the
    /// source's. Prefer [`ResidentLuma::refill`] on a copy from an earlier
    /// frame of the same size: it allocates nothing.
    pub fn host_copy(frame: &FrameLease) -> EidosResult<FrameLease> {
        let mut copy = empty_copy(frame)?;
        copy_all(&mut copy, frame)?;
        Ok(copy)
    }

    /// Makes `copy` (a [`ResidentLuma::host_copy`] of an earlier frame) the
    /// host copy of `frame`, in place, when it has `frame`'s size and
    /// stride; `false`, and `copy` untouched, when it does not.
    pub fn refill(copy: &mut FrameLease, frame: &FrameLease) -> EidosResult<bool> {
        if !fits(copy, frame)? {
            return Ok(false);
        }
        let rows = frame.luma_rows()?;
        let (stride, width, height) = (rows.stride(), rows.row_bytes(), rows.len());
        let len = span_end(stride, width, height);
        drop(rows);
        copy.set_entry(host_entry(frame.entry(), stride, len)?)
            .map_err(|_| EidosError::FrameNotWritable {
                mutability: FrameMutability::ReadOnly,
            })?;
        copy_all(copy, frame)?;
        Ok(true)
    }
}

/// Whether `copy` can hold `frame`'s luma copy: sole owner, the same format
/// and plane span.
fn fits(copy: &FrameLease, frame: &FrameLease) -> EidosResult<bool> {
    if !copy.is_sole_owner() {
        return Ok(false);
    }
    let rows = frame.luma_rows()?;
    let (stride, width, height) = (rows.stride(), rows.row_bytes(), rows.len());
    let len = span_end(stride, width, height);
    let src_fmt = *frame.format();
    let format = MediaFormat::new(
        FourCc::GREY,
        src_fmt.resolution,
        src_fmt.color,
        src_fmt.range,
    );
    Ok(*copy.format() == format
        && copy
            .layout_slice()
            .first()
            .is_some_and(|layout| layout.stride == stride && layout.len == len))
}

/// A host frame sized for `frame`'s luma copy, its bytes not yet copied.
fn empty_copy(frame: &FrameLease) -> EidosResult<FrameLease> {
    let rows = frame.luma_rows()?;
    let (stride, width, height) = (rows.stride(), rows.row_bytes(), rows.len());
    let len = span_end(stride, width, height);
    let pool: FramePool<()> = FramePool::host(1, BufferSize::new(len.max(1), 0))?;
    Ok(pool.acquire(host_entry(frame.entry(), stride, len)?)?)
}

/// Copies all of `frame`'s luma rows into `copy` (sized by [`fits`]).
fn copy_all(copy: &mut FrameLease, frame: &FrameLease) -> EidosResult<()> {
    let source = frame.luma_rows()?;
    let (stride, width, height) = (source.stride(), source.row_bytes(), source.len());
    let end = span_end(stride, width, height);
    let bytes = source.as_bytes();
    let mut planes = copy.write().ok_or(EidosError::FrameNotWritable {
        mutability: FrameMutability::ReadOnly,
    })?;
    let dst = planes
        .plane(0)
        .and_then(|plane| plane.data.get_mut(..end))
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "resident luma copy is smaller than its source",
        })?;
    copy_span(dst, &bytes[..end.min(bytes.len())]);
    Ok(())
}

/// The end of a plane's bytes: whole rows (with their padding) up to the
/// last one, which ends at its pixels.
fn span_end(stride: usize, width: usize, height: usize) -> usize {
    if height == 0 {
        0
    } else {
        (height - 1) * stride + width
    }
}

/// The copy's entry: the source's id, timestamp, resolution, color space and
/// range, as a single-plane GREY frame.
fn host_entry(source: &FrameEntry, stride: usize, len: usize) -> EidosResult<FrameEntry> {
    let format = MediaFormat::new(
        FourCc::GREY,
        source.format.resolution,
        source.format.color,
        source.format.range,
    );
    let layouts = Layouts::new(&[PlaneLayout::new(0, stride, len)]).ok_or(
        EidosError::InvalidFrameDescriptor {
            reason: "resident luma single-plane layout failed",
        },
    )?;
    Ok(FrameEntry::new(
        source.id,
        source.timestamp_ns,
        format,
        layouts,
    ))
}

/// Copies `src` into `dst` (equal lengths) in one sequential pass.
fn copy_span(dst: &mut [u8], src: &[u8]) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        neon::copy_span(dst, src);
    }
    #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
    {
        // The platform memcpy: wide loads where the target has them.
        dst.copy_from_slice(src);
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[allow(unsafe_code)]
pub(crate) mod neon {
    use core::arch::aarch64::{vld1q_u8_x4, vst1q_u8_x4};

    /// 128 bytes per step, both 64-byte loads issued before the stores, so
    /// two bursts are in flight on memory every load waits for.
    pub(crate) fn copy_span(dst: &mut [u8], src: &[u8]) {
        assert_eq!(dst.len(), src.len());
        let len = src.len();
        let blocks = len / 128;
        let (s, d) = (src.as_ptr(), dst.as_mut_ptr());
        for block in 0..blocks {
            let at = block * 128;
            // SAFETY: `at + 128 <= len` for both slices (equal lengths); NEON
            // is in the aarch64 base ISA and the loads and stores need no
            // alignment.
            unsafe {
                let a = vld1q_u8_x4(s.add(at));
                let b = vld1q_u8_x4(s.add(at + 64));
                vst1q_u8_x4(d.add(at), a);
                vst1q_u8_x4(d.add(at + 64), b);
            }
        }
        let tail = blocks * 128;
        dst[tail..].copy_from_slice(&src[tail..]);
    }
}
