pub(crate) use crate::dictionary::{hamming_bytes, packed_marker_bytes};
pub(crate) use crate::{
    ArucoDetection2d, ArucoDetections, ArucoDictionary, ArucoQuad, ArucoQuads, EidosResult,
};
pub(crate) use eidos_core::{EidosError, FrameLease};
pub(crate) use eidos_frame::{LumaPolicy, LumaRows, luma_source};
pub(crate) use eidos_sampling::{
    BorderMode, SamplePoint, SampleQuad, sample_luma, sample_quad_point,
};
#[cfg(feature = "rayon")]
use rayon::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BitGrid {
    pub(crate) size: u8,
    pub(crate) bits: Vec<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecodedMarker {
    pub id: u32,
    pub rotation: u8,
    pub hamming_distance: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecodeReject {
    WrongSize { expected: u8, actual: u8 },
    TooManyCorrections { best_distance: u8, max: u8 },
    EmptyDictionary,
}

pub struct QuadDecoder {
    dictionary: &'static ArucoDictionary,
    max_correction_bits: u8,
    exact_lookup: Vec<ExactLookupEntry>,
    exact_hash: ExactLookupHash,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ExactLookupEntry {
    key: u64,
    id: u32,
    rotation: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct ExactLookupHash {
    slots: Vec<ExactLookupHashSlot>,
    mask: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ExactLookupHashSlot {
    key: u64,
    id: u32,
    rotation: u8,
    occupied: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BitGridSamplerConfig {
    pub marker_size: u8,
    pub threshold: u8,
    pub border_bits: u8,
    pub sample_mode: BitGridSampleMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BitGridSampleMode {
    Point,
    Cross5Mean,
    Mean3x3,
    Mean3x3Otsu,
    Mean3x3BorderAdaptive,
    Mean3x3BorderSweep3,
    Mean3x3MinMax,
    Mean3x3ThresholdSweep5,
    Mean3x3ThresholdSweep7,
    Mean3x3BestHamming,
    Mean3x3BestHammingPerspective,
}

pub struct BitGridSampler {
    config: BitGridSamplerConfig,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuadDetectionDecoderConfig {
    pub max_correction_bits: u8,
    pub sampler: BitGridSamplerConfig,
}

pub struct BitGridSamplerArgs<'a> {
    pub frame: &'a FrameLease,
    pub quad: &'a ArucoQuad,
}

pub struct DecodeQuadsArgs<'a> {
    pub frame: &'a FrameLease,
    pub quads: &'a ArucoQuads,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DecodeQuadsReport {
    pub input_count: usize,
    pub decoded_count: usize,
    pub rejected_count: usize,
    pub sampler_out_of_bounds_count: usize,
    pub correction_reject_count: usize,
    pub empty_dictionary_reject_count: usize,
    pub wrong_size_reject_count: usize,
    pub output_capacity: usize,
    pub output_capacity_bytes: usize,
    pub packed_marker_scratch_bytes: usize,
}

#[cfg(feature = "rayon")]
#[derive(Clone, Copy, Debug)]
struct ParallelDecodeOutcome {
    quad: ArucoQuad,
    out_of_bounds: bool,
    sampled: Result<DecodedMarker, DecodeReject>,
}

pub struct QuadDetectionDecoder {
    decoder: QuadDecoder,
    sampler: BitGridSampler,
    detections: ArucoDetections,
    last_report: DecodeQuadsReport,
}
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

    pub fn sample_packed_bytes(&mut self, args: BitGridSamplerArgs<'_>) -> EidosResult<[u8; 7]> {
        let source = luma_source(args.frame, LumaPolicy::PreferNative)?;
        let rows = source.rows()?;
        let marker_size = self.config.marker_size as usize;
        let border_bits = self.config.border_bits as usize;
        let sample_size = marker_size + border_bits * 2;
        let quad = sample_quad_from_aruco(args.quad);
        if self.config.sample_mode == BitGridSampleMode::Mean3x3Otsu
            || self.config.sample_mode == BitGridSampleMode::Mean3x3BestHamming
            || self.config.sample_mode == BitGridSampleMode::Mean3x3MinMax
            || self.config.sample_mode == BitGridSampleMode::Mean3x3ThresholdSweep5
            || self.config.sample_mode == BitGridSampleMode::Mean3x3ThresholdSweep7
            || self.config.sample_mode == BitGridSampleMode::Mean3x3BestHammingPerspective
        {
            return self.sample_packed_bytes_adaptive_otsu(
                rows,
                quad,
                marker_size,
                border_bits,
                sample_size,
            );
        }
        if self.config.sample_mode == BitGridSampleMode::Mean3x3BorderAdaptive {
            return self.sample_packed_bytes_border_adaptive(
                rows,
                quad,
                marker_size,
                border_bits,
                sample_size,
            );
        }
        if self.config.sample_mode == BitGridSampleMode::Mean3x3BorderSweep3 {
            let mut payload = [0u8; 49];
            let (payload_count, threshold) = self.sample_payload_and_border_threshold(
                rows,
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
        for y in 0..marker_size {
            let sample_y = y + border_bits;
            let v = (sample_y as f32 + 0.5) / sample_size as f32;
            for x in 0..marker_size {
                let index = y * marker_size + x;
                let sample_x = x + border_bits;
                let u = (sample_x as f32 + 0.5) / sample_size as f32;
                let sample = sample_quad_point(quad, u, v);
                let sx = sample.x.round() as i32;
                let sy = sample.y.round() as i32;
                if self.sample_cell(rows, sx, sy)? >= self.config.threshold {
                    packed[index / 8] |= 1 << (7 - (index % 8));
                }
            }
        }
        Ok(packed)
    }

    fn sample_packed_bytes_adaptive_otsu(
        &mut self,
        rows: LumaRows<'_>,
        quad: SampleQuad,
        marker_size: usize,
        border_bits: usize,
        sample_size: usize,
    ) -> EidosResult<[u8; 7]> {
        let mut values = [0u8; 49];
        let mut count = 0usize;
        for y in 0..marker_size {
            let sample_y = y + border_bits;
            let v = (sample_y as f32 + 0.5) / sample_size as f32;
            for x in 0..marker_size {
                let sample_x = x + border_bits;
                let u = (sample_x as f32 + 0.5) / sample_size as f32;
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

    fn sample_cell(&self, rows: LumaRows<'_>, sx: i32, sy: i32) -> EidosResult<u8> {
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
                        sx + dx,
                        sy + dy,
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
                            sx + dx,
                            sy + dy,
                        )?);
                    }
                }
                Ok(((sum + 4) / 9) as u8)
            }
        }
    }

    fn sample_packed_bytes_border_adaptive(
        &mut self,
        rows: LumaRows<'_>,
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
        rows: LumaRows<'_>,
        quad: SampleQuad,
        border_bits: usize,
        sample_size: usize,
        payload: &mut [u8; 49],
    ) -> EidosResult<(usize, u8)> {
        let mut payload_count = 0usize;
        let mut border_sum = 0u32;
        let mut border_count = 0u32;
        for gy in 0..sample_size {
            let v = (gy as f32 + 0.5) / sample_size as f32;
            for gx in 0..sample_size {
                let u = (gx as f32 + 0.5) / sample_size as f32;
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
        let dark = if border_count > 0 {
            border_sum / border_count
        } else {
            u32::from(self.config.threshold)
        };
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

    fn sample_payload_values(
        &mut self,
        args: BitGridSamplerArgs<'_>,
        values: &mut [u8; 49],
    ) -> EidosResult<usize> {
        let source = luma_source(args.frame, LumaPolicy::PreferNative)?;
        let rows = source.rows()?;
        self.sample_payload_values_from_rows(rows, args.quad, values)
    }

    fn sample_payload_values_from_rows(
        &self,
        rows: LumaRows<'_>,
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
        ) {
            if let Some(data) = rows.contiguous_data() {
                if rows.width() > 0 && rows.len() > 0 {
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
            }
        }
        let marker_size = self.config.marker_size as usize;
        let border_bits = self.config.border_bits as usize;
        let sample_size = marker_size + border_bits * 2;
        let quad = sample_quad_from_aruco(quad_arg);
        let mut count = 0usize;
        for y in 0..marker_size {
            let sample_y = y + border_bits;
            let v = (sample_y as f32 + 0.5) / sample_size as f32;
            for x in 0..marker_size {
                let sample_x = x + border_bits;
                let u = (sample_x as f32 + 0.5) / sample_size as f32;
                let sample = sample_quad_point(quad, u, v);
                values[count] =
                    self.sample_cell(rows, sample.x.round() as i32, sample.y.round() as i32)?;
                count += 1;
            }
        }
        Ok(count)
    }

    fn sample_payload_values_mean3x3_perspective_contiguous(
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
        for y in 0..marker_size {
            let sample_y = y + border_bits;
            let v = (sample_y as f32 + 0.5) / sample_size as f32;
            for x in 0..marker_size {
                let sample_x = x + border_bits;
                let u = (sample_x as f32 + 0.5) / sample_size as f32;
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

    fn sample_payload_values_mean3x3_contiguous(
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
        let mut top_x = [0.0f32; 7];
        let mut top_y = [0.0f32; 7];
        let mut bottom_x = [0.0f32; 7];
        let mut bottom_y = [0.0f32; 7];
        for x in 0..marker_size {
            let sample_x = x + border_bits;
            let u = (sample_x as f32 + 0.5) / sample_size as f32;
            top_x[x] = lerp_f32(p00.x, p10.x, u);
            top_y[x] = lerp_f32(p00.y, p10.y, u);
            bottom_x[x] = lerp_f32(p01.x, p11.x, u);
            bottom_y[x] = lerp_f32(p01.y, p11.y, u);
        }
        let mut count = 0usize;
        for y in 0..marker_size {
            let sample_y = y + border_bits;
            let v = (sample_y as f32 + 0.5) / sample_size as f32;
            for x in 0..marker_size {
                let sx = lerp_f32(top_x[x], bottom_x[x], v).round() as i32;
                let sy = lerp_f32(top_y[x], bottom_y[x], v).round() as i32;
                values[count] = mean3x3_clamped_contiguous(data, width, sx, sy, max_x, max_y);
                count += 1;
            }
        }
        Ok(count)
    }

    fn sample_payload_values_with_border_threshold(
        &mut self,
        args: BitGridSamplerArgs<'_>,
        values: &mut [u8; 49],
    ) -> EidosResult<(usize, u8)> {
        let source = luma_source(args.frame, LumaPolicy::PreferNative)?;
        let rows = source.rows()?;
        self.sample_payload_values_with_border_threshold_from_rows(rows, args.quad, values)
    }

    fn sample_payload_values_with_border_threshold_from_rows(
        &self,
        rows: LumaRows<'_>,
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

fn otsu_threshold(values: &[u8]) -> Option<u8> {
    if values.is_empty() {
        return None;
    }
    let mut hist = [0u32; 256];
    for value in values {
        hist[*value as usize] += 1;
    }
    let total = values.len() as f32;
    let mut sum_all = 0f32;
    for (level, count) in hist.iter().enumerate() {
        sum_all += level as f32 * *count as f32;
    }
    let mut weight_bg = 0f32;
    let mut sum_bg = 0f32;
    let mut best_level = None;
    let mut best_between = -1f32;
    for (level, count) in hist.iter().enumerate() {
        weight_bg += *count as f32;
        if weight_bg == 0.0 {
            continue;
        }
        let weight_fg = total - weight_bg;
        if weight_fg == 0.0 {
            break;
        }
        sum_bg += level as f32 * *count as f32;
        let mean_bg = sum_bg / weight_bg;
        let mean_fg = (sum_all - sum_bg) / weight_fg;
        let between = weight_bg * weight_fg * (mean_bg - mean_fg).powi(2);
        if between > best_between {
            best_between = between;
            best_level = Some(level as u8);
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
        let denom = dx1.mul_add(dy2, -dx2 * dy1);
        if denom.abs() <= 1.0e-6 {
            return None;
        }
        let a31 = dx3.mul_add(dy2, -dx2 * dy3) / denom;
        let a32 = dx1.mul_add(dy3, -dx3 * dy1) / denom;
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
        let denom = self.a31.mul_add(u, self.a32.mul_add(v, 1.0));
        let inv = 1.0 / denom;
        SamplePoint {
            x: self.a11.mul_add(u, self.a12.mul_add(v, self.a13)) * inv,
            y: self.a21.mul_add(u, self.a22.mul_add(v, self.a23)) * inv,
        }
    }
}

#[inline(always)]
fn lerp_f32(a: f32, b: f32, t: f32) -> f32 {
    a.mul_add(1.0 - t, b * t)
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
    let x0 = (sx - 1).clamp(0, max_x) as usize;
    let x1 = sx.clamp(0, max_x) as usize;
    let x2 = (sx + 1).clamp(0, max_x) as usize;
    let y0 = (sy - 1).clamp(0, max_y) as usize * width;
    let y1 = sy.clamp(0, max_y) as usize * width;
    let y2 = (sy + 1).clamp(0, max_y) as usize * width;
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

impl QuadDetectionDecoder {
    pub fn new(dictionary: &'static ArucoDictionary, max_correction_bits: u8) -> Self {
        Self::new_with_config(
            dictionary,
            QuadDetectionDecoderConfig {
                max_correction_bits,
                sampler: BitGridSamplerConfig {
                    marker_size: dictionary.marker_size,
                    threshold: 128,
                    border_bits: 1,
                    sample_mode: BitGridSampleMode::Point,
                },
            },
        )
    }

    pub fn new_with_config(
        dictionary: &'static ArucoDictionary,
        config: QuadDetectionDecoderConfig,
    ) -> Self {
        debug_assert_eq!(
            config.sampler.marker_size, dictionary.marker_size,
            "sampler marker size must match dictionary marker size"
        );
        Self {
            decoder: QuadDecoder::new(dictionary).max_correction_bits(config.max_correction_bits),
            sampler: BitGridSampler::new(config.sampler),
            detections: ArucoDetections::default(),
            last_report: DecodeQuadsReport::default(),
        }
    }

    pub fn apply(&mut self, args: DecodeQuadsArgs<'_>) -> EidosResult<&ArucoDetections> {
        self.last_report =
            decode_quads_into(&self.decoder, &mut self.sampler, args, &mut self.detections)?;
        Ok(&self.detections)
    }

    pub fn apply_into(
        &mut self,
        args: DecodeQuadsArgs<'_>,
        detections: &mut ArucoDetections,
    ) -> EidosResult<()> {
        self.last_report = decode_quads_into(&self.decoder, &mut self.sampler, args, detections)?;
        Ok(())
    }

    pub fn last_report(&self) -> DecodeQuadsReport {
        self.last_report
    }
}

fn decode_quads_into(
    decoder: &QuadDecoder,
    sampler: &mut BitGridSampler,
    args: DecodeQuadsArgs<'_>,
    detections: &mut ArucoDetections,
) -> EidosResult<DecodeQuadsReport> {
    detections.items.clear();
    if detections.items.capacity() < args.quads.items.len() {
        detections.items.reserve(args.quads.items.len());
    }
    let mut report = DecodeQuadsReport {
        input_count: args.quads.items.len(),
        ..DecodeQuadsReport::default()
    };
    let descriptor = args.frame.descriptor();
    let width = descriptor.width as i32;
    let height = descriptor.height as i32;
    let adaptive_sample_mode = matches!(
        sampler.config.sample_mode,
        BitGridSampleMode::Mean3x3BestHamming
            | BitGridSampleMode::Mean3x3BestHammingPerspective
            | BitGridSampleMode::Mean3x3BorderSweep3
            | BitGridSampleMode::Mean3x3MinMax
            | BitGridSampleMode::Mean3x3ThresholdSweep5
            | BitGridSampleMode::Mean3x3ThresholdSweep7
    );
    let adaptive_rows = if adaptive_sample_mode {
        Some(luma_source(args.frame, LumaPolicy::PreferNative)?.rows()?)
    } else {
        None
    };
    #[cfg(feature = "rayon")]
    let parallel_min_quads = std::env::var("EIDOS_DECODE_PARALLEL_ADAPTIVE_MIN_QUADS")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(512);
    #[cfg(feature = "rayon")]
    {
        if adaptive_sample_mode
            && parallel_adaptive_contiguous_supported(sampler.config.sample_mode)
            && args.quads.items.len() >= parallel_min_quads
        {
            if let Some(rows) = adaptive_rows.as_ref() {
                if let Some(data) = rows.contiguous_data() {
                    let data_width = rows.width();
                    let data_height = rows.len();
                    if data_width > 0
                        && data_height > 0
                        && data.len() >= data_width.saturating_mul(data_height)
                    {
                        return decode_quads_into_parallel_adaptive_contiguous(
                            decoder,
                            sampler.config,
                            args.quads,
                            detections,
                            report,
                            width,
                            height,
                            data,
                            data_width,
                            data_height,
                        );
                    }
                }
            }
        }
    }
    for quad in &args.quads.items {
        if quad
            .corners
            .iter()
            .any(|point| point.x < 0 || point.y < 0 || point.x >= width || point.y >= height)
        {
            report.sampler_out_of_bounds_count =
                report.sampler_out_of_bounds_count.saturating_add(1);
        }
        let sampled = if adaptive_sample_mode {
            let mut values = [0u8; 49];
            let rows = adaptive_rows.expect("adaptive rows are initialized");
            if sampler.config.sample_mode == BitGridSampleMode::Mean3x3BorderSweep3 {
                let (count, threshold) = sampler
                    .sample_payload_values_with_border_threshold_from_rows(
                        rows,
                        quad,
                        &mut values,
                    )?;
                let thresholds = [
                    threshold.saturating_sub(16),
                    threshold,
                    threshold.saturating_add(16),
                ];
                fixed_threshold_decode(decoder, &values[..count], &thresholds)
            } else {
                let count = sampler.sample_payload_values_from_rows(rows, quad, &mut values)?;
                match sampler.config.sample_mode {
                    BitGridSampleMode::Mean3x3MinMax => {
                        min_max_threshold_decode(decoder, &values[..count])
                    }
                    BitGridSampleMode::Mean3x3ThresholdSweep5 => {
                        fixed_threshold_decode(decoder, &values[..count], &[96, 112, 128, 144, 160])
                    }
                    BitGridSampleMode::Mean3x3ThresholdSweep7 => fixed_threshold_decode(
                        decoder,
                        &values[..count],
                        &[80, 96, 112, 128, 144, 160, 176],
                    ),
                    BitGridSampleMode::Mean3x3BestHamming => {
                        best_threshold_decode(decoder, &values[..count])
                    }
                    BitGridSampleMode::Mean3x3BestHammingPerspective => {
                        best_threshold_decode(decoder, &values[..count])
                    }
                    _ => unreachable!("sample mode checked above"),
                }
            }
        } else {
            let packed = sampler.sample_packed_bytes(BitGridSamplerArgs {
                frame: args.frame,
                quad,
            })?;
            decoder.decode_packed_bytes(packed)
        };
        let decoded = match sampled {
            Ok(decoded) => decoded,
            Err(rejection) => {
                report.rejected_count = report.rejected_count.saturating_add(1);
                match rejection {
                    DecodeReject::TooManyCorrections { .. } => {
                        report.correction_reject_count =
                            report.correction_reject_count.saturating_add(1);
                    }
                    DecodeReject::EmptyDictionary => {
                        report.empty_dictionary_reject_count =
                            report.empty_dictionary_reject_count.saturating_add(1);
                    }
                    DecodeReject::WrongSize { .. } => {
                        report.wrong_size_reject_count =
                            report.wrong_size_reject_count.saturating_add(1);
                    }
                }
                continue;
            }
        };
        detections.items.push(ArucoDetection2d {
            id: decoded.id,
            rotation: decoded.rotation,
            hamming_distance: decoded.hamming_distance,
            quad: *quad,
        });
        report.decoded_count = report.decoded_count.saturating_add(1);
    }
    report.output_capacity = detections.items.capacity();
    report.output_capacity_bytes =
        detections.items.capacity() * std::mem::size_of::<ArucoDetection2d>();
    report.packed_marker_scratch_bytes = std::mem::size_of::<[u8; 7]>();
    Ok(report)
}

#[cfg(feature = "rayon")]
fn parallel_adaptive_contiguous_supported(mode: BitGridSampleMode) -> bool {
    matches!(
        mode,
        BitGridSampleMode::Mean3x3BestHamming
            | BitGridSampleMode::Mean3x3BestHammingPerspective
            | BitGridSampleMode::Mean3x3MinMax
            | BitGridSampleMode::Mean3x3ThresholdSweep5
            | BitGridSampleMode::Mean3x3ThresholdSweep7
    )
}

#[cfg(feature = "rayon")]
#[allow(clippy::too_many_arguments)]
fn decode_quads_into_parallel_adaptive_contiguous(
    decoder: &QuadDecoder,
    sampler_config: BitGridSamplerConfig,
    quads: &ArucoQuads,
    detections: &mut ArucoDetections,
    mut report: DecodeQuadsReport,
    frame_width: i32,
    frame_height: i32,
    data: &[u8],
    data_width: usize,
    data_height: usize,
) -> EidosResult<DecodeQuadsReport> {
    let outcomes = quads
        .items
        .par_iter()
        .copied()
        .map(|quad| {
            let out_of_bounds = quad.corners.iter().any(|point| {
                point.x < 0 || point.y < 0 || point.x >= frame_width || point.y >= frame_height
            });
            decode_adaptive_contiguous_quad(
                decoder,
                sampler_config,
                data,
                data_width,
                data_height,
                &quad,
            )
            .map(|sampled| ParallelDecodeOutcome {
                quad,
                out_of_bounds,
                sampled,
            })
        })
        .collect::<Vec<_>>();

    for outcome in outcomes {
        let outcome = outcome?;
        if outcome.out_of_bounds {
            report.sampler_out_of_bounds_count =
                report.sampler_out_of_bounds_count.saturating_add(1);
        }
        let decoded = match outcome.sampled {
            Ok(decoded) => decoded,
            Err(rejection) => {
                report.rejected_count = report.rejected_count.saturating_add(1);
                match rejection {
                    DecodeReject::TooManyCorrections { .. } => {
                        report.correction_reject_count =
                            report.correction_reject_count.saturating_add(1);
                    }
                    DecodeReject::EmptyDictionary => {
                        report.empty_dictionary_reject_count =
                            report.empty_dictionary_reject_count.saturating_add(1);
                    }
                    DecodeReject::WrongSize { .. } => {
                        report.wrong_size_reject_count =
                            report.wrong_size_reject_count.saturating_add(1);
                    }
                }
                continue;
            }
        };
        detections.items.push(ArucoDetection2d {
            id: decoded.id,
            rotation: decoded.rotation,
            hamming_distance: decoded.hamming_distance,
            quad: outcome.quad,
        });
        report.decoded_count = report.decoded_count.saturating_add(1);
    }

    report.output_capacity = detections.items.capacity();
    report.output_capacity_bytes =
        detections.items.capacity() * std::mem::size_of::<ArucoDetection2d>();
    report.packed_marker_scratch_bytes = std::mem::size_of::<[u8; 7]>();
    Ok(report)
}

#[cfg(feature = "rayon")]
fn decode_adaptive_contiguous_quad(
    decoder: &QuadDecoder,
    sampler_config: BitGridSamplerConfig,
    data: &[u8],
    width: usize,
    height: usize,
    quad: &ArucoQuad,
) -> EidosResult<Result<DecodedMarker, DecodeReject>> {
    let sampler = BitGridSampler::new(sampler_config);
    let mut values = [0u8; 49];
    let count = if sampler_config.sample_mode == BitGridSampleMode::Mean3x3BestHammingPerspective {
        sampler.sample_payload_values_mean3x3_perspective_contiguous(
            data,
            width,
            height,
            quad,
            &mut values,
        )?
    } else {
        sampler.sample_payload_values_mean3x3_contiguous(data, width, height, quad, &mut values)?
    };
    let sampled = match sampler_config.sample_mode {
        BitGridSampleMode::Mean3x3MinMax => min_max_threshold_decode(decoder, &values[..count]),
        BitGridSampleMode::Mean3x3ThresholdSweep5 => {
            fixed_threshold_decode(decoder, &values[..count], &[96, 112, 128, 144, 160])
        }
        BitGridSampleMode::Mean3x3ThresholdSweep7 => fixed_threshold_decode(
            decoder,
            &values[..count],
            &[80, 96, 112, 128, 144, 160, 176],
        ),
        BitGridSampleMode::Mean3x3BestHamming
        | BitGridSampleMode::Mean3x3BestHammingPerspective => {
            best_threshold_decode(decoder, &values[..count])
        }
        _ => unreachable!("parallel adaptive contiguous mode checked above"),
    };
    Ok(sampled)
}

fn min_max_threshold_decode(
    decoder: &QuadDecoder,
    values: &[u8],
) -> Result<DecodedMarker, DecodeReject> {
    if values.is_empty() {
        return decoder.decode_packed_bytes([0u8; 7]);
    }
    let mut min_value = u8::MAX;
    let mut max_value = u8::MIN;
    for value in values {
        min_value = min_value.min(*value);
        max_value = max_value.max(*value);
    }
    let threshold = ((u16::from(min_value) + u16::from(max_value)) / 2) as u8;
    decode_with_threshold(decoder, values, threshold)
}

fn fixed_threshold_decode(
    decoder: &QuadDecoder,
    values: &[u8],
    thresholds: &[u8],
) -> Result<DecodedMarker, DecodeReject> {
    let mut best_success = None::<DecodedMarker>;
    let mut best_reject = DecodeReject::TooManyCorrections {
        best_distance: u8::MAX,
        max: decoder.max_correction_bits,
    };
    for threshold in thresholds {
        match decode_with_threshold(decoder, values, *threshold) {
            Ok(decoded) => {
                if decoded.hamming_distance == 0 {
                    return Ok(decoded);
                }
                if best_success
                    .map(|best| decoded.hamming_distance < best.hamming_distance)
                    .unwrap_or(true)
                {
                    best_success = Some(decoded);
                }
            }
            Err(DecodeReject::TooManyCorrections { best_distance, max }) => {
                let replace = match best_reject {
                    DecodeReject::TooManyCorrections {
                        best_distance: current,
                        ..
                    } => best_distance < current,
                    _ => false,
                };
                if replace {
                    best_reject = DecodeReject::TooManyCorrections { best_distance, max };
                }
            }
            Err(rejection) => best_reject = rejection,
        }
    }
    best_success.ok_or(best_reject)
}

fn best_threshold_decode(
    decoder: &QuadDecoder,
    values: &[u8],
) -> Result<DecodedMarker, DecodeReject> {
    if values.is_empty() {
        return decoder.decode_packed_bytes([0u8; 7]);
    }
    if decoder.max_correction_bits == 0 && decoder.dictionary.marker_size == 4 && values.len() == 16
    {
        return best_threshold_decode_exact16(decoder, values);
    }
    let byte_count = packed_marker_bytes(decoder.dictionary.marker_size);
    let mut sorted = [(0u8, 0usize); 49];
    for (index, value) in values.iter().copied().enumerate() {
        sorted[index] = (value, index);
    }
    sort_threshold_values(&mut sorted[..values.len()]);
    let mut key = 0u64;
    for index in 0..values.len() {
        key |= key_bit_for_index(index, byte_count);
    }
    let mut best_success = None::<DecodedMarker>;
    let mut best_reject = DecodeReject::TooManyCorrections {
        best_distance: u8::MAX,
        max: decoder.max_correction_bits,
    };
    let mut unique_start = 0usize;
    let mut off_start = 0usize;
    let mut last_threshold = None::<u8>;
    while unique_start < values.len() {
        let previous = sorted[unique_start].0;
        let mut next_start = unique_start + 1;
        while next_start < values.len() && sorted[next_start].0 == previous {
            next_start += 1;
        }
        if next_start >= values.len() {
            break;
        }
        let current = sorted[next_start].0;
        let threshold = ((u16::from(previous) + u16::from(current)) / 2) as u8;
        unique_start = next_start;
        if last_threshold == Some(threshold) {
            continue;
        }
        while off_start < values.len() && sorted[off_start].0 < threshold {
            key &= !key_bit_for_index(sorted[off_start].1, byte_count);
            off_start += 1;
        }
        match decoder.decode_packed_key(key) {
            Ok(decoded) => {
                if decoded.hamming_distance == 0 {
                    return Ok(decoded);
                }
                if best_success
                    .map(|best| decoded.hamming_distance < best.hamming_distance)
                    .unwrap_or(true)
                {
                    best_success = Some(decoded);
                }
            }
            Err(DecodeReject::TooManyCorrections { best_distance, max }) => {
                let replace = match best_reject {
                    DecodeReject::TooManyCorrections {
                        best_distance: current,
                        ..
                    } => best_distance < current,
                    _ => false,
                };
                if replace {
                    best_reject = DecodeReject::TooManyCorrections { best_distance, max };
                }
            }
            Err(rejection) => best_reject = rejection,
        }
        last_threshold = Some(threshold);
    }
    match decode_with_threshold(decoder, values, 128) {
        Ok(decoded) => {
            if decoded.hamming_distance == 0 {
                return Ok(decoded);
            }
            if best_success
                .map(|best| decoded.hamming_distance < best.hamming_distance)
                .unwrap_or(true)
            {
                best_success = Some(decoded);
            }
        }
        Err(DecodeReject::TooManyCorrections { best_distance, max }) => {
            let replace = match best_reject {
                DecodeReject::TooManyCorrections {
                    best_distance: current,
                    ..
                } => best_distance < current,
                _ => false,
            };
            if replace {
                best_reject = DecodeReject::TooManyCorrections { best_distance, max };
            }
        }
        Err(rejection) => best_reject = rejection,
    }
    best_success.ok_or(best_reject)
}

fn best_threshold_decode_exact16(
    decoder: &QuadDecoder,
    values: &[u8],
) -> Result<DecodedMarker, DecodeReject> {
    let fast_probe_mode = exact16_fast_probe_mode();
    match fast_probe_mode {
        Exact16FastProbeMode::Fixed128 | Exact16FastProbeMode::Fixed128ThenMinMax => {
            if let Some(decoded) = exact16_lookup_fixed_threshold(decoder, values, 128) {
                return Ok(decoded);
            }
            if matches!(fast_probe_mode, Exact16FastProbeMode::Fixed128ThenMinMax) {
                if let Some(decoded) = exact16_lookup_minmax_threshold(decoder, values) {
                    return Ok(decoded);
                }
            }
        }
        Exact16FastProbeMode::MinMax => {
            if let Some(decoded) = exact16_lookup_minmax_threshold(decoder, values) {
                return Ok(decoded);
            }
        }
        Exact16FastProbeMode::ValueSweep => {
            if let Some(decoded) = exact16_lookup_value_sweep(decoder, values) {
                return Ok(decoded);
            }
        }
        Exact16FastProbeMode::Fixed128ThenMinMaxThenValueSweep => {
            if let Some(decoded) = exact16_lookup_fixed_threshold(decoder, values, 128) {
                return Ok(decoded);
            }
            if let Some(decoded) = exact16_lookup_minmax_threshold(decoder, values) {
                return Ok(decoded);
            }
            if let Some(decoded) = exact16_lookup_value_sweep(decoder, values) {
                return Ok(decoded);
            }
        }
        Exact16FastProbeMode::Off => {}
    }

    let mut sorted = [(0u8, 0usize); 16];
    for (index, value) in values.iter().copied().enumerate() {
        sorted[index] = (value, index);
    }
    let mut i = 1usize;
    while i < sorted.len() {
        let current = sorted[i];
        let mut j = i;
        while j > 0 && sorted[j - 1].0 > current.0 {
            sorted[j] = sorted[j - 1];
            j -= 1;
        }
        sorted[j] = current;
        i += 1;
    }

    let mut key = u16::MAX;
    let mut unique_start = 0usize;
    let mut off_start = 0usize;
    let mut last_threshold = None::<u8>;
    while unique_start < sorted.len() {
        let previous = sorted[unique_start].0;
        let mut next_start = unique_start + 1;
        while next_start < sorted.len() && sorted[next_start].0 == previous {
            next_start += 1;
        }
        if next_start >= sorted.len() {
            break;
        }
        let current = sorted[next_start].0;
        let threshold = ((u16::from(previous) + u16::from(current)) / 2) as u8;
        unique_start = next_start;
        if last_threshold == Some(threshold) {
            continue;
        }
        while off_start < sorted.len() && sorted[off_start].0 < threshold {
            key &= !(1u16 << (15 - sorted[off_start].1));
            off_start += 1;
        }
        if let Some(entry) = decoder.exact_hash.lookup(u64::from(key)) {
            return Ok(DecodedMarker {
                id: entry.id,
                rotation: entry.rotation,
                hamming_distance: 0,
            });
        }
        last_threshold = Some(threshold);
    }

    let mut key128 = 0u16;
    for (index, value) in values.iter().copied().enumerate() {
        if value >= 128 {
            key128 |= 1u16 << (15 - index);
        }
    }
    if let Some(entry) = decoder.exact_hash.lookup(u64::from(key128)) {
        return Ok(DecodedMarker {
            id: entry.id,
            rotation: entry.rotation,
            hamming_distance: 0,
        });
    }

    Err(DecodeReject::TooManyCorrections {
        best_distance: 1,
        max: 0,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Exact16FastProbeMode {
    Off,
    Fixed128,
    MinMax,
    Fixed128ThenMinMax,
    ValueSweep,
    Fixed128ThenMinMaxThenValueSweep,
}

fn exact16_fast_probe_mode() -> Exact16FastProbeMode {
    static MODE: std::sync::OnceLock<Exact16FastProbeMode> = std::sync::OnceLock::new();
    *MODE.get_or_init(|| {
        let value = std::env::var("EIDOS_DECODE_EXACT16_FAST_PROBE").unwrap_or_default();
        match value.as_str() {
            "128" | "fixed128" | "fixed-128" => Exact16FastProbeMode::Fixed128,
            "minmax" | "min-max" => Exact16FastProbeMode::MinMax,
            "both" | "128-minmax" | "fixed128-minmax" => Exact16FastProbeMode::Fixed128ThenMinMax,
            "values" | "value-sweep" | "value_sweep" => Exact16FastProbeMode::ValueSweep,
            "both-values" | "both_values" | "128-minmax-values" => {
                Exact16FastProbeMode::Fixed128ThenMinMaxThenValueSweep
            }
            _ => Exact16FastProbeMode::Off,
        }
    })
}

#[inline(always)]
fn exact16_lookup_fixed_threshold(
    decoder: &QuadDecoder,
    values: &[u8],
    threshold: u8,
) -> Option<DecodedMarker> {
    let mut key = 0u16;
    for (index, value) in values.iter().copied().enumerate() {
        if value >= threshold {
            key |= 1u16 << (15 - index);
        }
    }
    exact16_lookup_key(decoder, key)
}

#[inline(always)]
fn exact16_lookup_minmax_threshold(decoder: &QuadDecoder, values: &[u8]) -> Option<DecodedMarker> {
    let mut min_value = u8::MAX;
    let mut max_value = u8::MIN;
    for value in values.iter().copied() {
        min_value = min_value.min(value);
        max_value = max_value.max(value);
    }
    let threshold = ((u16::from(min_value) + u16::from(max_value)) / 2) as u8;
    exact16_lookup_fixed_threshold(decoder, values, threshold)
}

#[inline(always)]
fn exact16_lookup_value_sweep(decoder: &QuadDecoder, values: &[u8]) -> Option<DecodedMarker> {
    for threshold in values.iter().copied() {
        if let Some(decoded) = exact16_lookup_fixed_threshold(decoder, values, threshold) {
            return Some(decoded);
        }
    }
    None
}

#[inline(always)]
fn exact16_lookup_key(decoder: &QuadDecoder, key: u16) -> Option<DecodedMarker> {
    decoder
        .exact_hash
        .lookup(u64::from(key))
        .map(|entry| DecodedMarker {
            id: entry.id,
            rotation: entry.rotation,
            hamming_distance: 0,
        })
}

#[inline(always)]
fn sort_threshold_values(values: &mut [(u8, usize)]) {
    if values.len() <= 16 {
        let mut i = 1usize;
        while i < values.len() {
            let current = values[i];
            let mut j = i;
            while j > 0 && values[j - 1].0 > current.0 {
                values[j] = values[j - 1];
                j -= 1;
            }
            values[j] = current;
            i += 1;
        }
    } else {
        values.sort_unstable_by_key(|(value, _)| *value);
    }
}

fn decode_with_threshold(
    decoder: &QuadDecoder,
    values: &[u8],
    threshold: u8,
) -> Result<DecodedMarker, DecodeReject> {
    let byte_count = packed_marker_bytes(decoder.dictionary.marker_size);
    decoder.decode_packed_key(threshold_key_from_values(values, threshold, byte_count))
}

fn threshold_key_from_values(values: &[u8], threshold: u8, byte_count: usize) -> u64 {
    let mut key = 0u64;
    for (index, value) in values.iter().enumerate() {
        if *value >= threshold {
            key |= key_bit_for_index(index, byte_count);
        }
    }
    key
}

fn key_bit_for_index(index: usize, byte_count: usize) -> u64 {
    let byte_index = index / 8;
    if byte_index >= byte_count {
        return 0;
    }
    let bit_in_byte = 7 - (index & 7);
    1u64 << ((byte_count - 1 - byte_index) * 8 + bit_in_byte)
}

impl BitGrid {
    pub fn new(size: u8, bits: Vec<bool>) -> Result<Self, DecodeReject> {
        if bits.len() != size as usize * size as usize {
            return Err(DecodeReject::WrongSize {
                expected: size,
                actual: crate::dictionary::integer_sqrt(bits.len()) as u8,
            });
        }
        Ok(Self { size, bits })
    }

    pub fn from_marker(
        dictionary: &'static ArucoDictionary,
        id: u32,
        rotation: u8,
    ) -> Option<Self> {
        let marker = dictionary.marker_iter().find(|marker| marker.id == id)?;
        let bytes = marker.rotations.get(rotation as usize)?;
        Some(Self::from_packed_bytes(dictionary.marker_size, bytes))
    }

    pub fn size(&self) -> u8 {
        self.size
    }

    pub fn bit(&self, x: usize, y: usize) -> bool {
        self.bits[y * self.size as usize + x]
    }

    pub fn packed_bytes(&self) -> [u8; 7] {
        let mut packed = [0u8; 7];
        for (i, bit) in self.bits.iter().enumerate() {
            if *bit {
                packed[i / 8] |= 1 << (7 - (i % 8));
            }
        }
        packed
    }

    fn from_packed_bytes(size: u8, bytes: &[u8; 7]) -> Self {
        let len = size as usize * size as usize;
        let mut bits = Vec::with_capacity(len);
        for i in 0..len {
            bits.push(bytes[i / 8] & (1 << (7 - (i % 8))) != 0);
        }
        Self { size, bits }
    }
}

impl QuadDecoder {
    pub fn new(dictionary: &'static ArucoDictionary) -> Self {
        let exact_lookup = build_exact_lookup(dictionary);
        let exact_hash = ExactLookupHash::new(&exact_lookup);
        Self {
            dictionary,
            max_correction_bits: dictionary.max_correction_bits,
            exact_lookup,
            exact_hash,
        }
    }

    pub fn max_correction_bits(mut self, max_correction_bits: u8) -> Self {
        self.max_correction_bits = max_correction_bits;
        self
    }

    pub fn decode_packed_bytes(&self, bytes: [u8; 7]) -> Result<DecodedMarker, DecodeReject> {
        decode_packed_bytes_with_lookup(
            self.dictionary,
            self.max_correction_bits,
            &self.exact_lookup,
            bytes,
        )
    }

    fn decode_packed_key(&self, key: u64) -> Result<DecodedMarker, DecodeReject> {
        decode_packed_key_with_lookup_and_hash(
            self.dictionary,
            self.max_correction_bits,
            &self.exact_lookup,
            &self.exact_hash,
            key,
        )
    }

    pub fn decode_bits(&self, bits: &BitGrid) -> Result<DecodedMarker, DecodeReject> {
        if bits.size != self.dictionary.marker_size {
            return Err(DecodeReject::WrongSize {
                expected: self.dictionary.marker_size,
                actual: bits.size,
            });
        }
        self.decode_packed_bytes(bits.packed_bytes())
    }
}
pub fn decode_packed_bytes(
    dictionary: &ArucoDictionary,
    max_correction_bits: u8,
    candidate: [u8; 7],
) -> Result<DecodedMarker, DecodeReject> {
    let exact_lookup = build_exact_lookup(dictionary);
    decode_packed_bytes_with_lookup(dictionary, max_correction_bits, &exact_lookup, candidate)
}

fn decode_packed_bytes_with_lookup(
    dictionary: &ArucoDictionary,
    max_correction_bits: u8,
    exact_lookup: &[ExactLookupEntry],
    candidate: [u8; 7],
) -> Result<DecodedMarker, DecodeReject> {
    if dictionary.marker_len() == 0 {
        return Err(DecodeReject::EmptyDictionary);
    }
    let byte_count = packed_marker_bytes(dictionary.marker_size);
    let candidate_key = exact_lookup_key(candidate, byte_count);
    if !exact_lookup.is_empty() {
        return decode_packed_key_with_lookup(
            dictionary,
            max_correction_bits,
            exact_lookup,
            candidate_key,
        );
    }
    if max_correction_bits == 0 {
        for marker in dictionary.marker_iter() {
            for (rotation, marker_bytes) in marker.rotations.iter().enumerate() {
                if candidate[..byte_count] == marker_bytes[..byte_count] {
                    return Ok(DecodedMarker {
                        id: marker.id,
                        rotation: rotation as u8,
                        hamming_distance: 0,
                    });
                }
            }
        }
        return Err(DecodeReject::TooManyCorrections {
            best_distance: 1,
            max: 0,
        });
    }
    let mut best = DecodedMarker {
        id: 0,
        rotation: 0,
        hamming_distance: u8::MAX,
    };
    for marker in dictionary.marker_iter() {
        for (rotation, marker_bytes) in marker.rotations.iter().enumerate() {
            let distance = hamming_bytes(candidate, *marker_bytes, byte_count);
            if distance < best.hamming_distance {
                best = DecodedMarker {
                    id: marker.id,
                    rotation: rotation as u8,
                    hamming_distance: distance,
                };
                if distance == 0 {
                    return Ok(best);
                }
            }
        }
    }
    if best.hamming_distance > max_correction_bits {
        return Err(DecodeReject::TooManyCorrections {
            best_distance: best.hamming_distance,
            max: max_correction_bits,
        });
    }
    Ok(best)
}

fn decode_packed_key_with_lookup(
    dictionary: &ArucoDictionary,
    max_correction_bits: u8,
    exact_lookup: &[ExactLookupEntry],
    candidate_key: u64,
) -> Result<DecodedMarker, DecodeReject> {
    decode_packed_key_with_exact_hit(
        dictionary,
        max_correction_bits,
        exact_lookup,
        candidate_key,
        exact_lookup
            .binary_search_by_key(&candidate_key, |entry| entry.key)
            .ok()
            .map(|index| exact_lookup[index]),
    )
}

fn decode_packed_key_with_lookup_and_hash(
    dictionary: &ArucoDictionary,
    max_correction_bits: u8,
    exact_lookup: &[ExactLookupEntry],
    exact_hash: &ExactLookupHash,
    candidate_key: u64,
) -> Result<DecodedMarker, DecodeReject> {
    decode_packed_key_with_exact_hit(
        dictionary,
        max_correction_bits,
        exact_lookup,
        candidate_key,
        exact_hash.lookup(candidate_key),
    )
}

fn decode_packed_key_with_exact_hit(
    dictionary: &ArucoDictionary,
    max_correction_bits: u8,
    exact_lookup: &[ExactLookupEntry],
    candidate_key: u64,
    exact_hit: Option<ExactLookupEntry>,
) -> Result<DecodedMarker, DecodeReject> {
    if dictionary.marker_len() == 0 {
        return Err(DecodeReject::EmptyDictionary);
    }
    if let Some(entry) = exact_hit {
        return Ok(DecodedMarker {
            id: entry.id,
            rotation: entry.rotation,
            hamming_distance: 0,
        });
    }
    if max_correction_bits == 0 {
        return Err(DecodeReject::TooManyCorrections {
            best_distance: 1,
            max: 0,
        });
    }

    let mut best = DecodedMarker {
        id: 0,
        rotation: 0,
        hamming_distance: u8::MAX,
    };
    for entry in exact_lookup {
        let distance = (candidate_key ^ entry.key).count_ones() as u8;
        if distance < best.hamming_distance {
            best = DecodedMarker {
                id: entry.id,
                rotation: entry.rotation,
                hamming_distance: distance,
            };
            if distance == 0 {
                return Ok(best);
            }
        }
    }
    if best.hamming_distance > max_correction_bits {
        return Err(DecodeReject::TooManyCorrections {
            best_distance: best.hamming_distance,
            max: max_correction_bits,
        });
    }
    Ok(best)
}

impl ExactLookupHash {
    fn new(entries: &[ExactLookupEntry]) -> Self {
        if entries.is_empty() {
            return Self::default();
        }
        let slot_count = entries.len().saturating_mul(2).next_power_of_two().max(1);
        let mut table = Self {
            slots: vec![ExactLookupHashSlot::default(); slot_count],
            mask: slot_count - 1,
        };
        for entry in entries.iter().copied() {
            table.insert(entry);
        }
        table
    }

    #[inline(always)]
    fn lookup(&self, key: u64) -> Option<ExactLookupEntry> {
        if self.slots.is_empty() {
            return None;
        }
        let mut index = exact_hash_index(key) & self.mask;
        loop {
            let slot = &self.slots[index];
            if !slot.occupied {
                return None;
            }
            if slot.key == key {
                return Some(ExactLookupEntry {
                    key: slot.key,
                    id: slot.id,
                    rotation: slot.rotation,
                });
            }
            index = (index + 1) & self.mask;
        }
    }

    fn insert(&mut self, entry: ExactLookupEntry) {
        let mut index = exact_hash_index(entry.key) & self.mask;
        loop {
            let slot = &mut self.slots[index];
            if !slot.occupied {
                *slot = ExactLookupHashSlot {
                    key: entry.key,
                    id: entry.id,
                    rotation: entry.rotation,
                    occupied: true,
                };
                return;
            }
            if slot.key == entry.key {
                return;
            }
            index = (index + 1) & self.mask;
        }
    }
}

#[inline(always)]
fn exact_hash_index(key: u64) -> usize {
    key.wrapping_mul(0x9E37_79B9_7F4A_7C15) as usize
}

fn build_exact_lookup(dictionary: &ArucoDictionary) -> Vec<ExactLookupEntry> {
    let byte_count = packed_marker_bytes(dictionary.marker_size);
    let mut lookup = Vec::with_capacity(dictionary.marker_len().saturating_mul(4));
    for marker in dictionary.marker_iter() {
        for (rotation, marker_bytes) in marker.rotations.iter().enumerate() {
            lookup.push(ExactLookupEntry {
                key: exact_lookup_key(*marker_bytes, byte_count),
                id: marker.id,
                rotation: rotation as u8,
            });
        }
    }
    lookup.sort_unstable_by_key(|entry| entry.key);
    lookup
}

fn exact_lookup_key(bytes: [u8; 7], byte_count: usize) -> u64 {
    let mut key = 0u64;
    for byte in bytes.iter().take(byte_count) {
        key = (key << 8) | u64::from(*byte);
    }
    key
}
