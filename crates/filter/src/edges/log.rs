use super::*;
use crate::edges::kernels::{gaussian_to_buffer, laplacian_buffer_pixel, log_radius1_clamp_rows};
impl LaplacianOfGaussian {
    pub fn new(config: LaplacianOfGaussianConfig) -> Self {
        Self {
            config,
            blurred: Vec::new(),
            gaussian_sums: Vec::new(),
        }
    }

    pub fn config(&self) -> LaplacianOfGaussianConfig {
        self.config
    }

    pub fn scratch_capacity_pixels(&self) -> usize {
        self.blurred.capacity()
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.blurred
            .capacity()
            .saturating_add(
                self.gaussian_sums
                    .capacity()
                    .saturating_mul(std::mem::size_of::<u32>()),
            )
    }

    pub fn apply(&mut self, args: EdgeArgs<'_>) -> EidosResult<()> {
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_edge_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let rows = src.rows()?;
        let width = rows.width();
        let height = rows.len();
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if self.config.radius == 1 && self.config.border == BorderMode::Clamp {
            return log_radius1_clamp_rows(
                rows,
                &mut dst_rows,
                &mut self.blurred,
                &mut self.gaussian_sums,
            );
        }
        self.blurred.resize(width.saturating_mul(height), 0);
        gaussian_to_buffer(
            self.config.radius,
            self.config.border,
            rows,
            width,
            height,
            &mut self.blurred,
            &mut self.gaussian_sums,
        )?;
        dst_rows.for_each_row_mut(|y, mut row| {
            for x in 0..width {
                row.data()[x] = laplacian_buffer_pixel(&self.blurred, width, height, x, y);
            }
        });
        Ok(())
    }
}
