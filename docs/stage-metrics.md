# Stage metrics: IPC, memory traffic and allocations per stage

Before Eidos targets MCUs and weaker SoCs, each stage's cost has to be known in
terms that carry over to them: instructions and cycles (IPC), the bytes a stage
moves through the cache hierarchy and from DRAM next to the bytes it needs, and
its heap allocations. A stage that saturates memory bandwidth hides behind wall
time on a fast core and dominates on a narrow bus. This page is the harness and
the measurements; it does not change any stage. The byte audit it extends is the
`read_bytes` / `written_bytes` of the ArUco stage records
([stage-timing.md](stage-timing.md#record-format-jsonl-version-1)).

## Harness

| Piece | Where | What |
| --- | --- | --- |
| Stage boundaries | `eidos_core::stage_probe` (feature `stage-probe`) | `enter` / `leave` / `StageScope` at the pipelines' stages. Off (every library build), they are empty inline functions and a zero-sized guard: no code, no behaviour change. |
| Counters | `eidos-benches` `stage_metrics::perf_counters` | One `perf_event_open` group per thread, user mode only. This file is the whole counter backend; a Lemnos perf-counter API replaces it alone. |
| Meter | `eidos-benches` `stage_metrics` | Installs the probe, keeps the stage stack, attributes counters to each stage path (`self` = minus child stages, `incl` = all of it), counts allocations with a counting global allocator (calls and requested bytes, as the zero-allocation tests count), takes the analytic bytes a bench declares. |
| Benches | `tag_compare_bench`, `live_map_replay`, `dense_map_replay` | `--stage-metrics OUT.csv` with the `stage-metrics` feature (Linux). |
| Bandwidth reference | `stream_bandwidth` | One core's copy / read / write GB/s on 128 MiB buffers. |
| Runner, tables | `scripts/stage-metrics.sh`, `scripts/stage_metrics_table.py` | Runs all of the above on one pinned core (POSIX sh: host and busybox board), one Markdown table per run. |

The feature is bench-only: `eidos-benches/stage-metrics` turns on
`eidos-core/stage-probe` and the optional `libc` dependency. No library crate
depends on either, and the default build stays portable and dependency-free.

```sh
cargo build --release -p eidos-benches --features stage-metrics,graph,x86,simd \
    --bin tag_compare_bench --bin live_map_replay --bin dense_map_replay --bin stream_bandwidth
BIN=target/release OUT=metrics/stage PIN="taskset -c 6" TAG_REC=recording_1280x800.raw \
    C1080=main-1920x1080/frames.raw C4K=main-3840x2160/frames.raw \
    REC=recording_1280x800.raw INTRINSICS=video_map_v3.json DENSE_MAP=live_all.json \
    scripts/stage-metrics.sh
```

### Stage boundaries

- **Tags** (`eidos-detectors`, the tracked detector the benches ship): `tag.plan`
  (change cue and plan), `tag.mask`, `tag.quads`, `tag.decode`, `tag.validate`,
  `tag.refine`, `tag.update`, inside the passes `tag.windows`, `tag.coarse`
  (with `tag.coarse level`, its downscale), `tag.fine windows`, `tag.fine band` and
  `tag.probation`. The full search runs directly in `tag.detect`.
  `tag_compare_bench` adds `tag.frame`, `tag.level` (the half-size box level) and
  `tag.detect`.
- **live_map** (`eidos-mapping`): the mapper's own stage log. Each
  `StageLog::start(name)` is a stage's begin edge and its `add` the end edge, so the
  stages are those of `--stage-csv`, unprefixed (`frame+level`, `tag detect`,
  `LK scouts`, `pose solve`, ...); `map optimize` holds `map views`.
  `live_map_replay` adds `map.levels` (its box pyramid) and `map.process`.
- **dense** (`eidos-depth`): the plane sweep's stage clock (`sweep.reference`,
  `sweep.planes`, `sweep.aggregate`, ... as `PlaneSweep::stage_ms`; a run of
  units of one stage is one probe stage). `dense_map_replay` adds
  `dense.keyframe` and its heap-tallied steps (`read frame`, `sweep`,
  `consistency`, `integrate`, ...).

A stage whose leave is skipped (an early return) is dropped from the table and
its counts stay in its parent's `self`. A leave without an enter is ignored.

### What the counters mean

| Column | x86_64 (AMD Zen 3) | aarch64 (Cortex-A76) |
| --- | --- | --- |
| instructions, cycles | generic events, user mode | generic events, user mode |
| L1 fill | `ls_any_fills_from_sys` (0x44/0x5f) x 64 B | `L1D_CACHE_REFILL` (0x03) x 64 B |
| L2 fill | not counted | `L2D_CACHE_REFILL` (0x17) x 64 B |
| DRAM rd | `ls_any_fills_from_sys` from DRAM (0x44/0x48) + `l2_pf_miss_l2_l3` (0x72/0xff), x 64 B | `L3D_CACHE_REFILL` (0x2a) x 64 B |
| L2 wb | not counted | `L2D_CACHE_WB` (0x18) x 64 B |
| needed rd / wr | the bench's analytic bytes: pixels a full pass must touch once | same |
| DRAM GB/s | (DRAM rd + L2 wb) / the stage's wall time | same |

- Counting is user mode only (`exclude_kernel`), so `perf_event_paranoid` 2
  allows it unprivileged. Each boundary is one `read` of the group, whose kernel
  time is not counted; the cost of an empty enter/leave pair is printed under
  each table.
- On x86 the DRAM column misses write-backs (Zen 3 has no core event for
  them) and the L2 prefetcher's reads that only fill L2 are in it through
  `l2_pf_miss_l2_l3`. On the A76, `L3D_CACHE_REFILL` counts this core's L3
  misses (the CM5's 2 MB shared L3), demand and prefetch.
- The benches copy each input frame into a pooled buffer before the frame's
  stages start (as the timing runs do), so the frame is in cache when the level
  reads it: DRAM bytes are those the stages pull beyond that.
- GB/s is against `stream_bandwidth`'s copy on the same machine, counted as
  STREAM counts it (read + write bytes, not the write-allocate read).

## Measurements (2026-11-07)

- **CM5:** Raze #2, image 2026.2.0-dev.993, kernel 7.2.9-v8-16k, `armv8_cortex_a76`
  PMU (all seven events in one group), `perf_event_paranoid` 2, CPU 3 pinned,
  performance governor, vision engine stopped. aarch64 musl static, generic CPU,
  `stage-metrics,graph,neon,simd`. `stream_bandwidth` copy 11.5-12.8 GB/s over
  the slots (read 14.1, write 10.8); the tables use 11.6.
- **x86:** AMD Ryzen 9 5900XT (Zen 3), one pinned core of a heavily loaded host,
  `stage-metrics,graph,x86,simd`; NMI watchdog on, the five events still fit.
  Copy 8.4-10.5 GB/s (best of 10, the load moves it); the tables use 10.5. Host
  wall times are inflated by the load; counts (instructions, IPC, bytes) are the
  part to read.
- Detections are the same on both machines (recording tracked 3681, corpus
  1815, 4K corpus 1855, 4K sequence 2123); the boundaries touch no control flow.
- One probe enter/leave pair costs 786 user instructions and 1.2 µs on the CM5
  (821 and 3-10 µs on the loaded host). The tag frame has about 30 boundaries,
  so the CM5 tracked p50 reads 0.60 ms with the probe; counts inside the stages
  are unaffected.
- Columns: per frame (image, or keyframe for dense), `self` counts aggregated
  over every path ending in the stage (`tag.mask` under the full search, the
  windows, the coarse pass and the band). Stages under 1% of the run are left out.
  **CM5 beyond L2** is L3D_CACHE_REFILL + L2D_CACHE_WB, lines leaving or entering
  L2 from L3 or DRAM: an upper bound on DRAM traffic, since the 2 MB L3 catches
  part of it (it is why the 1280x800 level shows 116% of stream: its frame was
  just copied and sits in L3; at 4K, where the 8 MB frame cannot, the level's L3
  refills are 8.31 MB against 8.29 MB needed). **x86 DRAM rd** is reads only.

### Tags: tracked recording, 1280x800 (2042 frames)

The shipping stream path; `needed` for the level is the frame read once and the quarter-size level written once, for the mask the searched level, coarse and frame-window pixels.

| stage | CM5 ms | share | CM5 IPC | x86 IPC | CM5 beyond L2 (L3 refill + L2 wb) | x86 DRAM rd | needed rd / wr | CM5 GB/s (of 11.6) | x86 GB/s (of 10.5) | allocs (alloc B) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| tag.quads | 0.203 | 33% | 2.19 | 1.62 | 369.10 kB | 210.40 kB | - | 1.82 (16%) | 0.41 (4%) | 0.1 (1.15 kB) |
| tag.mask | 0.154 | 25% | 2.45 | 1.88 | 271.17 kB | 41.91 kB | 120.02 kB / 0 B | 1.76 (15%) | 0.14 (1%) | 0.0 (45 B) |
| tag.level | 0.108 | 17% | 1.26 | 0.55 | 1.45 MB | 341.00 kB | 1.02 MB / 256.00 kB | 13.43 (116%) | 1.06 (10%) | 0.0 (0 B) |
| tag.decode | 0.061 | 10% | 1.35 | 1.16 | 161.36 kB | 57.64 kB | - | 2.66 (23%) | 0.28 (3%) | 0.0 (2 B) |
| tag.refine | 0.047 | 8% | 2.27 | 2.15 | 22.86 kB | 2.47 kB | - | 0.49 (4%) | 0.02 (0%) | 0.0 (0 B) |
| tag.plan | 0.016 | 3% | 1.64 | 1.47 | 115.06 kB | 7.60 kB | - | 7.08 (61%) | 0.19 (2%) | 0.0 (0 B) |
| tag.windows | 0.007 | 1% | 0.81 | 0.35 | 10.31 kB | 2.51 kB | - | 1.42 (12%) | 0.06 (1%) | 0.0 (0 B) |

### Tags: tracked sequence, 3840x2160 (600 frames)

The rendered 4K room sequence of the NAPA comparison.

| stage | CM5 ms | share | CM5 IPC | x86 IPC | CM5 beyond L2 (L3 refill + L2 wb) | x86 DRAM rd | needed rd / wr | CM5 GB/s (of 11.6) | x86 GB/s (of 10.5) | allocs (alloc B) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| tag.level | 1.188 | 45% | 0.89 | 0.23 | 10.04 MB | 16.45 MB | 8.29 MB / 2.07 MB | 8.45 (73%) | 3.03 (29%) | 0.0 (0 B) |
| tag.mask | 0.606 | 23% | 2.44 | 1.52 | 2.15 MB | 718.60 kB | 620.07 kB / 0 B | 3.55 (31%) | 0.59 (6%) | 0.0 (425 B) |
| tag.quads | 0.337 | 13% | 2.14 | 1.47 | 659.22 kB | 532.09 kB | - | 1.96 (17%) | 0.59 (6%) | 0.3 (10.60 kB) |
| tag.refine | 0.231 | 9% | 2.07 | 1.89 | 174.82 kB | 85.09 kB | - | 0.76 (7%) | 0.11 (1%) | 0.0 (1 B) |
| tag.decode | 0.112 | 4% | 1.13 | 0.79 | 341.15 kB | 168.15 kB | - | 3.04 (26%) | 0.28 (3%) | 0.0 (79 B) |
| tag.plan | 0.089 | 3% | 2.09 | 0.87 | 630.71 kB | 433.36 kB | - | 7.06 (61%) | 1.14 (11%) | 0.0 (0 B) |
| tag.coarse level | 0.031 | 1% | 0.93 | 0.24 | 265.11 kB | 326.53 kB | - | 8.67 (75%) | 2.86 (27%) | 0.0 (1.73 kB) |

### Tags: corpus 1920x1080, full search (1000 images)

NAPA's corpus, `--mode full` (a still per frame: full search and coarse pass).

| stage | CM5 ms | share | CM5 IPC | x86 IPC | CM5 beyond L2 (L3 refill + L2 wb) | x86 DRAM rd | needed rd / wr | CM5 GB/s (of 11.6) | x86 GB/s (of 10.5) | allocs (alloc B) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| tag.quads | 0.903 | 36% | 2.22 | 1.67 | 1.55 MB | 1.09 MB | - | 1.71 (15%) | 0.41 (4%) | 0.1 (6.68 kB) |
| tag.mask | 0.567 | 23% | 2.57 | 2.05 | 1.08 MB | 212.60 kB | 648.00 kB / 0 B | 1.91 (16%) | 0.18 (2%) | 0.0 (1.00 kB) |
| tag.decode | 0.422 | 17% | 1.45 | 0.96 | 924.46 kB | 535.84 kB | - | 2.19 (19%) | 0.22 (2%) | 0.0 (31 B) |
| tag.level | 0.286 | 12% | 0.94 | 0.30 | 2.72 MB | 2.21 MB | 2.07 MB / 518.40 kB | 9.52 (82%) | 1.89 (18%) | 0.0 (0 B) |
| tag.refine | 0.162 | 7% | 1.84 | 1.66 | 208.61 kB | 85.41 kB | - | 1.29 (11%) | 0.12 (1%) | 0.0 (1 B) |
| tag.coarse level | 0.073 | 3% | 0.97 | 0.27 | 595.08 kB | 629.19 kB | - | 8.15 (70%) | 2.11 (20%) | 0.0 (130 B) |
| tag.plan | 0.027 | 1% | 1.89 | 1.16 | 216.70 kB | 38.22 kB | - | 8.08 (70%) | 0.53 (5%) | 0.0 (0 B) |

### Tags: corpus 3840x2160, full search (1000 images)

The 4K corpus of the NAPA comparison.

| stage | CM5 ms | share | CM5 IPC | x86 IPC | CM5 beyond L2 (L3 refill + L2 wb) | x86 DRAM rd | needed rd / wr | CM5 GB/s (of 11.6) | x86 GB/s (of 10.5) | allocs (alloc B) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| tag.quads | 3.021 | 37% | 2.15 | 1.70 | 7.32 MB | 4.91 MB | - | 2.42 (21%) | 0.56 (5%) | 0.2 (25.79 kB) |
| tag.mask | 1.938 | 24% | 2.54 | 1.93 | 5.21 MB | 2.10 MB | 2.59 MB / 0 B | 2.69 (23%) | 0.55 (5%) | 0.0 (4.02 kB) |
| tag.decode | 1.334 | 16% | 1.44 | 1.09 | 2.84 MB | 1.58 MB | - | 2.13 (18%) | 0.23 (2%) | 0.0 (249 B) |
| tag.level | 1.204 | 15% | 0.87 | 0.28 | 10.05 MB | 15.28 MB | 8.29 MB / 2.07 MB | 8.35 (72%) | 2.85 (27%) | 0.0 (0 B) |
| tag.coarse level | 0.304 | 4% | 0.88 | 0.24 | 2.75 MB | 3.50 MB | - | 9.05 (78%) | 2.12 (20%) | 0.0 (518 B) |
| tag.refine | 0.235 | 3% | 1.39 | 1.37 | 543.69 kB | 271.67 kB | - | 2.31 (20%) | 0.29 (3%) | 0.0 (1 B) |
| tag.plan | 0.090 | 1% | 2.09 | 1.01 | 600.66 kB | 395.37 kB | - | 6.70 (58%) | 1.17 (11%) | 0.0 (0 B) |

### live_map: recording 1280x800 (700 frames)

Known intrinsics (`video_map_v3.json`), fisheye. `map.levels` is the bench's own box pyramid (its allocations are the bench's); `map.process` is the mapper outside its logged stages.

| stage | CM5 ms | share | CM5 IPC | x86 IPC | CM5 beyond L2 (L3 refill + L2 wb) | x86 DRAM rd | needed rd / wr | CM5 GB/s (of 11.6) | x86 GB/s (of 10.5) | allocs (alloc B) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| pose solve | 1.749 | 16% | 1.41 | 1.30 | 664.14 kB | 309.30 kB | - | 0.38 (3%) | 0.13 (1%) | 64.4 (73.63 kB) |
| map.levels | 1.625 | 14% | 3.16 | 2.34 | 3.62 MB | 2.93 MB | - | 2.23 (19%) | 2.06 (20%) | 8.0 (1.70 MB) |
| new corners | 1.527 | 14% | 2.39 | 1.90 | 1.21 MB | 391.13 kB | - | 0.79 (7%) | 0.22 (2%) | 18.2 (9.07 kB) |
| LK forward | 1.504 | 13% | 2.15 | 1.84 | 3.34 MB | 1.17 MB | - | 2.22 (19%) | 0.41 (4%) | 0.1 (949 B) |
| LK backward | 1.360 | 12% | 2.27 | 2.01 | 2.86 MB | 872.07 kB | - | 2.10 (18%) | 0.35 (3%) | 9.8 (3.68 kB) |
| map track | 0.712 | 6% | 1.90 | 1.69 | 622.53 kB | 365.50 kB | - | 0.87 (8%) | 0.31 (3%) | 5.0 (3.90 kB) |
| BA solve | 0.552 | 5% | 2.35 | 2.19 | 2.29 MB | 191.97 kB | - | 4.15 (36%) | 0.27 (3%) | 0.0 (70 B) |
| map update | 0.394 | 4% | 0.82 | 0.47 | 2.75 MB | 2.49 MB | - | 6.99 (60%) | 3.36 (32%) | 0.3 (5.40 kB) |
| LK scouts | 0.392 | 3% | 1.93 | 1.61 | 1.56 MB | 822.95 kB | - | 3.98 (34%) | 0.99 (9%) | 0.0 (0 B) |
| frame+level | 0.336 | 3% | 0.32 | 0.16 | 2.30 MB | 2.05 MB | - | 6.84 (59%) | 3.57 (34%) | 0.0 (969 B) |
| tag.quads | 0.220 | 2% | 2.06 | 1.65 | 430.97 kB | 292.63 kB | - | 1.96 (17%) | 0.75 (7%) | 0.3 (3.95 kB) |
| map.process | 0.213 | 2% | 1.06 | 0.64 | 772.60 kB | 343.86 kB | - | 3.63 (31%) | 0.77 (7%) | 20.6 (4.06 kB) |
| tag.mask | 0.159 | 1% | 2.38 | 1.82 | 314.62 kB | 61.81 kB | - | 1.98 (17%) | 0.31 (3%) | 0.0 (274 B) |
| BA graph | 0.149 | 1% | 1.25 | 0.83 | 925.35 kB | 630.60 kB | - | 6.23 (54%) | 2.40 (23%) | 3.6 (11.76 kB) |

### dense: recording 1280x800 (109 keyframes; per keyframe)

`dense_map_replay` defaults on the first 700 frames, CPU sweep. The whole sweep (`sweep` inclusive of its stages) moves 462 MB a keyframe beyond L2 on the CM5 (157 ms, 2.9 GB/s, 25% of stream) and reads 180 MB a keyframe from DRAM on x86, against 0.77 MB needed (the key and neighbour images in, the depth map out): the cost volume does not fit L2. `sweep.coarse` makes 529 allocations a keyframe (305 kB), inside `sweep`.

| stage | CM5 ms | share | CM5 IPC | x86 IPC | CM5 beyond L2 (L3 refill + L2 wb) | x86 DRAM rd | needed rd / wr | CM5 GB/s (of 11.6) | x86 GB/s (of 10.5) | allocs (alloc B) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| sweep.planes | 126.021 | 46% | 2.61 | 2.04 | 410.48 MB | 134.24 MB | - | 3.26 (28%) | 0.59 (6%) | 1.1 (10.22 kB) |
| integrate | 114.084 | 41% | 1.81 | 1.82 | 43.57 MB | 34.65 MB | - | 0.38 (3%) | 0.19 (2%) | 91.9 (6.25 MB) |
| sweep.aggregate | 16.811 | 6% | 3.10 | 1.99 | 23.53 MB | 20.44 MB | - | 1.40 (12%) | 0.59 (6%) | 0.2 (109.47 kB) |
| sweep.pick | 7.400 | 3% | 2.49 | 2.15 | 14.54 MB | 8.50 MB | - | 1.97 (17%) | 0.78 (7%) | 0.0 (0 B) |
| sweep.output | 3.954 | 1% | 1.50 | 1.25 | 6.22 MB | 4.85 MB | - | 1.57 (14%) | 0.79 (8%) | 0.1 (5.61 kB) |
| sweep | 0.100 | 0% | 0.89 | 1.43 | 698.73 kB | 592.57 kB | 190.24 kB / 576.00 kB | 7.01 (60%) | 1.74 (17%) | 1.4 (12.49 kB) |

## Closest to bandwidth-bound

Ranked by the CM5's traffic beyond L2 against its stream copy, with low IPC as
the second sign:

1. **`tag.level`** (the half-size box level, `with_box_pyramid_in`): 72-82%
   of stream at 1080p and 4K, IPC 0.87-0.94 (x86 0.23-0.30, DRAM reads twice the
   frame at 4K). It moves the frame once at the speed of memory: on a narrower bus
   it scales with the bus, not the core. An ISP companion level removes it.
2. **`tag.coarse level`** (the quarter-size downscale of the coarse pass): 70-78%,
   IPC 0.9.
3. **`tag.plan`** (the change cue reading the level): 58-70%, though small (0.02-0.09 ms).
4. **live_map `map update`, `frame+level`, `BA graph`**: 54-60%, IPC 0.3-1.25;
   `frame+level` is the mapper's level build, `map update` and `BA graph` walk the map.
5. **dense `sweep.planes`**: 28% of stream but 410 MB a keyframe beyond L2
   (334 MB of it L2 write-backs) for 0.77 MB of input and output; IPC 2.6 keeps it
   compute-bound on the A76, and it is the stage a smaller L2 or a narrower bus hits
   first. `read frame` (halving the input) is at 42%.

Everything else (mask, quads, decode, refine, LK, pose solve, BA solve, integrate)
runs at IPC 1.4-3.1 and under 36% of stream: compute-bound on both machines.

Allocations per frame are zero in steady state on the tag path (quads grow
their scratch on new maxima: 0.1-0.4 calls a frame over a corpus). live_map
allocates in `pose solve` (64 calls, 74 kB a frame), `map.process` outside the
logged stages (21), `new corners` (18), `scout pose` (12), `LK backward` (10)
and `map track` (5); dense in `integrate` (92 calls, 6.3 MB a keyframe) and
`sweep.coarse` (529 calls, 305 kB a keyframe).
