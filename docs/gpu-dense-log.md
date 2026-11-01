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
- **CM5:** pending.

## Round 10: packed i16 sums in the line aggregation

- **Change:** with the line aggregation, the aggregated costs are kept two labels a word as i16
  (`EIDOS_GPU_SUMS16=1`; exact while 4(p2 + 255) < 32768, the dense node's p2 being 240). Each
  word is read and written once for its two labels, halving the sums' traffic. The pick is built
  from the same specialised module. The lanes kernel keeps i32, since its invocations write
  neighbouring labels concurrently.
- **x86:** the same depth and a byte-identical mesh (300 frames); conformance cell
  `gpu-fragment-lines-sums16`. Aggregate 29.1 → 30.6 ms with lines on RADV, where the kernel is
  bound by latency, not traffic.
- **CM5:** pending; the aggregation is the largest V3D stage (~490 ms) and nearly fixed across
  radii.
