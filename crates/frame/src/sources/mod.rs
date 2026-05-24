use crate::{
    BayerInfo, BayerRow, BayerRows, BayerSource, EidosError, EidosResult, FrameFormatClass,
    FrameLease, FrameRoi, FrameRoiView, LumaPolicy, LumaRow, LumaRows, LumaSource, LumaSourceKind,
    MultiPlaneRoi, PackedChannels, PackedColorRow, PackedColorRowMut, PackedColorRows,
    PackedColorRowsMut, PackedColorSink, PackedColorSource, Plane, PlaneRoi, PlaneRow, PlaneRowMut,
    PlaneRows, PlaneRowsMut, RoiLumaRow, RoiLumaRows, RoiPackedColorRow, RoiPackedColorRows,
    YuvChroma, luma_strided_row, min_max_strided_u8_row, min_max_u8_row, packed_luma,
    packed_luma_fast, packed_luma_rgb, packed_luma_row, packed_rgb_offsets,
    sum_abs_diff_luma_strided_row, sum_abs_diff_native_row, sum_abs_diff_packed_luma_pair_row,
    validate_host_readable_layout, validate_readable, validate_subsampled_roi_alignment,
    validate_writable,
};

impl<'a> LumaSource<'a> {
    pub fn frame(self) -> &'a FrameLease {
        self.frame
    }

    pub fn kind(self) -> LumaSourceKind {
        self.kind
    }

    pub fn first_plane(self) -> EidosResult<Plane<'a>> {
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
            visible,
            width: shape.width,
            kind: self.kind,
        })
    }
}

impl<'a> PackedColorSource<'a> {
    pub fn frame(self) -> &'a FrameLease {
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

impl<'a> PackedColorRows<'a> {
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

    pub fn row(&self, index: usize) -> EidosResult<PackedColorRow<'a>> {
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

impl<'a> BayerRows<'a> {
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

    pub fn row(&self, index: usize) -> EidosResult<BayerRow<'a>> {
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

impl<'a> PlaneRows<'a> {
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

    pub fn row(&self, index: usize) -> EidosResult<PlaneRow<'a>> {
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
    pub fn frame(self) -> &'a FrameLease {
        self.frame
    }

    pub fn roi(self) -> FrameRoi {
        self.roi
    }

    pub fn format_class(self) -> FrameFormatClass {
        self.format_class
    }

    pub fn luma_rows(self, policy: LumaPolicy) -> EidosResult<RoiLumaRows<'a>> {
        let rows = luma_source(self.frame, policy)?.rows()?;
        Ok(RoiLumaRows {
            rows,
            roi: self.roi,
        })
    }

    pub fn packed_color_rows(self) -> EidosResult<RoiPackedColorRows<'a>> {
        let rows = packed_color_source(self.frame)?.rows()?;
        Ok(RoiPackedColorRows {
            rows,
            roi: self.roi,
        })
    }
}

impl<'a> RoiLumaRows<'a> {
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

    pub fn row(&self, index: usize) -> EidosResult<RoiLumaRow<'a>> {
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
            LumaSourceKind::Yuyv => 2usize,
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

impl<'a> RoiPackedColorRows<'a> {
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

    pub fn row(&self, index: usize) -> EidosResult<RoiPackedColorRow<'a>> {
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
        self.visible.len()
    }

    pub fn is_empty(&self) -> bool {
        self.visible.is_empty()
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn kind(&self) -> LumaSourceKind {
        self.kind
    }

    pub fn row(&self, index: usize) -> EidosResult<LumaRow<'a>> {
        let row = self
            .visible
            .row(index)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "luma row is outside plane data",
            })?;
        Ok(LumaRow {
            data: row.data(),
            width: self.width,
            kind: self.kind,
        })
    }

    #[allow(unsafe_code)]
    pub fn contiguous_data(&self) -> Option<&'a [u8]> {
        if self.visible.stride() != self.width || self.visible.row_bytes() != self.width {
            return None;
        }
        if self.visible.len() == 0 {
            return Some(&[]);
        }
        let first = self.visible.row(0)?.data();
        let len = self.visible.visible_len();
        // SAFETY: VisibleRows validated that every visible row lies inside the
        // backing plane. When stride equals row_bytes, the visible rows form one
        // contiguous byte range starting at row 0.
        Some(unsafe { std::slice::from_raw_parts(first.as_ptr(), len) })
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

    pub fn copy_luma_to(&self, dst: &mut [u8]) -> EidosResult<usize> {
        let len = self.width.min(dst.len());
        match self.kind {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => {
                let src = self
                    .data
                    .get(..len)
                    .ok_or(EidosError::InvalidFrameDescriptor {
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
            LumaSourceKind::PackedColor(channels) => {
                let bpp = channels.bytes_per_pixel();
                let required = len
                    .checked_mul(bpp)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "packed luma row byte count overflowed",
                    })?;
                let src = self
                    .data
                    .get(..required)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "packed color row is shorter than visible width",
                    })?;
                packed_luma_row(channels, len, src, &mut dst[..len]);
            }
        }
        Ok(len)
    }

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
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "native luma byte is outside row data",
                    })
            }
            LumaSourceKind::Yuyv => {
                self.data
                    .get(x * 2)
                    .copied()
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "YUYV luma byte is outside row data",
                    })
            }
            LumaSourceKind::PackedColor(channels) => {
                let bpp = channels.bytes_per_pixel();
                let start = x
                    .checked_mul(bpp)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "packed color byte offset overflowed",
                    })?;
                let pixel = self.data.get(start..start + bpp).ok_or(
                    EidosError::InvalidFrameDescriptor {
                        reason: "packed color pixel is outside row data",
                    },
                )?;
                Ok(packed_luma(pixel, channels))
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LumaRowPairDeltaStats {
    pub changed_pixels: usize,
    pub high_delta_pixels: usize,
    pub delta_sum: u64,
    pub max_delta: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LumaRowPairDeltaHistogramStats {
    pub stats: LumaRowPairDeltaStats,
    pub histogram: [usize; 16],
}

pub fn sum_abs_diff_luma_rows(prev: LumaRow<'_>, current: LumaRow<'_>) -> EidosResult<u64> {
    if prev.width() != current.width() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "luma row pair widths differ",
        });
    }
    let width = prev.width();
    match (prev.kind(), current.kind()) {
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12,
        ) => {
            let prev = prev
                .data()
                .get(..width)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "previous native luma row is shorter than visible width",
                })?;
            let current =
                current
                    .data()
                    .get(..width)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "current native luma row is shorter than visible width",
                    })?;
            Ok(sum_abs_diff_native_row(prev, current))
        }
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv) => {
            let required = width
                .checked_mul(2)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "YUYV luma row pair byte count overflowed",
                })?;
            let prev = prev
                .data()
                .get(..required)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "previous YUYV row is shorter than visible width",
                })?;
            let current =
                current
                    .data()
                    .get(..required)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "current YUYV row is shorter than visible width",
                    })?;
            Ok(sum_abs_diff_luma_strided_row(2, width, prev, current))
        }
        (
            LumaSourceKind::PackedColor(prev_channels),
            LumaSourceKind::PackedColor(current_channels),
        ) => {
            let prev_bpp = prev_channels.bytes_per_pixel();
            let current_bpp = current_channels.bytes_per_pixel();
            let prev_required =
                width
                    .checked_mul(prev_bpp)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "previous packed luma row byte count overflowed",
                    })?;
            let current_required =
                width
                    .checked_mul(current_bpp)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "current packed luma row byte count overflowed",
                    })?;
            let prev =
                prev.data()
                    .get(..prev_required)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "previous packed row is shorter than visible width",
                    })?;
            let current = current.data().get(..current_required).ok_or(
                EidosError::InvalidFrameDescriptor {
                    reason: "current packed row is shorter than visible width",
                },
            )?;
            Ok(sum_abs_diff_packed_luma_pair_row(
                prev_channels,
                current_channels,
                width,
                prev,
                current,
            ))
        }
        _ => {
            let mut sum = 0u64;
            for x in 0..width {
                sum += u64::from(current.value(x)?.abs_diff(prev.value(x)?));
            }
            Ok(sum)
        }
    }
}

pub fn luma_row_pair_delta_stats(
    prev: LumaRow<'_>,
    current: LumaRow<'_>,
    threshold: u8,
) -> EidosResult<LumaRowPairDeltaStats> {
    let mut stats = LumaRowPairDeltaStats::default();
    let mut histogram = None;
    accumulate_luma_row_pair_delta_stats(prev, current, threshold, &mut stats, &mut histogram)?;
    Ok(stats)
}

pub fn luma_row_pair_delta_histogram_stats(
    prev: LumaRow<'_>,
    current: LumaRow<'_>,
    threshold: u8,
) -> EidosResult<LumaRowPairDeltaHistogramStats> {
    let mut stats = LumaRowPairDeltaStats::default();
    let mut histogram_storage = [0usize; 16];
    let mut histogram = Some(&mut histogram_storage);
    accumulate_luma_row_pair_delta_stats(prev, current, threshold, &mut stats, &mut histogram)?;
    Ok(LumaRowPairDeltaHistogramStats {
        stats,
        histogram: histogram_storage,
    })
}

pub fn build_luma_histogram_rows(
    rows: LumaRows<'_>,
    histogram: &mut [u32; 256],
) -> EidosResult<()> {
    histogram.fill(0);
    let width = rows.width();
    match rows.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            for y in 0..rows.len() {
                let row = rows.row(y)?;
                let data = row
                    .data()
                    .get(..width)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "native luma histogram row is shorter than visible width",
                    })?;
                accumulate_luma_histogram_slice(data.iter().copied(), histogram);
            }
        }
        LumaSourceKind::Yuyv => {
            let required = width
                .checked_mul(2)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "YUYV luma histogram row byte count overflowed",
                })?;
            for y in 0..rows.len() {
                let row = rows.row(y)?;
                let data =
                    row.data()
                        .get(..required)
                        .ok_or(EidosError::InvalidFrameDescriptor {
                            reason: "YUYV luma histogram row is shorter than visible width",
                        })?;
                accumulate_luma_histogram_slice(
                    data.chunks_exact(2).map(|pixel| pixel[0]),
                    histogram,
                );
            }
        }
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let required = width
                .checked_mul(bpp)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "packed luma histogram row byte count overflowed",
                })?;
            for y in 0..rows.len() {
                let row = rows.row(y)?;
                let data =
                    row.data()
                        .get(..required)
                        .ok_or(EidosError::InvalidFrameDescriptor {
                            reason: "packed luma histogram row is shorter than visible width",
                        })?;
                accumulate_packed_luma_histogram_row(channels, width, data, histogram);
            }
        }
    }
    Ok(())
}

pub fn min_max_luma_rows(rows: LumaRows<'_>) -> EidosResult<(u8, u8)> {
    let width = rows.width();
    let mut min_value = u8::MAX;
    let mut max_value = u8::MIN;
    match rows.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            for y in 0..rows.len() {
                let row = rows.row(y)?;
                if let Some((row_min, row_max)) = min_max_u8_row(width, row.data())? {
                    min_value = min_value.min(row_min);
                    max_value = max_value.max(row_max);
                }
            }
        }
        LumaSourceKind::Yuyv => {
            for y in 0..rows.len() {
                let row = rows.row(y)?;
                if let Some((row_min, row_max)) = min_max_strided_u8_row(2, width, row.data())? {
                    min_value = min_value.min(row_min);
                    max_value = max_value.max(row_max);
                }
            }
        }
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let required = width
                .checked_mul(bpp)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "packed luma min/max row byte count overflowed",
                })?;
            let offsets = packed_rgb_offsets(channels);
            for y in 0..rows.len() {
                let row = rows.row(y)?;
                let data =
                    row.data()
                        .get(..required)
                        .ok_or(EidosError::InvalidFrameDescriptor {
                            reason: "packed luma min/max row is shorter than visible width",
                        })?;
                for pixel in data.chunks_exact(bpp).take(width) {
                    let value = packed_luma_fast(pixel, offsets);
                    min_value = min_value.min(value);
                    max_value = max_value.max(value);
                }
            }
        }
    }
    Ok((min_value, max_value))
}

pub fn ensure_luma_row_ring_row<'a>(
    rows: LumaRows<'_>,
    y: usize,
    ring: &'a mut [u8],
    tags: &mut [usize],
) -> EidosResult<&'a [u8]> {
    let width = rows.width();
    if tags.is_empty() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "luma row ring requires at least one tag slot",
        });
    }
    let required = width
        .checked_mul(tags.len())
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "luma row ring byte count overflowed",
        })?;
    if ring.len() < required {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "luma row ring storage is shorter than width times tag count",
        });
    }
    let slot = y % tags.len();
    let start = slot * width;
    let end = start + width;
    if tags[slot] != y {
        rows.row(y)?.copy_luma_to(&mut ring[start..end])?;
        tags[slot] = y;
    }
    Ok(&ring[start..end])
}

fn accumulate_luma_histogram_slice(values: impl Iterator<Item = u8>, histogram: &mut [u32; 256]) {
    for value in values {
        histogram[value as usize] = histogram[value as usize].saturating_add(1);
    }
}

fn accumulate_packed_luma_histogram_row(
    channels: PackedChannels,
    width: usize,
    row: &[u8],
    histogram: &mut [u32; 256],
) {
    match channels {
        PackedChannels::Rgb => {
            accumulate_packed_luma_histogram_row_layout::<3, 0, 1, 2>(width, row, histogram)
        }
        PackedChannels::Bgr => {
            accumulate_packed_luma_histogram_row_layout::<3, 2, 1, 0>(width, row, histogram)
        }
        PackedChannels::Rgba => {
            accumulate_packed_luma_histogram_row_layout::<4, 0, 1, 2>(width, row, histogram)
        }
        PackedChannels::Bgra => {
            accumulate_packed_luma_histogram_row_layout::<4, 2, 1, 0>(width, row, histogram)
        }
    }
}

fn accumulate_packed_luma_histogram_row_layout<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    width: usize,
    row: &[u8],
    histogram: &mut [u32; 256],
) {
    for pixel in row.chunks_exact(BPP).take(width) {
        let value = packed_luma_rgb(pixel[R], pixel[G], pixel[B]);
        histogram[value as usize] = histogram[value as usize].saturating_add(1);
    }
}

fn accumulate_luma_row_pair_delta_stats(
    prev: LumaRow<'_>,
    current: LumaRow<'_>,
    threshold: u8,
    stats: &mut LumaRowPairDeltaStats,
    histogram: &mut Option<&mut [usize; 16]>,
) -> EidosResult<()> {
    if prev.width() != current.width() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "luma row pair widths differ",
        });
    }
    let width = prev.width();
    match (prev.kind(), current.kind()) {
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12,
        ) => {
            let prev = prev
                .data()
                .get(..width)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "previous native luma row is shorter than visible width",
                })?;
            let current =
                current
                    .data()
                    .get(..width)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "current native luma row is shorter than visible width",
                    })?;
            for (prev, current) in prev.iter().zip(current) {
                record_luma_pair_delta((*current).abs_diff(*prev), threshold, stats, histogram);
            }
            Ok(())
        }
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv) => {
            let required = width
                .checked_mul(2)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "YUYV luma row pair byte count overflowed",
                })?;
            let prev = prev
                .data()
                .get(..required)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "previous YUYV row is shorter than visible width",
                })?;
            let current =
                current
                    .data()
                    .get(..required)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "current YUYV row is shorter than visible width",
                    })?;
            for (prev, current) in prev.chunks_exact(2).zip(current.chunks_exact(2)) {
                record_luma_pair_delta(current[0].abs_diff(prev[0]), threshold, stats, histogram);
            }
            Ok(())
        }
        (
            LumaSourceKind::PackedColor(prev_channels),
            LumaSourceKind::PackedColor(current_channels),
        ) => {
            let prev_bpp = prev_channels.bytes_per_pixel();
            let current_bpp = current_channels.bytes_per_pixel();
            let prev_required =
                width
                    .checked_mul(prev_bpp)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "previous packed luma row byte count overflowed",
                    })?;
            let current_required =
                width
                    .checked_mul(current_bpp)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "current packed luma row byte count overflowed",
                    })?;
            let prev =
                prev.data()
                    .get(..prev_required)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "previous packed row is shorter than visible width",
                    })?;
            let current = current.data().get(..current_required).ok_or(
                EidosError::InvalidFrameDescriptor {
                    reason: "current packed row is shorter than visible width",
                },
            )?;
            accumulate_packed_luma_pair_delta_stats(
                prev_channels,
                current_channels,
                prev,
                current,
                threshold,
                stats,
                histogram,
            );
            Ok(())
        }
        _ => {
            for x in 0..width {
                record_luma_pair_delta(
                    current.value(x)?.abs_diff(prev.value(x)?),
                    threshold,
                    stats,
                    histogram,
                );
            }
            Ok(())
        }
    }
}

fn accumulate_packed_luma_pair_delta_stats(
    prev_channels: PackedChannels,
    current_channels: PackedChannels,
    prev: &[u8],
    current: &[u8],
    threshold: u8,
    stats: &mut LumaRowPairDeltaStats,
    histogram: &mut Option<&mut [usize; 16]>,
) {
    match (prev_channels, current_channels) {
        (PackedChannels::Rgb, PackedChannels::Rgb) => {
            accumulate_packed_luma_pair_delta_stats_layout::<3, 0, 1, 2, 3, 0, 1, 2>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Rgb, PackedChannels::Bgr) => {
            accumulate_packed_luma_pair_delta_stats_layout::<3, 0, 1, 2, 3, 2, 1, 0>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Rgb, PackedChannels::Rgba) => {
            accumulate_packed_luma_pair_delta_stats_layout::<3, 0, 1, 2, 4, 0, 1, 2>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Rgb, PackedChannels::Bgra) => {
            accumulate_packed_luma_pair_delta_stats_layout::<3, 0, 1, 2, 4, 2, 1, 0>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Rgb) => {
            accumulate_packed_luma_pair_delta_stats_layout::<3, 2, 1, 0, 3, 0, 1, 2>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Bgr) => {
            accumulate_packed_luma_pair_delta_stats_layout::<3, 2, 1, 0, 3, 2, 1, 0>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Rgba) => {
            accumulate_packed_luma_pair_delta_stats_layout::<3, 2, 1, 0, 4, 0, 1, 2>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Bgra) => {
            accumulate_packed_luma_pair_delta_stats_layout::<3, 2, 1, 0, 4, 2, 1, 0>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Rgb) => {
            accumulate_packed_luma_pair_delta_stats_layout::<4, 0, 1, 2, 3, 0, 1, 2>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Bgr) => {
            accumulate_packed_luma_pair_delta_stats_layout::<4, 0, 1, 2, 3, 2, 1, 0>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Rgba) => {
            accumulate_packed_luma_pair_delta_stats_layout::<4, 0, 1, 2, 4, 0, 1, 2>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Bgra) => {
            accumulate_packed_luma_pair_delta_stats_layout::<4, 0, 1, 2, 4, 2, 1, 0>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Bgra, PackedChannels::Rgb) => {
            accumulate_packed_luma_pair_delta_stats_layout::<4, 2, 1, 0, 3, 0, 1, 2>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Bgra, PackedChannels::Bgr) => {
            accumulate_packed_luma_pair_delta_stats_layout::<4, 2, 1, 0, 3, 2, 1, 0>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Bgra, PackedChannels::Rgba) => {
            accumulate_packed_luma_pair_delta_stats_layout::<4, 2, 1, 0, 4, 0, 1, 2>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Bgra, PackedChannels::Bgra) => {
            accumulate_packed_luma_pair_delta_stats_layout::<4, 2, 1, 0, 4, 2, 1, 0>(
                prev, current, threshold, stats, histogram,
            )
        }
    }
}

fn accumulate_packed_luma_pair_delta_stats_layout<
    const PREV_BPP: usize,
    const PREV_R: usize,
    const PREV_G: usize,
    const PREV_B: usize,
    const CURRENT_BPP: usize,
    const CURRENT_R: usize,
    const CURRENT_G: usize,
    const CURRENT_B: usize,
>(
    prev: &[u8],
    current: &[u8],
    threshold: u8,
    stats: &mut LumaRowPairDeltaStats,
    histogram: &mut Option<&mut [usize; 16]>,
) {
    for (prev, current) in prev
        .chunks_exact(PREV_BPP)
        .zip(current.chunks_exact(CURRENT_BPP))
    {
        let prev_luma = packed_luma_rgb(prev[PREV_R], prev[PREV_G], prev[PREV_B]);
        let current_luma =
            packed_luma_rgb(current[CURRENT_R], current[CURRENT_G], current[CURRENT_B]);
        record_luma_pair_delta(
            current_luma.abs_diff(prev_luma),
            threshold,
            stats,
            histogram,
        );
    }
}

#[inline]
fn record_luma_pair_delta(
    delta: u8,
    threshold: u8,
    stats: &mut LumaRowPairDeltaStats,
    histogram: &mut Option<&mut [usize; 16]>,
) {
    if delta > threshold {
        stats.changed_pixels += 1;
    }
    if delta >= 128 {
        stats.high_delta_pixels += 1;
    }
    stats.delta_sum += u64::from(delta);
    stats.max_delta = stats.max_delta.max(delta);
    if let Some(histogram) = histogram.as_deref_mut() {
        histogram[(delta / 16) as usize] += 1;
    }
}

pub fn luma_source<'a>(frame: &'a FrameLease, _policy: LumaPolicy) -> EidosResult<LumaSource<'a>> {
    let readable = validate_readable(frame)?;
    let kind = match readable.format_class {
        FrameFormatClass::Luma8 => LumaSourceKind::Native,
        FrameFormatClass::PackedColor(channels) => LumaSourceKind::PackedColor(channels),
        FrameFormatClass::Nv12 => LumaSourceKind::Nv12,
        FrameFormatClass::Yuyv => LumaSourceKind::Yuyv,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: frame.meta().format.code,
            });
        }
    };
    Ok(LumaSource { frame, kind })
}

pub fn packed_color_source(frame: &FrameLease) -> EidosResult<PackedColorSource<'_>> {
    let readable = validate_readable(frame)?;
    let channels = match readable.format_class {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: frame.meta().format.code,
            });
        }
    };
    Ok(PackedColorSource { frame, channels })
}

pub fn bayer_source(frame: &FrameLease) -> EidosResult<BayerSource<'_>> {
    validate_host_readable_layout(frame)?;
    let info = match FrameFormatClass::from_fourcc(frame.meta().format.code) {
        FrameFormatClass::Bayer(pattern) => BayerInfo {
            pattern,
            bytes_per_sample: 1,
        },
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: frame.meta().format.code,
            });
        }
    };
    Ok(BayerSource { frame, info })
}

pub fn packed_color_sink(frame: &mut FrameLease) -> EidosResult<PackedColorSink<'_>> {
    let writable = validate_writable(frame)?;
    let channels = match writable.format_class() {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: writable.frame().meta().format.code,
            });
        }
    };
    Ok(PackedColorSink {
        frame: writable.frame(),
        channels,
    })
}

pub fn plane_rows(frame: &FrameLease, plane_index: usize) -> EidosResult<PlaneRows<'_>> {
    validate_readable(frame)?;
    let visible = frame.visible_rows(plane_index)?;
    let width_bytes = visible_plane_row_bytes(frame, plane_index)?;
    Ok(PlaneRows {
        visible,
        plane_index,
        width_bytes,
    })
}

pub fn plane_rows_mut(frame: &mut FrameLease, plane_index: usize) -> EidosResult<PlaneRowsMut<'_>> {
    validate_writable(frame)?;
    let width_bytes = visible_plane_row_bytes(frame, plane_index)?;
    let visible = frame.visible_rows_mut(plane_index)?;
    Ok(PlaneRowsMut {
        visible,
        plane_index,
        width_bytes,
    })
}

fn visible_plane_row_bytes(frame: &FrameLease, plane_index: usize) -> EidosResult<usize> {
    let shape = frame.plane_shape(plane_index)?;
    let width = frame.descriptor().width as usize;
    if plane_index != 0 {
        return Ok(shape.width);
    }
    match FrameFormatClass::from_fourcc(frame.meta().format.code) {
        FrameFormatClass::Luma8 | FrameFormatClass::Bayer(_) | FrameFormatClass::Nv12 => Ok(width),
        FrameFormatClass::Yuyv => width
            .checked_mul(2)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "visible plane row byte count overflowed",
            }),
        FrameFormatClass::PackedColor(channels) => width
            .checked_mul(channels.bytes_per_pixel())
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "visible plane row byte count overflowed",
            }),
        FrameFormatClass::HighBitDepth(kind) => {
            width
                .checked_mul(kind.bytes_per_pixel())
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "visible plane row byte count overflowed",
                })
        }
        FrameFormatClass::Compressed | FrameFormatClass::Unsupported => Ok(shape.width),
    }
}

pub fn sample_yuv_chroma(frame: &FrameLease, x: usize, y: usize) -> EidosResult<YuvChroma> {
    let readable = validate_readable(frame)?;
    match readable.format_class() {
        FrameFormatClass::Nv12 => sample_nv12_chroma(frame, x, y),
        FrameFormatClass::Yuyv => sample_yuyv_chroma(frame, x, y),
        _ => Err(EidosError::UnsupportedFormat {
            fourcc: frame.meta().format.code,
        }),
    }
}

pub fn sample_nv12_chroma(frame: &FrameLease, x: usize, y: usize) -> EidosResult<YuvChroma> {
    let readable = validate_readable(frame)?;
    if !matches!(readable.format_class(), FrameFormatClass::Nv12) {
        return Err(EidosError::UnsupportedFormat {
            fourcc: frame.meta().format.code,
        });
    }
    let descriptor = frame.descriptor();
    if x >= descriptor.width as usize || y >= descriptor.height as usize {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "chroma sample coordinate is outside frame bounds",
        });
    }
    let uv_rows = frame.visible_rows(1)?;
    let uv_row = uv_rows
        .row(y / 2)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "NV12 chroma row is outside plane data",
        })?;
    let uv_start = (x / 2).saturating_mul(2);
    let uv =
        uv_row
            .data()
            .get(uv_start..uv_start + 2)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "NV12 chroma sample is outside row data",
            })?;
    Ok(YuvChroma { u: uv[0], v: uv[1] })
}

pub fn sample_yuyv_chroma(frame: &FrameLease, x: usize, y: usize) -> EidosResult<YuvChroma> {
    let readable = validate_readable(frame)?;
    if !matches!(readable.format_class(), FrameFormatClass::Yuyv) {
        return Err(EidosError::UnsupportedFormat {
            fourcc: frame.meta().format.code,
        });
    }
    let descriptor = frame.descriptor();
    if x >= descriptor.width as usize || y >= descriptor.height as usize {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "chroma sample coordinate is outside frame bounds",
        });
    }
    let rows = frame.visible_rows(0)?;
    let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "YUYV chroma row is outside plane data",
    })?;
    let start = (x & !1).saturating_mul(2);
    let macropixel =
        row.data()
            .get(start..start + 4)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "YUYV chroma sample is outside row data",
            })?;
    Ok(YuvChroma {
        u: macropixel[1],
        v: macropixel[3],
    })
}

pub fn roi_view(frame: &FrameLease, roi: FrameRoi) -> EidosResult<FrameRoiView<'_>> {
    let readable = validate_readable(frame)?;
    let descriptor = frame.descriptor();
    if roi.width == 0 || roi.height == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "ROI width and height must be non-zero",
        });
    }
    let x1 = roi
        .x
        .checked_add(roi.width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "ROI x extent overflowed",
        })?;
    let y1 = roi
        .y
        .checked_add(roi.height)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "ROI y extent overflowed",
        })?;
    if x1 > descriptor.width || y1 > descriptor.height {
        return Err(EidosError::IncompatibleFrames {
            reason: "ROI is outside frame bounds",
        });
    }
    Ok(FrameRoiView {
        frame,
        roi,
        format_class: readable.format_class,
    })
}

pub fn aligned_roi_view(frame: &FrameLease, roi: FrameRoi) -> EidosResult<FrameRoiView<'_>> {
    validate_subsampled_roi_alignment(frame, roi)?;
    roi_view(frame, roi)
}

pub fn multi_plane_roi(frame: &FrameLease, roi: FrameRoi) -> EidosResult<MultiPlaneRoi> {
    let view = aligned_roi_view(frame, roi)?;
    let planes = match view.format_class() {
        FrameFormatClass::Nv12 => vec![
            PlaneRoi {
                plane_index: 0,
                x: roi.x,
                y: roi.y,
                width: roi.width,
                height: roi.height,
            },
            PlaneRoi {
                plane_index: 1,
                x: roi.x,
                y: roi.y / 2,
                width: roi.width,
                height: roi.height / 2,
            },
        ],
        _ => vec![PlaneRoi {
            plane_index: 0,
            x: roi.x,
            y: roi.y,
            width: roi.width,
            height: roi.height,
        }],
    };
    Ok(MultiPlaneRoi { roi, planes })
}
