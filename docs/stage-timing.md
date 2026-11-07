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
  size and solid gates of every set's first run), `paint` (pointing every
  run at its root, gathering the traced components' runs and painting
  them into the bit plane), `trace` (border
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

Hardware counters per stage (IPC, cache fills and DRAM traffic next to these
analytic bytes) and allocations are in [stage-metrics.md](stage-metrics.md).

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

`--graph tracked` (with `--track-every N`, 8 by default) runs tracked
detection instead: `TrackedTagDetector` called directly as the bare
chain, `eidos:detectors.tracked_detect` (the detector in one node) and the
tracked group, which expands into the tracked stage nodes
([daedalus.md](daedalus.md#tracked-detector-groups)). Every frame's
detections and refined corners are checked exactly against the bare
detector's; the rows `... [full]` and `... [tracked]` split the frames by
plan, `nodes run (count)` is the nodes a tick ran and `graph_overhead per
node run` the overhead divided by them.

On the host (x86, one pinned core, a loaded machine, 36h11 test recording,
2042 frames, companion on, metrics off, two runs; p50 / mean in µs, frames
identical on all 2042):

| | wall | handlers | `graph_overhead` | wall − bare | nodes run |
| --- | --- | --- | --- | --- | --- |
| bare `TrackedTagDetector` | 178–187 / 307–336 | | | | |
| `tracked_detect` (one node) | 180–188 / 304–335 | 175–183 | 2.8 / 3.2–3.3 | 0–1 / 12–14 | 1 |
| tracked group (stage nodes) | 190–204 / 315–353 | 178–191 | 9.9–10.1 / 10.9–12.1 | 11–13 / 23–25 | 7 tracked, 8 full |

The stage nodes add about 7 µs of graph overhead per frame (1.3 µs per
node run) and 3–8 µs of handler framing, 6–8% of the median frame. At
`--metrics detailed` the plan node (change cue included) takes 22–40 µs,
the window search 80–120 µs, decode, validate and refine 10, 3–5 and
23–35 µs on a tracked frame, the loss and update nodes under 1 µs each.

The node-scope allocations the probe reports per tick (a few hundred bytes)
are Daedalus's typed-node input path: the shadow-node baseline of
`crates/daedalus/tests/zero_alloc.rs` allocates the same, and the Eidos
nodes add nothing to it.

## aarch64 board measurements (Cortex-A76, 2.4 GHz, one thread, 2026-10-06)

These are from the full 2042-frame 36h11 test recording, run in two halves on an idle board (performance governor), with musl, NEON + simd, no rayon. Each value is p50 / p99 in ms.

**`-C target-cpu=cortex-a76` against generic `aarch64`.** Outputs are byte-identical (detections, losses, unmatched), but the tuned build is slower:

| | generic | cortex-a76 |
| --- | --- | --- |
| mask | 0.346–0.351 / 0.393–0.402 | 0.359–0.365 / 0.409–0.417 |
| quads | 0.480–0.491 / 0.669–0.696 | 0.484–0.493 / 0.669–0.703 |
| pipeline | 0.944–0.958 / 1.174–1.224 | 0.961–0.975 / 1.196–1.240 |

The pipeline is about 1.7% slower and mask about 4% slower; decode, validate and refine are within noise. Don't set the flag for Eidos: the generic build is the faster one on the Cortex-A76.

**Daedalus graph against bare stages** (generic build, ISP companion present; detections equal on every frame):

| | `graph_overhead` (tick − handlers) | wall − bare |
| --- | --- | --- |
| group `eidos:detectors.apriltag` | 35.0–35.1 / 43.2–49.0 µs | 44 / 80–85 µs |
| per-stage template | 27.4–27.9 / 36.4–40.7 µs | 25–26 / 56–68 µs |

- Per tick: 0 runtime copies, 0 adapters, 4 shared clones, about 6 node-scope allocations (384 B at p50). Those come from Daedalus's typed-node input path, not from Eidos code.
- Without the ISP companion, the software half-size level adds 0.125 / 0.155 ms per frame.

## aarch64 board: the quad stage's tail (2026-10-06)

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


## Full search: branch-free mask rows and a lighter run-quads gather (2026-10-09)

Main 52d0c9e60 against the `fullsearch-speed` branch, outputs unchanged:
detections, losses, unmatched detections and every frame's candidate
quads are byte-identical on the 36h11 test recording in the portable, x86
and NEON builds (3034 of 3149 reference tags found, as before; NEON
checked under qemu, Cortex-A76 timing below).

**What changed.**

- Mask, every build: a radius-3 row no longer decides foreground with a
  branch per pixel anywhere. The portable route (the default build's
  whole row) gives each pixel a 0/1 byte in a loop without branches that
  the compiler vectorises (`window + count / 2 < value * count + (offset
  + 1) * count` in `u16`, the threshold clamped to `0 ..= u16::MAX`),
  packs 64 bytes into a word with one multiply per eight and cuts the
  runs from the word's bits. The x86 and NEON kernels end each row with
  one 16-pixel block that overlaps the interior's end, so only the six
  edge columns are left to the portable code (before, up to 15 interior
  pixels a row went one by one, with a mispredicted branch every few:
  6% of all cycles on the host).
- Mask, NEON: the four 16-pixel masks of a word are packed with three
  pairwise adds (`addp`) instead of two across-vector adds each, a block's
  two compare masks narrow with one unzip, and each eight-lane window sum
  adds seven unaligned column-sum loads instead of three aligned loads and
  their lane extracts (fewer vector operations on a core with two load
  pipes beside two vector pipes, and no read past the row: the extract
  form loaded up to two column sums beyond the slice in a row's last
  block).
- Run quads: the join writes each set's first run to a list, and the size
  and solid gates read those entries (1.4k a frame) instead of every run
  (7.3k); the pass that points every run at its root moves into the
  gather of the traced runs; runs are painted as two OR'd 64-bit words
  without a branch on whether they cross a word.

**Host** (x86-64, one core, a loaded machine: best of four interleaved
rounds of `aruco_video_staged --stage-repeat 4`, ms p50):

| | mask | quads | decode | refine | pipeline |
| --- | --- | --- | --- | --- | --- |
| x86 + simd, main | 0.111 | 0.233 | 0.040 | 0.021 | 0.415 |
| x86 + simd, branch | 0.103 | 0.201 | 0.043 | 0.021 | 0.375 |
| default (portable), main | 0.524 | 0.242 | 0.048 | 0.022 | 0.849 |
| default (portable), branch | 0.152 | 0.201 | 0.043 | 0.021 | 0.433 |

The default build's mask goes from 9.6 M to 2.6 M instructions and from
16k to 4k mispredicted branches a frame, which puts the portable pipeline
within 15% of the x86 one. `aruco_quads_replay` (x86 + simd, per-frame
minimum of three passes, µs p50, sub-steps from the timed build): quads
213 → 185; join 48.9 → 45.7 (it no longer includes the root pass),
bounds 13.8 → 4.0, paint 33.7 → 15.9; trace (70), Douglas-Peucker (47),
hull and extract are unchanged.

**aarch64 board** (NEON + `simd` and the portable default build, both halves of the
36h11 test recording, three interleaved rounds, p50 ms; every step's
detections identical to main):

| Build | mask | quads | pipeline p50 / p99 |
| --- | --- | --- | --- |
| NEON + `simd`, main | 0.317 | 0.391 | 0.829 / 1.021 |
| after the mask rows | 0.266 | 0.394 | 0.783 / 0.970 |
| after the run quads | 0.276 | 0.358 | 0.755 / 0.928 |
| the branch | 0.277 | 0.359 | 0.757 / 0.937 |
| portable, main | 1.101 | 0.394 | 1.618 / 1.847 |
| portable, the branch | 0.400 | 0.359 | 0.880 / 1.058 |

Half A; half B is within 0.02 ms. Full search is 9% faster with NEON and
46% faster in the portable build. The NEON window sums leave the mask flat
against the run-quads step; they stay because they also end the read past
the column sums that the mask-rows step's overlap block made on every row.

**Tried and left out** (no gain on the host, or not exact):

- A join without the merge walk: the touching runs of the row above as
  two popcounts over per-row bitmaps of run starts and ends, and the new
  and one-parent cases joined without a branch. Mispredictions in the
  quad search fell from 6.8k to 3.8k a frame, but the join took 84 µs
  against 49 (65 with hardware popcount): the bitmaps' read-modify-writes
  and popcounts cost more than the mispredictions saved.
- Unchecked reads in the border walks (the bounds checks are predicted;
  the walk is bound by its load-to-load chain), one range check for the
  three window rows, the farthest-pair search of Douglas-Peucker as a
  maximum over ranked keys, and a cheaper clamped-window rule for the edge
  columns: all within noise.
- Batching the runs of a row before appending them: measured no gain on
  the A76 before (see above), so not repeated.
- Jumping along horizontal border stretches with bit scans would save at
  most 28% of the emitting walk's steps (2.5k of 8.9k a frame), less the
  scans: not done.

## Tag tracking: tracked frames against full search

`eidos_detectors::aruco::TrackedTagDetector` (with
`eidos_temporal::TagTracker`) searches the whole frame only on some frames
and, in between, only windows around the tags it tracks. A frame is a full
search on the first frame, every `full_search_every` (N) frames, the frame
after a track was missed (`LossSearch::NextFrame`, the default; `SameFrame`
repeats the missed frame in full instead), when the mean absolute grey
change of pixels sampled every 8 level pixels exceeds `change_threshold`
(24), and on request. A tracked frame thresholds and searches one window
per track: the bounding box of the track's last corners and its
constant-velocity prediction, grown by 16 px (times one plus the frames
missed), half the tag side and 0.75 of the predicted travel, then by a band
of `radius + 2` level pixels, merged with overlapping windows; decode,
validation and refinement run on the window quads.

**The contract against full search.** A window is thresholded in place
(`ArucoMaskPrep::apply_runs_roi_into`) with the full-frame kernels at the
window offset (`window_threshold_offset`, 3 by default; full search keeps
the mask offset, 7), so its pixels at least the radius inside every non-frame
edge threshold exactly as on the full level at that offset, and a quad is
kept only when all its corners lie outside the band. So, on every frame:

- **Valid detections:** every tracked-frame detection is an exact detection
  (same id, bit-identical corners) of a full search on that frame at the mask
  offset or at the window offset. The rule tests quad corners; a connected
  component reaching into the band beyond its quad corners is the one
  theoretical exception. Extra detections against the mask-offset full search
  are counted, not failures (see the window offset section below).
- **Misses:** a tracked tag that stays inside its window is found. A tag
  that left it is missed on that frame and found by the next frame's full
  search (`NextFrame`: missed at most one frame) or by the same frame's
  (`SameFrame`: never missed).
- **New tags** are found by the next full search, at most N − 1 frames after
  they appear, sooner on a loss, a frame change, a request, or when they
  appear inside another track's window. A tag full search sees for fewer
  frames than that can be missed altogether.
- **Capacity:** up to `max_tracks` (32) tags are tracked; more are reported
  on full searches only.
- **Allocation:** none per frame after warm-up, also when tracks start and
  end (`crates/detectors/tests/tracked_tag_detector.rs`, and the Daedalus
  node in `crates/daedalus/tests/zero_alloc.rs`).

**`aruco_video_staged --track`.** Every frame runs the full staged pipeline
(the reference), then one tracked detector per `--full-every N[,N...]` on
the same frame. It prints, per N: misses per tag after the tag was first
reported and the longest miss run, the new-tag latency histogram (frames
from an appearance in full search to the first tracked report) and the
appearances that vanished before being reported, extra detections, the
refined and decoded corner error of matched detections, the full-search
reasons, the window area, and per-frame cost of tracked, full and all
frames, overall and per motion regime. A frame's regime is the fastest
tag motion in the full-search output: the largest corner displacement, in
px/frame, of a tag matched to the previous frame's output (same id,
nearest centre within two sides); `slow` below 5, `medium` below 20, `fast`
from 20 (`--regime-px SLOW,FAST`), `no_pair` when no tag is on both frames.
`--track-check` fails the run on a tracked detection that no full search
(mask or window offset) reports exactly on its frame, on a full-search
detection of an acquired tag that a tracked frame misses while the window
offset's full search finds it, or on a new-tag latency of N or more; extra
detections are counted. `--window-offset O` and `--full-window-pass on|off`
set the window threshold offset and the full-search window pass;
`--track-log OUT.csv` writes one row per frame and N. Window, capacity, loss, cue and prediction parameters have
options (`--help`).

**The 36h11 test recording, 2042 frames 1280x800, host (x86-64, one core, default
scalar build, 2026-10-06).** Full search finds 3531 detections. Every N
passes `--track-check`:

| N | tracked / full frames | full-search reasons (start, schedule, track lost, frame change) | window area per tracked frame | matched | extra | misses after acquisition (longest run) | new-tag latency max (n) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 0 / 2042 | 1, 2041, 0, 0 | | 3531 | 0 | 0 (0) | 0 (271) |
| 4 | 1274 / 768 | 1, 363, 369, 35 | 6.4% of the level | 3448 | 0 | 0 (0) | 3 (243) |
| 8 | 1491 / 551 | 1, 166, 346, 38 | 6.2% | 3361 | 0 | 0 (0) | 7 (221) |
| 16 | 1644 / 398 | 1, 73, 286, 38 | 5.9% | 3204 | 0 | 0 (0) | 15 (180) |

- **Corner error** of every matched detection, refined and decoded: 0.0000
  px at p50, p99 and max (bit-identical corners) for every N.
- The detections tracking does not report are all in the latency window of
  an appearance: the tag reaches the tracked output at the next full search
  (latency ≤ N − 1, most at 0 because a full search was due or a window
  already covered it), or vanishes from full search before it (28, 50 and 91
  appearances for N = 4, 8, 16, mostly 1–2 frames long: the reference
  itself flickers on the 36h11 test recording).
- "Track lost" full searches are frames after full search itself stopped
  seeing a tag (its own flicker), not tracking misses: no tracked tag was
  missed on a frame full search found it.
- With `--loss-search same` (N = 8): 290 tracked passes repeated in full,
  0 extra, 0 misses, latency max 7.

**Per motion regime** (same run; 1859 frames with a pair, motion p50 8.8,
p90 25.8, p99 55.5, max 133 px/frame): 183 `no_pair`, 485 `slow`, 1061
`medium` and 313 `fast` frames. In every regime and for every N: 0 extra
detections, 0 misses after acquisition (longest run 0), corner error 0.0000
px at p50, p99 and max. New-tag latency max (appearances) by the regime of
the appearance frame, the share of full-search frames, and the tracked
detector's cost, ms p50 / p99 (host round 1; full pipeline per regime: no_pair
0.856 / 1.346, slow 0.824 / 1.436, medium 0.841 / 1.404, fast 0.873 /
1.414):

| N | regime | latency max (n) | full-search frames | tracked frames | all frames |
| --- | --- | --- | --- | --- | --- |
| 4 | no_pair | 3 (60) | 117 / 183 | 0.024 / 0.151 | 0.797 / 1.334 |
| 4 | slow | 3 (50) | 164 / 485 | 0.106 / 0.232 | 0.134 / 1.295 |
| 4 | medium | 3 (106) | 353 / 1061 | 0.120 / 0.261 | 0.158 / 1.379 |
| 4 | fast | 2 (27) | 134 / 313 | 0.154 / 0.267 | 0.218 / 1.338 |
| 8 | no_pair | 7 (54) | 98 / 183 | 0.021 / 0.168 | 0.725 / 1.340 |
| 8 | slow | 7 (47) | 105 / 485 | 0.101 / 0.223 | 0.108 / 1.080 |
| 8 | medium | 7 (95) | 253 / 1061 | 0.115 / 0.258 | 0.133 / 1.363 |
| 8 | fast | 5 (25) | 95 / 313 | 0.149 / 0.264 | 0.177 / 1.271 |
| 16 | no_pair | 15 (50) | 86 / 183 | 0.021 / 0.168 | 0.082 / 1.416 |
| 16 | slow | 15 (33) | 75 / 485 | 0.095 / 0.229 | 0.099 / 1.040 |
| 16 | medium | 11 (73) | 157 / 1061 | 0.111 / 0.247 | 0.119 / 1.216 |
| 16 | fast | 8 (24) | 80 / 313 | 0.142 / 0.267 | 0.159 / 1.168 |

Fast motion costs more per tracked frame (larger windows: the margin grows
with the predicted travel) and brings more full searches (tags lost by full
search itself, frame-change cue), but no misses: the windows held every
tracked tag at up to 133 px/frame. `no_pair` frames are mostly frames
around tags appearing or vanishing, where full searches cluster
(start, schedule, loss); a tracked `no_pair` frame with no track searches
nothing. Two more host rounds gave the same accuracy and costs within the
host's noise (round 3 about 20% slower across the board).

**Webcam stills.** The 16h5 webcam cases (`testing/aruco16h5_webcam_cases`,
640x480, shadows and blur) are stills, so they only check the first frame:
`crates/daedalus/tests/aruco_graph.rs` runs each through a fresh tracked
group (a full search, then the same still again as a tracked frame) and
gets exactly the full group's detections both times.

**Host per-frame cost**, ms, p50 / p99 over three interleaved runs (the
tracked detectors run on the same frames after the reference pipeline;
N = 1 is the full search inside the tracked detector):

| | tracked frames | full frames | all frames (mean) |
| --- | --- | --- | --- |
| full staged pipeline | | 0.827–0.838 / 1.249–1.369 | 0.844–0.875 |
| N = 1 | | 0.842–0.846 / 1.310–1.389 | 0.859–0.872 |
| N = 4 | 0.117–0.119 / 0.235–0.256 | 0.843–0.855 / 1.254–1.407 | 0.156–0.161 / 1.066–1.307 (0.400–0.407) |
| N = 8 | 0.110–0.111 / 0.226–0.247 | 0.843–0.845 / 1.300–1.402 | 0.132–0.134 / 1.027–1.276 (0.317–0.320) |
| N = 16 | 0.106–0.107 / 0.225–0.247 | 0.839–0.846 / 1.122–1.358 | 0.118–0.121 / 1.012–1.031 (0.254–0.258) |
| N = 8, same-frame loss | 0.111–0.113 / 0.229–0.264 | 0.896–0.914 / 1.164–1.261 | 0.129–0.132 / 1.105–1.121 (0.315–0.319) |

A tracked frame costs about 13% of a full search (p50), so the mean cost
per frame falls to 46% (N = 4), 37% (N = 8) and 30% (N = 16) of searching
every frame. The p99 of all frames stays that of a full search: the
schedule bounds how often one comes, not its cost. The Cortex-A76 binaries and run
script are prepared (`aruco_video_staged --track --full-every 1,4,8,16` on
each video half); Cortex-A76 numbers are to follow.

## Tag tracking: window threshold offset and the full-search window pass (2026-10-09)

The tracked windows threshold at `window_threshold_offset` (3; full search
keeps the mask offset, 7). The lower offset keeps low-contrast tags that the
offset-7 windows drop. `full_window_pass` (off by default) also searches the
tracks' windows at the window offset on full-search frames and adds the
window quads that repeat no full-search quad, so a held tag does not drop
out on full-search frames.

Host (x86-64, one core, `--features x86,simd`, 2026-10-09) on the 36h11
test recording, 2042 frames, reference v4 (4092 tags), `--loss-full-after 0
--margin-growth-misses 6`, one run per cell. Full search at the mask offset
finds 3531 (the reference's 4092 includes tags it misses); full search at
the window offset finds 3650. `tracked/pipe` is the tracked frames' mean cost
over the same run's full pipeline mean; `full/pipe` the full-search frames'.

| window offset | window pass | N | reference found | extra vs full search | lost (window full search finds it) | lost (it misses too) | flickers | tracked/pipe | full/pipe |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 7 (former) | off | 4 | 3498 | 0 | 0 | 0 | 27 | 0.306 | 1.019 |
| 7 (former) | off | 8 | 3463 | 0 | 0 | 0 | 13 | 0.290 | 1.030 |
| 7 (former) | off | 16 | 3398 | 0 | 0 | 0 | 5 | 0.285 | 1.048 |
| 3 | off | 4 | 3587 | 107 | 0 | 7 | 38 | 0.362 | 1.072 |
| 3 | off | 8 | 3572 | 122 | 0 | 9 | 21 | 0.351 | 1.006 |
| 3 | off | 16 | 3504 | 122 | 0 | 10 | 10 | 0.338 | 1.111 |
| 3 | on | 4 | 3617 | 134 | 0 | 7 | 27 | 0.387 | 1.280 |
| 3 | on | 8 | 3587 | 135 | 0 | 9 | 16 | 0.386 | 1.317 |
| 3 | on | 16 | 3510 | 128 | 0 | 10 | 8 | 0.360 | 1.250 |
| 4 | on | 4 | 3601 | 112 | 0 | 3 | 29 | 0.360 | 1.234 |
| 4 | on | 8 | 3567 | 111 | 0 | 5 | 14 | 0.335 | 1.246 |
| 4 | on | 16 | 3493 | 105 | 0 | 6 | 7 | 0.313 | 1.202 |
| 5 | on | 4 | 3577 | 85 | 0 | 1 | 31 | 0.349 | 1.263 |
| 5 | on | 8 | 3543 | 84 | 0 | 3 | 16 | 0.330 | 1.216 |
| 5 | on | 16 | 3470 | 79 | 0 | 3 | 6 | 0.327 | 1.324 |

- **Check (i):** 0 invalid tracked detections in every run (each one is an
  exact detection of a full search at the mask or the window offset on its
  frame).
- **Check (ii):** the literal form (a full-search detection of an acquired
  tag is lost on a tracked frame) fails at offset 3 with 7 to 10 misses per
  run. Every one of them is a detection that the full search at the window
  offset also misses on that frame, so no held tag is lost to tracking; the
  lower offset itself changes which quads decode. The check now counts only
  the tracking-attributable losses (the window-offset full search finds the
  tag) and reports the rest separately; the count of those is 0 in every run.
- **Extras** (check iii) are counted against the mask-offset full search. At
  offset 3 they are 107 to 135 per run, and reference tags they match are
  included in the recall above. Recall at N = 8 rises from 3463 (offset 7) to
  3572 (offset 3, no pass) and 3587 (offset 3 with the pass), 0 reference-
  unmatched tracked detections. Offset 5 leaves 1 to 2 reference-unmatched
  detections per run (not crop-checked).
- **Flicker**, tags on frames t-1 and t+1 but missing on a full-search frame t
  (N = 8): 13 at offset 7, 21 at offset 3, 16 at offset 3 with the window pass.
  The window pass removes about a quarter of the offset-3 flicker, not all.
- **Cost of the window pass on full-search frames.** Three interleaved rounds
  at N = 8 on one core (host, `taskset -c 7`), full frame / full pipeline of
  the same run: pass off 1.10, 0.94, 1.09; pass on 1.32, 1.35, 1.18. The pass
  adds about a quarter of a full frame (median +0.19 ms absolute, 0.09 to 0.60
  ms over the rounds). The added quads (about 2.3 per full-search frame) are
  mostly decoded and rejected. The tracked frames at offset 3 cost about 18%
  more than at offset 7 (tracked/pipe 0.386 against 0.326 in the same rounds).
- **Decision.** `window_threshold_offset` 3 is the default: about +3% recall at
  N = 8 for about +18% on tracked frames. `full_window_pass` stays off: its
  added cost on full-search frames is not small (aim: about 0.05 ms on the
  aarch64 board, the window pass's cost on tracked frames), and its recall gain at N = 8
  is 15 tags. It is measured in the Cortex-A76 package as its own mode. Offset 7 with
  the pass off reproduces the former tracked detector exactly (3463 at N = 8).

Cortex-A76 numbers are not measured here (the Cortex-A76 package for this change is in
`eidos-session/wo/cm5`, not yet run).

## Tag tracking: the offset-7 retry and the window-only pass (2026-10-09, follow-up)

- **Retry at the mask offset.** A held track whose tracked window gives no
  detection is searched again in its window (widened as recovery widens it)
  at the mask offset (7) before it counts as missed. Daedalus runs the same
  retry in its recovery stage (`TrackWindows.full_mask`).
- **Window-only pass (opt-in).** A track is window-only when its last
  sighting came from a window and no full search has confirmed it
  (`TagTrack::window_only`). On full-search frames only those tracks are
  searched in their predicted windows at the window offset; quads that repeat a
  full-search quad are dropped before decoding. Detector option
  (`full_window_pass`, bench `--full-window-pass on`); not a Daedalus port.

Host, 2042 frames, reference v4 (4092 tags), `--track-check`, k0g6 (one run per
cell; `lost` is the tracking loss, `lost_inherent` the miss the window-offset
full search also has):

| window | window-only pass | N | reference found | lost | lost_inherent | flickers | extra |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 7 | off | 4 / 8 / 16 | 3498 / 3463 / 3398 | 0 | 0 | 27 / 13 / 5 | 0 |
| 3 | off | 4 / 8 / 16 | 3603 / 3587 / 3522 | 0 | 0 | 42 / 22 / 10 | 104 / 117 / 117 |
| 3 | on | 4 / 8 / 16 | 3636 / 3609 / 3535 | 0 | 0 | 30 / 17 / 8 | 133 / 134 / 127 |

- **Check (ii) is literal now:** `lost + lost_inherent` must be 0. It is 0 in every
  row. Before the retry, one miss on the recorded test video's first half at N = 8
  (frame 660, tag 9, an acquired tag seen from frame 569) was a window-offset
  loss the offset-7 full search finds too (`lost_inherent` 1); with the retry it
  is found.
- **The Cortex-A76 timing/check discrepancy** was a classification artefact, not a
  second loss: without `--track-check` the window-offset full search is not run,
  so every acquired miss was counted as `lost`. Unchecked misses are now
  counted as `lost_unclassified`; the checked run is the one that classifies.
- **Cost of the window-only pass on full-search frames** (host, N = 8, three
  interleaved rounds, full frame / full pipeline of the same run): off 1.08,
  0.99, 1.08; on 1.32, 1.37, 1.24. That is about +25 % of a full frame, far above
  the 5–6 % rule, so it stays opt-in. The cost is the per-window search, not the
  decode (dropping the repeated quads did not change it).
- **Retry cost** is not isolated (the retry only runs on frames with a missed
  track; the host timing is too noisy to separate it). Recovery passes per tracked
  frame at N = 8: about 0.40.

## Tag tracking: cheaper track loss (staged recovery)

On the aarch64 board at N = 8, 179 of half A's 270 full searches were track-loss
re-searches (`LossSearch::NextFrame`), and they set the mean cost. On the
36h11 test recording those losses are not tags escaping their windows (no tracked
tag was ever missed against full search): full search itself stopped
seeing the tag. Of the 269 times a tag vanished from full-search output,
259 were inside the frame and 105 came back the next frame, 51 the one
after; only 10 were at the frame edge. So a full search after a loss
almost never finds the tag.

`LossSearch::Recover`, now the default, recovers in stages:

1. **Same frame, lost tracks only:** a widened window
   (`recovery_margin_scale`, 2, times the track's margin) around each
   missed track; the found tracks keep their windows. The window is exact
   like any window, so a tag inside it is found and a tag not found is not
   inside it for full search either.
2. **Next frames:** the missed track keeps the widened window, growing per
   miss.
3. **Escalate** to a full search only after `loss_full_search_after` (K,
   default 1) consecutive *blind* misses. A miss is not blind when the
   recovery window held a candidate quad at the prediction (centre within
   half a side, side ratio 0.6–1.6) that did not decode: full search reads
   the same pixels and fails on the same quad. Misses on full-search frames
   do not count either.
4. **Tracks leaving the frame** (predicted centre outside, or less than
   half the predicted box inside) end at once, with no search
   (`end_tracks_leaving_frame`).

The guarantees hold as before: with K = 1 a tag full search keeps finding
is missed at most one frame (it is inside its recovery window and found the
same frame, or the next frame is a full search), except for a tag that
jumped while an undecodable lookalike quad sat at its prediction; K > 1
allows up to K frames for a tag outside its recovery window.
`aruco_video_staged --track` reports the recovery passes (`research`
frames), what they added, the unreadable-quad misses and the tracks ended
leaving the frame; `--loss-search`, `--recovery-scale`, `--loss-full-after`
and `--end-leaving` set the policy.

**The 36h11 test recording, host, before (`next_frame`, main 624cab4c3) → after
(`recover`, K = 1) and K = 2.** `--track-check ok` on every run: 0 extra
detections, 0 misses after acquisition (longest run 0), corner error
0.0000 px at max, new-tag latency max 3 / 7 / 15 for N = 4 / 8 / 16, in
every motion regime (slow, medium, fast, no_pair).

| N | policy | full searches: total (start, schedule, track lost, frame change) | recovery passes (unreadable misses, tracks ended leaving) | mean ms per frame |
| --- | --- | --- | --- | --- |
| 4 | before | 768 (1, 363, 369, 35) | – | 0.384–0.394 |
| 4 | recover K=1 | 599 (1, 413, 143, 42) | 227 (91, 8) | 0.342–0.345 |
| 4 | recover K=2 | 549 (1, 466, 37, 45) | 259 (101, 8) | 0.326–0.330 |
| 8 | before | 551 (1, 166, 346, 38) | – | 0.301–0.310 |
| 8 | recover K=1 | 376 (1, 188, 142, 45) | 215 (94, 8) | 0.258–0.261 |
| 8 | recover K=2 | 312 (1, 211, 53, 47) | 247 (95, 8) | 0.235–0.239 |
| 16 | before | 398 (1, 73, 286, 38) | – | 0.243–0.250 |
| 16 | recover K=1 | 248 (1, 81, 121, 45) | 187 (85, 8) | 0.204–0.207 |
| 16 | recover K=2 | 187 (1, 99, 39, 48) | 197 (79, 8) | 0.182–0.186 |

Means are ranges over two interleaved rounds; a third round, under a load
spike that hit the `recover` runs, measured 0.423 / 0.316 / 0.251 (K = 1)
and 0.387 / 0.277 / 0.215 (K = 2). Fewer full searches move the schedule
(scheduled searches rise as loss searches no longer reset it), and the
recovery passes found 1–3 tags each run: their value is in proving a tag
absent cheaply, not in finding it.

Per-frame cost, ms p50 / p99 (round 1):

| N | policy | tracked frames | recovery (`research`) frames | full frames |
| --- | --- | --- | --- | --- |
| 4 | before | 0.112 / 0.217 | – | 0.819 / 1.318 |
| 4 | recover K=1 | 0.111 / 0.272 | 0.239 / 0.760 | 0.811 / 1.263 |
| 4 | recover K=2 | 0.111 / 0.277 | 0.235 / 0.711 | 0.808 / 1.010 |
| 8 | before | 0.105 / 0.210 | – | 0.812 / 1.333 |
| 8 | recover K=1 | 0.106 / 0.257 | 0.221 / 0.783 | 0.809 / 1.279 |
| 8 | recover K=2 | 0.104 / 0.252 | 0.218 / 0.829 | 0.811 / 0.992 |
| 16 | before | 0.100 / 0.205 | – | 0.819 / 0.979 |
| 16 | recover K=1 | 0.099 / 0.246 | 0.212 / 0.683 | 0.809 / 1.219 |
| 16 | recover K=2 | 0.097 / 0.238 | 0.225 / 0.796 | 0.809 / 0.993 |

A recovery frame costs about a quarter of a full search. Tracked frames'
p99 rises a little (missed tracks keep widened windows). Matched
detections fall from 3448 / 3361 / 3204 to 3405 / 3303 / 3160 (N = 4 / 8 /
16): with fewer full searches more new tags wait, within N − 1, for the
next one.

## Tag tracking: the reference score and dormant tracks

`aruco_video_staged --track --reference CSV` now scores the tracked
detections against the reference tags exactly as full search is scored
(same id, centre within 0.35 of the tag's side, on the integer quads), and
splits what tracking misses (`--track-misses OUT.csv` lists every case):

- against full search: **latency** (a tag before the tracked detector
  first reported its appearance in full search), **brief** (an appearance
  of 1–2 frames in full search) and **other** (after acquisition, or an id
  twice on a frame);
- against the reference: **detection** (full search misses the tag too)
  and the tracking class of the full-search detection on it.

**Where the gap was** (main 80fe40318, `recover` K = 1, the 36h11 test
recording, 3149 reference tags; full search on every frame finds 3034, the
115 others are detection misses in every row):

| | reference found | tracking misses against full search: latency / brief / other | reference misses: detection / latency / brief / other |
| --- | --- | --- | --- |
| full search every frame | 3034 | 0 / 0 / 0 | 115 / 0 / 0 / 0 |
| N = 4 | 2984 | 71 / 55 / 0 | 115 / 33 / 17 / 0 |
| N = 8 | 2929 | 154 / 74 / 0 | 115 / 81 / 24 / 0 |
| N = 16 | 2823 | 268 / 103 / 0 | 115 / 178 / 33 / 0 |
| N = 8, K = 2 | 2927 | 167 / 87 / 0 | 115 / 82 / 25 / 0 |

There is no `other` miss: once tracking has a tag it never loses it
against full search. The latency misses are not new tags: of the 43
latency appearances at N = 8, 41 are an id full search had seen before,
33 of them within 10 frames and mostly within 50 px of where it was last
seen, all away from the frame edge. They are tags full search itself lost
for a few frames (blur, angle), whose track was dropped after 2 missed
frames, so they waited for the next full search when they came back.

**Dormant tracks.** The cheapest cue for a tag coming back is where it
was. A missed track now stays, dormant, for `max_missed_frames` (now 12,
was 2): its window, widened for the first `margin_growth_misses` (3)
misses and then holding (prediction held `prediction_horizon_frames`, 3,
past the last sighting), is searched every tracked frame, so the tag is
found again the frame it is back. Recovery escalates to a full search once
per loss (at the K-th blind miss), not on every later miss, and the
same-frame recovery pass runs only on a track's first miss. Windows are
exact, so the guarantees hold: `--track-check ok` on every run, 0 extra
detections, corner error 0, no tracked tag missed, latency within N − 1,
in every motion regime.

| | reference found: before → dormant | latency / brief misses against full search: before → dormant | mean cost per frame relative to full search every frame: before → dormant |
| --- | --- | --- | --- |
| N = 4 | 2981 → 3012 | 73 / 72 → 25 / 23 | 0.40 → 0.42 |
| N = 8 | 2927 → 2988 | 153 / 89 → 57 / 37 | 0.29 → 0.33 |
| N = 16 | 2811 → 2966 | 300 / 113 → 98 / 48 | 0.23 → 0.28 |
| N = 8, K = 2 | 2937 → 2984 | 159 / 84 → 77 / 41 | – |

(Before is the same build with `--max-missed 2`; costs are the tracked
detector's mean over the run divided by its full-search-every-frame mean in
the same process, two of three interleaved host rounds, the third on a
loaded host.) Per regime at N = 8 the reference found goes from 764 →
780 slow, 1633 → 1670 medium, 512 → 515 fast and 18 → 23 no_pair. Tracking's
share of the gap to full search falls from 107 to 46 tags (N = 8), 223 to
68 (N = 16) and 53 to 22 (N = 4). Dormant tracks at N = 8 find more
reference tags than before at N = 4 for about 17% less, and at N = 16
more than before at N = 8 for a little less.

Other cues measured: a rotating stripe sweep (one of 8 or 16 horizontal
stripes of the level searched on each tracked frame) won back 22 of 153
latency misses at N = 8 for about 15% more mean cost per frame, since the
tags come back where they were rather than where the sweep is; not kept.
A frame-difference cue fires everywhere on a moving camera (the existing
change measure is 9 grey levels at p50), and a coarse quad cue would cost
about a quarter of a full search per frame; neither was prototyped once
the misses were seen to be returns to the last position.

## Tag tracking: efficiency (change-gated loss escalation)

Ideas measured against the default (dormant tracks, `recover` K = 1) on
the 36h11 test recording, host, reference out of 3149. Cost is the tracked
detector's mean per frame divided by the full staged pipeline's mean in the
same process (three interleaved rounds; the ranges are the rounds). Every
run: `--track-check ok`, 0 extra detections, corner error 0, no tracked tag
missed, latency within N − 1, every motion regime.

| Variant | N = 4 | N = 8 | N = 16 |
| --- | --- | --- | --- |
| default | 3012, 0.435–0.439 | 2988, 0.338–0.343 | 2966, 0.291–0.295 |
| **escalation gated on change ≥ 12 (new default)** | **3019, 0.427–0.430** | **2989, 0.320–0.324** | **2974, 0.266–0.271** |
| escalation gated on change ≥ 16 | 3017, 0.416–0.426 | 3002, 0.312–0.320 | 2953, 0.248–0.264 |
| no loss escalation (K = 0) | 3020, 0.418–0.422 | 3000, 0.310–0.316 | 2964, 0.250–0.258 |
| K = 0 and window growth over 6 misses | 3023, 0.430–0.437 | 3010, 0.325–0.333 | 2992, 0.268–0.276 |

Full searches per run (start, schedule, track lost, frame change):

| Variant | N = 4 | N = 8 | N = 16 |
| --- | --- | --- | --- |
| default | 591 (1, 423, 125, 42) | 371 (1, 174, 151, 45) | 270 (1, 70, 154, 45) |
| gated ≥ 12 | 548 (1, 476, 29, 42) | 305 (1, 222, 37, 45) | 187 (1, 102, 39, 45) |
| K = 0 | 535 (1, 491, 0, 43) | 288 (1, 240, 0, 47) | 165 (1, 116, 0, 48) |

Latency / brief misses against full search: default 25/23, 57/37, 98/48;
gated ≥ 12 18/14, 55/32, 84/46; K = 0 and growth 6 19/14, 43/25, 86/47.

The track-loss full searches were mostly wasted: on the recording a lost
tag is lost to full search as well (blur, angle), and comes back where it
was, which the dormant window catches. Gating the escalation on the frame's
change measure (12, above the recording's median of 9) keeps it where a
tag can actually have escaped (the camera or scene moved) and drops about
three quarters of them. It dominates the default at every N (more tags,
less cost) and is the new default (`loss_escalation_change`). With it,
N = 8 costs what N = 16 used to plus 10%, and N = 4 (3019) costs less than
before.

**Best of both worlds.** ≥ 3000 reference tags at the cost of the former
N = 8 default (0.34) or less: K = 0 at N = 8 (3000, 0.31), the gate at 16
with N = 8 (3002, 0.32), K = 0 and growth 6 at N = 8 (3010, 0.33). None
reached 3000 at the former N = 16 cost (0.29): the best there is K = 0 and
growth 6 at N = 16, 2992 at 0.27. K = 0 drops the loss full search
entirely, so a tag that escapes its recovery window waits for its dormant
window or the next full search; it is not the default.

**On the aarch64 board** (Cortex-A76, NEON + `simd`, both halves of the recording,
three rounds, mean ms per frame for halves a / b; cost against the full
staged pipeline in the same runs, about 0.85 / 0.84 ms; every run
`--track-check ok`):

| Variant | N = 4 | N = 8 | N = 16 |
| --- | --- | --- | --- |
| former (every blind miss escalates) | 3012, 0.407 / 0.407 | 2988, 0.329 / 0.329 | 2967, 0.285 / 0.296 |
| **gated ≥ 12 (default)** | **3019, 0.398 / 0.398** | **2989, 0.314 / 0.314** | **2974, 0.271 / 0.273** |
| K = 0 | 3017, 0.393 / 0.393 | 3001, 0.306 / 0.310 | 2967, 0.254 / 0.270 |
| K = 0 and growth 6 | 3023, 0.408 / 0.404 | 3010, 0.324 / 0.323 | 2994, 0.274 / 0.284 |

Full searches (both halves): former 591 / 372 / 270, gated 548 / 306 /
188, K = 0 165–535 as on the host. The gate's tag counts equal the host's;
K = 0's differ by one to three tags (the NEON change measure sits
differently near the gate). p99 is unchanged (about 1.0 ms, a full-search
frame). Both best-of-both-worlds settings hold on the aarch64 board: K = 0 at N = 8
finds 3001 at 0.31 ms and K = 0 with growth 6 3010 at 0.32 ms, against the
former N = 8 default's 0.33 ms.

Measured and not kept:

- **Dormant windows on alternate frames** (dormant tracks searched every
  second frame): N = 8 2987 at 0.30 against K = 0's 3000 at 0.31; the
  returning tags are missed for a frame each.
- **Adaptive N** (full searches every 16 frames while no track starts or
  ends and the change cue is quiet, else N): on the recording calm
  stretches are short (effective N 6.7 for N = 6, 8.0 for N = 8) and the
  reference score fell (N = 8: 2988 against K = 0's 3000 at similar cost).
- **Partial searches for brief tags:** the brief misses are tags the
  tracked detector never saw (they appear and vanish between two full
  searches), so there is no position to search around but the dormant
  tracks', which already run.

## Tag tracking: the change cue on every frame (2026-10-09)

The frame change cue (`FrameChangeCue`, every frame, full search or tracked)
read every 8th level pixel through `LumaRow::value`, a kind match and a
`Result` per sample. Native rows are now read as slices; other kinds keep the
per-pixel path. The samples, sums and change values are identical, so the
plans and detections are too (`--dump-detections` cmp-identical on both halves
of the recorded test video, default and `--full-window-pass on`). The cue cost
about 20 us a frame on the host, most of the tracked full-search frame's
overhead over the bare full pipeline.

Host (x86-64, `taskset -c 7`, `--features x86,simd`, N = 8,
`--loss-full-after 0 --margin-growth-misses 6`, `--runs 4`, three interleaved
rounds, before = ec02efde3, after = 4db612d4b). Overhead is the full-search
frames' p50 over the same run's bare pipeline p50 (per round, then median):

| half | pass | before overhead | after overhead | full p99 before / after (median) | tracked p99 before / after (median) | all-frames mean before / after (median) |
| --- | --- | --- | --- | --- | --- | --- |
| a | off | +5.8% | +2.3% | 0.666 / 0.611 | 0.224 / 0.179 | 0.261 / 0.231 |
| b | off | +6.5% | +2.5% | 0.771 / 0.628 | 0.198 / 0.178 | 0.254 / 0.223 |
| a | on | +15.8% | +14.1% | 0.744 / 0.835 | 0.213 / 0.183 | 0.244 / 0.224 |
| b | on | +15.4% | +13.4% | 0.656 / 0.737 | 0.173 / 0.160 | 0.222 / 0.208 |

The target (overhead about 3% of the bare pipeline) holds with the pass off.
The pass-on rows keep the window pass's own cost (about 8% of a full frame,
see below); the single-run p99 values are noisy on this shared host (load
about 20 on 24 cores), so read the medians, not one round.

Accuracy, unchanged by the cue (before / after, identical): `--track-check` ok
in every run, lost 0, lost_inherent 0. Reference found, half a / half b: 1416 /
1619 (pass off) and 1417 / 1621 (pass on), against the halves' 1482 and 1667
reference tags. Flickers (N = 8): 10 / 13 (pass off), 7 / 12 (pass on). Extra
detections against full search: 45 / 72 (off), 49 / 80 (on).

**Retry and window-only pass, not changed.** Measured on the same host run:
the offset-7 retry's recovery search costs about 95 us and its decode about
27 us per retry frame (283 on half a). The part a reused offset-3 window could
skip is the vertical box sums (`column_update`), 17 us of the 131 us full-level
mask, so about 4 us per retry. Storing the per-pixel window sums of the
offset-3 pass to reuse them would write more on every tracked frame than the
retry saves, so the retry is unchanged. Retrying on the tracked window instead
of the widened one left the track check at lost 0 and lost_inherent 0, but
reference found fell by 3 (1419 to 1416, half a) and the windows only fell
311 to 298, so it was not adopted. The window-only pass costs about 35 us per
full-search frame on the host (2.1 windows, 7.4k pixels; about 8% of a full
frame), above the 5% aim; the aim would need a stored full-level sum plane,
which costs more than the pass, so `full_window_pass` stays opt-in.
