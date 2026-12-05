//! Building blocks for the op crates' catalog adapters
//! (`eidos_core::catalog`).
//!
//! A catalog op writes caller-held outputs: [`ensure_frame`] and friends
//! resize one only when its shape or format changes, so a warm call
//! allocates nothing. Ops that write a raster wrapper (`LumaFrame`,
//! `EdgeFrame`, ...) get one lent around the output frame by a [`Lender`],
//! without moving pixels. The adapters below cover the common op shapes;
//! each takes the op and a function applying it, so a descriptor builds one
//! with a closure:
//!
//! ```ignore
//! instantiate: |params| frame_to_luma(GaussianBlur::new(BlurConfig::from_params(params)),
//!     |op, src, dst| op.apply(FrameToFrameArgs { src, dst })),
//! ```
//!
//! | Adapter | Inputs | Outputs | The op writes |
//! | --- | --- | --- | --- |
//! | [`frame_to_luma`] | frame | frame (R8, input size) | a `LumaFrame` from the frame |
//! | [`frame_to_edge`] | frame | frame (R8, input size) | an `EdgeFrame` from the frame |
//! | [`luma_in_place`] | frame | frame (R8, input size) | the frame's luma, in place |
//! | [`frame_to_r8`] | frame | frame (R8, input size) | a frame from the frame |
//! | [`frame_to_format`] | frame | frame (given format or the input's, input size) | a frame from the frame |
//! | [`frame_in_place`] | frame | frame (input format and size) | a copy of the frame, in place |
//! | [`frame_to_mask`] | frame | mask (input size) | a `MaskFrame` from the frame |
//! | [`mask_to_mask`] | mask | mask (input size) | a `MaskFrame` from the mask |
//! | [`mask_in_place`] | mask | mask (input size) | a copy of the mask, in place |
//!
//! Every adapter stamps its outputs with the input's timestamp.

use eidos_core::catalog::{CatalogOp, OpInputs, OpOutputs};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{EdgeFrame, HeatMapFrame, LumaFrame, MotionMask, OverlayFrame};

use crate::{EidosResult, FourCc, FrameLease, FrameRef, LumaPolicy, MaskFrame, MediaFormat};

/// A frame [`frame_size`] reads the size of: a lease, or a view of a frame
/// of any build ([`FrameRef`]).
pub trait FrameSize {
    fn media_format(&self) -> &MediaFormat;
}

impl FrameSize for FrameLease {
    #[inline]
    fn media_format(&self) -> &MediaFormat {
        self.format()
    }
}

impl FrameSize for FrameRef<'_> {
    #[inline]
    fn media_format(&self) -> &MediaFormat {
        self.format()
    }
}

/// Visible size of `frame` in pixels.
pub fn frame_size(frame: &(impl FrameSize + ?Sized)) -> (u32, u32) {
    let resolution = frame.media_format().resolution;
    (resolution.width.get(), resolution.height.get())
}

/// Makes `dst` a `width` x `height` frame of `fourcc`, reallocating only
/// when it is not one already. The pixels are left as they are.
pub fn ensure_frame(
    dst: &mut FrameLease,
    fourcc: FourCc,
    width: u32,
    height: u32,
) -> EidosResult<()> {
    if dst.format().code != fourcc || frame_size(dst) != (width, height) {
        *dst = crate::allocate(fourcc, width, height)?;
    }
    Ok(())
}

/// Makes `dst` a `width` x `height` frame in `src`'s format and colour
/// space, reallocating only when it is not one already.
pub fn ensure_resized_like(
    dst: &mut FrameLease,
    src: FrameRef<'_>,
    width: u32,
    height: u32,
) -> EidosResult<()> {
    let format = *src.format();
    let dst_format = *dst.format();
    if dst_format.code != format.code
        || dst_format.color != format.color
        || frame_size(dst) != (width, height)
    {
        *dst = crate::allocate_resized_like(src, width, height)?;
    }
    Ok(())
}

/// Makes `dst` a frame of `src`'s format, colour space and size.
pub fn ensure_like(dst: &mut FrameLease, src: FrameRef<'_>) -> EidosResult<()> {
    let (width, height) = frame_size(&src);
    ensure_resized_like(dst, src, width, height)
}

/// Makes `dst` a `width` x `height` mask, reallocating only when it is not
/// one already.
pub fn ensure_mask(dst: &mut MaskFrame, width: u32, height: u32) -> EidosResult<()> {
    if dst.as_frame().format().code != FourCc::R8 || frame_size(dst.as_frame()) != (width, height) {
        *dst = crate::allocate_mask(width, height)?;
    }
    Ok(())
}

/// Copies `src`'s capture time and sequence (its entry's `timestamp_ns` and
/// `id`) to `dst`, so a frame made from `src` names the frame it was made
/// from.
pub fn stamp(dst: &mut FrameLease, src: FrameRef<'_>) {
    let mut entry = *dst.entry();
    entry.timestamp_ns = src.timestamp_ns();
    entry.id = src.id();
    let _ = dst.set_entry(entry);
}

/// Copies the luma of `src` (any luma source: R8, GREY, NV12, YUYV or
/// packed RGB) into the visible pixels of `dst`, an R8 frame of its size.
pub fn copy_luma(src: FrameRef<'_>, dst: &mut FrameLease) -> EidosResult<()> {
    let rows = crate::luma_source_ref(src, LumaPolicy::PreferNative)?.rows()?;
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

/// Copies the visible pixels of the first plane of `src` into `dst`, a
/// single-plane frame of the same format and size.
pub fn copy_plane(src: FrameRef<'_>, dst: &mut FrameLease) -> EidosResult<()> {
    let rows = src.visible_rows(0)?;
    dst.visible_rows_mut(0)?.for_each_row_mut(|y, mut row| {
        if let Some(source) = rows.row(y) {
            let data = row.data();
            let len = data.len().min(source.data().len());
            data[..len].copy_from_slice(&source.data()[..len]);
        }
    });
    Ok(())
}

/// Zeroes the visible pixels of the first plane of `frame`.
pub fn clear(frame: &mut FrameLease) -> EidosResult<()> {
    frame.visible_rows_mut(0)?.for_each_row_mut(|_, mut row| {
        row.data().fill(0);
    });
    Ok(())
}

/// A raster wrapper a [`Lender`] lends around a frame.
pub trait Raster: Sized {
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

raster!(
    LumaFrame,
    EdgeFrame,
    MaskFrame,
    MotionMask,
    HeatMapFrame,
    OverlayFrame
);

/// An R8 raster wrapper an adapter owns, for ops that read a wrapper
/// (`&EdgeFrame`, `&MotionMask`) where the catalog hands it a frame or a
/// mask: the input's luma is copied in, into a raster reallocated only when
/// the size changes.
pub struct Held<W> {
    raster: Option<W>,
}

impl<W> Default for Held<W> {
    fn default() -> Self {
        Self { raster: None }
    }
}

impl<W: Raster> Held<W> {
    /// The held raster, holding the luma of `src`.
    pub fn copy_of(&mut self, src: FrameRef<'_>) -> EidosResult<&mut W> {
        let (width, height) = frame_size(&src);
        let raster = match &mut self.raster {
            Some(raster) => raster,
            empty => empty.insert(W::wrap(crate::allocate(FourCc::R8, width, height)?)),
        };
        ensure_frame(raster.frame_mut(), FourCc::R8, width, height)?;
        stamp(raster.frame_mut(), src);
        copy_luma(src, raster.frame_mut())?;
        Ok(raster)
    }
}

/// Lends a frame to code that writes raster wrapper `W`: the frame is
/// swapped into a spare wrapper and back, so no pixels move. Between calls
/// the spare holds a one-pixel placeholder (allocated once).
pub struct Lender<W> {
    spare: Option<W>,
}

impl<W> Default for Lender<W> {
    fn default() -> Self {
        Self { spare: None }
    }
}

impl<W: Raster> Lender<W> {
    /// Runs `write` on `frame` as a `W`.
    pub fn lend<R>(
        &mut self,
        frame: &mut FrameLease,
        write: impl FnOnce(&mut W) -> EidosResult<R>,
    ) -> EidosResult<R> {
        let spare = match &mut self.spare {
            Some(spare) => spare,
            empty => empty.insert(W::wrap(crate::allocate(FourCc::R8, 1, 1)?)),
        };
        core::mem::swap(frame, spare.frame_mut());
        let written = write(spare);
        core::mem::swap(frame, spare.frame_mut());
        written
    }
}

/// [`frame_to_luma`]'s adapter.
pub struct FrameToRaster<Op, W> {
    op: Op,
    lender: Lender<W>,
    apply: fn(&mut Op, FrameRef<'_>, &mut W) -> EidosResult<()>,
}

impl<Op: Send, W: Raster + Send> CatalogOp for FrameToRaster<Op, W> {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let dst = outputs.get::<FrameLease>(0)?;
        let (width, height) = frame_size(&src);
        ensure_frame(dst, FourCc::R8, width, height)?;
        stamp(dst, src);
        let Self { op, lender, apply } = self;
        lender.lend(dst, |raster| apply(op, src, raster))
    }
}

/// An op that reads a frame and writes a `LumaFrame` of its size.
pub fn frame_to_luma<Op: Send + 'static>(
    op: Op,
    apply: fn(&mut Op, FrameRef<'_>, &mut LumaFrame) -> EidosResult<()>,
) -> EidosResult<Box<dyn CatalogOp>> {
    Ok(Box::new(FrameToRaster {
        op,
        lender: Lender::default(),
        apply,
    }))
}

/// An op that reads a frame and writes an `EdgeFrame` of its size.
pub fn frame_to_edge<Op: Send + 'static>(
    op: Op,
    apply: fn(&mut Op, FrameRef<'_>, &mut EdgeFrame) -> EidosResult<()>,
) -> EidosResult<Box<dyn CatalogOp>> {
    Ok(Box::new(FrameToRaster {
        op,
        lender: Lender::default(),
        apply,
    }))
}

/// [`frame_to_r8`]'s adapter.
pub struct FrameToR8<Op> {
    op: Op,
    apply: fn(&mut Op, FrameRef<'_>, &mut FrameLease) -> EidosResult<()>,
}

impl<Op: Send> CatalogOp for FrameToR8<Op> {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let dst = outputs.get::<FrameLease>(0)?;
        let (width, height) = frame_size(&src);
        ensure_frame(dst, FourCc::R8, width, height)?;
        stamp(dst, src);
        (self.apply)(&mut self.op, src, dst)
    }
}

/// An op that reads a frame and writes an R8 frame of its size.
pub fn frame_to_r8<Op: Send + 'static>(
    op: Op,
    apply: fn(&mut Op, FrameRef<'_>, &mut FrameLease) -> EidosResult<()>,
) -> EidosResult<Box<dyn CatalogOp>> {
    Ok(Box::new(FrameToR8 { op, apply }))
}

/// Copies every plane's visible pixels of `src` into `dst`, a frame of the
/// same format and size.
pub fn copy_frame(src: FrameRef<'_>, dst: &mut FrameLease) -> EidosResult<()> {
    for plane in 0..src.layout_slice().len() {
        let rows = src.visible_rows(plane)?;
        dst.visible_rows_mut(plane)?.for_each_row_mut(|y, mut row| {
            if let Some(source) = rows.row(y) {
                let data = row.data();
                let len = data.len().min(source.data().len());
                data[..len].copy_from_slice(&source.data()[..len]);
            }
        });
    }
    Ok(())
}

/// [`frame_to_format`]'s adapter: the output's format is `fourcc`, or the
/// input's when `None`.
pub struct FrameToFormat<Op> {
    op: Op,
    fourcc: Option<FourCc>,
    apply: fn(&mut Op, FrameRef<'_>, &mut FrameLease) -> EidosResult<()>,
}

impl<Op: Send> CatalogOp for FrameToFormat<Op> {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let dst = outputs.get::<FrameLease>(0)?;
        let (width, height) = frame_size(&src);
        match self.fourcc {
            Some(fourcc) => ensure_frame(dst, fourcc, width, height)?,
            None => ensure_like(dst, src)?,
        }
        stamp(dst, src);
        (self.apply)(&mut self.op, src, dst)
    }
}

/// An op that reads a frame and writes a frame of its size in `fourcc`, or
/// in the input's format when `None`.
pub fn frame_to_format<Op: Send + 'static>(
    op: Op,
    fourcc: Option<FourCc>,
    apply: fn(&mut Op, FrameRef<'_>, &mut FrameLease) -> EidosResult<()>,
) -> EidosResult<Box<dyn CatalogOp>> {
    Ok(Box::new(FrameToFormat { op, fourcc, apply }))
}

/// [`frame_in_place`]'s adapter.
pub struct FrameInPlace<Op> {
    op: Op,
    apply: fn(&mut Op, &mut FrameLease) -> EidosResult<()>,
}

impl<Op: Send> CatalogOp for FrameInPlace<Op> {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let dst = outputs.get::<FrameLease>(0)?;
        ensure_like(dst, src)?;
        stamp(dst, src);
        copy_frame(src, dst)?;
        (self.apply)(&mut self.op, dst)
    }
}

/// An op that rewrites a frame in place: the output is a copy of the input
/// in its format, then the op.
pub fn frame_in_place<Op: Send + 'static>(
    op: Op,
    apply: fn(&mut Op, &mut FrameLease) -> EidosResult<()>,
) -> EidosResult<Box<dyn CatalogOp>> {
    Ok(Box::new(FrameInPlace { op, apply }))
}

/// [`luma_in_place`]'s adapter.
pub struct LumaInPlace<Op> {
    op: Op,
    lender: Lender<LumaFrame>,
    apply: fn(&mut Op, &mut LumaFrame) -> EidosResult<()>,
}

impl<Op: Send> CatalogOp for LumaInPlace<Op> {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let dst = outputs.get::<FrameLease>(0)?;
        let (width, height) = frame_size(&src);
        ensure_frame(dst, FourCc::R8, width, height)?;
        stamp(dst, src);
        copy_luma(src, dst)?;
        let Self { op, lender, apply } = self;
        lender.lend(dst, |luma| apply(op, luma))
    }
}

/// An op that rewrites a luma plane in place: the output is the input's
/// luma, then the op.
pub fn luma_in_place<Op: Send + 'static>(
    op: Op,
    apply: fn(&mut Op, &mut LumaFrame) -> EidosResult<()>,
) -> EidosResult<Box<dyn CatalogOp>> {
    Ok(Box::new(LumaInPlace {
        op,
        lender: Lender::default(),
        apply,
    }))
}

/// [`frame_to_mask`]'s adapter.
pub struct FrameToMask<Op> {
    op: Op,
    apply: fn(&mut Op, FrameRef<'_>, &mut MaskFrame) -> EidosResult<()>,
}

impl<Op: Send> CatalogOp for FrameToMask<Op> {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let dst = outputs.get::<MaskFrame>(0)?;
        let (width, height) = frame_size(&src);
        ensure_mask(dst, width, height)?;
        stamp(dst.as_frame_mut(), src);
        (self.apply)(&mut self.op, src, dst)
    }
}

/// An op that reads a frame and writes a mask of its size.
pub fn frame_to_mask<Op: Send + 'static>(
    op: Op,
    apply: fn(&mut Op, FrameRef<'_>, &mut MaskFrame) -> EidosResult<()>,
) -> EidosResult<Box<dyn CatalogOp>> {
    Ok(Box::new(FrameToMask { op, apply }))
}

/// [`mask_to_mask`]'s adapter.
pub struct MaskToMask<Op> {
    op: Op,
    apply: fn(&mut Op, &MaskFrame, &mut MaskFrame) -> EidosResult<()>,
}

impl<Op: Send> CatalogOp for MaskToMask<Op> {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.get::<MaskFrame>(0)?;
        let dst = outputs.get::<MaskFrame>(0)?;
        let (width, height) = frame_size(src.as_frame());
        ensure_mask(dst, width, height)?;
        stamp(dst.as_frame_mut(), src.as_frame().into());
        (self.apply)(&mut self.op, src, dst)
    }
}

/// An op that reads a mask and writes a mask of its size.
pub fn mask_to_mask<Op: Send + 'static>(
    op: Op,
    apply: fn(&mut Op, &MaskFrame, &mut MaskFrame) -> EidosResult<()>,
) -> EidosResult<Box<dyn CatalogOp>> {
    Ok(Box::new(MaskToMask { op, apply }))
}

/// [`mask_in_place`]'s adapter.
pub struct MaskInPlace<Op> {
    op: Op,
    apply: fn(&mut Op, &mut MaskFrame) -> EidosResult<()>,
}

impl<Op: Send> CatalogOp for MaskInPlace<Op> {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.get::<MaskFrame>(0)?;
        let dst = outputs.get::<MaskFrame>(0)?;
        let (width, height) = frame_size(src.as_frame());
        ensure_mask(dst, width, height)?;
        stamp(dst.as_frame_mut(), src.as_frame().into());
        copy_plane(src.as_frame().into(), dst.as_frame_mut())?;
        (self.apply)(&mut self.op, dst)
    }
}

/// An op that rewrites a mask in place: the output is a copy of the input,
/// then the op.
pub fn mask_in_place<Op: Send + 'static>(
    op: Op,
    apply: fn(&mut Op, &mut MaskFrame) -> EidosResult<()>,
) -> EidosResult<Box<dyn CatalogOp>> {
    Ok(Box::new(MaskInPlace { op, apply }))
}
