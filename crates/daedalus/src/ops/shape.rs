//! What the op nodes share: outputs sized to their input, written in
//! place in pooled frames and masks.
//!
//! Op outputs travel as Styx frames (`styx:framelease`) or as
//! [`Mask`]s (`eidos:mask`), so ops chain with each other and with the
//! ArUco nodes. An op that writes a raster wrapper (`LumaFrame`,
//! `EdgeFrame`) gets one around the pooled frame without moving pixels.

use std::sync::Arc;

use daedalus::runtime::NodeError;
use eidos_core::{EdgeFrame, EidosResult, FourCc, FrameLease, LumaFrame, MaskFrame, MotionMask};

use crate::support::{OutputPool, frame_size, node_error};
use crate::types::{Mask, PyramidPlacement};

/// Raster wrappers an op writes into.
pub(crate) trait Raster {
    fn wrap(frame: FrameLease) -> Self;
    fn frame_mut(&mut self) -> &mut FrameLease;
}

macro_rules! raster {
    ($($ty:ty),*) => {$(
        impl Raster for $ty {
            fn wrap(frame: FrameLease) -> Self {
                Self::from_frame_unchecked(frame)
            }

            fn frame_mut(&mut self) -> &mut FrameLease {
                self.as_frame_mut()
            }
        }
    )*};
}

raster!(LumaFrame, EdgeFrame, MaskFrame, MotionMask);

/// An R8 frame of `width` x `height`.
pub(crate) fn luma_frame(width: u32, height: u32) -> EidosResult<FrameLease> {
    eidos_frame::allocate(FourCc::R8, width, height)
}

/// Copies the luma of `src` (any luma source: R8, GREY, NV12, YUYV or
/// packed RGB) into the visible pixels of `dst`, a luma frame of its size.
pub(crate) fn copy_luma(src: &FrameLease, dst: &mut FrameLease) -> EidosResult<()> {
    let rows = eidos_frame::luma_source(src, eidos_frame::LumaPolicy::PreferNative)?.rows()?;
    let mut copied = Ok(());
    dst.visible_rows_mut(0)?.for_each_row_mut(|y, mut row| {
        if copied.is_ok() {
            copied = rows
                .row(y)
                .and_then(|source| source.copy_luma_to(row.data()))
                .map(|_| ());
        }
    });
    copied
}

/// Runs `write` on `frame` lent to raster wrapper `W`: the frame is
/// swapped into `spare` and back, so no pixels move. Between calls `spare`
/// holds a one-pixel placeholder.
pub(crate) fn lend<W: Raster>(
    frame: &mut FrameLease,
    spare: &mut Option<W>,
    write: impl FnOnce(&mut W) -> EidosResult<()>,
) -> EidosResult<()> {
    let spare = match spare {
        Some(spare) => spare,
        empty => empty.insert(W::wrap(luma_frame(1, 1)?)),
    };
    std::mem::swap(frame, spare.frame_mut());
    let written = write(spare);
    std::mem::swap(frame, spare.frame_mut());
    written
}

/// Frame outputs of one node, written as raster wrapper `W`.
pub(crate) struct FrameOutputs<W> {
    pool: OutputPool<FrameLease>,
    /// Lent around the frame being written; between calls it holds a
    /// one-pixel placeholder.
    spare: Option<W>,
}

impl<W> Default for FrameOutputs<W> {
    fn default() -> Self {
        Self {
            pool: OutputPool::default(),
            spare: None,
        }
    }
}

impl<W: Raster> FrameOutputs<W> {
    /// An R8 output of `width` x `height` stamped with `timestamp`,
    /// written by `write` through `W`.
    pub(crate) fn write(
        &mut self,
        width: u32,
        height: u32,
        timestamp: u64,
        write: impl FnOnce(&mut W) -> EidosResult<()>,
    ) -> Result<Arc<FrameLease>, NodeError> {
        let spare = &mut self.spare;
        self.pool
            .fill(
                || luma_frame(width, height),
                |frame| {
                    if frame_size(frame) != (width, height) {
                        *frame = luma_frame(width, height)?;
                    }
                    frame.meta_mut().timestamp = timestamp;
                    lend(frame, spare, write)
                },
            )
            .map_err(node_error)
    }

    /// An output the size of `src`, stamped with its timestamp.
    pub(crate) fn write_like(
        &mut self,
        src: &FrameLease,
        write: impl FnOnce(&mut W) -> EidosResult<()>,
    ) -> Result<Arc<FrameLease>, NodeError> {
        let (width, height) = frame_size(src);
        self.write(width, height, src.meta().timestamp, write)
    }
}

/// Frame outputs in the source's own format (geometry ops).
#[derive(Default)]
pub(crate) struct SameFormatOutputs {
    pool: OutputPool<FrameLease>,
}

impl SameFormatOutputs {
    /// A `width` x `height` frame in `src`'s format, stamped with its
    /// timestamp, written by `write`.
    pub(crate) fn write(
        &mut self,
        src: &FrameLease,
        width: u32,
        height: u32,
        write: impl FnOnce(&mut FrameLease) -> EidosResult<()>,
    ) -> Result<Arc<FrameLease>, NodeError> {
        let fourcc = src.meta().format.code;
        self.pool
            .fill(
                || eidos_frame::allocate_resized_like(src, width, height),
                |frame| {
                    if frame_size(frame) != (width, height) || frame.meta().format.code != fourcc {
                        *frame = eidos_frame::allocate_resized_like(src, width, height)?;
                    }
                    frame.meta_mut().timestamp = src.meta().timestamp;
                    write(frame)
                },
            )
            .map_err(node_error)
    }
}

/// Mask outputs of one node.
#[derive(Default)]
pub(crate) struct MaskOutputs {
    pool: OutputPool<Mask>,
}

impl MaskOutputs {
    /// A mask at `placement`, written by `write`.
    pub(crate) fn write(
        &mut self,
        placement: PyramidPlacement,
        timestamp: u64,
        write: impl FnOnce(&mut MaskFrame) -> EidosResult<()>,
    ) -> Result<Arc<Mask>, NodeError> {
        let (width, height) = (placement.width, placement.height);
        self.pool
            .fill(
                || {
                    Ok(Mask {
                        mask: eidos_frame::allocate_mask(width, height)?,
                        placement,
                    })
                },
                |mask| {
                    if frame_size(mask.mask.as_frame()) != (width, height) {
                        mask.mask = eidos_frame::allocate_mask(width, height)?;
                    }
                    mask.placement = placement;
                    mask.mask.as_frame_mut().meta_mut().timestamp = timestamp;
                    write(&mut mask.mask)
                },
            )
            .map_err(node_error)
    }

    /// A full-frame mask the size of `src`.
    pub(crate) fn write_like(
        &mut self,
        src: &FrameLease,
        write: impl FnOnce(&mut MaskFrame) -> EidosResult<()>,
    ) -> Result<Arc<Mask>, NodeError> {
        let (width, height) = frame_size(src);
        let placement = PyramidPlacement {
            level: 0,
            width,
            height,
            frame_width: width,
            frame_height: height,
        };
        self.write(placement, src.meta().timestamp, write)
    }
}
