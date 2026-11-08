# TODO

Audited on 2026-11-01 against dev 59ac6bd2 and the result files of the latest board runs; updated 2026-11-02 against dev e0f63e3a and 2026-11-03 against dev 3a09181c; cleared 2026-11-06 against dev 89f8c99b for the architecture leap (every open item landed, owned by a lane, done, parked or dropped).

**Reopened 2026-11-06.** The user reopened Eidos and gave the GO for the [architecture leap](#architecture-leap-go-2026-11-06). Items owned by a running lane say so; the lanes are listed under [Running lanes](#running-lanes).

- **Releases:** the user alone decides when and what blocks one. Nothing here is a release plan. Versions stay on the dev scheme (`1.0.1-dev`).
- **Boards:** board work gets tested on boards before anything ships, unless the user says otherwise. **Written, untested on board** means the code exists and has passed only under qemu or on another machine.
- **Timings** are from the CM5 (one A76 core, 1280x800, 8.33 ms a frame at 120 fps) unless stated. x86 figures are labelled.
- **`$S`** is the session directory, `/mnt/nvme-wd/eidos-session`. It is not in the repository. The mapper gate is `$S/seeds/gate10.py`.
- **CM5 runs** need no approval; hold `/run/lock/raze-gpu.lock` for every timed run, so the CM5 is not a blocker. Other boards are marked **[board: name]**.
- **Board cautions:** Raze #2 rebooted uncleanly on 2026-11-02 about a minute into a recording copy through the jump host (cause unknown, its pstore holds a kernel trace): copy recordings in pieces and stop if it happens again. Styx dropped its `pisp_be` patch, so a PiSP job costs about 120 µs to set up and region passes run one job at a time; a plan or figure that relies on cheaper jobs or batched regions needs redoing.

## Running lanes

Owners of the open work, 2026-11-06. An item owned by a lane names it as **[lane: name]**.

- **NAPA:** the standing chase to beat NAPA on `benches/napa-compare` (`docs/napa-comparison.md`, Rounds). Three lanes: speed/pickup (tracker schedule, quad pyramid), recall/mapper (fixed G follow-ups, keyframe links in the tag refit, the `placement_step` replay default, the small-cell point read) and corners (C10, refine skip, decode early-out, candidate cap, SIMD contour).
- **resident/ISP:** the `ResidentLuma` copy policy, a tagged PiSP recording on Raze #1.
- **pin+graph:** the joint Daedalus 04d747d / Styx / Lemnos 80d5d1e pin, the CM5 tag A/B, dense stage speed.
- **live_map alloc:** zero steady allocations, keyframe admission on revisit, the new-corners cell search, LK.
- **coverage:** the RVV, NEON32 and GPU gaps, the `daedalus-accel` pin bump.

## Former local branches (closed 2026-11-06)

Every old local branch is landed or archived under a pushed `archive/<branch>-2026-11-06` tag (`/` in the name becomes `-`). Two pieces of archived work are still open:
- `archive/wip-gpu-2026-11-02-2026-11-06` (fe87630c): `SgmKernel::LinePairs` (left+right, then down+up, sums in two halves) and `LineQuads` (all four paths in one dispatch, sums in four quarters), and the probe tries every kernel. It builds, and eidos-daedalus's `--features gpu` tests pass on its old base (3a09181c), but it has no conformance cells and no measurement, and dense_map_replay doesn't know the kernels. [lane: coverage]
- `archive/wip-mask-slim-2026-11-06` (a38f994a, on a 3-week-old base): deletes eidos-mask's unused experiments (`mask_candidates`, `run_complement`, `signedoff_dim_mask`, `run_morphology`, `byte_run_components` and nine more modules, about 25k lines) and their benches (`mask_candidate_suite`, `signedoff_mask_dump_all78`). These modules are still on dev and have had armv7 work since, so the slimming has to be redone fresh: check each module's callers on dev, then delete. Rule: no modes, no junk.

## Alpha (Raze)

The next release is an alpha for the Raze hardware only (CM5, OV9782), set by the user on 2026-11-02. These items come first. Other boards follow right after it and stay under Open. Cleared 2026-11-06: `ComputeBackend::Auto` and the lone-tag pose ambiguity moved to Done; the API dedup moved to the [architecture leap](#architecture-leap-go-2026-11-06).

- **Tags + live_map + dense at 120 fps on one core** [lane: pin+graph, live_map alloc]
  - What: the whole vision graph on one A76 core, every frame.
  - Why: the product runs 1280x800 at 120 fps with all of it on one core.
  - Now, whole graph (89f8c99b, `whole_graph_bench`, the deployed `tracked_detector_graph` at default configs, one tick per frame, CPU 3, recording at 120 fps): p50 / p99 / max 11.5 / 29.9 / 36-38 ms on Raze #1 (dev.934) and 11.1 / 29.5 / 35-36 ms on Raze #2 (dev.936), against 8.33 ms; 1976-1989 of 2042 frames over. The p99 drivers are the GFTT refill (17.7 ms), LK forward and backward (about 6.6 ms in the tail) and the dense slice (2 ms). Tables in `docs/napa-comparison.md`, Rounds. The live_map alloc lane owns the refill and LK, pin+graph the dense stage and the board runs.
  - Each part measured alone, before the whole-graph bench:

    | Part | p50 | p90 | p99 | Max | Measured at |
    |---|---|---|---|---|---|
    | Tags, tracked (2.4 GHz, 600 frames) | 0.43 ms | | 0.93 ms | | Tag comparison, 7d7ca24f recording |
    | live_map, a600 | 8.07-8.09 ms | 14.76-14.79 ms | 24.13-24.19 ms | 33.1 ms | a1a62140 |
    | Dense node, CPU, per tick, whole recording | 2.39-2.41 ms | | 2.88-2.96 ms | 3.51-3.75 ms | b2f7dca9 (v3d17) |

    The live_map p99 is one frame away from 26.6-26.7 ms: on 600 frames ranks 594 and 595 are 2.6 ms apart. The 14.9 and 26.7 ms published earlier for a1a62140 read the sorted frames at `int(q * n)`, one rank high, and p99 26.4 to 26.7 looked like a regression only on that reading. The CHANGELOG entry now quotes the raw figures. The rest are in the percentile sweep under Done.

    live_map alone, CM5 at e0f63e3a (live_map_replay, whole 2042-frame recording, one core, 3 rounds): p50 8.52, p90 16.9, p99 27.1, max 33.2 ms; 1075 of 2042 frames over 8.33 ms, 212 over 16.67 ms. Where the time goes, all 3 rounds pooled (`$S/ram2/spd/rank.py` on `$S/cm5-kit-2026-11-02/results/b_live_ab/replay_tip_r*.json`; `window BA` includes `BA graph` and `BA solve`):

    | Stage | Mean a frame | Mean, frames over 8.33 ms | Mean, frames over 16.67 ms | p50 / p99 when run | Max | Largest stage in frames over 16.67 ms |
    |---|---|---|---|---|---|---|
    | new corners | 1.99 ms | 3.71 | 11.50 | - / 17.70 | 19.75 | 576 of 636 |
    | LK forward | 1.80 | 2.08 | 2.80 | 1.46 / 5.02 | 8.14 | 4 |
    | pose solve | 1.62 | 1.61 | 1.26 | 1.68 / 3.23 | 4.37 | 0 |
    | LK backward | 1.52 | 1.73 | 2.07 | 1.25 / 3.53 | 7.00 | 0 |
    | window BA | 0.67 | 1.25 | 1.33 | 3.52 / 6.91 | 15.34 | 26 |
    | map track | 0.59 | 0.51 | 0.31 | 0.75 / 1.23 | 1.59 | 0 |
    | frame+level | 0.58 | 0.59 | 0.59 | 0.56 / 0.94 | 3.10 | 0 |
    | tag detect | 0.53 | 0.55 | 0.59 | 0.50 / 1.00 | 1.62 | 0 |
    | LK scouts | 0.47 | 0.47 | 0.38 | 0.53 / 0.68 | 1.44 | 0 |
    | map update | 0.41 | 0.43 | 0.35 | 0.49 / 0.75 | 1.55 | 0 |
    | map optimize | 0.06 | 0.12 | 0.46 | 5.58 / 11.25 | 11.25 | 30 |
    | point budget / point free | 0.01 | | | 0.02 / 0.16, 0.09 / 0.18 | 0.26, 0.19 | 0 |

    The front end (good-features refill, then LK) sets the frames over 16.67 ms; the back end's every-frame cost is the pose solve, map track and map update (about 2.6 ms), and its spikes are the window solve and the map optimize. The `stage-trace` feature splits `pose solve` and `window BA` for the next board profile. On x86 a perf profile also puts 10.8% of the replay's time in memcpy (the replay's pyramid build and frame reader) and 4.2% in memset (zero-filling buffers leased from the frame pool), both front end or bench.
  - Done when: an interleaved CM5 run of the whole graph at 1280x800 holds a per-frame p99 of at most 8.33 ms on the vision core, and the mapper gate holds.
  - Blocked by: nothing.

- **Faster dense planes stage (CPU)** [lane: pin+graph]
  - What: the sweep's plane stage, with byte-identical output.
  - Why: it is the largest part of a CPU keyframe, and CPU dense is what limits the keyframe rate.
  - Now: planes are 68-69% of the real-time step time on the whole recording, about 2.43 s of 3.5 s, then TSDF update 14-15% and aggregate 4% (`$S/gpu/boardrun/cpusteps`). A 150-frame callgrind profile is in `$S/cpufill`. Nothing on dev yet. The NEON interior warp (`archive/arm-planes-2026-11-06`, e5075422) lost on the board: CM5 dev.934, CPU 3, 150 frames (18 keyframes) at the node defaults, 3 alternating rounds, median planes per keyframe 341 ms base against 344 ms, sweep 410 against 415 ms, depth byte-identical. Its 3x fewer instructions per interior sample (micro bench) don't show, so the interior bilinear warp is not what bounds the planes stage.
  - Done when: fewer instructions on the planes stage (`perf stat -e instructions:u`), the depth output byte-identical, and a CM5 run showing the lower vision core per keyframe.
  - Blocked by: nothing.

- **Dense keyframe rate at 3 to 4 times the CPU rate** [lane: pin+graph]
  - What: more keyframes reach depth and mesh in the same recording, at 96-plane quality for 48-plane cost.
  - Why: depth has to be much faster and more frequent (user, 2026-10-24).
  - Now, whole recording of 2040 frames in real time: CPU 6 keyframes processed, GPU 7, so 1.17x. That is 0.35 and 0.41 keyframes a second. The CPU spends 704-708 ms of vision core per keyframe. The probe puts the GPU's ceiling at 0.74 keyframes a second (1354 ms a keyframe).
  - Correction: the earlier "6 against 3, 2x" counted keyframes accepted, not delivered. Depth outputs can't be the measure either: `DenseConfig::depth_hz` caps them at 0.5 a second.
  - Done when: on the whole recording, keyframes processed and mesh delivered reach at least 3x the CPU's 6 (18), with the dense quality gate holding.
  - Blocked by: nothing. The two levers are the planes stage above and the V3D sweep, which is 1204 ms of the GPU's 1354 ms.

- **Point budget: worst tick**: written, untested on board **[board: CM5]**
  - What: the bound on the map point budget's per-tick cost.
  - Why: a slow tick costs the frame budget.
  - Now, x86, pinned, minimum of 4 runs per tick (a single run's max, 5-7 ms, is preemption): point budget p50 0.063, p99 0.271, max 0.638 ms; 51 ticks over the 0.3 ms target, all of them ticks that freed; the free alone (101 calls) p50 0.137, max 0.279 ms; the budget without its free at most 0.359 ms (one tick over 0.3). Split: d2323830 moves the free to the next frame's map work, off the keyframe tick that runs the window solve (same output). CM5 at e0f63e3a, before the split: point budget max 0.26 ms, point free max 0.19 ms.
  - Done when: a CM5 run at d2323830 or later gives the `max per tick` of both against the base (entry in `$S/cm5-pending.md`).
  - Blocked by: nothing for code (d2323830 is on dev); the timing step waits on a CM5 run.

- **GPU dense on V3D: the offload gate**: round 11 written, untested on board **[board: CM5 V3D]**
  - What: GPU dense as an offload on the CM5. V3D loses every sweep stage to one A76 core, so the gain is vision core freed, not speed.
  - Why: 170-186 ms of vision core a keyframe instead of about 700 ms.
  - On dev: M0 to M2 and rounds 1 to 10f (46d61906 to 43599d6f).
  - Now, v3d18 (dev 43599d6f, real frames, warm pipeline cache; 2026-11-02, `$S/cm5-kit-2026-11-02/results/a_v3d18`):

    | | Whole recording, CPU (2 runs) | Whole recording, GPU (2 runs + audit) | 700 frames, CPU (2) | 700 frames, GPU (2) |
    |---|---|---|---|---|
    | Keyframes processed | 5 | 6 | 2 | 2 |
    | Mesh delivered | 5 | 5 | 1 | 1 |
    | Depth latency p50, ticks | 335-362 | **400-439** | 333-344 | 268-269 |
    | Tick p99 | 2.85-2.92 ms | 2.86-2.89 ms | 2.84-2.90 ms | 2.55-2.67 ms |
    | Tick max | 3.64-3.72 ms | **3.86-7.03 ms** | 3.30-3.37 ms | 2.88-**4.84** ms |
    | Ticks over 4 ms | 0 | **0-2** | 0 | 0-**2** |
    | Ticks over 8.33 ms | 0 | 0 | 0 | 0 |
    | Vision core per keyframe | 726-737 ms | 182-187 ms | 557-568 ms | 159-166 ms |

    Against v3d17: the integrate and fill tails are gone, and mesh on 700 frames is level with the CPU (1 and 1). Still failing: latency on the whole recording (the mesh load's GPU pieces queue behind the next keyframe's sweep, then the integration waits for the mesh), and the tick max. The over-4 ms ticks: two (7.03, 4.84 ms) whose time is outside every timed stage, with the bench's own outside time 2 to 4 times its usual, and mesh ticks of 3.4-3.65 ms whose steps start with little budget left (load steps 1.0-1.4 ms, the extraction's assemble 1.3-2.3 ms; the CPU path's mesh tick max is 3.38 ms).
    - v3d17 (b2f7dca9), for the record: keyframes 6 / 7, mesh 5-6 / 6, latency 346-384 / 377-408, tick max 3.51-3.75 / 4.45-6.36 ms, over 4 ms 0 / 3 (whole recording, CPU / GPU); mesh on 700 frames 2 / 1.
  - Done when, on real frames: keyframes processed and mesh delivered at or above the CPU, depth latency at or below it, tick p99, max, over 8.33 ms and over 4 ms at or below it, and the vision core saved reported. The application then turns it on for the CM5.
  - Next: round 11 (the mesh load read before the next sweep; steps over 1 ms past the deadline wait a tick) is on dev, measured on x86 only (throttled whole recording: latency 373-381 → 156-307 ticks, mesh 5 → 6-7); `docs/gpu-dense-log.md`. The v3d19 run compares it with v3d18 and the CPU, every arm twice pinned to core 3 and once unpinned, to tell preemption from the node's own work.
  - Blocked by: nothing for code; the v3d19 run (`$S/cm5-pending.md`) is the timing step.

- **Mapper robustness to tag-placement timing** [lane: NAPA recall/mapper]
  - What: a narrower spread across noise seeds.
  - Why: sub-0.1 px corner changes swing the mapper's output.
  - Now, 20 seeds at ec721356 (FP1), median and second-worst:

    | Run | Posed | Error, cm |
    |---|---|---|
    | all | 1979, 1979 | 1.782, 1.828 |
    | off400 | 1769, 1769 | 2.847, 3.15 |
    | off1200 | 1582, 1581 | 2.101, 2.308 |
    | t300 | 1250, 1250 | 6.787, 12.34 |
    | synth | 1564, 1560 | 0.682, 0.761 |

    Owned by the recall/mapper lane (the `placement_step` replay default, keyframe links in the tag refit). Small-tag point sampling is waiting on this.
  - Done when: the second-worst narrows on these runs without a worse median, and the CHANGELOG records before and after.
  - Blocked by: nothing.

- **Map save/load plus relocalize on the Raze**: written, untested on board **[board: CM5 with live OV9782 frames]**
  - What: the closed save/load (a1fa3976) and relocalization after loss (2cfe86a9, 4b5d5dc2), checked on the Raze CM5 with its OV9782 camera: save a map, restart, load, relocalize at the start and after a forced loss.
  - Why: alpha scope (Raze only). Both landed and pass on recorded input; neither has run on the Raze with live frames.
  - Now: x86 and recorded input only.
  - Done when: on the Raze, a saved map reloads and relocalizes at the start and after a forced loss, with timing per frame from `--track-log`.
  - Blocked by: nothing for code (a1fa3976, 2cfe86a9, 4b5d5dc2); the board run is the remaining step.

## Open (after the alpha: RVV, Rockchip, Mali, armv7, K230D and the rest)

### GPU backend

- **GPU flags and dead variants**: parked behind the v3d19 run **[board: CM5 V3D]**
  - What: dev read 22 `EIDOS_*` variables in the dense path. 5 stay (`TRACE`, `TRACE_MS`, `AUDIT`, `TIMELINE`, `THROTTLE`).
  - Why: no modes and no junk (user, 2026-11-01). Valid per-hardware paths stay; scaffolding and dead variants go, with their numbers logged first.
  - Now: the board-settled part is done (`docs/gpu-dense-log.md`, "Flags and variants removed"): `BOX`, `SUMS16` and the packed sums, `PACK`, `WARM_DRY` and the blank sweep, `WARM_DRY_TSDF`, `WARM_TOUCH`, `SPACING`, `SPACING_TIME`, and `FRAME_IMPORT_CHECK` (a test hook now). Output unchanged.
    - Still to remove: `SETUP`, `SPLIT_SUBMIT`, `POOL_BLOCKS`, `DENSE_LOAD_PIECE`, `DENSE_LOAD_OVERLAP`.
    - `MAPPED_UPLOADS` and `MAPPED_READS` go as flags, with the queue and staging path kept as the fallback where mapping isn't possible.
  - Done when: those flags are gone, `docs/gpu-dense-log.md` keeps their numbers and last commit, and output is unchanged.
  - Blocked by: the v3d19 board run, whose tails (mesh load, untimed ticks) decide which of these variants stays as the default, so removing them first would lose the comparison.

- **GPU coverage: every op** [lane: coverage]
  - What: a GPU kernel for every op that can run on the GPU, so the matrix's GPU column has no unexplained blanks.
  - Why: full backend coverage (user, 2026-10-30; coordinator, 2026-11-02). "Impossible" only where the hardware physically lacks something (user, 2026-10-31), so the serial-looking ops get a GPU form built and measured too, not a "not GPU-suitable" note.
  - Order: after the K230D RAM fit (Mapping). Then:
    1. Dense path: `depth_consistency`, `depth_temporal_filter`, `depth_downsample_remap`, `fill_planes`, `semidense_depth`, `tsdf_raycast`, `marching_cubes`, then `stereo_block_matching` and `stereo_sgbm`. These are the ops a GPU keyframe still runs on the CPU.
    2. Shared ground: the WGSL lane traits (`frame.vector_layer`) and the GPU bitset (`scratch.bitset_row_scan`), which the rest build on.
    3. Tracking path: the `frame` row ops (luma, downscale, window stats, median, speckle), `features` (FAST, pyramid, ORB, BRIEF, good features, corner subpix, match), `motion.sparse_lucas_kanade` and the 7 `sampling` ops. The probe decides per device whether each runs there; on V3D it is offload, not speed.
    4. Per-pixel image ops: `filter` (37), `mask` (45), `color` (29), `geometry` (24), the other `motion` ops (11), `draw` (16).
    5. The serial-looking ones: contour following and boundary linking (8, parallel boundary extraction), Douglas-Peucker, perimeter and hull (3, a workgroup per contour), seeded flood fill (2, label propagation). Built and measured like the rest.
  - Now, matrix on dev (2026-11-02): 33 of 227 ops pass on the GPU, conformance on lavapipe and radeon (V3D and Mali written, untested on board). Order items 1 and 2 are done, item 3 up to `features.good_features` and the `sampling` ops. 194 gaps: mask 47, filter 37, color 29, geometry 24, draw 16, contour 12, motion 11, sampling 7, features 3, and 8 more.
  - Next, parked behind the alpha (coordinator, 2026-11-02): `features.good_features`, the 7 `sampling` ops, and a soft-f64 WGSL helper for the ops whose CPU form sums in `f64`.
  - Done when: every GPU cell passes conformance on lavapipe and V3D, or is impossible with a physical reason.
  - Blocked by: the K230D RAM fit, by order.

- **Uncached frames on Rockchip: copy-once path** [lane: resident/ISP]: written, untested on board
  - What: `ResidentLuma` copies uncached luma (rkisp leases, `CpuAccess::Uncached`) once per frame for tracked detect, calibration and live_map.
  - Now: written, untested on board. x86: 23 us per 1280x800 copy, about 7 ns on cached frames. The split tracked stage nodes and the mask nodes still read uncached levels in place.
  - Done when: a Rockchip run times the copy and the live path on rkisp frames against in-place reads.
  - Blocked by: **[board: Rockchip]**.

- **GPU backend on Mali**: written, untested on board **[board: Rockchip]**
  - What: the GPU backend on Rockchip's Mali. A Mali device class picks the compute sweep and line aggregation.
  - Why: the Rockchip modules are targets.
  - Now: written, untested on board. No figures.
  - Done when: conformance and the dense gate pass on Mali, with CPU and GPU figures per module.
  - Blocked by: **[board: Rockchip]**, see [What the user needs to provide](#what-the-user-needs-to-provide).

### Backend coverage

- **Full backend coverage on the registry (daedalus-accel)** [lane: coverage]
  - What: every cell of the matrix passes or is impossible with a reason. A cell passes only on CI evidence.
  - Why: user rule of 2026-10-30. "Impossible" only where the hardware physically lacks the feature.
  - Now (`scripts/accel_inventory.py totals` at dev df117f75, 227 ops): kernel with test scalar 227, x86 130 (24 more without a test, 73 gaps), NEON64 158 (5, 64), NEON32 152 (5, 70), RVV 168 (0, 59), GPU 33 (194 gaps); none impossible. The last rendered matrix (5a884137, 1065 passes) predates these counts.
  - Done when: `accel-matrix render --release` passes and the marker scan is clean.
  - Blocked by: the per-backend gaps below. The `daedalus-accel` pin moved from 03cb4a8 to 5a1404c with the fixed-function mappings in 5c84c1cc; the release re-render is the coverage lane's.

- **RVV kernels: what is left** [lane: coverage]: written, untested on board **[board: K230D]**
  - What: RVV kernels for the ops without one.
  - Why: the K230D has VLEN 128 RVV.
  - Now: RVV has a tested kernel for 168 of 227 ops, 59 gaps (accel inventory at dev 6afac23e). The K230D tracking path is covered (704ca967 to 07f3c3c2): FAST, Hamming match, ORB orientation and rBRIEF, pyramid, Harris and Shi-Tomasi response, the 9 sparse LK kernels; bit-exact at VLEN 128, 256 and 512 and with V off, tracked signature 3541/3501/150 unchanged. Radius-5 adaptive mean (2dd8d44d) and `farthest_point_pair` (b43cd136) are in; nothing shipped uses radius 5. Per-frame driver work (step 3, on dev): LK driver gathers and prefetch, PnP normal equations and robust cost, guided template, response box sums and reach scan, run quad tracer neighbour codes. Measured and dropped: a lane pass for the run tracer's join overlaps (each run's `[first, last)` range of touching runs above, one lane per run, `vlse16` over the `RowRun` members): qemu retired instructions over two tracked frames at VLEN 128, base 27.45 M, codes alone 27.03 M (kept), overlaps alone 28.12 M (+0.68 M), both 27.78 M; rows hold few runs, so the per-run-above vector loop costs more than the scalar merge. Next: the remaining ops a K230D build runs per frame, most expensive first; dense and GPU-only ops after. Everything on RVV is written, untested on board.
  - Parked 2026-11-02 (below the Raze alpha). Landed before parking: the live-path gaps (168165d7: plane fill rows, half downsample and remap, marching-cubes pad) and the bitmanip columns (c092270f: Zbb kernels by riscv_hwprobe, RVV component runs, `impossible_ext` reasons; Zba twin measured +9% and deleted, `+zba` as a build flag gives -0.3%). Queue, in order:
    - The remaining RVV gaps, column by column (80 at the parking point; matrix at c092270f: pass 1148, impossible 159, untested 108, gap 1266): color.conversions 13, geometry.resample 13, mask.filters 11, frame.row_kernels 8, contour.tracing 7, draw.overlays 6, depth.filters 5 (consistency, temporal, semidense, stereo BM and SGBM), mask.ops 3, motion.pixels 3, filter.adjustments 2 (CLAHE), filter.blur 2 (median radius 2, speckles), sampling.grid 2, and one each: corner_subpix, connected_components (next: RVV `first_nonzero_u8`/`last_nonzero_u8` in eidos-frame, which also serve skeletonize and fill_holes), threshold_hysteresis, dense_block_matching, tsdf_raycast.
    - The Zba cells (filter.blur, depth.sweep, reconstruction.tsdf): open; a kernel only if one beats the compiler's `+zba` build.
    - K230D pipeline leftovers: the mapper's linearize (needs batched lanes) and `accumulate_parts`/`add_jtj`. Otsu and `decode_packed_key` stay scalar.
    - Re-profile after them (`rvv_split.py`, x86 scalar build, 300 frames): at the parking point 68.77 M a frame, 76.7% in files with RVV kernels, 13.8% unclaimed (`core/src/buffer/meta.rs` 3.12 M, the lens and camera models 1.68 and 0.90 M, `mapping/src/mapper.rs` 0.77 M).
  - Done when: each kernel is bit-exact against scalar under qemu at VLEN 128, 256 and 512, with V on and off, the tracked signature is unchanged, and K230D timing exists.
  - Blocked by: nothing for kernels. Timing needs **[board: K230D]**.

- **armv7 NEON: LK and features** [lane: coverage]
  - What: armv7 kernels for the tracking-path files that had only aarch64 NEON: `crates/features/src/{distance,fast,pyramid,response}` now have `armv7.rs`; `crates/features/src/orb/neon.rs` and `crates/motion/src/flow/lucas_kanade/neon.rs` still build only on aarch64. Their list of missing shim intrinsics is in `$S/armv7-work/REMAINING.md`.
  - Why: the Flame's RV1106G2 is a Cortex-A7, and LK and features are its tracking path.
  - Now: NEON32 has a tested kernel for 152 of 227 ops (accel inventory after df117f75). Features are partly done: Hamming distance and FAST (bc310279), response box sums and reach scan (38941b44), the ORB pyramid Gaussian passes (f4915917), good features `cov_row` (ffe8f928), ORB Harris sums and IC moments, the ORB and BRIEF rotated test points and the sub-pixel patch rows (df117f75). The sub-pixel window gradient sums and the good features column response are done too. Left in features: nothing (Aruco stays out of this lane); in motion: `sparse_lucas_kanade` and `lucas_kanade_driver` (`lucas_kanade/neon.rs` still builds only on aarch64). Written, untested on board.
  - Done when: features and LK pass under qemu-arm with NEON on and off, and per-frame timing is measured on the Flame.
  - Blocked by: nothing for kernels. Timing needs **[board: Flame]**.

- **In-order A53 and A55 NEON variants**: written, untested on board **[board: Rockchip]**
  - What: LK window kernels, the Hamming distances and related variants for the in-order cores (69f5ce21, 7bfcb2d7, ce2b488a).
  - Why: kernels tuned on the A76 don't carry over to in-order cores.
  - Now: on dev; written, untested on board. They pass under qemu (`a53` and `a55` lanes), and llvm-mca predicts every variant faster on its target core (`$S/a55-mca.txt`). That is a prediction, not a measurement.
  - Done when: measured on an A53 and an A55, keeping what wins.
  - Blocked by: **[board: Rockchip]**.

- **Rockchip tiers (RK3576, RK3588S, RK3562, RK3566)**: parked **[board: Rockchip]**, a measurement only: the bench and the model exist, no code is missing
  - What: per-frame timing and RAM per module, with `aruco_video_staged --summary-json` and the model in `docs/performance-model.md`.
  - Why: the module choice needs measured figures.
  - Now: no measurements. The model's figures for these cores are estimates.
  - Done when: figures exist for each module.
  - Blocked by: **[board: Rockchip]**.

### Mapping

- **K230D RAM fit**: written, untested on board **[board: K230D]**
  - What: tags and live_map inside the K230D's memory.
  - Why: about 55 MiB is available to Eidos on a 128 MB system.
  - Now, x86, musl as the board's allocator, 2x the long input (73,512 frames, the scene revisited), written, untested on board:
    - Before the cuts: 35.6/46.7/55.6 MiB at 1k/36k/73k frames, peak 59.5, over budget from about 72k frames. Revisits add about 196 keyframes per 1k frames. That is the root cause; the cuts below only make each keyframe cheaper.
    - Cut 1, 336ac566: keyframe covariances outside the window stored as f32 upper triangles. `cov_of` growth on pass 2 drops from about 101 to 16.9 KiB per 1k frames.
    - Cut 2 (old keyframes' tag sightings thinned in time, the last 32 kept): rejected. Cap 300: 20-seed gate FAIL (off400 2.847 to 2.85 cm). Cap 600: gate PASS only because nothing thins on 2,042 frames; seeded long input (8,168 frames, 20 seeds) FAIL, tags off error 2.104 to 2.158 cm (Holm-rejected). Full input posed 35,873 to 36,241, live error 2.00 to 2.09 cm; musl slope 0.081 (against 0.101).
    - Keyframe admission plus compact sighting log: landed (see CHANGELOG). Keyframes announced over 73,512 frames 14,542 to 542; slope 0.101 to 0.055 MiB per 1k frames; peak 49.9 to 43.6 MiB; outputs identical to cut 1. Revisits add about 192 window keyframes per 1k frames, but only about 1 per 1k covers a new place/view bin.
    - C, parked (branch `side/tag-view-bank`, archived): a bank of tag views per tag by viewpoint (bearing and distance bins, k best by quality) in place of the sighting log, flat on revisits. Against cut 1:

      | | k=1 | k=2 |
      |---|---|---|
      | 20-seed gate | FAIL: synth error tail 1.029 vs 0.904 | FAIL: synth jumps 1 to 2 and error 0.682 to 0.771 cm (rejected), synth posed tail 1450 vs 1547 |
      | gate error, all/off400/off1200 | 1.786/2.817/2.092 cm (n.s.) | 1.656/2.648/2.005 cm (better) |
      | seeded long input | FAIL: tags off posed 7635 to 7592 (rejected); error -0.06 / -0.21 cm | FAIL: tags off posed 7635 to 7609 (rejected); error -0.14 / -0.30 cm |
      | full input posed / tag relocs / live error | 36,428 / 1 / 1.67 cm | 36,347 / 5 / 1.42 cm |
      | turnaway after-reloc | mixed | mixed |
      | musl slope / peak | 0.037 / 42.8 MiB | 0.037 / 43.0 MiB |

      Diagnosis: turnaway seed 1 lost tracking with the bank because its refit re-posed only the banked and window frames and left the other held keyframes stale (landed B does not do this). Three fixes on k=2, 20 seeds each, all FAIL:

      | | gate | seeded long input | turnaway posed s0/s1/s2 (cut 1: 1147/1147/2039) |
      |---|---|---|---|
      | no repose outside the window | synth error 0.682 to 0.775 cm (rejected) | tags off posed -28 (rejected); error -0.15 / -0.33 cm | 1138/1126/1144 |
      | held keyframes' sightings in the refit | synth posed tail 1530 vs 1547, error tail 1.05 vs 0.90 | tags off posed -43 (rejected); error -0.12 / -0.29 cm | 1130/1143/1130 |
      | bank plus a 64-frame time-stride reservoir | synth error tail 0.923 vs 0.904 | tags off posed -39 (rejected); error -0.12 / -0.30 cm | 1466/1134/1122 |

      Every variant improves error on the real long input but loses tracking with tags off and the turnaway seed 2 feature relocalisation. Parked because the log it replaces is only about 12 KiB per 1k frames once counted by length.
    - Pass-2 attribution of the doubled input (counting allocator, every block over 1 MB with its owner): the measured 48.8 KiB per 1k frames was the bench's own tick-time `Vec` (about 14), the sighting log's capacity step (16, about 12 by length) and the rest under 1 MB (poses, covariances, descriptors, logs, snapshot; about 19). Three changes from it, each with the same output: the bench preallocates its records, the sighting log grows in 64 KiB blocks, good features streams its response map (4 MB) through three rows. Counted live-heap slope on pass 2: 0.047, 0.033, 0.026, 0.026 MiB per 1k frames; peak (max RSS) 43.6, 43.1, 42.3, 41.2 MiB. The musl RSS curve rises faster than the live heap (about 0.05 MiB per 1k frames on pass 2 against 0.026) and drops when the allocator returns memory, so it is noisy; judge the live heap and the peak.
    - Point reuse on revisits, parked 2026-11-02 for the Raze alpha (branch `side/point-reuse`: the knob experiments, then the landing candidate). A track that would triangulate a new point near a settled one no track holds, with a matching descriptor, re-observes that point. Doubled long input, one run each; duplicates are surviving pass-2 points within 5 cm of a pass-1-end point (chance 2.3-2.6%), "both kept" when the pass-1 point also survives:

      | Variant | Reused / new | Duplicates | Both kept | Points at end | Posed / tag relocs |
      |---|---|---|---|---|---|
      | none | 0 / 255,554 | 23.0% | 6.3% | 13,842 | 71,037 / 68 |
      | fixed 5 cm, 64 bits | 20,662 / 243,660 | 20.8% | 5.5% | 13,260 | 71,474 / 49 |
      | covariance bound + 2 cm, 64 bits | 68,168 / 217,197 | 18.3% | 4.6% | 12,560 | 72,342 / 22 |
      | same, 80 bits | 90,992 / 203,032 | 16.4% | 3.6% | 12,008 | 72,704 / 7 |
      | fixed 5 cm + reprojection 3 px | 6,259 / 253,635 | 21.3% | 5.9% | 13,129 | 72,291 / 23 |
      | covariance + reprojection 3 px | 13,447 / 246,350 | 22.3% | 6.5% | 13,141 | 72,724 / 5 |
      | reprojection in this frame 3 px, 80 bits | 32,322 / 227,444 | 19.9% | 5.5% | 12,864 | 72,345 / 19 |
      | reprojection in this frame 3 px, 100 bits | 29,750 / 230,019 | 17.0% | 4.7% | 12,861 | 72,680 / 10 |
      | budget evicts the newest of equals (no reuse) | 0 / 260,636 | 18.9% | 14.7% | 13,357 | 72,547 / 11 |
      | covariance 64 bits + evict newest | 73,640 / 212,997 | 16.5% | 8.1% | 12,798 | 72,864 / 5 |

      Gate, 20 seeds: covariance 64 bits PASS (gate and seeded long input, tags on and off; TF/TL unchanged; turnaway on 16 seeds median posed 1147 to 1138.5, n.s., feature relocs 1 to 0); 80 bits FAIL (posed tails on `all` and synth). Counted live-heap slope 0.0255 to 0.0250 MiB per 1k frames: points are bounded by the cell budget, so reuse is consistency, not memory. Why reuse at triangulation stops near 16%: of the fresh pass-2 points with a point within 5 cm, the nearest was born on pass 2 in 74% (churn within the visit), held by a track in 27%, and its descriptor median is 78 bits away (upright BRIEF across viewpoints); most "duplicates" re-create a pass-1 point the budget already evicted. Next if resumed: attach new tracks to projected map points when they spawn (guided matching at refill), and an eviction rule that keeps first-visit points.
    - Then: retirement, then an incremental or shared snapshot.
    - Earlier, glibc, 1x input:
    - RSS through the node at 1k/12k/24k/36k frames, three runs: 40.9-41.6/36.0-37.4/39.7-41.9/41.8-43.7 MiB, peak (`/usr/bin/time` max RSS) 44.6-45.2 MiB. The 55.4 MiB peak measured before was the bench's own packing of every output into a `Value` (now opt-in, `--packed-bytes 1`), which fragmented the heap: the live heap was the same (36.7 against 36.2 MiB at 36k), the free heap 13.7 against 4.0 MiB.
    - Mapper process (`live_map_replay`, without the bench's own records) at 1k/36k frames: 35.5/41.0 MiB.
    - RSS varies run to run by a few MiB with the graph's threads (allocation order); x86 glibc. The board's allocator is musl.
    - Points at 36k frames: 11,711, with 0.137 new points a frame after the first 12k (a206ae4c).
  - Done when: a session of at least 20 minutes on the K230D stays under budget with a flat RSS slope on revisits.
  - Blocked by: **[board: K230D]** for the curve (`live_map_node_bench --rss-every 1000`). Reducing it further isn't blocked: the live_map alloc lane's keyframe admission on revisit is the next cut [lane: live_map alloc].

## Architecture leap (GO 2026-11-06)

The user's GO, 2026-11-06: clear this file first, then move Eidos to a `cdylib` plugin on Daedalus's stable path, with a small versioned C surface, a static Rust client wrapper, and static and shared forms. Per-frame hot loops stay inside the library: the LTO A/B showed +26% across a boundary. Not started; work starts after the clear is reported. Moved here from "Decided, starts when the user says".

- **One real node on the Daedalus stable path**
  - What: one real Eidos node moved to the Daedalus stable path as a trial.
  - Why: it proves the path before the rest of Eidos moves.
  - Now: not started. Daedalus surveyed the gap read-only on 2026-11-06: all 175 Eidos nodes have at least one port that cannot cross the stable ABI (37 types). Ask Daedalus for the survey details when this starts. Its suggested order:
    1. Frames: payloads from `shared_frame_payload` have no foreign handle. `SharedFrame`/`FrameView` get published through `provide_foreign`, which needs the `FrameLease`-only features (`wait_complete`, pyramid levels) on that handle.
    2. Catalog codecs: the 158 generated catalog nodes declare no stable port codecs and read `payload.get_ref::<Carrier>()`. Daedalus is adding per-port codec declarations for runtime-registered nodes.
    3. `StablePod` derives (ABI 5, cheap).
    4. `Local<T>` for `TrackState`, `TrackWindows` and `Runs`.
    5. C codecs (ABI 7, coming), `from_value` for inputs, `Bytes` to `SharedBytes`, and serde for calibration types.
  - Scope: this matters only for Eidos built as a separate plugin; a consumer that links Eidos statically is unaffected.
  - Done when: the node runs on the stable path.
  - Blocked by: nothing. Daedalus ce45a6a (stable ABI 6, locked in 1f9a1300) already carries `Local<T>` by handle (step 4) and foreign handles inline in a payload.

- **Eidos as a `cdylib` plugin**
  - What: Eidos loaded as a `cdylib` plugin with LTO on, after the trial node.
  - Why: the shared-library decision, static and shared modes, with a core, surface and wrapper per dependency.
  - Now: `crates/daedalus-plugin` already builds a `cdylib`. Its aarch64-musl test fails to link (no `-ldl` through `libloading`); Eidos fixes that when this item starts.
  - Done when: the plugin loads and runs with LTO on, on the Raze's target.
  - Blocked by: the trial node.

- **Static and shared build forms**
  - What: Eidos builds in both forms.
  - Why: the same decision.
  - Now: not started.
  - Done when: both forms build and pass the same tests.
  - Blocked by: nothing.

- **API dedup and review: before the C surface freezes**
  - What: rerun the 2026-10-29 public-API audit (`$S/api-audit.md`) and merge duplicates.
  - Why: frozen-list items 7 and 9. The GPU, RVV and armv7 additions and the new ports came after it.
  - Now: rerun on 2026-11-02 at dev 26ff2840 (same method; data in `$S/api-audit2/`). 14,302 pub definitions (13,693 before), 6,371 reachable; the application still names the same items (54 counting one test import the old extractor missed). From the first audit, D5 and D7 are resolved, D1 mostly, D3, D4 and D15 partly; the rest are open. New duplicates N1 to N12 were proposed. Landed: the breaking renames N5 (`gpu::SweepPoll` into `ReadState`), N11 (`gpu::{PAGE_BLOCKS, WindowStats, GpuDepthImage}`) and N6 (the benches' `backend_kind_label` into `CvBackendKind::label`), 0fdee0dc, signed off 2026-11-06; and the `frame::luma_strided_row` floor (the top-10 #1 sibling), 0621a22c. Open, non-breaking: ray tables (N1), half downscale and halving (N2), tight copies of a `BorrowedLuma` (N3), pyramid weights (N4), node ids and port names as pub consts (N7), test conform helpers (N8), `AT_HWCAP` readers (N9), armv7 shims (N10), grey invert (N12). The `dense.rs` backend note no longer leaks: `DenseStatus::backend_detail` is an `Arc<str>` (0d6ffc54). Folded into the leap (user, 2026-11-06): the leap fixes the public surface anyway, so these merges land before the C surface freezes.
  - Done when: the audit shows no new duplicates and the application compiles against the result.
  - Blocked by: nothing.

### Follow-ups (after the leap)

- **no_std (alloc-only) tag detection for riscv32 and thumb MCUs**
  - What: tag detection built with `alloc` and without `std`, for MCU targets such as the ESP32-P4 (riscv32, at most 32 MB of PSRAM, no RVV).
  - Why: the user asked for it on 2026-11-06, after the MCU footprint figures (the tag heap fits in PSRAM: 2.61 MiB at 1280x800, 1.47 MiB at 640x400).
  - Now: not started. Known blockers: `eidos-aruco` and `eidos-detectors` need `std`, and riscv32 has no std target, so nothing is measured on riscv32.
  - Done when: tags build and pass their tests on a riscv32 and a thumb no_std target, with the heap and stack figures measured there.
  - Blocked by: the leap, by order.

## Decided, starts when the user says

Decided by the user, not started. Nothing here starts until the user says so; the stable path, the plugin and the build forms moved to the [architecture leap](#architecture-leap-go-2026-11-06). The done-when lines are proposed, not the user's wording. Eidos's place in the stack: vision ops as Daedalus nodes on every backend. Capture, buffers and devices stay out of Eidos. Lemnos is the single owner of hardware blocks, through a Lemnos kernel module with drivers in Rust in userspace.

- **Hardware blocks through one Lemnos interface**
  - What: Eidos reaches hardware blocks through one Lemnos interface and never sees a device.
  - Why: Lemnos is the single owner of hardware blocks.
  - Now: not started.
  - Done when: no Eidos code opens or names a device for a hardware block.
  - Blocked by: the Lemnos interface, and the user's go.

- **AI accelerators: the NPU as one more backend column**
  - What: Eidos lowers its ops to one accelerator interface (load program, import buffers, submit, fence), the same way it targets the CPU vector backends and the GPU, and never sees the device. The NPU becomes a column in the backend matrix. Lemnos owns the blocks and their drivers: transports (USB, PCIe, on-chip blocks), firmware load and device ownership, for Coral, our own MCU accelerator, Hailo, the Rockchip NPU and the K230 KPU. The whole stack is our own, not vendor runtimes.
  - Why: the target boards carry accelerators, and the stack keeps one owner per building block.
  - Now: not started. No code. Slated for after the release.
  - Done when: first a design doc, signed off by the user. Its done-when for code comes from that doc.
  - Blocked by: the user's go. The known hard part is the closed vendor model compilers (Edge TPU, Hailo).

## What the user needs to provide

Each of these needs the board on the network with root SSH. The code is already written unless the item above says otherwise.

| Board | Needed for |
|---|---|
| K230D (C908 1.6 GHz, VLEN 128, 128 MB) | RVV timing, the RAM curve |
| Flame (RV1106G2, Cortex-A7) | armv7 per-frame timing |
| RK3576, RK3588S, RK3562 and RK3566 modules, with a Vulkan driver for Mali | Mali conformance and the dense gate, tier figures, A53 and A55 variants |

## Checks for a release

These only say what gets run when the user calls a release.

- Full CI green on the commit.
- `$S/seeds/gate10.py` recorded against the baseline at that commit, and the relocalisation checks.
- The tracked aruco signature, 3541/3501/150. Not re-run for this audit; the latest record is in the RVV CHANGELOG entry, under qemu.
- The dense quality gate.
- `accel-matrix render --release`.
- CM5 per-frame timing of the commit, and the board runs above.
- Every CHANGELOG entry carries its measured numbers.

## Dropped 2026-11-06

- **Tagless keyframe budget** (`$S/ram2/keyframe_budget.patch`): keeping every tag-seeing keyframe retired only 5% of them on the long input, and keyframe admission on dev (14,542 → 542 keyframes over 73,512 frames) superseded it.
- **"120 fps on one core"** under When Eidos reopens: a duplicate of the first Alpha (Raze) item.
- **"PiSP job cost"** under When Eidos reopens: a caution, not a task; kept as a header note.
- **"Raze #2 reboot"** under When Eidos reopens: a caution, not a task; kept as a header note.
- **Dense allocation band of 0.08** (Backlog): 15% fewer blocks for 3.5% of vertices moving beyond 2 cm, a quality loss for memory; it predates the dense chunk ports and the open-volume-only store (peak RSS 224 to 195 MB), and dev has no such setting.
- **The "When Eidos reopens" section:** Eidos reopened on 2026-11-06; its other items moved (the matrix pin landed in 5c84c1cc, the MCU footprint to Done).

## Done

### 2026-11-06 (TODO clear)

- **`ComputeBackend::Auto`:** f8d0ef8c, 43599d6f, 337ec02e; the `dense.map` default is `auto`. The CM5 done-when was met on v3d18 (2026-11-02): the cold start measured in 7.26 s (v3d17: 27.5 s on every start) and picked the GPU; warm starts used the stored probe (setup 229-230 ms, no sweeps); the store sits beside the pipeline cache (`*.eidos-backends`); the fallback test passes (`tests/dense_map.rs`). Probe on the Raze: t_cpu 556.9 ms (sweep 375.9, fill 22.0, integrate 158.9), t_gpu 1365.5 ms (sweep 1204.3, update 161.2), v_gpu 42.6 ms; rate 0.43 against 0.73 keyframes a second. Left to the application: its GPU switch (`wants_gpu`) extended to `auto` once the offload gate passes.
- **Lone-tag pose ambiguity:** fe385046 (a lone small tag fused with the last pose after a relocalisation; flips 2, 3, 0, 0, 0, 0 → 0 over 6 seeds, max 71.9 → 22.4 cm on seed 0), 35471794 (a lone tag under 30 px on fewer than 4 points is held; turnaway wrong-branch commits 78 of 20,216 → 1 of 19,965 over 30 seeds, worst 211.2 → 59.6 cm and 30.7° → 9.1°), 6399cc1a and b772baad (held when its pose fits worse than 1.5 px; seed 27 75.0 → 38.9 cm without the far-point rule). x86 only. Closed: no input shows a well-fitting (under 1.5 px) one-point commit on the wrong branch; reopen if one turns up.
- **MCU and small-RAM footprint:** measured once and recorded in 1dc62318 (counting allocator and painted stack, 2042-frame recording, 1280x800 and 640x400; the bench code is kept outside the repository). Heap peak, 64-bit: tags 2.61 / 1.47 MiB, tags + live_map 23.89 / 5.55 MiB; stack: tags 11.0 KiB (x86_64), tags + live_map 79.3 KiB. Gaps, as listed: K230D fits about 55 MiB but a 20-minute session projects to about 47.5 MiB (board curve under K230D RAM fit); RV1106-class has no gap (3.1 / 1.9 MiB tags); ESP32-P4: the tag heap fits PSRAM, but `eidos-aruco` and `eidos-detectors` need `std` and riscv32 has no std target. The 168,650 steady allocations per 1021 frames of tags + live_map are the live_map alloc lane's.
- **`wired_at` call sites:** 997d475c (per-op wired call sites for every op), 20352ffc (scalar 215 and wired 215 of 215).
- **API renames N5, N11, N6:** 0fdee0dc (`gpu::SweepPoll` → `gpu::ReadState`, `PAGE_BLOCKS` → `TSDF_PAGE_BLOCKS`, `WindowStats` → `WindowStatsPlanes`, `GpuDepthImage` → `GpuDownsampleRemap`, `backend_kind_label(kind)` → `kind.label()`), from `wip/rvv-2026-11-02`.
- **`daedalus-accel` pin 03cb4a8 → 5a1404c:** 5c84c1cc, with the fixed-function rows mapped onto Daedalus image nodes and the KPU-only rows deferred.
- **`luma_strided_row` keeps an unpadded row's last pixel:** 0621a22c, the sibling of 042420c9; scalar, SSE2 and NEON stride-2 kernels sized by `ceil(src.len() / stride)`.

### 2026-11-06

- **Sweep census as nibble planes:** the reference census four bits a byte (backlog "packing the sweep's census planes"), 2.3 MiB less; CM5 sweep 366 → 258 ms a keyframe with identical depth (CHANGELOG).
- **Serialization workaround removed:** 9b779243 moves the lock to Daedalus 671715b (with 38547e9: each executor owns its `io::PortPool` without `std`), Styx 9d5a3bf and Lemnos afd5b0d. a2df4de1 removes `one_at_a_time()` from `crates/daedalus/tests/zero_alloc.rs`: a process-wide `Mutex` around the alloc-only runtime's one shared port-buffer pool, added in 203b2376, and nothing else. The five tests in parallel pass 80 of 80 whole-binary runs on a loaded box, every tick's count equal between the Eidos graph and its shadow. The GPU submit lock is unchanged.
- **`filter5x5` exact at unit gain only:** Styx's PiSP 5x5 filter adds the kernel's whole-coefficient response at unit gain, and only that gain is exact (Styx 2571ba4; lower gains came out up to 62 off). This commit makes the fixed-function rows on the sharpen block say so: the inventory, the audit's unit table and rows, and the matrix's notes for `filter.blur_box`, `blur_gaussian`, `convolve_luma`, `high_boost_sharpen`, `unsharp_mask` and `build_pyramid`. A normalised smoothing kernel needs a lower gain, so it is not counted as exact. `pisp_gaps_state_the_grey_input_and_the_5x5_filter_gain` checks every such row.
- **GREY input on an NV12-sized buffer:** Grey rides the NV12 luma plane of a PiSP op's input (Styx 7bd2970), so a GREY plane can run 1.5x the luma. This commit makes the test fixtures' GREY frames NV12-sized, with junk in the chroma rows. The filter, geometry, mask, motion and color tests pass on them; two motion tests had checked padding across the whole plane and now check the luma rows. The new test `eidos-detectors/tests/grey_on_nv12_buffer.rs` finds the same tags, bit for bit, on a tight and a strided NV12-sized GREY buffer as on the luma alone, and leaves the chroma rows untouched. No op read past the luma. The styx-pisp rows of the inventory, the audit and the matrix state the input rule, and `pisp_gaps_state_the_grey_input_and_the_5x5_filter_gain` checks them. The buffers themselves are allocated by Lemnos and Styx.

### 2026-11-02

- **GPU submit lock:** Daedalus dev 700be30, Styx 12b63eb, Lemnos 01939e9 taken together (one Lemnos source). Every Eidos queue submit goes through the context's submit lock (`GpuDevice::submit`, `submit_ticket`); `clippy.toml` forbids a direct `wgpu::Queue::submit`, `on_submitted_work_done` and `BufferSlice::map_async`.
- **Frame import:** on for every dmabuf frame since f8d0ef8c, bit-exact with the CPU's half, no measurable cost on v3d16. `EIDOS_GPU_FRAME_IMPORT_CHECK` is replaced by the test hook `DenseMapper::check_frame_imports`, checked by `eidos-benches/tests/gpu_frame_import.rs` in the GPU lane (lavapipe and radeon).
- **Dense chunks: the full-mesh port is deleted:** the commit before this one (the tracked detector template wires `dense_mesh_chunk`, `dense_transforms` and `dense_status`), and this commit: `mesh` and the frozen store are removed, so the geometry the node holds is the open volume's piece. Whole keyframes on x86, one core: peak RSS 224 to 195 MB with 11 submaps frozen. The application moves its `dense_mesh` readers to `dense_mesh_chunk`.

### 2026-11-01

- **CM5 percentiles rechecked from the raw files:** board summaries read sorted frames at `int(q * n)`, one rank high. `scripts/run_percentiles.py` now produces them, and the two benches with that form are fixed. Corrected from the raw `frame_ms`, front end (`front3/board/res4`) and tail work (`tail2/board/res`), with the a1a62140 entry done before this. Not changed: the GPU and CPU tick tables above, which come from `dense_map_node_bench`'s nearest-sample percentile, and the tag comparison, whose `analyze.py` uses the same form. Not rechecked, raw files lost with the old drive on 2026-10-29 and marked in place: the CM5 p99s of the slice latency, the thin-tag passes, corner refinement and the older quads pipeline entry. Also not rechecked, for the same reason, and x86: the 1.01/1.44/2.14/7.48 tick figures in the dense units entry.
- **Map point budget:** 491d45d9, eb95955c (free list, no table close-up), a206ae4c (points over 8 m dropped). Long input, x86, points at 36k frames: 125,200 → 11,711, with the gate passing. Timing is an open item above.
- **Trajectory hand-off with corrections:** c38f5075 (new `trajectory` port, per-frame history bounded), e90719a9 (the snapshot no longer carries a trajectory). Long input, x86: node RSS at 36k frames 118.7 → 64.6 MiB. The gate was identical on every run.
- **CPU dense steps split:** 3f0d6285, 62e6ba36, with `--step-trace` in ea2bf154 and 589b6025, and 59ac6bd2. CM5 whole recording, tick max 8.47-8.52 ms (v3d14) → 3.51-3.75 ms (v3d17), 0 ticks over 4 ms. The step-trace runs (`cpusteps`) had one outlier: a 2.96 ms aggregate step in a 5.17 ms tick. Otherwise the largest step is 1.69 ms. Depth and mesh are byte-identical, so no more CPU splits are planned.
- **GPU dense rounds 3 to 10b:** through ac956cfa and ba008cf8. Open work is above.
- **GPU bench metrics corrected:** 1397e39f. `late_frames` had counted the flush tail, and the CPU has 0 late in real frames. The gate now uses keyframes processed and mesh delivered in live frames. `depth_hz_cap` in the output is in local 7c2d0417.
- **Conformance on the shared registry:** 202f8889, 14ccc12f, 6bb60080. A cell passes only when a conform test ran on that backend and matched scalar.
- **RVV vector-layer backend and crate features:** 43d7a794 through fafc490f, 359bcb4f through 9fec2875, including ca19a1bd (all 32 vector registers clobbered). 29 ops pass under qemu at dd3b0b66.
- **Tag detection comparison:** CM5, 2.4 GHz, 1 thread, 600 frames; p50 / p99 ms and detections. No repository commit; results in `$S/compare/RESULT.md`.

  | Detector | p50 | p99 | Detections | Eidos full p50 is faster by |
  |---|---|---|---|---|
  | Eidos full search | 0.795 | 1.001 | 953 | |
  | Eidos tracked | 0.433 | 0.926 | | |
  | OpenCV 5.0.0, default | 47.085 | 74.891 | 862 | 59.1x |
  | AprilTag 3.4.5, decimate 2 | 27.151 | 31.241 | 805 | 34.2x |
  | AprilTag 3.4.5, decimate 1 | 82.559 | 95.726 | 886 | 103.9x |

### 2026-10-30 to 31

- **live_map map-guided front end:** 2c01c3ed, together with window anchoring and the tag-distance scale check. In-place LK levels are dc29dcdf. On the CM5, live_map p50 went from 10.4 to 7.9 ms and the mean from 13.6 to 10.8 ms. The gate passed, the relocalisation checks are unchanged, and turnaway has no tagless frame over 50 cm.
- **Window BA:** five commits.
  - 2eeda75b and 441d64b4: same output. On the CM5, BA when it runs went from 9.2 to 6.3 ms.
  - a1a62140: keeps Jacobians. On the CM5, BA when it runs went from about 6.3 to about 4.1 ms. It passed the calibrated 20-seed gate.
  - The incremental-window design was measured and dropped, because a warm start saves nothing (see `$S/ba2/DESIGN.md`).
- **Tail work:** five commits, all with the same output. On the CM5, a600 p90 went from 16.69-16.75 to 15.93-15.95 ms and the room's worst frame from 119 to 99 ms.
  - 3ca9760d: cell replenish.
  - 782bc4db: full detection.
  - 644e979d: map optimize.
  - b9aa2575: NEON kNN.
- **GPU backend M0:** 46d61906 (feature, config-chosen backend, engine device, conformance harness).
- **GPU backend M1:** 644dd76f, the sweep on the GPU. Depth is within one plane step on 100.000% of valid pixels and the mesh p99 is 0.001 cm.
- **GPU backend M2:** db24e7be, the TSDF on the GPU, held to the same gate.
- **GPU dense rounds 1 and 2:** 7a4d1258.
- **armv7 NEON backend:** 20def903 through adb8c6e8. The remainder is listed above.
- **RVV first rounds:** 6181d252, bd147f21, b0e937bd, 683642fd and 66279003.
- **detect_luma frame copy:** e64e28c1. The tracked path never copied; the cost was the bench's buffered reader.
- **CM5 tag speed sweep and model:** 6a4dc810, `docs/performance-model.md`. The one-command JSON benchmark is 7d33367d.
- **Dense chunk ports:** db931374.
- **Mapper gate:** replaced by the calibrated 20-seed rule (`$S/seeds/gate10.py`, Holm-corrected medians, second-worst + 3.5 MAD tail; an identical build false-fails 3.6% of the time). User decision, 2026-10-31.

### Frozen-list items closed earlier

- **Far tags:** 5ccac48b. Decoding cells under 4 px stays parked behind mapper robustness.
- **Map save and load, relocalization at the start:** a1fa3976.
- **Verified relocalization after track loss:** 2cfe86a9, with 4b5d5dc2 backing off feature relocalization while lost.
- **Borrowed row view:** 66b9fc15.
- **Knob cleanup:** 52a9aa34, 6f0fb3db, 3f597f76, fb63ed59 and 51d8f785. The API review is open above.

## Backlog

Triaged 2026-11-06 against dev ffa3b7b6. Figures here are from when each was tried and have not been re-measured. Folded into lanes: map tilt bias and the triangulation tail [lane: NAPA recall/mapper], packing the census planes [lane: pin+graph, done 2026-11-07]; dropped: the dense allocation band (see Dropped 2026-11-06).

- **Map tilt bias** as the camera backs away from a lone tag [lane: NAPA recall/mapper]: a mapper accuracy defect, hunted with the other mapper bugs.
- **Triangulation tail** [lane: NAPA recall/mapper]: about 10% of first-pass points reproject 11 to 22 px off on later passes.
- **Dense depth outliers:** on the HQ film export, mesh-against-keyframe residual median 76-123 mm but p90 0.4-2.7 m. `eidos-depth` has `depth_consistency`, but the live dense path does not run it. Re-measure on current dev before choosing a filter.
- **Descriptor linking at track birth:** t300 improved from 6.8 to 5.2 cm median, but it failed on jumps in `all` and off1200. Revisit it under mapper gate v2 (`benches/mapper-gate`); related to attaching new tracks to projected map points (point reuse, under K230D RAM fit).
- **Map optimize tolerance 1e-9 (TT9):** 22% faster on x86. It lost a room relocalisation on 2 of 5 seeds under the old gate. The figure predates the cached cold solve (map optimize p50 5.6 to 2.9 ms); re-measure, then re-judge under mapper gate v2.
