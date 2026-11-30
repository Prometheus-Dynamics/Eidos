# Eidos `next`: the work list

One list for the `next` line. `next` was cut from dev 66b14d66 on 2026-11-21. The port (A1 to A10, with the follow-up fixes) is committed and goes out with the gate-green push of 2026-11-23; the DO queue below is the order from there.

**Targets.** Eidos builds on Styx `next` 5b2ec966 and Daedalus `next` d706b698, the pair Styx pins, with Lemnos 4142842c as Styx pins it (moved 2026-11-29 from Styx 48186131 / Daedalus 0ceb8b08 / Lemnos 1a89c101 for STYX-FRAME-PORT: styx:frame v2 with generations and reclaim (Styx e5f7a134) and the keyed host feed (Daedalus d706b698); DO-2's follow-ups below stay open). Eidos uses the Daedalus rev that Styx pins, so the graph holds one Daedalus and one type registry; the two pins move together, only as a pair.

**Detail behind section A.** The scope note it cited was deleted with the scratch area in the 2026-11-23 cleanup; section A is done except the items still open below, and each open item carries its own detail.

**The user's decisions, 2026-11-21.** The list is built on these:

1. Image pyramids and companion levels are Eidos's. Styx `next` calls them graph work.
2. daedalus-accel is Eidos's. It moves into this repository as one of its own crates, and the external git pin goes. It has no dependencies, so this is a move, not a rewrite.
3. The plugin stays a Daedalus plugin, rebuilt on Daedalus `next`'s loader: `daedalus_loader::export_plugin!` with `PluginDef`/`NodeDef`, and only fixed-layout data across the boundary. In-process nodes use `next`'s `#[node]`.
4. The Eidos GPU layer is deferred. That means the ~26k-line wgpu layer, D12 and the Daedalus ask G6. The alpha runs vision on the CPU.

**How items read.** Each item has an id, what it is, why, done when, and blocked by. The DO queue is the order work is taken in, and each item is worked to completion before the next starts. Board items stay "written, untested on board" until they run on the board. Versions stay `1.0.1-dev`, and releases are the user's call.

## DO queue

Done: A0 to A10 as committed (see each item's state), B2/B3 dead paths removed, the op-icount regressions of the port fixed, the backend matrix regenerated without the GPU column (E1).

Next (coordinator 2026-11-29), in order:
- CATALOG-PARAM-META (coordinator 2026-11-30, from DAEDALUS-PIN-308BC541): give catalog params labels, units, descriptions and defaults on their Daedalus ports (`OwnedPort::{label, unit, description, default}`), so editors show them. `ParamSpec` has a name, summary and default but no label or unit: add `label` and `unit` (`#[param(label = "...", unit = "px")]`; label defaults to the title-cased name; units written where the doc names one, about 100 of the 435 params), map them and the summary in `catalog::node::owned_decl`. A port `default` makes the planner inject the constant (`planner solve/consts.rs`), a new runtime path: add it only with a graph test that the injected default gives the same output as the catalog's own default.
- DAEDALUS-ICOUNT (coordinator 2026-11-30, from DAEDALUS-PIN-4A49204A; filed, not started): step:op-icount counts only the image ops of the op crates (`docs/op-icount-baseline.csv`), so eidos-daedalus is always not-run(no-baseline-op) and no gate counts the per-tick overhead of a catalog node (`CatalogStep` around its op) or of a graph tick; only the wall-clock benches see it (`crates/benches/src/bin/aruco_graph_overhead.rs`). Add counted rows for the catalog step tick and a small graph tick, so a Daedalus bump or a node change that adds work per tick moves a counted row.
- CONTOUR-RANK-KEY-CACHE (coordinator 2026-11-30, from ISOLATED-RISES): `ContourRanker::apply` and `select_top_n_into` call `metric_value` inside `sort_by`, so every comparison recomputes both contours' metric (O(N log N) evaluations, each an `analyze_contour` or `contour_shape_metrics` pass over the points). Compute each contour's key once (N evaluations) and sort the keys, keeping the current order exactly (`sort_by` is stable; NaN and ties compare `Equal`, descending reverses). Pin it with a test against the current comparator, and report the `contour.rank_contours` op-icount row.
- MAPGATE-REAL-REBUILD (debt, coordinator 2026-11-30): the mapper gate's 1280x800 grey recording (2042 frames) and its reference map are lost from this machine, so verdicts are synth-only (`MAPGATE_SYNTH_ONLY=1`, 3 of 15 cells). Once the target firmware runs on the dev board, record a new 1280x800 grey sequence with the device's sensor data, build its offline reference with the documented tools (`tag_map_replay`), keep both with `SHA256SUMS` under `/mnt/ssd-samsung/eidos-mapgate/`, and write their paths and sums into `benches/mapper-gate/README.md`; then rebuild the nulls' and C1's verdicts on all 15 cells.
- LANE-CLIPPY-CHECK: a cheap pre-gate check that runs each backend lane's own `clippy --all-targets -D warnings` and test builds (no qemu) for chosen lanes, e.g. `scripts/gate.sh --check-only <lanes>`. `LANES_CHECK_ONLY=1` is `cargo check --tests` only (no clippy, no link), which missed CATALOG-FRAME-REF's cfg-only literals until the gate.
- DAEDALUS-MUSL-LDL: eidos-daedalus test builds for aarch64-unknown-linux-musl and armv7-unknown-linux-musleabihf with rust-lld fail with `unable to find library -ldl` (wgpu). Pre-existing on f8f05879; eidos-daedalus is not a backend-lane crate, so no gate lane builds it.

0. **SPEED, the only work now (user rule 2026-11-24, the one-minute rule):** every build, check, gate, simulation and emulation finishes in under 60 s wall, also at machine load 100. Cuts K0 to K9 from the time inventory (`/mnt/ssd-samsung/coordinator/time-inventory/eidos.md`), landed in batches, each gated once, measured (median wall and load) against the 2026-11-23 numbers: full gate 8,988 s, TODO re-gate 1,525 s, op-icount 1,275 s, host 712 s.
   - Batch 1: K0 docs/notes push without a gate; K1 per-lane selection bases; K2 op-icount content keys; C1 GATE-BOUNDS (86ea71b1); the working area and its setup script (`scripts/setup-workarea.sh`, `scripts/nice-run.sh`).
   - Batch 2: K7 side-by-side tracks, K8 host nextest and split slow host tests.
   - Batch 3: K6 emulated opt-level 2, K3 qemu counting plugin, K9 CARGO_INCREMENTAL=0.
   - Batch 4: K4 pipeline tests per ISA (kernel conformance on all 7 variants with the exact inputs the pipelines produce; a change to a variant's code runs its full pipeline; the all-7 sweep nightly), K5 small fixtures that reach the same code paths (full size kept on the host).
   The items below wait until speed is done.
1. Push `next`: done 2026-11-23 (37fed761).
2. The bump to Daedalus `next` 0ceb8b08 plus the Styx `next` head (see Targets), in one change:
   - hand-built NodeDecl gets `provider: daedalus_registry::provider!()`; hand-built StepUnit `patch: None`; CPU Setup `readers: None`; hand-built ConfigDecl `self_check: daedalus_registry::self_check::nothing`;
   - `registry.config_faults()` replaces `config_defaults_match_their_port_defaults` (kept only for fields the helper skips, named);
   - audit templates and goldens for a graph constant on a wired input (now refused by name); `#[derive(WireForm)]` on linked types a plugin or worker reads;
   - the fanned-edge policy rule (per_tick for "this frame's" input into a stage that may skip ticks, latest_only for inputs read every tick, FIFO only for backlog) on all six points incl. templates, written once in the graph-author docs, with a skipped-then-fired tick test per graph; the untracked group under a host FIFO edge first;
   - stage timing back on Daedalus node metrics (B10);
   - B15: `step` back on the 10 fields via `#[port(min, max, step)]`, the catalog step half restored, and the PR B list (templates, goldens, defaults, test constants and declared defaults that PR B would refuse);
   - `downscale_missing` description fixed (next frames carry no companion); the graph-overhead benches re-baselined.
3. PYRAMID-ONCE (under A10).
4. The following pair (feed_typed type check, codec conversions, the `#[node]` plugin export): fill the plugin node table (A7).
5. FOLLOWUPS (approved 2026-11-22; the list is this line): fast PR gate vs milestone qemu gate; emulated-lane test runtime; workspace and test-binary consolidation; file-size split of mega-files; drop wgpu from CPU-only eidos-daedalus once B6 lands. (Item 3, one `CpuRead` per op with a `Copy` `RowSlice` in kernels, landed with the op-icount fixes.)
6. C1 GATE-BOUNDS: land.
7. A11 build forms.
8. A12 API review.
9. D1 to D10, the alpha rows.
10. C2 to C11, gate work.
11. A13 no_std tags for MCUs.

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
    - Blocked by: B2, or a decision to produce progress in Eidos.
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

- [ ] **A7. MV-D10: the plugin on the loader (decision 3)**
  - State: On the loader 2026-11-23 with an empty NodeDef table; filled by Daedalus's `#[node]` plugin export (DO-4).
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

- [ ] **A10. Pyramids (decision 1)**
  - State: `eidos_frame::pyramid` (box levels) landed 2026-11-23; PYRAMID-ONCE below is what is left (DO-3).
  - What: Eidos's own pyramid and level op, and the value that carries levels with a frame through graphs (see A5.4). It may build on `styx_simd::box2_row` for the downscale row.
  - Why: Styx `next` leaves pyramids to graph work, and the detectors, motion and mapping use levels.
  - Done when: every former companion or pyramid user reads Eidos levels, and detector and tracking outputs are byte-identical to dev.
  - Blocked by: A5.4.
  - Removed on next (2026-11-23): the always-off `host_pyramid` stub in crates/daedalus/src/mapping.rs (returned an empty Vec, so the mapper's calibrator was never handed levels; it builds its own half level). Comes back as PYRAMID-ONCE below.
  - [ ] **PYRAMID-ONCE.** One Eidos pyramid value per frame, built once, pool-backed, planner-placed conversion from styx:frame, read by level k by detectors/mapper/LK/dense; replaces SHARED_LEVELS and the four separate downscales; bit-identical 2x2 box.
    - How: `#[node(.., conversion(cost = ..), state(..))]` from the frame type the nodes read (`styx:frame`) to the pyramid type; every reader borrows `&Pyramid` so Daedalus's CONVERT-ONCE (0ceb8b08) shares one conversion and one state per source output; each reader's edge is latest_only or per_tick (a FIFO would hold pool levels).
    - Done when: outputs bit-identical (goldens do not move); level buffers from a fixed pool, an empty pool is a counted skip, never an allocation or a block; plain styx:frame readers unchanged; the cost shows as the conversion's own node-metrics time; Explain `added` shows the one shared node with its readers.
    - After it, separate and off by default: the hardware isp_second standing in for level 1, labelled and measured against the box result.
    - Blocked by: DO-2.

- [ ] **A11. Static and shared build forms**
  - What: the build forms carried over from the architecture leap, redone for the loader plugin and the in-process crates.
  - Why: the consumer app needs a form to link.
  - Done when: both forms build and pass the node tests.
  - Blocked by: A7.

- [ ] **A12. API dedup and review before the C surface freezes**
  - What: one review of the public API and `crates/capi` after the port.
  - Why: the C surface is hard to change once others link it.
  - Done when: the review is written, and its changes have landed.
  - Blocked by: A7.

- [ ] **A13. no_std (alloc-only) tag detection for riscv32 and thumb MCUs**
  - What: the alloc-only detection path, carried over from the leap follow-ups.
  - Why: MCU targets.
  - Done when: tag detection runs on the bare lanes.
  - Blocked by: A5.9, and B5 for riscv32imc.

## B. Upstream asks

Eidos doesn't copy dependency features; each gap is asked of its owner. Ask texts are in `docs/upstream-asks.md`. State checked against Styx `next` d80afe0c and Daedalus `next` on 2026-11-23. Confirmed sent (2026-11-23): B10, B12, B13, B15 to Daedalus (each has a Daedalus commit). Not confirmed sent: B1, B2, B3, B4, B6, B7, B9 to Styx and B11, B14 to Daedalus; the coordinator takes the Styx asks and A6.1 up with Styx when work resumes.

- [x] **B1 (G1), Styx:** the graph frame (`StyxFrame`) exposes plane layouts and a way back to the frame. Landed: Styx e5f7a134 (`StyxFrame::lease() -> Option<&ErasedLease>`, `entry()`, styx:frame v2 generations, `try_reclaim`); the Eidos nodes take `styx:frame` (A6.1).
- [ ] **B2 (G2), Styx:** row progress on frames, for row-slice detection. It blocks A5.7.
  - Removed on next (2026-11-23): sliced-frame handling in the eidos-daedalus tracked group (plan/windows/fine_windows/fine_band slice paths, aruco/sliced.rs) and tests/sliced_frames.rs; on next the nodes get complete frames (no progress), so they read each frame whole. Comes back with B2: dev 66b14d66 crates/daedalus/src/aruco/sliced.rs, tests/sliced_frames.rs; the `sliced_quads` ports are kept inactive.
- [ ] **B3 (G4), Styx:** a hint that memory is uncached, for the copy-once path. It is needed by A5.6 and by F1.
  - Removed on next (2026-11-23): the copy-once path for frames the CPU reads uncached (ResidentLuma slots, is_uncached, mapping previous_copied; also the eidos-daedalus shared host copies it gated: `shared_resident`, `SharedLevels` copy spares, mapping `ResidentLevels`) and three tests of dev 66b14d66 crates/frame/src/tests/resident.rs: uncached_rows_copied_as_they_become_final_match_one_copy, a_slot_follows_its_frame_from_uncached_to_cached, uncached_copies_allocate_nothing_once_warm (plus, on next, cached_dmabuf_frames_are_read_in_place, which tested only the removed slots). This is the Rockchip copy-once path (O-ROCKUNC): a performance loss on boards whose ISP buffers are mapped uncached, not on the Raze (CM5). Comes back with B3. `ResidentLuma::host_copy` and `refill` stay as library functions.
- [ ] **B4 (G5), Styx:** a safe wrapper for caller-owned or static memory. It is needed by A5.5.
- [x] **B5 (G9), Styx:** critical-section support for targets without compare-and-swap (riscv32imc). Landed: Styx d3638daa (styx-frame `critical-section` feature, bare:riscv32imc lane).
- [ ] **B6 (G8), Styx:** turning on Styx's Daedalus support must not pull in wgpu and the shared-memory ring. It blocks A1 in a CPU-only build.
- [ ] **B7 (G10), Styx:** frame crop. It is needed by A5.2.
- [x] **B8 (G11), Styx:** a clock hook without std. Superseded: the clock is Eidos-owned (`eidos_core::time` keeps the platform clock hook, A5.8).
- [x] **B9 (G12), Styx:** a frame form that crosses the loader-plugin boundary. It is needed by A7. Daedalus `next` plugins carry values only in their crossing form or as foreign values (Daedalus `docs/plugins.md`, `docs/foreign-values.md`), so this is Styx's foreign-value frame handle, routed to Styx as FRAME-FOREIGN-VALUE (2026-11-29; not yet in Styx's TODO). An erased in-build lease (ERASED-LEASE, also routed to Styx) is for in-build boundaries only. Closed 2026-11-29: Styx e5f7a134 landed the frame handle (`styx:frame` v2, read in another build through `StyxFrame::entry`/`bytes`), and PLUGIN-FRAME-READ proves an Eidos node reads a frame of another build in place (`crates/daedalus/tests/plugin_frame_read.rs`, the Relay frame).
- [x] **B15, Styx: an M-erased lease behind the one frame key `styx:frame` (EIDOS-TYPED-LEASE 2).** Daedalus nodes take `FrameLease<()>` only, so a host pool's `FrameLease<M>` cannot reach them without a copy. The wall is the value downcast: `daedalus-value/src/value.rs:31` matches by `TypeId`, so a `FrameLease<M>` never matched a `styx:framelease` port, even on a hand-registered node. Generic registration does not get past it and is not asked of Daedalus (`#[node]` also emits module-level consts and fixed `generics(T, instance(..))` lists: `daedalus-macros/src/emit.rs:271`, `:292`, `:448-528`; `Registry::register` takes `&'static NodeRecord`, `daedalus-registry/src/registry.rs:115`). The fix is on the Styx side, ruled 2026-11-29: frames reach Daedalus through one key, `styx:frame`; `StyxFrame` holds an `ErasedLease` and exposes `lease() -> &ErasedLease` (planes, `read()`, progress, `meta_any`), landing with Styx's FRAME-FOREIGN-VALUE. Landed in Styx e5f7a134; the ports moved to `styx:frame` (A6.1). Still open: the nodes read the lease as `FrameLease<()>` (`crates/daedalus/src/frames.rs` `lease_of`), so a frame whose metadata is not `()` faults the node by name (code 107) instead of being read through `FrameRef: From<&ErasedLease>`. Closed 2026-11-29 by PLUGIN-FRAME-READ for the frame-reading nodes: a `FrameLease<M>` is read through its erased lease's entry and a CPU read window (`frames::read_frame`, `FrameRef`), no downcast, no 107 (`tests/plugin_frame_read.rs`, `FrameLease<HostMeta>`). The catalog op nodes followed in CATALOG-FRAME-REF (`tests/plugin_frame_read_catalog.rs`). `mapping.live_map` followed in MAPPING-FRAME-READ (owned `MapFrame` holder; `tests/plugin_frame_read_mapping*.rs`); no node reads `FrameLease<()>` only any more.
- [x] **B10 (G7), Daedalus:** a per-node custom metric for the stage records. Landed: Daedalus 5718e20f (node metrics, PR 344) and 24bfd9db (metrics off). The Eidos wiring is DO-2.
- [ ] **B11, Daedalus:** host input policy `Held` ignored for single-consumer slots. No Daedalus commit found; recheck at DO-2 (per-reader queues, 2f939017, may cover it).
- [x] **B12, Daedalus:** a const may set one config field through group expansion. Landed: Daedalus e7fdb59b.
- [x] **B13, Daedalus:** a per-edge policy for group-internal connects. Landed: Daedalus 9fab4fec.
- [ ] **B14, Daedalus:** fan-out host inputs treated as held, so the domain skips ticking. No Daedalus commit found; recheck at DO-2 (per-reader queues may cover it).
  - Removed on next (2026-11-23): eidos-daedalus `stage-timing` and the NodeTelemetry bridge (was a no-op sink); wire back as its own commit when B10 lands; dev 66b14d66 has the original bridge (crates/daedalus/src/aruco/telemetry.rs).

## C. Gate work

The gate scripts are shared with dev. Items land on dev, and `next` takes them by merge.

- [ ] **B15, Daedalus: a per-port `step`, with `min`/`max`, on PortDecl and `#[port(...)]`.** PR A landed (Daedalus eebfca79, `PortDecl.rule`); PR B (plan-time enforcement) waits on the Eidos list from DO-2. A downstream app's catalog and pipeline controls read min, max and step. Ask: `asks/B15-daedalus-port-step-range.md` (approved 2026-11-23; PR A `PortDecl.rule: PortRule { min, max, step, odd, policy }`, PR B plan-time enforcement).
  - Removed on next by the port: the `meta(step = ...)` of 10 config fields (dev 66b14d66: pose.rs 207/227/235/405/413, tracked_config.rs 363, dense.rs 259/271, mapping.rs 151, pnp.rs 109) and the step half of `crates/daedalus/tests/catalog.rs` `metre_and_pixel_ports_step_finely_and_enums_expose_their_options` (now `enums_expose_their_options`).
  - When it lands: put `step` back on those 10 fields, move `min`/`max` to `#[port(min, max, step)]`, restore the step assertions, and list every constant in templates, goldens, defaults and tests that the plan-time range and `#[validate]` checks would refuse (Daedalus PR B waits on that list).
- [ ] **C1. GATE-BOUNDS (GS-BOUNDS-1 to 5)**
  - What: each gate case is bounded by its own CPU time (3x its slowest green run, with a floor). A stall detector stops cases that make no CPU progress. A wall backstop classifies slow, stalled or starved, and a starved case reruns once, alone. The docs carry the CPU-weight-1 rule.
  - Why: a wall bound on a shared machine measures the neighbours, and a hung case should be cut in seconds.
  - Done when: it has landed on dev with its gate record, and the planted proof shows each of these cut and named, with the gate red and no orphans: the FIFO hang (as stalled), a busy loop (as slow) and an escaped child.
  - State: local commit 86ea71b1 on branch `gate-speed`, not pushed. Steps already green in land7, with records kept: ci, nostd, the aarch64 lane, op-icount at 196/196.
  - Resume:
    1. Rerun the gate on tree 13f32215, so lane-rvv and lane-armv7 go green.
    2. Run `proofs/plants/run-plants.sh` on a real gate.
    3. Add the trailers, run the inventory check and verify-push, then push with `safe_push.sh`.
  - Blocked by: the user's restart of work.
- [ ] **C2. GS-PAR: side-by-side gate tracks**
  - What: the gate runs two tracks inside the same 13 slots.
  - Why: wall time drops from about 8,000 s to about 4,700 to 5,000 s, with CPU-s unchanged.
  - Done when: the four proofs pass and the default is switched on:
    - A B A B wall and CPU-s;
    - unchanged case lists;
    - peak use of 13 or fewer;
    - a planted failure in each track.
  - Blocked by: C1. The code is on dev and off by default.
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

- [ ] **D1. Tags + live_map + dense at 120 fps on one core**
  - What: the whole vision graph on one A76 core, every frame.
  - Why: the product runs 1280x800 at 120 fps on one core.
  - Done when: an interleaved CM5 run holds a per-frame p99 of 8.33 ms or less, and the mapper gate holds.
  - Blocked by: A6 for the `next` graph. The board run is the CM5.
- [ ] **D2. Faster CPU dense planes stage**
  - What: the dense planes stage, byte-identical.
  - Why: it is 68–69% of the CPU keyframe step.
  - Done when: fewer instructions, byte-identical depth, and a CM5 run.
  - Blocked by: nothing for code.
- [ ] **D3. Dense keyframe rate**
  - What: more keyframes reach depth and mesh, at 96-plane quality for 48-plane cost.
  - Why: depth must be faster and more frequent.
  - Done when: at least 3x the CPU's 6 keyframes processed and meshed on the whole recording, with the dense quality gate holding.
  - Blocked by: D2. The V3D lever is deferred (E).
- [ ] **D4. Point budget worst tick (written, untested on board)**
  - What: the bound on the point budget's per-tick cost.
  - Why: a slow tick costs the frame budget.
  - Done when: a CM5 run gives the max per tick against the base.
  - Blocked by: a CM5 run.
- [ ] **D5. Mapper robustness to tag-placement timing**
  - What: a narrower spread across noise seeds.
  - Why: sub-0.1 px corner changes swing the mapper.
  - Done when: the second-worst result narrows with no worse median.
  - Blocked by: nothing.
- [ ] **D6. Map save/load plus relocalize on the Raze (written, untested on board)**
  - What: save and load (a1fa3976) and relocalization (2cfe86a9, 4b5d5dc2) with live OV9782 frames.
  - Why: alpha scope.
  - Done when: on the Raze, a saved map reloads and relocalizes at start and after a forced loss.
  - Blocked by: a board run.
- [ ] **D7. Detector cost recovery and 2b/2c**
  - What: recover the run-proposal cost, then the flat-tile skip (2b) and 2c. Recall never drops.
  - Why: detector speed under recall-before-speed.
  - Done when: the cost is at or below dev, with no tag lost on any gate.
  - Blocked by: nothing for code. The paused work is commit b99b765f, archived, unbranched.
- [ ] **D8. A76 remap_cubic regression**
  - What: 72.8M to 76.9M instructions after f71afb54.
  - Why: an open rise on the board core.
  - Done when: it is explained, then fixed or accepted.
  - Blocked by: nothing.
- [ ] **D9. CM5 measurement backlog**
  - What: the board timings listed in `docs/cm5-backlog.md`. The board kit was deleted in the 2026-11-23 cleanup; rebuild it as a script in this repo when this starts.
  - Why: x86 underestimates the board, by about 3x on refine.
  - Done when: each entry is run or retired.
  - Blocked by: a CM5 slot.
- [ ] **D10. Mapper defects**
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

- [ ] **F1. Uncached frames on Rockchip: copy-once path.** Written; [board: Rockchip]; needs B3 on `next`.
- [ ] **F2. RVV kernels: what's left.** Written. Also Lab, median r2, HSV, luv_to_rgb RVV and the heat map. Timing needs [board: K230D].
- [ ] **F3. armv7 NEON for LK and features.** Timing needs [board: Flame].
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
