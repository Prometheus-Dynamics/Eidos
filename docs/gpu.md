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
- **When.** Only a node with a GPU path asks for the device, and it keeps the answer in its state,
  so later ticks do not query the adapter again.
  - `gpu.invert` asks on its first tick with `backend: gpu`.
  - `dense.map` asks on its first calibrated tick with a pose, when the mapping starts. Its GPU
    work begins there: the probe under `backend: auto`, then the GPU state, built on the idle ticks
    before the first keyframe. Calibrated ticks with no pose yet touch nothing GPU. A pose lost
    later does not stop it.
  - Nothing else touches the device: not loading the plugin, not registering its nodes, not
    building a graph, and never a graph without such a node (`tests/gpu_device_use.rs`).
  - The engine itself opens the device for every graph when `EngineConfig::gpu` is `Device`. A
    host that runs graphs without GPU nodes keeps it at `Cpu` to keep the driver out of the
    process. On a CM5 the driver is about 4.2 MB of PSS (libvulkan_broadcom, libvulkan and
    libstdc++).
- **Fallback.** A node asked for `gpu` runs its CPU path when the build has no GPU backend
  (`cpu_no_gpu_build`) or the engine has no wgpu device (`cpu_no_adapter`: GPU off, or no
  adapter). It logs one line per process and reports where it ran in its status; it never fails
  for want of a GPU.
- **Plan.** The nodes declare `device_from = "backend"` (Daedalus's per-instance device), so
  `explain_plan` reports each instance's device from its config: `gpu` ("config backend = gpu")
  with a GPU engine, `cpu` ("config backend = gpu, no GPU backend: CPU fallback") without one,
  `cpu` for the default. Their `compute` stays `cpu_only`: the GPU work is inside the node, so
  the planner adds no GPU segment, transfer or round trip (`tests/gpu_backend.rs`). The plan
  cannot see a missing adapter; the node's status reports that one at run time.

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
- Small entry points. A large single-entry kernel was miscompiled on RADV (Mesa 26.2.4, RX
  6800 XT): the aruco decode as one entry (591 KB of code, thousands of spilled registers)
  read wrong values there and was exact with ACO's instruction scheduler off
  (`ACO_DEBUG=nosched`). Split such work into a chain of entries over the same buffers, with
  per-item state (grids, counters, stage) in storage buffers rather than function-local arrays,
  as `shaders/aruco_decode.wgsl` does, and check `RADV_DEBUG=shaderstats` for spills.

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
tests on any machine. The GPU cases run one after another on one thread; a case that panics (a
driver error, say) is reported as that case's `FAIL` and the cases after it still run.

`scripts/gpu-conformance-adapters.sh [ICD_JSON...]` runs the list once per Vulkan driver (by
default every driver of this machine with a device) and prints each adapter's `ok`, `FAIL` and
`skipped` counts. It is the local gate for a GPU kernel change: llvmpipe alone hides real
hardware's compiler (a fused or reassociated float expression, a shader the driver fails to
compile), so a change is gated on every adapter at hand, each ending `FAIL=0 skipped=0`.

Verified on 2026-11-10, the whole list (200 GPU results) on each of:

| Adapter | Driver |
|---|---|
| llvmpipe (LLVM 22.1.8, 256 bits) | Mesa lavapipe |
| AMD Radeon RX 6800 XT (NAVI21) | Mesa RADV |
| NVIDIA GeForce RTX 4060 | NVIDIA proprietary |

## Exact f32 arithmetic

A float kernel can equal its CPU path bit for bit when it does the CPU's IEEE `f32` operations in
the CPU's order. Two things in WGSL get in the way, and `gpu::EXACT_WGSL` (`shaders/exact.wgsl`,
prepended to a kernel's source) handles both:

- **Contraction and reassociation.** WGSL lets a driver fuse a multiply and a following add into
  one fused multiply-add, which skips the product's rounding, and real compilers go further:
  radeon's saw through an add of a zero inside larger kernels, and NVIDIA's reassociates a
  chain of adds (`((1 - w0) - w1) - w2`) and distributes a constant factor over a sum
  (`60 * (q + 4)` as `60 q + 240`). The CPU never fuses or reorders (Eidos's CPU paths are unfused
  by policy). `exact_keep(x)` passes `x` through an integer OR with the bits of `exact_zero`, a
  private copy of a uniform the host fills with 0.0. The compiler cannot see through it, so `x` is
  rounded on its own and nothing is fused or reordered across it. `exact_mul(a, b)` keeps its
  operands and its product. Products that feed an add or a subtract go through `exact_mul`, and a
  chain of three or more plain adds goes through `exact_keep` between its steps; a product by a
  power of two is exact either way. (An earlier form added `exact_zero` instead of the OR; radeon
  and NVIDIA saw through it.)
- **Division and square root.** WGSL allows 2.5 ulp for `a / b` and less for `sqrt`.
  `exact_div` and `exact_sqrt` take one correction from the residual: `a - q * b` comes from
  Dekker's exact product (`exact_product`, Veltkamp's split, only rounded adds and multiplies, each
  behind `exact_keep`), and `q + r / b` rounds to the correctly rounded quotient (the square root
  likewise).

What it assumes: division and square root within the ulps WGSL allows, f32 adds and multiplies
correctly rounded with denormals kept or flushed as on the CPU, and magnitudes of about 2^-70 to
2^110 in a division or square root. It does not need a fused `fma`: WGSL's may be unfused. An
earlier form computed the residual with `fma`; on a llvmpipe whose `fma` was not fused
(LLVM 20.1.2), the 1 ulp left in each division moved badly fitted LK tracks by up to 9.78 px and
marching-cubes vertices by 2.4e-7. With it, `motion.sparse_lucas_kanade` equals the CPU in every
position and status on radeon and bit for bit on lavapipe. On V3D and Mali it is written, untested
on board.

## Per-device forms and kernels

The dense path picks its sweep form, TSDF form and aggregation kernel from
the device's family (`GpuDevice::class`: by vendor id or name). The choice is
by measured cost; every choice gives the same output. There is no knob.

| Family | Sweep and TSDF form (`SweepForm::for_device`) | Aggregation (`SgmKernel::for_device`) | Status |
|---|---|---|---|
| V3D (Broadcom; CM5) | fragment | lines | measured on the CM5 |
| Mali (Arm; RK3576, RK3588) | compute | lines | written, untested on a board |
| other (desktop, lavapipe) | fragment | lanes | measured |

Mali's picks come from the closest measurements available:
- lavapipe (a small, CPU-like GPU): the lines aggregation takes 0.61 s
  against 1.43 s for lanes, and the compute TSDF update 32-68 ms against
  100-108 ms;
- Mali has a real compute path, unlike V3D.

Its conformance cells (`gpu-compute-lines`, `gpu-compute`) pass on RADV,
NVIDIA and lavapipe.

## `gpu.invert`

The smallest node with a GPU path (`crates/daedalus/src/gpu_invert.rs`): the grey frame inverted
(`255 - p`) as tight bytes (`image`, `eidos:bytes`), plus `backend`, where the tick ran. On the
GPU, a tick uploads its frame and submits the kernel, and the image comes out on a later tick
(`None` until then). A frame that arrives while the last one is still on the GPU is skipped. It
is the pattern for the heavy nodes and the probe of a GPU's costs.

## `dense.map`: the plane sweep on the GPU

With `backend: gpu`, `dense.map` sweeps each keyframe on the engine's GPU
(`gpu::GpuSweep`, `crates/daedalus/src/gpu/sweep.rs`). This is the CPU sweep's
coarse-to-fine sweep, rule for rule:
- the warped census costs;
- the 1/16 coarse pass and its band of 3 planes;
- the semi-global aggregation over four paths;
- the best plane per pixel over the families, refined by a parabola;
- the check that a neighbour sees it.

Its depth goes on to the CPU's fill and integration unchanged.

**Two submissions, the CPU's share cut by data.** `submit` only copies the
views. Each later poll (one a tick) does one step:
1. On a new calibration, the fine level's rays: the CPU sweep's f64
   unprojection, 40 rows a poll.
2. Each view halved for the coarse pass; then the level buffers and textures,
   one allocation a poll (on the first sweep, or a new size).
3. The coarse pass, submitted. It searches every plane, and its small warp
   grid is projected here.
4. The fine reference census, submitted, and the coarse depth (16 KB) read
   back.
5. Once the coarse depth arrives, family by family: the fine tile bands from
   that depth (in f64, as `plane_tiles` does), then the fine grid nodes in
   f64 for the bands' control planes only (about a third of the full grid),
   in slices of `GRID_SLICE` projected nodes.
6. After the last slice, the second submission: the fine costs, the
   aggregation, the pick and the output. The depth (770 KB) is read back.

On one x86 core a sweep's longest step is about 1 ms (`SweepCost`:
`max_call_ms`, `step_max_ms`, `polls`), and a keyframe's depth comes 21
polls after its submit. The tick never waits on the GPU, except in the
whole-keyframe mode (`budget_ms` 0), which waits as it does for its CPU
work.

**Exact where the CPU is.**
- The kernels compute in integers where the CPU does, including the margin
  test (`(s2 - s1) / s2 < min_margin`, decided on the integers since a GPU
  division may be a few ulps off).
- The grid nodes' lens projection is the one input f32 cannot reproduce: a few
  ulps flip the warp's 1/256-pixel sample quantization, and the TSDF amplifies
  the flipped costs. So the nodes are projected on the CPU in f64, as the CPU
  sweep projects them.
- The neighbour check projects in f32. A pixel within 0.01 px of an image
  border is handed back and decided in f64.

**Two forms** (`gpu::SweepForm`), which give the same depth:
- `Fragment` (the default): textures in and render targets out, through
  Daedalus's `FragmentPass`. Each keyframe's planes go into atlases with a
  cell per group of four planes, a plane a channel (the views' warped
  samples, their seen bits, the census distances), so one texel read serves
  four planes. Each family is three passes (warp, census distance, box cost),
  and each draws only the 16-pixel tiles whose bands meet the cell's planes
  (`FragmentRects`); nothing reads the rest.
- `Compute`: one fused kernel per plane over storage buffers, with the warp
  and census in workgroup memory. On V3D its second submission blocks 87 ms
  in the driver's `vkQueueSubmit`, so fragment is V3D's only form; compute
  stays for desktop and Mali.

The aggregation, the pick and the output are compute kernels in both. The
aggregation has two kernels with the same values (`gpu::SgmKernel`), picked
per device by measured cost (`SgmKernel::for_device`): `Lanes`, a workgroup a
line and an invocation a plane with a barrier a pixel (desktop: 5 ms a
keyframe against 36), and `Lines`, an invocation a line with its path values
in private memory and no barrier (V3D, whose workgroup memory is general
memory: 0.77 s against 2.86 s).

**Gate** against the CPU sweep, x86, RADV, both forms identical:
- Depth within one plane step: 100.000% of the CPU's valid pixels (8,294,368 of
  8,294,401 on the recording; 7,901,475 of 7,901,475 on the synthetic room).
- Mesh (nearest-vertex, both ways): median 0.000 cm, p99 0.001 cm on the
  recording; p99 0.000 cm on the room.
- Synthetic room accuracy and completeness: the CPU's per class (floor
  1.6 cm / 94%, wall 4.3 cm / 42%, box 1.9 cm / 87%, pole 6.7 cm / 84%, tag
  0.9 cm / 93%).

`tests/backend_conformance.rs` holds the sweep to the CPU on every adapter
(`gpu-fragment`, `gpu-compute` and `gpu-fragment-lines` cells).
`dense_map_replay --backend gpu [--compare-sweep] [--gpu-form fragment|compute]
[--gpu-sgm lanes|lines] [--gpu-profile] [--pipeline-cache DIR]` runs it on a
recording; the profile times each pass.

**Warm-up and the pipeline cache.** The node builds its GPU state a piece
per tick, in the tick's spare budget, from its first tick on
(`GpuSweep::warm`, `GpuTsdf::warm`): a shader module, one pipeline or one
fragment pass, the line aggregation's pipelines, a slice of the rays (the
sweep's and the integrator's), one buffer or texture of either level, a
first readback per level and of the mesher's reads, the first volume page,
the image buffers. By the first keyframe nothing is left to build, and a
submit builds whatever still is. Every compute pipeline uses the disk
pipeline cache the engine installed (`EngineConfig::with_gpu_pipeline_cache`;
`--pipeline-cache DIR` on the benches).

**A persistent pipeline-cache directory is required in deployment.** Without
one each start compiles every pipeline cold: one compile is tens of ms on
V3D and cannot be split, so a cold start is one long tick per pipeline (419
late frames over the first 700 at 120 fps on the CM5, against 56 warm). The
compiles are spread over idle ticks, so a cold start degrades but works.

**Cost per keyframe** (M1: the first 600 frames of the recording, medians
after the first four keyframes, box under load; the cost passes have halved
since):

| | RADV RX 6800 XT, fragment | RADV, compute | RTX 4060, fragment | RTX 4060, compute |
|---|---|---|---|---|
| vision core (submits, bands, f64 grid nodes, depth copy) | 7.3-10.0 ms | 6.8-10.2 ms | 9.3-12.8 ms | 9.3-9.5 ms |
| of which the f64 grid nodes | 4.9-6.0 ms | 4.8-6.8 ms | 7.0-9.1 ms | 7.1-7.3 ms |
| submit to depth | 16.5-18.9 ms | 15.4-18.6 ms | 40-53 ms | 40.5-41 ms |
| GPU: coarse / costs / aggregation / pick, ms | 1.1 / 2.0 / 5.2 / 0.2 | 1.0 / 1.4 / 5.3 / 0.2 | 3.2 / 21.5 / 15.5 / 0.3 | 3.2 / 11.0 / 14.3 / 0.3 |

The CPU sweep takes 220-280 ms per keyframe on the same core. The first
keyframes cost 18-50 ms of vision-core time while the GPU state is made.

## `dense.map`: TSDF integration on the GPU

With `backend: gpu` the volume moves to the GPU too (`gpu::GpuTsdf`,
`crates/daedalus/src/gpu/tsdf.rs`).

- **The CPU walks.** It walks each depth image and allocates the blocks
  (`TsdfIntegrator::advance_to_update`). The hash map is sparse, serial work,
  about 3 ms of the CPU integration's 50 ms on x86.
- **The GPU updates.** It folds the image into the listed blocks' voxels with
  the CPU's rules and codes (`update_plan`, `finish_update`).
  - Voxel centres are the CPU's f64 centres rounded once: per-block origins
    and per-axis steps as (hi, lo) pairs, summed exactly.
  - The fisheye projection is the CPU's own f32 one, op for op.
  - Rounding is half away from zero.
  - A voxel differs from the CPU's by at most one code, through the GPU's f32
    range per depth and division.
- **No CPU copy of the voxels.** The CPU volume keeps its blocks and their
  neighbours, but no voxels (`TsdfVolume::set_voxels_elsewhere`). For each
  mesh, `MeshExtractor::reads` lists what the extraction will read: the
  blocks it rebuilds (the changed ones and their neighbours), whole, and of
  their other neighbours only the seam voxels their padded neighbourhoods
  reach (one layer below a block, two above), listed as each seam block's
  reach mask (`MeshReads::seams`). A small GPU pass packs the blocks and the
  seams' voxels (`MeshReads::seam_voxels`, enumerated on the GPU from the
  mask), read back a piece of about 64 blocks a tick (`MeshStage::Load`)
  and written into the CPU volume as each arrives. The
  voxels are dropped once the mesh is done (`drop_voxels`).
- **Pieces, not one buffer.** Each piece of a mesh's reads (about 64 blocks)
  is packed on the GPU and read back on its own, so no buffer or staging is
  larger than a piece.
- **Pages, not a cap.** The GPU volume is kept in pages of 4096 blocks
  (`gpu::TSDF_PAGE_BLOCKS`): a 4096x512 atlas or 16 MiB of buffer, within every
  target device's limits (V3D's 4096 included), each made whole on the tick
  a keyframe first reaches it (never grown or copied). The GPU holds any
  volume the CPU does, and the output never depends on the device.
- **Two forms, the same codes** (`SweepForm`):
  - `Fragment` (the default): rgba16uint atlas pages holding the CPU's four
    codes, a block a 64x8 tile, 64 to a row. Per page, one
    `FragmentPass::encode_rects` draw updates its visited blocks into a
    scratch atlas the size of the visit (tile i for visit i), and a second
    copies them back into the page.
  - `Compute`: a workgroup per block over storage buffer pages, a dispatch a
    page.

`tests/backend_conformance.rs` holds both forms to the CPU's voxels
(`reconstruction.integrate`, one code; the `-pages` cells use 64-block pages
to cover several pages and both packing kernels), and `dense_map_replay
--gpu-tsdf` runs it on a recording.

**Gate** against the CPU (sweep and integration both on the GPU), x86, RADV, both forms
identical:
- Mesh (nearest-vertex, both ways): p99 0.001 cm on the recording and on the synthetic room.
- Synthetic room accuracy and completeness: the CPU's per class.
- The dense node, whole keyframes (`budget_ms` 0), on the recording: the same 239 keyframes and
  11 submaps, 235,305 vertices against the CPU's 235,293.

**Cost.** The CPU walk is 3-5 ms per keyframe on x86, against the CPU integration's 50-60 ms;
the GPU update is 0.2-0.4 ms submit to done. Per mesh the load packs the reads on the GPU (the
recording's emits: 3-12 k rebuilt blocks plus 25-370 k seam voxels, 1-3 ms to list on x86) and
reads them back 1 MiB a tick, written into the CPU volume as each piece arrives. Under the
default budget the node's tick p99 is 4.2 ms on x86 against the CPU-only node's 3.3 ms; the
GPU node runs 43 keyframes of the recording in that time against the CPU's 16, and its slowest
ticks are the plane fill's and the mesher's, as on the CPU.

**Memory**, the dense node on the whole recording (whole keyframes, peak RSS): 230 MB on the GPU
path against 228 MB on the CPU, of which the GPU driver and wgpu take 37 MB more at start
(72 MB against 35 MB with no keyframe). The CPU volume ends at 4.9 MB of voxels on the GPU path
(the transient reads) against 95 MB on the CPU. The lazy store makes a page per block, so a
scattered read never makes the whole volume's pages.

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
