use crate::{
    AlphaInfo, AlphaPolicy, ChromaPolicy, EidosError, EidosResult, FormatPolicy, FourCc,
    FrameBandwidthEstimate, FrameDescription, FrameFormatClass, FrameLease, FrameLeaseDescriptor,
    FrameMutability, FrameOutputAliasPolicy, FrameOutputAliasState, FrameRef, FrameResidency,
    FrameRoi, MaskFrame, OperationContext, RasterRole, ReadableFrame, WritableFrame,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub fn describe(frame: &FrameLease) -> FrameDescription<'_> {
    let descriptor = frame.descriptor();
    FrameDescription {
        frame,
        format_class: FrameFormatClass::from_fourcc(descriptor.fourcc),
        descriptor,
        residency: frame.residency(),
        mutability: frame.mutability(),
        role: RasterRole::Frame,
    }
}

pub fn validate_readable(frame: &FrameLease) -> EidosResult<ReadableFrame<'_>> {
    let format_class = validate_readable_ref(frame.frame_ref())?;
    Ok(ReadableFrame {
        frame,
        format_class,
    })
}

/// [`validate_readable`] over a [`FrameRef`]: the same checks, giving the
/// frame's format class.
pub fn validate_readable_ref(frame: FrameRef<'_>) -> EidosResult<FrameFormatClass> {
    let format_class = FrameFormatClass::from_fourcc(frame.format().code);
    validate_host_readable_layout_ref(frame)?;
    if !format_class.is_supported_first_cut() {
        return Err(EidosError::UnsupportedFormat {
            fourcc: frame.format().code,
        });
    }
    Ok(format_class)
}

pub fn validate_readable_with_context<'a>(
    frame: &'a FrameLease,
    context: &OperationContext,
) -> EidosResult<ReadableFrame<'a>> {
    validate_readable(frame).map_err(|err| map_frame_format_error(context, err))
}

pub fn validate_host_readable_layout(frame: &FrameLease) -> EidosResult<()> {
    validate_host_readable_layout_ref(frame.frame_ref())
}

/// [`validate_host_readable_layout`] over a [`FrameRef`].
pub fn validate_host_readable_layout_ref(frame: FrameRef<'_>) -> EidosResult<()> {
    if !cpu_readable(frame) {
        return Err(EidosError::FrameNotReadable {
            residency: frame.residency(),
        });
    }
    validate_frame_layout_ref(frame)
}

/// Whether the CPU can read the frame's planes in place. Residency says where
/// the memory lives, not whether it is mapped: Styx reports a dma-buf it maps
/// for the CPU (ISP output, a `FrameClient` frame) as readable through its
/// `CpuAccess`, and GPU textures as unreadable. Compressed packets carry no
/// pixel planes, so Eidos never reads them as frames.
fn cpu_readable(frame: FrameRef<'_>) -> bool {
    !frame.format().code.is_compressed() && frame.can_read_planes()
}

pub fn validate_writable(frame: &mut FrameLease) -> EidosResult<WritableFrame<'_>> {
    let descriptor = frame.descriptor();
    let format_class = FrameFormatClass::from_fourcc(descriptor.fourcc);
    let residency = frame.residency();
    let mutability = frame.mutability();
    if frame.format().code.is_compressed() {
        return Err(EidosError::FrameNotReadable { residency });
    }
    match residency {
        FrameResidency::Host => {}
        // Caller or shared memory the frame writes in place (this frame its
        // sole owner and mapped CPU-writable).
        FrameResidency::Memfd | FrameResidency::Dmabuf if frame.can_write_planes() => {}
        residency => return Err(EidosError::FrameNotReadable { residency }),
    }
    if mutability != FrameMutability::Mutable {
        return Err(EidosError::FrameNotWritable { mutability });
    }
    if !format_class.is_supported_first_cut() {
        return Err(EidosError::UnsupportedFormat {
            fourcc: descriptor.fourcc,
        });
    }
    validate_frame_layout(frame)?;
    Ok(WritableFrame {
        frame,
        format_class,
    })
}

pub fn validate_writable_with_context<'a>(
    frame: &'a mut FrameLease,
    context: &OperationContext,
) -> EidosResult<WritableFrame<'a>> {
    validate_writable(frame).map_err(|err| map_frame_format_error(context, err))
}

/// The format whose luma reads as `fourcc`'s does, among those the ops
/// declare paths for: the Y plane of NV21, I420, YU12 and YV12 frames
/// reads as NV12's, UYVY's odd bytes on YUYV's routes. Other formats map to
/// themselves.
pub fn luma_layout_twin(fourcc: FourCc) -> FourCc {
    match fourcc {
        FourCc::NV21 | FourCc::I420 | FourCc::YU12 | FourCc::YV12 => FourCc::NV12,
        FourCc::UYVY => FourCc::YUYV,
        fourcc => fourcc,
    }
}

pub fn visible_row_bytes(width: u32, format_class: FrameFormatClass) -> Option<usize> {
    let width = width as usize;
    match format_class {
        FrameFormatClass::Luma8
        | FrameFormatClass::Nv12
        | FrameFormatClass::Nv21
        | FrameFormatClass::I420
        | FrameFormatClass::Yv12 => Some(width),
        FrameFormatClass::Yuyv | FrameFormatClass::Uyvy => width.checked_mul(2),
        FrameFormatClass::PackedColor(channels) => width.checked_mul(channels.bytes_per_pixel()),
        FrameFormatClass::Bayer(_) => Some(width),
        FrameFormatClass::HighBitDepth(kind) => width.checked_mul(kind.bytes_per_pixel()),
        _ => None,
    }
}

pub fn checked_visible_row_bytes(width: usize, bytes_per_pixel: usize) -> EidosResult<usize> {
    width
        .checked_mul(bytes_per_pixel)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "visible row byte count overflowed",
        })
}

pub fn row_prefix<'a>(row: &'a [u8], len: usize, reason: &'static str) -> EidosResult<&'a [u8]> {
    row.get(..len)
        .ok_or(EidosError::InvalidFrameDescriptor { reason })
}

pub fn row_prefix_mut<'a>(
    row: &'a mut [u8],
    len: usize,
    reason: &'static str,
) -> EidosResult<&'a mut [u8]> {
    row.get_mut(..len)
        .ok_or(EidosError::InvalidFrameDescriptor { reason })
}

pub fn packed_row_prefix<'a>(
    row: &'a [u8],
    width: usize,
    bytes_per_pixel: usize,
    reason: &'static str,
) -> EidosResult<&'a [u8]> {
    let byte_len = checked_visible_row_bytes(width, bytes_per_pixel)?;
    row_prefix(row, byte_len, reason)
}

pub fn packed_row_prefix_mut<'a>(
    row: &'a mut [u8],
    width: usize,
    bytes_per_pixel: usize,
    reason: &'static str,
) -> EidosResult<&'a mut [u8]> {
    let byte_len = checked_visible_row_bytes(width, bytes_per_pixel)?;
    row_prefix_mut(row, byte_len, reason)
}

pub fn visible_frame_bytes(
    width: u32,
    height: u32,
    format_class: FrameFormatClass,
) -> Option<usize> {
    let width = width as usize;
    let height = height as usize;
    match format_class {
        FrameFormatClass::Luma8 | FrameFormatClass::Bayer(_) => width.checked_mul(height),
        FrameFormatClass::Nv12
        | FrameFormatClass::Nv21
        | FrameFormatClass::I420
        | FrameFormatClass::Yv12 => {
            // Interleaved or as two planes, the chroma is two samples per
            // 2x2 block.
            let y_bytes = width.checked_mul(height)?;
            let chroma_width_bytes = width.checked_add(1)? / 2 * 2;
            let chroma_height = height.checked_add(1)? / 2;
            let chroma_bytes = chroma_width_bytes.checked_mul(chroma_height)?;
            y_bytes.checked_add(chroma_bytes)
        }
        FrameFormatClass::Yuyv | FrameFormatClass::Uyvy => {
            width.checked_mul(2)?.checked_mul(height)
        }
        FrameFormatClass::PackedColor(channels) => width
            .checked_mul(channels.bytes_per_pixel())?
            .checked_mul(height),
        FrameFormatClass::HighBitDepth(kind) => width
            .checked_mul(kind.bytes_per_pixel())?
            .checked_mul(height),
        FrameFormatClass::Compressed | FrameFormatClass::Unsupported => None,
    }
}

pub fn estimate_row_stream_bandwidth(
    width: u32,
    height: u32,
    read_formats: &[FrameFormatClass],
    write_formats: &[FrameFormatClass],
) -> Option<FrameBandwidthEstimate> {
    let mut estimate = FrameBandwidthEstimate::default();
    for format in read_formats {
        estimate.read_bytes = estimate
            .read_bytes
            .checked_add(visible_frame_bytes(width, height, *format)?)?;
    }
    for format in write_formats {
        estimate.written_bytes = estimate
            .written_bytes
            .checked_add(visible_frame_bytes(width, height, *format)?)?;
    }
    Some(estimate)
}

pub fn validate_plane_minimum(
    descriptor: &FrameLeaseDescriptor,
    format_class: FrameFormatClass,
) -> EidosResult<()> {
    let Some(row_bytes) = visible_row_bytes(descriptor.width, format_class) else {
        return Err(EidosError::UnsupportedFormat {
            fourcc: descriptor.fourcc,
        });
    };
    let Some(first) = descriptor.planes.first() else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "frame has no planes",
        });
    };
    if first.stride < row_bytes {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "first plane stride is smaller than visible row bytes",
        });
    }
    let expected_len = first.stride.saturating_mul(descriptor.height as usize);
    if first.len < expected_len {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "first plane length is smaller than stride * height",
        });
    }
    Ok(())
}

pub fn validate_frame_layout(frame: &FrameLease) -> EidosResult<()> {
    validate_frame_layout_ref(frame.frame_ref())
}

/// [`validate_frame_layout`] over a [`FrameRef`].
pub fn validate_frame_layout_ref(frame: FrameRef<'_>) -> EidosResult<()> {
    frame.validate_plane_layouts()?;
    validate_eidos_semantic_layout(frame)
}

pub fn format_policy(frame: &FrameLease) -> FormatPolicy {
    let format_class = FrameFormatClass::from_fourcc(frame.format().code);
    FormatPolicy {
        format_class,
        color_space: frame.format().color,
        chroma: chroma_policy(format_class),
        alpha: alpha_policy(format_class),
    }
}

pub fn chroma_policy(format_class: FrameFormatClass) -> ChromaPolicy {
    match format_class {
        FrameFormatClass::Nv12
        | FrameFormatClass::Nv21
        | FrameFormatClass::I420
        | FrameFormatClass::Yv12 => ChromaPolicy::NV12_420,
        FrameFormatClass::Yuyv | FrameFormatClass::Uyvy => ChromaPolicy::YUYV_422,
        _ => ChromaPolicy::NONE,
    }
}

pub fn alpha_policy(format_class: FrameFormatClass) -> AlphaInfo {
    match format_class {
        FrameFormatClass::PackedColor(channels) => channels.alpha_info(),
        _ => AlphaInfo {
            has_alpha: false,
            policy: AlphaPolicy::None,
            default_alpha: 255,
        },
    }
}

pub fn validate_subsampled_roi_alignment(frame: &FrameLease, roi: FrameRoi) -> EidosResult<()> {
    let policy = chroma_policy(FrameFormatClass::from_fourcc(frame.format().code));
    if !policy.requires_roi_alignment() {
        return Ok(());
    }
    if !roi.x.is_multiple_of(policy.horizontal_factor)
        || !roi.width.is_multiple_of(policy.horizontal_factor)
        || !roi.y.is_multiple_of(policy.vertical_factor)
        || !roi.height.is_multiple_of(policy.vertical_factor)
    {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "ROI must align to chroma sample boundaries",
        });
    }
    Ok(())
}

pub fn validate_nonzero_dimensions(width: u32, height: u32) -> EidosResult<()> {
    if width == 0 || height == 0 {
        Err(EidosError::InvalidFrameDescriptor {
            reason: "frame width and height must be non-zero",
        })
    } else {
        Ok(())
    }
}

pub fn visible_payload_bytes(frame: &FrameLease) -> EidosResult<usize> {
    frame.visible_payload_bytes()
}

pub fn is_tightly_packed(frame: &FrameLease) -> EidosResult<bool> {
    frame.is_tightly_packed()
}

fn validate_eidos_semantic_layout(frame: FrameRef<'_>) -> EidosResult<()> {
    let descriptor = frame.descriptor();
    let format_class = FrameFormatClass::from_fourcc(descriptor.fourcc);
    if !format_class.is_yuv420() {
        return Ok(());
    }
    let name = match format_class {
        FrameFormatClass::Nv12 => "NV12",
        FrameFormatClass::Nv21 => "NV21",
        FrameFormatClass::I420 => "I420",
        _ => "YV12",
    };
    let layout_error = |what: &str| {
        Err(EidosError::InvalidFrameLayout {
            reason: format!("{name} {what}"),
        })
    };
    if !descriptor.width.is_multiple_of(2) || !descriptor.height.is_multiple_of(2) {
        return layout_error("dimensions must be even");
    }
    let width = descriptor.width as usize;
    let chroma_height = (descriptor.height / 2) as usize;
    // Semi-planar: one interleaved chroma plane as wide as Y in bytes;
    // planar: two half-width chroma planes.
    let (planes, chroma_width) = if matches!(
        format_class,
        FrameFormatClass::Nv12 | FrameFormatClass::Nv21
    ) {
        (2, width)
    } else {
        (3, width / 2)
    };
    if descriptor.planes.len() != planes {
        return layout_error(if planes == 2 {
            "requires exactly two planes"
        } else {
            "requires exactly three planes"
        });
    }
    if descriptor.planes[0].stride < width {
        return layout_error("Y plane stride is smaller than width");
    }
    for chroma in &descriptor.planes[1..] {
        if chroma.stride < chroma_width {
            return layout_error("chroma plane stride is smaller than its width");
        }
        let min_chroma_len = if chroma_height == 0 {
            0
        } else {
            (chroma_height - 1)
                .saturating_mul(chroma.stride)
                .saturating_add(chroma_width)
        };
        if chroma.len < min_chroma_len {
            return layout_error("chroma plane length is smaller than visible chroma rows");
        }
    }
    Ok(())
}

pub fn validate_same_dimensions(src: &FrameLease, dst: &FrameLease) -> EidosResult<()> {
    validate_same_dimensions_ref(src.frame_ref(), dst)
}

/// [`validate_same_dimensions`] with a [`FrameRef`] source.
pub fn validate_same_dimensions_ref<'b>(
    src: FrameRef<'_>,
    dst: impl Into<FrameRef<'b>>,
) -> EidosResult<()> {
    let src = src.descriptor();
    let dst = dst.into().descriptor();
    if src.width == dst.width && src.height == dst.height {
        Ok(())
    } else {
        Err(EidosError::IncompatibleFrames {
            reason: "source and destination dimensions differ",
        })
    }
}

pub fn validate_mask_dst(dst: &MaskFrame) -> EidosResult<()> {
    let descriptor = dst.as_frame().descriptor();
    if matches!(
        FrameFormatClass::from_fourcc(descriptor.fourcc),
        FrameFormatClass::Luma8
    ) {
        Ok(())
    } else {
        Err(EidosError::InvalidRasterRole {
            role: dst.role(),
            fourcc: descriptor.fourcc,
        })
    }
}

pub fn validate_mask_dst_with_context(
    dst: &MaskFrame,
    context: &OperationContext,
) -> EidosResult<()> {
    validate_mask_dst(dst).map_err(|err| map_frame_format_error(context, err))
}

pub fn frame_operation_context(operation: impl Into<String>) -> OperationContext {
    OperationContext::new("eidos-frame", operation)
}

pub fn map_frame_format_error(context: &OperationContext, err: EidosError) -> EidosError {
    match err {
        EidosError::UnsupportedFormat { fourcc } => EidosError::OperationFailed {
            context: context.label(),
            reason: format!("unsupported frame format: {fourcc}"),
        },
        EidosError::InvalidRasterRole { role, fourcc } => EidosError::OperationFailed {
            context: context.label(),
            reason: format!("invalid raster role {role:?} for format {fourcc}"),
        },
        err => err,
    }
}

pub fn validate_no_alias_if_required(src: &FrameLease, dst: &FrameLease) -> EidosResult<()> {
    validate_no_alias_if_required_ref(src.frame_ref(), dst)
}

/// [`validate_no_alias_if_required`] with a [`FrameRef`] source.
pub fn validate_no_alias_if_required_ref(src: FrameRef<'_>, dst: &FrameLease) -> EidosResult<()> {
    if src.may_alias(dst)? {
        return Err(EidosError::IncompatibleFrames {
            reason: "source and destination frames alias but this operation requires separate storage",
        });
    }
    Ok(())
}

pub fn output_alias_state(
    src: &FrameLease,
    dst: &FrameLease,
) -> EidosResult<FrameOutputAliasState> {
    if src.may_alias(dst)? {
        Ok(FrameOutputAliasState::Aliased)
    } else {
        Ok(FrameOutputAliasState::Separate)
    }
}

pub fn validate_output_alias(
    src: &FrameLease,
    dst: &FrameLease,
    policy: FrameOutputAliasPolicy,
) -> EidosResult<FrameOutputAliasState> {
    let state = output_alias_state(src, dst)?;
    if matches!(
        (policy, state),
        (
            FrameOutputAliasPolicy::Disallow,
            FrameOutputAliasState::Aliased
        )
    ) {
        return Err(EidosError::IncompatibleFrames {
            reason: "source and destination frames alias but this operation requires separate storage",
        });
    }
    Ok(state)
}
