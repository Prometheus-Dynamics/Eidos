# Eidos Release Review And CM5 Performance Campaign

Use this prompt from the Eidos repository root with an autonomous coding model that can delegate to subagents, edit the workspace, cross-build for AArch64, run CM5 scripts, and preserve benchmark artifacts.

## Mission

Prepare Eidos for a 1.0 release while improving real detector speed on Raspberry Pi Compute Module 5. Review every workspace package, public API, feature boundary, dependency, algorithm, concurrency path, benchmark, example, and release surface. Implement the highest-value fixes only after the complete review and a reproducible baseline.

The detector must remain correct. Do not trade detections, corner quality, family correctness, or stable runtime behavior for attractive timings. Do not infer performance from local x86 measurements when the claim concerns CM5.

## Current Ground Truth

Before doing anything, read `README.md`, `Cargo.toml`, `VERSION_NOTES.md`, `detector.md`, `metrics/current/README.md`, relevant scripts, manifests, tests, and the newest accepted metric artifacts. Resolve conflicts in favor of newer reproducible artifacts and `VERSION_NOTES.md`; explicitly flag stale documentation.

At the start of this campaign:

- Canonical detector source baseline: V651.
- Exact 78-image stress-suite output: `1368` detections.
- Exact 2,042-frame AprilTag36h11 video output: `3149` detections on `1795` frames, maximum three per frame.
- V651 mean still wall average/p95: `0.989921/1.571694 ms`.
- V651 mean video wall average/p95: `1.464626/1.828901 ms`.
- Best workload-specific PGO builds: V652 still-trained at `0.932113/1.510275 ms`; V653 video-trained at `1.444892/1.775828 ms`.
- Best single mixed PGO build: V654 at `0.939564/1.505990 ms` still and `1.446483/1.807657 ms` video.
- The strict still goal remains three independent CM5 trials with every wall p95 below `1.5 ms`, with exact output.
- Current dominant repeatable tail: packed mask emit/connected-components work, not final bookkeeping.

Reconfirm this ground truth from artifacts before relying on it. If repository state has advanced, assign the next V-number and document the new baseline rather than silently replacing these values.

## Absolute Rules Learned From Prior Work

1. CM5 numbers are authoritative for CM5 claims. Local timings may validate behavior or scout large regressions only.
2. Time image-in-memory to detection-data-out. Keep file I/O, fixture decoding, CSV, overlays, drawing, and video encoding outside detector timing.
3. The 78 images and full video are separate mandatory workloads. A change must be tested on both; neither is a proxy for the other.
4. Compare exact detection payloads, not totals alone. Preserve IDs, frames/images, geometry, and corner quality. Surface uncertain visual differences for manual review.
5. Use repeated independent trials and report each p50/p95 value. Do not report an average or median as though it were a percentile.
6. Every meaningful experiment receives a V-number and an entry at the top of `VERSION_NOTES.md`. Record accepted, rejected, and diagnostic outcomes.
7. Never regenerate a visual sheet from stale detections. Compile and run the exact candidate first. Use equal-size image cells and sufficient source resolution.
8. Remove rejected code paths, environment gates, compatibility layers, metrics, and generated payloads once their evidence is recorded.
9. Do not restore lattice rescue, broad local search, supplemental decode fans, source-quad snapping, or layers of post-hoc deduplication. Decode should consume the best canonical quad and do the minimum useful work.
10. One physical candidate needs one canonical geometry owner. Publishing overlapping alternate quads can reduce recall through downstream competition.
11. Golden masks are a diagnostic oracle, not proof that regular-mask cleanup will move the golden path. Optimize the measured work actually present in each path.
12. Do not cap searches, prune candidates, or simplify algorithms merely because it makes a benchmark faster. First prove which work is dead and why it can never contribute a real detection.
13. Async is not a default optimization for this CPU-bound detector. Audit I/O/executor boundaries, but use measured CPU parallelism, batching, SIMD, and data-layout improvements for image processing.
14. Two independently faster changes may regress when combined because of code layout, cache pressure, inlining, or scheduling. Verify combinations from fresh builds.
15. PGO is an optional build lever, not a substitute for source improvements. Keep detector-only training free of image loading, drawing, CSV, and overlay pollution.

## Phase 0: Inventory And Baseline

Before production edits:

1. Inspect current git status and preserve all pre-existing work.
2. Use `cargo metadata` to enumerate packages, targets, features, and dependency edges.
3. Hash source state, binaries, the 78-image dataset, video input, and expected detection payloads.
4. Record CM5 model, kernel, governor, frequency/thermal state, affinity, Rayon thread count, target CPU flags, Rust version, linker, release profile, LTO, and feature set.
5. Run the current source baseline on all 78 images and the full video with three independent trials each.
6. Capture complete non-overlapping stage timings and PMU data where available. Instrumentation overhead must be measured and must not be mixed with production wall claims.
7. Run repository release checks and record pre-existing failures separately.

Use the existing CM5 scripts and extend them rather than creating ambiguous one-off command sequences. Artifacts must contain provenance, exact binary hashes, fixture hashes, raw timing distributions, stage summaries, and detection payloads.

## Phase 1: Dedicated Package Owners

Assign one stable subagent to every package below. Each owner reviews its package completely before any production implementation begins. If the runtime limits concurrent agents, queue them while retaining one dedicated owner per package.

| Package | Required owner focus |
|---|---|
| `eidos` | Facade API, feature forwarding, common-task ergonomics, re-export policy, semver surface |
| `eidos-aruco` | Detector ownership, quad generation/refinement, decoding, family behavior, recovery paths, runtime configuration |
| `eidos-benches` | Benchmark correctness, harness contamination, stale/debug targets, fixture reuse, reproducibility |
| `eidos-calibration` | Numeric types, calibration/projection correctness, serde boundary, units and invalid states |
| `eidos-color` | Pixel traversal, format conversion, SIMD/Rayon paths, allocation and aliasing contracts |
| `eidos-contour` | CCL-to-geometry ownership, hull/extrema work, relabeling, data layout, duplicate scans |
| `eidos-core` | Shared types/errors/metrics, dependency direction, runtime contracts, stringly typed state |
| `eidos-detectors` | Pipeline composition, configuration, scheduling, API ergonomics, duplicated orchestration |
| `eidos-draw` | Rendering API and correctness; ensure drawing never contaminates detector benchmarks or dependencies |
| `eidos-filter` | Scratch reuse, traversal fusion, SIMD, boundary behavior, unnecessary materialization |
| `eidos-frame` | FrameLease validation, pixel access cost, strides/formats, safety boundary, zero-copy ergonomics |
| `eidos-geometry` | Primitive types, units, transforms, resize/pyramid cost, generic/SIMD API consistency |
| `eidos-io` | Debug/test I/O isolation, blocking behavior, feature gating, release dependency weight |
| `eidos-macros` | Generated API, diagnostics, compile-time cost, hygiene, whether macros earn their complexity |
| `eidos-mask` | Threshold/mask representation, rolling grids, packed emit, online CCL, NEON, Rayon, allocation and cache behavior |
| `eidos-motion` | Temporal/state ownership, scene-change work, SIMD, parallelism, state lifecycle |
| `eidos-sampling` | Sampling policy, bounds/rounding, repeated pixel reads, SIMD, decoder data quality |
| `eidos-scratch` | Reuse contracts, capacity growth, initialization, thread ownership, memory retention |
| `eidos-temporal` | Stateful API, configuration, lifecycle, serde, concurrency and deterministic behavior |
| `eidos-test-fixtures` | Fixture fidelity, duplication, deterministic generation, release dependency isolation |
| `eidos-examples` | Minimal user workflows, correct feature use, duplicated setup, benchmark-tool separation |
| `eidos-fastedge-env` | Hidden defaults, environment parsing, runtime configurability, single source of truth, release suitability |

Also assign cross-cutting subagents for:

- Workspace dependency and feature unification.
- Public API and release-semver review.
- Concurrency, unsafe code, leaks, deadlocks, races, unbounded growth, and pegged-core risks.
- CM5 performance methodology, PMU attribution, NEON/vectorization, memory hierarchy, and Rayon scheduling.
- Observability, configuration, metrics overhead, and runtime diagnostics.
- Documentation, examples, packaging, license, changelog, CI, and crates.io readiness.

Package agents must not perform shallow keyword scans. They must trace common call paths and data ownership. Each report must provide findings ordered by severity/value, exact file and line references, evidence, expected user impact, proposed focused test/benchmark, compatibility impact, and any cross-package handoff.

No production code changes until all package reports are complete and synthesized.

## Review Questions

### Rust Usage And Type Design

- Are abstractions actually zero-cost in hot paths, including monomorphization and code-size effects?
- Could ownership, borrowing, newtypes, enums, const generics, associated types, sealed traits, or typestate eliminate copies or invalid states?
- Are traits clarifying policy and substitution, or obscuring simple operations behind indirection?
- Are `Arc`, `Mutex`, `RwLock`, atomics, trait objects, boxing, cloning, and interior mutability justified?
- Are format, stride, units, family, grid size, IDs, modes, stage states, and configuration represented as domain types instead of strings or loosely related primitives where it matters?

### Ergonomics And Ownership

- How many lines and concepts are required to load/wrap a frame, configure a detector, detect, inspect results, and reuse scratch state?
- Are easy workflows direct and safe while advanced controls remain available?
- Is responsibility for allocation, scratch reuse, format validation, threading, mask ownership, geometry, decoding, and result publication obvious?
- Are facade re-exports coherent, discoverable, and semver-safe?
- Can duplicate builders/configs be unified without creating a god object?

### Performance

- Where is time spent from an already-resident image to detections out, on CM5?
- Are pixels, packed words, runs, components, boundaries, quads, or samples revisited or materialized more often than necessary?
- Can one slightly richer upstream artifact eliminate expensive downstream reconstruction or rescans?
- Can dead work be rejected using evidence already computed, without losing partial, edge, damaged, or difficult real tags?
- Are NEON kernels fed data in a useful shape? Check alignment, lane utilization, movemask/popcount patterns, horizontal reductions, scalar tails, gather-like access, and conversion overhead.
- Is Rayon partitioning coarse enough, balanced, stable at two threads, and free of false sharing or repeated pool/setup overhead?
- Are allocations and capacities reused through scratch ownership without retaining pathological peaks?
- Is instruction-cache pressure from diagnostic, fallback, family, or experimental code affecting the default path?
- Do PGO, BOLT-like post-link layout, or target-specific flags provide repeatable gains without workload overfitting? Treat these as secondary checks after source attribution.

### Correctness And Reliability

- Look for deadlocks, races, lock guards across waits, cancellation problems, leaks, unbounded vectors/caches/queues, busy waits, panic loops, or core-pegging retries.
- Audit unsafe/NEON code for alignment, aliasing, bounds, initialized lanes, scalar tails, feature dispatch, and architecture fallbacks.
- Check partial frames, non-contiguous strides, unusual dimensions, empty masks, edge-touching components, clipped tags, perspective, difficult lighting, wrong families, and malformed inputs.
- Distinguish a false positive from a real partial or difficult tag through visual/manual evidence when uncertain.

### Structure, Duplication, And Dead Code

- Investigate files above roughly 800 lines for mixed responsibilities. Split along algorithm/data/diagnostic/configuration boundaries only when that improves ownership and navigation.
- Collapse tiny files that fragment one operation without creating an independent contract.
- Find duplicate thresholding, CCL, geometry, sampling, decode, deduplication, configuration, metrics, environment parsing, conversions, and feature wiring.
- Locate dead structs, stale experiment paths, obsolete compatibility behavior, underscore-prefixed bindings, ignored results, and broad lint allowances.
- Do not retain backwards compatibility or legacy detector paths unless the release contract explicitly requires them.

### Dependencies And Features

- Keep all shared third-party and internal dependency declarations in workspace dependencies and use `workspace = true` in members.
- Audit duplicate versions, default features, git/branch dependencies, release provenance, optional dependency leakage, and heavy transitive trees.
- Verify default, all-feature, no-default-feature, `neon`, `x86`, `simd`, `rayon`, `metrics`, diagnostic, serde, preview, and Styx combinations that are intended to work.
- Ensure diagnostic/bench/example dependencies do not leak into production crates or timed paths.
- Check whether empty marker features represent a useful contract or stale scaffolding.

### Shared State, Configuration, And Observability

- Inventory environment variables, hidden defaults, magic numbers, duplicated constants, globals, cached config, and per-frame parsing.
- Move operator-relevant controls into validated runtime configuration. Keep algorithmic invariants private and compile-time where appropriate.
- Establish one source of truth for detector policy without forcing unrelated crates to depend upward.
- Make it possible to identify the active detector path, family, configuration, stage work shape, rejection reasons, and failures at runtime.
- Keep detailed instrumentation opt-in and quantify its overhead. Production timing must use reportless paths.

## Focused Performance Campaign

After synthesis, prioritize source work by measured wall contribution and confidence. At the current baseline, begin with packed mask emit/CC unless fresh profiling disproves it.

For every experiment:

1. Assign the next V-number and write the hypothesis before editing.
2. Name the exact function(s), repeated work, and expected counter/stage impact.
3. Add the smallest instrumentation or isolated benchmark capable of testing that hypothesis.
4. Establish same-source control and candidate binaries.
5. Run local correctness first, then CM5.
6. Run all 78 images three times and the full video three times for any candidate considered for acceptance.
7. Compare exact detection payload hashes and inspect geometry changes visually when relevant.
8. Report every wall p50/p95, full non-overlapping stage breakdown, work-shape counters, and PMU changes.
9. Reverse A/B order or rerun when thermal/frequency/order effects could explain the result.
10. Accept only repeatable wins larger than noise with no correctness regression. Remove rejected implementation code immediately and retain only concise evidence in `VERSION_NOTES.md`.

Promising questions to test, not assume:

- Can the packed mask producer emit a CCL-native representation directly while preserving exact topology and avoiding a second representation scan?
- Can component labels, bounds, area, row spans, and canonical geometry evidence be accumulated once without durable broad run publication?
- Which emit/CC operations dominate cycles, instructions, branches, branch misses, L1/L2 misses, and memory bandwidth on difficult stills versus video?
- Does worker imbalance or tail scheduling, rather than total work, explain the p95 gap?
- Can common full/empty/mixed packed-word cases be specialized with less branching and code-size pressure while retaining exact scalar tails?
- Can scratch initialization, vector growth, root compaction, relabeling, or parent compression be amortized or fused?
- Can detector-only PGO, trained on a representative mixture without harness pollution, improve both workloads more consistently than V652-V654?

Do not revisit rejected ideas without new evidence that invalidates the recorded rejection.

## Release Gates

Run and report at least:

```bash
cargo fmt --check
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cargo test --workspace --all-features
cargo doc --workspace --all-features --no-deps
cargo tree --duplicates
./scripts/check-file-sizes.sh
```

Also validate intended feature subsets and AArch64 cross-builds. Run repository CI scripts when present. Audit package metadata, README links, docs, examples, changelog, license files, git dependency release policy, crates.io publish order, and dry-run packaging for every publishable crate.

The detector-specific release gate requires:

- Exact full still and video detection payloads.
- Manual visual review of changed corners/boxes and all uncertain additions/removals.
- Three independent CM5 trials per workload.
- Full stage breakdown with unambiguous inclusive/non-overlapping labels.
- No stale or unrelated metric payloads left in the repository.
- No rejected or legacy detector path accidentally reachable by defaults.
- Wrong-family and supported-family behavior explicitly tested and documented.

## Required Deliverables

1. Release go/no-go recommendation with blockers first.
2. Findings ordered by severity and expected value, with exact references and evidence.
3. One completed review record per package and cross-cutting area.
4. Public API ergonomics assessment with minimal before/after usage examples.
5. Dependency/feature matrix and proposed consolidation.
6. File/responsibility map identifying justified splits, collapses, and ownership moves.
7. Correctness and concurrency risk report.
8. Baseline and final CM5 tables for images and video, including every trial, stage breakdown, PMU interpretation, and exact-output proof.
9. Versioned accepted/rejected experiment ledger in `VERSION_NOTES.md`.
10. Release verification matrix listing every command, feature/target, result, and unresolved gap.
11. Clean implementation with rejected experiments removed and documentation updated.

Do not declare completion because the review is written or because one benchmark improved. Completion requires every package review, implemented release blockers, verified accepted changes, exact detector behavior, clean release checks, and an honest account of remaining risks.
