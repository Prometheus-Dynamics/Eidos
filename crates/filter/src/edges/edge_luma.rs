use super::*;
use crate::edges::kernels::{laplacian_rows, prewitt_rows, roberts_rows, scharr_rows, sobel_rows};
impl EdgeLuma {
    pub fn new(config: EdgeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> EdgeConfig {
        self.config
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
            EdgeKernel::Sobel => sobel_rows(self.config.border, src_rows, &mut dst_rows),
            EdgeKernel::Laplacian => laplacian_rows(self.config.border, src_rows, &mut dst_rows),
            EdgeKernel::Scharr => scharr_rows(self.config.border, src_rows, &mut dst_rows),
            EdgeKernel::Prewitt => prewitt_rows(self.config.border, src_rows, &mut dst_rows),
            EdgeKernel::Roberts => roberts_rows(self.config.border, src_rows, &mut dst_rows),
        }
    }
}
