use super::grid::{
    GridSource, MAX_GRID_CELLS, otsu_dark_level, payload_bytes_above, sample_full_grid_mean3x3,
};
use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl BitGridSampler {
    pub fn new(config: BitGridSamplerConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> BitGridSamplerConfig {
        self.config
    }

    pub fn apply(&mut self, args: BitGridSamplerArgs<'_>) -> EidosResult<BitGrid> {
        let packed = self.sample_packed_bytes(args)?;
        Ok(BitGrid::from_packed_bytes(self.config.marker_size, &packed))
    }

    #[inline(never)]
    pub fn sample_packed_bytes(&mut self, args: BitGridSamplerArgs<'_>) -> EidosResult<[u8; 7]> {
        let source = luma_source_ref(args.frame, LumaPolicy::PreferNative)?;
        let rows = source.rows()?;
        let marker_size = self.config.marker_size as usize;
        let border_bits = self.config.border_bits as usize;
        let sample_size = marker_size + border_bits * 2;
        let quad = sample_quad_from_aruco(args.quad);
        if self.config.sample_mode == BitGridSampleMode::Mean3x3Otsu {
            let mut grid = [0u8; MAX_GRID_CELLS];
            let count = sample_full_grid_mean3x3(
                &GridSource::from_frame(args.frame)?,
                args.quad,
                sample_size,
                &mut grid,
            )?;
            let dark_level = match otsu_dark_level(&grid[..count]) {
                Some(level) => i16::from(level),
                None => i16::from(self.config.threshold) - 1,
            };
            return Ok(payload_bytes_above(
                &grid[..count],
                sample_size,
                border_bits,
                marker_size,
                dark_level,
            ));
        }
        if self.config.sample_mode == BitGridSampleMode::Mean3x3BestHamming
            || self.config.sample_mode == BitGridSampleMode::Mean3x3MinMax
            || self.config.sample_mode == BitGridSampleMode::Mean3x3ThresholdSweep5
            || self.config.sample_mode == BitGridSampleMode::Mean3x3ThresholdSweep7
            || self.config.sample_mode == BitGridSampleMode::Mean3x3BestHammingPerspective
        {
            return self.sample_packed_bytes_adaptive_otsu(
                &rows,
                quad,
                marker_size,
                border_bits,
                sample_size,
            );
        }
        if self.config.sample_mode == BitGridSampleMode::Mean3x3BorderAdaptive {
            return self.sample_packed_bytes_border_adaptive(
                &rows,
                quad,
                marker_size,
                border_bits,
                sample_size,
            );
        }
        if self.config.sample_mode == BitGridSampleMode::Mean3x3BorderSweep3 {
            let mut payload = [0u8; 49];
            let (payload_count, threshold) = self.sample_payload_and_border_threshold(
                &rows,
                quad,
                border_bits,
                sample_size,
                &mut payload,
            )?;
            return Ok(pack_values_with_threshold(
                &payload[..payload_count],
                threshold,
            ));
        }
        let mut packed = [0u8; 7];
        let inv_sample_size = 1.0 / sample_size as f32;
        for y in 0..marker_size {
            let sample_y = y + border_bits;
            let v = (sample_y as f32 + 0.5) * inv_sample_size;
            for x in 0..marker_size {
                let index = y * marker_size + x;
                let sample_x = x + border_bits;
                let u = (sample_x as f32 + 0.5) * inv_sample_size;
                let sample = sample_quad_point(quad, u, v);
                let sx = sample.x.round() as i32;
                let sy = sample.y.round() as i32;
                if self.sample_cell(&rows, sx, sy)? >= self.config.threshold {
                    packed[index / 8] |= 1 << (7 - (index % 8));
                }
            }
        }
        Ok(packed)
    }

    fn sample_packed_bytes_adaptive_otsu(
        &mut self,
        rows: &LumaRows<'_>,
        quad: SampleQuad,
        marker_size: usize,
        border_bits: usize,
        sample_size: usize,
    ) -> EidosResult<[u8; 7]> {
        let mut values = [0u8; 49];
        let mut count = 0usize;
        let inv_sample_size = 1.0 / sample_size as f32;
        for y in 0..marker_size {
            let sample_y = y + border_bits;
            let v = (sample_y as f32 + 0.5) * inv_sample_size;
            for x in 0..marker_size {
                let sample_x = x + border_bits;
                let u = (sample_x as f32 + 0.5) * inv_sample_size;
                let sample = sample_quad_point(quad, u, v);
                values[count] =
                    self.sample_cell(rows, sample.x.round() as i32, sample.y.round() as i32)?;
                count += 1;
            }
        }
        let threshold = otsu_threshold(&values[..count]).unwrap_or(self.config.threshold);
        let mut packed = [0u8; 7];
        for (index, value) in values[..count].iter().enumerate() {
            if *value >= threshold {
                packed[index / 8] |= 1 << (7 - (index % 8));
            }
        }
        Ok(packed)
    }

    fn sample_cell(&self, rows: &LumaRows<'_>, sx: i32, sy: i32) -> EidosResult<u8> {
        match self.config.sample_mode {
            BitGridSampleMode::Point => {
                sample_luma(BorderMode::Clamp, rows, rows.width(), rows.len(), sx, sy)
            }
            BitGridSampleMode::Cross5Mean => {
                let offsets = [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)];
                let mut sum = 0u16;
                for (dx, dy) in offsets {
                    sum += u16::from(sample_luma(
                        BorderMode::Clamp,
                        rows,
                        rows.width(),
                        rows.len(),
                        sx.saturating_add(dx),
                        sy.saturating_add(dy),
                    )?);
                }
                Ok(((sum + 2) / 5) as u8)
            }
            BitGridSampleMode::Mean3x3
            | BitGridSampleMode::Mean3x3Otsu
            | BitGridSampleMode::Mean3x3BorderAdaptive
            | BitGridSampleMode::Mean3x3BorderSweep3
            | BitGridSampleMode::Mean3x3MinMax
            | BitGridSampleMode::Mean3x3ThresholdSweep5
            | BitGridSampleMode::Mean3x3ThresholdSweep7
            | BitGridSampleMode::Mean3x3BestHammingPerspective
            | BitGridSampleMode::Mean3x3BestHamming => {
                let mut sum = 0u16;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        sum += u16::from(sample_luma(
                            BorderMode::Clamp,
                            rows,
                            rows.width(),
                            rows.len(),
                            sx.saturating_add(dx),
                            sy.saturating_add(dy),
                        )?);
                    }
                }
                Ok(((sum + 4) / 9) as u8)
            }
        }
    }

    fn sample_packed_bytes_border_adaptive(
        &mut self,
        rows: &LumaRows<'_>,
        quad: SampleQuad,
        _marker_size: usize,
        border_bits: usize,
        sample_size: usize,
    ) -> EidosResult<[u8; 7]> {
        let mut payload = [0u8; 49];
        let (payload_count, threshold) = self.sample_payload_and_border_threshold(
            rows,
            quad,
            border_bits,
            sample_size,
            &mut payload,
        )?;
        Ok(pack_values_with_threshold(
            &payload[..payload_count],
            threshold,
        ))
    }

    fn sample_payload_and_border_threshold(
        &self,
        rows: &LumaRows<'_>,
        quad: SampleQuad,
        border_bits: usize,
        sample_size: usize,
        payload: &mut [u8; 49],
    ) -> EidosResult<(usize, u8)> {
        let mut payload_count = 0usize;
        let mut border_sum = 0u32;
        let mut border_count = 0u32;
        let inv_sample_size = 1.0 / sample_size as f32;
        for gy in 0..sample_size {
            let v = (gy as f32 + 0.5) * inv_sample_size;
            for gx in 0..sample_size {
                let u = (gx as f32 + 0.5) * inv_sample_size;
                let sample = sample_quad_point(quad, u, v);
                let value =
                    self.sample_cell(rows, sample.x.round() as i32, sample.y.round() as i32)?;
                let is_border = gx < border_bits
                    || gy < border_bits
                    || gx >= sample_size.saturating_sub(border_bits)
                    || gy >= sample_size.saturating_sub(border_bits);
                if is_border {
                    border_sum += u32::from(value);
                    border_count += 1;
                } else {
                    payload[payload_count] = value;
                    payload_count += 1;
                }
            }
        }
        let dark = border_sum
            .checked_div(border_count)
            .unwrap_or(u32::from(self.config.threshold));
        let mut sorted = [0u8; 49];
        sorted[..payload_count].copy_from_slice(&payload[..payload_count]);
        sorted[..payload_count].sort_unstable();
        let bright_start = payload_count.saturating_mul(3) / 4;
        let bright_slice = &sorted[bright_start..payload_count];
        let bright = if bright_slice.is_empty() {
            u32::from(self.config.threshold)
        } else {
            bright_slice
                .iter()
                .map(|value| u32::from(*value))
                .sum::<u32>()
                / bright_slice.len() as u32
        };
        let threshold = ((dark + bright) / 2).clamp(0, 255) as u8;
        Ok((payload_count, threshold))
    }

    pub(crate) fn sample_payload_values_from_rows(
        &self,
        rows: &LumaRows<'_>,
        quad_arg: &ArucoQuad,
        values: &mut [u8; 49],
    ) -> EidosResult<usize> {
        if matches!(
            self.config.sample_mode,
            BitGridSampleMode::Mean3x3
                | BitGridSampleMode::Mean3x3Otsu
                | BitGridSampleMode::Mean3x3BorderAdaptive
                | BitGridSampleMode::Mean3x3BorderSweep3
                | BitGridSampleMode::Mean3x3MinMax
                | BitGridSampleMode::Mean3x3ThresholdSweep5
                | BitGridSampleMode::Mean3x3ThresholdSweep7
                | BitGridSampleMode::Mean3x3BestHammingPerspective
                | BitGridSampleMode::Mean3x3BestHamming
        ) && let Some(data) = rows.contiguous_data()
            && rows.width() > 0
            && !rows.is_empty()
        {
            if self.config.sample_mode == BitGridSampleMode::Mean3x3BestHammingPerspective {
                return self.sample_payload_values_mean3x3_perspective_contiguous(
                    data,
                    rows.width(),
                    rows.len(),
                    quad_arg,
                    values,
                );
            }
            return self.sample_payload_values_mean3x3_contiguous(
                data,
                rows.width(),
                rows.len(),
                quad_arg,
                values,
            );
        }
        let marker_size = self.config.marker_size as usize;
        let border_bits = self.config.border_bits as usize;
        let sample_size = marker_size + border_bits * 2;
        let quad = sample_quad_from_aruco(quad_arg);
        // The perspective mode places its cells by the perspective map on a
        // strided frame as on a tight one (bilinear when the map degenerates).
        let map = if self.config.sample_mode == BitGridSampleMode::Mean3x3BestHammingPerspective {
            PerspectiveQuadMap::from_quad(quad)
        } else {
            None
        };
        let mut count = 0usize;
        let inv_sample_size = 1.0 / sample_size as f32;
        for y in 0..marker_size {
            let sample_y = y + border_bits;
            let v = (sample_y as f32 + 0.5) * inv_sample_size;
            for x in 0..marker_size {
                let sample_x = x + border_bits;
                let u = (sample_x as f32 + 0.5) * inv_sample_size;
                let sample = match &map {
                    Some(map) => map.sample(u, v),
                    None => sample_quad_point(quad, u, v),
                };
                values[count] =
                    self.sample_cell(rows, sample.x.round() as i32, sample.y.round() as i32)?;
                count += 1;
            }
        }
        Ok(count)
    }

    pub(crate) fn sample_payload_values_mean3x3_perspective_contiguous(
        &self,
        data: &[u8],
        width: usize,
        height: usize,
        aruco_quad: &ArucoQuad,
        values: &mut [u8; 49],
    ) -> EidosResult<usize> {
        let marker_size = self.config.marker_size as usize;
        let border_bits = self.config.border_bits as usize;
        let sample_size = marker_size + border_bits * 2;
        let required = width
            .checked_mul(height)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "contiguous luma byte count overflowed",
            })?;
        if data.len() < required {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "contiguous luma data is shorter than visible rows",
            });
        }

        let Some(map) = PerspectiveQuadMap::from_quad(sample_quad_from_aruco(aruco_quad)) else {
            return self
                .sample_payload_values_mean3x3_contiguous(data, width, height, aruco_quad, values);
        };
        let max_x = width as i32 - 1;
        let max_y = height as i32 - 1;
        let mut count = 0usize;
        let inv_sample_size = 1.0 / sample_size as f32;
        for y in 0..marker_size {
            let sample_y = y + border_bits;
            let v = (sample_y as f32 + 0.5) * inv_sample_size;
            for x in 0..marker_size {
                let sample_x = x + border_bits;
                let u = (sample_x as f32 + 0.5) * inv_sample_size;
                let sample = map.sample(u, v);
                values[count] = mean3x3_clamped_contiguous(
                    data,
                    width,
                    sample.x.round() as i32,
                    sample.y.round() as i32,
                    max_x,
                    max_y,
                );
                count += 1;
            }
        }
        Ok(count)
    }

    pub(crate) fn sample_payload_values_mean3x3_contiguous(
        &self,
        data: &[u8],
        width: usize,
        height: usize,
        aruco_quad: &ArucoQuad,
        values: &mut [u8; 49],
    ) -> EidosResult<usize> {
        let marker_size = self.config.marker_size as usize;
        let border_bits = self.config.border_bits as usize;
        let sample_size = marker_size + border_bits * 2;
        let required = width
            .checked_mul(height)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "contiguous luma byte count overflowed",
            })?;
        if data.len() < required {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "contiguous luma data is shorter than visible rows",
            });
        }

        let quad = sample_quad_from_aruco(aruco_quad);
        let p00 = quad.corners[0];
        let p10 = quad.corners[1];
        let p11 = quad.corners[2];
        let p01 = quad.corners[3];
        let max_x = width as i32 - 1;
        let max_y = height as i32 - 1;
        let inv_sample_size = 1.0 / sample_size as f32;
        let mut top_x = [0.0f32; 7];
        let mut top_y = [0.0f32; 7];
        let mut bottom_x = [0.0f32; 7];
        let mut bottom_y = [0.0f32; 7];
        for x in 0..marker_size {
            let sample_x = x + border_bits;
            let u = (sample_x as f32 + 0.5) * inv_sample_size;
            top_x[x] = lerp_f32(p00.x, p10.x, u);
            top_y[x] = lerp_f32(p00.y, p10.y, u);
            bottom_x[x] = lerp_f32(p01.x, p11.x, u);
            bottom_y[x] = lerp_f32(p01.y, p11.y, u);
        }
        let mut count = 0usize;
        for y in 0..marker_size {
            let sample_y = y + border_bits;
            let v = (sample_y as f32 + 0.5) * inv_sample_size;
            for x in 0..marker_size {
                let sx = lerp_f32(top_x[x], bottom_x[x], v).round() as i32;
                let sy = lerp_f32(top_y[x], bottom_y[x], v).round() as i32;
                values[count] = mean3x3_clamped_contiguous(data, width, sx, sy, max_x, max_y);
                count += 1;
            }
        }
        Ok(count)
    }

    pub(crate) fn sample_payload_values_with_border_threshold_from_rows(
        &self,
        rows: &LumaRows<'_>,
        quad_arg: &ArucoQuad,
        values: &mut [u8; 49],
    ) -> EidosResult<(usize, u8)> {
        let marker_size = self.config.marker_size as usize;
        let border_bits = self.config.border_bits as usize;
        let sample_size = marker_size + border_bits * 2;
        self.sample_payload_and_border_threshold(
            rows,
            sample_quad_from_aruco(quad_arg),
            border_bits,
            sample_size,
            values,
        )
    }
}

fn pack_values_with_threshold(values: &[u8], threshold: u8) -> [u8; 7] {
    let mut packed = [0u8; 7];
    for (index, value) in values.iter().enumerate() {
        if *value >= threshold {
            packed[index / 8] |= 1 << (7 - (index % 8));
        }
    }
    packed
}

/// Exact integer Otsu threshold (`values.len() <= 49`, zero float divisions).
fn otsu_threshold(values: &[u8]) -> Option<u8> {
    if values.is_empty() {
        return None;
    }
    let mut present = [0u32; 8];
    let mut hist = [0u8; 256];
    let mut sum_all = 0u32;
    for &value in values {
        present[usize::from(value >> 5)] |= 1u32 << (value & 31);
        hist[usize::from(value)] = hist[usize::from(value)].saturating_add(1);
        sum_all += u32::from(value);
    }
    let total = values.len() as u32;
    let mut weight_bg = 0u32;
    let mut sum_bg = 0u32;
    let mut best_level = None;
    let mut best_num = 0u64;
    let mut best_denom = 1u64;
    for (word_index, mut word) in present.into_iter().enumerate() {
        while word != 0 {
            let level = (word_index * 32 + word.trailing_zeros() as usize) as u8;
            word &= word - 1;
            let count = u32::from(hist[usize::from(level)]);
            weight_bg += count;
            let weight_fg = total - weight_bg;
            if weight_fg == 0 {
                break;
            }
            sum_bg += u32::from(level) * count;
            let diff = (sum_bg * total).abs_diff(sum_all * weight_bg);
            let num = u64::from(diff) * u64::from(diff);
            let denom = u64::from(weight_bg * weight_fg);
            if best_level.is_none() || num * best_denom > best_num * denom {
                best_num = num;
                best_denom = denom;
                best_level = Some(level);
            }
        }
    }
    best_level
}

pub(crate) fn sample_quad_from_aruco(quad: &ArucoQuad) -> SampleQuad {
    SampleQuad {
        corners: quad.corners.map(|point| SamplePoint {
            x: point.x as f32,
            y: point.y as f32,
        }),
    }
}

#[derive(Clone, Copy)]
struct PerspectiveQuadMap {
    a11: f32,
    a12: f32,
    a13: f32,
    a21: f32,
    a22: f32,
    a23: f32,
    a31: f32,
    a32: f32,
}

impl PerspectiveQuadMap {
    fn from_quad(quad: SampleQuad) -> Option<Self> {
        let p00 = quad.corners[0];
        let p10 = quad.corners[1];
        let p11 = quad.corners[2];
        let p01 = quad.corners[3];
        let dx3 = p00.x - p10.x + p11.x - p01.x;
        let dy3 = p00.y - p10.y + p11.y - p01.y;
        if dx3.abs() <= f32::EPSILON && dy3.abs() <= f32::EPSILON {
            return Some(Self {
                a11: p10.x - p00.x,
                a12: p01.x - p00.x,
                a13: p00.x,
                a21: p10.y - p00.y,
                a22: p01.y - p00.y,
                a23: p00.y,
                a31: 0.0,
                a32: 0.0,
            });
        }
        let dx1 = p10.x - p11.x;
        let dx2 = p01.x - p11.x;
        let dy1 = p10.y - p11.y;
        let dy2 = p01.y - p11.y;
        let denom = dx1 * dy2 - dx2 * dy1;
        if denom.abs() <= 1.0e-6 {
            return None;
        }
        let inv_denom = 1.0 / denom;
        let a31 = (dx3 * dy2 - dx2 * dy3) * inv_denom;
        let a32 = (dx1 * dy3 - dx3 * dy1) * inv_denom;
        Some(Self {
            a11: p10.x - p00.x + a31 * p10.x,
            a12: p01.x - p00.x + a32 * p01.x,
            a13: p00.x,
            a21: p10.y - p00.y + a31 * p10.y,
            a22: p01.y - p00.y + a32 * p01.y,
            a23: p00.y,
            a31,
            a32,
        })
    }

    #[inline(always)]
    fn sample(self, u: f32, v: f32) -> SamplePoint {
        let denom = self.a31 * u + self.a32 * v + 1.0;
        let inv = 1.0 / denom;
        SamplePoint {
            x: (self.a11 * u + self.a12 * v + self.a13) * inv,
            y: (self.a21 * u + self.a22 * v + self.a23) * inv,
        }
    }
}

#[inline(always)]
fn lerp_f32(a: f32, b: f32, t: f32) -> f32 {
    #[cfg(all(feature = "std", any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        a.mul_add(1.0 - t, b * t)
    }
    #[cfg(not(all(feature = "std", any(target_arch = "x86_64", target_arch = "aarch64"))))]
    {
        a * (1.0 - t) + b * t
    }
}

#[inline(always)]
fn mean3x3_clamped_contiguous(
    data: &[u8],
    width: usize,
    sx: i32,
    sy: i32,
    max_x: i32,
    max_y: i32,
) -> u8 {
    if sx > 0 && sx < max_x && sy > 0 && sy < max_y {
        return mean3x3_interior_contiguous(data, width, sx as usize, sy as usize);
    }
    let x0 = sx.saturating_sub(1).clamp(0, max_x) as usize;
    let x1 = sx.clamp(0, max_x) as usize;
    let x2 = sx.saturating_add(1).clamp(0, max_x) as usize;
    let y0 = sy.saturating_sub(1).clamp(0, max_y) as usize * width;
    let y1 = sy.clamp(0, max_y) as usize * width;
    let y2 = sy.saturating_add(1).clamp(0, max_y) as usize * width;
    eidos_core::dataflow::add(eidos_core::dataflow::SAMPLES, 1);
    for row in [y0, y1, y2] {
        eidos_core::dataflow::touch_at(data, row + x0, x2 - x0 + 1);
    }
    let sum = u16::from(data[y0 + x0])
        + u16::from(data[y0 + x1])
        + u16::from(data[y0 + x2])
        + u16::from(data[y1 + x0])
        + u16::from(data[y1 + x1])
        + u16::from(data[y1 + x2])
        + u16::from(data[y2 + x0])
        + u16::from(data[y2 + x1])
        + u16::from(data[y2 + x2]);
    ((sum + 4) / 9) as u8
}

#[inline(always)]
fn mean3x3_interior_contiguous(data: &[u8], width: usize, sx: usize, sy: usize) -> u8 {
    let y0 = (sy - 1) * width;
    let y1 = sy * width;
    let y2 = (sy + 1) * width;
    let x0 = sx - 1;
    let x1 = sx;
    let x2 = sx + 1;
    eidos_core::dataflow::add(eidos_core::dataflow::SAMPLES, 1);
    for row in [y0, y1, y2] {
        eidos_core::dataflow::touch_at(data, row + x0, 3);
    }
    let sum = u16::from(data[y0 + x0])
        + u16::from(data[y0 + x1])
        + u16::from(data[y0 + x2])
        + u16::from(data[y1 + x0])
        + u16::from(data[y1 + x1])
        + u16::from(data[y1 + x2])
        + u16::from(data[y2 + x0])
        + u16::from(data[y2 + x1])
        + u16::from(data[y2 + x2]);
    ((sum + 4) / 9) as u8
}
