//! Generic ML model runner node: `eidos:ml.infer`.
//!
//! Runs any `.tflite` vision model (object detection, image classification,
//! monocular depth, or generic tensor output) on CPU/NEON or the Lemnos
//! `npu/1` EdgeTPU delegate, auto-detecting the task from the model's output
//! schema when `task == "auto"`, and emitting ONE standardized wire-typed
//! output struct ([`MlOutput`], `eidos:ml_output`) plus a lazy optional
//! annotated RGB24 `preview` (`None` with zero allocations when
//! `draw_preview == false`).

use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use daedalus::host::HostValue;
use daedalus::prelude::{NodeConfig, Type, WireForm, node};
use daedalus_cpu_author::{Ctx, Fault, Timed};
use daedalus_types::{
    Code, Error as TypeError, FromLiteral, Literal, TypeExpr, TypeKey, Typed, Variant,
};
use eidos_core::FramePool;
use eidos_ml::backend::InferenceBackend;
use eidos_ml::vision::{
    ClassScore, Detection2d, YoloFormat, decode_topk_f32_into, decode_yolo_f32_into,
    letterbox_frame_ref_to_rgb_u8, resize_frame_ref_to_rgb_u8,
};
use serde::{Deserialize, Serialize};

use crate::frames::{StyxFrame, read_frame, styx_frame};
use crate::ml::{
    DEFAULT_LEMNOS_SOCKET, LoadedModel, MlAccelerator, ModelKey, acquire_rg24_overlay, class_color,
    draw_box_rg24, load_tflite_model, pack_rgb_into_input, read_ssd_detections, run_fault,
    unpack_output_to_f32, write_label_into,
};
use crate::stereo_export::depth_colormap_rgb;
use crate::support::{OutputPool, node_error};
use crate::types::FrameStamp;

/// Task selection for [`ml_infer`] (`"auto"`, `"detect"`, `"classify"`, `"depth"`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, WireForm, Serialize, Deserialize)]
pub enum MlTask {
    /// Auto-detect task from model output tensor shape / SSD postprocess metadata.
    #[default]
    #[serde(rename = "auto")]
    Auto,
    /// 2D object detection (YOLOv5/v8/v11 or SSD `TFLite_Detection_PostProcess`).
    #[serde(rename = "detect")]
    Detect,
    /// Top-K image classification.
    #[serde(rename = "classify")]
    Classify,
    /// Monocular spatial depth estimation.
    #[serde(rename = "depth")]
    Depth,
}

impl MlTask {
    /// Canonical `one_of:...` policy for `PortRule::policy`.
    pub const CHOICES_POLICY: &'static str = "one_of:auto,detect,classify,depth";
}

impl Typed for MlTask {
    const KEY: TypeKey = TypeKey::new("eidos:ml_task");
    const EXPR: TypeExpr = TypeExpr::Enum(&[
        Variant {
            name: "auto",
            payload: None,
        },
        Variant {
            name: "detect",
            payload: None,
        },
        Variant {
            name: "classify",
            payload: None,
        },
        Variant {
            name: "depth",
            payload: None,
        },
    ]);
}

impl FromLiteral for MlTask {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let name = match value {
            Literal::Str(s) | Literal::Enum(s, None) => *s,
            _ => {
                return Err(TypeError::new(
                    Code::InvalidLiteral,
                    "expected \"auto\", \"detect\", \"classify\", or \"depth\"",
                ));
            }
        };
        match name.to_ascii_lowercase().as_str() {
            "auto" => Ok(Self::Auto),
            "detect" => Ok(Self::Detect),
            "classify" => Ok(Self::Classify),
            "depth" => Ok(Self::Depth),
            _ => Err(TypeError::new(
                Code::InvalidLiteral,
                "unknown MlTask variant",
            )),
        }
    }
}

/// Standardized 2D object detection emitted inside [`MlOutput`].
#[derive(Clone, Debug, Default, PartialEq, Type, WireForm)]
#[type_key("eidos:ml_infer_detection_2d")]
pub struct MlInferDetection2d {
    pub class_id: u32,
    pub label: String,
    pub score: f32,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl MlInferDetection2d {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            (
                "class_id".to_owned(),
                HostValue::Int(i64::from(self.class_id)),
            ),
            ("label".to_owned(), HostValue::Text(self.label.clone())),
            ("score".to_owned(), HostValue::Float(f64::from(self.score))),
            ("x".to_owned(), HostValue::Float(f64::from(self.x))),
            ("y".to_owned(), HostValue::Float(f64::from(self.y))),
            ("w".to_owned(), HostValue::Float(f64::from(self.w))),
            ("h".to_owned(), HostValue::Float(f64::from(self.h))),
        ])
    }
}

/// Standardized top-K class score emitted inside [`MlOutput`].
#[derive(Clone, Debug, Default, PartialEq, Type, WireForm)]
#[type_key("eidos:ml_infer_class_score")]
pub struct MlInferClassScore {
    pub class_id: u32,
    pub label: String,
    pub score: f32,
}

impl MlInferClassScore {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            (
                "class_id".to_owned(),
                HostValue::Int(i64::from(self.class_id)),
            ),
            ("label".to_owned(), HostValue::Text(self.label.clone())),
            ("score".to_owned(), HostValue::Float(f64::from(self.score))),
        ])
    }
}

/// Standardized ML inference output emitted by `eidos:ml.infer` (`eidos:ml_output`).
///
/// Directly serializable by generic `daedalus:data.to_json`.
#[derive(Clone, Debug, Default, PartialEq, Type, WireForm)]
#[type_key("eidos:ml_output")]
pub struct MlOutput {
    pub task: String,
    pub model: String,
    pub frame_width: u32,
    pub frame_height: u32,
    pub detections: Vec<MlInferDetection2d>,
    pub classes: Vec<MlInferClassScore>,
    pub depth_min_m: f32,
    pub depth_max_m: f32,
    pub output_shape: Vec<u32>,
}

impl MlOutput {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            ("task".to_owned(), HostValue::Text(self.task.clone())),
            ("model".to_owned(), HostValue::Text(self.model.clone())),
            (
                "frame_width".to_owned(),
                HostValue::Int(i64::from(self.frame_width)),
            ),
            (
                "frame_height".to_owned(),
                HostValue::Int(i64::from(self.frame_height)),
            ),
            (
                "detections".to_owned(),
                HostValue::List(
                    self.detections
                        .iter()
                        .map(MlInferDetection2d::to_host_value)
                        .collect(),
                ),
            ),
            (
                "classes".to_owned(),
                HostValue::List(
                    self.classes
                        .iter()
                        .map(MlInferClassScore::to_host_value)
                        .collect(),
                ),
            ),
            (
                "depth_min_m".to_owned(),
                HostValue::Float(f64::from(self.depth_min_m)),
            ),
            (
                "depth_max_m".to_owned(),
                HostValue::Float(f64::from(self.depth_max_m)),
            ),
            (
                "output_shape".to_owned(),
                HostValue::List(
                    self.output_shape
                        .iter()
                        .map(|&d| HostValue::Int(i64::from(d)))
                        .collect(),
                ),
            ),
        ])
    }
}

/// Configuration for `eidos:ml.infer`.
#[derive(Clone, Debug, PartialEq, NodeConfig)]
pub struct MlInferConfig {
    #[port(
        default = "",
        description = "Path to a .tflite model file (detection, classification, or depth; empty = standby).",
        label = "Model path",
        group = "Model",
        advanced = false
    )]
    pub model_path: String,
    #[port(
        default = "",
        description = "Optional class labels text file: one name per line, or `id  name` lines.",
        label = "Labels path",
        group = "Model",
        advanced = false
    )]
    pub labels_path: String,
    #[port(
        default = "auto",
        description = "Inference task: auto inspects output tensor shape, or force detect, classify, or depth.",
        label = "Task",
        group = "Model",
        policy = "one_of:auto,detect,classify,depth",
        advanced = false
    )]
    pub task: MlTask,
    #[port(
        default = 0.25,
        min = 0.01,
        max = 0.99,
        step = 0.01,
        description = "Minimum detection confidence threshold.",
        label = "Confidence",
        group = "Detection",
        advanced = false
    )]
    pub confidence: f32,
    #[port(
        default = 0.45,
        min = 0.05,
        max = 0.95,
        step = 0.05,
        description = "Class-aware IoU NMS suppression threshold for YOLO detection heads.",
        label = "NMS IoU",
        group = "Detection",
        advanced = false
    )]
    pub nms_iou: f32,
    #[port(
        default = 5,
        min = 1,
        max = 50,
        step = 1,
        description = "Maximum number of top-scoring classes emitted for classification models.",
        label = "Top K",
        group = "Classification",
        advanced = false
    )]
    pub top_k: u32,
    #[port(
        default = "auto",
        description = "Target inference accelerator: auto, cpu, or npu.",
        label = "Accelerator",
        group = "Runtime",
        policy = "one_of:auto,cpu,npu",
        advanced = false
    )]
    pub accelerator: MlAccelerator,
    #[port(
        default = "",
        description = "Lemnos npu/1 device name an Edge TPU model runs on; empty takes the first npu/1 device.",
        label = "NPU device",
        group = "Runtime",
        advanced = true
    )]
    pub npu_device: String,
    #[port(
        default = "/run/lemnos/lemnosd.sock",
        description = "Socket of the lemnosd that serves the NPU device.",
        label = "Lemnos socket",
        group = "Runtime",
        advanced = true
    )]
    pub lemnos_socket: String,
    #[port(
        default = false,
        description = "Emit an annotated RGB24 preview frame (bounding boxes, class badges, or colorized depth); false allocates nothing.",
        label = "Draw preview",
        group = "Preview",
        advanced = false
    )]
    pub draw_preview: bool,
}

impl Default for MlInferConfig {
    fn default() -> Self {
        Self {
            model_path: String::new(),
            labels_path: String::new(),
            task: MlTask::Auto,
            confidence: 0.25,
            nms_iou: 0.45,
            top_k: 5,
            accelerator: MlAccelerator::Auto,
            npu_device: String::new(),
            lemnos_socket: DEFAULT_LEMNOS_SOCKET.to_owned(),
            draw_preview: false,
        }
    }
}

/// Resolves the inference task (`"detect"`, `"classify"`, `"depth"`, or `"raw"`)
/// from an explicit [`MlTask`] or by inspecting the model's output schema.
pub(crate) fn resolve_task(
    requested: MlTask,
    has_ssd_postprocess: bool,
    out_shape: &[usize],
) -> &'static str {
    match requested {
        MlTask::Detect => return "detect",
        MlTask::Classify => return "classify",
        MlTask::Depth => return "depth",
        MlTask::Auto => {}
    }
    if has_ssd_postprocess {
        return "detect";
    }
    // Strip a leading unit batch dimension if present.
    let s = if out_shape.len() >= 2 && out_shape[0] == 1 {
        &out_shape[1..]
    } else {
        out_shape
    };
    match *s {
        [c] if c >= 2 => "classify",
        [a, b] if a > 0 && b > 0 => {
            // Spatial depth maps (e.g. 256x256, 384x256, 518x518) have balanced
            // spatial dimensions; YOLO heads ([4+C, N] or [N, 5+C]) have either
            // an extreme aspect ratio or a narrow channel axis (< 16).
            let lo = a.min(b);
            let hi = a.max(b);
            if lo >= 16 && hi <= lo.saturating_mul(3) {
                "depth"
            } else if a >= 5 || b >= 5 {
                "detect"
            } else {
                "raw"
            }
        }
        [h, w, 1] | [1, h, w] if h >= 8 && w >= 8 => "depth",
        _ => "raw",
    }
}

/// Extracts `(width, height)` for a 2D/3D/4D spatial depth output shape.
fn spatial_depth_dims(shape: &[usize]) -> Option<(u32, u32)> {
    let mut s = shape;
    while s.len() > 2 && s.first() == Some(&1) {
        s = &s[1..];
    }
    while s.len() > 2 && s.last() == Some(&1) {
        s = &s[..s.len() - 1];
    }
    match *s {
        [h, w] if h > 0 && w > 0 => Some((u32::try_from(w).ok()?, u32::try_from(h).ok()?)),
        _ => None,
    }
}

fn model_display_name(model_path: &str) -> &str {
    Path::new(model_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(model_path)
}

/// Draws a filled rectangle clipped to `(w, h)` on an RGB24 buffer.
#[allow(clippy::too_many_arguments)]
fn fill_rect_rg24(
    buf: &mut [u8],
    stride: usize,
    w: usize,
    h: usize,
    x0: usize,
    y0: usize,
    rw: usize,
    rh: usize,
    rgb: [u8; 3],
) {
    let x1 = x0.saturating_add(rw).min(w);
    let y1 = y0.saturating_add(rh).min(h);
    for y in y0..y1 {
        let row = &mut buf[y * stride..];
        for x in x0..x1 {
            let off = x * 3;
            if off + 3 <= row.len() {
                row[off] = rgb[0];
                row[off + 1] = rgb[1];
                row[off + 2] = rgb[2];
            }
        }
    }
}

/// 3x5 bitmap glyph rows (bit 2 = left, bit 0 = right) for crisp zero-alloc
/// ASCII preview labels on RGB24 frames.
fn glyph_3x5(ch: u8) -> [u8; 5] {
    match ch.to_ascii_uppercase() {
        b'0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        b'1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        b'2' => [0b111, 0b001, 0b111, 0b100, 0b111],
        b'3' => [0b111, 0b001, 0b111, 0b001, 0b111],
        b'4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        b'5' => [0b111, 0b100, 0b111, 0b001, 0b111],
        b'6' => [0b111, 0b100, 0b111, 0b101, 0b111],
        b'7' => [0b111, 0b001, 0b010, 0b010, 0b010],
        b'8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        b'9' => [0b111, 0b101, 0b111, 0b001, 0b111],
        b'A' => [0b010, 0b101, 0b111, 0b101, 0b101],
        b'B' => [0b110, 0b101, 0b110, 0b101, 0b110],
        b'C' => [0b111, 0b100, 0b100, 0b100, 0b111],
        b'D' => [0b110, 0b101, 0b101, 0b101, 0b110],
        b'E' => [0b111, 0b100, 0b110, 0b100, 0b111],
        b'F' => [0b111, 0b100, 0b110, 0b100, 0b100],
        b'G' => [0b111, 0b100, 0b101, 0b101, 0b111],
        b'H' => [0b101, 0b101, 0b111, 0b101, 0b101],
        b'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
        b'J' => [0b001, 0b001, 0b001, 0b101, 0b111],
        b'K' => [0b101, 0b101, 0b110, 0b101, 0b101],
        b'L' => [0b100, 0b100, 0b100, 0b100, 0b111],
        b'M' => [0b101, 0b111, 0b111, 0b101, 0b101],
        b'N' => [0b111, 0b101, 0b101, 0b101, 0b101],
        b'O' => [0b111, 0b101, 0b101, 0b101, 0b111],
        b'P' => [0b111, 0b101, 0b111, 0b100, 0b100],
        b'Q' => [0b111, 0b101, 0b101, 0b111, 0b001],
        b'R' => [0b110, 0b101, 0b110, 0b101, 0b101],
        b'S' => [0b111, 0b100, 0b111, 0b001, 0b111],
        b'T' => [0b111, 0b010, 0b010, 0b010, 0b010],
        b'U' => [0b101, 0b101, 0b101, 0b101, 0b111],
        b'V' => [0b101, 0b101, 0b101, 0b101, 0b010],
        b'W' => [0b101, 0b101, 0b111, 0b111, 0b101],
        b'X' => [0b101, 0b101, 0b010, 0b101, 0b101],
        b'Y' => [0b101, 0b101, 0b010, 0b010, 0b010],
        b'Z' => [0b111, 0b001, 0b010, 0b100, 0b111],
        b'%' => [0b101, 0b001, 0b010, 0b100, 0b101],
        b'.' => [0b000, 0b000, 0b000, 0b000, 0b010],
        b':' => [0b000, 0b010, 0b000, 0b010, 0b000],
        b'-' | b'_' => [0b000, 0b000, 0b111, 0b000, 0b000],
        _ => [0b000; 5],
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_ascii_rg24(
    buf: &mut [u8],
    stride: usize,
    w: usize,
    h: usize,
    x0: usize,
    y0: usize,
    text: &str,
    rgb: [u8; 3],
) {
    let mut cx = x0;
    for &b in text.as_bytes().iter().take(28) {
        let rows = glyph_3x5(b);
        for (ry, &bits) in rows.iter().enumerate() {
            let py = y0 + ry;
            if py >= h {
                continue;
            }
            for rx in 0..3 {
                if (bits >> (2 - rx)) & 1 != 0 {
                    let px = cx + rx;
                    if px < w {
                        let off = py * stride + px * 3;
                        if off + 3 <= buf.len() {
                            buf[off] = rgb[0];
                            buf[off + 1] = rgb[1];
                            buf[off + 2] = rgb[2];
                        }
                    }
                }
            }
        }
        cx += 4;
        if cx + 3 >= w {
            break;
        }
    }
}

/// Persistent cached interpreter, scratch buffers, and pooled outputs for [`ml_infer`].
#[derive(Default)]
pub struct MlInferState {
    key: Option<ModelKey>,
    loaded: Option<LoadedModel>,
    cand_scratch: Vec<Detection2d>,
    det_scratch: Vec<Detection2d>,
    class_scratch: Vec<ClassScore>,
    pool: OutputPool<MlOutput>,
    preview_pool: Option<((u32, u32), FramePool<()>)>,
}

/// Generic `.tflite` ML inference node (`eidos:ml.infer`): auto-detects task
/// (`detect`, `classify`, `depth`, or `raw`) from the model's output schema,
/// emits standardized `eidos:ml_output`, and optionally renders a pooled RGB24
/// `preview` frame (zero allocations when `draw_preview == false`).
#[node(
    id = "eidos:ml.infer",
    summary = "Generic TFLite ML model runner (auto-detects detect / classify / depth from output schema) emitting standardized eidos:ml_output and optional preview",
    inputs("frame", config = MlInferConfig),
    outputs("output", "preview"),
    metrics(
        infer_ns = "ns",
        preprocess_ns = "ns",
        h2d_ns = "ns",
        invoke_ns = "ns",
        d2h_ns = "ns",
        postprocess_ns = "ns",
        total_ns = "ns"
    ),
    state(MlInferState)
)]
pub fn ml_infer(
    ctx: &Ctx,
    frame: &StyxFrame,
    config: MlInferConfig,
    state: &mut MlInferState,
) -> Result<(Arc<MlOutput>, Option<StyxFrame>), Fault> {
    let stamp = FrameStamp::of(frame);
    let read = read_frame(frame).map_err(node_error)?;
    let fref = read.frame_ref();
    let res = fref.format().resolution;
    let (fw, fh) = (res.width.get(), res.height.get());

    if config.model_path.is_empty() {
        let empty = state
            .pool
            .fill::<!>(
                || Ok(MlOutput::default()),
                |out| {
                    out.task.clear();
                    out.task.push_str("raw");
                    out.model.clear();
                    out.frame_width = fw;
                    out.frame_height = fh;
                    out.detections.clear();
                    out.classes.clear();
                    out.depth_min_m = 0.0;
                    out.depth_max_m = 0.0;
                    out.output_shape.clear();
                    Ok(())
                },
            )
            .expect("infallible");
        return Ok((empty, None));
    }

    let need_reload = state.key.as_ref().is_none_or(|k| {
        k.model_path != config.model_path
            || k.labels_path != config.labels_path
            || k.accelerator != config.accelerator
            || k.npu_device != config.npu_device
            || k.lemnos_socket != config.lemnos_socket
    });
    if need_reload {
        let loaded = load_tflite_model(
            &config.model_path,
            &config.labels_path,
            config.accelerator,
            &config.npu_device,
            &config.lemnos_socket,
        )?;
        state.loaded = Some(loaded);
        state.key = Some(ModelKey {
            model_path: config.model_path.clone(),
            labels_path: config.labels_path.clone(),
            accelerator: config.accelerator,
            npu_device: config.npu_device.clone(),
            lemnos_socket: config.lemnos_socket.clone(),
        });
    }

    let loaded = state.loaded.as_mut().expect("loaded model");
    let out_shape_slice = loaded
        .interp
        .outputs()
        .first()
        .map(|s| s.shape.as_slice())
        .unwrap_or(&[]);
    let resolved_task = resolve_task(config.task, loaded.ssd_outputs.is_some(), out_shape_slice);

    let mut depth_min_m = 0.0f32;
    let mut depth_max_m = 0.0f32;
    let mut depth_dims: Option<(u32, u32)> = None;

    let stage_ns = ctx.timed(MlInferMetric::InferNs, || -> Result<[u64; 6], Fault> {
        let t0 = Instant::now();
        let confidence = config.confidence.clamp(0.01, 0.99);
        let nms_iou = config.nms_iou.clamp(0.05, 0.95);
        let top_k = config.top_k.clamp(1, 50) as usize;

        state.det_scratch.clear();
        state.class_scratch.clear();

        let (t1, t2, t3, t4, t5) = match resolved_task {
            "detect" => {
                if let Some(ssd_outputs) = loaded.ssd_outputs {
                    resize_frame_ref_to_rgb_u8(fref, loaded.in_w, loaded.in_h, &mut loaded.rgb_buf)
                        .map_err(|_| Fault {
                            code: 1,
                            reason: "ml.infer stretch resize failed",
                        })?;
                    let t1 = Instant::now();
                    pack_rgb_into_input(loaded)?;
                    let t2 = Instant::now();
                    loaded.interp.run().map_err(|e| run_fault(&e))?;
                    let t3 = Instant::now();
                    read_ssd_detections(
                        &loaded.interp,
                        ssd_outputs,
                        fw,
                        fh,
                        confidence,
                        &mut state.det_scratch,
                    )?;
                    (t1, t2, t3, t3, Instant::now())
                } else {
                    let lb = letterbox_frame_ref_to_rgb_u8(
                        fref,
                        loaded.in_w,
                        loaded.in_h,
                        114,
                        &mut loaded.rgb_buf,
                    )
                    .map_err(|_| Fault {
                        code: 1,
                        reason: "ml.infer letterbox failed",
                    })?;
                    let t1 = Instant::now();
                    pack_rgb_into_input(loaded)?;
                    let t2 = Instant::now();
                    loaded.interp.run().map_err(|e| run_fault(&e))?;
                    let t3 = Instant::now();
                    unpack_output_to_f32(loaded)?;
                    let t4 = Instant::now();
                    let shape = loaded
                        .interp
                        .outputs()
                        .first()
                        .map(|s| s.shape.as_slice())
                        .unwrap_or(&[]);
                    decode_yolo_f32_into(
                        &loaded.out_f32,
                        shape,
                        YoloFormat::Auto,
                        lb,
                        confidence,
                        nms_iou,
                        128,
                        &mut state.cand_scratch,
                        &mut state.det_scratch,
                    );
                    (t1, t2, t3, t4, Instant::now())
                }
            }
            "classify" => {
                resize_frame_ref_to_rgb_u8(fref, loaded.in_w, loaded.in_h, &mut loaded.rgb_buf)
                    .map_err(|_| Fault {
                        code: 1,
                        reason: "ml.infer resize failed",
                    })?;
                let t1 = Instant::now();
                pack_rgb_into_input(loaded)?;
                let t2 = Instant::now();
                loaded.interp.run().map_err(|e| run_fault(&e))?;
                let t3 = Instant::now();
                unpack_output_to_f32(loaded)?;
                let t4 = Instant::now();
                let model_has_softmax = loaded
                    .interp
                    .model()
                    .subgraphs
                    .first()
                    .and_then(|sg| sg.operators.last())
                    .and_then(|op| loaded.interp.model().opcodes.get(op.opcode_index))
                    .is_some_and(|oc| oc.builtin == eidos_ml::tflite::BuiltinOp::Softmax);
                let sum: f32 = loaded.out_f32.iter().copied().sum();
                let all_prob = loaded.out_f32.iter().all(|&v| (0.0..=1.0).contains(&v));
                let apply_softmax = !model_has_softmax && !(all_prob && (0.5..=1.5).contains(&sum));
                decode_topk_f32_into(
                    &loaded.out_f32,
                    top_k,
                    apply_softmax,
                    &mut state.class_scratch,
                );
                (t1, t2, t3, t4, Instant::now())
            }
            "depth" => {
                resize_frame_ref_to_rgb_u8(fref, loaded.in_w, loaded.in_h, &mut loaded.rgb_buf)
                    .map_err(|_| Fault {
                        code: 1,
                        reason: "ml.infer depth resize failed",
                    })?;
                let t1 = Instant::now();
                pack_rgb_into_input(loaded)?;
                let t2 = Instant::now();
                loaded.interp.run().map_err(|e| run_fault(&e))?;
                let t3 = Instant::now();
                unpack_output_to_f32(loaded)?;
                let t4 = Instant::now();
                let shape = loaded
                    .interp
                    .outputs()
                    .first()
                    .map(|s| s.shape.as_slice())
                    .unwrap_or(&[]);
                depth_dims = spatial_depth_dims(shape);
                let mut dmin = f32::INFINITY;
                let mut dmax = f32::NEG_INFINITY;
                for &v in &loaded.out_f32 {
                    if v.is_finite() && v > 0.0 {
                        if v < dmin {
                            dmin = v;
                        }
                        if v > dmax {
                            dmax = v;
                        }
                    }
                }
                if dmin.is_finite() && dmax.is_finite() {
                    depth_min_m = dmin;
                    depth_max_m = dmax;
                }
                (t1, t2, t3, t4, Instant::now())
            }
            _ => {
                resize_frame_ref_to_rgb_u8(fref, loaded.in_w, loaded.in_h, &mut loaded.rgb_buf)
                    .map_err(|_| Fault {
                        code: 1,
                        reason: "ml.infer resize failed",
                    })?;
                let t1 = Instant::now();
                pack_rgb_into_input(loaded)?;
                let t2 = Instant::now();
                loaded.interp.run().map_err(|e| run_fault(&e))?;
                let t3 = Instant::now();
                unpack_output_to_f32(loaded)?;
                let t4 = Instant::now();
                (t1, t2, t3, t4, Instant::now())
            }
        };

        let npu_t = loaded.interp.last_npu_timing();
        let preprocess_ns = t1.duration_since(t0).as_nanos() as u64;
        let pack_ns = t2.duration_since(t1).as_nanos() as u64;
        let run_ns = t3.duration_since(t2).as_nanos() as u64;
        let unpack_ns = t4.duration_since(t3).as_nanos() as u64;
        let post_ns = t5.duration_since(t4).as_nanos() as u64;
        let total_ns = t5.duration_since(t0).as_nanos() as u64;
        let h2d_ns = pack_ns.saturating_add(npu_t.h2d_ns);
        let d2h_ns = unpack_ns.saturating_add(npu_t.d2h_ns);
        let invoke_ns = if npu_t.invoke_ns > 0 {
            npu_t.invoke_ns
        } else {
            run_ns.saturating_sub(npu_t.h2d_ns.saturating_add(npu_t.d2h_ns))
        };
        Ok([preprocess_ns, h2d_ns, invoke_ns, d2h_ns, post_ns, total_ns])
    })?;
    ctx.metric(MlInferMetric::PreprocessNs, stage_ns[0]);
    ctx.metric(MlInferMetric::H2dNs, stage_ns[1]);
    ctx.metric(MlInferMetric::InvokeNs, stage_ns[2]);
    ctx.metric(MlInferMetric::D2hNs, stage_ns[3]);
    ctx.metric(MlInferMetric::PostprocessNs, stage_ns[4]);
    ctx.metric(MlInferMetric::TotalNs, stage_ns[5]);

    let labels = &loaded.labels;
    let dets = &state.det_scratch;
    let classes = &state.class_scratch;
    let out_shape = loaded
        .interp
        .outputs()
        .first()
        .map(|s| s.shape.as_slice())
        .unwrap_or(&[]);
    let model_name = model_display_name(&config.model_path);

    let output = state
        .pool
        .fill::<!>(
            || Ok(MlOutput::default()),
            |out| {
                out.task.clear();
                out.task.push_str(resolved_task);
                out.model.clear();
                out.model.push_str(model_name);
                out.frame_width = fw;
                out.frame_height = fh;
                out.depth_min_m = depth_min_m;
                out.depth_max_m = depth_max_m;
                out.output_shape.clear();
                out.output_shape
                    .extend(out_shape.iter().map(|&d| d.min(u32::MAX as usize) as u32));

                // Reuse String slots for zero warm allocations.
                if out.detections.len() < dets.len() {
                    out.detections
                        .resize_with(dets.len(), MlInferDetection2d::default);
                } else {
                    out.detections.truncate(dets.len());
                }
                for (dst, src) in out.detections.iter_mut().zip(dets.iter()) {
                    dst.class_id = src.class_id;
                    write_label_into(&mut dst.label, labels, src.class_id);
                    dst.score = src.confidence;
                    dst.x = src.x1;
                    dst.y = src.y1;
                    dst.w = (src.x2 - src.x1).max(0.0);
                    dst.h = (src.y2 - src.y1).max(0.0);
                }

                if out.classes.len() < classes.len() {
                    out.classes
                        .resize_with(classes.len(), MlInferClassScore::default);
                } else {
                    out.classes.truncate(classes.len());
                }
                for (dst, src) in out.classes.iter_mut().zip(classes.iter()) {
                    dst.class_id = src.class_id;
                    write_label_into(&mut dst.label, labels, src.class_id);
                    dst.score = src.confidence;
                }
                Ok(())
            },
        )
        .expect("infallible");

    let preview = if config.draw_preview {
        match resolved_task {
            "detect" => {
                let mut lease = acquire_rg24_overlay(&mut state.preview_pool, fw, fh, stamp)
                    .map_err(node_error)?;
                {
                    let mut planes = lease.write().ok_or(Fault {
                        code: 1,
                        reason: "ml.infer preview not writable",
                    })?;
                    let plane = planes.plane(0).ok_or(Fault {
                        code: 1,
                        reason: "ml.infer preview missing plane 0",
                    })?;
                    let stride = plane.stride;
                    let (w, h) = (fw as usize, fh as usize);
                    let _ = letterbox_frame_ref_to_rgb_u8(fref, fw, fh, 0, plane.data);
                    for (det, out_det) in state.det_scratch.iter().zip(output.detections.iter()) {
                        let color = class_color(det.class_id);
                        draw_box_rg24(plane.data, stride, w, h, det, color);
                        let bx = (det.x1.round() as isize).clamp(0, w.saturating_sub(1) as isize)
                            as usize;
                        let by = (det.y1.round() as isize)
                            .saturating_sub(9)
                            .clamp(0, h.saturating_sub(1) as isize)
                            as usize;
                        let bw = (out_det.label.len().min(20) * 4 + 4).min(w.saturating_sub(bx));
                        fill_rect_rg24(plane.data, stride, w, h, bx, by, bw, 8, color);
                        draw_ascii_rg24(
                            plane.data,
                            stride,
                            w,
                            h,
                            bx + 2,
                            by + 2,
                            &out_det.label,
                            [12, 12, 12],
                        );
                    }
                }
                styx_frame(lease)
            }
            "classify" => {
                let mut lease = acquire_rg24_overlay(&mut state.preview_pool, fw, fh, stamp)
                    .map_err(node_error)?;
                {
                    let mut planes = lease.write().ok_or(Fault {
                        code: 1,
                        reason: "ml.infer preview not writable",
                    })?;
                    let plane = planes.plane(0).ok_or(Fault {
                        code: 1,
                        reason: "ml.infer preview missing plane 0",
                    })?;
                    let stride = plane.stride;
                    let (w, h) = (fw as usize, fh as usize);
                    let _ = letterbox_frame_ref_to_rgb_u8(fref, fw, fh, 0, plane.data);
                    for (idx, cls) in output.classes.iter().take(5).enumerate() {
                        let y = 6 + idx * 12;
                        if y + 10 >= h {
                            break;
                        }
                        let bar_w = ((cls.score.clamp(0.0, 1.0) * 120.0) as usize).max(12);
                        fill_rect_rg24(plane.data, stride, w, h, 6, y, 124, 10, [20, 24, 30]);
                        fill_rect_rg24(
                            plane.data,
                            stride,
                            w,
                            h,
                            6,
                            y,
                            bar_w,
                            10,
                            class_color(cls.class_id),
                        );
                        draw_ascii_rg24(
                            plane.data,
                            stride,
                            w,
                            h,
                            9,
                            y + 2,
                            &cls.label,
                            [255, 255, 255],
                        );
                    }
                }
                styx_frame(lease)
            }
            "depth" => {
                if let Some((dw, dh)) = depth_dims
                    && (dw as usize) * (dh as usize) == loaded.out_f32.len()
                {
                    let mut lease = acquire_rg24_overlay(&mut state.preview_pool, dw, dh, stamp)
                        .map_err(node_error)?;
                    {
                        let mut planes = lease.write().ok_or(Fault {
                            code: 1,
                            reason: "ml.infer depth preview not writable",
                        })?;
                        let plane = planes.plane(0).ok_or(Fault {
                            code: 1,
                            reason: "ml.infer depth preview missing plane 0",
                        })?;
                        let stride = plane.stride;
                        let (w, h) = (dw as usize, dh as usize);
                        let span = (depth_max_m - depth_min_m).max(1e-6);
                        for y in 0..h {
                            let src = &loaded.out_f32[y * w..(y + 1) * w];
                            let dst = &mut plane.data[y * stride..y * stride + w * 3];
                            for (x, &v) in src.iter().enumerate() {
                                let idx = if v.is_finite() && v > 0.0 {
                                    let t = ((v - depth_min_m) / span).clamp(0.0, 1.0);
                                    (1.0 + 254.0 * t).round() as u8
                                } else {
                                    0
                                };
                                let rgb = depth_colormap_rgb(idx);
                                let off = x * 3;
                                dst[off] = rgb[0];
                                dst[off + 1] = rgb[1];
                                dst[off + 2] = rgb[2];
                            }
                        }
                    }
                    styx_frame(lease)
                } else {
                    None
                }
            }
            _ => None,
        }
    } else {
        None
    };

    Ok((output, preview))
}

#[cfg(test)]
mod tests {
    use super::*;
    use daedalus_cpu_author::Ctx;
    use eidos_core::FourCc;

    #[test]
    fn auto_task_detects_detect_classify_depth_and_raw_schemas() {
        // SSD postprocess always resolves to detect.
        assert_eq!(resolve_task(MlTask::Auto, true, &[1, 10, 4]), "detect");
        // YOLOv8/v11 [1, 4+C, N] and YOLOv5 [1, N, 5+C].
        assert_eq!(resolve_task(MlTask::Auto, false, &[1, 84, 8400]), "detect");
        assert_eq!(resolve_task(MlTask::Auto, false, &[1, 84, 2100]), "detect");
        assert_eq!(resolve_task(MlTask::Auto, false, &[1, 25200, 85]), "detect");
        assert_eq!(resolve_task(MlTask::Auto, false, &[1, 5, 2100]), "detect");
        // Classifiers [1, C] or [C].
        assert_eq!(resolve_task(MlTask::Auto, false, &[1, 1000]), "classify");
        assert_eq!(resolve_task(MlTask::Auto, false, &[1, 1001]), "classify");
        assert_eq!(resolve_task(MlTask::Auto, false, &[10]), "classify");
        // Spatial depth [1, H, W], [1, H, W, 1], [1, 1, H, W].
        assert_eq!(resolve_task(MlTask::Auto, false, &[1, 256, 256]), "depth");
        assert_eq!(
            resolve_task(MlTask::Auto, false, &[1, 256, 256, 1]),
            "depth"
        );
        assert_eq!(
            resolve_task(MlTask::Auto, false, &[1, 1, 518, 518]),
            "depth"
        );
        assert_eq!(resolve_task(MlTask::Auto, false, &[1, 192, 256]), "depth");
        // Explicit override always wins.
        assert_eq!(
            resolve_task(MlTask::Classify, true, &[1, 84, 8400]),
            "classify"
        );
        assert_eq!(resolve_task(MlTask::Depth, false, &[1, 1000]), "depth");
        assert_eq!(
            resolve_task(MlTask::Detect, false, &[1, 256, 256]),
            "detect"
        );
        // Unrecognized tensor shape falls back cleanly to raw.
        assert_eq!(resolve_task(MlTask::Auto, false, &[1, 2, 2, 2, 2]), "raw");
    }

    #[test]
    fn standby_mode_emits_empty_ml_output_and_no_preview() {
        let lease = eidos_frame::allocate(FourCc::GREY, 64, 48).expect("grey frame");
        let frame = styx_frame(lease).expect("styx frame");
        let ctx = Ctx::new();
        let mut state = MlInferState::default();
        let (out, prev) =
            ml_infer(&ctx, &frame, MlInferConfig::default(), &mut state).expect("standby ml_infer");
        assert_eq!(out.task, "raw");
        assert_eq!(out.model, "");
        assert_eq!((out.frame_width, out.frame_height), (64, 48));
        assert!(out.detections.is_empty());
        assert!(out.classes.is_empty());
        assert!(prev.is_none());
        let hv = out.to_host_value();
        assert!(matches!(hv, HostValue::Struct(ref fields) if fields.len() == 9));
    }

    #[test]
    fn ml_infer_registers_with_canonical_enums_and_legacy_nodes_remain() {
        let mut registry = daedalus_registry::Registry::new();
        crate::register(&mut registry).expect("register eidos nodes");

        let entry = registry
            .entry(crate::ids::ML_INFER)
            .expect("eidos:ml.infer registered");
        assert_eq!(entry.decl.label, "ML Inference");
        let cfg_fields = &entry.decl.config[0].fields;
        let task_port = cfg_fields
            .iter()
            .find(|p| p.name == "task")
            .expect("task port");
        assert_eq!(task_port.rule.policy, "one_of:auto,detect,classify,depth");
        assert_eq!(task_port.default, Some(Literal::Str("auto")));
        let preview_port = cfg_fields
            .iter()
            .find(|p| p.name == "draw_preview")
            .expect("draw_preview port");
        assert_eq!(preview_port.default, Some(Literal::Bool(false)));
        let outputs: Vec<&str> = entry.decl.outputs.iter().map(|p| p.name).collect();
        assert_eq!(outputs, ["output", "preview"]);

        // Legacy ML nodes remain registered for backwards compatibility.
        for legacy in [
            crate::ids::ML_YOLO_DETECT,
            crate::ids::ML_CLASSIFY,
            crate::ids::ML_DEPTH,
        ] {
            assert!(
                registry.entry(legacy).is_some(),
                "legacy node {legacy} must remain registered"
            );
        }
    }
}
