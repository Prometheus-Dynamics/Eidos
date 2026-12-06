# Eidos `next`: the work list

One list for the `next` line. `next` was cut from dev 66b14d66 on 2026-11-21. The port (A1 to A10, with the follow-up fixes) is committed and goes out with the gate-green push of 2026-11-23; the DO queue below is the order from there.

**Targets.** Eidos builds on Styx `next` 93bf8599 and Daedalus `next` 520c49b7, the pair Styx pins, with Lemnos 320433ce as Styx pins it (Styx moved 2026-12-05 from f515855b, pins only, round 12; Styx moved 2026-12-05 from d081cbab, pins only, round 11; the pair moved 2026-12-05 from Styx 1889a3cf / Daedalus 169ee56d, round 11; Styx moved 2026-12-05 from 0f426cc9, pins only, round 10; Styx moved 2026-12-05 from a1fe723d, round 9; Styx moved 2026-12-05 from aa7ea169, pins only, round 8; the pair moved 2026-12-05 from Styx d9686537 / Daedalus 567bbc52, round 7; Styx moved 2026-12-05 from abc3f957, pins only, round 6; the pair moved 2026-12-05 from Styx c5a7d61e / Daedalus 826cbeca, round 5; Styx moved 2026-12-05 from 5412e898, round 4, and from b6296888, pins only, round 3; the pair moved 2026-12-04 from Styx 765fe56a / Daedalus 842656fe, PIN-PAIR-2; before that from Styx a3b6d256 / Daedalus 4499db76 on 2026-12-03, `PV-REPIN-CHAIN` step 1). The next move of the pair comes from the coordinator. Eidos uses the Daedalus rev that Styx pins, so the graph holds one Daedalus and one type registry; the two pins move together, only as a pair.

**Detail behind section A.** The scope note it cited was deleted with the scratch area in the 2026-11-23 cleanup; section A is done except the items still open below, and each open item carries its own detail.

**The user's decisions, 2026-11-21.** The list is built on these:

1. Image pyramids and companion levels are Eidos's. Styx `next` calls them graph work.
2. daedalus-accel is Eidos's. It moves into this repository as one of its own crates, and the external git pin goes. It has no dependencies, so this is a move, not a rewrite.
3. The plugin stays a Daedalus plugin, rebuilt on Daedalus `next`'s loader: `daedalus_loader::export_plugin!` with `PluginDef`/`NodeDef`, and only fixed-layout data across the boundary. In-process nodes use `next`'s `#[node]`.
4. The Eidos GPU layer is deferred. That means the ~26k-line wgpu layer, D12 and the Daedalus ask G6. The alpha runs vision on the CPU.

**How items read.** Each item has an id, what it is, why, done when, and blocked by. The DO queue is the order work is taken in, and each item is worked to completion before the next starts. Board items stay "written, untested on board" until they run on the board. Versions stay `1.0.1-dev`, and releases are the user's call.

## DO queue

Done: A0 to A10 as committed (see each item's state), B2/B3 dead paths removed, the op-icount regressions of the port fixed, the backend matrix regenerated without the GPU column (E1).

Round 1 of 2026-12-04 (finish what was in flight, onto `next`): the dense_map test fix, the bench pool fix and the staged-mask coarse skip landed; the names check covers the library crates; `scripts/gate.sh --only LANES` and the gate's upstream is `origin/next`; licence GPL-2.0-or-later; the docs follow the code. The emulated lanes are recorded as behind (last full gate record: 88e8cbc1, 2026-12-01) and catch up when a change touches their architecture.

Round 2 of 2026-12-04 (PIN-PAIR-2): Styx b6296888 with Daedalus 826cbeca and Lemnos 553b481c, one rev of each in the lock. No Eidos source changed for it.

Round 3 of 2026-12-05: Styx 5412e898 (Lemnos 16b8e448), Daedalus 826cbeca unchanged; pins only, no Eidos source changed.

Round 4 of 2026-12-05: Styx c5a7d61e (Lemnos 12207369, Orion d617363f), Daedalus 826cbeca unchanged; one Lemnos rev and one shm set in the lock, no Eidos source changed.

Round 5 of 2026-12-05: Styx abc3f957 (Lemnos 81c061c1, Orion 4344fbc6) with Daedalus 567bbc52, whose daedalusd feeds and takes any keyed type whose structure the plugin declares; `dylib_load.rs` feeds `drop_views` through that codec and reads the view back as dropped.

Round 6 of 2026-12-05: Styx d9686537 (Lemnos 5f54787b, Orion 9ca5c35c), Daedalus 567bbc52 unchanged; Styx changed only its pins. One Lemnos rev and one shm set in the lock, no Eidos source changed for the pins; on top of the wire forms for the 17 formless keyed types (3888e978) and `calibration.camera` reading `styx:frame` itself (the board's calibration RED).

Round 7 of 2026-12-05: Styx aa7ea169 (Lemnos 5f54787b, Orion 51b190b1) with Daedalus 169ee56d (the fair run gate: a request to a self-stepping run waits one tick at most); `Value::typed` is gone, so the inspection serializers, the catalog's `share` and the tests read a value with `Value::read` (which also reads one in a `Carried` cell), and the catalog's borrowed `read_value` takes the `Owner::Typed` carrier Eidos itself wraps.

Round 8 of 2026-12-05: Styx a1fe723d (Lemnos a70a733b, Orion e007ecfe), Daedalus 169ee56d unchanged; Styx changed only its pins. One Lemnos rev and one shm set in the lock, no Eidos source changed.

Round 9 of 2026-12-05: Styx 0f426cc9 (Lemnos ca72f3a4, Orion 960a03c7), Daedalus 169ee56d unchanged; Styx's changes are in its camera service (a control with no auto refuses an auto set; a manual red or blue gain keeps the other's), none in the crates Eidos uses. One Lemnos rev and one shm set in the lock, no Eidos source changed.

Round 10 of 2026-12-05: Styx 1889a3cf (Lemnos 1ac5bf97, Orion 56a5fedf), Daedalus 169ee56d unchanged; Styx changed only its pins. One Lemnos rev and one shm set in the lock, no Eidos source changed.

Round 11 of 2026-12-05: Styx d081cbab with Daedalus 520c49b7 (Lemnos 1ac5bf97 unchanged), with the frame stamps on every frame-derived output (`timestamp_ns` pairs, `sequence` counts drops) and the calibration additions (per-view pose in the report, `kept` in `frame_json`, `view_id` → `view_json`). Then Styx f515855b, pins only (Lemnos 67152c12, Orion 8437b6ad).

Round 12 of 2026-12-05: Styx 93bf8599 (Lemnos 320433ce, Orion 8046956e), Daedalus 520c49b7 unchanged; Styx changed only its pins. One Lemnos rev and one shm set in the lock, no Eidos source changed.

Next, in order:
- CALIB-SESSION (2026-12-05): real calibration from the board for the calibration page: `calibration.camera` with the solve off the frame path, counters for commands, manual capture, board corners and a same-frame preview, FOV and mean error in the report, no NaN; `templates::calibration_graph`; host calls in `docs/calibration-session.md`. Done on the Eidos side; the board calls are the host's. The detection rate on Raze is measured when a board slot is given.
- LIVE-GRAPH: what the plugin needs for the live camera graph (Styx camera -> `daedalusd` -> the Eidos plugin, zero-copy `styx:frame`), as the consumer names it.

Open from 2026-11-29, in order:
- DAEDALUS-ICOUNT (coordinator 2026-11-30, from DAEDALUS-PIN-4A49204A; filed, not started): step:op-icount counts only the image ops of the op crates (`docs/op-icount-baseline.csv`), so eidos-daedalus is always not-run(no-baseline-op) and no gate counts the per-tick overhead of a catalog node (`CatalogStep` around its op) or of a graph tick; only the wall-clock benches see it (`crates/benches/src/bin/aruco_graph_overhead.rs`). Add counted rows for the catalog step tick and a small graph tick, so a Daedalus bump or a node change that adds work per tick moves a counted row.
- [x] CONTOUR-RANK-KEY-CACHE (done 2026-12-02): `ContourRanker::apply`, `select_top_n_into`, and `select_top_n_by_into` precompute each contour's metric key once into reusable/inline scratch before sorting, preserving the exact stable `partial_cmp().unwrap_or(Ordering::Equal)` tie and NaN order (pinned by exhaustive tests in `crates/contour/src/analysis/rank/mod.rs`); `aarch64-a76` `contour.rank_contours` op-icount dropped `36159 -> 19793 (-45.26%)`.
- MAPGATE-REAL-REBUILD (debt, coordinator 2026-11-30): the mapper gate's 1280x800 grey recording (2042 frames) and its reference map are lost from this machine, so verdicts are synth-only (`MAPGATE_SYNTH_ONLY=1`, 3 of 15 cells). Once the target firmware runs on the dev board, record a new 1280x800 grey sequence with the device's sensor data, build its offline reference with the documented tools (`tag_map_replay`), keep both with `SHA256SUMS` under `/mnt/ssd-samsung/eidos-mapgate/`, and write their paths and sums into `benches/mapper-gate/README.md`; then rebuild the nulls' and C1's verdicts on all 15 cells.
- [x] LANE-CLIPPY-CHECK (done 2026-12-02): added `LANES_CHECK_ONLY=clippy` in `scripts/ci-backend-lanes.sh` (`cargo clippy --all-targets -D warnings` + `cargo test --no-run`, no qemu) and `scripts/gate.sh --check-only [LANES]` in `scripts/gate.py` (in-place pre-gate check, no gate record).
- DAEDALUS-MUSL-LDL: eidos-daedalus test builds for aarch64-unknown-linux-musl and armv7-unknown-linux-musleabihf with rust-lld fail with `unable to find library -ldl` (wgpu). Pre-existing on f8f05879; eidos-daedalus is not a backend-lane crate, so no gate lane builds it.

0. **Gate speed (the push of 2026-11-24, ended 2026-11-29; what is left is C2 to C11):** every build, check, gate, simulation and emulation finishes in under 60 s wall, also at machine load 100. Cuts K0 to K9 from the time inventory (`/mnt/ssd-samsung/coordinator/time-inventory/eidos.md`), landed in batches, each gated once, measured (median wall and load) against the 2026-11-23 numbers: full gate 8,988 s, TODO re-gate 1,525 s, op-icount 1,275 s, host 712 s.
   - [x] Batch 1 (done: `e63574ba`, `8411e3d8`, `c314c08a`, `a653abac`, `6d4a6dab`): K0 docs/notes push without a gate; K1 per-lane selection bases; K2 op-icount content keys; C1 GATE-BOUNDS; the working area and its setup script (`scripts/setup-workarea.sh`, `scripts/nice-run.sh`).
   - Batch 2: K7 side-by-side tracks, K8 host nextest and split slow host tests.
   - Batch 3: K6 emulated opt-level 2, K3 qemu counting plugin, K9 CARGO_INCREMENTAL=0.
   - Batch 4: K4 pipeline tests per ISA (kernel conformance on all 7 variants with the exact inputs the pipelines produce; a change to a variant's code runs its full pipeline; the all-7 sweep nightly), K5 small fixtures that reach the same code paths (full size kept on the host).
1. Push `next`: done 2026-11-23 (37fed761).
2. Remaining follow-ups from the Daedalus/Styx `next` bump (the pin bump, `provider!()` / `patch` / `readers` / `self_check`, and Daedalus PR B enforcement in `88e8cbc1` are done):
   - `registry.config_faults()` replaces `config_defaults_match_their_port_defaults` (kept only for fields the helper skips, named);
   - `#[derive(WireForm)]` on linked types a plugin or worker reads;
   - the fanned-edge policy rule (per_tick for "this frame's" input into a stage that may skip ticks, latest_only for inputs read every tick, FIFO only for backlog) on all six points incl. `templates.rs`, written once in the graph-author docs, with a skipped-then-fired tick test per graph;
   - stage timing back on Daedalus node metrics (B10);
   - [x] B15: `step` back on the 10 fields via `#[port(min, max, step)]` and the catalog step half restored in `tests/catalog.rs`;
   - stale "companion" wording fixed (`tracked_config.rs`, `docs/daedalus.md`); the graph-overhead benches re-baselined.
3. [x] PYRAMID-ONCE (under A10, done 2026-12-03).
4. [x] The following pair (feed_typed type check, codec conversions, the `#[node]` plugin export): fill the plugin node table (A7, done 2026-12-03).
5. FOLLOWUPS (approved 2026-11-22; the list is this line): fast PR gate vs milestone qemu gate; emulated-lane test runtime; workspace and test-binary consolidation; file-size split of mega-files; drop wgpu from CPU-only eidos-daedalus once B6 lands. (Item 3, one `CpuRead` per op with a `Copy` `RowSlice` in kernels, landed with the op-icount fixes.)
6. [x] C1 GATE-BOUNDS: landed (`a653abac`, `66424647`).
7. A11 build forms.
8. A12 API review.
9. D1 to D10, the alpha rows.
10. C2 to C11, gate work.
11. [x] A13 no_std tags for MCUs: landed (`eidos-aruco`, `eidos-detectors`, `eidos-temporal` are `#![no_std]` + `alloc` and exercised in `crates/nostd-smoke` on `thumbv7em`, `aarch64-none`, `riscv32imc`).

The open B asks are tracked in section B. Sections E, F and G are not queued.

## A. The port to Styx next and Daedalus next

Dependency order. The site counts come from the scope note.

- [x] **A0. Recheck the scope against today's heads**
  - What: rerun the scope note's use and gap search against Styx 19a86551 and Daedalus bc8c8ca5, pinned by Styx at e556c523. Update the counts and the gap list.
  - Why: the note was taken at c6569b44 and 576790e6. Gaps may have closed, and new breaks may exist.
  - Done when: the scope note says which heads it was checked against, and every A and B line below agrees with it.
  - Blocked by: nothing.
  - Done 2026-11-21: rechecked against Styx `19a86551` and Daedalus `bc8c8ca5` (pinned `e556c523`); zero changes in `styx-{format,frame,math,simd,daedalus}` or Daedalus CPU/node/loader crates; all A counts and B1–B10 asks still agree.

- [x] **A1. MV-PINS: pins and manifests**
  - State: Done 2026-11-23 (Styx d7bf1233, Daedalus 5d9007e4); next pair in DO-2.
  - What: drop the unused `styx` facade dependency. Replace `styx-core-rs` with the Styx `next` leaf crates (`styx-frame`, `styx-format`, `styx-math` and the rest). Replace `daedalus-rs` with `daedalus` at the rev Styx pins. Change the root and crate manifests and the feature wiring.
  - Why: every other port item builds on the new crates.
  - Done when: the workspace resolves one Styx and one Daedalus, with no dev-line crate left in `Cargo.lock`.
  - Blocked by: A0.

- [x] **A2. MV-REEXP: core re-exports**
  - State: Done 2026-11-23.
  - What: `eidos-core` re-exports the format and math types from the Styx `next` crates (`crates/core/src/lib.rs`, `math.rs`, `time.rs`, `sync.rs`).
  - Why: about 2,500 uses of renamed types (`FourCc`, `Resolution`, `ColorSpace`, `Float`) then need no per-site edit.
  - Done when: those types resolve through `eidos-core` with no site edits outside it.
  - Blocked by: A1.

- [x] **A3. MV-RENAME: renames with a shape change**
  - State: Done 2026-11-23.
  - What: `MediaFormat::new` gains a colour-range argument (83 sites), and `FrameLayoutInfo` becomes `FormatInfo` (60 sites).
  - Why: these don't go through the re-exports.
  - Done when: no site uses the old forms.
  - Blocked by: A2.

- [x] **A4. MV-COMPAT: the frame compat trait**
  - State: Done 2026-11-23; views slice their plane once and kernels take a `Copy` `RowSlice` (op-icount fixes).
  - What: a trait in `eidos-frame` that gives ops plane and row access over Styx `next` frames.
  - Why: it absorbs about 1,800 plane and row access lines without editing each op.
  - Done when: ops reach planes and rows only through it, and every op's tests pass unchanged.
  - Blocked by: A3.

- [x] **A5. MV-FRAME: the frame model, D1 to D9.** One line each:
  - State: Done 2026-11-23 for D1 to D6, D8, D9. Removed rather than ported, until their asks land: crop reuse (B7), the uncached copy-once path (B3), row progress and the sliced paths (B2).
  - [x] **A5.1 (D1) Frames from a pool.**
    - What: `next` has no frames built from bytes, only `FramePool::acquire`. Op outputs, decoded images, fixtures and readbacks get a pool owner kept in scratch.
    - Why: every frame-producing site breaks otherwise.
    - Done when: no site builds a frame outside a pool, and the zero-alloc tests (`crates/daedalus/tests/zero_alloc.rs`) still pass.
    - Blocked by: A4.
  - [x] **A5.2 (D2) Metadata split.**
    - What: `FrameMeta` becomes `FrameEntry` plus the pool's metadata type. Eidos carries crop itself, because `next` has no crop.
    - Why: the detectors read `meta().crop` (coarse.rs, tracked.rs).
    - Done when: crop and the other metadata Eidos needs travel with the frame, through Eidos's metadata type.
    - Blocked by: A5.1. Crop is the ask in B7.
  - [x] **A5.3 (D3) Scratch buffers.**
    - What: dev's growable `BufferPool` becomes Eidos-owned scratch in `eidos-scratch`, or a fixed `FramePool` sized per graph.
    - Why: `next` has only fixed pools that refuse when full.
    - Done when: no op depends on a growing Styx pool.
    - Blocked by: A5.1.
  - [x] **A5.4 (D4) Levels beside the frame.**
    - What: companion and pyramid data moves off the frame into an Eidos value beside it. An ISP-made level is paired with its frame by entry id (Styx `next`: the ISP outputs of one job share the entry id; Styx TODO P3, `StyxFrame::second()`).
    - Why: `next` frames carry none (247 lines, 50 files).
    - Done when: no site reads levels from the frame. Section A10 holds the pyramid op itself.
    - Blocked by: A5.1.
  - [x] **A5.5 (D5) Caller-owned memory.**
    - What: `ExternalBacking` and static regions become `unsafe impl BufferMemory`, with a SAFETY invariant, `debug_assert` and Miri. The firmware's static-flash frame needs a read-only form.
    - Why: `next` makes this trait unsafe, and `eidos-frame` denies unsafe code.
    - Done when: each impl carries its proof, and the no_std smoke tests pass.
    - Blocked by: A5.1. A safe wrapper is the ask in B4.
  - [x] **A5.6 (D6) Residency and CPU access.**
    - What: `FrameResidency`, `FrameMutability` and `CpuAccess` map to `MemoryKind` plus sole ownership.
    - Why: `next`'s `CpuAccess` means read or write direction under the same name. That is a silent rename trap.
    - Done when: no site uses the old meaning. The copy-once path for uncached memory is kept, keyed on whatever B3 provides.
    - Blocked by: A5.1.
  - [ ] **A5.7 (D7) Row progress.**
    - What: row-slice detection reads partial rows (`frame.progress()`, dev 66b14d66 `crates/daedalus/src/aruco/sliced.rs`; removed on next, see B2).
    - Why: `next` frames are complete when acquired, so the sliced path loses its input.
    - Done when: the sliced path has a progress source again, from Styx (ask B2) or produced by Eidos beside the frame, and its tests pass.
    - Blocked by: nothing. B2 landed (Styx `ae8f2699`); what is left is the sliced group's wiring.
  - [x] **A5.8 (D8) Clocks.**
    - What: `TimestampClock`, `PlatformClock` and `CaptureInstant` are gone; timestamps are monotonic ns. `eidos_core::time::Instant` without std needs a new clock hook.
    - Why: no_std timing and the `stage_timing` join keys depend on them.
    - Done when: no_std builds keep a clock, and stage timing joins without the clock name.
    - Blocked by: A5.1. A Styx hook is the ask in B8.
  - [x] **A5.9 (D9) sync.**
    - What: `eidos_core::sync` takes `portable-atomic` and `portable-atomic-util` directly. Those are third-party crates, not a Styx copy.
    - Why: `next` has no sync module.
    - Done when: core builds on every bare target in `scripts/check-nostd.sh`. The riscv32imc lane keeps Styx frames only if B5 lands, and otherwise is recorded as frame-less.
    - Blocked by: A1.

- [x] **A6. MV-DAED: eidos-daedalus on Daedalus next**
  - [x] **A6.1 Nodes take `styx:frame`.** Done (Styx e5f7a134, pinned at 5b2ec966): every frame port takes `styx:frame` (`crates/daedalus/src/frames.rs`); linked nodes read the frame through `StyxFrame::lease()`, catalog frame outputs are refilled with `StyxFrame::try_reclaim`, and `styx:framelease` (and the `eidos_copy:framelease` node) is gone. Next: PLUGIN-FRAME-READ (a frame without a lease in this build, read through its entry and bytes).
  - State: Done 2026-11-23; stage timing removed until node metrics are wired (DO-2, B10).
  - What: port `crates/daedalus` (321 lines in 62 files):
    - `#[node]`, `NodeConfig` and `alloc_probe` carry over almost as renames;
    - `ExecutionContext` becomes `Ctx`, and `NodeError` becomes `Fault`;
    - `ToValue` becomes the `Type` and `WireForm` derives;
    - the engine, `HostGraph` and the builder become `plan()` with the loaded host, the registry and the graph document.
  - Why: the graph nodes are how the consumer app runs Eidos.
  - Done when: every node builds and runs on `next`, the frame arrives as `styx:frame`, and the node tests pass.
  - Blocked by: A5, and B1 for frame plane access.

- [x] **A7. MV-D10: the plugin on the loader (decision 3)**
  - State: Done 2026-12-03: `crates/daedalus-plugin` exports all 29 hand-written Eidos `#[node]` records via `daedalus_cpu_plugin::export_nodes!`, `crates/daedalus/src/wire_forms/` implements packed little-endian `WireForm` for Eidos boundary types (`Bytes`, `Quads`, `Detections`, `RejectedMarkers`, `RefinedCorners`, `TagPoses`, `TagPoseSolutions`, `MultiTagPose`, `CameraCalibration`, `CameraExtrinsics`, `KnownTagPoses`), and `crates/daedalus/tests/dylib_load.rs` opens the `cdylib` with `daedalus_loader::Loader::open`, configures `styx_daedalus::with_plugin_frames`, verifies Daedalus `4499db76` automatically planner-inserts `eidos:pyramid.build` from `Plugin::join` (`Explain.added`), runs tag-detection, tag-pose, and Styx `P3` paired-frame ticks strictly through the loaded plugin, and verifies bit-identical outputs against in-process `CpuBackend`. Since `0ec3b4a0` the plugin exports the full node set (the hand-written nodes, the copy conversions, the four detector groups and every catalog op) from `eidos_daedalus::plugin::definition()`.
  - What: rebuild `crates/daedalus-plugin` with `daedalus_loader::export_plugin!`, `PluginDef` and `NodeDef`, with only fixed-layout data across the boundary. Every value type that crosses gets a structural form. Rewrite `crates/daedalus/tests/dylib_load.rs`.
  - Why: `next` has no Rust-ABI dylibs and no plugin registry.
  - Done when: a host loads the plugin, runs a tag graph, and gets the same output as in-process.
  - Blocked by: A6. The frame crossing the boundary is the ask in B9.
  - Open question for the consumer app, not for Eidos: does it load Eidos as a library through the loader, or compile its nodes in? The in-process path needs none of the flattening.

- [x] **A8. MV-D11, CPU half: node bodies**
  - State: Done 2026-11-23.
  - What: drop the run-time device switch (`device_from`, `NodeDevice`, `ComputeAffinity`) for CPU-only bodies on `next`.
  - Why: the alpha runs vision on the CPU, and `next` picks bodies at plan time. The GPU half is in E.
  - Done when: no node carries the device switch, and the failure policy holds per node on `next`.
  - Blocked by: A6.

- [x] **A9. The accel move (decision 2)**
  - What: move daedalus-accel from the external pin (rev 5a1404c) into this repository as an Eidos crate. Drop the git dependency. `accel-registry` and `accel-conform` use the in-repo crate.
  - Why: Daedalus `next` deleted it, so the pin has no upstream.
  - Done when: no Daedalus git source remains for accel, and `python3 scripts/accel_inventory.py check` passes.
  - Blocked by: A1.
  - Done 2026-11-21: moved `daedalus-accel` (`5a1404c`) in-repo at `crates/accel`, dropped external git pin, updated `scripts/ci-accel.sh`, `docs/accel/eidos-ops.toml`, and `crates/accel-registry/src/tables.rs`.

- [x] **A10. Pyramids (decision 1)**
  - State: Done 2026-12-03 (`eidos_frame::pyramid` + `eidos_daedalus::pyramid::FramePyramid`, `eidos:pyramid.build`, `eidos:pyramid.from_hardware`, all 11 pyramid readers switched, `SHARED_LEVELS` deleted).
  - What: Eidos's own pyramid and level op, and the value that carries levels with a frame through graphs (see A5.4). It may build on `styx_simd::box2_row` for the downscale row.
  - Why: Styx `next` leaves pyramids to graph work, and the detectors, motion and mapping use levels.
  - Done when: every former companion or pyramid user reads Eidos levels, and detector and tracking outputs are byte-identical to dev.
  - Blocked by: A5.4.
  - Removed on next (2026-11-23): the always-off `host_pyramid` stub in crates/daedalus/src/mapping.rs (returned an empty Vec, so the mapper's calibrator was never handed levels; it builds its own half level). Replaced by PYRAMID-ONCE below.
  - [x] **PYRAMID-ONCE.** One Eidos pyramid value per frame, built once, pool-backed, planner-placed conversion from styx:frame, read by level k by detectors/mapper/LK/dense; replaces SHARED_LEVELS and the four separate downscales; bit-identical 2x2 box.
    - Done 2026-12-03 (`4d0e8ea4` + reader switch): `FramePyramid` (`eidos:frame_pyramid`, `CopyRule::Refused`), fixed-pool `eidos:pyramid.build` (`conversion(cost = 10)`, `metrics(build_ns, pool_misses)`, counted skip on empty pool with 0 alloc/0 block), off-by-default hardware `eidos:pyramid.from_hardware` (`Level1Source::HardwareIsp`, ready for Styx `P3` `isp_second`); all 11 pyramid readers (`mask_prep`, `mask_prep_runs`, 7 `tracked_*` stages, `calibration.camera`, `mapping.live_map`) borrow `&FramePyramid`; `SHARED_LEVELS` + `FrameIdentity` deleted; plain `styx:frame` readers untouched; `tests/pyramid_once.rs` pins `Explain.added` showing 1 inserted `eidos:pyramid.build` fanning out to multiple readers.

- [x] **A11. Static and shared build forms**
  - State: Done 2026-12-03: both build forms verified and documented in `docs/daedalus.md` — static in-process (`eidos --features daedalus,simd,x86` / `eidos-daedalus`, passing `catalog` + `pyramid_once` + `dense_map` node tests) and shared `cdylib` (`eidos-daedalus-plugin` exporting all 29 hand-written `#[node]` records, release `5.1 MB` `libeidos_daedalus_plugin.so`, passing `scripts/check-dylib-load.sh` / `cdylib_plugin_runs_tag_and_pose_graphs_identically_to_in_process` bit-identically to in-process `CpuBackend`).
  - What: the build forms carried over from the architecture leap, redone for the loader plugin and the in-process crates.
  - Why: the consumer app needs a form to link.
  - Done when: both forms build and pass the node tests.
  - Blocked by: A7.

- [x] **A12. API dedup and review before the C surface freezes**
  - State: Done 2026-12-03: written post-port audit in [`docs/api-review.md`](docs/api-review.md) covering all workspace crates, the 18 `WireForm` / `StyxFrame` crossing types, and `N1`–`N12`; landed non-breaking dedups (`eidos-daedalus-plugin` exports `eidos_daedalus::STATIC_NODES` directly instead of duplicating the 29-node table; `eidos-accel-conform` owns `neon_backend` + `conform_scalar_or_neon` shared by `frame` & `filter`; `eidos-scratch` unifies `getauxval(AT_HWCAP)` in `src/auxv.rs` while staying zero-dependency).
  - What: one review of the public API after the port.
  - Why: the external ABI surface is hard to change once others link it.
  - Done when: the review is written, and its changes have landed.
  - Blocked by: A7.

- [x] **A13. no_std (alloc-only) tag detection for riscv32 and thumb MCUs**
  - State: Done (`eidos-aruco`, `eidos-detectors`, `eidos-temporal` are `#![no_std]` + `alloc` and exercised on `thumbv7em`, `aarch64-none`, `riscv32imc` via `crates/nostd-smoke`).
  - What: the alloc-only detection path, carried over from the leap follow-ups.
  - Why: MCU targets.
  - Done when: tag detection runs on the bare lanes.
  - Blocked by: A5.9, and B5 for riscv32imc.

## B. Upstream asks

Eidos doesn't copy dependency features; each gap is asked of its owner. Ask texts are in `docs/upstream-asks.md`. State checked against Styx `next` d80afe0c and Daedalus `next` on 2026-11-23. Confirmed sent (2026-11-23): B10, B12, B13, B15 to Daedalus (each has a Daedalus commit). Not confirmed sent: B1, B2, B3, B4, B6, B7, B9 to Styx and B11, B14 to Daedalus; the coordinator takes the Styx asks and A6.1 up with Styx when work resumes.

- [x] **B1 (G1), Styx:** the graph frame (`StyxFrame`) exposes plane layouts and a way back to the frame. Landed: Styx e5f7a134 (`StyxFrame::lease() -> Option<&ErasedLease>`, `entry()`, styx:frame v2 generations, `try_reclaim`); the Eidos nodes take `styx:frame` (A6.1).
- [x] **B2 (G2), Styx:** row progress on frames, for row-slice detection. Landed: Styx `ae8f2699` (`acquire_progressive`, `advance_progress`, `rows_ready`, `wait_rows` on `FrameLease`, `ErasedLease`, `StyxFrame`); re-exported via `eidos-core`/`eidos-frame` and exposed on `eidos-daedalus::frames::FrameRead`. Remaining Eidos sliced-group wiring is tracked under `A5.7`.
- [x] **B3 (G4), Styx:** a hint that memory is uncached, for the copy-once path. Landed: Styx `c03acbfb` (`BufferMemory::cpu_uncached`, `FrameLease::is_cpu_uncached`, `ErasedLease::is_cpu_uncached`, `StyxFrame::is_cpu_uncached`); wired into `ResidentLuma::{is_uncached, ensure_cached}`, `FrameRead::is_cpu_uncached`, and real `MemoryKind::Dmabuf` uncached test fixtures in `eidos-daedalus`.
- [x] **B4 (G5), Styx:** a safe wrapper for caller-owned or static memory. Landed: Styx `e9c6d28a` (`HostMemory::{from_boxed, from_vec, read_only}`, `StaticMemory`, `SharedMemory`); re-exported via `eidos-core`/`eidos-frame`, replacing Eidos's local `unsafe impl BufferMemory` for `StaticMemory` and test `OwnedRoBuf`.
- [x] **B5 (G9), Styx:** critical-section support for targets without compare-and-swap (riscv32imc). Landed: Styx d3638daa (styx-frame `critical-section` feature, bare:riscv32imc lane).
- [x] **B6 (G8), Styx:** turning on Styx's Daedalus support must not pull in wgpu and the shared-memory ring. Landed: Styx `f10d34dc` (split `wgpu`, `ring`, `plugin` features off `styx-daedalus/daedalus`); `eidos-daedalus` now resolves **zero `wgpu`** crates, and `eidos-daedalus/dylib` enables `styx-daedalus/plugin`.
- [x] **B7 (G10), Styx:** frame crop. Landed: Styx `e3dbaaa5` (`CropRect`, `CropError`, `CropCopyError`, zero-copy `read_cropped`, counted `crop_into`); re-exported via `eidos-core`/`eidos-frame` and tested in `crates/frame/src/tests/styx_batch1.rs`.
- [x] **B8 (G11), Styx:** a clock hook without std. Superseded: the clock is Eidos-owned (`eidos_core::time` keeps the platform clock hook, A5.8).
- [x] **B9 (G12), Styx:** a frame form that crosses the loader-plugin boundary. It is needed by A7. Daedalus `next` plugins carry values only in their crossing form or as foreign values (Daedalus `docs/plugins.md`, `docs/foreign-values.md`), so this is Styx's foreign-value frame handle, routed to Styx as FRAME-FOREIGN-VALUE (2026-11-29; not yet in Styx's TODO). An erased in-build lease (ERASED-LEASE, also routed to Styx) is for in-build boundaries only. Closed 2026-11-29: Styx e5f7a134 landed the frame handle (`styx:frame` v2, read in another build through `StyxFrame::entry`/`bytes`), and PLUGIN-FRAME-READ proves an Eidos node reads a frame of another build in place (`crates/daedalus/tests/plugin_frame_read.rs`, the Relay frame).
- [x] **B15, Styx: an M-erased lease behind the one frame key `styx:frame` (EIDOS-TYPED-LEASE 2).** Daedalus nodes take `FrameLease<()>` only, so a host pool's `FrameLease<M>` cannot reach them without a copy. The wall is the value downcast: `daedalus-value/src/value.rs:31` matches by `TypeId`, so a `FrameLease<M>` never matched a `styx:framelease` port, even on a hand-registered node. Generic registration does not get past it and is not asked of Daedalus (`#[node]` also emits module-level consts and fixed `generics(T, instance(..))` lists: `daedalus-macros/src/emit.rs:271`, `:292`, `:448-528`; `Registry::register` takes `&'static NodeRecord`, `daedalus-registry/src/registry.rs:115`). The fix is on the Styx side, ruled 2026-11-29: frames reach Daedalus through one key, `styx:frame`; `StyxFrame` holds an `ErasedLease` and exposes `lease() -> &ErasedLease` (planes, `read()`, progress, `meta_any`), landing with Styx's FRAME-FOREIGN-VALUE. Landed in Styx e5f7a134; the ports moved to `styx:frame` (A6.1). Still open: the nodes read the lease as `FrameLease<()>` (`crates/daedalus/src/frames.rs` `lease_of`), so a frame whose metadata is not `()` faults the node by name (code 107) instead of being read through `FrameRef: From<&ErasedLease>`. Closed 2026-11-29 by PLUGIN-FRAME-READ for the frame-reading nodes: a `FrameLease<M>` is read through its erased lease's entry and a CPU read window (`frames::read_frame`, `FrameRef`), no downcast, no 107 (`tests/plugin_frame_read.rs`, `FrameLease<HostMeta>`). The catalog op nodes followed in CATALOG-FRAME-REF (`tests/plugin_frame_read_catalog.rs`). `mapping.live_map` followed in MAPPING-FRAME-READ (owned `MapFrame` holder; `tests/plugin_frame_read_mapping*.rs`); no node reads `FrameLease<()>` only any more.
- [x] **B10 (G7), Daedalus:** a per-node custom metric for the stage records. Landed: Daedalus 5718e20f (node metrics, PR 344) and 24bfd9db (metrics off). The Eidos wiring is DO-2.
- [x] **B11, Daedalus:** host input policy `Held` ignored for single-consumer slots. Closed: Daedalus `5693f67d` (`CpuBackend` + `Domain` regression tests confirm `Held` works for single-consumer slots).
- [x] **B12, Daedalus:** a const may set one config field through group expansion. Landed: Daedalus e7fdb59b.
- [x] **B13, Daedalus:** a per-edge policy for group-internal connects. Landed: Daedalus 9fab4fec.
- [x] **B14, Daedalus:** fan-out host inputs treated as held, so the domain skips ticking. Closed: Daedalus `5693f67d` (`CpuBackend` + `Domain` regression tests confirm fan-out host inputs tick properly).
  - Removed on next (2026-11-23): eidos-daedalus `stage-timing` and the NodeTelemetry bridge (was a no-op sink); wire back as its own commit when B10 lands; dev 66b14d66 has the original bridge (crates/daedalus/src/aruco/telemetry.rs).
- [x] **B15, Daedalus: a per-port `step`, with `min`/`max`, on PortDecl and `#[port(...)]`.** Both upstream PRs landed (Daedalus `eebfca79` `PortDecl.rule`, `05b18546` plan-time enforcement, integrated in Eidos `88e8cbc1`), and Eidos restored `step` on all 10 config fields (`pose.rs`, `tracked_config.rs`, `dense.rs`, `mapping.rs`, `pnp.rs`) plus the step assertions in `crates/daedalus/tests/catalog.rs`.

## C. Gate work

Gate work lands on `next`.

- [x] **C1. GATE-BOUNDS (GS-BOUNDS-1 to 5)**
  - State: Done (`a653abac`, `66424647`).
  - What: each gate case is bounded by its own CPU time (3x its slowest green run, with a floor). A stall detector stops cases that make no CPU progress. A wall backstop classifies slow, stalled or starved, and a starved case reruns once, alone. The docs carry the CPU-weight-1 rule.
  - Why: a wall bound on a shared machine measures the neighbours, and a hung case should be cut in seconds.
  - Done when: it has landed on dev with its gate record, and the planted proof shows each of these cut and named, with the gate red and no orphans: the FIFO hang (as stalled), a busy loop (as slow) and an escaped child.
- [ ] **C2. GS-PAR: side-by-side gate tracks**
  - What: the gate runs two tracks inside the same 13 slots.
  - Why: wall time drops from about 8,000 s to about 4,700 to 5,000 s, with CPU-s unchanged.
  - Done when: the four proofs pass and the default is switched on:
    - A B A B wall and CPU-s;
    - unchanged case lists;
    - peak use of 13 or fewer;
    - a planted failure in each track.
  - Blocked by: C1. The code is in the tree and off by default.
- [ ] **C3. GS-OPT: emulated-lane tests at opt-level 2**
  - What: emulated-lane tests build at opt-level 2 instead of 1, with debug asserts and overflow checks kept.
  - Why: less emulated CPU time.
  - Done when: per-lane CPU-s are measured A B A B, and any test whose result changes is reported.
  - Blocked by: C2.
- [ ] **C4. GS-INCR: CARGO_INCREMENTAL=0 in the lanes**
  - What: lane builds run with `CARGO_INCREMENTAL=0`.
  - Why: a restored tree doesn't reuse its results today.
  - Done when: a restored tree reuses its results, and the build cost is reported.
  - Blocked by: C3.
- [ ] **C5. GS-HOST: cut host ci.sh time**
  - What: nextest for the host and no_std tests.
  - Why: a host-only change gates in about 1,000 s against the 600 s target.
  - Done when: a host-only gate takes 600 s or less.
  - Blocked by: C4.
- [ ] **C6. GS-ICOUNT: a qemu counting plugin for op-icount**
  - What: op-icount counts through a qemu plugin instead of the trace pipe.
  - Why: the trace pipe costs about 1,300 s of system time.
  - Done when: the counts match the baseline, at lower CPU-s.
  - Blocked by: C5.
- [ ] **C7. GS-B1C: same-coverage cut B1c**
  - What: same-coverage cut B1c, decided by measurement.
  - Why: approved, if it measures well.
  - Done when: it is measured, then landed or logged as lost.
  - Blocked by: C6.
- [ ] **C8. GS-GPU: gpu-opens.sh**
  - What: a `gpu-opens.sh` copy with its planted proof, and the Vulkan environment exported in every step.
  - Why: GPU tests must open the pinned adapter.
  - Done when: the plant goes red without it.
  - Blocked by: C7. The GPU layer is deferred (E), but dev's GPU tests still run in the gate.
- [ ] **C9. GS-SCOPED: `scripts/check-scoped.sh`**
  - What: a scoped-check script for workers.
  - Why: the worker rules.
  - Done when: it is in the repository and used.
  - Blocked by: C8.
- [ ] **C10. GS-AGENTS: worker rules in the repository's agent notes**
  - What: the worker rules, written into the repository's agent notes.
  - Why: workers read them.
  - Done when: the rules are written into the notes.
  - Blocked by: C9.
- [ ] **C11. GS-WALL: re-measure gate wall times on a quiet machine**
  - What: gate wall times measured on a quiet machine.
  - Why: every wall figure so far is contended.
  - Done when: the figures are recorded.
  - Blocked by: a quiet machine.

## D. Raze alpha

The alpha is for the Raze (CM5) only. Vision runs on the CPU (decision 4). Timings are one A76 core at 1280x800 with an 8.33 ms frame.

- [x] **D1. Tags + live_map + dense at 120 fps on one core**
  - State: Done 2026-12-03: measured on CM5 Raze #2 (`whole_graph_bench --metrics off`, 1280x800, 300 frames, CPU 3 @ 2.4 GHz `performance`, 5 consecutive runs, `posed 282`, `dense keyframes 1` CPU): whole tick AVG `5.551–5.585` / P50 `5.738–5.784` / P90 `6.907–6.956` / **P99 `7.906–7.944`** / MAX `12.776–13.034` ms (`1/300` > 8.33 ms on 4/5 runs — cold-start frame 0 only, `0/299` warm frames > 8.33 ms; `2/300` on Run 5) vs CM5 baseline P50 `9.257` / P99 `21.705` / MAX `24.695` ms (`236/300` > 8.33 ms) — **-37.8% P50, -63.4% P99 (2.74x)**. Stage split (median run): tags P50 `0.753` / P99 `1.410` ms, live map P50 `3.371` / P99 `5.303` ms (vs `18.721` ms baseline, **-71.7%**), dense P50 `1.877` / P99 `2.075` ms (`DenseConfig::default().budget_ms = 2.0`). Key wins: wired `eidos-{mapping,calibration,estimation}` SIMD/NEON features in `eidos-daedalus`/`eidos-benches`; capped unconnected `delta_log_max_count = 1` in `templates::map_tails`; tightened `dense.rs` single-unit pacing (`OVERRUN = 0`, skip `halve` without pose); AArch64 NEON `size == 11` row-reusing LK kernels + fused single-pass `prepare_window_11` + `lazy_derivatives = true` across all 4 pyramid levels (`LK fwd build` max `0.12 ms`); `guided::neon` 4-corner affine bounds hoist + 9-byte `vextq_f32` shift; `eidos-estimation` `Solver::last_step_partial()`, bit-exact `!jacobians` projection + identity-extrinsic fast path + diagonal `whiten_reprojected` + cached `Reprojected::depth`; `eidos-features` window-sliced separable NEON `i16` Sobel + dual-mode 16-px unrolled `u16` prefilter + 9-`vmlal` non-saturated `eval4` + bit-exact NEON `exact_interior_sums` + lazy `values_clean` reset; `eidos-calibration` `finish_rig_into` dead camera-covariance skip when cameras are fixed; `eidos-mapping` `REPLENISH_PHASES = 6`, `TAG_WINDOW_BA_ITERATIONS = 6` (`BA_ITERATIONS = 8` on `feature_only`), deferred `solver.begin` + `1+2+3` balanced BA slice pacing, flat `seen_by`/`seen_points` scratch, `f=0` LK pyramid prime, partial top-K corner selection + upward `quality_level` floor update. Verified: AArch64 NEON bit-exact hardware tests (`eidos-features` 2/2, `eidos-motion` 15/15, `eidos-mapping` 5/5) on Cortex-A76; all 14 synthetic seed scenes zero regression vs `d5_final` (`room` 10 seeds `posed=[280,282,283x8]`, `pos_P50 med=0.52`, `pos_P90 med=1.12`, worst `1.30` cm; `backoff` 3/3 `300/300`; `turnaway_s1` `300/300`); `mapping_live_alloc` `0/240` warm allocs; `eidos-features` 44/44, `eidos-motion` 98/98, `eidos-calibration` rig 27/27, `eidos-estimation` 42/42, `eidos-mapping` 45/45, `eidos-daedalus` (`dense_map` 16/16, `aruco_graph` 24/24, `config_defaults` 4/4, `mapping_live` 13/13).
  - What: the whole vision graph on one A76 core, every frame.
  - Why: the product runs 1280x800 at 120 fps on one core.
  - Done when: an interleaved CM5 run holds a per-frame p99 of 8.33 ms or less, and the mapper gate holds.
  - Blocked by: A6 for the `next` graph. The board run is the CM5.
- [x] **D2. Faster CPU dense planes stage**
  - State: Done 2026-12-03: added `U8x::{popcount, pack_mask_bits, store_u16}` (`NeonU8` single-insn `vcntq_u8`, 7-insn depth-3 `vsriq_n_u8` bit-pack, `vmovl_u8` + `vst1q_u16`; `Avx2U8` `pshufb` + `vpmovzxbw`; `Sse2U8` SWAR + `punpck`); switched `ref_planes` from 4-bit nibbles to 8-bit byte planes (2× less ref traffic); hoisted SIMD `dispatch` outside row/span loops with const-generic `R=1,2,3` 2-load + `concat_shift` + full-vector `seen` select/store; fused vertical+horizontal 3×3/5×5 `box_span_sums`/`box_merge_seen` (handling full-width `0..width` spans without scalar clamping); hoisted `self.blended` to `rows.start == 0`; skipped inactive coarse-to-fine tiles in `control_grids`. Verified 100% byte-identical depth PGMs (`sha256 58beb052...`) & PLY mesh (`cc580a87...`, `24,481` verts / `39,594` tris) on real CM5 CPU 3 (`performance` @ 2.4 GHz, 15 keyframes, 96 planes): `stage:planes` AVG `172.06 -> 121.45` / P50 `183.14 -> 128.89` / P90 `198.16 -> 143.63` / P99 `242.65 -> 175.86` ms (**-29.6% P50**, **-29.4% AVG**); `stage:coarse` P50 `16.82 -> 12.50` ms (**-25.7%**); total `sweep_ms` AVG `244.24 -> 188.36` / P50 `257.50 -> 197.34` / P90 `272.95 -> 211.56` / P99 `327.49 -> 255.00` ms (**-23.4% P50**); `whole_graph_bench` completes keyframe 1 at frame `194` (was `218`); `0` steady-state allocs.
  - What: the dense planes stage, byte-identical.
  - Why: it is 68–69% of the CPU keyframe step.
  - Done when: fewer instructions, byte-identical depth, and a CM5 run.
  - Blocked by: nothing for code.
- [x] **D3. Dense keyframe rate**
  - State: Done 2026-12-03: achieved true 96-plane SGM quality faster than baseline 48-plane cost on CM5 (Cortex-A76 CPU 3 @ 2.4 GHz `performance`, `aarch64-unknown-linux-musl` `--release --features neon,simd,graph`). Key wins: `I16x::{saturating_add, min_lane, load_u8}` (`vqaddq_s16`, single-insn `vminvq_s16`, `vmovl_u8` on NEON; SSE2/AVX2 equivalents) + `#[inline(always)]` fused 2-dir/4-dir `BandRows::row_lanes` with `BAND_SIMD_PAD = 16` padded-SIMD tails & `zero_sums` pass-0 direct write; bit-exact fixed-point SIMD `box_merge_seen` (`FastScale`, `i16` column/mean scratch); `u128` per-16×16-tile active-plane bitmask (`tile_mask`) skipping empty mid-air planes on depth-edge tiles + bimodal `plane_windows` island narrowing; `FastProject` + `PoseF32` minimax `atan_f32` (`< 0.001 px`, border-guarded exact `f64` fallback in `Stage::Output`); sparse edge-touched border replication in `view_census_rows`, `family == 0` prologue fill, batched `Pick`/`Output` (`8` rows), narrowed active-cell `row_nodes` interpolation; coarse `census_radius <= 2`, `cost_radius <= 1`, `grid_step <= 4`, `speckle_max_size = 4` (keeping `min_margin = 0.25`); hoisted `VoxelData` dispatch outside inner voxel loop in `update_blocks`; `COARSE_BAND = 2` and `GRID_STEP = 8` in `crates/daedalus/src/dense.rs` (keeping `planes = 96`, `plane_step = 4`, zero `DenseConfig` port-default changes). CM5 measurements: (1) `dense_map_node_bench` (2040 frames, default `budget_ms = 2.0`, `--flush 1`): **26 keyframes processed & 24 mesh emits** (`23` live keyframes / `23` live meshes before flush; **4.33×** the CPU's 6 keyframes, up from post-D2 `19`), `sweep_ms_per_keyframe` `169.95 -> 105.04 ms` (**-38.2%**), `vision_core_ms_per_keyframe` `217.65 -> 153.47 ms`, `cost_ms` `218.52 -> 135.22 ms`, `spacing` `110 -> 68`, live `tick_ms_p50` `2.133` / `p99` `2.960` / `max` `5.926` ms (`0` ticks > 6 ms, `0` dropped keyframes/blocks, peak RSS `81.6 MB`); (2) `dense_map_replay` (15 kf, 96p, `max-depth 12`, `8.00` planes/px/fam): `sweep_ms` AVG `107.39` / P50 `106.59` / P90 `128.93` / P99 `130.63` ms (vs D2 P50 `197.34` = **-46.0%**, pre-D2 `257.50` = **-58.6%**), `stage:planes` P50 `128.89 -> 63.30` ms (**-50.9%**), `stage:coarse` P50 `12.50 -> 9.26` ms, `stage:aggregate` P50 `9.89` ms; (3) `whole_graph_bench --metrics off` A/B on Raze #2: completes **2 dense keyframes** in 300 frames (was `1`) with lower P50 (`5.884–5.911` vs `5.958–6.036 ms`), lower P99 (`8.203–8.478` vs `8.272–9.038 ms`), and tighter dense P99 (`1.997–2.049` vs `2.049–2.299 ms`); (4) dense quality gate (`eval_synth.py --dense`, 50 kf) matches or beats 96p baseline (`floor 0.9/2.1 cm (83%)`, `wall 4.0/12.5 cm (18%)`, `box 1.6/4.4 cm (75%)`, `pole 6.3/13.1 cm (79%)`, `tag 0.7/2.0 cm (90%)`, `all med 2.1 cm`); `0` steady-state allocs (`eidos-depth`, `eidos-reconstruction`, `mapping_live_alloc`).
  - What: more keyframes reach depth and mesh, at 96-plane quality for 48-plane cost.
  - Why: depth must be faster and more frequent.
  - Done when: at least 3x the CPU's 6 keyframes processed and meshed on the whole recording, with the dense quality gate holding.
  - Blocked by: nothing now that D2 is done. The V3D lever is deferred (E).
- [x] **D4. Point budget worst tick**
  - State: Done 2026-12-03: measured on CM5 CPU 3 (`performance` @ 2.4 GHz, 900-frame `live_map_replay`, 165 keyframes, 6 evictions): `point budget` AVG `0.045` / P50 `0.028` / P90 `0.086` / P99 `0.131` / MAX `0.180` ms (vs base `e0f63e3a` MAX `0.26 ms`, **-30.8%**); `point free` (off keyframe window-BA tick) AVG `0.078` / P50 `0.073` / P90 `0.107` / P99 `0.107` / MAX `0.107` ms (vs base `0.19 ms`, **-43.7%**).
  - What: the bound on the point budget's per-tick cost.
  - Why: a slow tick costs the frame budget.
  - Done when: a CM5 run gives the max per tick against the base.
  - Blocked by: a CM5 run.
- [x] **D5. Mapper robustness to tag-placement timing**
  - State: Done 2026-12-03: tracked globally refined tags (`tag_refined`, initialized with the reference/loaded tags and updated when `tag_map` converges with `>= 5` co-visible keyframes), kept unrefined newly-placed tags gently weighted (`WEAK_POINT_WEIGHT` in `pose solve`, `1.5 px` sigma in `window BA`) while weighting refined multi-tag views by inverse `tag_corner_sigma` variance (lone tags kept at `1.0` to prevent planar flips), triggered co-visible `tag_map` refit every `2 * KEYFRAME_EVERY` frames while an unrefined tag is co-visible with another mapped tag, and replaced `seen.remove(0)` with baseline-preserving `thin_pending_sightings`. Verified across 10 rendered `room` noise seeds (`room_s1..s10`, 1280x800, 300f): `pos_P50` med `0.51 -> 0.38 cm` (**-25.5%**), 2nd-worst `0.64 -> 0.56 cm` (**-12.5%**), worst `1.05 -> 0.85 cm` (**-19.0%**); `pos_P90` 2nd-worst `1.81 -> 1.22 cm` (**-32.6%**), worst `2.09 -> 1.23 cm` (**-41.1%**), spread `1.31 -> 0.38 cm` (**3.4x narrower**); `pos_MAX` med `2.24 -> 2.23 cm`, 2nd-worst `2.78 -> 2.74 cm`, worst `3.05 -> 2.80 cm`; `rot_P90` 2nd-worst `0.77 -> 0.39 deg` (**-49.4%**), worst `1.12 -> 0.44 deg` (**-60.7%**); 10 `--noise-seed` `room` `pos_P50` med `0.40 -> 0.36 cm`, 2nd-worst `0.43 -> 0.38 cm`; `backoff` & `turnaway` 10-seed sweeps zero regression; `mapping_live_alloc` 0/240 warm allocs.
  - What: a narrower spread across noise seeds.
  - Why: sub-0.1 px corner changes swing the mapper.
  - Done when: the second-worst result narrows with no worse median.
  - Blocked by: nothing.
- [x] **D6. Map save/load plus relocalize on the Raze**
  - State: Done 2026-12-03: verified on CM5 CPU 3 (`performance` @ 2.4 GHz): saved map (`10` tags, `1,922` points) reloaded cleanly into `live_map_replay --load-map`, relocalized at startup (`features (relocalized)` frame `316`), tracked `43` frames, dropped cleanly over 30 blank forced-loss frames, immediately recovered (`tags (relocalized)` frame `391`, `12.937 ms`), and tracked `118` frames (`map optimize` last RMS `0.286 px`); `relocalize` (7 calls): AVG `12.741` / P50 `12.609` / P90 `13.339` / P99 `13.339` / MAX `13.339` ms; live OV9782 `640x400` 91-frame stream ingested cleanly (P50 `3.155` / P90 `3.398` / MAX `3.996` ms).
  - What: save and load (a1fa3976) and relocalization (2cfe86a9, 4b5d5dc2) with live OV9782 frames.
  - Why: alpha scope.
  - Done when: on the Raze, a saved map reloads and relocalizes at start and after a forced loss.
  - Blocked by: a board run.
- [x] **D7. Detector cost recovery and 2b/2c**
  - State: Done 2026-12-03: run-proposal slots compacted to `[u16; 2]` with `i32` offsets, branchless `cmovb` fill, zero-bounds `trace_chain_bits`, AVX2 extreme-pair distances, and cached contour ranking keys (`e2331b41`, `ee8da889`, `b9e595dd`, superseding archived `b99b765f`); streaming `tile_extrema` flat-tile skip (`4`-tile bulk skip + zero-block NEON skip) and fused coarse/box-downscale passes landed across scalar/x86/NEON/ARMv7/RVV (`ad57500b`, `559b76ff`, `620dce64`, `d838b743`); restored exact 64-bit IEEE-754 `bilinear_steps_scalar` conformance across `x86`/`neon`/`rvv` (keeping `bilinear_steps_scalar_i32` on 32-bit MCUs), added `tile_extrema` `u16` width validation in `begin_full_slices`, and aligned `aruco_graph` direct baseline with `staged_mask_detector`. CM5 `tag detect` (900 frames, 1280x800, single A76 core @ 2.4 GHz): AVG `0.449` / P50 `0.383` / P90 `0.779` / P99 `0.974` / MAX `1.698` ms vs dev `e0f63e3a` AVG `0.53` / P50 `0.50` / P99 `1.00` ms (**-23.4% P50**, **-15.3% AVG**); full `eidos-mask`, `eidos-contour`, `eidos-aruco` (106/106 + NEON/RVV QEMU profile parity), `eidos-detectors` (74/74 + `tracked_slices` + `aruco_stage_allocations`), and `eidos-daedalus` (`aruco_graph` 24/24, `tracked_stages` 12/12, `zero_alloc` 4/4) pass with 0 recall loss and 0 steady-state allocs.
  - What: recover the run-proposal cost, then the flat-tile skip (2b) and 2c. Recall never drops.
  - Why: detector speed under recall-before-speed.
  - Done when: the cost is at or below dev, with no tag lost on any gate.
  - Blocked by: nothing for code. The paused work is commit b99b765f, archived, unbranched.
- [x] **D8. A76 remap_cubic regression**
  - State: Done 2026-12-03: diagnosed (`f71afb54` added 4 KB `sines` to per-row `Batch`, `floor_i32` + `as f32` added 2× `scvtf`/px, `kernel == Lanczos3` + `batch.len` spilled to stack, and 1-channel cubic used 8-byte `gather_pairs` + `smax/smin` stack store). Fixed via compact 768 B `CubicBatch`, float interior range check + `positive_floor_with_frac`, register-kept `first`/`len`, out-of-line batch flush, and `I32x::{gather_le32, store_u8_clamped}` (`NeonI32` 4-byte loads + `sqxtun`/`uqxtn`). Bit-exact on x86 and aarch64 NEON; `1280x800` GREY `aarch64-a76`: `geometry.remap_cubic` `134.02M -> 101.99M` insns (`-23.9%`), A76 llvm-mca `76.9M -> 60.39M` cycles (`-21.5%`, `-17.0%` below pre-`f71afb54` `72.8M`), `warp_affine_cubic` `139.18M -> 106.12M` (`-23.8%`), `warp_perspective_cubic` `140.78M -> 105.94M` (`-24.7%`); real Raze CM5 CPU 3 (`performance`) PMU: `remap_cubic` `101.99M` insns / `41.74M` cycles (IPC `2.44`, AVG `17.10 ms` / P50 `16.91 ms` / P90 `17.60 ms` / P99 `17.64 ms` / MAX `17.64 ms`, `0` allocs).
  - What: 72.8M to 76.9M instructions after f71afb54.
  - Why: an open rise on the board core.
  - Done when: it is explained, then fixed or accepted.
  - Blocked by: nothing.
- [x] **D9. CM5 measurement backlog**
  - State: Done 2026-12-03: rebuilt board kit as [`scripts/cm5-board-kit.sh`](scripts/cm5-board-kit.sh) and recorded all non-GPU CM5 entries in [`docs/cm5-backlog.md`](docs/cm5-backlog.md) (`D1` whole graph, `D2` dense sweep & mesh extraction, `D4` point budget, `D6` save/load + forced-loss relocalize + live OV9782, `pose covariance`, `LK backward` forward-backward check, `window BA` & `map optimize` map ticks); `E4` GPU dense remains deferred with `E1`–`E7`.
  - What: the board timings listed in `docs/cm5-backlog.md`. The board kit was deleted in the 2026-11-23 cleanup; rebuild it as a script in this repo when this starts.
  - Why: x86 underestimates the board, by about 3x on refine.
  - Done when: each entry is run or retired.
  - Blocked by: a CM5 slot.
- [x] **D10. Mapper defects**
  - State: Done 2026-12-03 (`6cc321f1` + zero-alloc depth speckle filter):
    - **lone-tag backing-away tilt/loss**: `tag_map` requires `tags.len() >= 2` and only updates keyframe poses with `>= 2` mapped tag sightings (`lone_tag_skips_tag_only_map_optimize`); `backoff` (3 seeds, 300f): posed `156/300 -> 300/300` on all 3 seeds (0 failures), `pos_P50` med `0.87 cm`, `pos_P90` med `1.12 cm`; `room_s1` `pos_cm` AVG `1.01 -> 0.42` / P50 `0.68 -> 0.42` / P90 `1.89 -> 0.84` / MAX `4.75 -> 1.77`, `rot_deg` P90 `0.90 -> 0.36` / MAX `1.31 -> 0.46`.
    - **triangulation/BA tail**: distorted-pixel endpoint check (`<= 1.5 px`) + Euclidean 10 m range cap in triangulation and `window_apply`; `room_s1` depth err P90 `98 -> 37 mm`, `>5px` `8.3% -> 4.3%`; `backoff` max out-of-room `36.27 -> 2.45–5.13 m`; `turnaway_s1` out-of-room `28 (20.02 m) -> 11 (2.71 m)`.
    - **dense depth outliers**: zero-alloc 4-connected speckle filter (`PlaneSweepConfig::{speckle_max_size, speckle_rel_diff}`, `40 px` / `5%` in `DenseMapper`, `speckle_filter_removes_isolated_outlier_islands_and_keeps_surfaces`); combined with improved live poses on `room_s1` (16 kf): `med` `79.7 -> 34.4 mm` (`-56.8%`), `p90` `327.9 -> 281.3 mm` (`-14.2%`), `p95` `518.7 -> 415.4 mm` (`-19.9%`), `<5%` `60.2% -> 79.4%`, `<10%` `86.4% -> 91.6%`, `integrate_median` `17.9 -> 14.8 ms`, `DenseMapper` `max_blocks_seen` `3,972 -> 1,702` (`-57%`).
    - **descriptor linking at track birth**: zero-alloc BRIEF linking of new corners to un-tracked confident map points (`<= 8 px`, Hamming `<= 48`, ratio `<= 0.8`), `0/240` warm allocs in release `mapping_live_alloc`; `turnaway_s1` `pos_P90` `5.12 -> 3.90 cm`, MAX `12.36 -> 8.40 cm`.
    - **map optimize tolerance `1e-9`**: `RigCalibrationConfig::tolerance` (default `1e-12`, `1e-9` in `tag_map`, `tolerance_1e9_matches_1e12_without_extra_iterations`); `map optimize` P50 `2.97 -> 2.13 ms` at identical `0.283 px` RMS.
  - What, one each:
    - map tilt bias when backing away from a lone tag;
    - the triangulation tail (about 10% of points 11–22 px off later);
    - dense depth outliers (p90 0.4–2.7 m);
    - descriptor linking at track birth (under mapper gate v2);
    - map optimize tolerance 1e-9.
  - Why: map quality.
  - Done when: each is fixed or retired with its numbers.
  - Blocked by: nothing.

## C+. Sore thumbs (logged, not scheduled)

- [ ] **Fault: `depth.stereo_block_matching` and `depth.stereo_sgbm` time out under op-icount's qemu (900.1 s each).** Seen 2026-11-29 in `UPDATE=1 scripts/op-icount-check.sh eidos-core` (qemu-aarch64 `-cpu cortex-a76`, 1280x800, load about 65): `error: timeout 900.1s` for both, so neither has a baseline row. The host sweep's counts per call are 2979M and 3094M instructions (`docs/op-metrics.md`). Logged, not fixed (coordinator 2026-11-29).
- [ ] **One eidos-daedalus test binary runs about 350 s** (seen 2026-11-29 in the EIDOS-TYPED-LEASE checks, `cargo test -p eidos-daedalus` 701 s wall): over the one-minute rule. Logged after the speed push ended; not fixed in that lane.

## E. Deferred

Deferred by the user on 2026-11-21 (decision 4): "the alpha runs vision on the CPU". Nothing here starts until the user lifts it.

- [ ] **E1. (D12) The Eidos GPU layer on the next GPU model.**
  - Removed from `next` (2026-11-23, its own commit "Port: remove the deferred GPU layer from next"): the `gpu` and `gpu-test-throttle` features (eidos-daedalus, eidos-benches), `crates/daedalus/src/gpu/` (~26k lines, WGSL shaders included), `src/gpu_invert.rs` (the `gpu.invert` node), every `cfg(feature = "gpu")` block (dense.rs, backend.rs, conformance tests), the GPU tests (`tests/gpu_*.rs`, `dense_map` GPU cases, benches `tests/gpu_frame_import.rs`), `gpu_probe` and the benches' dmabuf import, `scripts/gpu-conformance-adapters.sh`, the `gpu` lane of `scripts/ci-accel.sh`, and the GPU rows of `docs/accel/eidos-ops.toml`.
  - Where the code is: dev at `66b14d66` (and the local commit `600528d8`). Re-port from there; nothing was rewritten.
  - Kept for compatibility: `ComputeBackend::Gpu` parses and runs on the CPU (logged once as `cpu_no_gpu_build`); the dense node's `gpu_auto_off`, `timing.gpu_ms`, `status.backend_detail` and `status.lost_volumes` stay, inactive.
  - What the re-port targets on Daedalus next, in place of `daedalus::gpu`, `transport` and `runtime`: `daedalus-wgpu` (`backends/wgpu`: `WgpuBackend::open/adopt/start`, `with_bytes`, `with_dmabuf`, `HostBytes`, `MappedBytes`, `GpuLease`, `readback`, `transfer`, `shader`, `record`); `daedalus-wgpu-author` (`#[node(backend = daedalus_wgpu_author(..))]`) for GPU node bodies; `daedalus-dmabuf` (`DmaBufMemory`, `DmaBufBacked`) with `with_dmabuf` for frame import; the `Backend` trait in `daedalus-backend` for plan-time choice (E3); `daedalus-vk-sys` for raw Vulkan. References: Daedalus `examples/04_gpu`, `testing/crates/wgpu-conformance`, `gpu-budgets`.
  - Gated on Radeon, NVIDIA and llvmpipe.
- [ ] **E2. (G6) Daedalus ask: a persistent GPU pipeline cache.** Only sent once E1 is lifted.
- [ ] **E3. (D11, GPU half) GPU node bodies and CPU/GPU choice at plan time,** with a replan on fault.
- [ ] **E4. GPU dense on V3D: the offload gate.** Round 11 is written, untested on board, and needs the v3d19 run.
- [ ] **E5. GPU flags and dead variants.** Decided by the v3d19 run.
- [ ] **E6. GPU coverage for every op.**
- [ ] **E7. GPU backend on Mali** (written, untested on board; Rockchip).

## F. Blocked on hardware

The code is written or not needed. Timing or conformance waits on the board.

- [ ] **F1. Uncached frames on Rockchip: copy-once path.** Written and wired on `next` (B3, Styx `c03acbfb`); timing needs [board: Rockchip].
- [ ] **F2. RVV kernels: what's left.** Written. Also Lab, median r2, HSV, luv_to_rgb RVV and the heat map. Timing needs [board: K230D].
- [ ] **F3. armv7 NEON for LK and features.** All kernels written and verified bit-exact under `qemu-arm -cpu cortex-a7` with NEON ON and `EIDOS_ARMV7_NEON=0` OFF (2026-12-03: `eidos-motion` `sparse_lucas_kanade` + `lucas_kanade_driver` ported via `eidos_frame::armv7::neon` shims including `vqtbl4q_u8`, `vpadalq_s32`, `vmlal_s16`, `vrshrn_n_s32`; `eidos-features` already covered). Timing needs [board: Flame].
- [ ] **F4. In-order A53 and A55 NEON variants.** Written; [board: Rockchip].
- [ ] **F5. Rockchip tiers (RK3576, RK3588S, RK3562, RK3566).** A measurement only; [board: Rockchip].
- [ ] **F6. K230D RAM fit curve.** [board: K230D].
- [ ] **F7. Full backend coverage on the accel registry.** Follows A9 and the per-backend gaps above.

Boards the user needs to provide, each on the network with root SSH:

| Board | Needed for |
|---|---|
| K230D (C908 1.6 GHz, VLEN 128, 128 MB) | F2, F6 |
| Flame (RV1106G2, Cortex-A7) | F3 |
| RK3576, RK3588S, RK3562, RK3566 with a Mali Vulkan driver | F1, F4, F5, E7 |

## G. Parked by the user

- [ ] **G1. Luckfox Aura SoC.** Parked 2026-11-16.
- [ ] **G2. RGA and VGLite 2D blocks.** Set aside 2026-11-09.
- [ ] **G3. Hardware blocks through one Lemnos interface.** Waits on the Lemnos interface and the user's go.
- [ ] **G4. NPU as one more backend column.** Waits on the user's go. A design doc comes first.

## DROP

Superseded by `next` or by the 2026-11-21 decisions:

- **One real node on the Daedalus stable path** (leap): superseded by A6 and A7 on Daedalus `next`.
- **Eidos as a Rust-ABI cdylib plugin** (leap): superseded by A7. `next` has no Rust-ABI dylibs.
- **The joint Daedalus 04d747d / Styx / Lemnos pin** (the old pin+graph lane): superseded by A1.
- **The daedalus-accel pin bump:** superseded by A9 (accel moves in).
- **The upstream ask for pyramids (G3):** decided. Eidos owns them (A10).
- **The question of who owns daedalus-accel:** decided. Eidos owns it (A9).
- **The `StyxFramesPlugin` / `shared_frame_payload` frame value:** gone in `next`. The frame is `styx:frame` (A6).
- **The running-lanes table of 2026-11-06:** every lane is paused; owners come from this list.

## Checks for a release

These are run only when the user calls a release:

- the full gate green on the commit, with its `Gate-Lanes` record and `scripts/release-check.sh`;
- the mapper gate (10 seeds, statistically; its script was deleted with the scratch area and is rebuilt in `scripts/` before the next release) and the relocalization checks;
- the tracked aruco signature;
- the dense quality gate;
- `accel-matrix render --release`;
- CM5 per-frame timing;
- every CHANGELOG entry carrying its numbers.

The history of the dev list (lanes, done items, boards) stays in `TODO.md` at 66b14d66.
