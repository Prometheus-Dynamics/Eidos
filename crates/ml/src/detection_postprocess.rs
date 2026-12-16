//! The `TFLite_Detection_PostProcess` custom operator: SSD-style box decoding against anchors
//! and non-maximum suppression, as single-shot detectors (SSD MobileNet, EfficientDet-Lite)
//! end their graphs with.
//!
//! Inputs: box encodings `[1, N, ≥4]` (`ty, tx, th, tw`), class scores `[1, N, C + 1]` (or
//! `[1, N, C]`; the extra leading column is the background and is skipped) and anchors
//! `[N, 4]` (`ycenter, xcenter, h, w`). A box decodes as
//!
//! ```text
//! ycenter = ty / y_scale * ha + ya        h = exp(th / h_scale) * ha
//! xcenter = tx / x_scale * wa + xa        w = exp(tw / w_scale) * wa
//! ```
//!
//! to `ymin, xmin, ymax, xmax` (normalised, not clamped). Outputs (all `f32`): boxes
//! `[1, M, 4]`, classes `[1, M]` (0-based, background dropped), scores `[1, M]` and the count
//! `[1]`, with `M = max_detections * max_classes_per_detection`; slots past the count are zero.
//!
//! Two suppressions, as the options choose:
//!
//! - **fast** (`use_regular_nms = false`): each anchor keeps its `max_classes_per_detection`
//!   best classes; one class-agnostic NMS runs over the anchors' best scores and keeps at most
//!   `max_detections` anchors; each kept anchor emits its classes, best first.
//! - **regular** (`use_regular_nms = true`): NMS runs per class (at most `detections_per_class`
//!   per class), and the best `max_detections` of all classes' survivors are kept.
//!
//! Each NMS keeps the scores at or above `nms_score_threshold`, visits them best first and
//! drops any later box whose IoU with a kept box is above `nms_iou_threshold` (a box with no
//! area overlaps nothing). Equal scores resolve to the earlier anchor (or the earlier class).
//! The semantics follow the reference TFLite kernel; the code is Eidos's own.
//!
//! [`detection_postprocess`] runs with no heap allocation once its
//! [`DetectionPostProcessScratch`] has been [reserved](DetectionPostProcessScratch::reserve).

use alloc::vec::Vec;

use crate::backend::MlError;
use crate::flexbuffer::FlexMap;
use crate::quant::exp_f32;

/// `custom_code` of the operator.
pub const DETECTION_POSTPROCESS_CUSTOM_OP: &str = "TFLite_Detection_PostProcess";

/// `detections_per_class` when the options leave it out (as the reference kernel does).
const DEFAULT_DETECTIONS_PER_CLASS: usize = 100;

/// The operator's options, read from its FlexBuffer `custom_options`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DetectionPostProcessParams {
    pub max_detections: usize,
    pub max_classes_per_detection: usize,
    pub detections_per_class: usize,
    pub use_regular_nms: bool,
    pub nms_score_threshold: f32,
    pub nms_iou_threshold: f32,
    pub num_classes: usize,
    pub y_scale: f32,
    pub x_scale: f32,
    pub h_scale: f32,
    pub w_scale: f32,
}

impl DetectionPostProcessParams {
    /// Reads the options map. `detections_per_class` (default 100) and `use_regular_nms`
    /// (default `false`) may be absent; the other keys are required, counts must be positive
    /// and the scales non-zero.
    pub fn from_custom_options(bytes: &[u8]) -> Result<Self, MlError> {
        let map = FlexMap::from_root(bytes)?;
        let need = |key: &'static str| {
            map.get(key)?.ok_or(MlError::InvalidFormat(
                "detection postprocess option missing",
            ))
        };
        let count = |key: &'static str| -> Result<usize, MlError> {
            let v = need(key)?.as_i64()?;
            usize::try_from(v)
                .ok()
                .filter(|&v| v > 0)
                .ok_or(MlError::InvalidFormat(
                    "detection postprocess count option not positive",
                ))
        };
        let float = |key: &'static str| -> Result<f32, MlError> { Ok(need(key)?.as_f64()? as f32) };
        let scale = |key: &'static str| -> Result<f32, MlError> {
            let v = float(key)?;
            if v == 0.0 || !v.is_finite() {
                return Err(MlError::InvalidFormat(
                    "detection postprocess scale is zero or not finite",
                ));
            }
            Ok(v)
        };
        let detections_per_class = match map.get("detections_per_class")? {
            Some(v) if !v.is_null() => usize::try_from(v.as_i64()?).ok().filter(|&v| v > 0).ok_or(
                MlError::InvalidFormat("detection postprocess count option not positive"),
            )?,
            _ => DEFAULT_DETECTIONS_PER_CLASS,
        };
        let use_regular_nms = match map.get("use_regular_nms")? {
            Some(v) => v.as_bool()?,
            None => false,
        };
        Ok(Self {
            max_detections: count("max_detections")?,
            max_classes_per_detection: count("max_classes_per_detection")?,
            detections_per_class,
            use_regular_nms,
            nms_score_threshold: float("nms_score_threshold")?,
            nms_iou_threshold: float("nms_iou_threshold")?,
            num_classes: count("num_classes")?,
            y_scale: scale("y_scale")?,
            x_scale: scale("x_scale")?,
            h_scale: scale("h_scale")?,
            w_scale: scale("w_scale")?,
        })
    }

    /// `M`: the number of detection slots in each output.
    #[inline]
    pub fn output_slots(&self) -> usize {
        self.max_detections
            .saturating_mul(self.max_classes_per_detection)
    }

    /// Classes each anchor contributes in the fast mode.
    #[inline]
    fn classes_per_anchor(&self) -> usize {
        self.max_classes_per_detection.min(self.num_classes)
    }
}

/// Working storage for [`detection_postprocess`]. Reserve it once for the model's shapes and
/// every later call reuses it.
#[derive(Clone, Debug, Default)]
pub struct DetectionPostProcessScratch {
    /// Decoded boxes, `ymin, xmin, ymax, xmax` per anchor.
    decoded: Vec<[f32; 4]>,
    /// One score per anchor: its best (fast) or the current class's (regular).
    anchor_scores: Vec<f32>,
    /// Fast mode: each anchor's best classes, best first.
    anchor_classes: Vec<u32>,
    /// One NMS: anchors at or above the score threshold, sorted best first.
    order: Vec<u32>,
    /// One NMS: whether each entry of `order` is still a candidate.
    active: Vec<bool>,
    /// One NMS: the anchors kept.
    selected: Vec<u32>,
    /// Regular mode: kept `(anchor, class)` pairs and their scores, best first.
    kept: Vec<(u32, u32)>,
    kept_scores: Vec<f32>,
    merge_order: Vec<u32>,
    merge_tmp: Vec<((u32, u32), f32)>,
}

impl DetectionPostProcessScratch {
    /// Reserves room for `num_anchors` anchors under `params`, so later calls of that size
    /// allocate nothing.
    pub fn reserve(&mut self, num_anchors: usize, params: &DetectionPostProcessParams) {
        let per_class = params.detections_per_class;
        let merged = params.max_detections.saturating_add(per_class);
        grow(&mut self.decoded, num_anchors);
        grow(&mut self.anchor_scores, num_anchors);
        grow(
            &mut self.anchor_classes,
            num_anchors.saturating_mul(params.classes_per_anchor()),
        );
        grow(&mut self.order, num_anchors);
        grow(&mut self.active, num_anchors);
        grow(
            &mut self.selected,
            params.max_detections.max(per_class).min(num_anchors),
        );
        grow(&mut self.kept, merged);
        grow(&mut self.kept_scores, merged);
        grow(&mut self.merge_order, merged);
        grow(&mut self.merge_tmp, merged);
    }
}

fn grow<T>(v: &mut Vec<T>, n: usize) {
    v.reserve(n.saturating_sub(v.len()));
}

/// The operator's inputs, dequantized to `f32`.
#[derive(Clone, Copy, Debug)]
pub struct DetectionPostProcessInputs<'a> {
    /// `[N, box_code_size]` box encodings (`ty, tx, th, tw`, then any extra values).
    pub box_encodings: &'a [f32],
    /// Values per anchor in `box_encodings` (at least 4).
    pub box_code_size: usize,
    /// `[N, classes_with_background]` class scores.
    pub class_scores: &'a [f32],
    /// Score columns per anchor: `num_classes`, or `num_classes + 1` with a background column
    /// first.
    pub classes_with_background: usize,
    /// `[N, 4]` anchors (`ycenter, xcenter, h, w`).
    pub anchors: &'a [f32],
}

/// The operator's outputs: `boxes` holds `4 * M` values, `classes` and `scores` `M` each.
#[derive(Debug)]
pub struct DetectionPostProcessOutputs<'a> {
    pub boxes: &'a mut [f32],
    pub classes: &'a mut [f32],
    pub scores: &'a mut [f32],
}

/// Decodes the boxes, runs the NMS the options choose and writes the detections best first
/// into `out` (slots past the count zeroed). Returns the number of detections.
pub fn detection_postprocess(
    params: &DetectionPostProcessParams,
    input: DetectionPostProcessInputs<'_>,
    scratch: &mut DetectionPostProcessScratch,
    out: DetectionPostProcessOutputs<'_>,
) -> Result<usize, MlError> {
    let num_anchors = input.anchors.len() / 4;
    let ncwb = input.classes_with_background;
    if !input.anchors.len().is_multiple_of(4) {
        return Err(MlError::ShapeMismatch("anchors must be [N, 4]"));
    }
    if input.box_code_size < 4 || input.box_encodings.len() != num_anchors * input.box_code_size {
        return Err(MlError::ShapeMismatch(
            "box encodings must be [N, >=4] with N anchors",
        ));
    }
    if ncwb < params.num_classes
        || ncwb > params.num_classes + 1
        || input.class_scores.len() != num_anchors * ncwb
    {
        return Err(MlError::ShapeMismatch(
            "class scores must be [N, num_classes (+1 background)]",
        ));
    }
    if u32::try_from(num_anchors).is_err() || u32::try_from(params.num_classes).is_err() {
        return Err(MlError::ShapeMismatch("too many anchors or classes"));
    }
    let slots = params.output_slots();
    if out.boxes.len() < slots * 4 || out.classes.len() < slots || out.scores.len() < slots {
        return Err(MlError::ShapeMismatch(
            "detection postprocess outputs smaller than max_detections * max_classes",
        ));
    }

    decode_boxes(params, &input, num_anchors, &mut scratch.decoded);

    out.boxes.fill(0.0);
    out.classes.fill(0.0);
    out.scores.fill(0.0);
    let count = if params.use_regular_nms {
        regular_nms(params, &input, num_anchors, scratch, out)
    } else {
        fast_nms(params, &input, num_anchors, scratch, out)
    };
    Ok(count)
}

fn decode_boxes(
    params: &DetectionPostProcessParams,
    input: &DetectionPostProcessInputs<'_>,
    num_anchors: usize,
    decoded: &mut Vec<[f32; 4]>,
) {
    decoded.clear();
    let code = input.box_code_size;
    for i in 0..num_anchors {
        let e = &input.box_encodings[i * code..i * code + 4];
        let a = &input.anchors[i * 4..i * 4 + 4];
        let (ya, xa, ha, wa) = (a[0], a[1], a[2], a[3]);
        let yc = e[0] / params.y_scale * ha + ya;
        let xc = e[1] / params.x_scale * wa + xa;
        let half_h = 0.5 * exp_f32(e[2] / params.h_scale) * ha;
        let half_w = 0.5 * exp_f32(e[3] / params.w_scale) * wa;
        decoded.push([yc - half_h, xc - half_w, yc + half_h, xc + half_w]);
    }
}

/// IoU of two `ymin, xmin, ymax, xmax` boxes; 0 when either has no area.
#[inline]
fn iou(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    let area_a = (a[2] - a[0]) * (a[3] - a[1]);
    let area_b = (b[2] - b[0]) * (b[3] - b[1]);
    if area_a <= 0.0 || area_b <= 0.0 {
        return 0.0;
    }
    let ih = (a[2].min(b[2]) - a[0].max(b[0])).max(0.0);
    let iw = (a[3].min(b[3]) - a[1].max(b[1])).max(0.0);
    let inter = ih * iw;
    inter / (area_a + area_b - inter)
}

/// One single-class NMS over `scores` (one per anchor), keeping at most `max_out` anchors in
/// `selected`, best first.
fn single_class_nms(
    params: &DetectionPostProcessParams,
    decoded: &[[f32; 4]],
    scores: &[f32],
    max_out: usize,
    order: &mut Vec<u32>,
    active: &mut Vec<bool>,
    selected: &mut Vec<u32>,
) {
    selected.clear();
    order.clear();
    for (i, &s) in scores.iter().enumerate() {
        if s >= params.nms_score_threshold {
            order.push(i as u32);
        }
    }
    // Best first; equal scores keep anchor order (a stable sort, without its buffer).
    order.sort_unstable_by(|&a, &b| {
        scores[b as usize]
            .total_cmp(&scores[a as usize])
            .then(a.cmp(&b))
    });
    let n = order.len();
    let want = n.min(max_out);
    active.clear();
    active.resize(n, true);
    let mut remaining = n;
    for i in 0..n {
        if remaining == 0 || selected.len() >= want {
            break;
        }
        if !active[i] {
            continue;
        }
        let kept = order[i];
        selected.push(kept);
        active[i] = false;
        remaining -= 1;
        let kb = &decoded[kept as usize];
        for j in i + 1..n {
            if active[j] && iou(kb, &decoded[order[j] as usize]) > params.nms_iou_threshold {
                active[j] = false;
                remaining -= 1;
            }
        }
    }
}

/// Writes `scores`' `k` best indices into `dst` (best first; equal scores keep index order).
#[inline]
fn top_k_classes(scores: &[f32], dst: &mut [u32]) {
    let k = dst.len();
    let mut filled = 0usize;
    for (c, &s) in scores.iter().enumerate() {
        // Once full, only a score above the last kept one gets in (a NaN never does).
        let beats_last = s > scores[dst[k - 1] as usize];
        if filled == k && !beats_last {
            continue;
        }
        // Insert after every entry whose score is at least `s`.
        let mut at = filled.min(k - 1);
        if filled < k {
            filled += 1;
        }
        while at > 0 && s > scores[dst[at - 1] as usize] {
            dst[at] = dst[at - 1];
            at -= 1;
        }
        dst[at] = c as u32;
    }
}

fn fast_nms(
    params: &DetectionPostProcessParams,
    input: &DetectionPostProcessInputs<'_>,
    num_anchors: usize,
    scratch: &mut DetectionPostProcessScratch,
    out: DetectionPostProcessOutputs<'_>,
) -> usize {
    let ncwb = input.classes_with_background;
    let label_offset = ncwb - params.num_classes;
    let k = params.classes_per_anchor();
    scratch.anchor_classes.clear();
    scratch.anchor_classes.resize(num_anchors * k, 0);
    scratch.anchor_scores.clear();
    for a in 0..num_anchors {
        let row = &input.class_scores[a * ncwb + label_offset..(a + 1) * ncwb];
        let classes = &mut scratch.anchor_classes[a * k..(a + 1) * k];
        top_k_classes(row, classes);
        scratch.anchor_scores.push(row[classes[0] as usize]);
    }
    single_class_nms(
        params,
        &scratch.decoded,
        &scratch.anchor_scores,
        params.max_detections,
        &mut scratch.order,
        &mut scratch.active,
        &mut scratch.selected,
    );
    let mut n = 0usize;
    for &a in &scratch.selected {
        let a = a as usize;
        for &c in &scratch.anchor_classes[a * k..(a + 1) * k] {
            out.boxes[n * 4..n * 4 + 4].copy_from_slice(&scratch.decoded[a]);
            out.classes[n] = c as f32;
            out.scores[n] = input.class_scores[a * ncwb + label_offset + c as usize];
            n += 1;
        }
    }
    n
}

fn regular_nms(
    params: &DetectionPostProcessParams,
    input: &DetectionPostProcessInputs<'_>,
    num_anchors: usize,
    scratch: &mut DetectionPostProcessScratch,
    out: DetectionPostProcessOutputs<'_>,
) -> usize {
    let ncwb = input.classes_with_background;
    let label_offset = ncwb - params.num_classes;
    scratch.kept.clear();
    scratch.kept_scores.clear();
    for c in 0..params.num_classes {
        scratch.anchor_scores.clear();
        for a in 0..num_anchors {
            scratch
                .anchor_scores
                .push(input.class_scores[a * ncwb + label_offset + c]);
        }
        single_class_nms(
            params,
            &scratch.decoded,
            &scratch.anchor_scores,
            params.detections_per_class,
            &mut scratch.order,
            &mut scratch.active,
            &mut scratch.selected,
        );
        if scratch.selected.is_empty() {
            continue;
        }
        for &a in &scratch.selected {
            scratch.kept.push((a, c as u32));
            scratch.kept_scores.push(scratch.anchor_scores[a as usize]);
        }
        // Merge: the kept list is best first already, the new class's survivors follow it.
        // Sorting by score with ties in list order keeps earlier classes ahead on a tie.
        let total = scratch.kept.len();
        let keep = total.min(params.max_detections);
        scratch.merge_order.clear();
        scratch.merge_order.extend(0..total as u32);
        let scores = &scratch.kept_scores;
        scratch.merge_order.sort_unstable_by(|&a, &b| {
            scores[b as usize]
                .total_cmp(&scores[a as usize])
                .then(a.cmp(&b))
        });
        scratch.merge_tmp.clear();
        for &i in &scratch.merge_order[..keep] {
            scratch
                .merge_tmp
                .push((scratch.kept[i as usize], scratch.kept_scores[i as usize]));
        }
        scratch.kept.clear();
        scratch.kept_scores.clear();
        for &(pair, s) in &scratch.merge_tmp {
            scratch.kept.push(pair);
            scratch.kept_scores.push(s);
        }
    }
    let n = scratch.kept.len().min(params.output_slots());
    for (i, (&(a, c), &s)) in scratch
        .kept
        .iter()
        .zip(&scratch.kept_scores)
        .take(n)
        .enumerate()
    {
        out.boxes[i * 4..i * 4 + 4].copy_from_slice(&scratch.decoded[a as usize]);
        out.classes[i] = c as f32;
        out.scores[i] = s;
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    fn params(regular: bool) -> DetectionPostProcessParams {
        DetectionPostProcessParams {
            max_detections: 3,
            max_classes_per_detection: 1,
            detections_per_class: 2,
            use_regular_nms: regular,
            nms_score_threshold: 0.1,
            nms_iou_threshold: 0.5,
            num_classes: 2,
            y_scale: 10.0,
            x_scale: 10.0,
            h_scale: 5.0,
            w_scale: 5.0,
        }
    }

    /// Five anchors, zero encodings (so each box is its anchor). Anchors 0 and 1 overlap
    /// heavily (IoU 0.78), anchor 2 is apart, anchor 3 overlaps anchor 2 a little (IoU 0.14),
    /// anchor 4 is apart and scores under the threshold.
    fn anchors() -> Vec<f32> {
        vec![
            0.25, 0.25, 0.2, 0.2, // 0: [0.15, 0.15, 0.35, 0.35]
            0.25, 0.275, 0.2, 0.2, // 1: shifted 0.025 in x
            0.75, 0.75, 0.2, 0.2, // 2
            0.75, 0.9, 0.2, 0.2, // 3: shifted 0.15 in x from 2
            0.5, 0.5, 0.1, 0.1, // 4
        ]
    }

    /// Background, class 0, class 1 per anchor.
    fn scores() -> Vec<f32> {
        vec![
            0.0, 0.9, 0.3, // 0
            0.0, 0.8, 0.7, // 1
            0.0, 0.2, 0.6, // 2
            0.0, 0.5, 0.4, // 3
            0.0, 0.05, 0.02, // 4
        ]
    }

    fn run(
        p: &DetectionPostProcessParams,
        enc: &[f32],
        sc: &[f32],
        an: &[f32],
    ) -> (Vec<f32>, Vec<f32>, Vec<f32>, usize) {
        let m = p.output_slots();
        let (mut b, mut c, mut s) = (vec![9.0; m * 4], vec![9.0; m], vec![9.0; m]);
        let mut scratch = DetectionPostProcessScratch::default();
        scratch.reserve(an.len() / 4, p);
        let n = detection_postprocess(
            p,
            DetectionPostProcessInputs {
                box_encodings: enc,
                box_code_size: 4,
                class_scores: sc,
                classes_with_background: p.num_classes + 1,
                anchors: an,
            },
            &mut scratch,
            DetectionPostProcessOutputs {
                boxes: &mut b,
                classes: &mut c,
                scores: &mut s,
            },
        )
        .unwrap();
        (b, c, s, n)
    }

    #[test]
    fn decodes_center_size_encodings_against_anchors() {
        let p = params(false);
        // ty = 1 moves the centre by ha / 10; th = 5 * ln 2 doubles the height.
        let enc = [1.0, -2.0, 5.0 * core::f32::consts::LN_2, 0.0];
        let an = [0.5, 0.5, 0.2, 0.4];
        let sc = [0.0, 0.9, 0.0];
        let (b, c, s, n) = run(&p, &enc, &sc, &an);
        assert_eq!(n, 1);
        let (yc, xc, h, w) = (0.5 + 0.1 * 0.2, 0.5 - 0.2 * 0.4, 0.4, 0.4);
        let want = [yc - h / 2.0, xc - w / 2.0, yc + h / 2.0, xc + w / 2.0];
        for (g, w) in b[..4].iter().zip(want) {
            assert!((g - w).abs() < 1e-5, "{b:?} vs {want:?}");
        }
        assert_eq!((c[0], s[0]), (0.0, 0.9));
        // Unused slots are zeroed.
        assert!(
            b[4..]
                .iter()
                .chain(&c[1..])
                .chain(&s[1..])
                .all(|&v| v == 0.0)
        );
    }

    #[test]
    fn fast_nms_is_class_agnostic_over_each_anchors_best_class() {
        let p = params(false);
        let an = anchors();
        let (b, c, s, n) = run(&p, &[0.0; 20], &scores(), &an);
        // Best per anchor: 0 -> c0 0.9, 1 -> c0 0.8, 2 -> c1 0.6, 3 -> c0 0.5, 4 -> 0.05 (cut).
        // Anchor 1 overlaps anchor 0 (IoU 0.78 > 0.5) and goes; 3 overlaps 2 by 0.14 and stays.
        assert_eq!(n, 3);
        assert_eq!(&c[..3], &[0.0, 1.0, 0.0]);
        assert_eq!(&s[..3], &[0.9, 0.6, 0.5]);
        assert!((b[0] - 0.15).abs() < 1e-6 && (b[3] - 0.35).abs() < 1e-6);
        assert!((b[4] - 0.65).abs() < 1e-6 && (b[8] - 0.65).abs() < 1e-6);
        assert!((b[9] - 0.8).abs() < 1e-6);
    }

    #[test]
    fn fast_nms_emits_several_classes_per_anchor() {
        let mut p = params(false);
        p.max_classes_per_detection = 2;
        p.max_detections = 2;
        let (_, c, s, n) = run(&p, &[0.0; 20], &scores(), &anchors());
        // Anchors 0 and 2 kept, each with both classes, best first.
        assert_eq!(n, 4);
        assert_eq!(&c[..4], &[0.0, 1.0, 1.0, 0.0]);
        assert_eq!(&s[..4], &[0.9, 0.3, 0.6, 0.2]);
    }

    #[test]
    fn regular_nms_runs_per_class_and_keeps_the_best_overall() {
        let p = params(true);
        let (_, c, s, n) = run(&p, &[0.0; 20], &scores(), &anchors());
        // Class 0 (<= 2 per class): 0.9 (a0), a1 suppressed by a0, 0.5 (a3); 0.2 (a2) is
        // third and over the per-class cap. Class 1: 0.7 (a1), a0 (0.3) suppressed by a1,
        // 0.6 (a2). Best 3 overall: 0.9, 0.7, 0.6.
        assert_eq!(n, 3);
        assert_eq!(&c[..3], &[0.0, 1.0, 1.0]);
        assert_eq!(&s[..3], &[0.9, 0.7, 0.6]);
    }

    #[test]
    fn regular_nms_ties_keep_the_earlier_class() {
        let mut p = params(true);
        p.max_detections = 1;
        let an = [0.5, 0.5, 0.2, 0.2];
        let (_, c, _, n) = run(&p, &[0.0; 4], &[0.0, 0.5, 0.5], &an);
        assert_eq!((n, c[0]), (1, 0.0));
        let mut p = params(false);
        p.max_classes_per_detection = 2;
        let (_, c, _, n) = run(&p, &[0.0; 4], &[0.0, 0.5, 0.5], &an);
        assert_eq!((n, &c[..2]), (2, &[0.0, 1.0][..]));
    }

    #[test]
    fn score_threshold_is_inclusive_and_empty_input_gives_zero() {
        let mut p = params(false);
        p.nms_score_threshold = 0.9;
        let (_, _, s, n) = run(&p, &[0.0; 20], &scores(), &anchors());
        assert_eq!((n, s[0]), (1, 0.9));
        p.nms_score_threshold = 0.95;
        let (_, _, _, n) = run(&p, &[0.0; 20], &scores(), &anchors());
        assert_eq!(n, 0);
    }

    #[test]
    fn top_k_classes_orders_best_first_with_ties_by_index() {
        let s = [0.1, 0.7, 0.3, 0.7, 0.9, 0.0];
        let mut k3 = [0u32; 3];
        top_k_classes(&s, &mut k3);
        assert_eq!(k3, [4, 1, 3]);
        let mut k1 = [0u32; 1];
        top_k_classes(&s, &mut k1);
        assert_eq!(k1, [4]);
        let mut k6 = [0u32; 6];
        top_k_classes(&s, &mut k6);
        assert_eq!(k6, [4, 1, 3, 2, 0, 5]);
    }

    #[test]
    fn rejects_mismatched_shapes() {
        let p = params(false);
        let mut scratch = DetectionPostProcessScratch::default();
        let (mut b, mut c, mut s) = (vec![0.0; 12], vec![0.0; 3], vec![0.0; 3]);
        let mut call = |enc: &[f32], sc: &[f32], cwb: usize, an: &[f32]| {
            detection_postprocess(
                &p,
                DetectionPostProcessInputs {
                    box_encodings: enc,
                    box_code_size: 4,
                    class_scores: sc,
                    classes_with_background: cwb,
                    anchors: an,
                },
                &mut scratch,
                DetectionPostProcessOutputs {
                    boxes: &mut b,
                    classes: &mut c,
                    scores: &mut s,
                },
            )
        };
        let an = [0.5, 0.5, 0.2, 0.2];
        assert!(call(&[0.0; 4], &[0.0, 0.5, 0.5], 3, &an).is_ok());
        assert!(call(&[0.0; 4], &[0.5, 0.5], 2, &an).is_ok());
        assert!(call(&[0.0; 3], &[0.0, 0.5, 0.5], 3, &an).is_err());
        assert!(call(&[0.0; 4], &[0.0, 0.5], 3, &an).is_err());
        assert!(call(&[0.0; 4], &[0.0, 0.5, 0.5, 0.5], 4, &an).is_err());
        assert!(call(&[0.0; 4], &[0.0, 0.5, 0.5], 3, &an[..3]).is_err());
    }

    #[test]
    fn options_round_trip_through_the_builder() {
        for regular in [false, true] {
            let mut p = params(regular);
            p.nms_score_threshold = f32::NEG_INFINITY;
            let bytes = crate::tflite::builder::detection_postprocess_options(&p);
            assert_eq!(
                DetectionPostProcessParams::from_custom_options(&bytes).unwrap(),
                p
            );
        }
    }

    #[test]
    fn reads_options_with_defaults_and_rejects_bad_ones() {
        // The options of a published EfficientDet-Lite0 model: no detections_per_class,
        // use_regular_nms stored as an int, a -inf score threshold.
        const EFFDET: &str = "6d61785f646574656374696f6e73006d61785f636c61737365735f7065725f646574656374696f6e006e756d5f636c6173736573006e6d735f73636f72655f7468726573686f6c64006e6d735f696f755f7468726573686f6c6400795f7363616c6500785f7363616c6500685f7363616c6500775f7363616c65007573655f726567756c61725f6e6d73000a217e8e465b681720313a00000c000000010000000a0000000000803f01000000190000000000003f000080ff5a000000000000000000803f0000803f0000803f0e06060e0e06060e0e0e322601";
        let bytes: Vec<u8> = (0..EFFDET.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&EFFDET[i..i + 2], 16).unwrap())
            .collect();
        let p = DetectionPostProcessParams::from_custom_options(&bytes).unwrap();
        assert_eq!(p.max_detections, 25);
        assert_eq!(p.max_classes_per_detection, 1);
        assert_eq!(p.detections_per_class, 100);
        assert!(!p.use_regular_nms);
        assert_eq!(p.num_classes, 90);
        assert_eq!(p.nms_iou_threshold, 0.5);
        assert_eq!(p.nms_score_threshold, f32::NEG_INFINITY);
        assert_eq!(
            (p.y_scale, p.x_scale, p.h_scale, p.w_scale),
            (1.0, 1.0, 1.0, 1.0)
        );
        assert_eq!(p.output_slots(), 25);
        // A zero scale is refused. y_scale is the last value (keys sort): its 4 bytes sit
        // before the 10 type bytes and the 3-byte root.
        let mut zero = bytes.clone();
        let n = zero.len();
        let y = n - 3 - 10 - 4;
        zero[y..y + 4].copy_from_slice(&0.0f32.to_le_bytes());
        assert!(DetectionPostProcessParams::from_custom_options(&zero).is_err());
        assert!(DetectionPostProcessParams::from_custom_options(&[]).is_err());
    }
}
