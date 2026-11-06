# GPU dense: experiment log

Each idea for the GPU dense path (`dense.map` with `backend: gpu`), with its change, its numbers on
x86 (RX 6800 XT, RADV) and on the CM5 (V3D 7.1, v3dv Mesa 26.1.8, Cortex-A76), the verdict and why.
An idea stays behind a flag or a selectable kernel until its numbers decide it. A regression is
bisected and fixed rather than dropped.

The board runs use the recording's poses (`live_all.json`) and frames (`a700.raw`, 1280x800 at
8.33 ms). Unless noted they use the default config and a 2 ms budget, with the node paced in real
time (`dense_map_node_bench --realtime 1`). The CM5's raw data is in the session's
`gpu/boardrun/*`.

**Switch criterion** (the Raze's default flips to `gpu` when all hold, same real-time A/B, warm
pipeline cache):
- GPU late frames ≤ CPU late frames;
- GPU tick p99 ≤ CPU tick p99;
- GPU keyframes ≥ CPU keyframes.

**Every round** also runs the throttled-GPU test on x86 (`gpu/throttle_ab.sh`). It repeats the fine
cost passes `EIDOS_GPU_THROTTLE` times (200 by default; the same output), so a slow GPU's latency
shows on the desktop before the board.

## Summary

| Round | CM5 keyframes (CPU / GPU) | CM5 late frames (CPU / GPU) | CM5 tick p99, ms (CPU / GPU) | CM5 sweep, s per keyframe | Verdict |
|---|---|---|---|---|---|
| M1+M2 | — | — | — | 4.28 (fragment), 5.10 (compute) | parity holds; V3D ~10x slower than an A76 core on the sweep |
| 1 | — | — | — | 1.97 | lines aggregation kept for V3D |
| node A/B (unpaced) | 6 / 21 | — | 3.32 / 8.63 | — | not real time; replaced by `--realtime` |
| 2 | 3 / 6 | 40 / 53 | 3.68 / 7.09 | 1.78 | GPU wins keyframes and mean tick; tails too long |
| 3+4 | 3 / 6 | 40 / 56 | 3.37 / 5.63 | 1.16 | kernel costs cut; two 43 ms first-use ticks |
| 5 | 3 / 6 | 40 / 43 | 3.70, 3.02 / 8.36, 6.99 | — | memory hints and piecewise reads fixed the 43 ms ticks |
| 6 | 3 / 1 | 40 / 45 | 3.6, 3.2 / 7.0, 5.9 | — | regression: the warm-up's blank sweep restarted forever; fixed in 6b |
| 7 | — / — | — / 51 | — / 10.4 | — | first-use costs located; the touch changed little |
| 9 | 3 / 6 | 40 / 46 | 3.66 / 7.24 | 1.198 | separable box kept; pack 16 1.56x slower on V3D, off |

## M1 + M2: the sweep and the TSDF on the GPU

- **Idea:** run the plane sweep (coarse-to-fine census costs, SGM over four paths, pick) and the
  TSDF voxel update on the GPU, with the CPU's output. The CPU keeps the sparse work: the walk,
  the f64 grid nodes and the hash map.
- **x86:** depth within one plane step on 100.000% of the CPU's valid pixels; mesh p99 0.001 cm.
  The vision core spends 7-10 ms per keyframe against the CPU sweep's 220-280 ms.
- **CM5** (300 frames):
  - Parity ≥ 99.94% in both forms; whole-keyframe meshes 62,719 against 62,646 vertices.
  - Fragment sweep 4.28 s per keyframe: coarse 275 ms, costs 1161, aggregate 2767, pick 35.
  - Compute 5.1 s, its second submission blocking 87 ms in `vkQueueSubmit`.
  - TSDF update 138 ms (fragment) and 335 ms (compute) against the CPU's 122 ms.
  - CPU reference: sweep 407 ms + integrate 122 ms per keyframe.
- **Verdict:** kept; correctness holds. V3D is about 10x slower than one A76 core at the sweep,
  so the work is to make it pay.

## Round 1: line aggregation, band-tile cost passes, the compute form on V3D, pipeline cache

- **Lines aggregation** (`SgmKernel::Lines`, picked per device by `SgmKernel::for_device`): an
  invocation per line, the path values in private memory, no barrier. V3D's workgroup memory is
  general memory, and the lanes kernel has a barrier per pixel.
  - CM5: aggregate 771 ms against 2858 (lanes); sweep 1.97 s against 4.21; parity 99.996%.
  - x86: lines 36.6 ms against lanes 5.3 ms, too few invocations for a desktop GPU.
  - Verdict: lines on V3D, lanes elsewhere; the same output.
- **Band-tile cost passes:** the warp, distance and box passes draw only the 16-pixel tiles whose
  bands meet a cell's planes (`FragmentRects`).
  - CM5: costs 1161 → 1006 ms (−13%, much less than the fragments drawn).
  - Verdict: kept; the passes are not bound by fragment count alone.
- **Compute form on V3D:** its second submission's `vkQueueSubmit` blocks 87 ms in the driver.
  - Verdict: fragment is V3D's only form; compute stays for desktop and Mali.
- **Pipeline cache and single-parse modules:** each shader source is parsed once per entry-point
  set.
  - x86: pipeline creation 25 → 11 ms.
  - CM5: 126 KB cache saved and loaded; creation 14-20 ms either way.
  - Verdict: kept; the cache alone did not fix the first keyframe.

## Node A/B (unpaced FIFO)

- **Change:** the whole recording through a FIFO, the default config, a 2 ms budget.
- **CM5:**
  - CPU: 6 keyframes; tick p50/p99 2.48/3.32 ms; worst tick 8.8 ms; 134 MB.
  - GPU: 21 keyframes; tick p50/p99 2.41/8.63 ms; worst tick 70 ms; 196 MB.
- **Verdict:** misleading. The FIFO ran at ~30 MB/s, so wall time was 5x the video. Replaced by
  `--realtime 1` (ticks paced at the frame period, `late_frames`).

## Round 2: the GPU path's CPU work cut by data; packed cost passes

- **Changes:**
  - The sweep's submit only copies the views; the rays, halving, allocations and submissions each
    run on a later poll.
  - The volume uses fixed 4096-block pages.
  - The image upload is its own step.
  - Seams go up as reach masks and are read 64 blocks a tick.
  - The cost passes pack four planes into a texel.
- **x86:** distance pass 1.28 → 0.62 ms. Real time, whole recording: GPU 27 keyframes, tick p99
  3.1 ms against the CPU's 18 keyframes and 3.6 ms.
- **CM5** (700 frames, real time):

  | | CPU | GPU warm | GPU cold |
  |---|---|---|---|
  | keyframes | 3 | 6 | 5 |
  | mean tick | 2.12 ms | 0.71 ms | — |
  | tick p50 / p99 | 2.38 / 3.68 ms | 0.33 / 7.09 ms | — |
  | first tick | — | 16.6 ms | 738 ms |
  | late frames | 40 | 53 | 265 |
  | peak RSS | 94 MB | 118 MB | — |

  Sweep profile, 1.78 s per keyframe: distance 520 ms, aggregate 771, warp 229, coarse 185,
  box 83.
- **Verdict:** kept. The GPU wins keyframes and mean tick. The tail comes from the first
  keyframe's 45 ms submit (line pipelines compiled in the sweep's steps) and a 7.5 ms integrate.

## Round 3: warm-up on idle ticks

- **Change:** `GpuSweep::warm` and `GpuTsdf::warm` build the GPU state a piece per idle tick
  before the first keyframe: pipelines, rays, level buffers, readbacks, the first page. The
  submission steps are cut finer, the fine second stage goes up a family at a time, and the
  integrate steps are separate.
- **x86:** first tick 9 → 2.2 ms; tick p99 3.0 ms.
- **CM5:** with round 4, see below.

## Round 4: cost kernels

- **Changes:**
  - The line aggregation reads each previous path value once (sliding window) and each cost word
    once per four planes.
  - The fragment passes drop dynamic component indexing (per-lane vector code).
- **x86:** lines aggregation 36.6 → 27.8 ms; coarse 8.1 → 5.4 ms; distance 0.62 → 0.55 ms.
- **CM5** (rounds 3+4, 700 frames, real time):

  | | CPU | GPU cold | GPU warm |
  |---|---|---|---|
  | keyframes | 3 | 1 | 6 |
  | late frames | 40 | 419 | 56 |
  | tick p99 | 3.37 ms | 69 ms | 5.63 ms |
  | mean tick | 2.12 ms | 3.34 ms | 0.96 ms |

  Sweep profile, 1.16 s per keyframe: aggregate 497 ms (from 771), distance 302 (520), warp 107
  (229), coarse 98 (185), box 60 (83).
- **Verdict:** kept. Remaining warm spikes:
  - frame 82, 42.9 ms: the first readback's staging, a large memory block under Daedalus's
    Performance hints;
  - frame 298, 43.8 ms: the first mesh, its reads in one buffer of up to 64 MB;
  - frame 276, 6.6 ms: the CPU integrator's ray table, which the CPU path has too.

## Round 5: memory hints, piecewise mesh reads, warmed integrator rays

- **Changes:**
  - Daedalus 34c04c7 defaults to `MemoryUsage` hints on integrated GPUs. On RADV the first 48 KB
    MAP_READ buffer takes 3.6 ms under Performance hints and 0.23 ms under MemoryUsage.
  - Each piece of a mesh's reads is packed and read on its own (`GpuTsdf::read_entries`).
  - `TsdfIntegrator::warm` builds the ray table 40 rows per idle tick.
- **x86:** first readback tick 4-16 → 1.8 ms; tick p99 3.1 ms; 40 late frames, the same as the CPU.
- **CM5** (700 frames, real time, two runs each):

  | | CPU | GPU warm | GPU cold |
  |---|---|---|---|
  | late frames | 40 / 40 | 43 / 43 | 43 |
  | tick p99 | 3.70 / 3.02 ms | 8.36 / 6.99 ms | 10.6 ms |
  | mean tick | 2.10 ms | 1.05 ms | — |
  | keyframes | 3 | 6 | — |

- **Verdict:** kept; the best board result so far. The frame-82 and frame-298 spikes are gone, and
  a cold start is no worse than warm. Remaining:
  - the first keyframe's submission steps, 8-11 ms on the A76 (first-use costs the x86 hides);
  - the first GPU integrate, 22.9 ms;
  - a new-page integrate, 12.2 ms.

## Round 6: a blank warm-up sweep and update

- **Changes:**
  - The warm-up ends with a whole sweep of blank views and a whole update of a blank image into a
    scratch volume, so every first use lands on idle ticks.
  - The warm-up fills each idle tick's spare budget.
  - A volume page is made ahead of the blocks; `clear` keeps the pages.
- **x86:** fine. The first keyframe's sweep ticks ≤ 0.8 ms.
- **CM5** (700 frames, real time):

  | | CPU | GPU cold | GPU warm |
  |---|---|---|---|
  | keyframes | 3 / 3 | 1 | 1 / 1 |
  | late frames | 40 | 45 | 45 |
  | tick p50 | 2.36 ms | 2.27 ms | 2.27 ms |
  | tick p99 | 3.6 / 3.2 ms | 7.0 ms | 7.0 / 5.9 ms |

- **Verdict:** regression, bisected to the blank sweep.
  - A real keyframe's submit abandoned it, but the warm-up did not mark it done, so every idle
    stretch started another.
  - Its blank views gave full plane bands (96 planes, about 1.2 s of V3D work), queued ahead of
    each real keyframe. The warm-up never ended (tick p50 2.27 ms: the whole budget) and real
    sweeps waited behind blank ones.
  - The x86 runs hid it: there a blank sweep is a few ms of GPU work.

## Round 6b: the warm-up bounded

- **Changes:**
  - The blank sweep runs once: abandoned or done, it never starts again.
  - It searches one plane group, so its GPU work is small.
  - A real keyframe's submit takes over at once.
  - The piece list is finite; the warm-up ends when it is empty.
- **Flag:** `EIDOS_GPU_WARM_DRY=1` runs the blank sweep and the blank update. Since round 7 it is
  off by default (the round-5 warm-up).
- **Throttled-GPU test:** added in this round, `gpu/throttle_ab.sh`.
- **CM5** (700 frames, real time, warm cache):

  | | CPU | GPU 6b (2 runs) | GPU, dry off (round-5 warm-up) |
  |---|---|---|---|
  | keyframes | 3 | 4 / 5 | 6 |
  | late frames | 40 | 50 / 55 | 53 |
  | tick p99 | 3.13 ms | 10.3 / 8.4 ms | 10.3 ms |
  | mean tick | 2.14 ms | 1.19 / 1.18 ms | 1.09 ms |

- **Verdict:** the regression is fixed, but the dry run costs a keyframe or two and removes no
  spike. Kept behind its flag, off by default.
- **Spikes in both modes:**
  - frames 23-31: warm-up pieces, 8-12 ms;
  - frames 78-79: the dry run;
  - frames 279-280: the first real integrate, 23.4 then 10.6 ms;
  - frame ~549: an integrate at 14 ms;
  - the TSDF submit's max is 34.7 ms (median 2.05).
  The warm-up's own allocations are cheap, so these look like costs paid at a resource's first
  GPU use. A second volume page, made ahead on an idle tick, still costs 14 ms at frame ~549, in
  its first update.

## V3D per-stage profile (round 6b binaries)

120 frames, 13 keyframes, ms per keyframe; the radius runs change the output and exist only to
profile:

| | base | census r1 | census r2 | box r0 | box r1 |
|---|---|---|---|---|---|
| coarse | 97.9 | 79.0 | 86.9 | 93.3 | 95.3 |
| warp | 107.4 | 86.4 | 90.7 | 72.4 | 85.5 |
| distance | 301.5 | 96.7 | 181.2 | 200.4 | 282.5 |
| box | 60.5 | 59.0 | 60.8 | 21.6 | 36.5 |
| aggregate | 497.5 | 480.1 | 498.8 | 439.3 | 488.1 |
| pick | 38 | 34.5 | 36.1 | 29.3 | 36.3 |
| sweep | 1193 | 917 | 1017 | 913 | 1080 |

The GPU TSDF update takes 164 ms median, against about 120 ms for the CPU update on the A76.

**Reading:**
- **Distance** scales about linearly with the census window (97, 181, 301 ms for radius 1, 2, 3),
  so it is bound per fetch. The lever is fewer fetches per output: 16 planes a texel, or a
  per-pixel census reused across planes.
- **Box** scales with its window (22, 36, 60 ms), also bound per fetch. A separable box (a row
  pass, then a column pass) takes 2(2r+1) fetches instead of (2r+1)².
- **Aggregate** (~490 ms) is nearly fixed across radii: SGM's own cost, the largest stage.
  Candidates: fewer paths on V3D (output-changing, so it needs its own gate), narrower path
  values, the line layout.
- **TSDF update** is slower on V3D than on the A76's CPU.

**Redesign order:** the first-use spikes (for the switch gate), the separable box, distance
packing, the aggregation.

## Round 7: first-use costs, located and moved

- **Diagnostics:** `EIDOS_GPU_TRACE=1` prints every GPU-path step or call over 1.5 ms, with its
  label, on stderr: the sweep's submission steps and job steps, the warm-up pieces, the TSDF
  upload, submit and page-ahead, the integrate's begin, walk and finish, the mesh load. The board
  run with it shows which call carries each spike.
- **Flag:** `EIDOS_GPU_WARM_TOUCH` (on; `0` skips). Every buffer and texture the warm-up makes
  (both sweep levels, the volume pages, the image buffers, the scratch atlas) is used once by
  the GPU right away (a 4-byte clear, one texel written). A driver that backs its memory at a
  resource's first use then pays on the warm-up's tick, not a keyframe's.
- **CM5** (700 frames, real time, warm cache):

  | | CPU | touch on (2 runs) | touch off |
  |---|---|---|---|
  | keyframes | 3 | 6 / 6 | 6 |
  | late frames | 40 | 50 / 51 | 52 |
  | tick p99 | 3.72 ms | 8.1 / 10.4 ms | 10.4 ms |
  | mean tick | 2.09 ms | 1.03 / 1.06 ms | 1.06 ms |

- **Verdict:** touch barely helps; kept on, behind its flag. The trace pinned the spikes on two
  things:
  - Making a 16 MiB volume page costs about 10 ms on V3D, whether in the warm-up, ahead of the
    blocks, or inline in a submit. The submit cases were 24.0 ms (pages 1 → 2) and 13.9 ms
    (3 → 4).
  - Warm-up pieces of 11.8, 5.6 and 7.9 ms after the rays: the level allocations. The round-9
    trace labels each one.
  - `integrate finish` (131-153 ms) and `mesh load` (30-53 ms) appear only in the final flush,
    the whole-keyframe mode that waits; no budgeted tick waits.

## Mali: written, untested on a board

- **Change:** a device family (`GpuClass::Mali`, Arm's vendor id or "Mali" in the name) picks the
  compute forms for the sweep and the TSDF and the lines aggregation. No new knob: the same
  per-device selection as V3D.
- **Basis:** lavapipe, the closest small-GPU proxy (60 frames, under load):

  | form, kernel | sweep submit to ready | TSDF update |
  |---|---|---|
  | fragment, lanes | 1434 ms | 108 ms |
  | fragment, lines | 614 ms | 100 ms |
  | compute, lanes | 1737 ms | 68 ms |
  | compute, lines | 829 ms | 32 ms |

  Lines wins on a small GPU, as on V3D. The compute TSDF is the faster update, and Mali (unlike
  V3D) has a real compute path. On the desktop the forms are within 10% of each other.
- **Conformance:** `gpu-compute-lines` and `gpu-compute` pass on RADV, NVIDIA and lavapipe.
- **Verdict:** pending the ROCK 4D (RK3576, Mali-G52) and ROCK 5C (RK3588, Mali-G610) boards.

## Round 8: a separable box

- **Change:** the fragment form's box cost is two passes. A row pass sums each plane's census
  distances along the box's width into the warp atlases, which are free by then; a byte holds
  them, since the largest row sum is bits × (2r+1) = 240. The box pass then sums 2r+1 row sums
  down the column. The border clamp is separable, so the sum is the one-pass box's, exactly.
  Reads per pixel: 2(2r+1) = 10 instead of (2r+1)² = 25 at radius 2.
- **Kernel:** `BoxKernel::Separable` (the default when the row sums fit a byte), `BoxKernel::Full`
  (the one-pass box). `EIDOS_GPU_BOX=full` forces the one-pass box; the conformance cell
  `gpu-fragment-fullbox` keeps it tested.
- **x86:** the same depth and a byte-identical mesh (300 frames); box 0.22 → 0.19 ms. The desktop
  is not fetch bound.
- **CM5:** pending. Expected from the profile's box scaling (22, 36, 60 ms at radius 0, 1, 2):
  about 60 → 30 ms.

## Round 9: smaller volume pages, a page per step; 16 planes a texel; a shader throttle

- **Pages:** 1024 blocks (4 MiB, a 4096x128 atlas) instead of 4096. The volume keeps two pages
  ahead on spare time. When a walk's new blocks still need a page, the integrate makes one page
  per step (one per tick under the budget) before its submit, so a submit never makes one inline.
  - x86: the whole-keyframe mesh is identical (235,305 vertices, 11 submaps).
- **16 planes a texel** (`EIDOS_GPU_PACK=16`; off by default until the board decides):
  - The fragment form's atlases hold a cell of sixteen planes, a byte a plane, in rgba32uint
    textures. So one census read in the distance pass serves sixteen planes (it served four), and
    the row sums add as packed words.
  - The compute kernels read the costs through `cost_word`, for either layout.
  - Conformance cell `gpu-fragment-packed`.
  - x86 (300 frames): the same depth and a byte-identical mesh; distance 0.56 → 0.35 ms, box
    0.19 → 0.15 ms.
- **Throttle, redesigned:** repeating whole passes inflated the CPU's encode with the GPU's work
  (a 120-140 ms submit step at 200 repeats). The throttle now runs the distance passes' census
  window `EIDOS_GPU_THROTTLE` times inside the shader, ORing the same bits each time: GPU time
  only. At 200 the distance pass takes 107 ms per keyframe on RADV and no call exceeds 1.9 ms.
  - `gpu/throttle_ab.sh` uses 500 (about a V3D distance pass).
  - On the throttled run the GPU node completes 9 keyframes in 700 frames; tick p99 6.7 ms. Its
    late frames come from the warm-up's first ticks (shader compiles).
- **CM5** (v3d10, 700 frames real time, warm cache; late frames by the old count, see the audit):
  - pack off: keyframes 3 / 6 (CPU / GPU), late frames 40 / 46, tick p99 3.66 / 7.24 ms;
  - pack 16: 6 keyframes, 55 late frames, tick p99 6.77 ms;
  - profile, ms per keyframe: separable box 52.0 against the one-pass box's 76.7 (sweep 1198 against
    1224); pack 16 distance 782.5 against 319.7 and aggregate 617 against 521 (sweep 1866, 1.56x
    slower). Likely V3D's tile buffer and bandwidth: a 16-byte texel per cell quadruples the bytes
    each fragment writes.
  - Verdict: separable box kept as the default; pack 16 stays behind its flag, off on V3D; pages
    neutral (still ~11 ms a page, see the audit), kept.

## Round 10: packed i16 sums in the line aggregation

- **Change:** with the line aggregation, the aggregated costs are kept two labels a word as i16
  (`EIDOS_GPU_SUMS16=1`; exact while 4(p2 + 255) < 32768, the dense node's p2 being 240). Each
  word is read and written once for its two labels, halving the sums' traffic. The pick is built
  from the same specialised module. The lanes kernel keeps i32, since its invocations write
  neighbouring labels concurrently.
- **x86:** the same depth and a byte-identical mesh (300 frames); conformance cell
  `gpu-fragment-lines-sums16`. Aggregate 29.1 → 30.6 ms with lines on RADV, where the kernel is
  bound by latency, not traffic.
- **CM5:** not run (the addendum missed the v3d10 slot); on the next slot with the audit binaries.

## Audit (round 11): allocations, copies, the bench metric, the V3D sweep

Instrumented with `EIDOS_GPU_AUDIT=1` (every buffer and texture the GPU dense code makes, its wall
time and the allocator blocks it adds; every upload and readback per site), `EIDOS_GPU_TIMELINE=1`
(wall time of every submission, poll result and wait), the CPU sweep's time per stage
(`PlaneSweep::stage_ms`) and `gpu_probe --mode audit` (allocation, readback, upload, fragment
bandwidth and ALU per device). x86 runs: core 10, RADV (RX 6800 XT) and lavapipe; the throttled runs
use `EIDOS_GPU_THROTTLE=500`. Raw data in the session's `gpu/audit/`.

### A. Where the ~11 ms allocations go

Paths (Daedalus 335ffbb, wgpu 30.0.1, gpu-allocator 0.28.0):
- `GpuDevice::persistent` (`crates/daedalus/src/gpu/device.rs:97`) is `GpuStorage::new`, a plain
  `create_buffer` with `mapped_at_creation: false` (Daedalus `shader/gpu_storage.rs:81`). The sweep's
  `Grown::get` (`gpu/sweep.rs:356`) grows with `ensure_size`, another fresh `create_buffer`
  (`gpu_storage.rs:160`); `Tex::get` (`gpu/sweep.rs:392`) is `GpuTexture::new`. wgpu clears each of
  them lazily, on the first submission that uses them.
- wgpu-hal allocates every buffer and texture through gpu-allocator, `GpuAllocatorManaged`
  (wgpu-hal `vulkan/device.rs:1035`, `:1195`). With the `MemoryUsage` hints (Daedalus's default on
  integrated GPUs) its device blocks start at 8 MiB and double per block up to 64 MiB (wgpu-hal
  `lib.rs:451`, gpu-allocator `lib.rs:424`). A resource larger than the current block size gets a
  block of its own, sized to the resource (`vulkan/mod.rs:485`); a smaller one that does not fit
  makes a new block of the current block size. Either way there is one `vkAllocateMemory` (and, on
  V3D, where every memory type is host-visible, a `vkMapMemory` of the whole block).
- The readback staging buffers are a per-`GpuStorage` ring (`gpu_storage.rs:40`): the first read
  of each storage makes one. The pipeline cache adds no allocation per tick.

Measured (`gpu_probe --mode audit`, median of 5):

| | RADV create | RADV first use | lavapipe create | lavapipe first use |
|---|---|---|---|---|
| `new` 16 MiB | 0.018 ms | 0.095 ms | 0.035 ms | 19.7 ms (zero-fill) |
| `new` 32 MiB | 0.016 ms | 0.184 ms | 0.030 ms | 33.2 ms |
| `new_uninit` 16 MiB | 0.016 ms | 0.097 ms | 0.017 ms | 4.8 ms |
| texture rgba8 16 MiB | 0.040 ms | 0.094 ms | 0.030 ms | 11.0 ms (clear) |

On the desktop the cost is the first use's zero-fill, size-proportional (lavapipe: ~1.2 ms per
MiB). Daedalus measured V3D: `vkAllocateMemory` ~0.35 ms per MiB of block (16 MiB ~6 ms) plus the
first-use clear (2.3 ms per 16 MiB). So the "fixed" 11 ms is one new allocator block of 16-64 MiB
(the block, not the resource, sets the size, which is why a 4 MiB page and a 24.6 MB buffer cost the
same) plus its clear. The board entry below measures it in our own trace (`create` and `first use`
lines, with the allocator's blocks before and after each creation).

### B. Steady state allocations

The node bench's `audit` block counts every Eidos-side creation, and those after the warm-up
(`gpu::creates_after_warm`). RADV, 700 frames real time: 202 creations, **134 after the warm-up**:
- volume pages: 26 pages of 5 resources each (the 4 MiB atlas, the update and copy rects, the slot
  visits, a uniform), made ahead on spare ticks (`dense.rs:1680` `reserve_ahead`,
  `gpu/tsdf.rs:363` `new_page`);
- the TSDF scratch atlas grown to 32 MiB inside an update (`gpu/tsdf.rs:793`);
- the sweep's per-family grid textures (`gpu/sweep.rs:2406`, 16-1652 KB, re-made when the grid's
  rows change), camera uniforms (`gpu/sweep.rs:2292`), and rects lists grown by powers of two
  (`gpu/sweep.rs:2549`).
None is in the 2 ms budget's way on RADV (all under 0.02 ms); on V3D each new block is several ms.

### C. Copies

Per keyframe on RADV (11 keyframes, 700 frames; bytes from the audit's per-site sums):

| copy | sites | per keyframe | x86 CPU ms (whole run) |
|---|---|---|---|
| readback: GPU copy to staging, map, copy out | mesh loads (`dense.rs:918` `GpuLoad::issue` → `gpu/tsdf.rs` `read_entries`), depth (`gpu/sweep.rs`), TSDF gather | 16.0 MB (176 MB in all, 667 reads) | 25.1 start + copy out |
| GPU copy, cost texture to buffer | `gpu/sweep.rs:2918`, a family's cost atlas for the line aggregation | 12.5 MB | 0.05 (GPU time) |
| `write_texture` | greys (`sweep.rs:2220`), bands (`:2524`), grids (`:2628`, `:2718`: 1.6 MB a family) | 3.4 MB | 9.3 |
| `write_buffer` | rays (`sweep.rs:1342`, once), params, TSDF image (`tsdf.rs:498`, 512 KB), greys (`:523`), visits, bounds, slots and rects (`tsdf.rs:847-865`), lists (`tsdf.rs:1040`) | 1.2 MB | 12.4 |

Per frame there is no GPU copy: the node halves each frame on the CPU and keeps the halves; a
keyframe uploads its reference and neighbours (3 x 256 KB). The heavy traffic is the **mesh load**
(the GPU volume's updated blocks read back into the CPU volume for meshing, 16 MB per keyframe)
and the **cost atlas copy** (fragment form: texture to buffer for the compute aggregation). On a UMA
board both are pure overhead.

Zero-copy plan, against Daedalus 335ffbb:
- **Readbacks the CPU parses** (mesh loads, depth, gather): `GpuStorage::new_host_cached`, written
  by the GPU and read with `read_mapped`: no staging copy, no map. RADV: 16 MiB 2.4 ms against 5.7
  (staging) and 738 ms from uncached host memory (`new_host_mapped`), so never host-mapped for
  reads. lavapipe: 2.9 against 8.6 ms.
- **Small per-keyframe uploads** (params, camera, grids, visits, rects, the TSDF image and
  greys): `new_host_mapped` + `write_mapped` (RADV 16 MiB 1.7 against 6.0 ms; lavapipe 2.8
  against 15.7 ms). Ring them per in-flight keyframe so the CPU never writes a range the GPU reads.
- **Buffers the GPU fully writes first** (sums, path values, costs, the gather): `new_uninit`.
- **The cost atlas copy:** render the cost into a storage buffer the aggregation reads, or read the
  texture in the aggregation; either removes 12.5 MB per keyframe.
- **Frames** (`GpuFrameImports::import`): little to win here. The sweep reads half-size greys of a
  window of frames, not the camera's frame; importing each frame would need a GPU halving pass and
  a GPU ring of half-size frames, and holding leases across a keyframe's window would starve the
  camera's pool. The CPU halves every frame anyway (it keeps them for keyframe selection and the
  volume's greys). Design: import the keyframe's own frame only, halve it on the GPU into the
  reference slot, keep the copy path for neighbours and for frames without a dmabuf. The bench's
  raw file has no dmabuf; it could feed one through `/dev/udmabuf` on a memfd (present on this box,
  group kvm), not yet done.

### D. The bench metric

`late_frames` counted every tick that started over a frame late, including the 40 flush-tail ticks
after the stream's last (flush) tick. Now (`dense_map_node_bench`):
- `live` covers the live frames (every input frame before the last): tick p50/p99/max, ticks over
  4, 6 and 8.33 ms, late frames, keyframes submitted and processed, depth and mesh outputs
  delivered and per second of wall time, depth latency in ticks (p50/p99/max), the queues at the
  end; `tick_ms_p99` is the live frames' (`tick_ms_p99_all` keeps the old one);
- `flush_tick` breaks the last tick down (sweep, fill, integrate, mesh, GPU wait, what was queued);
- the ticks CSV adds `start_late_ms`, `outside_ms`, `queued_sweeps`, `queued_integrations`,
  `mesh_pending`, `wait_ms`, `depth`.
- `outside_ms` is ~3 ms per tick on x86 (p50 3.0-3.5, p99 3.7-8.1): the bench's `grey_frame`
  builds a new `FrameFixture` per frame. That is the bench's cost, not the node's, but it shares
  the core; the next step reuses a pool of frames.

x86, 700 frames real time, live frames only:

| | CPU | GPU RADV | CPU (thr. run) | GPU RADV throttled 500 |
|---|---|---|---|---|
| keyframes submitted / processed | 6 / 4 | 11 / 4 | 5 / 3 | 14 / 4 |
| depth delivered (per s) | 2 (0.34) | 2 (0.34) | 2 (0.34) | 2 (0.34) |
| depth latency p50 / max, ticks | 178 / 181 | 224 / 299 | 218 / 262 | 269 / 404 |
| ticks over 4 / 6 / 8.33 ms | 7 / 2 / 1 | 10 / 1 / 0 | 9 / 1 / 0 | 5 / 0 / 0 |
| tick p99, ms | 3.95 | 4.15 | 4.31 | 3.70 |
| late frames | 0 | 0 | 9 | 0 |
| flush tick: ms (waiting on the GPU), keyframes run | 310 (0), 2 | 467 (133), 7 | 441 (0), 2 | 3540 (2974), 10 |

(The throttled pair ran while a CI build loaded the other cores.)

**The deferral the downstream application spotted is the spacing rule.** `DenseMapper::spacing_for`
(`dense.rs:1449`) spaces keyframes by the measured CPU work per keyframe over the budget. On the
GPU that work is ~10 ms, so the node accepts a keyframe every 6 posed frames while the GPU finishes
one per 1.4 s on V3D: the queue grows (up to 9 sweeps on the throttled run), latency grows, and the
flush tick does the rest. Fix: on the GPU, space by the GPU's own submit-to-ready time plus the
update's as well (`gpu_spacing`, `EIDOS_GPU_SPACING=0` turns it off), so the node accepts only
what the GPU can deliver. Throttled RADV: submitted 14 → 11, processed 4, latency p50 269 → 264
ticks, flush 3540 → 2936 ms. Not the bottleneck on x86, because:

**What actually holds the GPU path's delivered work is the mesh load.** Live ticks with work, 700
frames (sweep / fill / integrate / mesh): GPU throttled 148 / 25 / 25 / **366** ticks; CPU 378 / 19
/ 128 / 58. The GPU node spends 366 ticks (305 ms) reading the GPU volume's updated blocks back
into the CPU volume for the mesher, 64 blocks a tick, and a mesh job holds keyframes back until it
is done. On V3D each piece is also a staging copy and a map. Fixes, in order: read the volume from
a host-cached buffer (`new_host_cached`, `read_mapped`: no copy, RADV 2.4 ms per 16 MiB) in pieces
sized by time rather than 64 blocks; let keyframes' sweeps run while a mesh load is in progress
(the load only needs the volume not to change, and the sweep does not touch it).

### E. Why a V3D sweep takes 1.2 s

- **Timeline** (RADV throttled, replay, per keyframe): 7 submissions within the first 44 ms, then
  288-300 ms from the last submission to ready, with the GPU profile summing to 355 ms. The GPU is
  busy from the first submission to ready; there are no idle gaps waiting on the CPU or the tick
  cadence. On V3D the round-9 profile sums to 1198 ms against ~1.2 s submit to ready: the same
  picture, so the 1.2 s is GPU execution, not stalls, copies or sync. The TSDF update shares the
  queue (164-240 ms), serially.
- **Per pass bound:** the board entry runs `gpu_probe --mode audit` (fragment read+write bandwidth
  for rgba8 and rgba32uint, an integer ALU loop) to set V3D's measured peaks against each pass's
  bytes and operations. Estimates until then: V3D 7.1 has 12 QPUs at ~960 MHz, 4 physical lanes
  each, so ~46 G 32-bit integer ops/s for the whole GPU, and LPDDR4X shared with the CPU. One A76
  core with NEON does 32 byte-lane operations per cycle (two 128-bit pipes) at 2.4 GHz, ~77 G
  byte ops/s, and the census and its Hamming distances are byte work (`CNT`). So on the census
  passes one A76 core has more usable throughput than the whole V3D in 32-bit lanes.
- **CPU sweep per stage** (x86, 120 frames, ms per keyframe, median): coarse 8.7, reference 0.4,
  prologue 1.9, planes (warp, census distance, box) 116.4, aggregate 15.9, pick 5.8, output 1.6
  (sweep 166). V3D: warp+distance+box 479, aggregate 521, coarse 99, pick 38. The A76 numbers come
  from the board entry; with the A76 at ~3x the x86 per core, V3D's cost passes are ~1.4x an A76
  core and its aggregation ~10x.
- **Cadence:** V3D needs ~1.4 s of GPU per keyframe (sweep 1.2 + update 0.16-0.24), so at most
  ~0.7 keyframes/s (one per ~170 frames at 120 fps). The CPU path does 407 + 122 ms of CPU per
  keyframe at 2 ms per 8.33 ms tick: ~2.2 s, 0.45 keyframes/s (observed 3 in 700 frames). For 1
  keyframe/s the GPU's total must be under 1 s: the aggregation 521 → ~150 ms alone does it. For 2
  keyframes/s (0.5 s), aggregate + distance (841 ms) must fall to ~150 ms, a 5.6x cut.
- **Verdict (pending the board's peaks):** the sweep's gap to the CPU is GPU execution, not stalls
  or copies. Zero copies and no stalls remove the mesh-load and cost-atlas traffic and the
  allocation spikes, which matter for the tick tail, but cannot make the V3D sweep faster than its
  passes. The GPU can still win on delivered work per second because it runs beside the core, but
  only if the node stops accepting keyframes faster than the GPU finishes them.

### Board (v3d12a, 2026-10-31)

- **V3D peaks** (`gpu_probe --mode audit`): integer ALU 10.18 G ops/s (the estimate above was 4.5x
  high); fragment bandwidth 10.5 GB/s (rgba8), 12.6 GB/s (rgba32uint).
- **A76 CPU sweep per stage**, ms per keyframe: coarse 17.1, reference 0.8, prologue 2.4, planes
  331.8, aggregate 23.4, pick 9.9, output 3.2. **V3D:** coarse 98.9, warp 106.8, distance 319.7,
  box 52.3, aggregate 521.8 (22x the A76's), pick 38.2; submit to ready 1199 ms; the vision core
  21.5 ms per keyframe against ~388 on the CPU path.
- **sums16 loses on V3D:** aggregate 521.8 → 583.3 ms, submit to ready 1199 → 1267 ms, the same
  mesh. Kept behind its flag, off.
- **Allocation:** every new allocator block costs ~0.32-0.4 ms per MiB of block (in our own trace:
  sums 23.4 MiB block 9.1 ms, a plane texture's 32 MiB block 13.0 ms, a page's 32 MiB block 10.5-12.3
  ms); a resource that fits an existing block 0.005 ms. `new_uninit`, `new_host_mapped` and
  `new_host_cached` are a dedicated allocation each, the same ~0.32 ms/MiB, under any hints. The
  Performance hints make `new` sub-allocate (0.005 ms) from 128-256 MiB blocks. `new`'s first use
  costs ~1.8 ms per 16 MiB over `new_uninit`'s; a texture's first-use clear 1.5 ms per 16 MiB.
- **Uploads:** `write_buffer` 4 MiB 10.2 ms, 16 MiB 18.0 ms (77.8 under Performance), against
  `write_mapped` 0.67 and 2.76 ms. Our per-call uploads are small (largest: a family's grids,
  1.5 MB, 0.8 ms of CPU each).
- **Readback, 16 MiB:** staging 13.0 ms, host-mapped 10.2, host-cached 12.1 (32 MiB: 30.5 / 21.9 /
  20.4): ~1.6 GB/s whichever; v3dv's cached memory does not beat mapped here.
- **Live A/B** (CPU / GPU): submitted 3 / 5, processed 2 / 2, depth delivered 2 / 2, latency 294 /
  276 ticks, p99 3.13 / 6.85 ms, over 8.33 ms 2 / 5, max 8.6 / 20.6 ms, late frames 0 / 13; flush
  0.68 / 4.28 s (4.00 s waiting on the GPU, 3354 ms of sweep for 3 queued). The GPU's ticks over
  8.6 ms are all allocations: the warm-up's level buffers (frames 27-34, 7-20 ms) and volume pages
  and the scratch growth inside updates (frames 283-284, 12-14 ms).
- **Verdict:** V3D's ALU cannot beat the A76 at any stage, so the GPU's value on the Raze is the
  offload (21 ms of vision core per keyframe instead of ~388). The gate becomes an offload gate:
  the same depth and mesh delivered in the live frames, depth latency ≤ the CPU's, tick p99, max and
  count over 8.33 ms ≤ the CPU's.

## Round 10: setup, zero creations after it, the mesh load, the spacing

- **Setup** (`EIDOS_GPU_SETUP`, on; `=0` keeps the piece-per-idle-tick warm-up): the node's first
  GPU tick builds everything: the sweep's pipelines, buffers and textures for both levels (grids
  sized for two views and kept for one, band rects at their most, the camera uniform), the volume's
  pages for the map's whole block budget (`MAX_BLOCKS` 49152: 48 pages, `EIDOS_GPU_POOL_BLOCKS`
  overrides), the update's scratch at 8192 visits, and the blank update. The bench starts its
  real-time schedule after that tick (`setup_tick_ms`), as a camera starts streaming once the graph
  is up; `live` begins at the second frame.
  - **Zero creations after the setup**, tested: `tests/gpu_steady_state.rs` (RADV and lavapipe)
    asserts no Eidos-side buffer or texture is made after the setup over 240 frames and a drain. The
    node bench's `audit.gpu_creates_after_warm` is 0 on RADV over 700 frames (was 134). wgpu's own
    per-encode heap allocations are not counted.
  - x86 RADV: setup tick 155 ms (82 ms of it the 47 pages).
- **Spacing** (`gpu_spacing`, on for the GPU backend; `EIDOS_GPU_SPACING=0` off): keyframes no
  closer than the GPU's own frames per keyframe (sweep submit to ready plus the update).
- **Mesh load:** pieces sized by their cost on arrival to ~1 ms of the vision core
  (`EIDOS_DENSE_LOAD_PIECE=fixed` keeps 64 blocks), the copy into the CPU volume a slice conversion
  rather than a word at a time; while a piece is in flight the next keyframe's sweep and fill run
  (`EIDOS_DENSE_LOAD_OVERLAP=0` makes them wait as before); its integration waits for the mesh.
- **Bench:** frames from a pool (no `FrameFixture` built per frame); `vision_core_ms_per_keyframe`.
- **One keyframe waiting at most** on the GPU (with the spacing): the queue never builds.
- **The fill in bounded steps** (`PlaneFill`, both backends): a region's flood fill (16384 pixels a
  unit), its band of border depths (2048 region pixels), its RANSAC rounds (200k inlier tests), its
  plane, and one neighbour's photometric check a unit, where a whole region was one unit (7-12 ms
  ticks on x86 and the board, on the CPU path too). The same output: CPU replay, 120 frames,
  identical mesh (md5) and filled counts per keyframe.
- **x86 throttled A/B** (RADV, `EIDOS_GPU_THROTTLE=500`, 700 frames real time, live frames; CPU /
  GPU): keyframes submitted 2 / 9, processed 2 / 7, depth delivered 1 / 2, mesh 1 / 3, depth latency
  p50 413 / 166 ticks, tick p99 6.62 / 5.12 ms, max 12.97 / 8.18, over 8.33 ms 2 / 0, over 6 ms 14 /
  4, late frames 0 / 0; vision core per keyframe 625 / 94 ms; setup tick 0.3 / 31.8 ms; GPU
  creations after the setup 0. (The CPU run varies with its keyframe choice: the run before gave
  p99 4.38, max 7.98, latency 222.) The offload gate holds on x86; the board decides (v3d13b).

### Board (v3d13b, 700 frames) and round 10b

- **v3d13b** (CPU / GPU, two runs each): p99 3.00-3.06 / 3.29-3.44 ms, max 8.55-8.93 / 7.93-8.63,
  over 8.33 ms 2 / 0-1, latency 315 / 254 ticks, vision core per keyframe 582-632 / 152-154 ms,
  creations after the setup 0 (round-9 behaviour: 90), setup 209-217 ms, flush 2.1-2.3 s (round-9
  behaviour 6.7 s); depth delivered in the live frames 2 / 1.
- **v3d14, the whole recording** (2042 frames, real time, from the board's eMMC; CPU / GPU, two
  runs): depth delivered 6 / 5 (0.35 / 0.29 per s), mesh 5-6 / 6-7, latency p50 377-387 / 324-328
  ticks, p99 2.96-3.09 / 3.49-3.75 ms, max 8.47-8.52 / 8.84-9.05, over 4 ms 3-5 / 17-18, over 8.33
  ms 1 / 3, vision core per keyframe 677-726 / 170-179 ms, flush 1.4-1.75 / 2.6-3.1 s, setup 217-256
  ms. The gate fails on delivered depth and the tail. The GPU's ticks over 4 ms: the update's
  encode (3.1-4.0 ms, one unit), the mesh emit ticks (5.8-9.0 ms outside the timed stages),
  mesh-load steps (3.5-5.4 ms), one fill step (6.3 ms, also on the CPU path).
- **Round 10b** (every change behind a flag; the same output where noted):
  - the update's pages encoded a page a poll, then submitted a page a poll
    (`EIDOS_GPU_SPLIT_SUBMIT=0`: one step); carving 128 blocks a unit (was 1024: the 4-5 ms walk
    steps, on both paths; the same mesh);
  - the update's inputs (image, greys, visits, bounds, read lists) and the sweep's grids written in
    place in host-mapped memory (`EIDOS_GPU_MAPPED_UPLOADS=0`); on v3dv `write_buffer` was 6x
    slower than `write_mapped`;
  - the mesh load's reads packed into Daedalus 602b14b's host-cached memory and read in place
    (`EIDOS_GPU_MAPPED_READS=0`: staging; 16 MiB 3.6 against 13.1 ms on the CM5), pieces sized by
    the whole step including the next piece's packing, to 0.8 ms, at most doubling, up to 1024
    blocks;
  - the emitted mesh packed into presized buffers (the per-word packing was the emit ticks' likely
    cost on the A76; the same bytes, digest test);
  - hidden growth found and removed: the read lists and the fallback gather buffer grew through
    `ensure_size`, which the audit did not count; both are made at their most at warm-up, and the
    audit counts grown buffers;
  - `EIDOS_GPU_SPACING_TIME=0` keeps the one-keyframe queue but spaces keyframes at the CPU's rate
    (for the delivered-depth question).
- **Frame import** (`gpu-dmabuf` feature, `EIDOS_GPU_FRAME_IMPORT=1`, off; written, untested on
  board): on a keyframe's own tick its camera frame is imported from its dmabuf
  (`GpuFrameImports`), halved twice on the GPU with the CPU's rounding into the sweep's reference,
  and copied into the reference texture at its submission; the lease is released once the halving
  is done (a tick later). The copy path stays for everything else.
  - **Ceiling: about 0.2 ms per keyframe** on the CM5 (the reference's upload, 36 grey uploads of
    1.22 MB took 1.23 ms over 6 keyframes in v3d12a). The CPU still halves every frame (the kept
    window, keyframe selection, the volume's greys), so nothing more is to be had here.
  - x86: `dense_map_node_bench --dmabuf 1` feeds frames from `/dev/dma_heap/system`;
    `EIDOS_GPU_FRAME_IMPORT_CHECK=1` compares each imported reference with the CPU's half: 0 of
    64000 pixels differ on RADV (4 keyframes) and lavapipe; no creation after the setup.
    (2026-11-02: the variable is gone; the test hook `DenseMapper::check_frame_imports` and
    `eidos-benches/tests/gpu_frame_import.rs` make the same check in the GPU lane.)

### Board (v3d15, v3d16)

- **Gate reading corrected:** depth outputs are capped by `depth_hz` (0.5 by default), so the gate judges keyframes processed and mesh delivered in the live frames; the bench's `live.depth_hz_cap` says so next to the count.
- **v3d15, whole recording** (CPU / GPU): keyframes processed 6 / 7, mesh 5-6 / 6, latency p50 377-401 / 348-376 ticks, p99 2.88-2.91 / 3.02-3.30 ms, max 3.84-3.98 / 7.33-7.97, over 4 ms 0 / 7-11, vision core per keyframe 670-683 / 171-175 ms. At the CPU's spacing (one queued): 7 keyframes, latency p50 478: worse, the GPU's spacing stays.
- **v3d16, whole recording, input read ahead** (CPU / GPU): keyframes 5 / 7, mesh 5 / 6, latency p50 403-445 / 359-373, p99 2.82-2.89 / 3.13-3.24, max 3.42-3.81 / 5.15-7.71, over 4 ms 0 / 4-9, over 8.33 ms 0 / 0, vision core 696-728 / 172-178 ms, flush 0.9-1.1 / 3.7-4.1 s. 700 frames: p99 2.71 / 2.61-2.66, max 2.94-3.91 / 3.22-3.26, over 4 ms 0 / 0. The emit ticks went with the voxel drop spread over pushes (a step 1.03-1.35 ms); what is left on the whole run is mesh-load steps of 2-7 ms late in it.
- **Mesh-load spikes:** pieces were sized in bytes, but a seam's few voxels make a whole block's four pages in the CPU volume, so past the blocks a piece of the same bytes is far more work. Pieces are now in entries (blocks or seams), with the whole step's time setting the next size; the host-cached buffer's pages are faulted in at warm-up. Each step prints `mesh load step: N entries, B bytes` in the trace.
- **Frame import settled (v3d16, 700 frames, no check):** `i_on` against `i_off`: vision core 150.6-155.3 / 153.8-154.2 ms, p99 2.64-2.74 / 2.65-2.68, max 3.11-3.78 / 3.00-3.48; dmabuf frames against raw 152.7-154.9 ms. The earlier 268 ms was the blocking check. The import is now on for every frame in a dmabuf (no flag, never waits on the frame's fence); other frames take the copy path. `gpu` includes Daedalus's `gpu-dmabuf`.

## Auto: measured, not tabled

`ComputeBackend::Auto` is the default (`Cpu`, `Gpu` stay as overrides). No `gpu` feature, no engine device or a software adapter: the CPU. Otherwise `gpu::probe` measures, once per device: a 24-plane sweep of the first frame at sweep size on both backends (the planes a pixel searches in a coarse-to-fine sweep), the fill, and an update on a scattered depth scaled to 4000 visits, walk and GPU and CPU. The rule: `t_cpu` = sweep + fill + integrate on the CPU; `t_gpu` = sweep + update on the GPU; `v_gpu` = the GPU path's vision core; share = budget / 8.33 ms; the GPU if `v_gpu < t_cpu` and `min(1/t_gpu, share/v_gpu) >= 0.9 * share/t_cpu`. Mesh costs are left out (about the same on both paths). The inputs print once and are in `status.backend_detail`. It does not see the tick tail: a consumer needing that proven leaves the engine's GPU off until its A/B passes.

- **Variants:** greedy from the device class: the other form, the other aggregation, 16 planes a cell, each kept if its submit-to-ready is shorter (wall time of a blocking wait, not timestamps, so a device without timestamp queries is measured the same way).
- **Stored** next to the pipeline cache, keyed by adapter, driver and a hash of the kernels (see the probe split below).
- **Fallback:** three keyframes in a row whose measured GPU times no longer satisfy the rule send the sweep to the CPU at once (`BackendStatus::CpuFallback`) and the volume at the next freeze.
- A variant's second sweep is timed (the first builds its kernels: a cold compile counted as 4.8 s of "GPU" and picked the wrong backend), and the winner's shortest of three is kept (a run beside another GPU job read 971 ms against 11 ms).
- x86 (RADV, a box at load 60, warm pipeline cache): t_cpu 290 ms, t_gpu 11, v_gpu 27: the GPU; setup tick 3.5 s. Cold pipeline cache at that load: setup 55 s. lavapipe: the CPU (software adapter). The prediction against the board is next (`--backend auto`).

### Board (v3d17) and round 10f

- **v3d17, whole recording** (CPU / GPU): keyframes 6 / 7, mesh 5-6 / 6, latency p50 346-384 / 366-408 ticks, p99 2.88-2.96 / 2.92-3.01 ms, max 3.51-3.75 / 4.45-6.36, over 4 ms 0 / 3, over 8.33 ms 0 / 0, vision core 704-708 / 179-186 ms.
- **The probe on the Raze** (700 frames, three starts, repeats within about 1%): t_cpu 559-566 ms (sweep 379-387, fill 22, integrate 158), t_gpu 1354 (sweep 1204.5, update 150), v_gpu 42.2, rate 0.43 against 0.74 keyframes/s: the GPU, Fragment Lines pack 4. The measured vision core per keyframe is 155-186 ms: v_gpu leaves out the mesh and per-tick overhead, about 4x under; the comparison holds (t_cpu is short by the same mesh and overhead: 705 measured). Setup 27.5 s on every start, cold or warm: executing every variant's sweeps, not compiling.
- **The probe split:** `probe` on the setup tick measures one variant (the stored one, else the class's); `choose_variant` (`gpu_probe --mode dense-variants --cache DIR`) compares them once per device off the real-time path and stores the winner. Results live beside the pipeline cache file (Daedalus's `pipeline_cache_path_for`: `.eidos-backends`, `.eidos-variants`), with the driver in the key, so a warm start skips the measurement. Repeats more than 1.5x apart are not stored and say so in `backend_detail`; a stored CPU pick lasts a week.
- **The fallback is tested:** a measurement no GPU can hold falls back on the third keyframe, keyframes go on, the volume leaves the GPU at the next freeze (`tests/dense_map.rs`).
- **The mesh load's packing on its own tick:** about a millisecond whatever the size on the CM5, so counting it shrank the pieces to 6 entries; pieces are now sized by the arrival's cost alone, 16 entries at least.
- **Block tables reserved at setup and after a freeze** (`TsdfVolume::reserve_blocks`): the walk's 2.5-6 ms steps on the GPU path are the likely map and table doublings. On the CPU path the board's integrate and fill units top out at 0.4-0.6 ms, so these are GPU-path costs.
- **The voxel drop:** 512 blocks a push (2048 cost 1.03-1.35 ms, untimed, on top of whatever else the tick did).
- **A warm start costs no probe:** a start that finds its probe stored runs no sweep (`tests/dense_map.rs` counts the probe's sweeps across two starts) and takes the variant `choose_variant` stored since. Before Daedalus 66698df the node never found the installed pipeline cache: Daedalus keyed it by the `wgpu::Device` handle's address, which the node's clone did not share, so neither its own pipelines used the cache nor did the probe store anything (v3d17's 27.5 s on every start). Daedalus now keys by the backend device, which clones share. `backend_detail` ends in `, stored` for a stored probe.

## Flags and variants removed (2026-11-02)

Settled by board runs already logged above; the v3d18 binary (dev 43599d6f) still has them all. Last commit with each: 6979bc25. The depth and mesh are unchanged (x86 RADV, `dense_map_replay` on the first recording chunk, fragment form, lines and lanes: identical `.ply` before and after).

- **Packed i16 sums** (`EIDOS_GPU_SUMS16=1`, `GpuSweep::set_sums16`, cell `gpu-fragment-lines-sums16`): deleted. V3D aggregate 522 → 583 ms, RADV 29.1 → 30.6 ms (round 10).
- **The blank warm-up sweep** (`EIDOS_GPU_WARM_DRY=1`, off since round 7): deleted. On the CM5 it cost a keyframe or two and fixed nothing (round 6b).
- **The one-pass box:** the flag `EIDOS_GPU_BOX=full` is gone (CM5 77 ms against the separable box's 52, round 9). The kernel stays as the path for row sums that do not fit a byte (census or cost radii larger than the dense node's); `set_box_kernel` (hidden) keeps it in the conformance cell `gpu-fragment-fullbox`.
- **`EIDOS_GPU_PACK=16`:** gone; 4 or 16 planes a cell is the probe's choice (`with_variant`), as are the form and the aggregation.
- **Defaults kept, flags gone:** `EIDOS_GPU_SPACING` and `EIDOS_GPU_SPACING_TIME` (the GPU's own spacing; v3d15 at the CPU's spacing: latency p50 478 against 348-376), `EIDOS_GPU_WARM_TOUCH` (round 7) and `EIDOS_GPU_WARM_DRY_TSDF` (the blank update on an idle tick).
- **Still there until the v3d18 run reads the tails:** `SETUP`, `POOL_BLOCKS`, `SPLIT_SUBMIT`, `DENSE_LOAD_PIECE`, `DENSE_LOAD_OVERLAP`, `MAPPED_UPLOADS`, `MAPPED_READS`.

## Board (v3d18) and round 11: the mesh load ahead of the sweep, steps bounded past the deadline

- **v3d18, whole recording** (dev 43599d6f; CPU / GPU, two runs each plus the GPU audit run): keyframes 5 / 6, mesh 5 / 5, latency p50 335-362 / 400-439 ticks, p99 2.85-2.92 / 2.86-2.89 ms, max 3.64-3.72 / 3.86-7.03, over 4 ms 0 / 0-2, vision core 726-737 / 182-187 ms. **700 frames:** keyframes 2 / 2, mesh 1 / 1, latency 333-344 / 268-269, max 3.30-3.37 / 2.88-4.84. Auto: cold start 7.26 s (measured, the GPU), warm starts 229-230 ms with the stored probe, the same pick.
- **The tails, from the tick CSVs and the audit trace:**
  - 7.03 ms (f_gpu1, frame 1029) and 4.84 ms (s_gpu2, frame 177): 5.0 and 4.0 ms outside every timed stage, with the bench's own between-tick time at 1.35 and 0.74 ms (0.3 usual). Not a unit of the node; most likely the core taken away. The CPU runs show the same sign once (f_cpu2 frame 1146: outside 1.8 ms).
  - 3.86-4.34 ms mesh ticks (f_gpu1 1684, f_gpu2 1709, audit 1713): a mesh step started with little budget left. Load steps are 1.02-1.39 ms (124 of them in the audit run, about 190 entries and 0.8 MB each), the extraction's assemble 1.31-2.30 ms, and the extraction's begin ran untimed between the load's last step and the first extract step (f_gpu1 1684: 1.8 ms not in any stage).
- **Latency (420 against 348 ticks):** the mesh job starts as a keyframe finishes; its load packs and reads 20 or so pieces of about 0.8 MB, one a tick. The next keyframe's sweep reaches the GPU's queue a few ticks later, so every later piece waits behind the 1.2 s sweep (`mesh_pending` with no mesh work for 120-150 ticks), and after the sweep and fill the keyframe's integration waits for that mesh (1008 of 1565 mesh-pending ticks on x86 throttled, f_gpu1 on the board alike: 45-73 ticks a keyframe).
- **Round 11:**
  - The load reads in as few GPU reads as fit the packed reads' buffer (`GATHER_MAX_BLOCKS` 1024 → 4096 blocks, 16 MiB host-cached, made at setup): a whole load in one read as a rule, packed and copied before the next sweep is submitted. The read stays in the host-cached buffer (`Readback::start_mapped_in_place`, `read_range`) and each step copies only its piece out and writes it into the CPU volume (pieces sized by their cost as before, at most 1024 entries).
  - A step that would end more than 1 ms past the tick's deadline, by its kind's last time, waits for the next tick (`Deadline::admits_not`, `OVERRUN`): mesh stages and keyframe stages. CPU units are under 1 ms, so the CPU path runs as before.
  - The extraction's begin is its own timed mesh step (`MeshStage::Begin`), and the voxel drop's step counts as mesh time.
  - x86 RADV, `dense_map_replay` whole keyframes: the same `.ply` as before. x86 throttled (`EIDOS_GPU_THROTTLE=500`, whole recording, a box at load 80-100, so tick times are not meaningful): latency p50 373-381 → 156-307 ticks, keyframes 6 → 7, mesh 5 → 6-7, ticks where the integration waits on the mesh 1008-1061 → 0-679.
  - CM5: v3d19 (`$S/cm5-pending.md`).
