# Eidos Detector Performance Handoff Prompt

You are taking over performance and correctness work in the Eidos Rust workspace.
Assume you know nothing about prior sessions. Work from the repository and measured
artifacts, not memory or guesses.

Repository:

```text
/run/media/sozo/bd1d96d9-fa81-4fac-b25e-193cfcac2dcb/Github/Eidos
```

CM5 target defaults:

```text
host: root@172.31.250.1
password: root
CPU target: Cortex-A76 / aarch64-unknown-linux-gnu
Rayon threads: 2
```

## First Actions

Before proposing or editing anything:

1. Read `VERSION_NOTES.md` from the top through V651 and search it for any idea you
   intend to try. It is the experiment ledger and contains many rejected paths.
2. Read `docs/release-review-2026-07-12.md` for release blockers and package ownership.
3. Read the current implementations, especially:
   - `crates/aruco/src/live_fastedge_runtime.rs`
   - `crates/aruco/src/labeled_rowrun_bands.rs`
   - `crates/aruco/src/mask_cached_grids.rs`
   - `crates/aruco/src/roi_frontend_env.rs`
   - `crates/aruco/src/runtime_env.rs`
   - relevant CCL/run code under `crates/mask/src/components/`
4. Inspect `git status` and preserve all existing user changes. Never reset or revert
   work you did not create.
5. Run the local checks needed for the files you will touch. The last known full local
   state passed:

```text
cargo check --workspace
cargo check --workspace --all-targets --all-features
cargo test -p eidos-mask --all-features       # 731 passed
cargo test -p eidos-motion --all-features     # 59 passed
cargo test -p eidos-temporal --all-features   # 38 passed
```

Do not start by refactoring the giant hot files. Binary layout changes have affected
timing before. Establish a measured reason and an exact A/B first.

## Canonical Baseline

The accepted source baseline is **V651**. V652-V654 are PGO diagnostics, not the
canonical source baseline. Do not silently promote PGO or create V655 until a real
detector experiment has fresh CM5 control/candidate evidence.

Fresh post-audit V651 still proof:

```text
metrics/cm5-fastedge-runs-v651-fresh-verification/
  20260712T133425Z_432b975f0e19_983273a78df3_e3ac2ca7c0c6/
```

- Fresh binary SHA-256:
  `e3ac2ca7c0c60bdda8059583f92fd559e6920322c70b65fced73f886232c904f`
- Exact detections: `1368` on all 78 stress images.
- Exact detection CSV SHA-256:
  `b8995ffe0f2390f532055bc7b654ffdd72be5fec2f1c2ce32442877d9f324375`
- Wall p50/p95 by trial:
  - `0.902278 / 1.545239 ms`
  - `0.991861 / 1.575475 ms`
  - `0.904481 / 1.550166 ms`
- Mean of trial p95 values: about `1.557 ms`.

Fresh post-audit V651 video proof:

```text
metrics/cm5-video-secondary-runs-v651-fresh-verification/
  20260712T133553Z_f8c3330ad514/
```

- Fresh binary SHA-256:
  `f8c3330ad51413d8d92a33b8ef7a729f08beed627d98496bc10ddd93634f2ae1`
- Exact detections: `3149` on `1795 / 2042` frames, maximum `3` per frame.
- Exact detection CSV SHA-256:
  `9e701d0a8d48f665d6822b273178f365b339a56b82df2faf2de792ef7983fa3d`
- Wall p50/p95 by trial:
  - `1.431167 / 1.779800 ms`
  - `1.398629 / 1.763109 ms`
  - `1.431296 / 1.800669 ms`
- Mean of trial p95 values: about `1.781 ms`.

Tracked output contracts are in `fixtures/benchmarks/`. Every candidate must match
the exact still and video payload hashes unless the task explicitly targets a reviewed
quality change. A detection count alone is insufficient.

## Current Performance Shape

Fresh mean p95 landmarks:

| Stage | 78 stills | Full video |
|---|---:|---:|
| wall | 1.557 ms | 1.781 ms |
| emit/CC | 1.031 ms | 1.309 ms |
| trace publish | 0.657 ms | 0.813 ms |
| relabel | 0.176 ms | 0.232 ms |
| ROI/quads | 0.264 ms | 0.220 ms |
| predecode edge refine | 0.109 ms | 0.062 ms |
| decode/post | 0.232 ms | 0.203 ms |
| final postprocess | 0.041 ms | 0.005 ms |

These timings are inclusive and overlap. Never sum them as independent costs.
`mask_prep` near `0.002 ms` does not mean thresholding the frame is free; substantial
frontend work is folded into emit/CC and publish.

Video averages roughly `13,128` retained runs and `1,657` temporary labels per frame,
versus roughly `5,286` runs and `303` labels on the still suite. The video is therefore
more expensive despite having only zero to three actual tags per frame.

The dominant repeatable target is emit/CC. Decode and corners matter for quality, but
prior work showed that rescue layers and duplicated quad paths create complexity and
often lose speed without solving the input geometry problem.

## Non-Negotiable Detector Contract

- One canonical path: mask/frontend -> CC/runs -> quads/corners -> decode -> output.
- Do not reintroduce lattice rescue, broad local searches, duplicate decoder pipelines,
  source-quad snapping, or unreviewed false-positive gates.
- The golden-mask and normal detector must use the same downstream detector stack.
- Corner refinement must use image evidence and remain before decode.
- Never assume a suspicious detection is false. Produce visual evidence for uncertain
  additions/losses and let the user inspect it.
- Do not cap work or prune candidates merely to make timing look good. Prove that the
  rejected work cannot produce valid output.
- Do not use local x86 timings to claim CM5 wins.
- Never report generated results from old CSVs as a fresh run.

## Measurement Protocol

For every real detector experiment:

1. Assign exactly one new V-number in `VERSION_NOTES.md` before or with the experiment.
2. State the hypothesis, changed code shape, expected mechanism, and rejection rule.
3. Build fresh control and candidate binaries from identified source.
4. Record source hash, binary hash, features, Rust flags, device identity, governor,
   affinity, temperature/frequency, Rayon thread count, and input hashes.
5. Verify the uploaded device binary hash equals the local binary hash.
6. Run the 78-image suite and the full video suite as separate checks.
7. Require exact payload hashes, not only counts or label/ID sets.
8. Use repeated interleaved ABBA or BAAB trials where possible. Report each trial's
   p50/p90/p95/p99/max; do not take a percentile of already-aggregated percentiles.
9. Compare stage work counters as well as wall time. Confirm the proposed mechanism
   actually changed the intended work.
10. Keep a change only when the wall metric improves repeatably without output drift.
    Remove rejected gates/code and document the rejection immediately.

Primary harnesses:

```text
scripts/cm5-fastedge-run.sh
scripts/cm5-video-secondary-test.sh
scripts/cm5-one-pass-detector-test.sh
scripts/cm5-profile-detector-pmu.sh
```

The first two now enforce tracked V651 output fixtures. Use `--allow-fail` for an
experiment expected to miss the timing gate while still archiving evidence; do not
confuse `qualified=0` from the aspirational timing threshold with an output mismatch.

## Best Next Investigation

Start with a focused emit/CC investigation, not another broad detector rewrite:

1. Prove whether the production “reportless” CCL path still executes `Instant::now()`,
   gathers counters, copies diagnostics, or builds data unused by V651 downstream.
2. Add compile-time or generic no-diagnostics specialization so the production call
   site contains no clocks/counter branches. Keep an instrumented path for profiling.
3. Verify generated AArch64 assembly or use PMU evidence to show those operations are
   absent, then run exact CM5 A/B. This is the preferred first candidate for V655.
4. If that is negligible, profile root-area and run-record memory traffic. Test, one at
   a time:
   - `usize -> u32` root-area storage where dimensions prove it safe;
   - cold-splitting rejected/diagnostic branches;
   - an aligned compact 64-bit run record;
   - reducing temporary-label/root traffic without changing final run topology.
5. Use PMU counters for cycles, instructions, branches, branch misses, cache misses,
   and memory traffic. Explain *why* a candidate moved wall time.

Do not assume fewer components means proportional speed. Cost depends on run count,
overlap scans, union/find behavior, root canonicalization, publish/relabel traffic,
memory locality, and branch predictability. Measure those quantities directly.

## Known Traps And Prior Lessons

- Many apparent one-run wins disappeared in three-run verification or after baking an
  environment default. Treat small p95 changes as noise until interleaved repetition.
- Row-major fallback, lean gap toggles, no-gap bit expansion, direct frame bitmask16
  reads, and inline full-16 push were already tested and rejected. Read their V-notes
  before revisiting.
- PGO showed that still and video optimize differently. V653 video-trained PGO gave a
  modest video gain, but no reproducible checked-in PGO pipeline currently justifies
  relying on it.
- The perfect/golden masks do not imply perfect perspective corners. Visually inspect
  corner overlays; cyan/green candidates have historically been a mixed bag.
- Decoder rescues were often compensating for poor corners or duplicate geometry.
  Fix the universal input contract before adding decode work.
- Wrong-family aliases remain a release blocker: 25h9 and 36h10 were clean on the
  video, while 16h5 and ArUco 4x4_50 still produced many aliases. Do not claim family
  agnosticism is solved.
- Large file refactors can alter inlining and binary layout. Keep hot-path edits narrow
  until performance is stable and assembly/layout effects are controlled.

## Reporting Style

Keep the user informed with concrete facts. Report:

- what was freshly built and run;
- exact output hashes and detection totals;
- every trial separately;
- the full relevant timing breakdown;
- the measured work-shape change;
- what improved, regressed, or remained unexplained;
- artifact paths and the matching V-note.

If results contradict earlier claims, say so plainly, identify the measurement or
interpretation error, and correct the record. Do not defend a bad path or layer another
workaround over a broken contract.

The active objective is to push the exact V651 detector comfortably below `1.5 ms`
p95 on both workloads, ideally below `0.1 ms` collectively for corners plus decode,
without losing real tags or hiding work. Begin by reading and measuring, then make the
smallest experiment that can prove or falsify the first emit/CC hypothesis.
