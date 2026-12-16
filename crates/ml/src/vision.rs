//! Vision model pre-processing (letterbox resize & normalize) and
//! post-processing (YOLOv5/v8/v11 box decode + class-aware IoU NMS + Top-K
//! classification).
//!
//! All steady-state routines write into caller-owned slices / `Vec`s so warm
//! frames execute with **zero heap allocations**.

use alloc::vec::Vec;

use crate::quant::{QuantParams, exp_f32, sigmoid_f32};

/// Aspect-preserving letterbox resize geometry for mapping model-space boxes
/// back into original source-frame pixel coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LetterboxTransform {
    pub src_w: u32,
    pub src_h: u32,
    pub dst_w: u32,
    pub dst_h: u32,
    pub scale: f32,
    pub pad_x: f32,
    pub pad_y: f32,
}

impl LetterboxTransform {
    #[inline]
    pub fn compute(src_w: u32, src_h: u32, dst_w: u32, dst_h: u32) -> Self {
        let sw = src_w.max(1) as f32;
        let sh = src_h.max(1) as f32;
        let dw = dst_w.max(1) as f32;
        let dh = dst_h.max(1) as f32;
        let scale = (dw / sw).min(dh / sh);
        let new_w = sw * scale;
        let new_h = sh * scale;
        let pad_x = (dw - new_w) * 0.5;
        let pad_y = (dh - new_h) * 0.5;
        Self {
            src_w,
            src_h,
            dst_w,
            dst_h,
            scale,
            pad_x,
            pad_y,
        }
    }

    /// Maps an `[x1, y1, x2, y2]` box in letterboxed input coordinates back into
    /// clamped source image pixel coordinates.
    #[inline]
    pub fn map_box_to_source(self, x1: f32, y1: f32, x2: f32, y2: f32) -> [f32; 4] {
        let inv = if self.scale > 0.0 {
            1.0 / self.scale
        } else {
            1.0
        };
        let max_x = self.src_w as f32;
        let max_y = self.src_h as f32;
        let sx1 = ((x1 - self.pad_x) * inv).clamp(0.0, max_x);
        let sy1 = ((y1 - self.pad_y) * inv).clamp(0.0, max_y);
        let sx2 = ((x2 - self.pad_x) * inv).clamp(0.0, max_x);
        let sy2 = ((y2 - self.pad_y) * inv).clamp(0.0, max_y);
        [sx1.min(sx2), sy1.min(sy2), sx1.max(sx2), sy1.max(sy2)]
    }
}

/// Letterboxes an interleaved RGB8 buffer (`[src_h, src_w, 3]`) into an F32
/// NHWC tensor (`[dst_h, dst_w, 3]`, normalized to `[0.0, 1.0]`).
pub fn letterbox_rgb_to_f32(
    src_rgb: &[u8],
    src_w: u32,
    src_h: u32,
    dst_w: u32,
    dst_h: u32,
    pad_value: u8,
    dst: &mut [f32],
) -> LetterboxTransform {
    let tf = LetterboxTransform::compute(src_w, src_h, dst_w, dst_h);
    let pad_f = f32::from(pad_value) / 255.0;
    let inv_scale = if tf.scale > 0.0 { 1.0 / tf.scale } else { 1.0 };
    let sw = src_w as usize;
    let sh = src_h as usize;
    let dw = dst_w as usize;
    let dh = dst_h as usize;

    for y in 0..dh {
        let sy_f = (y as f32 + 0.5 - tf.pad_y) * inv_scale - 0.5;
        let inside_y = sy_f >= -0.5 && sy_f < sh as f32;
        let sy = if inside_y {
            (sy_f.max(0.0) as usize).min(sh.saturating_sub(1))
        } else {
            0
        };
        for x in 0..dw {
            let off = (y * dw + x) * 3;
            if !inside_y {
                dst[off] = pad_f;
                dst[off + 1] = pad_f;
                dst[off + 2] = pad_f;
                continue;
            }
            let sx_f = (x as f32 + 0.5 - tf.pad_x) * inv_scale - 0.5;
            if sx_f < -0.5 || sx_f >= sw as f32 {
                dst[off] = pad_f;
                dst[off + 1] = pad_f;
                dst[off + 2] = pad_f;
                continue;
            }
            let sx = (sx_f.max(0.0) as usize).min(sw.saturating_sub(1));
            let s_off = (sy * sw + sx) * 3;
            dst[off] = f32::from(src_rgb[s_off]) / 255.0;
            dst[off + 1] = f32::from(src_rgb[s_off + 1]) / 255.0;
            dst[off + 2] = f32::from(src_rgb[s_off + 2]) / 255.0;
        }
    }
    tf
}

/// Letterboxes an interleaved RGB8 buffer into a quantized INT8 NHWC tensor.
pub fn letterbox_rgb_to_i8(
    src_rgb: &[u8],
    src_w: u32,
    src_h: u32,
    dst_w: u32,
    dst_h: u32,
    pad_value: u8,
    quant: QuantParams,
    dst: &mut [i8],
) -> LetterboxTransform {
    let tf = LetterboxTransform::compute(src_w, src_h, dst_w, dst_h);
    let pad_q = quant.quantize_i8(f32::from(pad_value) / 255.0);
    let inv_scale = if tf.scale > 0.0 { 1.0 / tf.scale } else { 1.0 };
    let sw = src_w as usize;
    let sh = src_h as usize;
    let dw = dst_w as usize;
    let dh = dst_h as usize;

    // 256-entry LUT avoids per-pixel float division during quantization.
    let mut lut = [0i8; 256];
    for (v, slot) in lut.iter_mut().enumerate() {
        *slot = quant.quantize_i8(v as f32 / 255.0);
    }

    for y in 0..dh {
        let sy_f = (y as f32 + 0.5 - tf.pad_y) * inv_scale - 0.5;
        let inside_y = sy_f >= -0.5 && sy_f < sh as f32;
        let sy = if inside_y {
            (sy_f.max(0.0) as usize).min(sh.saturating_sub(1))
        } else {
            0
        };
        for x in 0..dw {
            let off = (y * dw + x) * 3;
            if !inside_y {
                dst[off] = pad_q;
                dst[off + 1] = pad_q;
                dst[off + 2] = pad_q;
                continue;
            }
            let sx_f = (x as f32 + 0.5 - tf.pad_x) * inv_scale - 0.5;
            if sx_f < -0.5 || sx_f >= sw as f32 {
                dst[off] = pad_q;
                dst[off + 1] = pad_q;
                dst[off + 2] = pad_q;
                continue;
            }
            let sx = (sx_f.max(0.0) as usize).min(sw.saturating_sub(1));
            let s_off = (sy * sw + sx) * 3;
            dst[off] = lut[usize::from(src_rgb[s_off])];
            dst[off + 1] = lut[usize::from(src_rgb[s_off + 1])];
            dst[off + 2] = lut[usize::from(src_rgb[s_off + 2])];
        }
    }
    tf
}

/// Zero-allocation letterbox from any host-readable Eidos `FrameRef` (`GREY`,
/// `R8`, `NV12`, `YUYV`, `UYVY`, `RGB3`/`RG24`, `BGR3`, `RGBA`, `BGRA`) into
/// an RGB8 buffer (`[dst_h, dst_w, 3]`) for downstream F32/U8/I8 tensor fill.
#[cfg(feature = "frame")]
pub fn letterbox_frame_ref_to_rgb_u8(
    frame: eidos_core::FrameRef<'_>,
    dst_w: u32,
    dst_h: u32,
    pad_value: u8,
    dst_rgb: &mut [u8],
) -> Result<LetterboxTransform, crate::backend::MlError> {
    let res = frame.format().resolution;
    let tf = LetterboxTransform::compute(res.width.get(), res.height.get(), dst_w, dst_h);
    let inv_scale = if tf.scale > 0.0 { 1.0 / tf.scale } else { 1.0 };
    sample_frame_ref_to_rgb_u8(
        frame,
        dst_w,
        dst_h,
        pad_value,
        [inv_scale, inv_scale],
        [tf.pad_x, tf.pad_y],
        dst_rgb,
    )?;
    Ok(tf)
}

/// Zero-allocation stretch resize (aspect not kept, no padding) of any host-readable Eidos
/// `FrameRef` (the formats [`letterbox_frame_ref_to_rgb_u8`] reads) into an RGB8 buffer
/// (`[dst_h, dst_w, 3]`), nearest sample. A box normalised to the input maps back to the
/// source as `x * src_w`, `y * src_h`.
#[cfg(feature = "frame")]
pub fn resize_frame_ref_to_rgb_u8(
    frame: eidos_core::FrameRef<'_>,
    dst_w: u32,
    dst_h: u32,
    dst_rgb: &mut [u8],
) -> Result<(), crate::backend::MlError> {
    let res = frame.format().resolution;
    let sx = res.width.get() as f32 / dst_w.max(1) as f32;
    let sy = res.height.get() as f32 / dst_h.max(1) as f32;
    sample_frame_ref_to_rgb_u8(frame, dst_w, dst_h, 0, [sx, sy], [0.0, 0.0], dst_rgb)
}

/// Fills `dst_rgb` (`[dst_h, dst_w, 3]`) with nearest samples of `frame`: output pixel
/// `(x, y)` reads source `((x + 0.5 - pad_x) * inv_scale[0] - 0.5, ...)`, and `pad_value`
/// where that falls outside the source.
#[cfg(feature = "frame")]
fn sample_frame_ref_to_rgb_u8(
    frame: eidos_core::FrameRef<'_>,
    dst_w: u32,
    dst_h: u32,
    pad_value: u8,
    inv_scale: [f32; 2],
    pad: [f32; 2],
    dst_rgb: &mut [u8],
) -> Result<(), crate::backend::MlError> {
    use crate::backend::MlError;
    use eidos_core::FourCc;

    let fmt = frame.format();
    let src_w = fmt.resolution.width.get();
    let src_h = fmt.resolution.height.get();
    let [inv_sx, inv_sy] = inv_scale;
    let [pad_x, pad_y] = pad;
    let need = (dst_w as usize) * (dst_h as usize) * 3;
    if dst_rgb.len() < need {
        return Err(MlError::ShapeMismatch(
            "letterbox destination buffer too small",
        ));
    }

    let planes = frame.planes();
    let p0 = planes
        .first()
        .ok_or(MlError::InvalidFormat("input frame has no planes"))?;
    let data = p0.data();
    let stride = p0.stride();
    let code = fmt.code;

    let sw = src_w as usize;
    let sh = src_h as usize;
    let dw = dst_w as usize;
    let dh = dst_h as usize;

    // Precompute source X index LUT once (stack `[u32; 1024]`) and hoist the
    // pixel format dispatch outside the `(y, x)` inner loop.
    if dw <= 1024 {
        let mut sx_lut = [u32::MAX; 1024];
        let mut x_start = dw;
        let mut x_end = 0usize;
        for (x, slot) in sx_lut[..dw].iter_mut().enumerate() {
            let sx_f = (x as f32 + 0.5 - pad_x) * inv_sx - 0.5;
            if sx_f >= -0.5 && sx_f < sw as f32 {
                *slot = (sx_f.max(0.0) as usize).min(sw.saturating_sub(1)) as u32;
                if x_start == dw {
                    x_start = x;
                }
                x_end = x + 1;
            }
        }
        let sx_valid = &sx_lut[x_start..x_end];
        for y in 0..dh {
            let dst_row = &mut dst_rgb[y * dw * 3..(y + 1) * dw * 3];
            let sy_f = (y as f32 + 0.5 - pad_y) * inv_sy - 0.5;
            if sy_f < -0.5 || sy_f >= sh as f32 {
                dst_row.fill(pad_value);
                continue;
            }
            if x_start > 0 {
                dst_row[..x_start * 3].fill(pad_value);
            }
            if x_end < dw {
                dst_row[x_end * 3..].fill(pad_value);
            }
            let sy = (sy_f.max(0.0) as usize).min(sh.saturating_sub(1));
            let row_off = sy * stride;
            let dst_mid = &mut dst_row[x_start * 3..x_end * 3];
            match code {
                FourCc::RG24 | FourCc::RGB3 => {
                    for (i, &sx_u) in sx_valid.iter().enumerate() {
                        let o = row_off + (sx_u as usize) * 3;
                        let d = i * 3;
                        dst_mid[d] = data[o];
                        dst_mid[d + 1] = data[o + 1];
                        dst_mid[d + 2] = data[o + 2];
                    }
                }
                FourCc::BGR3 => {
                    for (i, &sx_u) in sx_valid.iter().enumerate() {
                        let o = row_off + (sx_u as usize) * 3;
                        let d = i * 3;
                        dst_mid[d] = data[o + 2];
                        dst_mid[d + 1] = data[o + 1];
                        dst_mid[d + 2] = data[o];
                    }
                }
                FourCc::RGBA => {
                    for (i, &sx_u) in sx_valid.iter().enumerate() {
                        let o = row_off + (sx_u as usize) * 4;
                        let d = i * 3;
                        dst_mid[d] = data[o];
                        dst_mid[d + 1] = data[o + 1];
                        dst_mid[d + 2] = data[o + 2];
                    }
                }
                FourCc::BGRA => {
                    for (i, &sx_u) in sx_valid.iter().enumerate() {
                        let o = row_off + (sx_u as usize) * 4;
                        let d = i * 3;
                        dst_mid[d] = data[o + 2];
                        dst_mid[d + 1] = data[o + 1];
                        dst_mid[d + 2] = data[o];
                    }
                }
                FourCc::YUYV => {
                    for (i, &sx_u) in sx_valid.iter().enumerate() {
                        let sx = sx_u as usize;
                        let pair = row_off + (sx & !1) * 2;
                        let yv = i32::from(data[row_off + sx * 2]);
                        let u = i32::from(data[pair + 1]) - 128;
                        let v = i32::from(data[pair + 3]) - 128;
                        let [r, g, b] = yuv_to_rgb(yv, u, v);
                        let d = i * 3;
                        dst_mid[d] = r;
                        dst_mid[d + 1] = g;
                        dst_mid[d + 2] = b;
                    }
                }
                FourCc::UYVY => {
                    for (i, &sx_u) in sx_valid.iter().enumerate() {
                        let sx = sx_u as usize;
                        let pair = row_off + (sx & !1) * 2;
                        let u = i32::from(data[pair]) - 128;
                        let v = i32::from(data[pair + 2]) - 128;
                        let yv = i32::from(data[row_off + sx * 2 + 1]);
                        let [r, g, b] = yuv_to_rgb(yv, u, v);
                        let d = i * 3;
                        dst_mid[d] = r;
                        dst_mid[d + 1] = g;
                        dst_mid[d + 2] = b;
                    }
                }
                _ => {
                    for (i, &sx_u) in sx_valid.iter().enumerate() {
                        let luma = data[row_off + sx_u as usize];
                        let d = i * 3;
                        dst_mid[d] = luma;
                        dst_mid[d + 1] = luma;
                        dst_mid[d + 2] = luma;
                    }
                }
            }
        }
        return Ok(());
    }

    for y in 0..dh {
        let sy_f = (y as f32 + 0.5 - pad_y) * inv_sy - 0.5;
        let inside_y = sy_f >= -0.5 && sy_f < sh as f32;
        let sy = if inside_y {
            (sy_f.max(0.0) as usize).min(sh.saturating_sub(1))
        } else {
            0
        };
        let row_off = sy * stride;
        for x in 0..dw {
            let out_off = (y * dw + x) * 3;
            if !inside_y {
                dst_rgb[out_off] = pad_value;
                dst_rgb[out_off + 1] = pad_value;
                dst_rgb[out_off + 2] = pad_value;
                continue;
            }
            let sx_f = (x as f32 + 0.5 - pad_x) * inv_sx - 0.5;
            if sx_f < -0.5 || sx_f >= sw as f32 {
                dst_rgb[out_off] = pad_value;
                dst_rgb[out_off + 1] = pad_value;
                dst_rgb[out_off + 2] = pad_value;
                continue;
            }
            let sx = (sx_f.max(0.0) as usize).min(sw.saturating_sub(1));
            let [r, g, b] = match code {
                FourCc::RG24 | FourCc::RGB3 => {
                    let o = row_off + sx * 3;
                    [data[o], data[o + 1], data[o + 2]]
                }
                FourCc::BGR3 => {
                    let o = row_off + sx * 3;
                    [data[o + 2], data[o + 1], data[o]]
                }
                FourCc::RGBA => {
                    let o = row_off + sx * 4;
                    [data[o], data[o + 1], data[o + 2]]
                }
                FourCc::BGRA => {
                    let o = row_off + sx * 4;
                    [data[o + 2], data[o + 1], data[o]]
                }
                FourCc::YUYV => {
                    let pair = row_off + (sx & !1) * 2;
                    let yv = i32::from(data[row_off + sx * 2]);
                    let u = i32::from(data[pair + 1]) - 128;
                    let v = i32::from(data[pair + 3]) - 128;
                    yuv_to_rgb(yv, u, v)
                }
                FourCc::UYVY => {
                    let pair = row_off + (sx & !1) * 2;
                    let u = i32::from(data[pair]) - 128;
                    let v = i32::from(data[pair + 2]) - 128;
                    let yv = i32::from(data[row_off + sx * 2 + 1]);
                    yuv_to_rgb(yv, u, v)
                }
                _ => {
                    // GREY, R8, NV12/I420 Y plane fallback.
                    let luma = data[row_off + sx];
                    [luma, luma, luma]
                }
            };
            dst_rgb[out_off] = r;
            dst_rgb[out_off + 1] = g;
            dst_rgb[out_off + 2] = b;
        }
    }
    Ok(())
}

#[cfg(feature = "frame")]
#[inline(always)]
fn yuv_to_rgb(y: i32, u: i32, v: i32) -> [u8; 3] {
    let r = (y + ((359 * v) >> 8)).clamp(0, 255) as u8;
    let g = (y - ((88 * u + 183 * v) >> 8)).clamp(0, 255) as u8;
    let b = (y + ((454 * u) >> 8)).clamp(0, 255) as u8;
    [r, g, b]
}

// ---------------------------------------------------------------------------
// 2D Detection & Classification Output Types + YOLO Decode + NMS
// ---------------------------------------------------------------------------

/// 2D object detection in source-image pixel coordinates (`xyxy`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Detection2d {
    pub class_id: u32,
    pub confidence: f32,
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
}

/// Single top-K classification score.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClassScore {
    pub class_id: u32,
    pub confidence: f32,
}

/// Supported YOLO head tensor layouts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum YoloFormat {
    /// Infers YOLOv8/v11 (`[1, 4+C, N]` or `[4+C, N]`) vs YOLOv5 (`[1, N, 5+C]`).
    #[default]
    Auto,
    /// YOLOv5 `[N, 5 + C]` (`cx, cy, w, h, obj_conf, cls_0..cls_{C-1}`).
    YoloV5,
    /// YOLOv8 / YOLO11 `[4 + C, N]` (`cx, cy, w, h, cls_0..cls_{C-1}`, channels-first).
    YoloV8ChannelsFirst,
    /// YOLOv8 / YOLO11 `[N, 4 + C]` (proposals-first).
    YoloV8ProposalsFirst,
}

/// Intersection-over-Union of two `[x1, y1, x2, y2]` boxes.
#[inline]
pub fn box_iou(a: &Detection2d, b: &Detection2d) -> f32 {
    let ix1 = a.x1.max(b.x1);
    let iy1 = a.y1.max(b.y1);
    let ix2 = a.x2.min(b.x2);
    let iy2 = a.y2.min(b.y2);
    let iw = (ix2 - ix1).max(0.0);
    let ih = (iy2 - iy1).max(0.0);
    let inter = iw * ih;
    if inter <= 0.0 {
        return 0.0;
    }
    let area_a = (a.x2 - a.x1).max(0.0) * (a.y2 - a.y1).max(0.0);
    let area_b = (b.x2 - b.x1).max(0.0) * (b.y2 - b.y1).max(0.0);
    let denom = area_a + area_b - inter;
    if denom > 0.0 { inter / denom } else { 0.0 }
}

/// Class-aware Non-Maximum Suppression (NMS), writing surviving detections into
/// `out` without extra allocations once `candidates` and `out` have capacity.
pub fn nms_into(
    candidates: &mut [Detection2d],
    iou_threshold: f32,
    max_detections: usize,
    out: &mut Vec<Detection2d>,
) {
    out.clear();
    if candidates.is_empty() || max_detections == 0 {
        return;
    }
    candidates.sort_unstable_by(|a, b| b.confidence.total_cmp(&a.confidence));
    for cand in candidates.iter() {
        let mut suppressed = false;
        for kept in out.iter() {
            if kept.class_id == cand.class_id && box_iou(kept, cand) > iou_threshold {
                suppressed = true;
                break;
            }
        }
        if !suppressed {
            out.push(*cand);
            if out.len() >= max_detections {
                break;
            }
        }
    }
}

/// Decodes a YOLOv5 / YOLOv8 / YOLO11 F32 output tensor (`shape` with 2 or 3
/// dimensions, e.g. `[1, 84, 8400]`, `[84, 8400]`, `[1, 25200, 85]`), applies
/// confidence filtering, inverse-letterbox mapping, and class-aware IoU NMS.
///
/// Reuses `scratch` and `out` for zero steady-state heap allocations.
pub fn decode_yolo_f32_into(
    data: &[f32],
    shape: &[usize],
    format: YoloFormat,
    letterbox: LetterboxTransform,
    conf_threshold: f32,
    iou_threshold: f32,
    max_detections: usize,
    scratch: &mut Vec<Detection2d>,
    out: &mut Vec<Detection2d>,
) {
    scratch.clear();
    out.clear();

    // Collapse optional leading batch dim of 1.
    let (d0, d1) = match shape {
        [1, a, b] => (*a, *b),
        [a, b] => (*a, *b),
        _ => return,
    };
    if d0 == 0 || d1 == 0 || data.len() < d0 * d1 {
        return;
    }

    let resolved = match format {
        YoloFormat::Auto => {
            // Heuristic: YOLOv8/v11 outputs [4+C, N] where 4+C < N (e.g. 84 x 8400).
            if d0 < d1 && d0 >= 5 {
                YoloFormat::YoloV8ChannelsFirst
            } else {
                YoloFormat::YoloV8ProposalsFirst
            }
        }
        other => other,
    };

    let dst_w = letterbox.dst_w as f32;
    let dst_h = letterbox.dst_h as f32;

    match resolved {
        YoloFormat::YoloV8ChannelsFirst => {
            // Layout: [4 + C, N]
            if d0 < 5 {
                return;
            }
            let num_classes = d0 - 4;
            let n = d1;
            for i in 0..n {
                let mut best_c = 0u32;
                let mut best_score = 0.0f32;
                for c in 0..num_classes {
                    let s = data[(4 + c) * n + i];
                    if s > best_score {
                        best_score = s;
                        best_c = c as u32;
                    }
                }
                if best_score < conf_threshold || !best_score.is_finite() {
                    continue;
                }
                let mut cx = data[i];
                let mut cy = data[n + i];
                let mut bw = data[2 * n + i];
                let mut bh = data[3 * n + i];
                // Support both normalized [0..1] and pixel-space [0..dst_w] outputs.
                if cx <= 1.5 && cy <= 1.5 && bw <= 1.5 && bh <= 1.5 {
                    cx *= dst_w;
                    cy *= dst_h;
                    bw *= dst_w;
                    bh *= dst_h;
                }
                let [x1, y1, x2, y2] = letterbox.map_box_to_source(
                    cx - bw * 0.5,
                    cy - bh * 0.5,
                    cx + bw * 0.5,
                    cy + bh * 0.5,
                );
                if x2 > x1 && y2 > y1 {
                    scratch.push(Detection2d {
                        class_id: best_c,
                        confidence: best_score,
                        x1,
                        y1,
                        x2,
                        y2,
                    });
                }
            }
        }
        YoloFormat::YoloV8ProposalsFirst => {
            // Layout: [N, 4 + C]
            if d1 < 5 {
                return;
            }
            let num_classes = d1 - 4;
            let n = d0;
            for i in 0..n {
                let row = &data[i * d1..(i + 1) * d1];
                let mut best_c = 0u32;
                let mut best_score = 0.0f32;
                for c in 0..num_classes {
                    let s = row[4 + c];
                    if s > best_score {
                        best_score = s;
                        best_c = c as u32;
                    }
                }
                if best_score < conf_threshold || !best_score.is_finite() {
                    continue;
                }
                let (mut cx, mut cy, mut bw, mut bh) = (row[0], row[1], row[2], row[3]);
                if cx <= 1.5 && cy <= 1.5 && bw <= 1.5 && bh <= 1.5 {
                    cx *= dst_w;
                    cy *= dst_h;
                    bw *= dst_w;
                    bh *= dst_h;
                }
                let [x1, y1, x2, y2] = letterbox.map_box_to_source(
                    cx - bw * 0.5,
                    cy - bh * 0.5,
                    cx + bw * 0.5,
                    cy + bh * 0.5,
                );
                if x2 > x1 && y2 > y1 {
                    scratch.push(Detection2d {
                        class_id: best_c,
                        confidence: best_score,
                        x1,
                        y1,
                        x2,
                        y2,
                    });
                }
            }
        }
        YoloFormat::YoloV5 => {
            // Layout: [N, 5 + C] with objectness at col 4.
            if d1 < 6 {
                return;
            }
            let num_classes = d1 - 5;
            let n = d0;
            for i in 0..n {
                let row = &data[i * d1..(i + 1) * d1];
                let obj = row[4];
                if obj < conf_threshold || !obj.is_finite() {
                    continue;
                }
                let mut best_c = 0u32;
                let mut best_cls = 0.0f32;
                for c in 0..num_classes {
                    let s = row[5 + c];
                    if s > best_cls {
                        best_cls = s;
                        best_c = c as u32;
                    }
                }
                let score = obj * best_cls;
                if score < conf_threshold || !score.is_finite() {
                    continue;
                }
                let (mut cx, mut cy, mut bw, mut bh) = (row[0], row[1], row[2], row[3]);
                if cx <= 1.5 && cy <= 1.5 && bw <= 1.5 && bh <= 1.5 {
                    cx *= dst_w;
                    cy *= dst_h;
                    bw *= dst_w;
                    bh *= dst_h;
                }
                let [x1, y1, x2, y2] = letterbox.map_box_to_source(
                    cx - bw * 0.5,
                    cy - bh * 0.5,
                    cx + bw * 0.5,
                    cy + bh * 0.5,
                );
                if x2 > x1 && y2 > y1 {
                    scratch.push(Detection2d {
                        class_id: best_c,
                        confidence: score,
                        x1,
                        y1,
                        x2,
                        y2,
                    });
                }
            }
        }
        YoloFormat::Auto => unreachable!(),
    }

    nms_into(scratch, iou_threshold, max_detections, out);
}

/// Decodes an F32 classification logit or probability vector into the top-K
/// highest-scoring classes (zero warm heap allocations).
pub fn decode_topk_f32_into(
    scores: &[f32],
    top_k: usize,
    apply_softmax: bool,
    out: &mut Vec<ClassScore>,
) {
    out.clear();
    if scores.is_empty() || top_k == 0 {
        return;
    }
    let k = top_k.min(scores.len());

    // Optional numerically stable softmax normalization.
    let (max_v, inv_sum) = if apply_softmax {
        let mut mv = f32::NEG_INFINITY;
        for &v in scores {
            if v.is_finite() && v > mv {
                mv = v;
            }
        }
        let mut sum = 0.0f32;
        for &v in scores {
            if v.is_finite() {
                sum += exp_f32(v - mv);
            }
        }
        (mv, if sum > 0.0 { 1.0 / sum } else { 0.0 })
    } else {
        (0.0, 1.0)
    };

    for (idx, &raw) in scores.iter().enumerate() {
        let conf = if !raw.is_finite() {
            0.0
        } else if apply_softmax {
            exp_f32(raw - max_v) * inv_sum
        } else {
            raw
        };
        if out.len() < k {
            out.push(ClassScore {
                class_id: idx as u32,
                confidence: conf,
            });
            // Keep descending order via tiny insertion step (k is typically <= 10).
            let mut j = out.len() - 1;
            while j > 0 && out[j].confidence > out[j - 1].confidence {
                out.swap(j, j - 1);
                j -= 1;
            }
        } else if conf > out[k - 1].confidence {
            out[k - 1] = ClassScore {
                class_id: idx as u32,
                confidence: conf,
            };
            let mut j = k - 1;
            while j > 0 && out[j].confidence > out[j - 1].confidence {
                out.swap(j, j - 1);
                j -= 1;
            }
        }
    }
}

/// Decodes a quantized INT8 classification vector into the top-K classes.
pub fn decode_topk_i8_into(
    scores: &[i8],
    quant: QuantParams,
    top_k: usize,
    apply_softmax: bool,
    scratch: &mut Vec<f32>,
    out: &mut Vec<ClassScore>,
) {
    scratch.clear();
    for &q in scores {
        scratch.push(quant.dequantize_i8(q));
    }
    decode_topk_f32_into(scratch, top_k, apply_softmax, out);
}

/// Convenience helper for converting sigmoid logits in-place.
#[inline]
pub fn apply_sigmoid_in_place(data: &mut [f32]) {
    for v in data.iter_mut() {
        *v = sigmoid_f32(*v);
    }
}
