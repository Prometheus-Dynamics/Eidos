use crate::{
    BayerInfo, BayerSource, EidosError, EidosResult, FrameFormatClass, FrameLease, FrameRef,
    FrameRoi, FrameRoiView, LumaPolicy, LumaSource, LumaSourceKind, MultiPlaneRoi, PackedColorSink,
    PackedColorSource, PlaneRoi, PlaneRows, PlaneRowsMut, YuvChroma, validate_host_readable_layout,
    validate_readable, validate_readable_ref, validate_subsampled_roi_alignment, validate_writable,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use smallvec::smallvec;

pub fn luma_source<'a>(frame: &'a FrameLease, policy: LumaPolicy) -> EidosResult<LumaSource<'a>> {
    luma_source_ref(frame.frame_ref(), policy)
}

/// [`luma_source`] over a [`FrameRef`].
pub fn luma_source_ref<'a>(
    frame: FrameRef<'a>,
    _policy: LumaPolicy,
) -> EidosResult<LumaSource<'a>> {
    let format_class = validate_readable_ref(frame)?;
    let kind = match format_class {
        FrameFormatClass::Luma8 => LumaSourceKind::Native,
        FrameFormatClass::PackedColor(channels) => LumaSourceKind::PackedColor(channels),
        FrameFormatClass::Nv12
        | FrameFormatClass::Nv21
        | FrameFormatClass::I420
        | FrameFormatClass::Yv12 => LumaSourceKind::Nv12,
        FrameFormatClass::Yuyv => LumaSourceKind::Yuyv,
        FrameFormatClass::Uyvy => LumaSourceKind::Uyvy,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: frame.format().code,
            });
        }
    };
    Ok(LumaSource { frame, kind })
}

pub fn packed_color_source(frame: &FrameLease) -> EidosResult<PackedColorSource<'_>> {
    packed_color_source_ref(frame.frame_ref())
}

/// [`packed_color_source`] over a [`FrameRef`].
pub fn packed_color_source_ref(frame: FrameRef<'_>) -> EidosResult<PackedColorSource<'_>> {
    let channels = match validate_readable_ref(frame)? {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: frame.format().code,
            });
        }
    };
    Ok(PackedColorSource { frame, channels })
}

pub fn bayer_source(frame: &FrameLease) -> EidosResult<BayerSource<'_>> {
    validate_host_readable_layout(frame)?;
    let info = match FrameFormatClass::from_fourcc(frame.format().code) {
        FrameFormatClass::Bayer(pattern) => BayerInfo {
            pattern,
            bytes_per_sample: 1,
        },
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: frame.format().code,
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
                fourcc: writable.frame().format().code,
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
    let width = frame.format().resolution.width.get() as usize;
    if plane_index != 0 {
        return Ok(shape.width);
    }
    match FrameFormatClass::from_fourcc(frame.format().code) {
        FrameFormatClass::Luma8
        | FrameFormatClass::Bayer(_)
        | FrameFormatClass::Nv12
        | FrameFormatClass::Nv21
        | FrameFormatClass::I420
        | FrameFormatClass::Yv12 => Ok(width),
        FrameFormatClass::Yuyv | FrameFormatClass::Uyvy => {
            width
                .checked_mul(2)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "visible plane row byte count overflowed",
                })
        }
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
        FrameFormatClass::Nv21 => sample_interleaved_chroma(frame, x, y, 1, 0),
        FrameFormatClass::I420 => sample_planar_chroma(frame, x, y, 1, 2),
        FrameFormatClass::Yv12 => sample_planar_chroma(frame, x, y, 2, 1),
        FrameFormatClass::Yuyv => sample_yuyv_chroma(frame, x, y),
        FrameFormatClass::Uyvy => sample_macropixel_chroma(frame, x, y, 0, 2),
        _ => Err(EidosError::UnsupportedFormat {
            fourcc: frame.format().code,
        }),
    }
}

fn check_chroma_coordinate(frame: &FrameLease, x: usize, y: usize) -> EidosResult<()> {
    let resolution = frame.format().resolution;
    if x >= resolution.width.get() as usize || y >= resolution.height.get() as usize {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "chroma sample coordinate is outside frame bounds",
        });
    }
    Ok(())
}

/// The chroma of a semi-planar 4:2:0 frame; `u_offset` and `v_offset` are
/// the bytes of each interleaved pair that hold U and V.
fn sample_interleaved_chroma(
    frame: &FrameLease,
    x: usize,
    y: usize,
    u_offset: usize,
    v_offset: usize,
) -> EidosResult<YuvChroma> {
    check_chroma_coordinate(frame, x, y)?;
    let uv_rows = frame.visible_rows(1)?;
    let uv_row = uv_rows
        .row(y / 2)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "chroma row is outside plane data",
        })?;
    let uv_start = (x / 2).saturating_mul(2);
    let uv =
        uv_row
            .data()
            .get(uv_start..uv_start + 2)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "chroma sample is outside row data",
            })?;
    Ok(YuvChroma {
        u: uv[u_offset],
        v: uv[v_offset],
    })
}

fn sample_planar_chroma(
    frame: &FrameLease,
    x: usize,
    y: usize,
    u_plane: usize,
    v_plane: usize,
) -> EidosResult<YuvChroma> {
    check_chroma_coordinate(frame, x, y)?;
    let sample = |plane: usize| -> EidosResult<u8> {
        frame
            .visible_rows(plane)?
            .row(y / 2)
            .and_then(|row| row.data().get(x / 2).copied())
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "planar chroma sample is outside plane data",
            })
    };
    Ok(YuvChroma {
        u: sample(u_plane)?,
        v: sample(v_plane)?,
    })
}

fn sample_macropixel_chroma(
    frame: &FrameLease,
    x: usize,
    y: usize,
    u_offset: usize,
    v_offset: usize,
) -> EidosResult<YuvChroma> {
    check_chroma_coordinate(frame, x, y)?;
    let rows = frame.visible_rows(0)?;
    let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "packed YUV chroma row is outside plane data",
    })?;
    let start = (x & !1).saturating_mul(2);
    let macropixel =
        row.data()
            .get(start..start + 4)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "packed YUV chroma sample is outside row data",
            })?;
    Ok(YuvChroma {
        u: macropixel[u_offset],
        v: macropixel[v_offset],
    })
}

pub fn sample_nv12_chroma(frame: &FrameLease, x: usize, y: usize) -> EidosResult<YuvChroma> {
    let readable = validate_readable(frame)?;
    if !matches!(readable.format_class(), FrameFormatClass::Nv12) {
        return Err(EidosError::UnsupportedFormat {
            fourcc: frame.format().code,
        });
    }
    let resolution = frame.format().resolution;
    if x >= resolution.width.get() as usize || y >= resolution.height.get() as usize {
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
            fourcc: frame.format().code,
        });
    }
    let resolution = frame.format().resolution;
    if x >= resolution.width.get() as usize || y >= resolution.height.get() as usize {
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
    roi_view_ref(frame.frame_ref(), roi)
}

/// [`roi_view`] over a [`FrameRef`].
pub fn roi_view_ref(frame: FrameRef<'_>, roi: FrameRoi) -> EidosResult<FrameRoiView<'_>> {
    let format_class = validate_readable_ref(frame)?;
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
        format_class,
    })
}

pub fn aligned_roi_view(frame: &FrameLease, roi: FrameRoi) -> EidosResult<FrameRoiView<'_>> {
    validate_subsampled_roi_alignment(frame, roi)?;
    roi_view(frame, roi)
}

pub fn multi_plane_roi(frame: &FrameLease, roi: FrameRoi) -> EidosResult<MultiPlaneRoi> {
    let view = aligned_roi_view(frame, roi)?;
    let planes = match view.format_class() {
        FrameFormatClass::Nv12 | FrameFormatClass::Nv21 => smallvec![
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
        FrameFormatClass::I420 | FrameFormatClass::Yv12 => {
            let chroma = |plane_index| PlaneRoi {
                plane_index,
                x: roi.x / 2,
                y: roi.y / 2,
                width: roi.width / 2,
                height: roi.height / 2,
            };
            smallvec![
                PlaneRoi {
                    plane_index: 0,
                    x: roi.x,
                    y: roi.y,
                    width: roi.width,
                    height: roi.height,
                },
                chroma(1),
                chroma(2),
            ]
        }
        _ => smallvec![PlaneRoi {
            plane_index: 0,
            x: roi.x,
            y: roi.y,
            width: roi.width,
            height: roi.height,
        }],
    };
    Ok(MultiPlaneRoi { roi, planes })
}
