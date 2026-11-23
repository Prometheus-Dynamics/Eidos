//! Copy-once reads of frames the CPU reads uncached.
//!
//! # The policy
//!
//! One rule for every Eidos consumer of a frame or pyramid level (the
//! tracked detector in one node, the detector stage nodes, calibration,
//! the live mapper), decided by the lease alone. No mode, no config.
//!
//! - **Cached reads in place.** A plane whose [`FrameLease::cpu_access`] is
//!   [`CpuAccess::Cached`] (host memory, a cached dma-buf synced for the
//!   CPU) is read where it is, by every consumer. It is never copied.
//! - **Uncached is copied once per frame.** A luma plane whose access is
//!   [`CpuAccess::Uncached`] (an ISP or capture buffer mapped
//!   write-combined or uncached) costs a trip to memory on every read. A
//!   consumer that reads it in whole-plane passes (a searched level, the
//!   mapper's frame and levels) reads it through one host copy: a GREY frame
//!   with the source's stride, timestamp and metadata, bit for bit the
//!   source's luma plane. In a graph, the consumers of one frame share that
//!   copy (eidos-daedalus keeps it with the frame's other shared levels),
//!   so each uncached plane is copied once per frame, by its first reader.
//! - **Sparse reads stay in place.** Reads of a few small windows (corner
//!   refinement around the tags on the full-resolution frame) and a single
//!   sequential pass (a downscale that reads its source once) read an
//!   uncached plane in place. A copy would read every byte to save a few.
//! - [`CpuAccess::None`] is not copied either: readers refuse it as before.
//!
//! [`ResidentLuma::is_uncached`] is the one decision. [`ResidentLuma`]
//! holds a consumer's own copies (slot per plane), and also copies a sliced
//! frame's rows as they become final; [`ResidentLuma::host_copy`] and
//! [`ResidentLuma::refill`] make the copies a graph shares. A stream of
//! frames of one size allocates nothing after the first.
//!
//! Measured on a Cortex-A76 (CM5), one 640x400 level (256 KB) per frame:
//! the copy runs at the memory's speed, about 1.6 GB/s from an uncached
//! V4L2 buffer (155 us) and 2.3 GB/s from cold cached memory (110 us).
//! Wider or more loads in flight (ldp/ldnp of q registers, 128 to 512 bytes
//! per step) do not read uncached memory faster. Reading that buffer in
//! place makes the tracked detector about 1.3x slower at the median and 2x
//! at the mean than reading the copy, while copying a cached level only
//! adds the copy (about 35 us a frame).

#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{BufferSize, FourCc, FrameEntry, FramePool, Layouts, MediaFormat, PlaneLayout};

use crate::{EidosError, EidosResult, FrameLease, FrameMutability};

/// Slots a [`ResidentLuma`] keeps: one per frame a consumer reads at once
/// (pyramid levels 0 to 7, say).
pub const RESIDENT_SLOTS: usize = 8;

/// Host copies of the luma planes of uncached frames, reused across frames.
///
/// Each slot holds one frame's copy (a consumer gives pyramid level `n`
/// slot `n`). Per frame, [`ResidentLuma::stage`] (or, for a frame whose rows
/// are still being written, [`ResidentLuma::begin`] then
/// [`ResidentLuma::copy_rows`] as rows become final) prepares the slot, and
/// [`ResidentLuma::get`] gives the frame to read: the copy for an uncached
/// frame, the frame itself for any other. The copy is a GREY frame with the
/// source's stride, timestamp and metadata, so it reads bit for bit as the
/// source's luma plane does. Its buffer is kept, so a stream of frames of
/// one size allocates nothing after the first.
#[derive(Default)]
pub struct ResidentLuma {
    slots: [Slot; RESIDENT_SLOTS],
}

#[derive(Default)]
struct Slot {
    copy: Option<FrameLease>,
    /// Rows of the current frame copied so far.
    rows: usize,
    /// The slot holds the current frame's copy: [`ResidentLuma::get`] gives
    /// it instead of the frame.
    copied: bool,
}

impl ResidentLuma {
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the CPU reads `frame`'s luma uncached, so that a consumer
    /// reading it more than once copies it first.
    ///
    /// Upstream ask B3 / G4: Styx `next`'s `BufferMemory` does not yet expose
    /// cached vs uncached CPU mapping (`styx_frame::CpuAccess` is now the sync
    /// bracket direction `{ Read, Write }`). Until Styx exposes cacheability on
    /// `BufferMemory`, this returns `false` and frames are read in place.
    pub fn is_uncached(_frame: &FrameLease) -> bool {
        false
    }

    /// Prepares `slot` for `frame`, whose rows are final: an uncached frame's
    /// luma is copied (all rows), any other is read in place.
    pub fn stage(&mut self, slot: usize, frame: &FrameLease) -> EidosResult<()> {
        self.begin(slot, frame)?;
        self.copy_rows(slot, frame, usize::MAX)
    }

    /// [`ResidentLuma::stage`], then [`ResidentLuma::get`].
    pub fn resident<'a>(
        &'a mut self,
        slot: usize,
        frame: &'a FrameLease,
    ) -> EidosResult<&'a FrameLease> {
        self.stage(slot, frame)?;
        Ok(self.get(slot, frame))
    }

    /// Prepares `slot` for `frame` while its rows are still being written:
    /// nothing is copied yet ([`ResidentLuma::copy_rows`] copies the rows as
    /// they become final). A frame that is not uncached is read in place.
    pub fn begin(&mut self, slot: usize, frame: &FrameLease) -> EidosResult<()> {
        let Some(entry) = self.slots.get_mut(slot) else {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "resident luma slot out of range",
            });
        };
        entry.rows = 0;
        entry.copied = false;
        if !Self::is_uncached(frame) {
            return Ok(());
        }
        match &mut entry.copy {
            Some(copy) if fits(copy, frame)? => {
                let rows = frame.luma_rows()?;
                let (stride, width, height) = (rows.stride(), rows.row_bytes(), rows.len());
                let len = span_end(stride, width, height, height);
                copy.set_entry(host_entry(frame.entry(), stride, len)?)
                    .map_err(|_| EidosError::FrameNotWritable {
                        mutability: FrameMutability::ReadOnly,
                    })?;
            }
            // A new size: one buffer, kept for the frames after it.
            copy => *copy = Some(empty_copy(frame)?),
        }
        entry.copied = true;
        Ok(())
    }

    /// A host copy of uncached `frame`'s luma plane (all rows), bit for bit
    /// the source's, for a copy several consumers share. Prefer
    /// [`ResidentLuma::refill`] on a copy from an earlier frame of the same
    /// size: it allocates nothing.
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
        let len = span_end(stride, width, height, height);
        drop(rows);
        copy.set_entry(host_entry(frame.entry(), stride, len)?)
            .map_err(|_| EidosError::FrameNotWritable {
                mutability: FrameMutability::ReadOnly,
            })?;
        copy_all(copy, frame)?;
        Ok(true)
    }

    /// Copies `frame`'s luma rows below `rows` (clamped to its height) that
    /// `slot` does not hold yet, as one span. Nothing for a frame read in
    /// place. `frame` is the one [`ResidentLuma::begin`] prepared the slot
    /// for.
    pub fn copy_rows(&mut self, slot: usize, frame: &FrameLease, rows: usize) -> EidosResult<()> {
        let Some(entry) = self.slots.get_mut(slot) else {
            return Ok(());
        };
        if !entry.copied {
            return Ok(());
        }
        let source = frame.luma_rows()?;
        let (stride, width, height) = (source.stride(), source.row_bytes(), source.len());
        let rows = rows.min(height);
        if rows <= entry.rows {
            return Ok(());
        }
        let bytes = source.as_bytes();
        let start = entry.rows * stride;
        let end = span_end(stride, width, height, rows).min(bytes.len());
        let copy = entry
            .copy
            .as_mut()
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "resident luma slot was not begun",
            })?;
        let mut planes = copy.write().ok_or(EidosError::FrameNotWritable {
            mutability: FrameMutability::ReadOnly,
        })?;
        let dst = planes
            .plane(0)
            .and_then(|plane| plane.data.get_mut(start..end))
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "resident luma copy is smaller than its source",
            })?;
        copy_span(dst, &bytes[start..end]);
        entry.rows = rows;
        Ok(())
    }

    /// The frame to read for `slot`: its copy when the slot was prepared for
    /// an uncached frame, else `frame` itself.
    pub fn get<'a>(&'a self, slot: usize, frame: &'a FrameLease) -> &'a FrameLease {
        match self.slots.get(slot) {
            Some(Slot {
                copy: Some(copy),
                copied: true,
                ..
            }) => copy,
            _ => frame,
        }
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
    let len = span_end(stride, width, height, height);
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
    let len = span_end(stride, width, height, height);
    let pool: FramePool<()> = FramePool::host(1, BufferSize::new(len.max(1), 0))?;
    Ok(pool.acquire(host_entry(frame.entry(), stride, len)?)?)
}

/// Copies all of `frame`'s luma rows into `copy` (sized by [`fits`]).
fn copy_all(copy: &mut FrameLease, frame: &FrameLease) -> EidosResult<()> {
    let source = frame.luma_rows()?;
    let (stride, width, height) = (source.stride(), source.row_bytes(), source.len());
    let end = span_end(stride, width, height, height);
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

/// The end of the bytes of the first `rows` rows: whole rows (with their
/// padding) up to the last one, which ends at its pixels.
fn span_end(stride: usize, width: usize, height: usize, rows: usize) -> usize {
    if rows == 0 {
        0
    } else if rows < height {
        rows * stride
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
