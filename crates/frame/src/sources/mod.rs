use crate::{
    BayerInfo, BayerRow, BayerRows, BayerSource, EidosError, EidosResult, FrameFormatClass,
    FrameLease, FrameRef, FrameRoi, FrameRoiView, LumaPlaneRows, LumaPolicy, LumaRow, LumaRows,
    LumaSource, LumaSourceKind, PackedChannels, PackedColorRow, PackedColorRowMut, PackedColorRows,
    PackedColorRowsMut, PackedColorSink, PackedColorSource, PlaneRow, PlaneRowMut, PlaneRows,
    PlaneRowsMut, PlaneView, RoiLumaRow, RoiLumaRows, RoiPackedColorRow, RoiPackedColorRows,
    luma_strided_row, packed_luma, packed_luma_row,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

mod access;
mod stats;

pub use access::{
    aligned_roi_view, bayer_source, luma_source, luma_source_ref, multi_plane_roi,
    packed_color_sink, packed_color_source, packed_color_source_ref, plane_rows, plane_rows_mut,
    roi_view, roi_view_ref, sample_nv12_chroma, sample_yuv_chroma, sample_yuyv_chroma,
};

pub use stats::{
    LumaRowPairDeltaHistogramStats, LumaRowPairDeltaStats, build_luma_histogram_rows,
    ensure_luma_row_ring_row, luma_row_pair_delta_histogram_stats, luma_row_pair_delta_stats,
    luma_row_pair_delta_stats_backend, min_max_luma_rows, sum_abs_diff_luma_rows,
    sum_abs_diff_luma_rows_backend,
};

impl<'a> LumaSource<'a> {
    pub fn frame(self) -> FrameRef<'a> {
        self.frame
    }

    pub fn kind(self) -> LumaSourceKind {
        self.kind
    }

    pub fn first_plane(self) -> EidosResult<PlaneView<'a>> {
        self.frame
            .planes()
            .into_iter()
            .next()
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "frame has no planes",
            })
    }

    pub fn rows(self) -> EidosResult<LumaRows<'a>> {
        let visible = self.frame.visible_rows(0)?;
        let shape = self.frame.plane_shape(0)?;
        Ok(LumaRows {
            frame: self.frame,
            rows: visible.len(),
            visible,
            width: shape.width,
            kind: self.kind,
            row_start: 0,
            col_start: 0,
        })
    }
}

impl<'a> PackedColorSource<'a> {
    pub fn frame(self) -> FrameRef<'a> {
        self.frame
    }

    pub fn channels(self) -> PackedChannels {
        self.channels
    }

    pub fn rows(self) -> EidosResult<PackedColorRows<'a>> {
        let visible = self.frame.visible_rows(0)?;
        let shape = self.frame.plane_shape(0)?;
        Ok(PackedColorRows {
            visible,
            width: shape.width,
            channels: self.channels,
        })
    }
}

impl<'a> BayerSource<'a> {
    pub fn frame(self) -> &'a FrameLease {
        self.frame
    }

    pub fn info(self) -> BayerInfo {
        self.info
    }

    pub fn rows(self) -> EidosResult<BayerRows<'a>> {
        let visible = self.frame.visible_rows(0)?;
        let shape = self.frame.plane_shape(0)?;
        Ok(BayerRows {
            visible,
            width: shape.width,
            info: self.info,
        })
    }
}

impl<'a> PackedColorSink<'a> {
    pub fn frame(&self) -> &FrameLease {
        self.frame
    }

    pub fn frame_mut(&mut self) -> &mut FrameLease {
        self.frame
    }

    pub fn channels(&self) -> PackedChannels {
        self.channels
    }

    pub fn rows_mut(self) -> EidosResult<PackedColorRowsMut<'a>> {
        let shape = self.frame.plane_shape(0)?;
        let visible = self.frame.visible_rows_mut(0)?;
        Ok(PackedColorRowsMut {
            visible,
            width: shape.width,
            channels: self.channels,
        })
    }
}

impl PackedColorRows<'_> {
    pub fn len(&self) -> usize {
        self.visible.len()
    }

    pub fn is_empty(&self) -> bool {
        self.visible.is_empty()
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn channels(&self) -> PackedChannels {
        self.channels
    }

    pub fn row(&self, index: usize) -> EidosResult<PackedColorRow<'_>> {
        let row = self
            .visible
            .row(index)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "packed color row is outside plane data",
            })?;
        Ok(PackedColorRow {
            data: row.data(),
            width: self.width,
            channels: self.channels,
        })
    }
}

impl<'a> PackedColorRow<'a> {
    pub fn width(&self) -> usize {
        self.width
    }

    pub fn channels(&self) -> PackedChannels {
        self.channels
    }

    pub fn data(&self) -> &'a [u8] {
        self.data
    }

    pub fn pixel(&self, x: usize) -> EidosResult<&'a [u8]> {
        if x >= self.width {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "packed color column is outside row bounds",
            });
        }
        let bpp = self.channels.bytes_per_pixel();
        let start = x
            .checked_mul(bpp)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "packed color byte offset overflowed",
            })?;
        self.data
            .get(start..start + bpp)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "packed color pixel is outside row data",
            })
    }
}

impl BayerRows<'_> {
    pub fn len(&self) -> usize {
        self.visible.len()
    }

    pub fn is_empty(&self) -> bool {
        self.visible.is_empty()
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn info(&self) -> BayerInfo {
        self.info
    }

    pub fn row(&self, index: usize) -> EidosResult<BayerRow<'_>> {
        let row = self
            .visible
            .row(index)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "Bayer row is outside plane data",
            })?;
        Ok(BayerRow {
            data: row.data(),
            y: index,
            width: self.width,
            info: self.info,
        })
    }
}

impl<'a> BayerRow<'a> {
    pub fn width(&self) -> usize {
        self.width
    }

    pub fn data(&self) -> &'a [u8] {
        self.data
    }

    pub fn value(&self, x: usize) -> EidosResult<u8> {
        if x >= self.width {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "Bayer column is outside row bounds",
            });
        }
        self.data
            .get(x)
            .copied()
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "Bayer sample is outside row data",
            })
    }

    pub fn sample_color(&self, x: usize) -> EidosResult<crate::BayerSampleColor> {
        if x >= self.width {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "Bayer column is outside row bounds",
            });
        }
        Ok(self.info.pattern.sample_color(x, self.y))
    }
}

impl<'a> PackedColorRowsMut<'a> {
    pub fn len(&self) -> usize {
        self.visible.len()
    }

    pub fn is_empty(&self) -> bool {
        self.visible.is_empty()
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn channels(&self) -> PackedChannels {
        self.channels
    }

    pub fn for_each_row_mut<F>(&mut self, mut f: F)
    where
        F: FnMut(usize, PackedColorRowMut<'_>),
    {
        let width = self.width;
        let channels = self.channels;
        self.visible.for_each_row_mut(|y, mut row| {
            f(
                y,
                PackedColorRowMut {
                    data: row.data(),
                    width,
                    channels,
                },
            );
        });
    }
}

impl<'a> PackedColorRowMut<'a> {
    pub fn width(&self) -> usize {
        self.width
    }

    pub fn channels(&self) -> PackedChannels {
        self.channels
    }

    pub fn data_mut(&mut self) -> &mut [u8] {
        self.data
    }

    pub fn pixel_mut(&mut self, x: usize) -> EidosResult<&mut [u8]> {
        if x >= self.width {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "packed color column is outside row bounds",
            });
        }
        let bpp = self.channels.bytes_per_pixel();
        let start = x
            .checked_mul(bpp)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "packed color byte offset overflowed",
            })?;
        self.data
            .get_mut(start..start + bpp)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "packed color pixel is outside row data",
            })
    }
}

impl PlaneRows<'_> {
    pub fn len(&self) -> usize {
        self.visible.len()
    }

    pub fn is_empty(&self) -> bool {
        self.visible.is_empty()
    }

    pub fn plane_index(&self) -> usize {
        self.plane_index
    }

    pub fn width_bytes(&self) -> usize {
        self.width_bytes
    }

    pub fn row(&self, index: usize) -> EidosResult<PlaneRow<'_>> {
        let row = self
            .visible
            .row(index)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "plane row is outside plane data",
            })?;
        Ok(PlaneRow {
            data: row.data(),
            plane_index: self.plane_index,
            width_bytes: self.width_bytes,
        })
    }
}

impl<'a> PlaneRow<'a> {
    pub fn plane_index(&self) -> usize {
        self.plane_index
    }

    pub fn width_bytes(&self) -> usize {
        self.width_bytes
    }

    pub fn data(&self) -> &'a [u8] {
        self.data
    }
}

impl<'a> PlaneRowsMut<'a> {
    pub fn len(&self) -> usize {
        self.visible.len()
    }

    pub fn is_empty(&self) -> bool {
        self.visible.is_empty()
    }

    pub fn plane_index(&self) -> usize {
        self.plane_index
    }

    pub fn width_bytes(&self) -> usize {
        self.width_bytes
    }

    pub fn for_each_row_mut<F>(&mut self, mut f: F)
    where
        F: FnMut(usize, PlaneRowMut<'_>),
    {
        let plane_index = self.plane_index;
        let width_bytes = self.width_bytes;
        self.visible.for_each_row_mut(|y, mut row| {
            f(
                y,
                PlaneRowMut {
                    data: row.data(),
                    plane_index,
                    width_bytes,
                },
            );
        });
    }
}

impl<'a> PlaneRowMut<'a> {
    pub fn plane_index(&self) -> usize {
        self.plane_index
    }

    pub fn width_bytes(&self) -> usize {
        self.width_bytes
    }

    pub fn data_mut(&mut self) -> &mut [u8] {
        self.data
    }
}

impl<'a> FrameRoiView<'a> {
    pub fn frame(self) -> FrameRef<'a> {
        self.frame
    }

    pub fn roi(self) -> FrameRoi {
        self.roi
    }

    pub fn format_class(self) -> FrameFormatClass {
        self.format_class
    }

    pub fn luma_rows(self, policy: LumaPolicy) -> EidosResult<RoiLumaRows<'a>> {
        let rows = luma_source_ref(self.frame, policy)?.rows()?;
        Ok(RoiLumaRows {
            rows,
            roi: self.roi,
        })
    }

    pub fn packed_color_rows(self) -> EidosResult<RoiPackedColorRows<'a>> {
        let rows = packed_color_source_ref(self.frame)?.rows()?;
        Ok(RoiPackedColorRows {
            rows,
            roi: self.roi,
        })
    }
}

impl RoiLumaRows<'_> {
    pub fn len(&self) -> usize {
        self.roi.height as usize
    }

    pub fn is_empty(&self) -> bool {
        self.roi.width == 0 || self.roi.height == 0
    }

    pub fn width(&self) -> usize {
        self.roi.width as usize
    }

    pub fn kind(&self) -> LumaSourceKind {
        self.rows.kind()
    }

    pub fn row(&self, index: usize) -> EidosResult<RoiLumaRow<'_>> {
        if index >= self.len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "ROI row is outside ROI bounds",
            });
        }
        Ok(RoiLumaRow {
            row: self.rows.row(index + self.roi.y as usize)?,
            x: self.roi.x as usize,
            width: self.roi.width as usize,
        })
    }
}

impl<'a> RoiLumaRow<'a> {
    pub fn width(&self) -> usize {
        self.width
    }

    pub fn as_luma_row(&self) -> EidosResult<LumaRow<'a>> {
        let bytes_per_pixel = match self.row.kind {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => 1usize,
            LumaSourceKind::Yuyv | LumaSourceKind::Uyvy => 2usize,
            LumaSourceKind::PackedColor(channels) => channels.bytes_per_pixel(),
        };
        let start =
            self.x
                .checked_mul(bytes_per_pixel)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "ROI luma row byte offset overflowed",
                })?;
        let byte_width =
            self.width
                .checked_mul(bytes_per_pixel)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "ROI luma row byte width overflowed",
                })?;
        let end = start
            .checked_add(byte_width)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "ROI luma row byte range overflowed",
            })?;
        let data = self
            .row
            .data
            .get(start..end)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "ROI luma row is outside source row data",
            })?;
        Ok(LumaRow {
            data,
            width: self.width,
            kind: self.row.kind,
        })
    }

    pub fn value(&self, x: usize) -> EidosResult<u8> {
        if x >= self.width {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "ROI column is outside ROI bounds",
            });
        }
        self.row.value(self.x + x)
    }
}

impl RoiPackedColorRows<'_> {
    pub fn len(&self) -> usize {
        self.roi.height as usize
    }

    pub fn is_empty(&self) -> bool {
        self.roi.width == 0 || self.roi.height == 0
    }

    pub fn width(&self) -> usize {
        self.roi.width as usize
    }

    pub fn channels(&self) -> PackedChannels {
        self.rows.channels()
    }

    pub fn row(&self, index: usize) -> EidosResult<RoiPackedColorRow<'_>> {
        if index >= self.len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "ROI row is outside ROI bounds",
            });
        }
        Ok(RoiPackedColorRow {
            row: self.rows.row(index + self.roi.y as usize)?,
            x: self.roi.x as usize,
            width: self.roi.width as usize,
        })
    }
}

impl<'a> RoiPackedColorRow<'a> {
    pub fn width(&self) -> usize {
        self.width
    }

    pub fn channels(&self) -> PackedChannels {
        self.row.channels()
    }

    pub fn pixel(&self, x: usize) -> EidosResult<&'a [u8]> {
        if x >= self.width {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "ROI column is outside ROI bounds",
            });
        }
        self.row.pixel(self.x + x)
    }
}

impl<'a> LumaRows<'a> {
    pub fn len(&self) -> usize {
        self.rows
    }

    pub fn is_empty(&self) -> bool {
        self.rows == 0
    }

    /// The `width` x `height` window of these rows whose top-left pixel is
    /// `(x, y)`, sharing their memory: row `i` of the window is columns
    /// `x..x + width` of row `y + i`, and every row reads exactly as the
    /// same pixels of a tight frame of the window's size would. A window
    /// is never contiguous ([`Self::contiguous_data`] is `None`), so
    /// kernels take their strided paths on it. Windows compose.
    ///
    /// Errors when the window is empty or reaches outside these rows.
    pub fn window(&self, x: usize, y: usize, width: usize, height: usize) -> EidosResult<Self> {
        if width == 0 || height == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "luma window width and height must be non-zero",
            });
        }
        let inside = x.checked_add(width).is_some_and(|x1| x1 <= self.width)
            && y.checked_add(height).is_some_and(|y1| y1 <= self.rows);
        if !inside {
            return Err(EidosError::IncompatibleFrames {
                reason: "luma window is outside the rows",
            });
        }
        let visible = self.frame.visible_rows(0)?;
        Ok(Self {
            frame: self.frame,
            visible,
            width,
            kind: self.kind,
            row_start: self.row_start + y,
            rows: height,
            col_start: self.col_start + x,
        })
    }

    /// Whether these rows are a window rather than the whole plane.
    fn windowed(&self) -> bool {
        self.row_start != 0 || self.col_start != 0 || self.rows != self.visible.len()
    }

    /// Bytes per pixel of the source storage.
    fn source_bytes_per_pixel(&self) -> usize {
        match self.kind {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => 1,
            LumaSourceKind::Yuyv | LumaSourceKind::Uyvy => 2,
            LumaSourceKind::PackedColor(channels) => channels.bytes_per_pixel(),
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn kind(&self) -> LumaSourceKind {
        self.kind
    }

    // Clippy's lazy-evaluation lint assumes building the error is free, but
    // EidosError has drop glue: built eagerly, every call drops it again.
    // Out of line as before the lazy error: inlined into the decode grid
    // loops it costs more instructions than the call (op-metrics
    // head-to-head: aruco_decode -21% out of line, -17% inlined).
    #[inline(never)]
    #[allow(clippy::unnecessary_lazy_evaluations)]
    pub fn row(&self, index: usize) -> EidosResult<LumaRow<'_>> {
        let outside = || EidosError::InvalidFrameDescriptor {
            reason: "luma row is outside plane data",
        };
        if index >= self.rows {
            return Err(outside());
        }
        let row = self
            .visible
            .row(self.row_start + index)
            .ok_or_else(outside)?;
        let data = if self.windowed() {
            let bpp = self.source_bytes_per_pixel();
            let start = self.col_start * bpp;
            row.data()
                .get(start..start + self.width * bpp)
                .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                    reason: "luma window is outside the row",
                })?
        } else {
            row.data()
        };
        Ok(LumaRow {
            data,
            width: self.width,
            kind: self.kind,
        })
    }

    pub fn contiguous_data(&self) -> Option<&[u8]> {
        if self.windowed() {
            return None;
        }
        if self.visible.stride() != self.width || self.visible.row_bytes() != self.width {
            return None;
        }
        if self.visible.is_empty() {
            return Some(&[]);
        }
        let len = self.visible.visible_len();
        self.visible.as_bytes().get(..len)
    }

    /// Returns the complete tight first-plane source bytes in their native
    /// storage layout.
    ///
    /// Unlike [`Self::contiguous_data`], this includes packed-color or YUYV
    /// bytes rather than promising one byte per luma sample. Callers retain
    /// [`Self::kind`] to interpret the returned storage.
    pub fn contiguous_source_data(&self) -> Option<&[u8]> {
        let bytes_per_pixel = match self.kind {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => 1usize,
            LumaSourceKind::Yuyv | LumaSourceKind::Uyvy => 2usize,
            LumaSourceKind::PackedColor(channels) => channels.bytes_per_pixel(),
        };
        let row_bytes = self.width.checked_mul(bytes_per_pixel)?;
        if self.windowed() {
            return None;
        }
        if self.visible.stride() != row_bytes || self.visible.row_bytes() != row_bytes {
            return None;
        }
        if self.visible.is_empty() {
            return Some(&[]);
        }
        let len = row_bytes.checked_mul(self.visible.len())?;
        self.visible.as_bytes().get(..len)
    }

    /// These rows over one strided plane, checked here once, so that
    /// reading a row is one slice; `None` when the plane is too small for
    /// them.
    pub fn plane_rows(&self) -> Option<LumaPlaneRows<'_>> {
        let (data, stride, row_bytes) = self.strided_source_plane()?;
        Some(LumaPlaneRows {
            data,
            stride,
            row_bytes,
            rows: self.rows,
            width: self.width,
            kind: self.kind,
        })
    }

    /// Returns `(data, stride, row_bytes)` starting at row `0`, column `0` of
    /// this (possibly windowed) luma view when backed by a single strided plane.
    ///
    /// Row `y` (`0 <= y < self.len()`) resides at
    /// `&data[y * stride..y * stride + row_bytes]`, allowing tight row-scanning
    /// kernels to avoid per-row [`Self::row`] calls and `Result` checks.
    #[inline]
    pub fn strided_source_plane(&self) -> Option<(&[u8], usize, usize)> {
        let bpp = self.source_bytes_per_pixel();
        let row_bytes = self.width.checked_mul(bpp)?;
        let stride = self.visible.stride();
        if self.rows == 0 {
            return Some((&[], stride, row_bytes));
        }
        if stride < row_bytes {
            return None;
        }
        let col_off = self.col_start.checked_mul(bpp)?;
        if col_off.checked_add(row_bytes)? > self.visible.row_bytes() {
            return None;
        }
        let start = self.row_start.checked_mul(stride)?.checked_add(col_off)?;
        let needed = (self.rows - 1)
            .checked_mul(stride)?
            .checked_add(row_bytes)?;
        let end = start.checked_add(needed)?;
        let data = self.visible.as_bytes().get(start..end)?;
        Some((data, stride, row_bytes))
    }
}

impl<'a> LumaPlaneRows<'a> {
    /// Row `y`, as [`LumaRows::row`] gives it; `None` past the last row.
    #[inline]
    pub fn row(&self, y: usize) -> Option<LumaRow<'a>> {
        if y >= self.rows {
            return None;
        }
        let start = y * self.stride;
        Some(LumaRow {
            data: self.data.get(start..start + self.row_bytes)?,
            width: self.width,
            kind: self.kind,
        })
    }
}

impl<'a> LumaRow<'a> {
    pub fn width(&self) -> usize {
        self.width
    }

    pub fn data(&self) -> &'a [u8] {
        self.data
    }

    pub fn kind(&self) -> LumaSourceKind {
        self.kind
    }

    // Clippy's lazy-evaluation lint assumes building the error is free, but
    // EidosError has drop glue: built eagerly, every call drops it again.
    #[allow(clippy::unnecessary_lazy_evaluations)]
    pub fn copy_luma_to(&self, dst: &mut [u8]) -> EidosResult<usize> {
        let len = self.width.min(dst.len());
        match self.kind {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => {
                let src =
                    self.data
                        .get(..len)
                        .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                            reason: "native luma row is shorter than visible width",
                        })?;
                dst[..len].copy_from_slice(src);
            }
            LumaSourceKind::Yuyv => {
                let required = len
                    .checked_mul(2)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "YUYV luma row byte count overflowed",
                    })?;
                let src = self
                    .data
                    .get(..required)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "YUYV row is shorter than visible width",
                    })?;
                luma_strided_row(2, len, src, &mut dst[..len]);
            }
            LumaSourceKind::Uyvy => {
                let required = len
                    .checked_mul(2)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "UYVY luma row byte count overflowed",
                    })?;
                let src = self
                    .data
                    .get(..required)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "UYVY row is shorter than visible width",
                    })?;
                if len > 0 {
                    // Luma is the odd bytes: the even bytes of `src[1..]`,
                    // which is one byte short of a whole last pixel.
                    luma_strided_row(2, len - 1, &src[1..], &mut dst[..len - 1]);
                    dst[len - 1] = src[required - 1];
                }
            }
            LumaSourceKind::PackedColor(channels) => {
                let bpp = channels.bytes_per_pixel();
                let required =
                    len.checked_mul(bpp)
                        .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                            reason: "packed luma row byte count overflowed",
                        })?;
                let src = self.data.get(..required).ok_or_else(|| {
                    EidosError::InvalidFrameDescriptor {
                        reason: "packed color row is shorter than visible width",
                    }
                })?;
                packed_luma_row(channels, len, src, &mut dst[..len]);
            }
        }
        Ok(len)
    }

    // Clippy's lazy-evaluation lint assumes building the error is free, but
    // EidosError has drop glue: built eagerly, every call drops it again.
    #[allow(clippy::unnecessary_lazy_evaluations)]
    pub fn value(&self, x: usize) -> EidosResult<u8> {
        if x >= self.width {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "luma column is outside row bounds",
            });
        }
        match self.kind {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => {
                self.data
                    .get(x)
                    .copied()
                    .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                        reason: "native luma byte is outside row data",
                    })
            }
            LumaSourceKind::Yuyv => {
                self.data
                    .get(x * 2)
                    .copied()
                    .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                        reason: "YUYV luma byte is outside row data",
                    })
            }
            LumaSourceKind::Uyvy => self.data.get(x * 2 + 1).copied().ok_or_else(|| {
                EidosError::InvalidFrameDescriptor {
                    reason: "UYVY luma byte is outside row data",
                }
            }),
            LumaSourceKind::PackedColor(channels) => {
                let bpp = channels.bytes_per_pixel();
                let start =
                    x.checked_mul(bpp)
                        .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                            reason: "packed color byte offset overflowed",
                        })?;
                let pixel = self.data.get(start..start + bpp).ok_or_else(|| {
                    EidosError::InvalidFrameDescriptor {
                        reason: "packed color pixel is outside row data",
                    }
                })?;
                Ok(packed_luma(pixel, channels))
            }
        }
    }
}
