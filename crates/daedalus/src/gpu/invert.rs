//! `gpu.invert`'s GPU path, and the kernel the M0 probes time: a grey image
//! uploaded, inverted (255 - p) and read back without blocking.

use daedalus::gpu::{GpuStorage, wgpu};

use super::{GpuDevice, ReadState, Readback, workgroups};

const SOURCE: &str = include_str!("shaders/invert.wgsl");

/// The invert kernel with its buffers, sized for one image length.
pub struct GpuInvert {
    invert: wgpu::ComputePipeline,
    noop: wgpu::ComputePipeline,
    params: wgpu::Buffer,
    src: GpuStorage,
    dst: GpuStorage,
    bind: wgpu::BindGroup,
    noop_bind: wgpu::BindGroup,
    readback: Readback,
    len: usize,
    staging: Vec<u8>,
}

impl GpuInvert {
    /// For images of `len` bytes.
    pub fn new(gpu: &GpuDevice, len: usize) -> Result<Self, String> {
        let words = len.div_ceil(4) as u64;
        let invert = gpu.pipeline_checked("eidos.invert", SOURCE, "invert")?;
        let noop = gpu.pipeline_checked("eidos.noop", SOURCE, "noop")?;
        let params = gpu.uniform("eidos.invert.params", 16);
        let src = gpu.persistent("eidos.invert.src", words * 4)?;
        let dst = gpu.persistent("eidos.invert.dst", words * 4)?;
        let bind = gpu.bind(&invert, &[&params, src.buffer(), dst.buffer()]);
        let noop_bind = gpu.bind(&noop, &[&params, src.buffer(), dst.buffer()]);
        let p = [words as u32, 0, 0, 0];
        gpu.queue.write_buffer(&params, 0, &words_bytes(&p));
        Ok(Self {
            invert,
            noop,
            params,
            src,
            dst,
            bind,
            noop_bind,
            readback: Readback::new(),
            len,
            staging: Vec::new(),
        })
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The source buffer (the upload target).
    pub fn source(&self) -> &GpuStorage {
        &self.src
    }

    /// The readback of the result.
    pub fn readback(&self) -> &Readback {
        &self.readback
    }

    pub fn readback_mut(&mut self) -> &mut Readback {
        &mut self.readback
    }

    /// Writes `image` (`len` bytes) into the source buffer (queued with the
    /// next submission).
    pub fn upload(&mut self, gpu: &GpuDevice, image: &[u8]) {
        debug_assert_eq!(image.len(), self.len);
        if image.len().is_multiple_of(4) {
            gpu.queue.write_buffer(self.src.buffer(), 0, image);
        } else {
            self.staging.clear();
            self.staging.extend_from_slice(image);
            self.staging.resize(image.len().next_multiple_of(4), 0);
            gpu.queue.write_buffer(self.src.buffer(), 0, &self.staging);
        }
    }

    /// Records the invert of the source buffer into the result buffer.
    pub fn record(&self, encoder: &mut wgpu::CommandEncoder) {
        let words = self.len.div_ceil(4) as u32;
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
        pass.set_pipeline(&self.invert);
        pass.set_bind_group(0, &self.bind, &[]);
        let (x, y) = workgroups(words.div_ceil(256));
        pass.dispatch_workgroups(x, y, 1);
    }

    /// Records one workgroup of a kernel that does nothing.
    pub fn record_noop(&self, encoder: &mut wgpu::CommandEncoder) {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
        pass.set_pipeline(&self.noop);
        pass.set_bind_group(0, &self.noop_bind, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }

    /// Uploads `image`, inverts it and asks for the readback, in one
    /// submission. The result is taken by [`try_finish`](Self::try_finish)
    /// on a later call; nothing here waits.
    pub fn submit(&mut self, gpu: &GpuDevice, image: &[u8]) -> Result<(), String> {
        self.upload(gpu, image);
        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        self.record(&mut encoder);
        gpu.queue.submit([encoder.finish()]);
        self.readback.start(&self.dst, self.len)
    }

    /// The inverted image into `out` once the GPU is done (a non-blocking
    /// poll); false while it is not.
    pub fn try_finish(&mut self, out: &mut Vec<u8>) -> bool {
        if self.readback.poll() != ReadState::Ready {
            return false;
        }
        out.clear();
        out.extend_from_slice(self.readback.bytes());
        self.readback.take()
    }

    /// The params buffer (kept alive with the bind groups).
    pub fn params(&self) -> &wgpu::Buffer {
        &self.params
    }

    /// The result buffer.
    pub fn result(&self) -> &GpuStorage {
        &self.dst
    }
}

/// `u32` words as little-endian bytes.
pub(crate) fn words_bytes(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}
