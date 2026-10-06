# Stage timing: sub-steps, bytes, scratch and copies of the ArUco stages

The staged ArUco/AprilTag pipeline (mask prep, candidate quads, decode,
validation, refinement) can report what happens inside each stage, per
frame, so that no overhead stays hidden inside a stage or between stages.

## Features

| Feature | Crate | What it turns on |
| --- | --- | --- |
| `stage-timing` | `eidos-mask` | The threshold timers (`threshold-substage-timing`): vertical box sums, row threshold, run building. |
| `stage-timing` | `eidos-contour` | The run quad-search phase clock (`run-quads-substage-timing`): join, bounds, paint, trace, Douglas-Peucker, hull fallback, extract. |
| `stage-timing` | `eidos-aruco` | Both of the above, plus the decode (sample, Otsu, bit match, weak refine, emit) and refinement (edges, fit, intersect, corners, sample loads) timers. |
| `stage-timing` | `eidos-detectors`, `eidos-daedalus`, `eidos-daedalus-plugin`, `eidos`, `eidos-benches` | Forward it; `eidos-daedalus` also records the nodes' stage records as node telemetry. |

The timers are zero cost when the feature is off. Every timed crate picks
its lap clock by its own feature (`eidos_core::stage_timing::LapClock` or
the zero-sized `NoLapClock`, whose methods are empty and inlined), so the
untimed build carries no clock read, and the sample counters sit behind a
`const` that is `false`. Bytes, scratch and copies are computed after the
call from the stages' outputs and capacities, in any build.

The timers cost time of their own when on, mostly in mask prep (four clock
reads per row) and the quad search (three or four per traced contour); on
the host (x86, simd) they add about 0.06 ms to a 0.46 ms frame. Compare
stage totals with a build without the feature, and read the sub-steps as
proportions.

## Clock and join key

- **Clock:** `CLOCK_MONOTONIC`, nanoseconds. Durations come from
  `eidos_core::time::Instant`: `std::time::Instant` on std (on Linux that is
  `CLOCK_MONOTONIC`), the platform clock given to Styx without std
  (`eidos_core::time::set_platform_clock`), or zero without one. Instants in
  records (`t0_ns`, `t1_ns`) are raw `CLOCK_MONOTONIC` nanoseconds
  (`eidos_core::stage_timing::instant_ns`, Styx's `CaptureInstant` mapping
  of `Instant`), the clock of V4L2 buffer timestamps and of Styx's per-frame
  hop records, so all of them line up on one timeline.
- **Join key:** the frame's sequence number and sensor timestamp, both from
  the `FrameLease` metadata (`FrameMeta::sequence()`, `FrameMeta::timestamp`,
  with `FrameMeta::clock`): `eidos_core::stage_timing::FrameKey`.

## Record format (JSONL, version 1)

`eidos_aruco::FrameStageRecord::write_json` writes one line per frame:

```json
{"v":1,"src":"eidos","frame":12,"seq":12,"ts_ns":12,"ts_clock":null,
 "t0_ns":2437755721015516,"t1_ns":2437755722016524,"stage_timing":true,
 "stages":[
  {"name":"pyramid","t0_ns":..,"ns":31000,"read_bytes":1024000,"written_bytes":256000,
   "scratch_bytes":0,"scratch_capacity":0,"scratch_growths":0,"scratch_grew":false,
   "copies":1,"copy_bytes":256000,"copy_ns":31000},
  {"name":"mask","t0_ns":..,"ns":..,"sub":{"box":..,"threshold":..,"runs":..},
   "fused_threshold_runs":true,"read_bytes":..,"written_bytes":..,"scratch_bytes":..,
   "scratch_capacity":..,"scratch_growths":1,"scratch_grew":false},
  {"name":"quads","sub":{"join":..,"bounds":..,"paint":..,"trace":..,"dp":..,"hull":..,"extract":..},..},
  {"name":"decode","sub":{"sample":..,"otsu":..,"match":..,"weak_refine":..,"emit":..},..},
  {"name":"validate",..},
  {"name":"refine","sub":{"edges":..,"fit":..,"intersect":..},"corners":44,..}],
 "copies":{"count":1,"bytes":256000,"ns":31000}}
```

| Field | Meaning |
| --- | --- |
| `frame` | Index of the frame in its source. |
| `seq`, `ts_ns`, `ts_clock` | Join key from the frame's metadata (`null` when the source has none). |
| `t0_ns`, `t1_ns` | Start of mask prep and end of refinement, raw `CLOCK_MONOTONIC` ns. |
| `stage_timing` | Whether the build had the sub-step timers (`sub`, `corners` and `fused_threshold_runs` are left out without them). |
| `stages[].ns`, `t0_ns` | Wall time of the stage call and its start. |
| `stages[].sub` | Sub-step times in ns (below). |
| `read_bytes` | Plane bytes read: the whole plane for full passes (pyramid, mask: every pixel once; quads: the runs), the bytes the samples load for sparse ones (decode and validation: 9 per bit-grid cell, refinement: 4 per bilinear profile sample, `stage-timing` only). Overlapping loads count each time. |
| `written_bytes` | Output bytes written: the level plane, runs and row offsets, quads, detections, corners. |
| `scratch_bytes` | Scratch in use during the call (the threshold's column sums). |
| `scratch_capacity`, `scratch_growths`, `scratch_grew` | Heap bytes the stage holds across calls (scratch and reused outputs), how many calls grew them so far, and whether this one did. A steady state has `scratch_grew` false. |
| `copies`, `copy_bytes`, `copy_ns` | Frame or plane copies the stage made: the software pyramid level (box downscale) when the frame has no ISP companion. |

Sub-steps:

- **mask** (`ArucoMaskPrep::last_substage_ns`): `box` (vertical box sums:
  first rows and sliding the column sums), `threshold` (horizontal box sums
  and threshold of each row), `runs` (run building). The radius-3 row
  kernels (scalar, x86, NEON) build the runs while they threshold:
  `fused_threshold_runs` is true and `threshold` holds both; the portable
  vector window route builds them in a pass of its own.
- **quads** (`CandidateQuadRunsReport::substage_ns`): `join` (union-find
  over the runs, with the component bounds fused into it), `bounds` (the
  size and solid gates of every root), `paint` (gathering the traced
  components' runs and painting them into the bit plane), `trace` (border
  tracing), `dp`
  (Douglas-Peucker), `hull` (the hull fallback of 5 to 8 vertex outlines),
  `extract` (the rest of quad extraction).
- **decode** (`DecodeQuadsReport::substage_ns`): `sample` (winding check
  and 3x3-mean grid sampling), `otsu` (Otsu level and dark-border gate),
  `match` (payload key and dictionary lookup), `weak_refine` (corner
  refinement, resampling and second decode of weak decodes), `emit`
  (rejection bookkeeping, built-in validation when on, output).
- **refine** (`CornerRefineReport::substage_ns`, both passes): `edges`
  (edge profiles along the side normals), `fit` (line fits), `intersect`
  (corner intersections and checks); `corners` refined, so the time per
  corner is `ns / corners`.
- **validate** has no sub-steps.

## Bare stages: `aruco_video_staged --stage-detail`

```sh
cargo build --release -p eidos-benches --bin aruco_video_staged --features stage-timing,x86,simd
taskset -c 4 target/release/aruco_video_staged --video VIDEO.raw --width 1280 --height 800 \
    --reference detections.csv --stage-detail stages.jsonl
```

writes the records of the first run to `stages.jsonl` and prints p50/p99
per stage and sub-step, mean bytes, scratch capacity and growth events
(total, and after the first frame), copies and the time per refined corner.
The frames carry their index as sequence number; `--fps F` stamps them
`index / F` seconds on a stream-relative clock. A build without
`stage-timing` prints the same table without sub-steps. The zero-allocation
check of every stage (the `tools/heap_counter` shim, and
`crates/detectors/tests/aruco_stage_allocations.rs`) is unchanged.

`aruco_video_staged --quads OUT.jsonl` also writes every frame's candidate
quads (mask-level corners), to check that a change leaves the quad stage's
output alone.

## Quad stage alone: `aruco_quads_replay`

```sh
cargo build --release -p eidos-benches --bin aruco_quads_replay --features x86,simd
taskset -c 4 target/release/aruco_quads_replay --video VIDEO.raw --width 1280 --height 800 --passes 5
```

reads the video once, keeps every frame's foreground runs, then runs
`CandidateQuadFinder::apply_runs_into` on every frame in video order,
`--passes` times, and keeps each frame's fastest pass. Each frame is timed
between all the others, so branch predictors and caches see a busy video,
not one frame repeated, while the per-frame minimum filters out a loaded
host. It prints p50/p90/p99/max/mean, the mean of the slowest 2% of frames
with their work counts (runs, components, traced components, contours,
quads), the sub-steps with `stage-timing`, and an FNV-1a checksum of every
frame's quads, so two builds can be checked for the same output.

## In a Daedalus graph

With `eidos-daedalus/stage-timing`, every stage node records its stage
entry as custom node metrics (see `docs/daedalus.md`, "Stage records"):
`eidos.stage` (`Json`: the entry above, plus `seq`/`ts_ns`/`ts_clock` for
nodes with a frame input), `eidos.<stage>.<sub-step>` and
`eidos.<stage>.total` (`Duration`), `eidos.<stage>.read_bytes` and the other
byte counts (`Bytes`), and `eidos.copies` / `eidos.copy_bytes` /
`eidos.copy` for the levels a mask node downscales itself. Names follow
Daedalus's `<crate>.<scope>.<metric>` convention, with the unit in the
metric kind.

## Graph overhead: `aruco_graph_overhead`

```sh
cargo build --release -p eidos-benches --bin aruco_graph_overhead --features alloc-probe,x86,simd
taskset -c 4 target/release/aruco_graph_overhead --video VIDEO.raw --width 1280 --height 800 \
    --graph both --daedalus-report --jsonl overhead.jsonl
```

runs every frame through the bare stages, the `eidos:detectors.apriltag`
node group and the per-stage detector template in `HostGraph`s, checks the
graphs' detections against the bare chain's on every frame, and reads
Daedalus's frame-path probe after every tick (`enable_frame_overhead`,
`last_frame_tick`): push, tick split into inject, inputs, zero-copy and
copying adapters, handlers, node io, drain and dispatch, take,
`graph_overhead` (tick minus handlers) and queue wait, with per-tick
adapter runs, runtime copies and copied bytes, shared clones and, with the
`alloc-probe` feature (Daedalus's counting allocator), runtime, node and
host allocations. It also reports the wall time of push + tick + take
against the bare stages. `--metrics detailed` adds per-node handler times
and, in `stage-timing` builds, the nodes' stage records; `--metrics off`
(the default without `stage-timing`) measures the overhead alone.
`--companion off` pushes frames without their half-size level, so the mask
node downscales it (a copy the records show). `--daedalus-report` prints
Daedalus's own `frame_overhead()` table.

The node-scope allocations the probe reports per tick (a few hundred bytes)
are Daedalus's typed-node input path: the shadow-node baseline of
`crates/daedalus/tests/zero_alloc.rs` allocates the same, and the Eidos
nodes add nothing to it.

## CM5 measurements (Cortex-A76, 2.4 GHz, one thread, 2026-10-06)

These are from the full 2042-frame 36h11 robot video, run in two halves on an idle board (performance governor), with musl, NEON + simd, no rayon. Each value is p50 / p99 in ms.

**`-C target-cpu=cortex-a76` against generic `aarch64`.** Outputs are byte-identical (detections, losses, unmatched), but the tuned build is slower:

| | generic | cortex-a76 |
| --- | --- | --- |
| mask | 0.346–0.351 / 0.393–0.402 | 0.359–0.365 / 0.409–0.417 |
| quads | 0.480–0.491 / 0.669–0.696 | 0.484–0.493 / 0.669–0.703 |
| pipeline | 0.944–0.958 / 1.174–1.224 | 0.961–0.975 / 1.196–1.240 |

The pipeline is about 1.7% slower and mask about 4% slower; decode, validate and refine are within noise. Don't set the flag for Eidos: the generic build is the faster one on the CM5.

**Daedalus graph against bare stages** (generic build, ISP companion present; detections equal on every frame):

| | `graph_overhead` (tick − handlers) | wall − bare |
| --- | --- | --- |
| group `eidos:detectors.apriltag` | 35.0–35.1 / 43.2–49.0 µs | 44 / 80–85 µs |
| per-stage template | 27.4–27.9 / 36.4–40.7 µs | 25–26 / 56–68 µs |

- Per tick: 0 runtime copies, 0 adapters, 4 shared clones, about 6 node-scope allocations (384 B at p50). Those come from Daedalus's typed-node input path, not from Eidos code.
- Without the ISP companion, the software half-size level adds 0.125 / 0.155 ms per frame.

## CM5: the quad stage's tail (2026-10-06)

The same video and setup as above (two halves, generic `aarch64`, NEON +
simd, no rayon, core 3), main's pipeline against the tuned stages. Every
build's detections, losses, unmatched detections and per-frame candidate
quads are byte-identical to main's (3034 of 3149 reference tags found, 0
corner-order shifts).

**Why the slow frames are slow.** The slowest 2% of frames (mostly one
busy stretch of the video) are not a few pathological contours: they have
more of everything. Against the faster half of the frames they have 1.5
times the runs (9.8k against 6.6k), 1.8 times the components, 1.6 times the
traced components and contours, and 1.7 times the contour points (7.2k
against 4.2k), and every quad sub-step grows with them. Douglas-Peucker
almost never returns more than 8 vertices (so stopping it early saves
nothing), and gates on whole components before tracing are unsafe: markers
reach the quad stage inside components of several hundred pixels with a
fill below 3% (through holes traced as outer borders and the hull
fallback). Decode's slowest frames are not the pipeline's: of the slowest
2% of pipeline frames only 5 of 40 are among decode's slowest, and the weak
refine costs them 6–9 µs.

**What changed** (outputs unchanged):

- Run quads: the size and solid gates are evaluated for every run without
  a branch, and one branch-free pass gathers the kept components' runs, so
  paint and trace visit only those.
- Union-find: a run joins the first touching root once; roots are found
  with two reads in the common case.
- Tracer: the 3×3 window is three two-byte loads from a byte plane, chain
  compression stores every point at `len - same` without a branch, and the
  walks run out of line with their state in registers.
- Douglas-Peucker: the farthest pair's extremes are plain min/max
  reductions (vectorised on AArch64), the farthest-from-chord scan runs in
  eight select lanes, and the hull fallback no longer divides per point or
  scans the contour once per corner.
- Mask: the NEON radius-3 kernel emits the runs of 64 pixels from one word
  instead of 16 at a time.

**Timers off**, ms, p50 / p99 (ranges over three interleaved rounds):

| | half A main | half A tuned | half B main | half B tuned |
| --- | --- | --- | --- | --- |
| mask | 0.355–0.360 / 0.400–0.410 | 0.312–0.313 / 0.345–0.347 | 0.362–0.366 / 0.415–0.431 | 0.315–0.318 / 0.350–0.355 |
| quads | 0.490–0.491 / 0.700–0.705 | 0.390–0.391 / 0.547–0.553 | 0.481–0.483 / 0.671–0.680 | 0.381–0.382 / 0.522–0.531 |
| decode | 0.075–0.076 / 0.137–0.138 | 0.074–0.075 / 0.135–0.137 | 0.064–0.065 / 0.114–0.124 | 0.064 / 0.115–0.117 |
| refine | 0.041 / 0.079–0.081 | 0.041 / 0.080 | 0.043 / 0.076–0.081 | 0.043–0.044 / 0.076–0.077 |
| pipeline | 0.963–0.970 / 1.235–1.242 | 0.822–0.823 / 1.005–1.014 | 0.956–0.965 / 1.202–1.218 | 0.812–0.813 / 0.978–0.983 |

**Sub-step timers on** (µs; p50 / p99, and the stage's mean over the
slowest 2% of pipeline frames; the timers add their own cost):

| | half A main | half A tuned | half B main | half B tuned |
| --- | --- | --- | --- | --- |
| mask | 404 / 444, 456 | 375 / 398, 395 | 409 / 450, 449 | 375 / 405, 395 |
| mask threshold | 303 / 339 | 272 / 296 | 308 / 351 | 273 / 302 |
| quads | 506 / 712, 723 | 408 / 571, 578 | 497 / 692, 701 | 397 / 552, 555 |
| join | 120 / 168 | 94 / 135 | 123 / 173 | 96 / 136 |
| bounds | 26 / 42 | 24 / 35 | 28 / 46 | 25 / 35 |
| paint | 50 / 74 | 51 / 71 | 51 / 72 | 50 / 68 |
| trace | 195 / 269 | 142 / 194 | 186 / 262 | 133 / 188 |
| dp | 90 / 146 | 77 / 128 | 88 / 137 | 76 / 113 |
| hull | 12 / 23 | 8 / 15 | 9 / 21 | 6 / 13 |
| decode | 82 / 149, 109 | 83 / 151, 114 | 71 / 123, 97 | 70 / 123, 98 |
| pipeline | 1040 / 1316, 1327 | 914 / 1106, 1123 | 1027 / 1282, 1289 | 897 / 1073, 1092 |

Changes that measured no gain on the A76 and were left out: a square-root
table for perimeter segments, Douglas-Peucker on an explicit stack, the
gate and gather passes fused into one, 16-byte union-find boxes, and mask
runs written in batches. Instruction counts under qemu do not predict the
A76: the stack Douglas-Peucker and the fused pass ran fewer instructions
and were slower.

**Code placement.** Per-stage times move by about ±2–5% between builds
whose code for that stage is byte-identical: the hot mask functions sit 16
bytes apart in two builds whose mask p50 differs by 0.015 ms. Compare
builds over several interleaved rounds and treat a few percent on a stage
whose code did not change as placement. `-C llvm-args=-align-loops=64`
aligns the hot loops but measured no better (main 0.959–0.966 / 1.196–1.233,
tuned 0.818–0.839 / 0.999–1.036), so it is not recommended.

