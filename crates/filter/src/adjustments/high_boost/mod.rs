use super::*;
use crate::adjustments::baseline::{blend_gaussian_3x3_clamp_in_place, gaussian_blur_into_scratch};
use std::sync::OnceLock;

impl HighBoostSharpen {
    pub fn new(config: HighBoostConfig) -> Self {
        Self {
            config,
            blurred: Vec::new(),
            kernel: Vec::new(),
            horizontal_sums: Vec::new(),
            blend_table: Vec::new(),
            blend_table_boost: None,
        }
    }

    pub fn config(&self) -> HighBoostConfig {
        self.config
    }

    pub fn scratch_capacity_pixels(&self) -> usize {
        self.blurred.capacity()
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.blurred
            .capacity()
            .saturating_add(self.kernel.capacity() * std::mem::size_of::<u32>())
            .saturating_add(self.horizontal_sums.capacity() * std::mem::size_of::<u16>())
            .saturating_add(self.blend_table.capacity())
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        validate_luma_dst(args.frame)?;
        validate_writable(args.frame.as_frame_mut())?;
        if !self.config.boost.is_finite() || self.config.boost < 1.0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "high-boost factor must be finite and at least 1.0",
            });
        }
        let boost = self.config.boost;
        let blur_weight = boost - 1.0;
        if self.config.radius == 1
            && self.config.border == crate::BorderMode::Clamp
            && boost == 1.5
        {
            blend_gaussian_3x3_clamp_in_place(
                args.frame,
                &mut self.horizontal_sums,
                high_boost_15_table(),
            )?;
            return Ok(());
        }
        if self.blend_table_boost != Some(boost) {
            build_high_boost_vec_table(boost, blur_weight, &mut self.blend_table);
            self.blend_table_boost = Some(boost);
        }
        if self.config.radius == 1 && self.config.border == crate::BorderMode::Clamp {
            blend_gaussian_3x3_clamp_in_place(
                args.frame,
                &mut self.horizontal_sums,
                &self.blend_table,
            )?;
            return Ok(());
        }
        let width = gaussian_blur_into_scratch(
            args.frame,
            self.config.radius,
            self.config.border,
            &mut self.blurred,
            &mut self.kernel,
        )?;
        let mut dst_rows = args.frame.as_frame_mut().visible_rows_mut(0)?;
        dst_rows.for_each_row_mut(|y, mut row| {
            for x in 0..width {
                let original = row.data()[x] as usize;
                let blurred = self.blurred[y * width + x] as usize;
                row.data()[x] = self.blend_table[(original << 8) | blurred];
            }
        });
        Ok(())
    }
}

fn high_boost_15_table() -> &'static [u8; 256 * 256] {
    static TABLE: OnceLock<[u8; 256 * 256]> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = [0; 256 * 256];
        build_high_boost_array_table(1.5, 0.5, &mut table);
        table
    })
}

fn build_high_boost_vec_table(boost: f32, blur_weight: f32, table: &mut Vec<u8>) {
    if table.len() != 256 * 256 {
        table.resize(256 * 256, 0);
    }
    for original in 0..=255usize {
        for blurred in 0..=255usize {
            table[(original << 8) | blurred] = (original as f32 * boost
                - blurred as f32 * blur_weight)
                .round()
                .clamp(0.0, 255.0) as u8;
        }
    }
}

fn build_high_boost_array_table(boost: f32, blur_weight: f32, table: &mut [u8; 256 * 256]) {
    for original in 0..=255usize {
        for blurred in 0..=255usize {
            table[(original << 8) | blurred] = (original as f32 * boost
                - blurred as f32 * blur_weight)
                .round()
                .clamp(0.0, 255.0) as u8;
        }
    }
}
