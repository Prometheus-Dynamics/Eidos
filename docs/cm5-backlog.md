# CM5 measurement backlog

Board timings measured on a single Cortex-A76 core (CPU 3, `performance` governor @ 2.4 GHz, `aarch64-unknown-linux-musl` `--release --features neon,simd,graph,eidos-mapping/stage-trace`) using [`scripts/cm5-board-kit.sh`](../scripts/cm5-board-kit.sh). All timings are reported as `AVG / P50 / P90 / P99 / MAX` ms from per-frame logs.

## Completed measurements (2026-12-03)

- [x] **Whole vision graph on one core (`D1`, `whole_graph_bench`, 1280x800, 300 frames, 120 fps = 8.33 ms target):**
  - Whole tick (`push+tick+take`): AVG `10.540` / P50 `9.257` / P90 `14.851` / P99 `21.705` / MAX `24.695` ms (`236/300` frames > 8.33 ms, `282` posed; tags P50 `1.027` / P99 `1.763` / MAX `2.552` ms, live map P50 `6.405` / P99 `18.721` / MAX `21.579` ms, dense P50 `2.004` / P99 `2.433` / MAX `3.575` ms; first dense keyframe finishes at frame `194` vs `218` before `D2`).
- [x] **Dense plane sweep & mesh extraction (`D2`, `dense_map_replay`, 15 keyframes, 96 planes, `census_radius=3`, `cost_radius=2`, `views=2`, `sweep-dirs=up`, `fill-planes`):**
  - `stage:planes`: BEFORE AVG `172.06` / P50 `183.14` / P90 `198.16` / P99 `242.65` / MAX `242.65` ms -> AFTER AVG `121.45` / P50 `128.89` / P90 `143.63` / P99 `175.86` / MAX `175.86` ms (**-29.6% P50**, **-29.4% AVG**).
  - `stage:coarse`: BEFORE P50 `16.82` -> AFTER P50 `12.50` ms (**-25.7%**).
  - Total `sweep_ms`: BEFORE AVG `244.24` / P50 `257.50` / P90 `272.95` / P99 `327.49` / MAX `327.49` ms -> AFTER AVG `188.36` / P50 `197.34` / P90 `211.56` / P99 `255.00` / MAX `255.00` ms (**-23.4% P50**, **-22.9% AVG**, byte-identical depth PGMs & PLY mesh).
  - `integrate_ms`: AVG `31.48` / P50 `30.74` / P90 `37.32` / P99 `74.51` / MAX `74.51` ms.
  - Mesh extraction (`24,481` verts, `39,594` tris, `9,158` TSDF blocks, peak RSS `81 MB`): `176.90 ms`.
- [x] **Dense keyframe rate (`D3`, true 96-plane SGM, `COARSE_BAND=2`, `GRID_STEP=8`, `PLANE_STEP=4`, `u128` `tile_mask`, fused SIMD SGM & `box_merge_seen`, `FastProject`):**
  - `dense_map_node_bench` (2040 frames, default `budget_ms = 2.0`, `--flush 1`): **26 keyframes processed & 24 mesh emits** (`23` live keyframes / `23` live meshes before flush; **4.33×** the original CPU's 6 keyframes, up from post-D2 `19` keyframes); `sweep_ms_per_keyframe` `169.95 -> 105.04 ms` (**-38.2%**), `vision_core_ms_per_keyframe` `217.65 -> 153.47 ms`, `cost_ms` `218.52 -> 135.22 ms`, `spacing` `110 -> 68`, live `tick_ms` P50 `2.133` / P99 `2.960` / MAX `5.926` ms (`0` ticks > 6 ms, peak RSS `81.6 MB`, `38,789` verts / `61,946` tris).
  - `dense_map_replay` (15 keyframes, 96 planes, `max-depth 12`, `8.00` planes/px/fam): `sweep_ms` AVG `107.39` / P50 `106.59` / P90 `128.93` / P99 `130.63` / MAX `130.63` ms (vs D2 P50 `197.34` ms, **-46.0%**; vs pre-D2 `257.50` ms, **-58.6%**); `stage:planes` AVG `63.84` / P50 `63.30` / P90 `82.46` / P99 `83.48` ms (**-50.9% P50** vs D2); `stage:coarse` P50 `9.26` ms; `stage:aggregate` P50 `9.89` ms; `stage:pick` P50 `4.70` ms; `stage:output` P50 `3.44` ms; `integrate_ms` AVG `30.63` / P50 `30.91` / P90 `38.38` / P99 `52.12` ms; mesh extraction `52 ms` (`25,891` verts, `42,481` tris).
  - `whole_graph_bench --metrics off` (300 frames, back-to-back A/B vs D1 binary under identical board load): completes **2 dense keyframes** (was `1`), whole tick P50 `5.884–5.911` (vs `5.958–6.036`) / P99 `8.203–8.478` (vs `8.272–9.038`) ms, dense P50 `1.856–1.865` / P99 `1.997–2.049` (vs `2.049–2.299`) ms.
- [x] **Point budget worst tick (`D4`, `live_map_replay`, 900 frames, 165 keyframes, 6 evictions):**
  - `point budget` (165 runs): AVG `0.045` / P50 `0.028` / P90 `0.086` / P99 `0.131` / MAX `0.180` ms (base `e0f63e3a` MAX `0.26 ms`, **-30.8%**).
  - `point free` (6 runs, off the keyframe window-BA tick): AVG `0.078` / P50 `0.073` / P90 `0.107` / P99 `0.107` / MAX `0.107` ms (base `e0f63e3a` MAX `0.19 ms`, **-43.7%**).
- [x] **Per-stage mapper breakdown (`live_map_replay --stage-csv`, 900 frames, 1280x800):**
  - `frame total` (900): AVG `8.982` / P50 `7.341` / P90 `14.468` / P99 `23.624` / MAX `40.601` ms.
  - `pose covariance` (900): AVG `0.341` / P50 `0.369` / P90 `0.418` / P99 `0.478` / MAX `0.514` ms.
  - `LK forward` (899): AVG `1.019` / P50 `0.787` / P90 `1.800` / P99 `4.457` / MAX `5.706` ms.
  - `LK backward` (forward-backward check, 899): AVG `0.849` / P50 `0.665` / P90 `1.638` / P99 `3.576` / MAX `4.220` ms.
  - `pose solve` (900): AVG `1.886` / P50 `1.923` / P90 `2.454` / P99 `3.257` / MAX `13.610` ms (`pose refine`: AVG `1.221` / P50 `1.246` / P90 `1.674` / P99 `2.428` / MAX `3.291` ms).
  - `map track` (819): AVG `1.265` / P50 `1.276` / P90 `1.474` / P99 `1.851` / MAX `2.043` ms; `map update` (838): AVG `0.481` / P50 `0.479` / P90 `0.639` / P99 `1.450` / MAX `2.737` ms.
  - Map ticks: `window BA` (165): AVG `4.382` / P50 `4.209` / P90 `5.885` / P99 `7.972` / MAX `12.181` ms; `map optimize` (9): AVG `10.946` / P50 `10.302` / P90 `21.156` / P99 `21.156` / MAX `21.156` ms.
  - `new corners` (900): AVG `1.277` / P50 `0.001` / P90 `5.192` / P99 `11.994` / MAX `13.598` ms; `tag detect` (900): AVG `0.449` / P50 `0.383` / P90 `0.779` / P99 `0.974` / MAX `1.698` ms.
- [x] **Map save/load, coasting/forced loss, and relocalization (`D6`):**
  - Saved map (`10` tags, `1,922` points) reloaded cleanly on CM5 over `part1` (60 frames) + `blank30` (30-frame forced loss) + `part2` (120 frames): startup relocalized via `features (relocalized)` at frame `316` -> tracked `43` frames -> dropped cleanly on 30 blank frames -> immediately recovered via `tags (relocalized)` at frame `391` (`12.937 ms`) -> tracked `118` frames (`map optimize` last RMS `0.286 px`).
  - `relocalize` (7 calls): AVG `12.741` / P50 `12.609` / P90 `13.339` / P99 `13.339` / MAX `13.339` ms.
  - Live OV9782 `640x400` 91-frame camera capture ingested cleanly through `live_map_replay` (P50 `3.155` / P90 `3.398` / MAX `3.996` ms, empty map saved cleanly).

## Deferred

- [ ] **GPU dense on V3D (`E4`, the v3d19 run):** deferred with the GPU layer (`E1`–`E7`, decision 4).
