# The GPU backend

The GPU is an Eidos backend like NEON, x86 and RVV: it is opt-in at build time, and each node
that has a GPU path is opted in by its consumer.

- **Build.** The `gpu` feature of `eidos-daedalus` (and of `eidos-benches`) compiles the GPU
  paths: wgpu through Daedalus (`daedalus/gpu-wgpu`), so Vulkan, Metal or DX12. The default
  build has no wgpu. A second GPU backend (CUDA) would be a feature of its own beside `gpu`,
  picked by the same config value.
- **Choice.** A node with a GPU path takes `backend: cpu | gpu` (`eidos:compute_backend`) in its
  config. The default is `cpu`. Nothing chooses for the consumer: there is no planner cost model
  and no heuristic.
- **Device.** The GPU path runs on the engine's own wgpu device (`ExecutionContext::gpu`,
  Daedalus's `GpuContextHandle::wgpu()`), so the engine needs its GPU on
  (`EngineConfig::gpu = GpuBackend::Device`). Every GPU node of a graph shares that device and
  its buffers.
- **Fallback.** A node asked for `gpu` runs its CPU path when the build has no GPU backend
  (`cpu_no_gpu_build`) or the engine has no wgpu device (`cpu_no_adapter`: GPU off, or no
  adapter). It logs one line per process and reports where it ran in its status; it never fails
  for want of a GPU.

Sparse and serial work stays on the CPU: LK, bundle adjustment, pose solves, tag decode. The
candidate ops and where each is worth it are tracked in the session notes (`gpu/OPS.md`). In
short, V3D (CM5) pays only as offload, off the frame's critical path. Desktop and Mali GPUs pay
for large, compute-dense kernels.

## Rules for the kernels

The WGSL stays portable to the small GPUs Eidos runs on: Broadcom V3D through Mesa v3dv, and Arm
Mali.

- Data in buffers of packed `u32` words. Bytes are packed four to a word, and a word has one
  writer.
- No subgroups, no 64-bit integers, no atomics (no float atomics), no `f16` storage.
- At most 16 KiB of workgroup memory and 256 invocations per workgroup.
- At most 8 storage buffers per stage (V3D's limit).

Persistent GPU state (pipelines, buffers, a TSDF volume) lives in the node's state, in
Daedalus's `GpuStorage` buffers on the engine's device. A node submits its work on one tick and
takes the result on a later one: `gpu::Readback` starts Daedalus's `GpuStorage::start_read`
after the work and checks it with one non-blocking `try_read_into` per tick, into a buffer
reused across readbacks, so the vision core never waits on the GPU inside a tick. The one exception is a node's whole-work mode without a
budget (`dense.map` with `budget_ms` 0), which waits, as it waits for its CPU work.

The work is inside the node: upload, kernels and readback happen in one handler, and the node's
ports stay CPU types. A graph of these nodes therefore has no device transfers in its plan, and
`tests/gpu_backend.rs` checks that `explain_plan` shows none (no CPU -> GPU -> CPU round trips).

## Conformance

`crates/daedalus/tests/backend_conformance.rs` runs every op with more than one backend on each
backend the build and machine have, against the op's scalar reference. The tolerance is declared
once per op. The CPU column is this build's CPU path: scalar by default, the vector kernels with
`simd`/`x86`/`neon`/`rvv`, and the NEON and RVV lanes run it under qemu. The GPU column runs with
the `gpu` feature on the device the engine would open. Without an adapter it prints
`conformance <op> gpu skipped`. Adding an op's GPU path is one entry in `CASES`.

The Vulkan loader's `VK_DRIVER_FILES` picks the driver, e.g.
`VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.x86_64.json` for llvmpipe, which runs the GPU
tests on any machine.

## `gpu.invert`

The smallest node with a GPU path (`crates/daedalus/src/gpu_invert.rs`): the grey frame inverted
(`255 - p`) as tight bytes (`image`, `eidos:bytes`), plus `backend`, where the tick ran. On the
GPU, a tick uploads its frame and submits the kernel, and the image comes out on a later tick
(`None` until then). A frame that arrives while the last one is still on the GPU is skipped. It
is the pattern for the heavy nodes and the probe of a GPU's costs.

## What a GPU costs (M0)

`gpu_probe` (eidos-benches, feature `gpu`) measures, on the device the engine opens, the cost of
an empty dispatch, a frame upload, a readback, and `gpu.invert`'s round trip. Medians on the
desktop box, 1280x800 u8, under load (19 to 70 on 24 CPUs):

| | RADV RX 6800 XT | NVIDIA RTX 4060 | llvmpipe |
|---|---|---|---|
| empty dispatch, submit to fence | 57 us | 53 us | 29 us |
| upload of the frame (+ wait) | 110-120 us | 613-628 us | 59 us |
| readback of the frame (blocking) | 152-167 us | 406-423 us | 61-64 us |
| readback, non-blocking: CPU time | 68-116 us | 65-68 us | 27-29 us |
| `gpu.invert` round trip | 236-262 us | 1002-1028 us | 596 us |

The same invert on one CPU core takes 17 us. A per-pixel op that ends in a readback therefore
loses to the CPU even on a desktop GPU; the GPU pays for large kernels that keep their data
resident.

The CM5's V3D (Daedalus `gpu_bench`, v3dv Mesa 26.1.8) has an empty submit-to-fence of 84 us and
a 0.3 us poll. A trivial per-pixel pass takes 8.5 ms at 1280x720, and its throughput is below
one A76 core's. On the CM5 the GPU is worth it only as offload, and the CPU stays the default.
