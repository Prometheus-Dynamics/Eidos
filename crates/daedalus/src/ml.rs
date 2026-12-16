//! Machine learning inference Daedalus nodes backed by [`eidos_ml`]:
//!
//! - [`yolo_detect`] (`eidos:ml.yolo_detect`): runs a `.tflite` YOLOv5/v8/v11
//!   object detector, or an SSD-form one that ends in `TFLite_Detection_PostProcess`
//!   (SSD MobileNet, EfficientDet-Lite), on CPU/NEON or the Lemnos `npu/1` EdgeTPU
//!   hook, returning pooled [`Detections2d`] (`eidos:detections_2d`) and an optional
//!   pooled RG24 bounding-box overlay `styx:frame`.
//! - [`classify`] (`eidos:ml.classify`): runs a `.tflite` image classifier,
//!   returning pooled top-K [`Classifications`] (`eidos:classifications`).
//! - [`detections_2d_json`] (`eidos:export.detections_2d_json`): serializes
//!   2D detections and/or classifications into compact JSON for Atlas and PDLib
//!   `<resource>.outputs`.

use std::fs;
use std::sync::Arc;
use std::time::Instant;

use daedalus::host::HostValue;
use daedalus::prelude::{NodeConfig, Type, WireForm, node};
use daedalus_cpu_author::{Ctx, Fault, Timed};
use daedalus_types::{
    Code, Error as TypeError, FromLiteral, Literal, TypeExpr, TypeKey, Typed, Variant,
};
use eidos_core::{
    BufferSize, ColorRange, ColorSpace, EidosError, FourCc, FrameEntry, FramePool, MediaFormat,
    Resolution, allocate_host_frame, eidos_packed_layouts,
};
use eidos_ml::backend::{AcceleratorKind, DType, InferenceBackend, MlError};
use eidos_ml::tflite::{TfliteInterpreter, TfliteModel};
use eidos_ml::vision::{
    ClassScore, Detection2d, YoloFormat, decode_topk_f32_into, decode_yolo_f32_into,
    letterbox_frame_ref_to_rgb_u8, resize_frame_ref_to_rgb_u8,
};
use serde::{Deserialize, Serialize};

use crate::frames::{StyxFrame, read_frame, styx_frame};
use crate::support::{OutputPool, fast_fmt, node_error};
use crate::types::FrameStamp;

/// Accelerator selection for Eidos ML nodes (`"auto"`, `"cpu"`, `"npu"`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, WireForm, Serialize, Deserialize)]
pub enum MlAccelerator {
    #[default]
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "cpu")]
    Cpu,
    #[serde(rename = "npu")]
    Npu,
}

impl MlAccelerator {
    /// Ordered list of supported accelerators (`one_of:...`) for `PortRule::policy`.
    pub const CHOICES_POLICY: &'static str = "one_of:auto,cpu,npu";

    pub const fn to_core(self) -> AcceleratorKind {
        match self {
            Self::Auto => AcceleratorKind::Auto,
            Self::Cpu => AcceleratorKind::Cpu,
            Self::Npu => AcceleratorKind::Npu,
        }
    }
}

impl Typed for MlAccelerator {
    const KEY: TypeKey = TypeKey::new("eidos:ml_accelerator");
    const EXPR: TypeExpr = TypeExpr::Enum(&[
        Variant {
            name: "auto",
            payload: None,
        },
        Variant {
            name: "cpu",
            payload: None,
        },
        Variant {
            name: "npu",
            payload: None,
        },
    ]);
}

impl FromLiteral for MlAccelerator {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let name = match value {
            Literal::Str(s) | Literal::Enum(s, None) => *s,
            _ => {
                return Err(TypeError::new(
                    Code::InvalidLiteral,
                    "expected \"auto\", \"cpu\", or \"npu\"",
                ));
            }
        };
        match name.to_ascii_lowercase().as_str() {
            "auto" => Ok(Self::Auto),
            "cpu" => Ok(Self::Cpu),
            "npu" => Ok(Self::Npu),
            _ => Err(TypeError::new(
                Code::InvalidLiteral,
                "unknown MlAccelerator variant",
            )),
        }
    }
}

/// One 2D bounding-box detection in source pixel coordinates.
#[derive(Clone, Debug, Default, PartialEq, Type, WireForm)]
#[type_key("eidos:ml_detection_2d")]
pub struct MlDetection2d {
    pub class_id: u32,
    pub label: String,
    pub confidence: f32,
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
}

impl MlDetection2d {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            (
                "class_id".to_owned(),
                HostValue::Int(i64::from(self.class_id)),
            ),
            ("label".to_owned(), HostValue::Text(self.label.clone())),
            (
                "confidence".to_owned(),
                HostValue::Float(f64::from(self.confidence)),
            ),
            ("x1".to_owned(), HostValue::Float(f64::from(self.x1))),
            ("y1".to_owned(), HostValue::Float(f64::from(self.y1))),
            ("x2".to_owned(), HostValue::Float(f64::from(self.x2))),
            ("y2".to_owned(), HostValue::Float(f64::from(self.y2))),
        ])
    }
}

/// Per-stage microsecond breakdown for an ML inference frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Type, WireForm)]
#[type_key("eidos:ml_stage_timing_us")]
pub struct MlStageTimingUs {
    /// Styx frame -> RGB letterbox/resize time in microseconds.
    pub preprocess_us: u64,
    /// Input tensor pack/quantize + host-to-device transfer time in microseconds.
    pub h2d_us: u64,
    /// Pure model execution time (CPU/NEON or NPU/Coral delegate) in microseconds.
    pub invoke_us: u64,
    /// Device-to-host readback + output unpack/dequantize time in microseconds.
    pub d2h_us: u64,
    /// YOLO box decode + IoU NMS (or Top-K softmax) time in microseconds.
    pub postprocess_us: u64,
    /// Total end-to-end ML pipeline time in microseconds.
    pub total_us: u64,
}

impl MlStageTimingUs {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            (
                "preprocess_us".to_owned(),
                HostValue::Int(self.preprocess_us as i64),
            ),
            ("h2d_us".to_owned(), HostValue::Int(self.h2d_us as i64)),
            (
                "invoke_us".to_owned(),
                HostValue::Int(self.invoke_us as i64),
            ),
            ("d2h_us".to_owned(), HostValue::Int(self.d2h_us as i64)),
            (
                "postprocess_us".to_owned(),
                HostValue::Int(self.postprocess_us as i64),
            ),
            ("total_us".to_owned(), HostValue::Int(self.total_us as i64)),
        ])
    }
}

/// 2D object detections emitted by `eidos:ml.yolo_detect` (`eidos:detections_2d`).
#[derive(Clone, Debug, Default, PartialEq, Type, WireForm)]
#[type_key("eidos:detections_2d")]
pub struct Detections2d {
    pub timestamp_ns: u64,
    pub sequence: u64,
    pub frame_width: u32,
    pub frame_height: u32,
    pub accelerator: String,
    pub timing_us: MlStageTimingUs,
    pub items: Vec<MlDetection2d>,
}

impl Detections2d {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            (
                "timestamp_ns".to_owned(),
                HostValue::Int(self.timestamp_ns as i64),
            ),
            ("sequence".to_owned(), HostValue::Int(self.sequence as i64)),
            (
                "frame_width".to_owned(),
                HostValue::Int(i64::from(self.frame_width)),
            ),
            (
                "frame_height".to_owned(),
                HostValue::Int(i64::from(self.frame_height)),
            ),
            (
                "accelerator".to_owned(),
                HostValue::Text(self.accelerator.clone()),
            ),
            ("timing_us".to_owned(), self.timing_us.to_host_value()),
            (
                "items".to_owned(),
                HostValue::List(
                    self.items
                        .iter()
                        .map(MlDetection2d::to_host_value)
                        .collect(),
                ),
            ),
        ])
    }
}

/// One top-K class prediction.
#[derive(Clone, Debug, Default, PartialEq, Type, WireForm)]
#[type_key("eidos:ml_class_score")]
pub struct MlClassScore {
    pub class_id: u32,
    pub label: String,
    pub confidence: f32,
}

impl MlClassScore {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            (
                "class_id".to_owned(),
                HostValue::Int(i64::from(self.class_id)),
            ),
            ("label".to_owned(), HostValue::Text(self.label.clone())),
            (
                "confidence".to_owned(),
                HostValue::Float(f64::from(self.confidence)),
            ),
        ])
    }
}

/// Image classification scores emitted by `eidos:ml.classify` (`eidos:classifications`).
#[derive(Clone, Debug, Default, PartialEq, Type, WireForm)]
#[type_key("eidos:classifications")]
pub struct Classifications {
    pub timestamp_ns: u64,
    pub sequence: u64,
    pub accelerator: String,
    pub timing_us: MlStageTimingUs,
    pub items: Vec<MlClassScore>,
}

impl Classifications {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            (
                "timestamp_ns".to_owned(),
                HostValue::Int(self.timestamp_ns as i64),
            ),
            ("sequence".to_owned(), HostValue::Int(self.sequence as i64)),
            (
                "accelerator".to_owned(),
                HostValue::Text(self.accelerator.clone()),
            ),
            ("timing_us".to_owned(), self.timing_us.to_host_value()),
            (
                "items".to_owned(),
                HostValue::List(self.items.iter().map(MlClassScore::to_host_value).collect()),
            ),
        ])
    }
}

// ---------------------------------------------------------------------------
// Shared model loading, tensor packing, and overlay drawing helpers
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ModelKey {
    pub(crate) model_path: String,
    pub(crate) labels_path: String,
    pub(crate) accelerator: MlAccelerator,
    pub(crate) npu_device: String,
    pub(crate) lemnos_socket: String,
}

/// The socket `lemnosd` listens on unless its configuration says otherwise; the ML nodes'
/// `lemnos_socket` default.
pub const DEFAULT_LEMNOS_SOCKET: &str = "/run/lemnos/lemnosd.sock";

pub(crate) struct LoadedModel {
    pub(crate) interp: TfliteInterpreter,
    pub(crate) labels: Vec<String>,
    pub(crate) in_w: u32,
    pub(crate) in_h: u32,
    pub(crate) in_c: usize,
    pub(crate) rgb_buf: Vec<u8>,
    pub(crate) out_f32: Vec<f32>,
    /// An SSD-form model's `TFLite_Detection_PostProcess` outputs among the model's outputs:
    /// `[boxes, classes, scores, count]`.
    pub(crate) ssd_outputs: Option<[usize; 4]>,
}

/// The delegate an Edge TPU model runs through: the Lemnos `npu/1` device `npu_device` (the
/// first one when empty) on `lemnosd` at `lemnos_socket`. The link is made at the first run and
/// made again whenever it breaks, so a model loads whether or not the device is up yet.
#[cfg(feature = "lemnos-npu")]
fn npu_delegate(
    npu_device: &str,
    lemnos_socket: &str,
) -> Result<Box<dyn eidos_ml::NpuDelegate>, Fault> {
    use crate::lemnos_npu::{LemnosLink, LemnosNpuDelegate, frame_ltpu};
    let socket = if lemnos_socket.is_empty() {
        DEFAULT_LEMNOS_SOCKET
    } else {
        lemnos_socket
    };
    Ok(Box::new(LemnosNpuDelegate::new(
        npu_device,
        LemnosLink::connector(socket.into(), npu_device.to_owned()),
        frame_ltpu,
    )))
}

#[cfg(not(feature = "lemnos-npu"))]
fn npu_delegate(
    _npu_device: &str,
    _lemnos_socket: &str,
) -> Result<Box<dyn eidos_ml::NpuDelegate>, Fault> {
    Err(Fault {
        code: 1,
        reason: "an Edge TPU model needs eidos-daedalus built with the lemnos-npu feature",
    })
}

/// A failed run as a fault, keeping the reason the interpreter or its NPU delegate gave.
pub(crate) fn run_fault(e: &MlError) -> Fault {
    let reason = match e {
        MlError::InvalidFormat(r)
        | MlError::UnsupportedOp(r)
        | MlError::ShapeMismatch(r)
        | MlError::IndexOutOfBounds(r)
        | MlError::NpuUnavailable(r) => r,
        MlError::NpuRefused(why) => kept_reason(why),
        MlError::Io(_) => "the NPU link to lemnosd failed; retrying after a backoff",
    };
    Fault { code: 1, reason }
}

/// A fault's reason must live as long as the program: a reason built at run time (one that
/// carries numbers) is kept once per distinct text, so a fault repeated every frame keeps no
/// more. Past `KEPT_REASONS` distinct texts the generic reason is given instead.
fn kept_reason(text: &str) -> &'static str {
    use std::sync::{Mutex, PoisonError};
    const KEPT_REASONS: usize = 32;
    static KEPT: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(&reason) = kept.iter().find(|&&r| r == text) {
        return reason;
    }
    if kept.len() >= KEPT_REASONS {
        return "the NPU refused the model (more distinct reasons than are kept)";
    }
    let reason: &'static str = Box::leak(text.to_owned().into_boxed_str());
    kept.push(reason);
    reason
}

fn load_labels(path: &str) -> Vec<String> {
    if path.is_empty() {
        return Vec::new();
    }
    fs::read_to_string(path)
        .map(|text| parse_labels(&text))
        .unwrap_or_default()
}

/// Highest class id an `id  name` labels file may give (a bound on the table it builds).
const MAX_LABEL_ID: u32 = 65_535;

/// Splits an `id  name` labels line into its id and name.
fn numbered_label(line: &str) -> Option<(u32, &str)> {
    let (id, name) = line.split_once(char::is_whitespace)?;
    let id = id.parse::<u32>().ok().filter(|&id| id <= MAX_LABEL_ID)?;
    let name = name.trim();
    (!name.is_empty()).then_some((id, name))
}

/// Labels indexed by class id. A file whose every non-empty line is `id  name` (`0  person`)
/// puts each name at its id; ids it skips stay empty. Any other file is one name per line, the
/// first line class 0.
fn parse_labels(text: &str) -> Vec<String> {
    let lines = || text.lines().map(str::trim).filter(|l| !l.is_empty());
    let numbered = lines().next().is_some() && lines().all(|l| numbered_label(l).is_some());
    if !numbered {
        return lines().map(ToOwned::to_owned).collect();
    }
    let mut labels = Vec::new();
    for (id, name) in lines().filter_map(numbered_label) {
        let id = id as usize;
        if labels.len() <= id {
            labels.resize(id + 1, String::new());
        }
        name.clone_into(&mut labels[id]);
    }
    labels
}

pub(crate) fn load_tflite_model(
    model_path: &str,
    labels_path: &str,
    accelerator: MlAccelerator,
    npu_device: &str,
    lemnos_socket: &str,
) -> Result<LoadedModel, Fault> {
    let bytes = fs::read(model_path).map_err(|_| Fault {
        code: 1,
        reason: "failed to read .tflite model file",
    })?;
    let model = TfliteModel::from_bytes(&bytes).map_err(|_| Fault {
        code: 1,
        reason: "invalid .tflite FlatBuffer model",
    })?;
    if accelerator == MlAccelerator::Npu && !model.has_edgetpu_ops() {
        return Err(Fault {
            code: 1,
            reason: "NPU requested but model has no edgetpu-custom-op delegate payload",
        });
    }
    if accelerator == MlAccelerator::Cpu && model.has_edgetpu_ops() {
        return Err(Fault {
            code: 1,
            reason: "accelerator is cpu but the model is compiled for the Edge TPU",
        });
    }
    let delegate = if model.has_edgetpu_ops() {
        Some(npu_delegate(npu_device, lemnos_socket)?)
    } else {
        None
    };
    let interp = TfliteInterpreter::new(model, delegate).map_err(|_| Fault {
        code: 1,
        reason: "failed to initialize TFLite interpreter",
    })?;
    let in_spec = interp.inputs().first().ok_or(Fault {
        code: 1,
        reason: "model has no input tensors",
    })?;
    let (in_h, in_w, in_c) = match in_spec.shape.as_slice() {
        [_, h, w, c] => (*h as u32, *w as u32, *c),
        [h, w, c] => (*h as u32, *w as u32, *c),
        _ => {
            return Err(Fault {
                code: 1,
                reason: "expected 3D/4D NHWC image input tensor",
            });
        }
    };
    let out_elems = interp.outputs().first().map_or(0, |o| o.elem_count());
    let ssd_outputs = interp.model().detection_postprocess_outputs();
    Ok(LoadedModel {
        interp,
        labels: load_labels(labels_path),
        in_w: in_w.max(1),
        in_h: in_h.max(1),
        in_c: in_c.max(1),
        rgb_buf: vec![0u8; (in_w.max(1) as usize) * (in_h.max(1) as usize) * 3],
        out_f32: vec![0.0f32; out_elems],
        ssd_outputs,
    })
}

/// Packs letterboxed `rgb_buf` into `interp`'s input tensor 0 (`F32`, `I8`, or `U8`)
/// with zero heap allocations.
pub(crate) fn pack_rgb_into_input(loaded: &mut LoadedModel) -> Result<(), Fault> {
    let (dtype, q) = loaded
        .interp
        .inputs()
        .first()
        .map(|s| (s.dtype, s.quant))
        .ok_or(Fault {
            code: 1,
            reason: "missing input tensor",
        })?;
    let dst = loaded.interp.input_bytes_mut(0).map_err(|_| Fault {
        code: 1,
        reason: "failed to borrow input tensor",
    })?;
    let pixels = (loaded.in_w as usize) * (loaded.in_h as usize);
    let in_c = loaded.in_c;
    match dtype {
        DType::F32 => {
            for p in 0..pixels {
                for c in 0..in_c.min(3) {
                    let v = f32::from(loaded.rgb_buf[p * 3 + c]) / 255.0;
                    let off = (p * in_c + c) * 4;
                    if off + 4 <= dst.len() {
                        dst[off..off + 4].copy_from_slice(&v.to_le_bytes());
                    }
                }
            }
        }
        DType::I8 => {
            let mut lut = [0u8; 256];
            for (v, slot) in lut.iter_mut().enumerate() {
                *slot = q.quantize_i8(v as f32 / 255.0) as u8;
            }
            for p in 0..pixels {
                for c in 0..in_c.min(3) {
                    let off = p * in_c + c;
                    if off < dst.len() {
                        dst[off] = lut[usize::from(loaded.rgb_buf[p * 3 + c])];
                    }
                }
            }
        }
        DType::U8 => {
            for p in 0..pixels {
                for c in 0..in_c.min(3) {
                    let off = p * in_c + c;
                    if off < dst.len() {
                        dst[off] = loaded.rgb_buf[p * 3 + c];
                    }
                }
            }
        }
        _ => {
            return Err(Fault {
                code: 1,
                reason: "unsupported ML input tensor dtype",
            });
        }
    }
    Ok(())
}

/// Reads output tensor 0 into `loaded.out_f32` (dequantizing `I8`/`U8` if needed)
/// with zero heap allocations.
pub(crate) fn unpack_output_to_f32(loaded: &mut LoadedModel) -> Result<(), Fault> {
    let spec = loaded.interp.outputs().first().ok_or(Fault {
        code: 1,
        reason: "missing output tensor",
    })?;
    let dtype = spec.dtype;
    let quant = spec.quant;
    let bytes = loaded.interp.output_bytes(0).map_err(|_| Fault {
        code: 1,
        reason: "failed to read output tensor",
    })?;
    loaded.out_f32.clear();
    match dtype {
        DType::F32 => {
            for c in bytes.as_chunks::<4>().0 {
                loaded.out_f32.push(f32::from_le_bytes(*c));
            }
        }
        DType::I8 => {
            for &b in bytes {
                loaded.out_f32.push(quant.dequantize_i8(b as i8));
            }
        }
        DType::U8 => {
            for &b in bytes {
                loaded
                    .out_f32
                    .push((i32::from(b) - quant.zero_point) as f32 * quant.scale);
            }
        }
        _ => {
            return Err(Fault {
                code: 1,
                reason: "unsupported ML output tensor dtype",
            });
        }
    }
    Ok(())
}

/// Reads an SSD-form model's `TFLite_Detection_PostProcess` outputs (`outputs`: boxes,
/// classes, scores, count) into `dets` as source-pixel boxes: the input was a stretch of the
/// `src_w` x `src_h` frame, so a normalised `x` maps to `x * src_w` (clamped to the frame).
/// Keeps the detections scoring at least `confidence`; allocates nothing once `dets` has room.
pub(crate) fn read_ssd_detections(
    interp: &TfliteInterpreter,
    outputs: [usize; 4],
    src_w: u32,
    src_h: u32,
    confidence: f32,
    dets: &mut Vec<Detection2d>,
) -> Result<(), Fault> {
    let tensor = |i: usize| {
        interp
            .output_bytes(outputs[i])
            .map(|b| b.as_chunks::<4>().0)
            .map_err(|_| Fault {
                code: 1,
                reason: "failed to read a detection postprocess output",
            })
    };
    let (boxes, classes, scores) = (tensor(0)?, tensor(1)?, tensor(2)?);
    let count = tensor(3)?
        .first()
        .map_or(0.0, |c| f32::from_le_bytes(*c))
        .max(0.0) as usize;
    let count = count
        .min(scores.len())
        .min(classes.len())
        .min(boxes.len() / 4);
    let (w, h) = (src_w as f32, src_h as f32);
    dets.clear();
    for i in 0..count {
        let score = f32::from_le_bytes(scores[i]);
        if score < confidence {
            continue;
        }
        let v = |k: usize| f32::from_le_bytes(boxes[i * 4 + k]);
        let (ymin, xmin, ymax, xmax) = (v(0), v(1), v(2), v(3));
        dets.push(Detection2d {
            class_id: f32::from_le_bytes(classes[i]).max(0.0) as u32,
            confidence: score,
            x1: (xmin * w).clamp(0.0, w),
            y1: (ymin * h).clamp(0.0, h),
            x2: (xmax * w).clamp(0.0, w),
            y2: (ymax * h).clamp(0.0, h),
        });
    }
    Ok(())
}

#[inline]
pub(crate) fn write_label_into(dst: &mut String, labels: &[String], class_id: u32) {
    dst.clear();
    if let Some(lbl) = labels.get(class_id as usize).filter(|l| !l.is_empty()) {
        dst.push_str(lbl);
    } else {
        dst.push_str("class_");
        fast_fmt::push_u32(dst, class_id);
    }
}

pub(crate) fn acquire_rg24_overlay(
    pool_slot: &mut Option<((u32, u32), FramePool<()>)>,
    w: u32,
    h: u32,
    stamp: FrameStamp,
) -> Result<eidos_core::FrameLease, EidosError> {
    let res = Resolution::new(w, h).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "ml overlay requires non-zero resolution",
    })?;
    let format = MediaFormat::new(FourCc::RG24, res, ColorSpace::Unknown, ColorRange::Full);
    let layouts = eidos_packed_layouts(FourCc::RG24, w, h, None, None)?;
    let span = layouts.span().ok_or(EidosError::InvalidFrameDescriptor {
        reason: "ml overlay span overflowed",
    })?;
    let need_new = pool_slot.as_ref().is_none_or(|(sz, _)| *sz != (w, h));
    if need_new {
        let pool = FramePool::host(4, BufferSize::new(span.max(1), 0))?;
        *pool_slot = Some(((w, h), pool));
    }
    let entry = FrameEntry::new(stamp.sequence, stamp.timestamp_ns, format, layouts);
    if let Some((_, pool)) = pool_slot.as_ref()
        && let Ok(lease) = pool.acquire(entry)
    {
        return Ok(lease);
    }
    allocate_host_frame(format, stamp.timestamp_ns, None, None)
}

pub(crate) fn draw_box_rg24(
    buf: &mut [u8],
    stride: usize,
    w: usize,
    h: usize,
    det: &Detection2d,
    color: [u8; 3],
) {
    let x1 = (det.x1.round() as isize).clamp(0, w.saturating_sub(1) as isize) as usize;
    let y1 = (det.y1.round() as isize).clamp(0, h.saturating_sub(1) as isize) as usize;
    let x2 = (det.x2.round() as isize).clamp(0, w.saturating_sub(1) as isize) as usize;
    let y2 = (det.y2.round() as isize).clamp(0, h.saturating_sub(1) as isize) as usize;
    if x2 <= x1 || y2 <= y1 {
        return;
    }
    for x in x1..=x2 {
        for &y in &[y1, y2] {
            let o = y * stride + x * 3;
            if o + 3 <= buf.len() {
                buf[o..o + 3].copy_from_slice(&color);
            }
        }
    }
    for y in y1..=y2 {
        for &x in &[x1, x2] {
            let o = y * stride + x * 3;
            if o + 3 <= buf.len() {
                buf[o..o + 3].copy_from_slice(&color);
            }
        }
    }
}

pub(crate) fn class_color(class_id: u32) -> [u8; 3] {
    const PALETTE: &[[u8; 3]] = &[
        [46, 204, 113],
        [52, 152, 219],
        [231, 76, 60],
        [241, 196, 15],
        [155, 89, 182],
        [26, 188, 156],
        [230, 126, 34],
        [236, 240, 241],
    ];
    PALETTE[(class_id as usize) % PALETTE.len()]
}

// ---------------------------------------------------------------------------
// 1. eidos:ml.yolo_detect
// ---------------------------------------------------------------------------

/// Configuration of `eidos:ml.yolo_detect`.
#[derive(Clone, Debug, PartialEq, NodeConfig)]
pub struct YoloDetectConfig {
    #[port(
        default = "",
        description = "Path to a YOLOv5/v8/v11 .tflite model, or an SSD-form one ending in TFLite_Detection_PostProcess (empty = standby).",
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
        default = 0.25,
        min = 0.01,
        max = 0.99,
        step = 0.01,
        description = "Minimum detection confidence threshold.",
        label = "Confidence",
        group = "Detection",
        advanced = false
    )]
    pub confidence: f64,
    #[port(
        default = 0.45,
        min = 0.05,
        max = 0.95,
        step = 0.05,
        description = "Class-aware IoU NMS suppression threshold (YOLO heads; an SSD-form model runs its own NMS).",
        label = "IoU threshold",
        group = "Detection",
        advanced = false
    )]
    pub iou_threshold: f64,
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
        default = true,
        description = "Emit an annotated RG24 bounding-box preview frame on the overlay output.",
        label = "Draw overlay",
        group = "Output",
        advanced = false
    )]
    pub draw_overlay: bool,
}

impl Default for YoloDetectConfig {
    fn default() -> Self {
        Self {
            model_path: String::new(),
            labels_path: String::new(),
            confidence: 0.25,
            iou_threshold: 0.45,
            accelerator: MlAccelerator::Auto,
            npu_device: String::new(),
            lemnos_socket: DEFAULT_LEMNOS_SOCKET.to_owned(),
            draw_overlay: true,
        }
    }
}

/// Persistent cached interpreter, scratch buffers, and pooled outputs for [`yolo_detect`].
#[derive(Default)]
pub struct YoloDetectState {
    key: Option<ModelKey>,
    loaded: Option<LoadedModel>,
    cand_scratch: Vec<Detection2d>,
    det_scratch: Vec<Detection2d>,
    pool: OutputPool<Detections2d>,
    overlay_pool: Option<((u32, u32), FramePool<()>)>,
}

/// Runs a YOLOv5/v8/v11 `.tflite` object detector on `frame`, emitting pooled
/// `detections` (`eidos:detections_2d`) and an optional RG24 `overlay` frame.
///
/// A model whose outputs are a `TFLite_Detection_PostProcess` op's four (boxes, classes,
/// scores, count; SSD MobileNet, EfficientDet-Lite) is an SSD-form detector: its input is a
/// stretch of the frame, not a letterbox, its detections are the op's (class ids 0-based, the
/// op's own NMS) kept when they score at least `confidence`, and their boxes map back by the
/// stretch.
#[node(
    id = "eidos:ml.yolo_detect",
    summary = "Runs a YOLOv5/v8/v11 or SSD-form (TFLite_Detection_PostProcess) TFLite object detector on CPU/NEON or NPU with letterbox (YOLO) or stretch (SSD) pre-processing, NMS, and optional bounding-box overlay",
    inputs("frame", config = YoloDetectConfig),
    outputs("detections", "overlay"),
    metrics(
        infer_ns = "ns",
        preprocess_ns = "ns",
        h2d_ns = "ns",
        invoke_ns = "ns",
        d2h_ns = "ns",
        postprocess_ns = "ns",
        total_ns = "ns"
    ),
    state(YoloDetectState)
)]
pub fn yolo_detect(
    ctx: &Ctx,
    frame: &StyxFrame,
    config: YoloDetectConfig,
    state: &mut YoloDetectState,
) -> Result<(Arc<Detections2d>, Option<StyxFrame>), Fault> {
    let stamp = FrameStamp::of(frame);
    let read = read_frame(frame).map_err(node_error)?;
    let fref = read.frame_ref();
    let res = fref.format().resolution;
    let (fw, fh) = (res.width.get(), res.height.get());

    if config.model_path.is_empty() {
        let empty = state
            .pool
            .fill::<!>(
                || Ok(Detections2d::default()),
                |out| {
                    out.timestamp_ns = stamp.timestamp_ns;
                    out.sequence = stamp.sequence;
                    out.frame_width = fw;
                    out.frame_height = fh;
                    out.accelerator.clear();
                    out.accelerator.push_str("standby");
                    out.timing_us = MlStageTimingUs::default();
                    out.items.clear();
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
            model_path: config.model_path,
            labels_path: config.labels_path,
            accelerator: config.accelerator,
            npu_device: config.npu_device,
            lemnos_socket: config.lemnos_socket,
        });
    }

    let loaded = state.loaded.as_mut().expect("loaded model");
    let accel_str = loaded.interp.active_accelerator().as_str();

    let (stage_timing, stage_ns) = ctx.timed(
        YoloDetectMetric::InferNs,
        || -> Result<(MlStageTimingUs, [u64; 6]), Fault> {
            let confidence = config.confidence.clamp(0.01, 0.99) as f32;
            let t0 = Instant::now();
            let (t1, t2, t3, t4, t5) = if let Some(outputs) = loaded.ssd_outputs {
                resize_frame_ref_to_rgb_u8(fref, loaded.in_w, loaded.in_h, &mut loaded.rgb_buf)
                    .map_err(|_| Fault {
                        code: 1,
                        reason: "ssd stretch resize failed",
                    })?;
                let t1 = Instant::now();
                pack_rgb_into_input(loaded)?;
                let t2 = Instant::now();
                loaded.interp.run().map_err(|e| run_fault(&e))?;
                let t3 = Instant::now();
                // The op's outputs are final detections (its decode and NMS ran in `run`):
                // reading and thresholding them is the postprocess, with no readback before.
                read_ssd_detections(
                    &loaded.interp,
                    outputs,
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
                    reason: "yolo letterbox failed",
                })?;
                let t1 = Instant::now();
                pack_rgb_into_input(loaded)?;
                let t2 = Instant::now();
                loaded.interp.run().map_err(|e| run_fault(&e))?;
                let t3 = Instant::now();
                unpack_output_to_f32(loaded)?;
                let t4 = Instant::now();
                let out_shape = loaded
                    .interp
                    .outputs()
                    .first()
                    .map(|s| s.shape.as_slice())
                    .unwrap_or(&[]);
                decode_yolo_f32_into(
                    &loaded.out_f32,
                    out_shape,
                    YoloFormat::Auto,
                    lb,
                    confidence,
                    config.iou_threshold.clamp(0.05, 0.95) as f32,
                    128,
                    &mut state.cand_scratch,
                    &mut state.det_scratch,
                );
                (t1, t2, t3, t4, Instant::now())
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
            Ok((
                MlStageTimingUs {
                    preprocess_us: preprocess_ns / 1_000,
                    h2d_us: h2d_ns / 1_000,
                    invoke_us: invoke_ns / 1_000,
                    d2h_us: d2h_ns / 1_000,
                    postprocess_us: post_ns / 1_000,
                    total_us: total_ns / 1_000,
                },
                [preprocess_ns, h2d_ns, invoke_ns, d2h_ns, post_ns, total_ns],
            ))
        },
    )?;
    ctx.metric(YoloDetectMetric::PreprocessNs, stage_ns[0]);
    ctx.metric(YoloDetectMetric::H2dNs, stage_ns[1]);
    ctx.metric(YoloDetectMetric::InvokeNs, stage_ns[2]);
    ctx.metric(YoloDetectMetric::D2hNs, stage_ns[3]);
    ctx.metric(YoloDetectMetric::PostprocessNs, stage_ns[4]);
    ctx.metric(YoloDetectMetric::TotalNs, stage_ns[5]);

    let labels = &loaded.labels;
    let dets = &state.det_scratch;
    let detections = state
        .pool
        .fill::<!>(
            || Ok(Detections2d::default()),
            |out| {
                out.timestamp_ns = stamp.timestamp_ns;
                out.sequence = stamp.sequence;
                out.frame_width = fw;
                out.frame_height = fh;
                out.accelerator.clear();
                out.accelerator.push_str(accel_str);
                out.timing_us = stage_timing;
                // Reuse existing String buffers in `out.items` for 0 warm allocations.
                if out.items.len() < dets.len() {
                    out.items.resize_with(dets.len(), MlDetection2d::default);
                } else {
                    out.items.truncate(dets.len());
                }
                for (dst, src) in out.items.iter_mut().zip(dets.iter()) {
                    dst.class_id = src.class_id;
                    write_label_into(&mut dst.label, labels, src.class_id);
                    dst.confidence = src.confidence;
                    dst.x1 = src.x1;
                    dst.y1 = src.y1;
                    dst.x2 = src.x2;
                    dst.y2 = src.y2;
                }
                Ok(())
            },
        )
        .expect("infallible");

    let overlay = if config.draw_overlay {
        let mut lease =
            acquire_rg24_overlay(&mut state.overlay_pool, fw, fh, stamp).map_err(node_error)?;
        {
            let mut planes = lease.write().ok_or(Fault {
                code: 1,
                reason: "yolo overlay not writable",
            })?;
            let plane = planes.plane(0).ok_or(Fault {
                code: 1,
                reason: "yolo overlay missing plane 0",
            })?;
            // Copy source frame into RG24 background via letterbox 1:1 (exact same dims).
            let _ = letterbox_frame_ref_to_rgb_u8(fref, fw, fh, 0, plane.data);
            for det in &state.det_scratch {
                draw_box_rg24(
                    plane.data,
                    plane.stride,
                    fw as usize,
                    fh as usize,
                    det,
                    class_color(det.class_id),
                );
            }
        }
        styx_frame(lease)
    } else {
        None
    };

    Ok((detections, overlay))
}

// ---------------------------------------------------------------------------
// 2. eidos:ml.classify
// ---------------------------------------------------------------------------

/// Configuration of `eidos:ml.classify`.
#[derive(Clone, Debug, PartialEq, NodeConfig)]
pub struct ClassifyConfig {
    #[port(
        default = "",
        description = "Path to a TFLite image classification .tflite model file (empty = standby).",
        label = "Model path",
        group = "Model",
        advanced = false
    )]
    pub model_path: String,
    #[port(
        default = "",
        description = "Optional path to a newline-delimited class labels text file.",
        label = "Labels path",
        group = "Model",
        advanced = false
    )]
    pub labels_path: String,
    #[port(
        default = 5,
        min = 1,
        max = 50,
        step = 1,
        description = "Maximum number of top-scoring classes to emit.",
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
}

impl Default for ClassifyConfig {
    fn default() -> Self {
        Self {
            model_path: String::new(),
            labels_path: String::new(),
            top_k: 5,
            accelerator: MlAccelerator::Auto,
            npu_device: String::new(),
            lemnos_socket: DEFAULT_LEMNOS_SOCKET.to_owned(),
        }
    }
}

/// Persistent cached interpreter and pooled outputs for [`classify`].
#[derive(Default)]
pub struct ClassifyState {
    key: Option<ModelKey>,
    loaded: Option<LoadedModel>,
    score_scratch: Vec<ClassScore>,
    pool: OutputPool<Classifications>,
}

/// Runs a `.tflite` image classifier on `frame`, emitting pooled top-K
/// `classes` (`eidos:classifications`).
#[node(
    id = "eidos:ml.classify",
    summary = "Runs a TFLite image classifier on CPU/NEON or NPU with letterbox pre-processing and top-K decoding",
    inputs("frame", config = ClassifyConfig),
    outputs("classes"),
    metrics(
        infer_ns = "ns",
        preprocess_ns = "ns",
        h2d_ns = "ns",
        invoke_ns = "ns",
        d2h_ns = "ns",
        postprocess_ns = "ns",
        total_ns = "ns"
    ),
    state(ClassifyState)
)]
pub fn classify(
    ctx: &Ctx,
    frame: &StyxFrame,
    config: ClassifyConfig,
    state: &mut ClassifyState,
) -> Result<Arc<Classifications>, Fault> {
    let stamp = FrameStamp::of(frame);
    let read = read_frame(frame).map_err(node_error)?;
    let fref = read.frame_ref();

    if config.model_path.is_empty() {
        let empty = state
            .pool
            .fill::<!>(
                || Ok(Classifications::default()),
                |out| {
                    out.timestamp_ns = stamp.timestamp_ns;
                    out.sequence = stamp.sequence;
                    out.accelerator.clear();
                    out.accelerator.push_str("standby");
                    out.timing_us = MlStageTimingUs::default();
                    out.items.clear();
                    Ok(())
                },
            )
            .expect("infallible");
        return Ok(empty);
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
            model_path: config.model_path,
            labels_path: config.labels_path,
            accelerator: config.accelerator,
            npu_device: config.npu_device,
            lemnos_socket: config.lemnos_socket,
        });
    }

    let loaded = state.loaded.as_mut().expect("loaded model");
    let accel_str = loaded.interp.active_accelerator().as_str();

    let (stage_timing, stage_ns) = ctx.timed(
        ClassifyMetric::InferNs,
        || -> Result<(MlStageTimingUs, [u64; 6]), Fault> {
            let t0 = Instant::now();
            let _ = letterbox_frame_ref_to_rgb_u8(
                fref,
                loaded.in_w,
                loaded.in_h,
                0,
                &mut loaded.rgb_buf,
            )
            .map_err(|_| Fault {
                code: 1,
                reason: "classify letterbox failed",
            })?;
            let t1 = Instant::now();
            pack_rgb_into_input(loaded)?;
            let t2 = Instant::now();
            loaded.interp.run().map_err(|e| run_fault(&e))?;
            let t3 = Instant::now();
            unpack_output_to_f32(loaded)?;
            let t4 = Instant::now();
            // Apply softmax only if the model does not already end in Softmax and
            // its outputs are unnormalized logits rather than probabilities.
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
                config.top_k.max(1) as usize,
                apply_softmax,
                &mut state.score_scratch,
            );
            let t5 = Instant::now();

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
            Ok((
                MlStageTimingUs {
                    preprocess_us: preprocess_ns / 1_000,
                    h2d_us: h2d_ns / 1_000,
                    invoke_us: invoke_ns / 1_000,
                    d2h_us: d2h_ns / 1_000,
                    postprocess_us: post_ns / 1_000,
                    total_us: total_ns / 1_000,
                },
                [preprocess_ns, h2d_ns, invoke_ns, d2h_ns, post_ns, total_ns],
            ))
        },
    )?;
    ctx.metric(ClassifyMetric::PreprocessNs, stage_ns[0]);
    ctx.metric(ClassifyMetric::H2dNs, stage_ns[1]);
    ctx.metric(ClassifyMetric::InvokeNs, stage_ns[2]);
    ctx.metric(ClassifyMetric::D2hNs, stage_ns[3]);
    ctx.metric(ClassifyMetric::PostprocessNs, stage_ns[4]);
    ctx.metric(ClassifyMetric::TotalNs, stage_ns[5]);

    let labels = &loaded.labels;
    let scores = &state.score_scratch;
    let out = state
        .pool
        .fill::<!>(
            || Ok(Classifications::default()),
            |dst| {
                dst.timestamp_ns = stamp.timestamp_ns;
                dst.sequence = stamp.sequence;
                dst.accelerator.clear();
                dst.accelerator.push_str(accel_str);
                dst.timing_us = stage_timing;
                if dst.items.len() < scores.len() {
                    dst.items.resize_with(scores.len(), MlClassScore::default);
                } else {
                    dst.items.truncate(scores.len());
                }
                for (item, src) in dst.items.iter_mut().zip(scores.iter()) {
                    item.class_id = src.class_id;
                    write_label_into(&mut item.label, labels, src.class_id);
                    item.confidence = src.confidence;
                }
                Ok(())
            },
        )
        .expect("infallible");

    Ok(out)
}

// ---------------------------------------------------------------------------
// 3. eidos:export.detections_2d_json
// ---------------------------------------------------------------------------

/// Formats [`Detections2d`] and/or [`Classifications`] into a compact JSON
/// payload for Atlas and PDLib `<resource>.outputs`.
pub fn format_detections_2d_json(
    detections: Option<&Detections2d>,
    classes: Option<&Classifications>,
) -> String {
    let (timestamp_ns, sequence) = detections
        .map(|d| (d.timestamp_ns, d.sequence))
        .or_else(|| classes.map(|c| (c.timestamp_ns, c.sequence)))
        .unwrap_or((0, 0));
    let (w, h) = detections.map_or((0, 0), |d| (d.frame_width, d.frame_height));
    let accel = detections
        .map(|d| d.accelerator.as_str())
        .or_else(|| classes.map(|c| c.accelerator.as_str()))
        .unwrap_or("standby");
    let timing = detections
        .map(|d| d.timing_us)
        .or_else(|| classes.map(|c| c.timing_us))
        .unwrap_or_default();
    let det_count = detections.map_or(0, |d| d.items.len());
    let cls_count = classes.map_or(0, |c| c.items.len());

    let mut out = String::with_capacity(256 + det_count * 128 + cls_count * 96);
    out.push_str("{\"sequence\":");
    fast_fmt::push_u64(&mut out, sequence);
    out.push_str(",\"timestamp_ns\":");
    fast_fmt::push_u64(&mut out, timestamp_ns);
    out.push_str(",\"width\":");
    fast_fmt::push_u32(&mut out, w);
    out.push_str(",\"height\":");
    fast_fmt::push_u32(&mut out, h);
    out.push_str(",\"accelerator\":");
    fast_fmt::push_json_str(&mut out, accel);
    out.push_str(",\"timing_us\":{\"preprocess_us\":");
    fast_fmt::push_u64(&mut out, timing.preprocess_us);
    out.push_str(",\"h2d_us\":");
    fast_fmt::push_u64(&mut out, timing.h2d_us);
    out.push_str(",\"invoke_us\":");
    fast_fmt::push_u64(&mut out, timing.invoke_us);
    out.push_str(",\"d2h_us\":");
    fast_fmt::push_u64(&mut out, timing.d2h_us);
    out.push_str(",\"postprocess_us\":");
    fast_fmt::push_u64(&mut out, timing.postprocess_us);
    out.push_str(",\"total_us\":");
    fast_fmt::push_u64(&mut out, timing.total_us);
    out.push_str("},\"detections\":[");
    if let Some(d) = detections {
        for (i, item) in d.items.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str("{\"class_id\":");
            fast_fmt::push_u32(&mut out, item.class_id);
            out.push_str(",\"label\":");
            fast_fmt::push_json_str(&mut out, &item.label);
            out.push_str(",\"confidence\":");
            fast_fmt::push_f32_fixed(&mut out, item.confidence, 4);
            out.push_str(",\"bbox\":[");
            fast_fmt::push_f32_fixed(&mut out, item.x1, 2);
            out.push(',');
            fast_fmt::push_f32_fixed(&mut out, item.y1, 2);
            out.push(',');
            fast_fmt::push_f32_fixed(&mut out, item.x2, 2);
            out.push(',');
            fast_fmt::push_f32_fixed(&mut out, item.y2, 2);
            out.push_str("]}");
        }
    }
    out.push_str("],\"classes\":[");
    if let Some(c) = classes {
        for (i, item) in c.items.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str("{\"class_id\":");
            fast_fmt::push_u32(&mut out, item.class_id);
            out.push_str(",\"label\":");
            fast_fmt::push_json_str(&mut out, &item.label);
            out.push_str(",\"confidence\":");
            fast_fmt::push_f32_fixed(&mut out, item.confidence, 4);
            out.push('}');
        }
    }
    out.push_str("]}");
    out
}

/// Exports 2D object detections (`eidos:detections_2d`) and/or classifications
/// (`eidos:classifications`) as a compact JSON string (`str`).
#[node(
    id = "eidos:export.detections_2d_json",
    summary = "Exports 2D ML object detections and/or classifications as compact JSON for Atlas and PDLib",
    inputs("detections", "classes"),
    outputs("json"),
    shareable
)]
pub fn detections_2d_json(
    detections: Option<&Detections2d>,
    classes: Option<&Classifications>,
) -> String {
    format_detections_2d_json(detections, classes)
}

#[cfg(test)]
mod tests {
    use super::{parse_labels, write_label_into};

    #[test]
    fn labels_read_one_name_per_line_or_id_name_lines() {
        assert_eq!(
            parse_labels("person\nbicycle\n\n  traffic light  \n"),
            ["person", "bicycle", "traffic light"]
        );
        // `id  name` lines put each name at its id; skipped ids stay empty.
        let numbered = parse_labels("0  person\n1  bicycle\n\n9  traffic light\n12 stop sign\n");
        assert_eq!(numbered.len(), 13);
        assert_eq!(numbered[0], "person");
        assert_eq!(numbered[9], "traffic light");
        assert_eq!(numbered[12], "stop sign");
        assert!(numbered[10].is_empty());
        // One line that is not `id  name` makes the whole file plain.
        assert_eq!(
            parse_labels("0  person\nbicycle\n"),
            ["0  person", "bicycle"]
        );
        // A name that starts with a number but has no name after it is a plain name.
        assert_eq!(parse_labels("7\n8\n"), ["7", "8"]);
        assert!(parse_labels("").is_empty());
    }

    #[test]
    fn a_label_gap_or_a_missing_label_writes_the_class_id() {
        let labels = parse_labels("1  bicycle\n");
        let mut s = String::new();
        write_label_into(&mut s, &labels, 1);
        assert_eq!(s, "bicycle");
        write_label_into(&mut s, &labels, 0);
        assert_eq!(s, "class_0");
        write_label_into(&mut s, &labels, 5);
        assert_eq!(s, "class_5");
    }
}
