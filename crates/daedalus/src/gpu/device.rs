//! The wgpu device the GPU nodes run on: the engine's own (Daedalus's
//! `GpuContextHandle::wgpu`), so every GPU node and every transfer of a graph
//! share one device and its buffers.

use daedalus::gpu::{
    GpuBackendKind, GpuContextHandle, GpuOptions, GpuStorage, GpuTicket, select_backend, wgpu,
};

/// The GPU families the dense path picks its forms and kernels for (by
/// measured cost; the output is the same on every one).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuClass {
    /// Broadcom VideoCore (V3D, the CM5's): workgroup memory is general
    /// memory, and fragment passes are its fast path.
    V3d,
    /// Arm Mali (Bifrost, Valhall: the RK3576 and RK3588 boards): a small
    /// tile-based GPU with a real compute path.
    Mali,
    /// Anything else (desktop GPUs, software rasterizers).
    Other,
}

/// The engine's wgpu device and queue, with its adapter.
#[derive(Clone)]
pub struct GpuDevice {
    /// The Daedalus context the device is of (for `GpuStorage`).
    pub context: GpuContextHandle,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub info: wgpu::AdapterInfo,
    pub limits: wgpu::Limits,
}

impl std::fmt::Debug for GpuDevice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GpuDevice")
            .field("adapter", &self.info.name)
            .field("backend", &self.info.backend)
            .finish()
    }
}

impl GpuDevice {
    /// The device of a Daedalus GPU context (a node's `ExecutionContext::gpu`),
    /// or `None` when the context has no wgpu device (the noop and mock
    /// backends).
    pub fn from_context(gpu: &GpuContextHandle) -> Option<Self> {
        super::note_device_use();
        let (device, queue) = gpu.wgpu()?;
        Some(Self {
            context: gpu.clone(),
            device: device.clone(),
            queue: queue.clone(),
            info: device.adapter_info(),
            limits: device.limits(),
        })
    }

    /// Opens a device outside a graph (benches, tests) the way the engine
    /// does: Daedalus's wgpu backend on its best adapter, a software one
    /// (llvmpipe) only when nothing else is there. The Vulkan loader's
    /// `VK_DRIVER_FILES` picks the driver (`radeon_icd`, `nvidia_icd`,
    /// `lvp_icd`, ...); `WGPU_BACKEND` the API.
    ///
    /// This (or [`from_context`](Self::from_context)) must stay the only way
    /// Eidos acquires a device: Daedalus's `select_backend` holds its driver
    /// lock around instance creation, adapter enumeration and the device
    /// request, and the Vulkan loader (1.4.341) unloads drivers during
    /// enumeration, racing any device created outside that lock
    /// (`tests/gpu_concurrent_open.rs`).
    pub fn open() -> Result<Self, String> {
        super::note_device_use();
        let handle = select_backend(&GpuOptions {
            preferred_backend: Some(GpuBackendKind::Wgpu),
            allow_software: true,
            ..Default::default()
        })
        .map_err(|e| format!("no GPU backend: {e}"))?;
        Self::from_context(&handle).ok_or_else(|| "no wgpu adapter".to_string())
    }

    /// Submits `commands` on the queue through the context's submit lock
    /// (Daedalus's `GpuContextHandle::submit`), so every submit on the device
    /// (the engine's, a plugin's, these nodes') is serialized by the one
    /// lock. Every Eidos submit goes through here or through
    /// [`submit_ticket`](Self::submit_ticket); a direct
    /// `wgpu::Queue::submit` is a clippy error (`clippy.toml`).
    pub fn submit(
        &self,
        commands: impl IntoIterator<Item = wgpu::CommandBuffer>,
    ) -> wgpu::SubmissionIndex {
        self.context
            .submit(commands)
            .expect("a GpuDevice is made only from a context with a wgpu device")
    }

    /// [`submit`](Self::submit), returning the submission's ticket
    /// (Daedalus's `GpuTicket::submit`, under the same lock).
    pub fn submit_ticket(
        &self,
        commands: impl IntoIterator<Item = wgpu::CommandBuffer>,
    ) -> GpuTicket {
        GpuTicket::submit(&self.context, commands)
            .expect("a GpuDevice is made only from a context with a wgpu device")
    }

    /// A compute pipeline from WGSL source, entry point `entry`, with the
    /// layout derived from the shader.
    pub fn pipeline(&self, label: &str, source: &str, entry: &str) -> wgpu::ComputePipeline {
        let module = self
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(source.into()),
            });
        self.device
            .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(label),
                layout: None,
                module: &module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                // The disk cache the consumer installed for this device, if
                // any (Daedalus's `GpuPipelineCache`).
                cache: self.pipeline_cache().as_ref(),
            })
    }

    /// A node-owned persistent storage buffer of `size` bytes (Daedalus's
    /// `GpuStorage`: zeroed, also a copy source and destination).
    pub fn persistent(&self, label: &str, size: u64) -> Result<GpuStorage, String> {
        let size = size.max(4).next_multiple_of(4);
        super::audit::create(self, "storage", label, size, || {
            GpuStorage::new(&self.context, size, Some(label))
        })
        .map_err(|e| format!("GPU storage {label}: {e}"))
    }

    /// [`pipeline`](Self::pipeline), with the shader's and the pipeline's
    /// validation errors returned rather than logged.
    pub fn pipeline_checked(
        &self,
        label: &str,
        source: &str,
        entry: &str,
    ) -> Result<wgpu::ComputePipeline, String> {
        let scope = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        let pipeline = self.pipeline(label, source, entry);
        match block_on(scope.pop()) {
            Some(error) => Err(format!("{label}: {error}")),
            None => Ok(pipeline),
        }
    }

    /// A WGSL module, its validation errors returned rather than logged
    /// (pipelines are then made from it one at a time:
    /// [`pipeline_from`](Self::pipeline_from)).
    pub fn module_checked(&self, label: &str, source: &str) -> Result<wgpu::ShaderModule, String> {
        let scope = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        let module = self
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(source.into()),
            });
        match block_on(scope.pop()) {
            Some(error) => Err(format!("{label}: {error}")),
            None => Ok(module),
        }
    }

    /// The compute pipeline of entry point `entry` of `module`, with the
    /// installed disk pipeline cache.
    pub fn pipeline_from(
        &self,
        label: &str,
        module: &wgpu::ShaderModule,
        entry: &str,
    ) -> Result<wgpu::ComputePipeline, String> {
        let scope = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        let cache = self.pipeline_cache();
        let pipeline = self
            .device
            .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(&format!("{label}.{entry}")),
                layout: None,
                module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                cache: cache.as_ref(),
            });
        match block_on(scope.pop()) {
            Some(error) => Err(format!("{label}.{entry}: {error}")),
            None => Ok(pipeline),
        }
    }

    /// The compute pipelines of several entry points of one WGSL source:
    /// the source parsed and validated once, the shader's and the
    /// pipelines' validation errors returned rather than logged.
    pub fn pipelines_checked(
        &self,
        label: &str,
        source: &str,
        entries: &[&str],
    ) -> Result<Vec<wgpu::ComputePipeline>, String> {
        let scope = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        let module = self
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(source.into()),
            });
        let cache = self.pipeline_cache();
        let pipelines = entries
            .iter()
            .map(|entry| {
                self.device
                    .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                        label: Some(&format!("{label}.{entry}")),
                        layout: None,
                        module: &module,
                        entry_point: Some(entry),
                        compilation_options: Default::default(),
                        cache: cache.as_ref(),
                    })
            })
            .collect();
        match block_on(scope.pop()) {
            Some(error) => Err(format!("{label}: {error}")),
            None => Ok(pipelines),
        }
    }

    /// A storage buffer of `size` bytes (at least 4), also a copy source and
    /// destination.
    pub fn storage(&self, label: &str, size: u64) -> wgpu::Buffer {
        let size = size.max(4).next_multiple_of(4);
        super::audit::create(self, "buffer", label, size, || {
            self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::STORAGE
                    | wgpu::BufferUsages::COPY_DST
                    | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            })
        })
    }

    /// A uniform buffer of `size` bytes, written with `queue.write_buffer`.
    pub fn uniform(&self, label: &str, size: u64) -> wgpu::Buffer {
        let size = size.max(16).next_multiple_of(16);
        super::audit::create(self, "uniform", label, size, || {
            self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        })
    }

    /// A bind group of `pipeline`'s group 0 with `buffers` at bindings 0, 1, ...
    pub fn bind(
        &self,
        pipeline: &wgpu::ComputePipeline,
        buffers: &[&wgpu::Buffer],
    ) -> wgpu::BindGroup {
        let layout = pipeline.get_bind_group_layout(0);
        let entries: Vec<wgpu::BindGroupEntry<'_>> = buffers
            .iter()
            .enumerate()
            .map(|(i, b)| wgpu::BindGroupEntry {
                binding: i as u32,
                resource: b.as_entire_binding(),
            })
            .collect();
        self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &layout,
            entries: &entries,
        })
    }

    /// A bind group of `pipeline`'s group 0 with `(binding, buffer)` entries.
    pub fn bind_at(
        &self,
        pipeline: &wgpu::ComputePipeline,
        buffers: &[(u32, &wgpu::Buffer)],
    ) -> wgpu::BindGroup {
        let layout = pipeline.get_bind_group_layout(0);
        let entries: Vec<wgpu::BindGroupEntry<'_>> = buffers
            .iter()
            .map(|(binding, b)| wgpu::BindGroupEntry {
                binding: *binding,
                resource: b.as_entire_binding(),
            })
            .collect();
        self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &layout,
            entries: &entries,
        })
    }

    /// Whether the adapter is a software rasterizer (llvmpipe, lavapipe).
    /// The device's family, by vendor id (or name).
    pub fn class(&self) -> GpuClass {
        const BROADCOM: u32 = 0x14e4;
        const ARM: u32 = 0x13b5;
        let name = &self.info.name;
        if self.info.vendor == BROADCOM || name.contains("V3D") {
            GpuClass::V3d
        } else if self.info.vendor == ARM || name.contains("Mali") {
            GpuClass::Mali
        } else {
            GpuClass::Other
        }
    }

    /// The pipeline cache the consumer installed for this device (Daedalus's
    /// `GpuPipelineCache`), if any.
    pub fn pipeline_cache(&self) -> Option<wgpu::PipelineCache> {
        daedalus::gpu::pipeline_cache_for(&self.device)
    }

    /// The installed pipeline cache's file, if any: the dense probe stores
    /// its results beside it.
    pub fn pipeline_cache_path(&self) -> Option<std::path::PathBuf> {
        daedalus::gpu::pipeline_cache_path_for(&self.device)
    }

    pub fn is_software(&self) -> bool {
        self.info.device_type == wgpu::DeviceType::Cpu
    }

    /// Blocks until the queue's work so far is done (benches, tests, and the
    /// whole-keyframe mode without a budget).
    pub fn wait_idle(&self) {
        let _ = self.device.poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        });
    }
}

/// Runs a wgpu future to its end on this thread (wgpu's native futures are
/// ready when first polled).
pub(super) fn block_on<F: std::future::Future>(future: F) -> F::Output {
    let mut future = std::pin::pin!(future);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if let std::task::Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
        std::thread::yield_now();
    }
}
