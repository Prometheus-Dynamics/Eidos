//! Pure-Rust `#![no_std]` MCU INT8 + Linux CPU/NEON/NPU machine learning
//! inference for Eidos.
//!
//! - [`quant`]: zero-`f64` fixed-point requantization (`gemmlowp` semantics)
//!   and `#![no_std]` `f32` `exp`/`sigmoid`/`silu`.
//! - [`ops`]: zero-allocation `#![no_std]` INT8 & F32 kernels (`conv2d`,
//!   `depthwise_conv2d`, `pointwise_conv2d`, `fully_connected`, `max_pool2d`,
//!   `avg_pool2d`, `relu`, `relu6`, `add`, `softmax`), with optional aarch64
//!   NEON acceleration (`feature = "neon"`).
//! - [`tflite`]: zero-dependency pure-Rust `"TFL3"` FlatBuffer parser,
//!   `edgetpu-custom-op` payload extractor for Lemnos `npu/1`, and CPU/NPU
//!   interpreter.
//! - [`vision`]: letterbox pre-processing (including direct `FrameRef` ingest
//!   with `feature = "frame"`), YOLOv5/v8/v11 decode + class-aware IoU NMS,
//!   and Top-K classification decode.
//! - [`backend`]: pluggable [`InferenceBackend`] and [`NpuDelegate`] traits.

#![cfg_attr(not(any(feature = "std", test)), no_std)]

extern crate alloc;

pub mod backend;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
pub mod ops;
pub mod quant;
pub mod tflite;
pub mod vision;
#[cfg(all(target_arch = "x86_64", feature = "std"))]
mod x86;

pub use backend::{
    AcceleratorKind, DType, EdgeTpuDelegatePayload, InferenceBackend, LemnosNpuCounters,
    LemnosNpuDelegate, LemnosNpuInfo, LemnosNpuTransport, LemnosRunJob, LemnosRunStatus, MlError,
    NpuDelegate, NpuInvokeTiming, TensorSpec,
};
#[cfg(feature = "std")]
pub use backend::{CoralUsbStatus, detect_coral_usb};
pub use quant::{FixedMultiplier, QuantParams};
pub use tflite::{EDGETPU_CUSTOM_OP, TfliteInterpreter, TfliteModel};
pub use vision::{
    ClassScore, Detection2d, LetterboxTransform, YoloFormat, decode_topk_f32_into,
    decode_topk_i8_into, decode_yolo_f32_into, nms_into,
};
