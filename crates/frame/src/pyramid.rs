//! Multi-level 2x box-downscaled luma pyramids over Styx `FrameLease`s (A10).

#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{
    EidosError, EidosResult, FourCc, FrameLease, FrameLeaseCompat, FrameMutability, FrameRef,
    MediaFormat, Resolution, allocate_host_frame, box2_row,
};

/// A sequence of downscaled pyramid levels (1-based indexing: level 1 is half
/// resolution of the source frame, level 2 is quarter resolution, and so on).
#[derive(Clone, Debug, Default)]
pub struct FrameLevels {
    levels: Vec<FrameLease>,
}

impl FrameLevels {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_levels(levels: Vec<FrameLease>) -> Self {
        Self { levels }
    }

    /// Returns the 1-based pyramid level (`level == 1` is index 0; `level == 0`
    /// returns `None`).
    pub fn level(&self, level: u8) -> Option<&FrameLease> {
        let index = usize::from(level).checked_sub(1)?;
        self.levels.get(index)
    }

    pub fn push(&mut self, frame: FrameLease) {
        self.levels.push(frame);
    }

    pub fn len(&self) -> usize {
        self.levels.len()
    }

    pub fn is_empty(&self) -> bool {
        self.levels.is_empty()
    }

    pub fn as_slice(&self) -> &[FrameLease] {
        &self.levels
    }

    pub fn clear(&mut self) {
        self.levels.clear();
    }
}

/// Downscales `src`'s luma plane 2x using a 2x2 box average into a newly
/// allocated host-backed `GREY` frame with `stride_align` row alignment.
pub fn box_downscale_luma(src: &FrameLease, stride_align: usize) -> EidosResult<FrameLease> {
    box_downscale_luma_ref(src.frame_ref(), stride_align)
}

/// [`box_downscale_luma`] from a [`FrameRef`] (a frame of any pool).
pub fn box_downscale_luma_ref(src: FrameRef<'_>, stride_align: usize) -> EidosResult<FrameLease> {
    if !src.has_luma_plane() {
        return Err(EidosError::UnsupportedFormat {
            fourcc: src.format().code,
        });
    }
    let src_fmt = *src.format();
    let dst_w = src_fmt.resolution.width.get() / 2;
    let dst_h = src_fmt.resolution.height.get() / 2;
    let dst_res = Resolution::new(dst_w, dst_h).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "source frame is too small to downscale 2x",
    })?;
    let dst_fmt = MediaFormat::new(FourCc::GREY, dst_res, src_fmt.color, src_fmt.range);
    let align = (stride_align > 1).then_some(stride_align);
    let mut dst = allocate_host_frame(dst_fmt, src.timestamp_ns(), align, None)?;
    box_downscale_luma_into_ref(src, &mut dst)?;
    Ok(dst)
}

/// Downscales `src`'s luma plane 2x using a 2x2 box average into pre-allocated
/// `dst` without allocating.
pub fn box_downscale_luma_into(src: &FrameLease, dst: &mut FrameLease) -> EidosResult<()> {
    box_downscale_luma_into_ref(src.frame_ref(), dst)
}

/// [`box_downscale_luma_into`] from a [`FrameRef`] (a frame of any pool).
pub fn box_downscale_luma_into_ref(src: FrameRef<'_>, dst: &mut FrameLease) -> EidosResult<()> {
    if !src.has_luma_plane() {
        return Err(EidosError::UnsupportedFormat {
            fourcc: src.format().code,
        });
    }
    if !dst.has_luma_plane() {
        return Err(EidosError::UnsupportedFormat {
            fourcc: dst.format().code,
        });
    }
    let src_rows = src.luma_rows()?;
    let dst_w = src_rows.row_bytes() / 2;
    let dst_h = src_rows.len() / 2;
    if dst_w == 0 || dst_h == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "source frame is too small to downscale 2x",
        });
    }
    let dst_shape = dst.plane_shape(0)?;
    if dst_shape.row_bytes != dst_w || dst_shape.height != dst_h {
        return Err(EidosError::IncompatibleFrames {
            reason: "downscale destination dimensions do not match half of source",
        });
    }
    let mut entry = *dst.entry();
    entry.timestamp_ns = src.timestamp_ns();
    dst.set_entry(entry)
        .map_err(|_| EidosError::FrameNotWritable {
            mutability: FrameMutability::ReadOnly,
        })?;
    let mut dst_rows = dst.visible_rows_mut(0)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut out| {
        if result.is_err() {
            return;
        }
        let (Some(top), Some(bottom)) = (src_rows.row(y * 2), src_rows.row(y * 2 + 1)) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "downscale source row is outside plane bounds",
            });
            return;
        };
        box2_row(top.data(), bottom.data(), out.data(), dst_w);
    });
    result
}

/// Builds `levels` sequential 2x box-downscaled luma levels starting from `src`.
pub fn build_box_pyramid(
    src: &FrameLease,
    levels: u8,
    stride_align: usize,
) -> EidosResult<FrameLevels> {
    let mut out = FrameLevels::with_levels(Vec::with_capacity(usize::from(levels)));
    if levels == 0 {
        return Ok(out);
    }
    let first = box_downscale_luma(src, stride_align)?;
    out.push(first);
    for _ in 1..levels {
        let prev = out
            .as_slice()
            .last()
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "pyramid previous level missing",
            })?;
        let next = box_downscale_luma(prev, stride_align)?;
        out.push(next);
    }
    Ok(out)
}
