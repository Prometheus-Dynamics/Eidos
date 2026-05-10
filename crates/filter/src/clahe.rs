use crate::validation::validate_luma_dst;
use crate::{Clahe, ClaheConfig, EidosResult, LumaInPlaceArgs};
use eidos_core::EidosError;
use eidos_frame::validate_writable;

impl Clahe {
    pub fn new(config: ClaheConfig) -> Self {
        Self {
            config,
            histogram: [0; 256],
            table: [0; 256],
        }
    }

    pub fn config(&self) -> ClaheConfig {
        self.config
    }

    pub fn histogram(&self) -> &[u32; 256] {
        &self.histogram
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        validate_luma_dst(args.frame)?;
        validate_writable(args.frame.as_frame_mut())?;
        let shape = args.frame.as_frame().plane_shape(0)?;
        let width = shape.width;
        let height = shape.height;
        let tile_width = self.config.tile_width.max(1) as usize;
        let tile_height = self.config.tile_height.max(1) as usize;
        let tiles_x = width.div_ceil(tile_width);
        let tiles_y = height.div_ceil(tile_height);
        let mut planes = args.frame.as_frame_mut().planes_mut();
        let Some(mut plane) = planes.pop() else {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "CLAHE frame has no luma plane",
            });
        };
        let stride = plane.stride();
        let data = plane.data();

        for tile_y in 0..tiles_y {
            for tile_x in 0..tiles_x {
                let x0 = tile_x * tile_width;
                let y0 = tile_y * tile_height;
                let x1 = x0.saturating_add(tile_width).min(width);
                let y1 = y0.saturating_add(tile_height).min(height);
                build_tile_histogram(&data[..], stride, x0, y0, x1, y1, &mut self.histogram)?;
                clip_histogram(&mut self.histogram, self.config.clip_limit);
                build_equalize_table(&self.histogram, &mut self.table);
                apply_tile_table(data, stride, x0, y0, x1, y1, &self.table)?;
            }
        }
        Ok(())
    }
}

fn build_tile_histogram(
    data: &[u8],
    stride: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    histogram: &mut [u32; 256],
) -> EidosResult<()> {
    histogram.fill(0);
    for y in y0..y1 {
        let row_start = y * stride;
        let row =
            data.get(row_start..row_start + stride)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "CLAHE tile source row is outside frame data",
                })?;
        for value in &row[x0..x1] {
            histogram[*value as usize] = histogram[*value as usize].saturating_add(1);
        }
    }
    Ok(())
}

fn clip_histogram(histogram: &mut [u32; 256], clip_limit: u32) {
    if clip_limit == 0 {
        return;
    }
    let mut excess = 0u32;
    for count in histogram.iter_mut() {
        if *count > clip_limit {
            excess = excess.saturating_add(*count - clip_limit);
            *count = clip_limit;
        }
    }
    let add_each = excess / 256;
    let mut remainder = excess % 256;
    for count in histogram.iter_mut() {
        *count = count.saturating_add(add_each);
        if remainder > 0 {
            *count = count.saturating_add(1);
            remainder -= 1;
        }
    }
}

fn build_equalize_table(histogram: &[u32; 256], table: &mut [u8; 256]) {
    let total: u32 = histogram.iter().sum();
    if total == 0 {
        table.fill(0);
        return;
    }
    let cdf_min = histogram
        .iter()
        .copied()
        .find(|count| *count != 0)
        .unwrap_or(0);
    if cdf_min == total {
        for (i, value) in table.iter_mut().enumerate() {
            *value = i as u8;
        }
        return;
    }
    let mut cdf = 0u32;
    for (i, count) in histogram.iter().enumerate() {
        cdf += *count;
        let value = ((cdf.saturating_sub(cdf_min)) as f32 / (total - cdf_min) as f32) * 255.0;
        table[i] = value.round().clamp(0.0, 255.0) as u8;
    }
}

fn apply_tile_table(
    data: &mut [u8],
    stride: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    table: &[u8; 256],
) -> EidosResult<()> {
    for y in y0..y1 {
        let row_start = y * stride;
        let row = data.get_mut(row_start..row_start + stride).ok_or(
            EidosError::InvalidFrameDescriptor {
                reason: "CLAHE tile destination row is outside frame data",
            },
        )?;
        for value in &mut row[x0..x1] {
            *value = table[*value as usize];
        }
    }
    Ok(())
}
