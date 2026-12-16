//! Monocular depth from a `.tflite` model (`eidos:ml.depth`): MiDaS-style relative inverse
//! depth from one frame, on the CPU or, for an Edge TPU build of the model, on a Lemnos `npu/1`
//! device (the `lemnos-npu` feature), as the other ML nodes run their models
//! ([`crate::ml`]).
//!
//! - Pre-processing writes the model's input tensor in place from the frame: an exact integer
//!   area resize of the whole frame ([`AreaResize`]), or, with a calibration wired and
//!   `pinhole_fov_deg` > 0, a 2x2-supersampled bilinear remap of the frame's centre into a
//!   pinhole view of that horizontal field of view ([`RemapTaps`], built from
//!   [`UndistortRemap`] once per calibration and frame size). A grey frame is replicated to the
//!   three channels; no decoded copy of the frame is made.
//! - The output is the model's output size, as `eidos:dense_depth` ([`DenseDepth`]) marked
//!   [`DEPTH_KIND_RELATIVE_INVERSE`]: `v = 1 + 65534 * r / r_max`, rounded, with `r` the model's
//!   inverse depth (negative read as 0) and `r_max` the frame's largest, so `v` grows toward the
//!   camera and `v - 1` is proportional to the model's output. A quantized output is encoded
//!   from its integer codes (`r = q - zero_point`; the positive scale cancels), so the encoding
//!   is exact. `scale` and `shift` stay at identity (no fit).
//! - `preview` (optional): the depth in false colour (near red, far blue) at the depth's size.

use std::sync::Arc;
use std::time::Instant;

use daedalus::prelude::{NodeConfig, node};
use daedalus_cpu_author::{Ctx, Fault, Timed};
use eidos_calibration::{CameraIntrinsics, NewCamera, UndistortRemap};
use eidos_core::FramePool;
use eidos_ml::backend::{DType, InferenceBackend, MlError};
use eidos_ml::tflite::TfliteInterpreter;
use eidos_ml::{AreaResize, RemapTaps};

use crate::dense::{DEPTH_KIND_RELATIVE_INVERSE, DenseDepth};
use crate::frames::{StyxFrame, read_frame, styx_frame};
use crate::ml::{
    DEFAULT_LEMNOS_SOCKET, LoadedModel, MlAccelerator, ModelKey, acquire_rg24_overlay,
    load_tflite_model, pack_rgb_into_input, run_fault,
};
use crate::stereo_export::depth_colormap_rgb;
use crate::support::{OutputPool, node_error};
use crate::types::{CameraCalibration, CameraExtrinsics, FrameStamp};

/// Samples per output pixel side of the pinhole remap (2x2, as the remap was measured with).
pub const PINHOLE_SUPERSAMPLE: u32 = 2;

/// Widest `pinhole_fov_deg` taken: a pinhole view can't reach 180 degrees.
pub const MAX_PINHOLE_FOV_DEG: f64 = 170.0;

/// Configuration of `eidos:ml.depth`.
#[derive(Clone, Debug, PartialEq, NodeConfig)]
pub struct MlDepthConfig {
    #[port(
        default = "",
        description = "Path to a monocular depth .tflite model whose output is relative inverse depth (MiDaS style).",
        label = "Model path",
        group = "Model",
        advanced = false
    )]
    pub model_path: String,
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
        default = 0.0,
        min = 0.0,
        max = 170.0,
        step = 1.0,
        description = "With a calibration wired: feed the model a pinhole view of the frame's centre with this horizontal field of view instead of the whole frame (for fisheye lenses; 0 = off, the whole frame resized).",
        label = "Pinhole FOV",
        unit = "deg",
        group = "Input",
        advanced = false
    )]
    pub pinhole_fov_deg: f64,
    #[port(
        default = false,
        description = "Emit a false-colour RGB24 depth preview frame (near red, far blue) on the preview output.",
        label = "Color preview",
        group = "Preview",
        advanced = false
    )]
    pub preview: bool,
}

impl Default for MlDepthConfig {
    fn default() -> Self {
        Self {
            model_path: String::new(),
            accelerator: MlAccelerator::Auto,
            npu_device: String::new(),
            lemnos_socket: DEFAULT_LEMNOS_SOCKET.to_owned(),
            pinhole_fov_deg: 0.0,
            preview: false,
        }
    }
}

/// What a pinhole remap was built for.
#[derive(Clone, Copy, Debug, PartialEq)]
struct RemapKey {
    calibration: CameraCalibration,
    frame: (u32, u32),
    input: (u32, u32),
    fov_deg: f64,
}

/// Cached interpreter, resize tables, pinhole remap and pooled outputs for [`ml_depth`].
#[derive(Default)]
pub struct MlDepthState {
    key: Option<ModelKey>,
    loaded: Option<LoadedModel>,
    /// The model's output as `(width, height)`.
    out_size: (u32, u32),
    area: AreaResize,
    remap: Option<(RemapKey, RemapTaps)>,
    depths: OutputPool<DenseDepth>,
    preview_pool: Option<((u32, u32), FramePool<()>)>,
    frame_counter: u64,
}

/// The `(width, height)` of a depth output shaped `[1, h, w, 1]`, `[1, h, w]`, `[h, w]` or
/// `[1, 1, h, w]`: the shape without its leading and trailing unit dimensions.
fn depth_size(shape: &[usize]) -> Option<(u32, u32)> {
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

/// The intrinsics of the virtual pinhole camera `pinhole_fov_deg` gives at a `width` x
/// `height` input: square pixels, `fx = fy = (width / 2) / tan(fov / 2)`, centred at
/// `((width - 1) / 2, (height - 1) / 2)`, looking along the camera's optical axis.
pub fn pinhole_intrinsics(width: u32, height: u32, fov_deg: f64) -> CameraIntrinsics {
    let f = f64::from(width) / 2.0 / (fov_deg.to_radians() / 2.0).tan();
    CameraIntrinsics {
        fx: f,
        fy: f,
        cx: (f64::from(width) - 1.0) / 2.0,
        cy: (f64::from(height) - 1.0) / 2.0,
        skew: 0.0,
    }
}

/// The remap taps of a `fov_deg` pinhole view of `camera`'s centre at the model's `input` size,
/// for frames of `frame` size (the calibration's intrinsics scaled to it when its own size
/// differs). `None` when the camera's lens has no inverse over the view.
fn pinhole_taps(
    camera: &CameraCalibration,
    frame: (u32, u32),
    input: (u32, u32),
    fov_deg: f64,
) -> Option<RemapTaps> {
    let mut cal = camera.calibration();
    if camera.width > 0 && camera.height > 0 && (camera.width, camera.height) != frame {
        let sx = f64::from(frame.0) / f64::from(camera.width);
        let sy = f64::from(frame.1) / f64::from(camera.height);
        let k = &mut cal.intrinsics;
        (k.fx, k.cx, k.skew) = (k.fx * sx, k.cx * sx, k.skew * sx);
        (k.fy, k.cy) = (k.fy * sy, k.cy * sy);
    }
    let s = PINHOLE_SUPERSAMPLE;
    let grid = (input.0 * s, input.1 * s);
    let view = pinhole_intrinsics(grid.0, grid.1, fov_deg);
    let map = UndistortRemap::build(&cal, frame, grid, NewCamera::Explicit(view))?;
    RemapTaps::from_points(&map.points, input.0, input.1, s, frame.0, frame.1)
}

fn pre_fault(_: MlError) -> Fault {
    Fault {
        code: 1,
        reason: "depth model input resample failed",
    }
}

/// Writes the model's output 0 into `out` as relative inverse depth (see the module docs).
fn encode_relative(interp: &TfliteInterpreter, out: &mut Vec<u16>) -> Result<(), Fault> {
    let spec = interp.outputs().first().ok_or(Fault {
        code: 1,
        reason: "missing output tensor",
    })?;
    let (dtype, zp) = (spec.dtype, spec.quant.zero_point);
    let bytes = interp.output_bytes(0).map_err(|_| Fault {
        code: 1,
        reason: "failed to read output tensor",
    })?;
    out.clear();
    let code = |a: i32, m: i32| -> u16 {
        if m <= 0 {
            1
        } else {
            1 + ((65_534 * a as u64 + m as u64 / 2) / m as u64) as u16
        }
    };
    match dtype {
        DType::U8 | DType::I8 => {
            let q = |b: u8| {
                let v = if dtype == DType::I8 {
                    i32::from(b as i8)
                } else {
                    i32::from(b)
                };
                (v - zp).max(0)
            };
            let m = bytes.iter().map(|&b| q(b)).max().unwrap_or(0);
            out.extend(bytes.iter().map(|&b| code(q(b), m)));
        }
        DType::F32 => {
            let values = bytes.as_chunks::<4>().0;
            let r = |c: &[u8; 4]| f32::from_le_bytes(*c).max(0.0);
            let m = values.iter().map(r).fold(0.0f32, f32::max);
            out.extend(values.iter().map(|c| {
                if m > 0.0 {
                    1 + (65_534.0 * f64::from(r(c)) / f64::from(m)).round() as u16
                } else {
                    1
                }
            }));
        }
        _ => {
            return Err(Fault {
                code: 1,
                reason: "a depth model's output must be uint8, int8 or float32",
            });
        }
    }
    Ok(())
}

/// The preview colour index (`1..=255`, far to near) of an encoded relative value.
#[inline]
fn relative_index(v: u16) -> u8 {
    if v == 0 {
        return 0;
    }
    (1 + (u32::from(v - 1) * 254 + 32_767) / 65_534) as u8
}

/// Runs a monocular depth `.tflite` model on `frame`, emitting the depth as `eidos:dense_depth`
/// marked relative inverse depth, and an optional false-colour preview.
#[node(
    id = "eidos:ml.depth",
    summary = "Monocular depth from a TFLite model (MiDaS style) on CPU/NEON or NPU: area resize or a fisheye's centre as a pinhole view, relative inverse depth as eidos:dense_depth, optional preview",
    inputs("frame", "calibration", "extrinsics", config = MlDepthConfig),
    outputs("depth", "preview"),
    metrics(
        infer_ns = "ns",
        preprocess_ns = "ns",
        h2d_ns = "ns",
        invoke_ns = "ns",
        d2h_ns = "ns",
        postprocess_ns = "ns",
        total_ns = "ns"
    ),
    state(MlDepthState)
)]
pub fn ml_depth(
    ctx: &Ctx,
    frame: &StyxFrame,
    calibration: Option<&CameraCalibration>,
    extrinsics: Option<&CameraExtrinsics>,
    config: MlDepthConfig,
    state: &mut MlDepthState,
) -> Result<(Arc<DenseDepth>, Option<StyxFrame>), Fault> {
    let _ = extrinsics;
    let stamp = FrameStamp::of(frame);
    let read = read_frame(frame).map_err(node_error)?;
    let fref = read.frame_ref();
    let res = fref.format().resolution;
    let frame_size = (res.width.get(), res.height.get());
    state.frame_counter = state.frame_counter.wrapping_add(1);
    let frame_id = if stamp.sequence != 0 {
        stamp.sequence
    } else {
        state.frame_counter
    };

    let model_path = config.model_path.trim();
    if model_path.is_empty() {
        ctx.detail("eidos:ml.depth requires a non-empty model_path (.tflite file)");
        return Err(Fault {
            code: 1,
            reason: "missing depth model_path (set model_path to a readable .tflite file)",
        });
    }

    let need_reload = state.key.as_ref().is_none_or(|k| {
        k.model_path != model_path
            || k.accelerator != config.accelerator
            || k.npu_device != config.npu_device
            || k.lemnos_socket != config.lemnos_socket
    });
    if need_reload {
        state.loaded = None;
        state.key = None;
        if let Err(err) = std::fs::File::open(model_path) {
            ctx.detail_fmt(format_args!(
                "eidos:ml.depth cannot open model_path `{model_path}`: {err}"
            ));
            let reason = match err.kind() {
                std::io::ErrorKind::NotFound => "depth model_path not found",
                std::io::ErrorKind::PermissionDenied => "depth model_path permission denied",
                _ => "depth model_path is unreadable",
            };
            return Err(Fault { code: 1, reason });
        }
        let loaded = load_tflite_model(
            model_path,
            "",
            config.accelerator,
            &config.npu_device,
            &config.lemnos_socket,
        )
        .inspect_err(|fault| {
            ctx.detail_fmt(format_args!(
                "eidos:ml.depth failed to load model `{model_path}`: {}",
                fault.reason
            ));
        })?;
        state.out_size = loaded
            .interp
            .outputs()
            .first()
            .and_then(|o| depth_size(&o.shape))
            .ok_or(Fault {
                code: 1,
                reason: "a depth model's output 0 must be one h x w map ([1, h, w, 1] or alike)",
            })?;
        state.loaded = Some(loaded);
        state.key = Some(ModelKey {
            model_path: model_path.to_owned(),
            labels_path: String::new(),
            accelerator: config.accelerator,
            npu_device: config.npu_device.clone(),
            lemnos_socket: config.lemnos_socket.clone(),
        });
    }
    let loaded = state.loaded.as_mut().expect("loaded model");
    let input = (loaded.in_w, loaded.in_h);

    // The pinhole view, built once per calibration, frame size and field of view.
    let fov = config.pinhole_fov_deg;
    let camera = calibration.filter(|c| c.is_calibrated());
    let remap = match camera {
        Some(cam) if fov > 0.0 => {
            let key = RemapKey {
                calibration: *cam,
                frame: frame_size,
                input,
                fov_deg: fov.min(MAX_PINHOLE_FOV_DEG),
            };
            if state.remap.as_ref().is_none_or(|(k, _)| *k != key) {
                state.remap = None;
                let taps = pinhole_taps(cam, frame_size, input, key.fov_deg).ok_or(Fault {
                    code: 1,
                    reason: "the pinhole view can't be built from the calibration (no lens inverse over that field of view)",
                })?;
                state.remap = Some((key, taps));
            }
            state.remap.as_ref().map(|(_, taps)| taps)
        }
        _ => None,
    };

    let (out_w, out_h) = state.out_size;
    let area = &mut state.area;
    let depths = &mut state.depths;
    let (depth, stage_ns) = ctx.timed(
        MlDepthMetric::InferNs,
        || -> Result<(Arc<DenseDepth>, [u64; 6]), Fault> {
            let t0 = Instant::now();
            let in_place = loaded.in_c == 3
                && loaded.interp.inputs().first().map(|s| s.dtype) == Some(DType::U8);
            let mut resample = |dst: &mut [u8]| match remap {
                Some(taps) => taps.frame_ref_to_rgb_u8(fref, dst),
                None => area.frame_ref_to_rgb_u8(fref, input.0, input.1, dst),
            };
            let (t1, t2) = if in_place {
                let dst = loaded.interp.input_bytes_mut(0).map_err(|_| Fault {
                    code: 1,
                    reason: "failed to borrow input tensor",
                })?;
                resample(dst).map_err(pre_fault)?;
                let t1 = Instant::now();
                (t1, t1)
            } else {
                resample(&mut loaded.rgb_buf).map_err(pre_fault)?;
                let t1 = Instant::now();
                pack_rgb_into_input(loaded)?;
                (t1, Instant::now())
            };
            loaded.interp.run().map_err(|e| run_fault(&e))?;
            let t3 = Instant::now();
            let interp = &loaded.interp;
            let depth = depths.fill::<Fault>(
                || Ok(DenseDepth::default()),
                |out| {
                    out.frame = frame_id;
                    out.timestamp_ns = stamp.timestamp_ns;
                    out.sequence = stamp.sequence;
                    out.width = u64::from(out_w);
                    out.height = u64::from(out_h);
                    out.kind = DEPTH_KIND_RELATIVE_INVERSE;
                    out.scale = 1.0;
                    out.shift = 0.0;
                    encode_relative(interp, &mut out.depth_mm)
                },
            )?;
            let t4 = Instant::now();
            let npu_t = loaded.interp.last_npu_timing();
            let ns = |a: Instant, b: Instant| b.duration_since(a).as_nanos() as u64;
            let run_ns = ns(t2, t3);
            let invoke_ns = if npu_t.invoke_ns > 0 {
                npu_t.invoke_ns
            } else {
                run_ns.saturating_sub(npu_t.h2d_ns.saturating_add(npu_t.d2h_ns))
            };
            Ok((
                depth,
                [
                    ns(t0, t1),
                    ns(t1, t2).saturating_add(npu_t.h2d_ns),
                    invoke_ns,
                    npu_t.d2h_ns,
                    ns(t3, t4),
                    ns(t0, t4),
                ],
            ))
        },
    )?;
    ctx.metric(MlDepthMetric::PreprocessNs, stage_ns[0]);
    ctx.metric(MlDepthMetric::H2dNs, stage_ns[1]);
    ctx.metric(MlDepthMetric::InvokeNs, stage_ns[2]);
    ctx.metric(MlDepthMetric::D2hNs, stage_ns[3]);
    ctx.metric(MlDepthMetric::PostprocessNs, stage_ns[4]);
    ctx.metric(MlDepthMetric::TotalNs, stage_ns[5]);

    let preview = if config.preview {
        let mut lease = acquire_rg24_overlay(&mut state.preview_pool, out_w, out_h, stamp)
            .map_err(node_error)?;
        {
            let mut planes = lease.write().ok_or(Fault {
                code: 1,
                reason: "depth preview frame is not writable",
            })?;
            let plane = planes.plane(0).ok_or(Fault {
                code: 1,
                reason: "depth preview missing plane 0",
            })?;
            let (w, stride) = (out_w as usize, plane.stride);
            for (y, src) in depth.depth_mm.chunks_exact(w).enumerate() {
                let row = &mut plane.data[y * stride..y * stride + w * 3];
                for (px, &v) in row.as_chunks_mut::<3>().0.iter_mut().zip(src) {
                    *px = depth_colormap_rgb(relative_index(v));
                }
            }
        }
        Some(styx_frame(lease).ok_or(Fault {
            code: 1,
            reason: "depth preview could not be wrapped as styx:frame",
        })?)
    } else {
        None
    };

    Ok((depth, preview))
}

#[cfg(test)]
mod tests {
    use super::{depth_size, relative_index};

    #[test]
    fn the_depth_size_drops_unit_batch_and_channel_dimensions() {
        assert_eq!(depth_size(&[1, 256, 192, 1]), Some((192, 256)));
        assert_eq!(depth_size(&[1, 256, 192]), Some((192, 256)));
        assert_eq!(depth_size(&[1, 1, 256, 192]), Some((192, 256)));
        assert_eq!(depth_size(&[256, 192]), Some((192, 256)));
        assert_eq!(depth_size(&[1, 256, 192, 3]), None);
        assert_eq!(depth_size(&[1000]), None);
    }

    #[test]
    fn the_preview_index_spans_far_to_near() {
        assert_eq!(relative_index(0), 0);
        assert_eq!(relative_index(1), 1);
        assert_eq!(relative_index(65_535), 255);
        assert!(relative_index(30_000) > relative_index(20_000));
    }
}
