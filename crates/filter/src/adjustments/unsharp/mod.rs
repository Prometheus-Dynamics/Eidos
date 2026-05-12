use super::*;
use crate::adjustments::baseline::{blend_gaussian_3x3_clamp_in_place, gaussian_blur_into_scratch};
use std::sync::OnceLock;

impl UnsharpMask {
    pub fn new(config: UnsharpMaskConfig) -> Self {
        Self {
            config,
            blurred: Vec::new(),
            kernel: Vec::new(),
            horizontal_sums: Vec::new(),
            blend_table: Vec::new(),
            blend_table_amount: None,
        }
    }

    pub fn config(&self) -> UnsharpMaskConfig {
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
        let amount = self.config.amount.max(0.0);
        if self.config.radius == 1
            && self.config.border == crate::BorderMode::Clamp
            && amount == 0.75
        {
            blend_gaussian_3x3_clamp_in_place(
                args.frame,
                &mut self.horizontal_sums,
                unsharp_075_table(),
            )?;
            return Ok(());
        }
        if self.blend_table_amount != Some(amount) {
            build_unsharp_vec_table(amount, &mut self.blend_table);
            self.blend_table_amount = Some(amount);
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

fn unsharp_075_table() -> &'static [u8; 256 * 256] {
    static TABLE: OnceLock<[u8; 256 * 256]> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = [0; 256 * 256];
        build_unsharp_array_table(0.75, &mut table);
        table
    })
}

fn build_unsharp_vec_table(amount: f32, table: &mut Vec<u8>) {
    if table.len() != 256 * 256 {
        table.resize(256 * 256, 0);
    }
    for original in 0..=255usize {
        for blurred in 0..=255usize {
            table[(original << 8) | blurred] = (original as f32
                + (original as f32 - blurred as f32) * amount)
                .round()
                .clamp(0.0, 255.0) as u8;
        }
    }
}

fn build_unsharp_array_table(amount: f32, table: &mut [u8; 256 * 256]) {
    for original in 0..=255usize {
        for blurred in 0..=255usize {
            table[(original << 8) | blurred] = (original as f32
                + (original as f32 - blurred as f32) * amount)
                .round()
                .clamp(0.0, 255.0) as u8;
        }
    }
}
