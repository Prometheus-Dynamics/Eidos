use crate::{
    BayerInfo, BayerRow, BayerRows, BayerSource, EidosError, EidosResult, FrameFormatClass,
    FrameLease, FrameRoi, FrameRoiView, LumaPolicy, LumaRow, LumaRows, LumaSource, LumaSourceKind,
    MultiPlaneRoi, PackedChannels, PackedColorRow, PackedColorRowMut, PackedColorRows,
    PackedColorRowsMut, PackedColorSink, PackedColorSource, Plane, PlaneRoi, RoiLumaRow,
    RoiLumaRows, RoiPackedColorRow, RoiPackedColorRows, YuvChroma, packed_luma, packed_luma_row,
    sum_abs_diff_luma_strided_row, sum_abs_diff_native_row, sum_abs_diff_packed_luma_row,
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
                for (x, out) in dst.iter_mut().take(len).enumerate() {
                    *out = src[x * 2];
                }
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
        ) if prev_channels == current_channels => {
            let bpp = prev_channels.bytes_per_pixel();
            let required = width
                .checked_mul(bpp)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "packed luma row pair byte count overflowed",
                })?;
            let prev = prev
                .data()
                .get(..required)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "previous packed row is shorter than visible width",
                })?;
            let current =
                current
                    .data()
                    .get(..required)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "current packed row is shorter than visible width",
                    })?;
            Ok(sum_abs_diff_packed_luma_row(
                prev_channels,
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
