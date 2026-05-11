use super::*;
use crate::edges::kernels::{
    laplacian_packed_luma_ring_clamp_rows, laplacian_rows, prewitt_luma_buffer_clamp_rows,
    prewitt_rows, roberts_rows, scharr_luma_buffer_clamp_rows, scharr_rows,
    sobel_luma_buffer_clamp_rows, sobel_rows,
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
                    materialize_luma_rows(src_rows, &mut self.luma_scratch)?;
                    sobel_luma_buffer_clamp_rows(
                        &self.luma_scratch,
                        src_rows.width(),
                        src_rows.len(),
                        &mut dst_rows,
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
                    materialize_luma_rows(src_rows, &mut self.luma_scratch)?;
                    scharr_luma_buffer_clamp_rows(
                        &self.luma_scratch,
                        src_rows.width(),
                        src_rows.len(),
                        &mut dst_rows,
                    )
                } else {
                    scharr_rows(self.config.border, src_rows, &mut dst_rows)
                }
            }
            EdgeKernel::Prewitt => {
                if self.config.border == BorderMode::Clamp
                    && matches!(src_rows.kind(), LumaSourceKind::PackedColor(_))
                {
                    materialize_luma_rows(src_rows, &mut self.luma_scratch)?;
                    prewitt_luma_buffer_clamp_rows(
                        &self.luma_scratch,
                        src_rows.width(),
                        src_rows.len(),
                        &mut dst_rows,
                    )
                } else {
                    prewitt_rows(self.config.border, src_rows, &mut dst_rows)
                }
            }
            EdgeKernel::Roberts => roberts_rows(self.config.border, src_rows, &mut dst_rows),
        }
    }
}

fn materialize_luma_rows(src: LumaRows<'_>, scratch: &mut Vec<u8>) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    scratch.resize(width.saturating_mul(height), 0);
    for y in 0..height {
        let row = src.row(y)?;
        let out = &mut scratch[y * width..(y + 1) * width];
        match row.kind() {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => {
                out.copy_from_slice(&row.data()[..width]);
            }
            LumaSourceKind::Yuyv => {
                for (dst, pixel) in out.iter_mut().zip(row.data().chunks_exact(2)) {
                    *dst = pixel[0];
                }
            }
            LumaSourceKind::PackedColor(channels) => {
                let bpp = channels.bytes_per_pixel();
                for (dst, pixel) in out.iter_mut().zip(row.data().chunks_exact(bpp)) {
                    *dst = packed_luma(pixel, channels);
                }
            }
        }
    }
    Ok(())
}
