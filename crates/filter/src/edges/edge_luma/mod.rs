use super::*;
use crate::edges::baseline::{
    laplacian_packed_luma_ring_clamp_rows, laplacian_rows, prewitt_packed_luma_ring_clamp_rows,
    prewitt_rows, roberts_rows, scharr_packed_luma_ring_clamp_rows, scharr_rows,
    sobel_packed_luma_ring_clamp_rows, sobel_rows,
};
impl EdgeLuma {
    pub fn new(config: EdgeConfig) -> Self {
        Self {
            config,
            luma_scratch: Vec::new(),
        }
    }

    pub fn config(&self) -> EdgeConfig {
        self.config
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.luma_scratch.capacity()
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn apply(&mut self, args: EdgeArgs<'_>) -> EidosResult<()> {
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_edge_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if src_rows.len() != dst_rows.len() || src_rows.width() != dst_rows.row_bytes() {
            return Err(EidosError::IncompatibleFrames {
                reason: "Sobel source luma shape and destination edge shape differ",
            });
        }
        match self.config.kernel {
            EdgeKernel::Sobel => {
                if self.config.border == BorderMode::Clamp
                    && matches!(src_rows.kind(), LumaSourceKind::PackedColor(_))
                {
                    sobel_packed_luma_ring_clamp_rows(
                        src_rows,
                        &mut dst_rows,
                        &mut self.luma_scratch,
                    )
                } else {
                    sobel_rows(self.config.border, src_rows, &mut dst_rows)
                }
            }
            EdgeKernel::Laplacian => {
                if self.config.border == BorderMode::Clamp
                    && matches!(src_rows.kind(), LumaSourceKind::PackedColor(_))
                {
                    laplacian_packed_luma_ring_clamp_rows(
                        src_rows,
                        &mut dst_rows,
                        &mut self.luma_scratch,
                    )
                } else {
                    laplacian_rows(self.config.border, src_rows, &mut dst_rows)
                }
            }
            EdgeKernel::Scharr => {
                if self.config.border == BorderMode::Clamp
                    && matches!(src_rows.kind(), LumaSourceKind::PackedColor(_))
                {
                    scharr_packed_luma_ring_clamp_rows(
                        src_rows,
                        &mut dst_rows,
                        &mut self.luma_scratch,
                    )
                } else {
                    scharr_rows(self.config.border, src_rows, &mut dst_rows)
                }
            }
            EdgeKernel::Prewitt => {
                if self.config.border == BorderMode::Clamp
                    && matches!(src_rows.kind(), LumaSourceKind::PackedColor(_))
                {
                    prewitt_packed_luma_ring_clamp_rows(
                        src_rows,
                        &mut dst_rows,
                        &mut self.luma_scratch,
                    )
                } else {
                    prewitt_rows(self.config.border, src_rows, &mut dst_rows)
                }
            }
            EdgeKernel::Roberts => roberts_rows(self.config.border, src_rows, &mut dst_rows),
        }
    }
}
