//! Borrowed luma planes: caller memory read as an eidos frame, without a copy.
//!
//! A host that already holds a frame (a Daedalus `FrameView` or `SharedFrame`
//! plane, a DMA buffer it mapped) wraps its luma plane with [`BorrowedLuma`]
//! and hands the rows to a detector. Nothing is allocated or copied.

use crate::{
    EidosError, EidosResult, FourCc, FrameFormatClass, FrameLease, FrameLeaseCompat, FrameRef,
    LumaPolicy, LumaSourceKind, PlaneView, luma_source_ref,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Debug)]
enum LumaBacking<'a> {
    Slice(&'a [u8]),
    Frame(PlaneView<'a>),
}

impl LumaBacking<'_> {
    #[inline]
    fn as_slice(&self) -> &[u8] {
        match self {
            Self::Slice(data) => data,
            Self::Frame(plane) => plane.data(),
        }
    }
}

/// A borrowed one-byte luma plane: GREY or R8, or the Y plane of NV12, NV21,
/// I420 or YV12. Row `y` starts `stride` bytes after row `y - 1`, and its
/// first `width` bytes are pixels. The bytes are read in place.
#[derive(Debug)]
pub struct BorrowedLuma<'a> {
    backing: LumaBacking<'a>,
    fourcc: FourCc,
    kind: LumaSourceKind,
    width: usize,
    height: usize,
    stride: usize,
}

impl<'a> BorrowedLuma<'a> {
    /// A luma view over `data`, checked. `fourcc` must be a one-byte luma
    /// format (GREY, R8, or NV12, NV21, I420, YV12 whose Y plane is read),
    /// `width` and `height` must be non-zero, `stride >= width`, and `data`
    /// must cover `(height - 1) * stride + width` bytes. The last row need
    /// not be padded out to `stride`.
    pub fn new(
        fourcc: FourCc,
        data: &'a [u8],
        width: u32,
        height: u32,
        stride: usize,
    ) -> EidosResult<Self> {
        let kind = luma_kind(fourcc)?;
        validate_luma_bounds(data.len(), width, height, stride)?;
        Ok(Self {
            backing: LumaBacking::Slice(data),
            fourcc,
            kind,
            width: width as usize,
            height: height as usize,
            stride,
        })
    }

    /// A tightly packed or strided GREY view, `usize` dimensions: the same
    /// checks as [`BorrowedLuma::new`] with `FourCc::GREY`.
    pub fn grey(
        data: &'a [u8],
        width: usize,
        height: usize,
        stride: usize,
    ) -> EidosResult<BorrowedLuma<'a>> {
        let dims = || EidosError::InvalidFrameDescriptor {
            reason: "luma dimensions exceed u32",
        };
        let width = u32::try_from(width).map_err(|_| dims())?;
        let height = u32::try_from(height).map_err(|_| dims())?;
        Self::new(FourCc::GREY, data, width, height, stride)
    }

    /// A tightly packed GREY view (`stride == width`).
    pub fn tight_grey(
        data: &'a [u8],
        width: usize,
        height: usize,
    ) -> EidosResult<BorrowedLuma<'a>> {
        Self::grey(data, width, height, width)
    }

    /// The first plane of `frame` as luma, when it stores one byte of luma
    /// per pixel (R8, GREY, and the Y plane of NV12, NV21, I420 and YV12;
    /// tight or strided). Nothing is copied.
    pub fn from_frame(frame: &'a FrameLease) -> EidosResult<BorrowedLuma<'a>> {
        Self::from_frame_ref(frame.frame_ref())
    }

    /// [`BorrowedLuma::from_frame`] over a [`FrameRef`]: for a frame from
    /// a pool with any metadata type, read through a CPU window the caller
    /// holds open ([`FrameRef::new`]). Nothing is copied.
    pub fn from_frame_ref(frame: FrameRef<'a>) -> EidosResult<BorrowedLuma<'a>> {
        let source = luma_source_ref(frame, LumaPolicy::PreferNative)?;
        let fourcc = frame.format().code;
        if !matches!(source.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
            return Err(EidosError::UnsupportedFormat { fourcc });
        }
        let shape = frame.plane_shape(0)?;
        let plane = source.first_plane()?;
        let width = shape.width;
        let height = shape.height;
        let stride = plane.stride();
        validate_luma_bounds(plane.data().len(), width as u32, height as u32, stride)?;
        Ok(Self {
            backing: LumaBacking::Frame(plane),
            fourcc,
            kind: source.kind(),
            width,
            height,
            stride,
        })
    }

    /// Runs `f` on the luma plane of `frame`, a lease from a pool with any
    /// metadata type `M`, read in place: the frame's CPU read window (a
    /// dma-buf's sync bracket) is open while `f` runs and closes when this
    /// returns. A view that outlives the call needs the caller's own window:
    /// [`BorrowedLuma::from_frame_ref`].
    pub fn with_frame<M, R>(
        frame: &FrameLease<M>,
        f: impl FnOnce(&BorrowedLuma<'_>) -> R,
    ) -> EidosResult<R> {
        let read = frame.read().ok_or(EidosError::FrameNotReadable {
            residency: frame.memory_kind(),
        })?;
        let view = FrameRef::new(frame.entry(), read.bytes(), frame.memory_kind());
        let luma = BorrowedLuma::from_frame_ref(view)?;
        Ok(f(&luma))
    }

    /// Borrows this view as a slice-backed [`BorrowedLuma`].
    pub fn as_borrowed(&self) -> BorrowedLuma<'_> {
        BorrowedLuma {
            backing: LumaBacking::Slice(self.data()),
            fourcc: self.fourcc,
            kind: self.kind,
            width: self.width,
            height: self.height,
            stride: self.stride,
        }
    }

    /// The same checks as [`BorrowedLuma::new`], over `len` bytes at `ptr`,
    /// for memory the host owns and the Rust borrow rules do not see (a
    /// foreign buffer, a plane a Daedalus `FrameView` maps).
    ///
    /// # Safety
    ///
    /// * `ptr` must be valid for reads of `len` bytes for the whole of `'a`:
    ///   the memory stays allocated, and it stays mapped and CPU-readable
    ///   (for a DMA buffer, the CPU read access has begun and does not end
    ///   before `'a` does). A null `ptr` is refused without a read.
    /// * Nothing (the CPU or a device) may write those bytes while `'a` lives.
    /// * `ptr` need not be aligned: the view reads single bytes.
    /// * `'a` is chosen by the caller and must not outlive the promises above.
    #[allow(unsafe_code)]
    pub unsafe fn from_raw_parts(
        fourcc: FourCc,
        ptr: *const u8,
        len: usize,
        width: u32,
        height: u32,
        stride: usize,
    ) -> EidosResult<BorrowedLuma<'a>> {
        if ptr.is_null() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "luma pointer is null",
            });
        }
        // SAFETY: non-null, aligned for `u8`, and valid for `len` reads for
        // `'a` by the caller's promise (see `# Safety`).
        let data = unsafe { core::slice::from_raw_parts(ptr, len) };
        Self::new(fourcc, data, width, height, stride)
    }

    pub fn fourcc(&self) -> FourCc {
        self.fourcc
    }

    /// How the luma reads: [`LumaSourceKind::Native`] for GREY and R8,
    /// [`LumaSourceKind::Nv12`] for the Y plane of the 4:2:0 formats.
    pub fn kind(&self) -> LumaSourceKind {
        self.kind
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn stride(&self) -> usize {
        self.stride
    }

    /// The bytes from the first pixel on; rows are `stride` bytes apart.
    pub fn data(&self) -> &[u8] {
        self.backing.as_slice()
    }

    /// Row `y`: its `width` pixels, or `None` past the last row.
    pub fn row(&self, y: usize) -> Option<&[u8]> {
        if y >= self.height {
            return None;
        }
        let start = y * self.stride;
        self.data().get(start..start + self.width)
    }

    /// Row `y`: its `width` pixels. Panics past the last row, as slice
    /// indexing does; the hot loops use it where `y` is already in range.
    #[inline]
    pub fn line(&self, y: usize) -> &[u8] {
        let start = y * self.stride;
        &self.data()[start..start + self.width]
    }

    /// Pixel `(x, y)`. Panics outside the plane, as slice indexing does.
    #[inline]
    pub fn at(&self, x: usize, y: usize) -> u8 {
        self.data()[y * self.stride + x]
    }

    /// Every row, top to bottom, as `width` pixels each.
    pub fn rows(&self) -> impl Iterator<Item = &[u8]> + '_ {
        (0..self.height).filter_map(move |y| self.row(y))
    }

    /// Pixel `(x, y)`, or `None` outside the plane.
    pub fn pixel(&self, x: usize, y: usize) -> Option<u8> {
        if x >= self.width {
            return None;
        }
        self.row(y).map(|row| row[x])
    }

    /// The pixels packed tight (`stride == width`) into `out`, which is
    /// cleared first: `width * height` bytes, row after row. `out` keeps its
    /// allocation, so a reused buffer is filled without allocating.
    pub fn copy_tight_into(&self, out: &mut alloc::vec::Vec<u8>) {
        out.clear();
        if self.stride == self.width {
            out.extend_from_slice(&self.data()[..self.width * self.height]);
        } else {
            out.reserve(self.width * self.height);
            for row in self.rows() {
                out.extend_from_slice(row);
            }
        }
    }
}

fn validate_luma_bounds(
    data_len: usize,
    width: u32,
    height: u32,
    stride: usize,
) -> EidosResult<()> {
    if width == 0 || height == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "luma width and height must be non-zero",
        });
    }
    let (width, height) = (width as usize, height as usize);
    if stride < width {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "luma stride is shorter than a row",
        });
    }
    let required = (height - 1)
        .checked_mul(stride)
        .and_then(|bytes| bytes.checked_add(width))
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "luma plane size overflowed",
        })?;
    if data_len < required {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "luma data is shorter than its rows",
        });
    }
    Ok(())
}

fn luma_kind(fourcc: FourCc) -> EidosResult<LumaSourceKind> {
    match FrameFormatClass::from_fourcc(fourcc) {
        FrameFormatClass::Luma8 => Ok(LumaSourceKind::Native),
        FrameFormatClass::Nv12
        | FrameFormatClass::Nv21
        | FrameFormatClass::I420
        | FrameFormatClass::Yv12 => Ok(LumaSourceKind::Nv12),
        _ => Err(EidosError::UnsupportedFormat { fourcc }),
    }
}
