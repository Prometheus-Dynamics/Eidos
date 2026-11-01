//! A keyframe's reference grey made on the GPU from the camera's own frame
//! (`EIDOS_GPU_FRAME_IMPORT=1`; off by default): the frame's dmabuf imported
//! as a storage buffer (Daedalus's `GpuFrameImports`), halved twice on the
//! GPU into the sweep's size with the CPU's rounding (`downsample_half`:
//! `(a + b + c + d + 2) >> 2`, twice), then copied into the sweep's reference
//! texture at the keyframe's submission instead of uploading the CPU's half.
//!
//! The frame's lease is held until the halving's ticket completes (a tick
//! later), never across the keyframe's neighbour window. Frames without a
//! dmabuf, and every other image, take the copy path. The ceiling is small:
//! one reference upload per keyframe (about 0.2 ms on the CM5; see
//! `docs/gpu-dense-log.md`).

use std::sync::Arc;

use daedalus::gpu::{GpuFrameInput, GpuStorage, GpuTicket, wgpu};

use super::GpuDevice;

/// Whether `EIDOS_GPU_FRAME_IMPORT=1` is set.
pub(crate) fn frame_import() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("EIDOS_GPU_FRAME_IMPORT").is_ok_and(|v| v == "1"))
}

const HALVE2: &str = r"
struct Params {
    offset: u32,
    stride: u32,
    out_w: u32,
    out_h: u32,
    pitch_words: u32,
    _pad0: u32,
    _pad1: u32,
    _pad2: u32,
}
@group(0) @binding(0) var<storage, read> src: array<u32>;
@group(0) @binding(1) var<storage, read_write> dst: array<u32>;
@group(0) @binding(2) var<uniform> p: Params;

fn byte_at(i: u32) -> u32 {
    return (src[i >> 2u] >> ((i & 3u) * 8u)) & 0xffu;
}

// Four output pixels (a word) an invocation: each the rounded mean of four
// rounded means of 2x2 source pixels.
@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) n: vec3<u32>) {
    let flat = id.x + id.y * n.x * 64u;
    let words = (p.out_w + 3u) / 4u;
    let y = flat / words;
    let wx = flat % words;
    if (y >= p.out_h) {
        return;
    }
    var word = 0u;
    for (var k = 0u; k < 4u; k++) {
        let x = wx * 4u + k;
        if (x >= p.out_w) {
            break;
        }
        var s2 = 0u;
        for (var j = 0u; j < 2u; j++) {
            for (var i = 0u; i < 2u; i++) {
                let base = p.offset + (4u * y + 2u * j) * p.stride + 4u * x + 2u * i;
                let s = byte_at(base) + byte_at(base + 1u) + byte_at(base + p.stride)
                    + byte_at(base + p.stride + 1u);
                s2 += (s + 2u) >> 2u;
            }
        }
        word |= ((s2 + 2u) >> 2u) << (k * 8u);
    }
    dst[y * p.pitch_words + wx] = word;
}
";

/// The GPU state of the import: the halving kernel, its output (rows
/// 256-byte aligned for the copy into the texture) and the frame in flight.
pub(crate) struct FrameRef {
    pipeline: wgpu::ComputePipeline,
    params: wgpu::Buffer,
    out: GpuStorage,
    size: (usize, usize),
    /// The keyframe whose reference `out` holds, once its halving is
    /// submitted, and that halving's ticket.
    key: Option<u64>,
    ticket: Option<Arc<GpuTicket>>,
    /// The imported frame, held until the halving is done.
    input: Option<GpuFrameInput>,
}

impl FrameRef {
    /// The import's state for references of `size` (the sweep's size, two
    /// halvings of the frame).
    pub(crate) fn new(gpu: &GpuDevice, size: (usize, usize)) -> Result<Self, String> {
        let pipeline = gpu.pipeline_checked("eidos.sweep.halve2", HALVE2, "main")?;
        let params = gpu.uniform("eidos.sweep.halve2", 32);
        let out = gpu.persistent(
            "eidos.sweep.frame_ref",
            (Self::pitch(size.0) * size.1) as u64,
        )?;
        Ok(Self {
            pipeline,
            params,
            out,
            size,
            key: None,
            ticket: None,
            input: None,
        })
    }

    /// The output's row pitch, bytes.
    pub(crate) fn pitch(width: usize) -> usize {
        width.next_multiple_of(256)
    }

    pub(crate) fn size(&self) -> (usize, usize) {
        self.size
    }

    /// Halves the imported frame `input` (grey plane `width` x `height`)
    /// into the output, for keyframe `key`. False when its size is not
    /// four times the reference's.
    pub(crate) fn submit(
        &mut self,
        gpu: &GpuDevice,
        key: u64,
        input: GpuFrameInput,
        width: usize,
        height: usize,
    ) -> Result<bool, String> {
        let (w, h) = self.size;
        let Some(&(offset, stride)) = input.planes().first() else {
            return Ok(false);
        };
        if width / 4 != w || height / 4 != h || stride < width as u64 {
            return Ok(false);
        }
        let words = [
            offset as u32,
            stride as u32,
            w as u32,
            h as u32,
            (Self::pitch(w) / 4) as u32,
            0,
            0,
            0,
        ];
        gpu.queue
            .write_buffer(&self.params, 0, &super::invert::words_bytes(&words));
        let group = gpu.bind(
            &self.pipeline,
            &[input.storage.buffer(), self.out.buffer(), &self.params],
        );
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("eidos.sweep.halve2"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &group, &[]);
            let invocations = (w.div_ceil(4) * h) as u32;
            let (x, y) = super::workgroups(invocations.div_ceil(64));
            pass.dispatch_workgroups(x, y, 1);
        }
        let ticket = GpuTicket::submit_on(&gpu.device, &gpu.queue, [encoder.finish()]);
        self.key = Some(key);
        self.ticket = Some(Arc::new(ticket));
        self.input = Some(input);
        Ok(true)
    }

    /// Releases the frame once its halving is done (one non-blocking poll).
    pub(crate) fn release(&mut self) {
        if self
            .ticket
            .as_ref()
            .is_some_and(|t| t.try_complete().is_some())
        {
            self.input = None;
        }
    }

    /// Whether the output holds keyframe `key`'s reference.
    pub(crate) fn holds(&self, key: u64) -> bool {
        self.key == Some(key)
    }

    /// The output's pixels (tight rows), waited for: the import's check
    /// against the CPU's half (`EIDOS_GPU_FRAME_IMPORT_CHECK=1`).
    pub(crate) fn read_blocking(&self) -> Result<Vec<u8>, String> {
        let (w, h) = self.size;
        let pitch = Self::pitch(w);
        let mut bytes = vec![0u8; pitch * h];
        if let Some(t) = &self.ticket {
            t.wait();
        }
        self.out
            .read_into(0, &mut bytes)
            .map_err(|e| e.to_string())?;
        Ok(bytes
            .chunks(pitch)
            .flat_map(|row| row[..w].iter().copied())
            .collect())
    }

    /// Records the copy of the output into the reference texture `texture`
    /// (the sweep's size) into `encoder`.
    pub(crate) fn encode_copy(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        texture: &daedalus::gpu::GpuTexture,
    ) {
        let (w, h) = self.size;
        encoder.copy_buffer_to_texture(
            wgpu::TexelCopyBufferInfo {
                buffer: self.out.buffer(),
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(Self::pitch(w) as u32),
                    rows_per_image: Some(h as u32),
                },
            },
            texture.texture().as_image_copy(),
            wgpu::Extent3d {
                width: w as u32,
                height: h as u32,
                depth_or_array_layers: 1,
            },
        );
    }
}
