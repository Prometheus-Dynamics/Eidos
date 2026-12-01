//! [`FrameRef`]: a borrowed, read-only view of one frame, whatever metadata
//! type its pool carries.
//!
//! Styx's [`FrameLease<M>`](styx_frame::FrameLease) is generic over the
//! per-frame metadata `M` its pool keeps; Eidos reads only the entry (format,
//! layouts, id, timestamp), the memory kind and the plane bytes, never `M`.
//! A host whose pool carries its own `M` opens [`FrameLease::read`] once,
//! builds a [`FrameRef`] over the open window with [`FrameRef::new`], and
//! hands it to an Eidos detector without copying the frame. The CPU read
//! window (a dma-buf's sync bracket) stays open as long as the host keeps the
//! [`CpuRead`] guard, which outlives every view this module hands out because
//! they borrow its bytes.
//!
//! An Eidos `FrameLease<()>` converts for free ([`FrameRef::from`] or
//! [`FrameLeaseCompat::frame_ref`](crate::FrameLeaseCompat::frame_ref)): such
//! a view opens the lease's own read window lazily, per call, exactly as the
//! [`FrameLeaseCompat`](crate::FrameLeaseCompat) methods on the lease do, so
//! a `FrameLease<()>` read through a [`FrameRef`] behaves as before.

use crate::frame_compat::{
    FrameLeaseDescriptor, FramePlaneShape, PlaneView, RowSlice, VisibleRows,
};
#[allow(unused_imports)]
use crate::prelude::*;
use crate::{
    CpuRead, EidosError, FrameEntry, FrameLease, FrameMutability, FrameResidency, Layouts,
    MediaFormat, MemoryKind, PlaneLayout,
};
use smallvec::SmallVec;

/// Where a [`FrameRef`]'s bytes come from.
#[derive(Clone, Copy, Debug)]
enum Source<'a> {
    /// An Eidos lease: each read opens (and closes) the lease's own window.
    Lease(&'a FrameLease),
    /// The whole buffer, read through a window the caller holds open.
    Bytes(&'a [u8]),
}

/// A borrowed, read-only view of one frame: its entry, memory kind and plane
/// bytes. Not generic over the pool's metadata type; see the module docs.
///
/// `Copy`: hand it on by value or by reference, it costs a few words.
#[derive(Clone, Copy, Debug)]
pub struct FrameRef<'a> {
    entry: &'a FrameEntry,
    kind: MemoryKind,
    source: Source<'a>,
}

impl<'a> From<&'a FrameLease> for FrameRef<'a> {
    #[inline]
    fn from(lease: &'a FrameLease) -> Self {
        Self {
            entry: lease.entry(),
            kind: lease.memory_kind(),
            source: Source::Lease(lease),
        }
    }
}

impl<'a> From<&'a mut FrameLease> for FrameRef<'a> {
    /// A lease held for writing, viewed for reading (the borrow is shared
    /// for `'a`).
    #[inline]
    fn from(lease: &'a mut FrameLease) -> Self {
        Self::from(&*lease)
    }
}

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
impl<'a> FrameRef<'a> {
    /// A view over `bytes`, the whole buffer of the frame `entry` describes,
    /// as an open CPU read gives it ([`CpuRead::bytes`]), in memory of kind
    /// `kind`. Keep the read guard alive while the view, or anything read
    /// through it, is in use: a dma-buf's CPU window closes when it drops.
    ///
    /// ```ignore
    /// let read = lease.read().ok_or(EidosError::FrameNotReadable {
    ///     residency: lease.memory_kind(),
    /// })?;
    /// let frame = FrameRef::new(lease.entry(), read.bytes(), lease.memory_kind());
    /// ```
    #[inline]
    pub fn new(entry: &'a FrameEntry, bytes: &'a [u8], kind: MemoryKind) -> Self {
        Self {
            entry,
            kind,
            source: Source::Bytes(bytes),
        }
    }

    /// The frame's entry: identity, timestamp, format and plane layout.
    #[inline]
    pub fn entry(&self) -> &'a FrameEntry {
        self.entry
    }

    /// The frame's identity ([`FrameEntry::id`]).
    #[inline]
    pub fn id(&self) -> u64 {
        self.entry.id
    }

    /// `CLOCK_MONOTONIC` nanoseconds ([`FrameEntry::timestamp_ns`]).
    #[inline]
    pub fn timestamp_ns(&self) -> u64 {
        self.entry.timestamp_ns
    }

    #[inline]
    pub fn format(&self) -> &'a MediaFormat {
        &self.entry.format
    }

    #[inline]
    pub fn layouts(&self) -> &'a Layouts {
        &self.entry.layouts
    }

    #[inline]
    pub fn memory_kind(&self) -> MemoryKind {
        self.kind
    }

    /// The Eidos lease this view reads, when it was made from one
    /// ([`FrameRef::from`]); `None` for a view over a caller's open read.
    #[inline]
    pub fn as_lease(&self) -> Option<&'a FrameLease> {
        match self.source {
            Source::Lease(lease) => Some(lease),
            Source::Bytes(_) => None,
        }
    }

    /// Whether the frame can be written through its lease
    /// ([`FrameLeaseCompat::mutability`](crate::FrameLeaseCompat::mutability));
    /// a view over a caller's open read is read-only.
    #[inline]
    pub fn mutability(&self) -> FrameMutability {
        match self.source {
            Source::Lease(lease) => crate::FrameLeaseCompat::mutability(lease),
            Source::Bytes(_) => FrameMutability::ReadOnly,
        }
    }

    /// Bytes in the frame's buffer.
    #[inline]
    pub fn buffer_len(&self) -> usize {
        match self.source {
            Source::Lease(lease) => lease.memory().len(),
            Source::Bytes(bytes) => bytes.len(),
        }
    }

    /// Whether the buffer is mapped for the CPU here.
    #[inline]
    fn mapped(&self) -> bool {
        match self.source {
            Source::Lease(lease) => lease.memory().cpu_ptr().is_some(),
            Source::Bytes(_) => true,
        }
    }

    /// The whole buffer, with the read guard that keeps it open when this
    /// view opened one (a lease's view); `None` when the memory is not mapped.
    #[inline]
    fn open(&self) -> Option<(Option<CpuRead<'a, ()>>, &'a [u8])> {
        match self.source {
            Source::Lease(lease) => {
                let read = lease.read()?;
                let bytes = read.bytes();
                Some((Some(read), bytes))
            }
            Source::Bytes(bytes) => Some((None, bytes)),
        }
    }

    /// Start and end addresses of the CPU mapping, `None` when unmapped.
    fn cpu_span(&self) -> Option<(usize, usize)> {
        match self.source {
            Source::Lease(lease) => lease.memory().cpu_ptr().map(|ptr| {
                let start = ptr.as_ptr() as usize;
                (start, start.saturating_add(lease.memory().len()))
            }),
            Source::Bytes(bytes) => {
                let start = bytes.as_ptr() as usize;
                Some((start, start.saturating_add(bytes.len())))
            }
        }
    }

    pub fn descriptor(&self) -> FrameLeaseDescriptor {
        let entry = self.entry;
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
    pub fn layout_slice(&self) -> &'a [PlaneLayout] {
        self.layouts()
    }

    #[inline]
    pub fn residency(&self) -> FrameResidency {
        self.kind
    }

    #[inline]
    pub fn can_read_planes(&self) -> bool {
        !self.format().code.is_compressed() && self.mapped()
    }

    #[inline]
    pub fn has_luma_plane(&self) -> bool {
        self.format().code.has_luma_plane()
    }

    pub fn plane_shape(&self, plane_index: usize) -> Result<FramePlaneShape, EidosError> {
        let fmt = self.format();
        let geom = crate::frame_compat::compat_plane_geoms(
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

    pub fn validate_plane_layouts(&self) -> Result<(), EidosError> {
        let fmt = self.format();
        let geom = crate::frame_compat::compat_plane_geoms(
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
        let buf_len = self.buffer_len();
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

    pub fn planes(&self) -> SmallVec<[PlaneView<'a>; 3]> {
        let mut out = SmallVec::new();
        for layout in self.layouts().iter() {
            let Some((read, bytes)) = self.open() else {
                break;
            };
            let Some(end) = layout.end() else {
                break;
            };
            if end > bytes.len() {
                break;
            }
            out.push(PlaneView {
                _read: read,
                data: &bytes[layout.offset..end],
                stride: layout.stride,
            });
        }
        out
    }

    pub fn visible_rows(&self, plane_index: usize) -> Result<VisibleRows<'a>, EidosError> {
        let shape = self.plane_shape(plane_index)?;
        let layout =
            self.layouts()
                .get(plane_index)
                .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                    reason: "plane layout missing",
                })?;
        let (read, bytes) = self.open().ok_or_else(|| EidosError::FrameNotReadable {
            residency: self.kind,
        })?;
        let end = layout
            .end()
            .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                reason: "plane end overflowed",
            })?;
        if end > bytes.len() {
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
        Ok(VisibleRows {
            _read: read,
            rows: RowSlice {
                data: &bytes[layout.offset..end],
                stride: layout.stride,
                row_bytes: shape.row_bytes,
                rows: shape.height,
            },
        })
    }

    pub fn luma_rows(&self) -> Result<VisibleRows<'a>, EidosError> {
        if !self.has_luma_plane() {
            return Err(EidosError::UnsupportedFormat {
                fourcc: self.format().code,
            });
        }
        self.visible_rows(0)
    }

    pub fn try_as_contiguous_visible_plane(
        &self,
        plane_index: usize,
    ) -> Result<Option<PlaneView<'a>>, EidosError> {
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
        let (read, bytes) = self.open().ok_or_else(|| EidosError::FrameNotReadable {
            residency: self.kind,
        })?;
        let end = layout.offset.checked_add(visible_len).ok_or_else(|| {
            EidosError::InvalidFrameDescriptor {
                reason: "plane end overflowed",
            }
        })?;
        if end > bytes.len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "plane exceeds buffer length",
            });
        }
        Ok(Some(PlaneView {
            _read: read,
            data: &bytes[layout.offset..end],
            stride: shape.stride,
        }))
    }

    pub fn to_visible_vec(&self) -> Result<Vec<u8>, EidosError> {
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

    pub fn visible_payload_bytes(&self) -> Result<usize, EidosError> {
        let fmt = self.format();
        let geom = crate::frame_compat::compat_plane_geoms(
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

    pub fn is_tightly_packed(&self) -> Result<bool, EidosError> {
        let fmt = self.format();
        let geom = crate::frame_compat::compat_plane_geoms(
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

    /// Whether this frame's CPU mapping overlaps `other`'s, as
    /// [`FrameLeaseCompat::may_alias`](crate::FrameLeaseCompat::may_alias).
    pub fn may_alias(&self, other: &FrameLease) -> Result<bool, EidosError> {
        let other_span = other.memory().cpu_ptr().map(|ptr| {
            let start = ptr.as_ptr() as usize;
            (start, start.saturating_add(other.memory().len()))
        });
        match (self.cpu_span(), other_span) {
            (Some((a_start, a_end)), Some((b_start, b_end))) => {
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
