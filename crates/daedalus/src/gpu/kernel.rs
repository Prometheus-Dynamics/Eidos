//! A compute kernel over storage buffers, for the ops whose GPU form is one
//! or a few dispatches: binding 0 is a uniform block and binding `s + 1`
//! storage slot `s`, each a buffer kept across calls (grown, never shrunk).
//! An entry point binds only the slots it names, so a shader whose entries
//! together use more storage buffers than a stage may (8 on the target
//! devices) still binds within the limit per entry. [`ComputeKernel::run`] uploads, dispatches and reads the outputs
//! back blocking: the op's API returns its result like the CPU op does.

use daedalus::gpu::{GpuStorage, wgpu};

use super::{GpuDevice, ReadState, Readback, workgroups};

/// One storage buffer slot and its byte capacity.
struct Slot {
    storage: GpuStorage,
    capacity: u64,
}

/// A compute kernel with buffers kept across calls.
pub(crate) struct ComputeKernel {
    label: &'static str,
    pipelines: Vec<wgpu::ComputePipeline>,
    /// The slots each pipeline binds.
    uses: Vec<Vec<usize>>,
    params: wgpu::Buffer,
    params_len: u64,
    slots: Vec<Slot>,
    /// One bind group per pipeline, rebuilt when a buffer grows.
    binds: Vec<wgpu::BindGroup>,
    readbacks: Vec<Readback>,
}

/// One dispatch: which entry point (by index) over how many workgroups.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Dispatch {
    pub entry: usize,
    pub groups: u32,
}

impl ComputeKernel {
    /// The entry points `entries` (name, the slots it binds) of the WGSL
    /// `source`, with a uniform block of `params_len` bytes and `slots`
    /// storage buffers.
    pub(crate) fn new(
        gpu: &GpuDevice,
        label: &'static str,
        source: &str,
        entries: &[(&str, &[usize])],
        params_len: u64,
        slots: usize,
    ) -> Result<Self, String> {
        let module = gpu.module_checked(label, source)?;
        let pipelines = entries
            .iter()
            .map(|(entry, _)| gpu.pipeline_from(label, &module, entry))
            .collect::<Result<Vec<_>, _>>()?;
        let params = gpu.uniform(label, params_len);
        let slots = (0..slots)
            .map(|_| {
                // 16 bytes: a binding holds one element of its array (up
                // to a vec4) at least.
                Ok(Slot {
                    storage: gpu.persistent(label, 16)?,
                    capacity: 16,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let mut kernel = Self {
            label,
            pipelines,
            uses: entries.iter().map(|(_, uses)| uses.to_vec()).collect(),
            params,
            params_len: params_len.max(16).next_multiple_of(16),
            slots,
            binds: Vec::new(),
            readbacks: Vec::new(),
        };
        kernel.rebind(gpu)?;
        Ok(kernel)
    }

    fn rebind(&mut self, gpu: &GpuDevice) -> Result<(), String> {
        let scope = gpu.device.push_error_scope(wgpu::ErrorFilter::Validation);
        self.binds = self
            .pipelines
            .iter()
            .zip(&self.uses)
            .map(|(pipeline, uses)| {
                let mut buffers: Vec<(u32, &wgpu::Buffer)> = vec![(0, &self.params)];
                buffers.extend(
                    uses.iter()
                        .map(|&s| (s as u32 + 1, self.slots[s].storage.buffer())),
                );
                gpu.bind_at(pipeline, &buffers)
            })
            .collect();
        match super::device::block_on(scope.pop()) {
            Some(error) => Err(format!("{}: {error}", self.label)),
            None => Ok(()),
        }
    }

    /// Sizes slot `slot` to at least `bytes` (its contents are lost when it
    /// grows).
    pub(crate) fn reserve(
        &mut self,
        gpu: &GpuDevice,
        slot: usize,
        bytes: u64,
    ) -> Result<(), String> {
        let bytes = bytes.max(16).next_multiple_of(4);
        if self.slots[slot].capacity < bytes {
            self.slots[slot] = Slot {
                storage: gpu.persistent(self.label, bytes)?,
                capacity: bytes,
            };
            self.rebind(gpu)?;
        }
        Ok(())
    }

    /// Sizes slot `slot` to at least `bytes`, keeping its contents: a
    /// grown buffer takes at least twice the old capacity and the old
    /// contents are copied over (in a submission of its own, before any
    /// later write).
    pub(crate) fn grow(&mut self, gpu: &GpuDevice, slot: usize, bytes: u64) -> Result<(), String> {
        let bytes = bytes.max(16).next_multiple_of(4);
        let old = self.slots[slot].capacity;
        if old >= bytes {
            return Ok(());
        }
        let capacity = bytes.max(2 * old).next_multiple_of(4);
        let storage = gpu.persistent(self.label, capacity)?;
        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some(self.label),
            });
        encoder.copy_buffer_to_buffer(
            self.slots[slot].storage.buffer(),
            0,
            storage.buffer(),
            0,
            old,
        );
        gpu.queue.submit([encoder.finish()]);
        self.slots[slot] = Slot { storage, capacity };
        self.rebind(gpu)
    }

    /// Writes `bytes` (a multiple of 4) at byte `offset` (a multiple of 4)
    /// of slot `slot`, which must already hold them (queued with the next
    /// submission).
    pub(crate) fn write_at(
        &mut self,
        gpu: &GpuDevice,
        slot: usize,
        offset: u64,
        bytes: &[u8],
    ) -> Result<(), String> {
        if !offset.is_multiple_of(4) || !bytes.len().is_multiple_of(4) {
            return Err(format!("{}: unaligned write", self.label));
        }
        if offset + bytes.len() as u64 > self.slots[slot].capacity {
            return Err(format!("{}: write past slot {slot}", self.label));
        }
        if !bytes.is_empty() {
            gpu.queue
                .write_buffer(self.slots[slot].storage.buffer(), offset, bytes);
        }
        Ok(())
    }

    /// Writes `bytes` at the start of slot `slot` (grown to fit; queued with
    /// the next submission). A length not a multiple of 4 is padded.
    pub(crate) fn write(
        &mut self,
        gpu: &GpuDevice,
        slot: usize,
        bytes: &[u8],
    ) -> Result<(), String> {
        self.reserve(gpu, slot, bytes.len() as u64)?;
        let whole = bytes.len() & !3;
        if whole > 0 {
            gpu.queue
                .write_buffer(self.slots[slot].storage.buffer(), 0, &bytes[..whole]);
        }
        if whole < bytes.len() {
            let mut tail = [0u8; 4];
            tail[..bytes.len() - whole].copy_from_slice(&bytes[whole..]);
            gpu.queue
                .write_buffer(self.slots[slot].storage.buffer(), whole as u64, &tail);
        }
        Ok(())
    }

    /// Runs `dispatches` in order with `params` in the uniform block, then
    /// reads back `reads` (slot, bytes) and blocks until they arrive.
    pub(crate) fn run(
        &mut self,
        gpu: &GpuDevice,
        params: &[u8],
        dispatches: &[Dispatch],
        reads: &[(usize, usize)],
    ) -> Result<Vec<Vec<u8>>, String> {
        debug_assert!(params.len() as u64 <= self.params_len);
        let mut block = params.to_vec();
        block.resize(self.params_len as usize, 0);
        gpu.queue.write_buffer(&self.params, 0, &block);
        self.encode(gpu, None, dispatches, reads)
    }

    /// [`run`](Self::run) with a uniform block per dispatch: `blocks[i]`
    /// is copied into the uniform block before dispatch `i`, from slot
    /// `stage` (which no entry binds), in the same submission.
    pub(crate) fn run_blocks(
        &mut self,
        gpu: &GpuDevice,
        stage: usize,
        blocks: &[Vec<u8>],
        dispatches: &[Dispatch],
        reads: &[(usize, usize)],
    ) -> Result<Vec<Vec<u8>>, String> {
        if blocks.len() != dispatches.len() {
            return Err(format!("{}: a uniform block per dispatch", self.label));
        }
        let len = self.params_len as usize;
        let mut staged = vec![0u8; len * blocks.len()];
        for (block, at) in blocks.iter().zip(staged.chunks_exact_mut(len)) {
            debug_assert!(block.len() <= len);
            at[..block.len()].copy_from_slice(block);
        }
        self.write(gpu, stage, &staged)?;
        self.encode(gpu, Some(stage), dispatches, reads)
    }

    /// Encodes and submits `dispatches` (each after its uniform block's
    /// copy from slot `stage`, if any), then reads back `reads`.
    fn encode(
        &mut self,
        gpu: &GpuDevice,
        stage: Option<usize>,
        dispatches: &[Dispatch],
        reads: &[(usize, usize)],
    ) -> Result<Vec<Vec<u8>>, String> {
        // A validation error (a binding, a buffer too small) is returned
        // rather than logged with an untouched output.
        let scope = gpu.device.push_error_scope(wgpu::ErrorFilter::Validation);
        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some(self.label),
            });
        for (i, dispatch) in dispatches.iter().enumerate() {
            if let Some(stage) = stage {
                encoder.copy_buffer_to_buffer(
                    self.slots[stage].storage.buffer(),
                    i as u64 * self.params_len,
                    &self.params,
                    0,
                    self.params_len,
                );
            }
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some(self.label),
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.pipelines[dispatch.entry]);
            pass.set_bind_group(0, &self.binds[dispatch.entry], &[]);
            let (x, y) = workgroups(dispatch.groups);
            pass.dispatch_workgroups(x, y, 1);
        }
        gpu.queue.submit([encoder.finish()]);
        if let Some(error) = super::device::block_on(scope.pop()) {
            return Err(format!("{}: {error}", self.label));
        }
        self.readbacks
            .resize_with(reads.len().max(self.readbacks.len()), Readback::new);
        for (readback, &(slot, len)) in self.readbacks.iter_mut().zip(reads) {
            readback.start(&self.slots[slot].storage, len.next_multiple_of(4))?;
        }
        let mut out = Vec::with_capacity(reads.len());
        for (readback, &(_, len)) in self.readbacks.iter_mut().zip(reads) {
            if readback.wait() != ReadState::Ready {
                return Err(format!("{}: readback failed", self.label));
            }
            out.push(readback.bytes()[..len].to_vec());
            readback.take();
        }
        Ok(out)
    }
}

/// `values` as little-endian bytes.
pub(crate) fn f32_bytes(values: &[f32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

/// Little-endian `u32`s of `bytes` (a multiple of 4 long).
pub(crate) fn bytes_u32(bytes: &[u8]) -> impl Iterator<Item = u32> + '_ {
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| u32::from_le_bytes(*c))
}
