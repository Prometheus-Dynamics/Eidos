//! Copy-once reads of frames the CPU reads uncached.
//!
//! A frame whose [`FrameLease::cpu_access`] is [`CpuAccess::Uncached`] (an
//! ISP's dma-buf mapped write-combined or uncached) pays memory latency on
//! every read, so a consumer that reads it more than once (a pyramid, a tag
//! search, LK, corners, a depth sweep) copies it first. [`ResidentLuma`]
//! copies the luma plane once per frame into host memory it keeps across
//! frames, in one sequential pass of wide loads, and hands the copy to the
//! consumer. Every other frame (host memory, a cached dma-buf) is handed back
//! as it is: no copy, the same bytes read in place.

use eidos_core::{BufferPool, CpuAccess, FourCc, FrameMeta, MediaFormat};

use crate::{EidosError, EidosResult, FrameLease, FrameMutability, FrameResidency};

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
    pub fn is_uncached(frame: &FrameLease) -> bool {
        frame.cpu_access() == CpuAccess::Uncached && frame.has_luma_plane()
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
        let rows = frame.luma_rows()?;
        let (stride, width, height) = (rows.stride(), rows.row_bytes(), rows.len());
        let len = span_end(stride, width, height, height);
        let meta = host_meta(frame.meta());
        let reusable = entry.copy.as_ref().is_some_and(|copy| {
            copy.meta().format == meta.format
                && copy
                    .layout_slice()
                    .first()
                    .is_some_and(|layout| layout.stride == stride && layout.len == len)
        });
        match &mut entry.copy {
            Some(copy) if reusable => *copy.meta_mut() = meta,
            copy => {
                // A new size: one buffer, kept for the frames after it.
                let buffer = BufferPool::lazy(0, 1).lease_sized(len);
                *copy = Some(FrameLease::single_plane(meta, buffer, len, stride));
            }
        }
        entry.copied = true;
        Ok(())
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
        let dst = copy
            .plane_data_mut(0)
            .and_then(|plane| plane.get_mut(start..end))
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

/// The copy's metadata: the source's (timestamp, clocks, crop), as a GREY
/// frame in host memory.
fn host_meta(source: &FrameMeta) -> FrameMeta {
    let mut meta = source.clone();
    meta.format = MediaFormat::new(FourCc::GREY, source.format.resolution, source.format.color);
    meta.residency = Some(FrameResidency::HostOwned);
    meta.mutability = FrameMutability::ReadOnly;
    meta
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
