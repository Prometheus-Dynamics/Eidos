use super::*;
use crate::edges::kernels::{gradient_output_luma_buffer_clamp_rows, gradient_output_rows};
impl GradientOutput {
    pub fn new(config: EdgeConfig) -> Self {
        Self {
            config,
            orientation_values: Vec::new(),
            luma_scratch: Vec::new(),
        }
    }

    pub fn config(&self) -> EdgeConfig {
        self.config
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.orientation_values
            .capacity()
            .saturating_add(self.luma_scratch.capacity())
    }

    pub fn apply(&mut self, args: GradientOutputArgs<'_>) -> EidosResult<()> {
        validate_same_dimensions(args.src, args.magnitude.as_frame())?;
        validate_edge_dst(args.magnitude)?;
        validate_no_alias_if_required(args.src, args.magnitude.as_frame())?;
        validate_writable(args.magnitude.as_frame_mut())?;
        if let Some(orientation) = args.orientation.as_ref() {
            validate_same_dimensions(args.src, orientation.as_frame())?;
            validate_luma_dst(orientation)?;
            validate_no_alias_if_required(args.src, orientation.as_frame())?;
            validate_no_alias_if_required(args.magnitude.as_frame(), orientation.as_frame())?;
        }

        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        let mut magnitude_rows = args.magnitude.as_frame_mut().visible_rows_mut(0)?;
        if src_rows.len() != magnitude_rows.len() || src_rows.width() != magnitude_rows.row_bytes()
        {
            return Err(EidosError::IncompatibleFrames {
                reason: "gradient source luma shape and magnitude shape differ",
            });
        }
        match args.orientation {
            Some(orientation) => {
                validate_writable(orientation.as_frame_mut())?;
                let mut orientation_rows = orientation.as_frame_mut().visible_rows_mut(0)?;
                if src_rows.len() != orientation_rows.len()
                    || src_rows.width() != orientation_rows.row_bytes()
                {
                    return Err(EidosError::IncompatibleFrames {
                        reason: "gradient source luma shape and orientation shape differ",
                    });
                }
                if self.config.kernel == EdgeKernel::Sobel
                    && self.config.border == BorderMode::Clamp
                    && matches!(src_rows.kind(), LumaSourceKind::PackedColor(_))
                {
                    materialize_luma_rows(src_rows, &mut self.luma_scratch)?;
                    self.orientation_values
                        .resize(src_rows.width().saturating_mul(src_rows.len()), 0);
                    gradient_output_luma_buffer_clamp_rows(
                        &self.luma_scratch,
                        src_rows.width(),
                        src_rows.len(),
                        &mut magnitude_rows,
                        Some(&mut orientation_rows),
                        &mut self.orientation_values,
                    )
                } else {
                    gradient_output_rows(
                        self.config,
                        src_rows,
                        &mut magnitude_rows,
                        Some(&mut orientation_rows),
                        &mut self.orientation_values,
                    )
                }
            }
            None => gradient_output_rows(
                self.config,
                src_rows,
                &mut magnitude_rows,
                None,
                &mut self.orientation_values,
            ),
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
