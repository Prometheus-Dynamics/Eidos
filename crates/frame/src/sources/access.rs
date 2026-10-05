use crate::{
    BayerInfo, BayerSource, EidosError, EidosResult, FrameFormatClass, FrameLease, FrameRoi,
    FrameRoiView, LumaPolicy, LumaSource, LumaSourceKind, MultiPlaneRoi, PackedColorSink,
    PackedColorSource, PlaneRoi, PlaneRows, PlaneRowsMut, YuvChroma, validate_host_readable_layout,
    validate_readable, validate_subsampled_roi_alignment, validate_writable,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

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
