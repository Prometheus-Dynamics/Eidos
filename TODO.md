# TODO

## Next release (1.0.0)

The feature freeze of 2026-10-27, plus the hardware and GPU additions of 2026-10-30.
Nothing else is added for this release.
Items for later releases go under [Backlog](#backlog).

Board-gated items are marked **[board: name]**.

### 1. Freeze-list items still open

- **CM5: tags + live_map + dense at 120 fps on one core**
  - Why: the product runs 1280x800 at 120 fps on one A76 core, every frame. live_map alone is about 10.4 ms p50, 22.9 ms p90 and 32.6 ms p99 per frame on the CM5, against a budget of 8.33 ms.
  - Done when: an interleaved CM5 run of the shipped graph at 1280x800 (tags + live_map, dense on its configured backend) holds a per-frame p99 of at most 8.33 ms on the vision core. The 5-seed gate also has to hold.
  - Blocked by: the live_map front end and incremental BA (section 2) **[board: CM5]**.
- **Mapper robustness to tag-placement timing**
  - Why: sub-0.1 px corner changes swing the mapper's output. It is chaotic across noise seeds.
  - Done when: the 5-seed gate's worst-seed spread on all, off400, off1200, t300 and synth narrows against the baseline, without a worse median. The before and after numbers are recorded in the CHANGELOG.
  - Blocked by: nothing (not started).
- **Dense keyframe rate at 3 to 4 times the current rate**
  - Why: the CM5 keyframe is about 700 ms of CPU, roughly one keyframe every 4 s at a 2 ms budget.
  - Done when: `dense_map_node_bench` on the CM5 at the shipped config shows at least 3 times the keyframes per second of dev 4b5d5dc2, with the dense quality gate holding (synth accuracy and completeness, and mesh deltas on the recording).
  - Blocked by: the GPU dense sweep and TSDF (section 2) **[board: CM5]**.
### 2. Hardware support and GPU

- **live_map map-guided tracking front end**
  - Why: frame-to-frame LK with a forward-backward check plus full-frame replenish is about 6.3 ms of the CM5 median and the p90 spikes. Every tuning of it failed the gate.
  - Done when: the 5-seed gate holds on all, off400, off1200, t300 and synth (median and worst); the relocalization checks hold (WM 0, WF 0, TL first frame at most 348, turnaway about 3.2 cm with 5 jumps); and the old LK front end is deleted. The CM5 per-frame p50, p90 and p99 are reported.
  - Blocked by: nothing (prototype under test) **[board: CM5 timing]**.
- **Incremental window BA**
  - Why: the window BA runs 8 fresh iterations, about 8.6 ms in one frame on the CM5 when it runs. Spreading it over frames failed the gate (apply lag).
  - Done when: no frame carries more than about 1 ms of BA on the CM5, with the 5-seed gate and the relocalization checks holding.
  - Blocked by: the live_map front end (same files).
- **GPU backend (wgpu), M0: Daedalus GPU node smoke test**
  - Why: data-parallel stages run off the vision core. It is an explicit backend, like neon, simd and rvv. The consumer selects CPU or GPU per op through config.
  - Done when: dispatch, upload and readback costs are measured on desktop GPUs and on V3D, and `explain_plan` shows the expected transfer edges.
  - Blocked by: the Daedalus V3D bench **[board: CM5]**.
- **GPU backend, M1: dense plane sweep on the GPU**
  - Done when: depth is within 1 plane step on at least 99% of valid pixels against CPU; mesh p99 is at most 1 cm; synth accuracy and completeness are within 1 point; and there is no CPU to GPU to CPU round trip in `explain_plan`. The CM5 numbers for CPU removed and GPU time per keyframe are reported.
  - Blocked by: Daedalus `GpuStorage`, `GpuSubmission` and `read_buffer_into` **[board: CM5]**.
- **GPU backend, M2: TSDF integration on the GPU**
  - Done when: the same gate as M1 holds and the volume stays resident across ticks.
  - Blocked by: M1.
- **GPU backend, conformance harness**
  - Why: every op runs on every backend (scalar, NEON, RVV, GPU) against the scalar reference, with per-op tolerances, so backends cannot drift.
  - Done when: the harness runs in targeted CI, GPU cases skip cleanly without an adapter, and dense is its first user.
  - Blocked by: M0.
- **GPU backend, further data-parallel ops**
  - Why: per-pixel filters, thresholds, box sums, resampling, warps, census and corner response.
  - Done when: each op has a GPU implementation that passes the harness, with CM5 timing, in the order of the op list (`docs`, written after M0).
  - Blocked by: M0 dispatch-overhead numbers **[board: CM5]**.
- **GPU backend, Mali (Rockchip)**
  - Done when: the conformance harness and the dense gate pass on Mali, and per-camera CPU and GPU figures are reported for each module.
  - Blocked by: a Rockchip board and the Daedalus Mali driver path **[board: Rockchip]**.
- **RVV backend, remaining kernels**
  - Why: the K230D (C908 at 1.6 GHz, VLEN 128) has no compute GPU, so it runs CPU plus RVV.
  - Remaining: the radius-5 compact row, `farthest_point_pair`, and the LK and feature kernels for live_map.
  - Done when: each kernel is bit-exact against scalar under qemu at VLEN 128, 256 and 512 (V on and V off), and the tracked signature is unchanged.
  - Blocked by: nothing for the kernels. Timing needs **[board: K230D]**.
- **K230D RAM fit**
  - Why: Eidos has about 55 MiB of a 128 MB system. Tags + live_map start near 33 MB and grow about 1.3 KB per frame.
  - Done when: a session of at least 20 minutes on the K230D stays under budget with a flat RSS slope on revisits.
  - Blocked by: the map point budget and trajectory corrections (below) **[board: K230D]**.
- **Map point budget**
  - Why: map points grow about 4 per frame (about 0.6 KB per frame) and never retire.
  - Done when: a spatial cell budget (evicting the least observed point no live track uses) gives a flat point count on the 36,756-frame revisit input, and the 5-seed gate and relocalization checks hold.
  - Blocked by: the live_map front end (same files).
- **Trajectory hand-off with corrections**
  - Why: the mapper keeps every frame's pose and covariance (about 0.4 KB per frame) for loop corrections and the snapshot.
  - Done when:
    - a new keyed port carries per-frame poses and `{epoch, from_seq, to_seq, transform, revision}` corrections, and the snapshot carries no trajectory;
    - per-frame covariance history is bounded to the window;
    - the old port stays until HeliOS switches.
  - Blocked by: the map point budget, in order.
- **Dense chunk follow-up: delete the full-mesh port**
  - Why: the `mesh` port keeps the frozen geometry, so dense memory is not bounded.
  - Done when: `mesh` and the frozen storage are removed, and dense RSS is bounded by the current submap on the long input.
  - Blocked by: HeliOS confirming that `mesh` is unused.
- **Dense chunk emit cost on the CM5**
  - Done when: the per-emit transform pass is timed with an interleaved A/B of db931374 against its parent.
  - Blocked by: **[board: CM5]**.
- **Rockchip tiers (RK3576, RK3588S, RK3562, RK3566)**
  - Why: per-camera CPU and RAM figures decide the product tiers. The RK3562 and RK3566 are in-order Cortex-A55 cores, and the NEON kernels were tuned on the A76.
  - Done when: per-frame timing and RAM figures exist for each module on the CI dev board.
  - Blocked by: **[board: Rockchip]**.
- **Full backend coverage across every SIMD backend**
  - Why: user decision (2026-10-30). No half implementations: every op with a SIMD kernel on one arch gets one on the others where the hardware allows (scalar, x86 SIMD, aarch64 NEON, armv7 NEON, RVV, GPU).
  - Done when:
    - the conformance harness lists every op against every backend, each cell either passing or marked impossible with a reason;
    - the benches route matrix has no `gap` cells.
  - Blocked by: the conformance harness (GPU M0).
- **armv7 NEON backend for Flame (RV1106G2, Cortex-A7)**
  - Why: Flame is a 32-bit armv7 target, and the current NEON kernels are aarch64 only. It is in this release (user decision 2026-10-30).
  - Done when:
    - the armv7 build passes its tests under qemu-arm with NEON on and off;
    - the kernels match scalar in the conformance harness;
    - the tracked aruco signature is unchanged;
    - per-frame timing is measured on Flame.
  - Blocked by: nothing for the build and kernels **[board: Flame]** for timing.
- **CM5 speed sweep for tag detection**
  - Why: to predict tag-detection speed on weaker cores (A55, A53, A7, C908) before the boards exist.
  - Done when: Raze #1 at 1280x800 with tags in view gives per-frame p50 and p99 for:
    - NEON on vs scalar;
    - CPU pinned at about 1.0, 1.5 and 2.4 GHz (cpufreq);
    - tracked vs full search;
    - 1 thread.
    It also gives a model, ms per frame ≈ f(clock, SIMD, search mode), written down and applied to the A55, A53, A7 and C908 targets.
  - Blocked by: **[board: CM5]** (Raze #1 is back after the SystemCore power cycle).

### 3. Release mechanics

- **Version**
  - Why: the release is Eidos 1.0.0 (user decision 2026-10-30). Dev reads 1.0.1-dev today.
  - Done when: `version` reads 1.0.0 in the workspace and every crate at release, with no `version=` on the Daedalus or Styx git deps.
  - Blocked by: sections 1 and 2.
- **CHANGELOG**
  - Done when: the Unreleased section becomes `[1.0.0]` with the date, and every entry carries its measured numbers.
  - Blocked by: sections 1 and 2.
- **Gates**
  - Done when:
    - full CI is green on the release commit;
    - the 5-seed gate is recorded against the release baseline;
    - the tracked aruco signature is 3541/3501/150;
    - the dense quality gate holds;
    - the CM5 per-frame timing of the release is recorded.
  - Blocked by: sections 1 and 2 **[board: CM5]**.
- **API dedup and review**
  - Why: the GPU and RVV additions and the new ports must not duplicate APIs.
  - Done when: the public-API audit (the 2026-10-29 method) is rerun with no new duplicates, and HeliOS compiles against the release commit.
  - Blocked by: sections 1 and 2.
- **Merge and tag**
  - Done when: dev is merged to main and tagged `v1.0.0`, once the whole feature push is done.
  - Blocked by: everything above.

## Backlog

- Triangulation tail: about 10% of first-pass points reproject 11 to 22 px off on later passes. This is an accuracy item.
- Descriptor linking at track birth: t300 improved from 6.8 to 5.2 cm median, but it failed on jumps in `all` and off1200. Revisit it as an accuracy idea.
- Dense allocation band of 0.08: 15% fewer blocks, and 3.5% of vertices move beyond 2 cm.
- Packing the sweep's census planes: about 2.4 MiB.
