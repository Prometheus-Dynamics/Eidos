//! Pure-Rust `#![no_std]` MCU INT8 + Linux CPU/NEON/NPU machine learning
//! inference for Eidos.
//!
//! - [`quant`]: zero-`f64` fixed-point requantization (`gemmlowp` semantics)
//!   and `#![no_std]` `f32` `exp`/`sigmoid`/`silu`.
//! - [`ops`]: zero-allocation `#![no_std]` INT8 & F32 kernels (`conv2d`,
//!   `depthwise_conv2d`, `pointwise_conv2d`, `fully_connected`, `max_pool2d`,
//!   `avg_pool2d`, `relu`, `relu6`, `add`, `softmax`, `resize_bilinear`), with optional aarch64
//!   NEON acceleration (`feature = "neon"`).
//! - [`tflite`]: zero-dependency pure-Rust `"TFL3"` FlatBuffer parser,
//!   `edgetpu-custom-op` payload extractor, and CPU/NPU interpreter.
//! - [`detection_postprocess`]: the `TFLite_Detection_PostProcess` custom op
//!   (SSD box decode against anchors + fast or per-class NMS), which the
//!   interpreter runs on the CPU; its options are read by [`flexbuffer`].
//! - [`flexbuffer`]: minimal read-only FlexBuffer map reader.
//! - [`resample`]: model input straight from a frame: an exact integer area resize, and a
//!   supersampled remap through a per-pixel source map (a fisheye's centre as a pinhole).
//! - [`vision`]: letterbox pre-processing (including direct `FrameRef` ingest
//!   with `feature = "frame"`), YOLOv5/v8/v11 decode + class-aware IoU NMS,
//!   and Top-K classification decode.
//! - [`backend`]: pluggable [`InferenceBackend`] and [`NpuDelegate`] traits.

#![cfg_attr(not(any(feature = "std", test)), no_std)]

extern crate alloc;

pub mod backend;
pub mod detection_postprocess;
pub mod flexbuffer;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
pub mod ops;
pub mod quant;
pub mod resample;
pub mod tflite;
pub mod vision;
#[cfg(all(target_arch = "x86_64", feature = "std"))]
mod x86;

pub use backend::{
    AcceleratorKind, DType, EdgeTpuDelegatePayload, InferenceBackend, MlError, NPU_MAX_SLOTS,
    NpuDelegate, NpuInvokeTiming, TensorSpec,
};
#[cfg(feature = "std")]
pub use backend::{CoralUsbStatus, detect_coral_usb};
pub use detection_postprocess::{DETECTION_POSTPROCESS_CUSTOM_OP, DetectionPostProcessParams};
pub use quant::{FixedMultiplier, QuantParams};
pub use resample::{AreaResize, RemapTaps};
pub use tflite::{EDGETPU_CUSTOM_OP, TfliteInterpreter, TfliteModel};
pub use vision::{
    ClassScore, Detection2d, LetterboxTransform, YoloFormat, decode_topk_f32_into,
    decode_topk_i8_into, decode_yolo_f32_into, nms_into,
};
