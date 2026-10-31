# TODO

## Next release (1.0.0)

The release covers the feature freeze of 2026-10-27, plus the hardware and GPU additions of 2026-10-30. Nothing else is added for this release.
Items for later releases go under [Backlog](#backlog).

Board-gated items are marked **[board: name]**. Raze #1 (CM5) is available through the HeliOS coordinator, so CM5 timing is not a blocker.

### 1. Freeze-list items still open

- **CM5: tags + live_map + dense at 120 fps on one core**
  - Why: the product runs 1280x800 at 120 fps on one A76 core, every frame.
  - Where it stands on the CM5, live_map on a600, dev a1a62140:

    | | Before (front end) | Now |
    |---|---|---|
    | p50 | 10.4 ms | 8.1 ms |
    | p90 | 22.9 ms | 14.9 ms |
    | p99 | 32.6 ms | 26.7 ms |

    The budget is 8.33 ms. The tail comes from window BA (4.1 ms when it runs), corner searches and the shared dense fill.
  - Done when: an interleaved CM5 run of the shipped graph at 1280x800 (tags + live_map, dense on its configured backend) holds a per-frame p99 of at most 8.33 ms on the vision core, and the mapper gate (seeds/gate10.py) holds.
  - Blocked by: nothing; speed work continues.
- **Mapper robustness to tag-placement timing**
  - Why: sub-0.1 px corner changes swing the mapper's output, which is chaotic across noise seeds.
  - Done when: the 20-seed spread (seeds/gate10.py, baseline KJ) on all, off400, off1200, t300 and synth narrows without a worse median, and the CHANGELOG records the before and after numbers.
  - Blocked by: nothing; not started. The gate itself was recalibrated on 2026-10-31.
- **Dense keyframe rate at 3 to 4 times the current rate**
  - Why: on the CM5 at the 2 ms budget, CPU dense completes 3 keyframes in 700 real-time frames.
  - Where it stands: the GPU path reached 6 keyframes in round 5 (2x), at a mean of 1.05 ms of vision core per frame against 2.10 ms for CPU.
  - Done when: `dense_map_node_bench --realtime 1` on the CM5 at the shipped config shows at least 3x the CPU path's keyframes, with the dense quality gate holding.
  - Blocked by: GPU dense rounds 3 to 6 (section 2).

### 2. Hardware support and GPU

- **GPU dense on V3D: the Raze switch gate**
  - Why: the Raze defaults to CPU dense until GPU dense wins at real time.
  - Where it stands:
    - On dev: M0 46d61906, M1 644dd76f, M2 db24e7be, rounds 1 and 2 7a4d1258.
    - Not on dev: rounds 3 to 6, local only.
    - GPU sweep per keyframe: 4.28 s, now 1.16 s.
    - Best board A/B, round 5: keyframes 6 against 3, late frames 43 against 40, tick p99 7.0 against 3.0 ms.
    - Round 6 regressed: its warm-up starved keyframes.
  - Done when: the warm-GPU real-time A/B on the CM5 has late frames ≤ CPU, tick p99 ≤ CPU and keyframes ≥ CPU. HeliOS then switches the Raze default, with its pipeline cache at /var/lib/helios/gpu-cache.
  - Blocked by: nothing. In progress: the round-6 warm-up fix (bounded), a per-stage V3D profile and redesign, every attempt logged in docs/gpu-dense-log.md, and a throttled-GPU x86 test on every round **[board: CM5]**.
- **Full backend coverage on the shared acceleration registry (daedalus-accel)**
  - Why: user rule for 1.0.0. If an op can have an RVV kernel or a GPU path, it has one.
  - Today: NEON spans about 228 files, RVV about 21, and the GPU 7 shaders (dense only).
  - Done when: `accel-matrix render --release` passes, with every cell pass or impossible with a reason. A cell counts as pass only on CI evidence: qemu RVV at VLEN 128, 256 and 512; qemu-arm Cortex-A7; qemu-aarch64; native x86; lavapipe for the GPU. The marker scan also has to be clean.
  - Blocked by: nothing. In progress: the Eidos inventory and registration (`eidos-accel-registry`), then filling the gaps crate by crate.
- **RVV kernels: the remaining gaps**
  - Known gaps: the radius-5 compact row, `farthest_point_pair`, LK, and the features kernels (FAST, ORB, response, distance, pyramid). The registry matrix will list the full set.
  - Done when: each kernel is bit-exact against scalar under qemu at VLEN 128, 256 and 512, with V on and off, and the tracked signature is unchanged.
  - Blocked by: nothing for the kernels. Timing needs **[board: K230D]**.
- **armv7 NEON: LK and features**
  - Where it stands: every aarch64 NEON kernel outside crates/motion and crates/features runs on armv7 (20def903 through adb8c6e8). The tracked signature is unchanged under qemu-arm. $S/armv7-work/REMAINING.md lists the 6 files left.
  - Done when: those 6 files have armv7 kernels that pass under qemu-arm with NEON on and off, and per-frame timing is measured on Flame.
  - Blocked by: nothing for the kernels. Timing needs **[board: Flame]**.
- **GPU paths for the other data-parallel ops**
  - Why: the same user rule as full backend coverage. Per-pixel and per-element ops are never impossible on the GPU.
  - Done when: each such op has a GPU path that passes conformance on lavapipe and V3D. The choice between CPU and GPU stays the consumer's, through config.
  - Blocked by: the registry matrix's gap list.
- **GPU backend on Mali (Rockchip)**
  - Done when: conformance and the dense gate pass on Mali, and per-camera CPU and GPU figures are reported for each module.
  - Blocked by: **[board: Rockchip]**.
- **Single-tag pose ambiguity after relocalisation**
  - Why: after relocalisation in the synthetic turnaway, a lone tag's pose sometimes takes the wrong branch of its two-fold ambiguity, with rotation errors up to 6.7°. CM5 max error is 80.5 cm.
  - Done when: branch flips against ground truth are counted before and after, the error falls, and the mapper gate plus the relocalisation checks hold.
  - Blocked by: nothing; in progress.
- **Map point budget**
  - Why: map points grow about 4 per frame (about 0.6 KB per frame) and never retire.
  - Done when: a spatial cell budget (evict the least-observed point that no live track uses) keeps the point count flat on the 36,756-frame revisit input, and the mapper gate and relocalisation checks hold.
  - Blocked by: nothing. The front end has landed (2c01c3ed).
- **Trajectory hand-off with corrections**
  - Why: the mapper keeps every frame's pose and covariance, about 0.4 KB per frame. HeliOS has agreed the shape.
  - Done when:
    - a new keyed port carries per-frame poses and `{epoch, from_seq, to_seq, transform, revision}` corrections;
    - the snapshot carries no trajectory;
    - covariance history is bounded to the window;
    - the old port stays until HeliOS switches.
  - Blocked by: the map point budget, because they touch the same files.
- **K230D RAM fit**
  - Why: Eidos has about 55 MiB of a 128 MB system. Tags + live_map start near 33 MB and grow about 1.3 KB per frame.
  - Done when: a session of at least 20 minutes on the K230D stays under budget, with a flat RSS slope on revisits.
  - Blocked by: the map point budget and the trajectory hand-off **[board: K230D]**.
- **Dense chunks: delete the full-mesh port**
  - Why: the chunk ports landed in db931374, but the `mesh` port still keeps the frozen geometry.
  - Done when: `mesh` and the frozen storage are removed, and dense RSS is bounded by the current submap on the long input.
  - Blocked by: HeliOS switching to the chunk ports, a HeliOS TODO. HeliOS still reads `dense_mesh` in the UI's live 3D view, helios-api camera_status and the engine's dense tests.
- **Rockchip tiers (RK3576, RK3588S, RK3562, RK3566)**
  - Done when: per-frame timing and RAM figures exist for each module on the CI dev board. Use `aruco_video_staged --summary-json` and the model in docs/performance-model.md.
  - Blocked by: **[board: Rockchip]**.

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
    - seeds/gate10.py is recorded against the release baseline;
    - the tracked aruco signature is 3541/3501/150;
    - the dense quality gate holds;
    - `accel-matrix render --release` passes;
    - the CM5 per-frame timing of the release is recorded.
  - Blocked by: sections 1 and 2.
- **API dedup and review**
  - Why: the GPU, RVV and armv7 additions and the new ports must not duplicate APIs.
  - Done when: the 2026-10-29 public-API audit is rerun with no new duplicates, and HeliOS compiles against the release commit.
  - Blocked by: sections 1 and 2.
- **Merge and tag**
  - Done when: dev is merged to main and tagged `v1.0.0`, once the whole feature push is done.
  - Blocked by: everything above.

## Done since the list was written (2026-10-30 to 31)

- **live_map map-guided front end:** 2c01c3ed, together with window anchoring and the tag-distance scale check. In-place LK levels are dc29dcdf. On the CM5, live_map p50 went from 10.4 to 7.9 ms and the mean from 13.6 to 10.8 ms. The gate passed, the relocalisation checks are unchanged, and turnaway has no tagless frame over 50 cm.
- **Window BA:** five commits.
  - 2eeda75b and 441d64b4: same output. On the CM5, BA when it runs went from 9.2 to 6.3 ms.
  - a1a62140: keeps Jacobians. On the CM5, BA when it runs went from 6.27 to 4.13 ms and frame p90 from 16.0 to 14.9 ms. It passed the calibrated 20-seed gate.
  - The incremental-window design was measured and dropped, because a warm start saves nothing (see $S/ba2/DESIGN.md).
- **Tail work:** five commits, all with the same output. On the CM5, a600 p90 went from 16.7 to 16.0 ms and the room's worst frame from 119 to 99 ms.
  - 3ca9760d: cell replenish.
  - 782bc4db: full detection.
  - 644e979d: map optimize.
  - b9aa2575: NEON kNN.
- **GPU backend M0:** 46d61906 (feature, config-chosen backend, engine device, conformance harness).
- **GPU backend M1:** 644dd76f, the sweep on the GPU. Depth is within one plane step on 100.000% of valid pixels and the mesh p99 is 0.001 cm.
- **GPU backend M2:** db24e7be, the TSDF on the GPU, held to the same gate.
- **GPU dense rounds 1 and 2:** 7a4d1258.
- **armv7 NEON backend:** 20def903 through adb8c6e8. The remainder (LK and features) is listed above.
- **RVV first rounds:** 6181d252, bd147f21, b0e937bd, 683642fd and 66279003.
- **detect_luma frame copy:** e64e28c1. The tracked path never copied; the cost was the bench's buffered reader.
- **CM5 tag speed sweep and model:** 6a4dc810, docs/performance-model.md. The one-command JSON benchmark is 7d33367d.
- **Dense chunk ports:** db931374. The extra emit cost is folded into the GPU dense A/B runs.
- **Mapper gate:** replaced by the calibrated 20-seed rule (seeds/gate10.py, Holm-corrected medians, second-worst + 3.5 MAD tail; an identical build false-fails 3.6% of the time). User decision, 2026-10-31.

## Backlog

- Triangulation tail: about 10% of first-pass points reproject 11 to 22 px off on later passes. This is an accuracy item.
- Descriptor linking at track birth: t300 improved from 6.8 to 5.2 cm median, but it failed on jumps in `all` and off1200. Revisit it under the 20-seed gate.
- Map optimize tolerance 1e-9 (TT9): 22% faster on x86. It lost a room relocalisation on 2 of 5 seeds under the old gate; re-judge it under the 20-seed gate.
- Dense allocation band of 0.08: 15% fewer blocks, and 3.5% of vertices move beyond 2 cm.
- Packing the sweep's census planes: about 2.4 MiB.
