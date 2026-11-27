//! Compatibility views and helpers over Styx `next` [`FrameLease`]s (A4 / MV-COMPAT).
//!
//! Op crates read and write frame planes through [`FrameLeaseCompat`], [`VisibleRows`],
//! [`VisibleRowsMut`], [`PlaneView`], and [`PlaneMutView`], which hold Styx `next`'s
//! bracketed [`CpuRead`] / [`PlanesMut`] guards without `unsafe` or steady-state allocation.

use core::ops::{Deref, DerefMut};

#[allow(unused_imports)]
use crate::prelude::*;
use crate::{
    BufferSize, ColorSpace, CpuRead, EidosError, FourCc, FrameEntry, FrameLease, FrameMutability,
    FramePool, FrameResidency, Layouts, MediaFormat, PlaneLayout, PlanesMut, packed_layouts,
    plane_geometry,
};
use smallvec::SmallVec;

/// Packed 16-bit little-endian RGB565 (`V4L2_PIX_FMT_RGB565`, `RGBP`), 2 bytes/pixel.
pub const FOURCC_RGB565: FourCc = FourCc::new(*b"RGBP");

/// Packed 16-bit big-endian RGB565 (`V4L2_PIX_FMT_RGB565X`, `RGBR`), 2 bytes/pixel.
pub const FOURCC_RGB565_BE: FourCc = FourCc::new(*b"RGBR");

/// Whether `fourcc` is a packed 16-bit RGB565 format (`RGBP` little-endian or `RGBR` big-endian).
#[inline]
pub const fn is_rgb565_fourcc(fourcc: FourCc) -> bool {
    let raw = fourcc.to_u32();
    raw == FOURCC_RGB565.to_u32() || raw == FOURCC_RGB565_BE.to_u32()
}

fn compat_plane_geoms(
    code: FourCc,
    width: u32,
    height: u32,
) -> Result<SmallVec<[(usize, usize); 3]>, EidosError> {
    if is_rgb565_fourcc(code) {
        if width == 0 || height == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "frame dimensions must be non-zero",
            });
        }
        let row_bytes =
            (width as usize)
                .checked_mul(2)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "RGB565 row byte count overflowed",
                })?;
        let mut out = SmallVec::new();
        out.push((row_bytes, height as usize));
        return Ok(out);
    }
    let geom = plane_geometry(code, width, height)?;
    let mut out = SmallVec::new();
    for g in &*geom {
        out.push((g.row_bytes, g.rows));
    }
    Ok(out)
}

/// Computes packed [`Layouts`] for `code`, extending Styx's built-in table with
/// packed 16-bit RGB565 (`FOURCC_RGB565` / `FOURCC_RGB565_BE`).
pub fn eidos_packed_layouts(
    code: FourCc,
    width: u32,
    height: u32,
    stride_align: Option<usize>,
    plane_align: Option<usize>,
) -> Result<Layouts, EidosError> {
    if is_rgb565_fourcc(code) {
        if width == 0 || height == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "frame dimensions must be non-zero",
            });
        }
        let row_bytes =
            (width as usize)
                .checked_mul(2)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "RGB565 row byte count overflowed",
                })?;
        let align = stride_align.unwrap_or(1).max(1);
        let rem = row_bytes % align;
        let stride = if rem == 0 {
            row_bytes
        } else {
            row_bytes
                .checked_add(align - rem)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "RGB565 stride overflowed",
                })?
        };
        let len =
            stride
                .checked_mul(height as usize)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "RGB565 plane byte length overflowed",
                })?;
        return Layouts::new(&[PlaneLayout::new(0, stride, len)]).ok_or(
            EidosError::InvalidFrameDescriptor {
                reason: "failed to construct RGB565 layout",
            },
        );
    }
    Ok(packed_layouts(
        code,
        width,
        height,
        stride_align,
        plane_align,
    )?)
}

/// Snapshot of a frame's format, dimensions, timestamp, and plane layouts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameLeaseDescriptor {
    pub fourcc: FourCc,
    pub width: u32,
    pub height: u32,
    pub color_space: ColorSpace,
    pub timestamp: u64,
    pub planes: SmallVec<[PlaneLayout; 3]>,
}

/// Geometry of one plane within a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FramePlaneShape {
    pub width: usize,
    pub height: usize,
    pub row_bytes: usize,
    pub stride: usize,
}

/// One visible row slice from a readable plane.
#[derive(Clone, Copy, Debug)]
pub struct VisibleRow<'a>(&'a [u8]);

impl<'a> VisibleRow<'a> {
    #[inline]
    pub fn data(&self) -> &'a [u8] {
        self.0
    }
}

impl Deref for VisibleRow<'_> {
    type Target = [u8];
    #[inline]
    fn deref(&self) -> &[u8] {
        self.0
    }
}

/// One visible row slice from a writable plane.
#[derive(Debug)]
pub struct VisibleRowMut<'a>(&'a mut [u8]);

impl<'a> VisibleRowMut<'a> {
    #[inline]
    pub fn data(&mut self) -> &mut [u8] {
        self.0
    }

    #[inline]
    pub fn as_slice(&self) -> &[u8] {
        self.0
    }
}

impl Deref for VisibleRowMut<'_> {
    type Target = [u8];
    #[inline]
    fn deref(&self) -> &[u8] {
        self.0
    }
}

impl DerefMut for VisibleRowMut<'_> {
    #[inline]
    fn deref_mut(&mut self) -> &mut [u8] {
        self.0
    }
}

/// Borrowed view of one readable plane, keeping its Styx `CpuRead` sync bracket open.
///
/// The plane's bytes are sliced once when the view opens, so [`PlaneView::data`] is a field
/// read, not a re-slice of the whole buffer.
#[derive(Debug)]
pub struct PlaneView<'a> {
    _read: CpuRead<'a, ()>,
    data: &'a [u8],
    stride: usize,
}

impl<'a> PlaneView<'a> {
    #[inline]
    pub fn data(&self) -> &[u8] {
        self.data
    }

    #[inline]
    pub fn stride(&self) -> usize {
        self.stride
    }
}

impl Deref for PlaneView<'_> {
    type Target = [u8];
    #[inline]
    fn deref(&self) -> &[u8] {
        self.data()
    }
}

impl PartialEq for PlaneView<'_> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.data() == other.data()
    }
}

impl Eq for PlaneView<'_> {}

impl PartialEq<[u8]> for PlaneView<'_> {
    #[inline]
    fn eq(&self, other: &[u8]) -> bool {
        self.data() == other
    }
}

impl PartialEq<&[u8]> for PlaneView<'_> {
    #[inline]
    fn eq(&self, other: &&[u8]) -> bool {
        self.data() == *other
    }
}

impl PartialEq<Vec<u8>> for PlaneView<'_> {
    #[inline]
    fn eq(&self, other: &Vec<u8>) -> bool {
        self.data() == other.as_slice()
    }
}

/// Borrowed view of one writable plane, keeping its Styx `PlanesMut` write window open.
#[derive(Debug)]
pub struct PlaneMutView<'a> {
    write: PlanesMut<'a>,
    offset: usize,
    len: usize,
    stride: usize,
}

impl<'a> PlaneMutView<'a> {
    #[inline]
    pub fn data(&mut self) -> &mut [u8] {
        &mut self.write.bytes()[self.offset..self.offset + self.len]
    }

    #[inline]
    pub fn stride(&self) -> usize {
        self.stride
    }
}

impl Deref for PlaneMutView<'_> {
    type Target = [u8];
    #[inline]
    fn deref(&self) -> &[u8] {
        // Note: `PlanesMut::bytes` requires `&mut self`; callers needing immutable
        // access should use `PlaneView`. `Deref` is only available when `data()` is used.
        unreachable!("use PlaneMutView::data() for mutable plane slice access")
    }
}

/// Readable visible rows of a single frame plane, holding its Styx `CpuRead` bracket.
///
/// Open it once at an op's entry and hand kernels its [`RowSlice`] ([`VisibleRows::slice`]):
/// a `Copy` view of the same rows that carries no guard, so a kernel's loops hold only the
/// plane's pointer, length and stride.
#[derive(Debug)]
pub struct VisibleRows<'a> {
    _read: CpuRead<'a, ()>,
    rows: RowSlice<'a>,
}

impl<'a> VisibleRows<'a> {
    /// The rows as a `Copy` view, valid while this bracket is open.
    #[inline]
    pub fn slice(&self) -> RowSlice<'_> {
        self.rows
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    #[inline]
    pub fn row_bytes(&self) -> usize {
        self.rows.row_bytes()
    }

    #[inline]
    pub fn stride(&self) -> usize {
        self.rows.stride()
    }

    #[inline]
    pub fn visible_len(&self) -> usize {
        self.rows.visible_len()
    }

    #[inline]
    pub fn as_bytes(&self) -> &[u8] {
        self.rows.as_bytes()
    }

    #[inline]
    pub fn row(&self, y: usize) -> Option<VisibleRow<'_>> {
        self.rows.row(y)
    }

    #[inline]
    pub fn iter(&self) -> VisibleRowsIter<'_> {
        self.rows.iter()
    }
}

/// `Copy` view of one plane's visible rows: row `y` is `row_bytes` bytes at `y * stride` of
/// the plane. Borrowed from an open [`VisibleRows`], so the plane's CPU read bracket is open
/// for as long as the view lives; it holds no guard of its own and costs nothing to pass.
#[derive(Clone, Copy, Debug)]
pub struct RowSlice<'a> {
    data: &'a [u8],
    stride: usize,
    row_bytes: usize,
    rows: usize,
}

impl<'a> RowSlice<'a> {
    #[inline]
    pub fn len(&self) -> usize {
        self.rows
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.rows == 0
    }

    #[inline]
    pub fn row_bytes(&self) -> usize {
        self.row_bytes
    }

    #[inline]
    pub fn stride(&self) -> usize {
        self.stride
    }

    #[inline]
    pub fn visible_len(&self) -> usize {
        self.rows.saturating_mul(self.row_bytes)
    }

    /// The plane's bytes: row `i` at `i * stride`, the last row at least `row_bytes` long.
    #[inline]
    pub fn as_bytes(&self) -> &'a [u8] {
        self.data
    }

    #[inline]
    pub fn row(&self, y: usize) -> Option<VisibleRow<'a>> {
        if y >= self.rows {
            return None;
        }
        let start = y.checked_mul(self.stride)?;
        let end = start.checked_add(self.row_bytes)?;
        self.data.get(start..end).map(VisibleRow)
    }

    #[inline]
    pub fn iter(&self) -> VisibleRowsIter<'a> {
        VisibleRowsIter {
            bytes: self.data,
            row: 0,
            rows: self.rows,
            row_bytes: self.row_bytes,
            stride: self.stride,
        }
    }
}

/// Iterator over [`VisibleRows`].
pub struct VisibleRowsIter<'a> {
    bytes: &'a [u8],
    row: usize,
    rows: usize,
    row_bytes: usize,
    stride: usize,
}

impl<'a> Iterator for VisibleRowsIter<'a> {
    type Item = VisibleRow<'a>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.row >= self.rows {
            return None;
        }
        let start = self.row * self.stride;
        let slice = &self.bytes[start..start + self.row_bytes];
        self.row += 1;
        Some(VisibleRow(slice))
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let rem = self.rows.saturating_sub(self.row);
        (rem, Some(rem))
    }
}

impl ExactSizeIterator for VisibleRowsIter<'_> {}

/// Writable visible rows of a single frame plane, holding its Styx `PlanesMut` window.
#[derive(Debug)]
pub struct VisibleRowsMut<'a> {
    write: PlanesMut<'a>,
    offset: usize,
    plane_len: usize,
    rows: usize,
    row_bytes: usize,
    stride: usize,
}

impl<'a> VisibleRowsMut<'a> {
    #[inline]
    pub fn len(&self) -> usize {
        self.rows
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.rows == 0
    }

    #[inline]
    pub fn row_bytes(&self) -> usize {
        self.row_bytes
    }

    #[inline]
    pub fn stride(&self) -> usize {
        self.stride
    }

    #[inline]
    pub fn visible_len(&self) -> usize {
        self.rows.saturating_mul(self.row_bytes)
    }

    #[inline]
    pub fn for_each_row_mut<F>(&mut self, mut f: F)
    where
        F: FnMut(usize, VisibleRowMut<'_>),
    {
        let plane = &mut self.write.bytes()[self.offset..self.offset + self.plane_len];
        let stride = self.stride;
        let row_bytes = self.row_bytes;
        for y in 0..self.rows {
            let start = y * stride;
            f(y, VisibleRowMut(&mut plane[start..start + row_bytes]));
        }
    }

    #[inline]
    pub fn iter_mut(&mut self) -> VisibleRowsMutIter<'_> {
        let plane = &mut self.write.bytes()[self.offset..self.offset + self.plane_len];
        VisibleRowsMutIter {
            rest: plane,
            row: 0,
            rows: self.rows,
            row_bytes: self.row_bytes,
            stride: self.stride,
        }
    }
}

/// Mutable iterator over [`VisibleRowsMut`].
pub struct VisibleRowsMutIter<'a> {
    rest: &'a mut [u8],
    row: usize,
    rows: usize,
    row_bytes: usize,
    stride: usize,
}

impl<'a> Iterator for VisibleRowsMutIter<'a> {
    type Item = VisibleRowMut<'a>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.row >= self.rows {
            return None;
        }
        let rest = core::mem::take(&mut self.rest);
        let is_last = self.row + 1 == self.rows;
        self.row += 1;
        if is_last || rest.len() < self.stride {
            let (head, tail) = rest.split_at_mut(self.row_bytes);
            self.rest = tail;
            Some(VisibleRowMut(head))
        } else {
            let (row_buf, tail) = rest.split_at_mut(self.stride);
            self.rest = tail;
            Some(VisibleRowMut(&mut row_buf[..self.row_bytes]))
        }
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let rem = self.rows.saturating_sub(self.row);
        (rem, Some(rem))
    }
}

impl ExactSizeIterator for VisibleRowsMutIter<'_> {}

/// Extension trait giving Eidos ops ergonomic plane/row/descriptor access over Styx `next`
/// [`FrameLease`].
pub trait FrameLeaseCompat {
    fn descriptor(&self) -> FrameLeaseDescriptor;
    fn layout_slice(&self) -> &[PlaneLayout];
    fn residency(&self) -> FrameResidency;
    fn mutability(&self) -> FrameMutability;
    fn can_read_planes(&self) -> bool;
    fn can_write_planes(&self) -> bool;
    fn has_luma_plane(&self) -> bool;
    fn plane_shape(&self, plane_index: usize) -> Result<FramePlaneShape, EidosError>;
    fn validate_plane_layouts(&self) -> Result<(), EidosError>;
    fn planes(&self) -> SmallVec<[PlaneView<'_>; 3]>;
    fn visible_rows(&self, plane_index: usize) -> Result<VisibleRows<'_>, EidosError>;
    fn visible_rows_mut(&mut self, plane_index: usize) -> Result<VisibleRowsMut<'_>, EidosError>;
    fn luma_rows(&self) -> Result<VisibleRows<'_>, EidosError>;
    fn try_as_contiguous_visible_plane(
        &self,
        plane_index: usize,
    ) -> Result<Option<PlaneView<'_>>, EidosError>;
    fn try_as_contiguous_visible_plane_mut(
        &mut self,
        plane_index: usize,
    ) -> Result<Option<PlaneMutView<'_>>, EidosError>;
    fn to_visible_vec(&self) -> Result<Vec<u8>, EidosError>;
    fn visible_payload_bytes(&self) -> Result<usize, EidosError>;
    fn is_tightly_packed(&self) -> Result<bool, EidosError>;
    fn may_alias(&self, other: &FrameLease) -> Result<bool, EidosError>;
}

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
impl FrameLeaseCompat for FrameLease {
    fn descriptor(&self) -> FrameLeaseDescriptor {
        let entry = self.entry();
        let mut planes = SmallVec::new();
        for layout in &*entry.layouts {
            planes.push(*layout);
        }
        FrameLeaseDescriptor {
            fourcc: entry.format.code,
            width: entry.format.resolution.width.get(),
            height: entry.format.resolution.height.get(),
            color_space: entry.format.color,
            timestamp: entry.timestamp_ns,
            planes,
        }
    }

    #[inline]
    fn layout_slice(&self) -> &[PlaneLayout] {
        self.layouts()
    }

    #[inline]
    fn residency(&self) -> FrameResidency {
        self.memory_kind()
    }

    #[inline]
    fn mutability(&self) -> FrameMutability {
        if self.is_sole_owner() && self.memory().cpu_writable() {
            FrameMutability::Mutable
        } else {
            FrameMutability::ReadOnly
        }
    }

    #[inline]
    fn can_read_planes(&self) -> bool {
        !self.format().code.is_compressed() && self.memory().cpu_ptr().is_some()
    }

    #[inline]
    fn can_write_planes(&self) -> bool {
        !self.format().code.is_compressed()
            && self.is_sole_owner()
            && self.memory().cpu_writable()
            && self.memory().cpu_ptr().is_some()
    }

    #[inline]
    fn has_luma_plane(&self) -> bool {
        self.format().code.has_luma_plane()
    }

    fn plane_shape(&self, plane_index: usize) -> Result<FramePlaneShape, EidosError> {
        let fmt = self.format();
        let geom = compat_plane_geoms(
            fmt.code,
            fmt.resolution.width.get(),
            fmt.resolution.height.get(),
        )?;
        let &(row_bytes, rows) =
            geom.get(plane_index)
                .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                    reason: "plane index out of range",
                })?;
        let layout =
            self.layouts()
                .get(plane_index)
                .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                    reason: "plane layout missing",
                })?;
        let width = if plane_index == 0 {
            fmt.resolution.width.get() as usize
        } else {
            row_bytes
        };
        Ok(FramePlaneShape {
            width,
            height: rows,
            row_bytes,
            stride: layout.stride,
        })
    }

    fn validate_plane_layouts(&self) -> Result<(), EidosError> {
        let fmt = self.format();
        let geom = compat_plane_geoms(
            fmt.code,
            fmt.resolution.width.get(),
            fmt.resolution.height.get(),
        )?;
        let layouts: &[PlaneLayout] = self.layouts();
        if layouts.len() != geom.len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "plane count does not match format",
            });
        }
        let buf_len = self.memory().len();
        for (layout, &(row_bytes, rows)) in layouts.iter().zip(geom.iter()) {
            if layout.stride < row_bytes {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "plane stride smaller than visible row",
                });
            }
            let min_len = if rows == 0 {
                0
            } else {
                (rows - 1)
                    .checked_mul(layout.stride)
                    .and_then(|s| s.checked_add(row_bytes))
                    .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                        reason: "plane byte length overflowed",
                    })?
            };
            if layout.len < min_len {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "plane length smaller than visible rows",
                });
            }
            let end = layout
                .end()
                .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                    reason: "plane end overflowed",
                })?;
            if end > buf_len {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "plane exceeds buffer length",
                });
            }
        }
        Ok(())
    }

    fn planes(&self) -> SmallVec<[PlaneView<'_>; 3]> {
        let mut out = SmallVec::new();
        for layout in self.layouts().iter() {
            let Some(read) = self.read() else {
                break;
            };
            let Some(end) = layout.end() else {
                break;
            };
            if end > read.bytes().len() {
                break;
            }
            let data = &read.bytes()[layout.offset..end];
            out.push(PlaneView {
                _read: read,
                data,
                stride: layout.stride,
            });
        }
        out
    }

    fn visible_rows(&self, plane_index: usize) -> Result<VisibleRows<'_>, EidosError> {
        let shape = self.plane_shape(plane_index)?;
        let layout =
            self.layouts()
                .get(plane_index)
                .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                    reason: "plane layout missing",
                })?;
        let read = self.read().ok_or_else(|| EidosError::FrameNotReadable {
            residency: self.memory_kind(),
        })?;
        let end = layout
            .end()
            .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                reason: "plane end overflowed",
            })?;
        if end > read.bytes().len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "plane exceeds buffer length",
            });
        }
        let min_len = if shape.height == 0 {
            0
        } else {
            (shape.height - 1)
                .checked_mul(layout.stride)
                .and_then(|s| s.checked_add(shape.row_bytes))
                .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                    reason: "plane byte length overflowed",
                })?
        };
        if layout.stride < shape.row_bytes || layout.len < min_len {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "plane layout too small for visible rows",
            });
        }
        let data = &read.bytes()[layout.offset..end];
        Ok(VisibleRows {
            _read: read,
            rows: RowSlice {
                data,
                stride: layout.stride,
                row_bytes: shape.row_bytes,
                rows: shape.height,
            },
        })
    }

    fn visible_rows_mut(&mut self, plane_index: usize) -> Result<VisibleRowsMut<'_>, EidosError> {
        let shape = self.plane_shape(plane_index)?;
        let layout =
            *self
                .layouts()
                .get(plane_index)
                .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                    reason: "plane layout missing",
                })?;
        let min_len = if shape.height == 0 {
            0
        } else {
            (shape.height - 1)
                .checked_mul(layout.stride)
                .and_then(|s| s.checked_add(shape.row_bytes))
                .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                    reason: "plane byte length overflowed",
                })?
        };
        if layout.stride < shape.row_bytes || layout.len < min_len {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "plane layout too small for visible rows",
            });
        }
        let end = layout
            .end()
            .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                reason: "plane end overflowed",
            })?;
        if end > self.memory().len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "plane exceeds buffer length",
            });
        }
        let write = self.write().ok_or_else(|| EidosError::FrameNotWritable {
            mutability: FrameMutability::ReadOnly,
        })?;
        Ok(VisibleRowsMut {
            write,
            offset: layout.offset,
            plane_len: layout.len,
            rows: shape.height,
            row_bytes: shape.row_bytes,
            stride: layout.stride,
        })
    }

    fn luma_rows(&self) -> Result<VisibleRows<'_>, EidosError> {
        if !self.has_luma_plane() {
            return Err(EidosError::UnsupportedFormat {
                fourcc: self.format().code,
            });
        }
        self.visible_rows(0)
    }

    fn try_as_contiguous_visible_plane(
        &self,
        plane_index: usize,
    ) -> Result<Option<PlaneView<'_>>, EidosError> {
        let shape = self.plane_shape(plane_index)?;
        if shape.stride != shape.row_bytes {
            return Ok(None);
        }
        let layout =
            self.layouts()
                .get(plane_index)
                .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                    reason: "plane layout missing",
                })?;
        let visible_len = shape.height.checked_mul(shape.row_bytes).ok_or(
            EidosError::InvalidFrameDescriptor {
                reason: "visible plane length overflowed",
            },
        )?;
        let read = self.read().ok_or_else(|| EidosError::FrameNotReadable {
            residency: self.memory_kind(),
        })?;
        let end = layout.offset.checked_add(visible_len).ok_or_else(|| {
            EidosError::InvalidFrameDescriptor {
                reason: "plane end overflowed",
            }
        })?;
        if end > read.bytes().len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "plane exceeds buffer length",
            });
        }
        let data = &read.bytes()[layout.offset..end];
        Ok(Some(PlaneView {
            _read: read,
            data,
            stride: shape.stride,
        }))
    }

    fn try_as_contiguous_visible_plane_mut(
        &mut self,
        plane_index: usize,
    ) -> Result<Option<PlaneMutView<'_>>, EidosError> {
        let shape = self.plane_shape(plane_index)?;
        if shape.stride != shape.row_bytes {
            return Ok(None);
        }
        let layout =
            *self
                .layouts()
                .get(plane_index)
                .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                    reason: "plane layout missing",
                })?;
        let visible_len = shape.height.checked_mul(shape.row_bytes).ok_or(
            EidosError::InvalidFrameDescriptor {
                reason: "visible plane length overflowed",
            },
        )?;
        let end = layout.offset.checked_add(visible_len).ok_or_else(|| {
            EidosError::InvalidFrameDescriptor {
                reason: "plane end overflowed",
            }
        })?;
        if end > self.memory().len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "plane exceeds buffer length",
            });
        }
        let write = self.write().ok_or_else(|| EidosError::FrameNotWritable {
            mutability: FrameMutability::ReadOnly,
        })?;
        Ok(Some(PlaneMutView {
            write,
            offset: layout.offset,
            len: visible_len,
            stride: shape.stride,
        }))
    }

    fn to_visible_vec(&self) -> Result<Vec<u8>, EidosError> {
        let plane_count = self.layouts().len();
        let total = self.visible_payload_bytes()?;
        let mut out = Vec::with_capacity(total);
        for p in 0..plane_count {
            let rows = self.visible_rows(p)?;
            for row in rows.iter() {
                out.extend_from_slice(row.data());
            }
        }
        Ok(out)
    }

    fn visible_payload_bytes(&self) -> Result<usize, EidosError> {
        let fmt = self.format();
        let geom = compat_plane_geoms(
            fmt.code,
            fmt.resolution.width.get(),
            fmt.resolution.height.get(),
        )?;
        let mut total = 0usize;
        for &(row_bytes, rows) in &geom {
            let bytes =
                rows.checked_mul(row_bytes)
                    .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                        reason: "visible payload size overflowed",
                    })?;
            total = total
                .checked_add(bytes)
                .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                    reason: "visible payload size overflowed",
                })?;
        }
        Ok(total)
    }

    fn is_tightly_packed(&self) -> Result<bool, EidosError> {
        let fmt = self.format();
        let geom = compat_plane_geoms(
            fmt.code,
            fmt.resolution.width.get(),
            fmt.resolution.height.get(),
        )?;
        let layouts: &[PlaneLayout] = self.layouts();
        if layouts.len() != geom.len() {
            return Ok(false);
        }
        let mut expected_offset = 0usize;
        for (layout, &(row_bytes, rows)) in layouts.iter().zip(geom.iter()) {
            let tight_len = rows.saturating_mul(row_bytes);
            if layout.offset != expected_offset
                || layout.stride != row_bytes
                || layout.len != tight_len
            {
                return Ok(false);
            }
            expected_offset = expected_offset.saturating_add(tight_len);
        }
        Ok(true)
    }

    fn may_alias(&self, other: &FrameLease) -> Result<bool, EidosError> {
        match (self.memory().cpu_ptr(), other.memory().cpu_ptr()) {
            (Some(a), Some(b)) => {
                let a_start = a.as_ptr() as usize;
                let a_end = a_start.saturating_add(self.memory().len());
                let b_start = b.as_ptr() as usize;
                let b_end = b_start.saturating_add(other.memory().len());
                Ok(a_start < b_end && b_start < a_end)
            }
            (None, None) => Ok(false),
            (Some(_), None) | (None, Some(_)) => Err(EidosError::InvalidFrameLayout {
                reason: alloc::string::String::from(
                    "cannot prove aliasing relationship when only one frame has a CPU pointer",
                ),
            }),
        }
    }
}

/// Allocates a single host-backed frame from a dedicated 1-slot [`FramePool`].
///
/// Steady-state hot loops should reuse a [`FramePool`] directly (see A5.1/D1).
// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
pub fn allocate_host_frame(
    format: MediaFormat,
    timestamp_ns: u64,
    stride_align: Option<usize>,
    plane_align: Option<usize>,
) -> Result<FrameLease, EidosError> {
    let layouts = eidos_packed_layouts(
        format.code,
        format.resolution.width.get(),
        format.resolution.height.get(),
        stride_align,
        plane_align,
    )?;
    let span = layouts
        .span()
        .ok_or_else(|| EidosError::InvalidFrameDescriptor {
            reason: "frame layout span overflowed",
        })?;
    let pool: FramePool<()> = FramePool::host(1, BufferSize::new(span.max(1), 0))?;
    Ok(pool.acquire(FrameEntry::new(0, timestamp_ns, format, layouts))?)
}

/// Allocates a host-backed frame and copies tightly packed visible bytes into it.
// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
pub fn frame_from_visible_bytes(
    format: MediaFormat,
    timestamp_ns: u64,
    bytes: &[u8],
) -> Result<FrameLease, EidosError> {
    let mut frame = allocate_host_frame(format, timestamp_ns, None, None)?;
    let expected = frame.visible_payload_bytes()?;
    if bytes.len() != expected {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "visible byte slice length does not match format",
        });
    }
    let plane_count = frame.layouts().len();
    let mut cursor = 0usize;
    for p in 0..plane_count {
        let mut rows = frame.visible_rows_mut(p)?;
        let row_bytes = rows.row_bytes();
        rows.for_each_row_mut(|_, mut row| {
            row.data()
                .copy_from_slice(&bytes[cursor..cursor + row_bytes]);
            cursor += row_bytes;
        });
    }
    Ok(frame)
}

/// Builds a [`PlaneLayout`] with the given `stride` and `height` rows at offset 0.
pub fn plane_layout_with_stride(
    _width: core::num::NonZeroU32,
    height: core::num::NonZeroU32,
    stride: usize,
) -> PlaneLayout {
    PlaneLayout::new(0, stride, stride.saturating_mul(height.get() as usize))
}

/// Builds a [`Layouts`] from a slice of [`PlaneLayout`]s.
// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
pub fn layouts_from_slice(planes: &[PlaneLayout]) -> Result<Layouts, EidosError> {
    Layouts::new(planes).ok_or_else(|| EidosError::InvalidFrameDescriptor {
        reason: "too many planes for Layouts",
    })
}
