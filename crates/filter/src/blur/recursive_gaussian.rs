use super::recursive_gaussian_vector::{round_row, round_row_scalar, smooth_columns};
use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl RecursiveGaussianBlur {
    pub fn new(config: RecursiveGaussianConfig) -> Self {
        Self {
            config,
            temp: Vec::new(),
            row_f32: Vec::new(),
            luma_row: Vec::new(),
        }
    }

    pub fn config(&self) -> RecursiveGaussianConfig {
        self.config
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.temp
            .capacity()
            .saturating_add(self.row_f32.capacity())
            .saturating_mul(core::mem::size_of::<f32>())
            .saturating_add(self.luma_row.capacity())
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn apply(&mut self, args: FrameToFrameArgs<'_>) -> EidosResult<()> {
        if !(self.config.sigma.is_finite() && self.config.sigma > 0.0) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "recursive Gaussian sigma must be finite and positive",
            });
        }
        if self.config.border != BorderMode::Clamp {
            return Err(EidosError::UnsupportedFormat {
                fourcc: args.src.descriptor().fourcc,
            });
        }
        validate_same_dimensions_ref(args.src, args.dst.as_frame())?;
        validate_luma_dst(args.dst)?;
        validate_no_alias_if_required_ref(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let src = luma_source_ref(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        let width = src_rows.width();
        let height = src_rows.len();
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if dst_rows.len() != height || dst_rows.row_bytes() != width {
            return Err(EidosError::IncompatibleFrames {
                reason: "recursive Gaussian source and destination luma shapes differ",
            });
        }

        let len = width.saturating_mul(height);
        self.temp.resize(len, 0.0);
        self.row_f32.resize(width, 0.0);
        self.luma_row.resize(width, 0);
        let alpha = recursive_gaussian_alpha(self.config.sigma);

        for y in 0..height {
            let row = src_rows.row(y)?;
            row.copy_luma_to(&mut self.luma_row)?;
            for (dst, src) in self.row_f32.iter_mut().zip(self.luma_row.iter()) {
                *dst = f32::from(*src);
            }
            recursive_smooth_line(&mut self.row_f32, alpha);
            let start = y * width;
            self.temp[start..start + width].copy_from_slice(&self.row_f32);
        }

        smooth_columns(&mut self.temp, width, height, alpha);
        dst_rows.for_each_row_mut(|y, mut dst_row| {
            let dst_data = &mut dst_row.data()[..width];
            let start = y * width;
            let src = &self.temp[start..start + width];
            match round_row(src, dst_data) {
                Some((covered, backend)) => {
                    crate::backend::note_vector_row(backend, width, covered);
                    round_row_scalar(src, dst_data, covered);
                }
                None => {
                    round_row_scalar(src, dst_data, 0);
                    eidos_frame::backend_tally::note(CvBackendKind::ScalarSpecialized, width);
                }
            }
        });
        Ok(())
    }
}

#[inline(always)]
fn recursive_gaussian_alpha(sigma: f32) -> f32 {
    1.0 - (-core::f32::consts::SQRT_2 / sigma.max(0.001)).exp()
}

fn recursive_smooth_line(line: &mut [f32], alpha: f32) {
    if line.len() <= 1 {
        return;
    }
    for index in 1..line.len() {
        line[index] = line[index - 1] + alpha * (line[index] - line[index - 1]);
    }
    for index in (0..line.len() - 1).rev() {
        line[index] = line[index + 1] + alpha * (line[index] - line[index + 1]);
    }
}
