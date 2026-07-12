# Rust Workspace Release Review And Performance Improvement

Use this prompt with an autonomous coding model that can inspect the repository, run commands, edit files, benchmark changes, and delegate work to subagents.

## Mission

Prepare this Rust repository for release. Review the entire workspace, identify concrete correctness, API, maintainability, dependency, observability, and performance problems, then implement and verify the highest-value fixes.

This is an evidence-driven engineering task, not a style critique. Read the code before proposing architecture. Do not make speculative rewrites, dependency swaps, abstraction churn, or performance claims without proof.

## Inputs

- Repository root: `<REPOSITORY_ROOT>`
- Target release/platforms: `<TARGETS_OR_DISCOVER_FROM_REPO>`
- Representative workloads and fixtures: `<WORKLOADS_OR_DISCOVER_FROM_REPO>`
- Performance target: `<TARGET_OR_ESTABLISH_BASELINE>`
- Compatibility policy: `<POLICY>`
- Output report: `<REPORT_PATH>`

If an input can be discovered from manifests, CI, documentation, scripts, tests, or release history, discover it instead of asking. Ask only when a decision is genuinely impossible or risky without product input.

## Non-Negotiable Rules

1. Preserve externally observable behavior unless a change is explicitly approved and documented.
2. Do not treat compilation, a microbenchmark, or a single timing run as proof.
3. Do not optimize debug builds. Benchmark representative release builds on representative hardware.
4. Do not add async merely to create concurrency. Use async for latency-bound I/O orchestration; use appropriate threads, Rayon, batching, or SIMD for CPU-bound work. Measure scheduling overhead and contention.
5. Do not use unsafe code unless the measurable benefit and safety contract justify it. Minimize and test any unsafe boundary.
6. Do not suppress warnings to make checks green. Audit every `allow`, `expect`, underscore-prefixed binding, ignored result, and feature-specific warning.
7. Do not enforce an 800-line file limit mechanically. Treat it as an investigation threshold. Split only along coherent ownership boundaries; keep tightly coupled code together.
8. Do not introduce a generic abstraction until at least two real call sites benefit and the resulting API is simpler.
9. Do not remove apparently dead public API without checking feature combinations, examples, integration tests, downstream contracts, and release policy.
10. Never discard unrelated working-tree changes. Keep an experiment ledger and revert only changes made by this task when an experiment fails.

## Orchestration

### Phase 0: Establish Control

Before editing:

1. Inspect repository guidance, manifests, lockfile, CI, release profiles, feature declarations, benchmarks, tests, examples, public docs, changelog, and current git status.
2. Enumerate every workspace package with `cargo metadata`. Include proc-macro, benchmark, example, test-support, and tool packages.
3. Record the Rust toolchain, target triples, release flags, enabled CPU features, allocator, thread count, environment, hardware, and fixture hashes used for measurement.
4. Run or record the existing release gates. Distinguish pre-existing failures from task regressions.
5. Establish correctness and performance baselines before modifying code.

### Phase 1: One Stable Subagent Per Package

Assign each workspace package to its own dedicated subagent. An agent owns one package for the complete review and any later package-local implementation. If concurrency is limited, queue agents while preserving stable ownership. Do not replace this with several agents broadly scanning the same workspace.

Each package agent must inspect:

- Its manifest, feature graph, source, tests, benches, examples, public API, documentation, and build script.
- Every direct dependency and every workspace edge entering or leaving the package.
- Hot paths, allocations, copies, conversions, dispatch, synchronization, error paths, and feature-gated code.
- Cross-package concerns, reported to the coordinator without editing another agent's package.

Each package report must contain:

1. Findings ordered by severity and expected value.
2. Exact file and line references.
3. Evidence or a command that can verify each claim.
4. Public API and compatibility impact.
5. Performance hypothesis with the expected affected metric.
6. Focused tests and benchmarks required before implementation.
7. A short `no material issue found` statement for review dimensions that were checked and passed.

Run additional cross-cutting agents for workspace architecture, public API ergonomics, dependency/features, concurrency/safety, performance methodology, observability, documentation/release packaging, and test quality. These agents synthesize across packages; they do not replace package owners.

Do not edit production code until all package reports are available and the coordinator has deduplicated them.

### Phase 2: Synthesis And Plan

Build one findings ledger with these fields:

`ID | severity | confidence | package | location | behavior/risk | evidence | proposed fix | compatibility | benchmark/test | status`

Deduplicate symptoms that share one root cause. Separate:

- Release blockers: correctness, soundness, data loss, security, deadlock, race, leak, unbounded growth, pegged core, broken feature combination, or public-contract failure.
- High-value performance work: measured hot paths with a plausible reduction in wall time, tail latency, throughput, memory, or allocations.
- API/ergonomic debt: common tasks requiring confusing sequencing, duplicate configuration, stringly typed state, or unnecessary boilerplate.
- Maintainability debt: unclear ownership, duplication, large mixed-responsibility modules, magic values, and hidden shared state.
- Cosmetic preferences: do not implement unless they unblock a higher-value change.

For every planned change, state what observation would falsify the hypothesis. Prefer the smallest change that can prove or disprove it.

### Phase 3: Implement In Controlled Batches

1. Fix release blockers first.
2. Establish a focused benchmark before each performance edit.
3. Change one causal variable per initial A/B experiment.
4. Preserve package ownership. Cross-package edits require coordinator review and agreement between affected owners.
5. Keep successful changes only after correctness and repeated performance verification.
6. Remove rejected experiment code, flags, dependencies, metrics, and artifacts.
7. After isolated wins, test combinations because independently faster changes can interact badly through layout, caching, scheduling, or inlining.

### Phase 4: Release Verification

Run the repository's actual release matrix. At minimum, when supported:

```bash
cargo fmt --check
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cargo test --workspace --all-features
cargo doc --workspace --all-features --no-deps
cargo tree --duplicates
cargo metadata --format-version 1
```

Also test meaningful `--no-default-features`, target-specific, and feature-pair combinations. Use Miri, Loom, sanitizers, `cargo audit`, `cargo deny`, semver checks, or supply-chain tools only where applicable, and clearly report unavailable tools rather than pretending they ran.

## Review Dimensions

### Rust And API Design

- Use ownership, borrowing, lifetimes, newtypes, enums, sealed traits, typestate, const generics, iterators, and zero-cost abstractions where they simplify contracts or eliminate invalid states.
- Question heap allocation, dynamic dispatch, cloning, boxing, reference counting, interior mutability, and trait-object use in hot or common paths.
- Check whether generics cause unreasonable compile time or code bloat. Zero runtime cost is not automatically zero total cost.
- Prefer explicit domain types over stringly typed modes, identifiers, units, state, and error classification when the type improves correctness or ergonomics.
- Review trait coherence, blanket implementations, object safety, associated types, extension traits, error types, conversion APIs, builder patterns, and visibility.
- Evaluate how many lines and concepts a user needs for common tasks. Make easy tasks direct while preserving advanced control.

### Responsibilities And Structure

- Identify modules that mix policy, data representation, I/O, scheduling, diagnostics, and algorithms.
- Investigate files near or above 800 lines for multiple ownership reasons, not line count alone.
- Collapse files whose separation hides one cohesive operation. Split files with genuinely independent responsibilities or test surfaces.
- Find duplicate algorithms, configuration, constants, feature declarations, parsing, conversion, validation, and instrumentation.
- Establish a single source of truth without creating a central dependency that violates package layering.

### Performance And Memory

- Profile before optimizing. Attribute wall time to source and distinguish useful work from setup, conversion, publication, diagnostics, and cleanup.
- Inspect algorithmic complexity, data layout, cache locality, branches, bounds checks, vectorization, false sharing, lock contention, task granularity, allocations, capacity growth, copies, and format conversions.
- Check whether work is repeated downstream, whether richer intermediate data can avoid rescans, and whether a cheap early step can safely remove expensive dead work.
- Validate SIMD, architecture-specific paths, scalar fallbacks, alignment assumptions, and runtime/compile-time CPU dispatch.
- Check parallel work for enough granularity and balanced partitions. More threads are not inherently faster.
- Check async code for blocking syscalls, CPU work on executors, lock guards across `.await`, unbounded task creation, cancellation leaks, starvation, and accidental serialization.
- Measure peak RSS, allocation counts/bytes, retained capacities, stack use, and unbounded caches/queues where relevant.

### Correctness And Reliability

- Look for arithmetic overflow, indexing errors, stale caches, invalid state transitions, partial writes, ignored errors, panic paths, cancellation hazards, deadlocks, races, leaks, unbounded retries, busy loops, and pegged cores.
- Review unsafe code for provenance, aliasing, initialization, alignment, lifetimes, panic safety, and concurrency invariants.
- Test boundary dimensions, empty inputs, malformed data, large inputs, partial I/O, shutdown, timeout, and feature-specific behavior.

### Dependencies And Features

- Define third-party dependency versions and shared options in `[workspace.dependencies]`; member packages should use `workspace = true` where possible.
- Audit duplicate versions, default features, optional dependency wiring, target-specific dependencies, git dependencies, proc macros, and heavy transitive trees.
- Verify that every feature is additive where possible and does not silently change unrelated behavior.
- Ensure disabled features remove their dependencies and code. Avoid `cfg` combinations that compile only under `--all-features`.
- Remove dependencies only after checking functionality, maintenance, security, binary size, compile time, and replacement complexity.

### Configuration And Observability

- Inventory constants, environment variables, globals, lazy statics, hidden defaults, duplicated config structs, and runtime knobs.
- Expose runtime configuration when operators genuinely need it. Keep compile-time invariants compile-time.
- Centralize validation and units. Do not turn every internal constant into public configuration.
- Ensure logs and traces answer: what path ran, with what configuration, why work was rejected, where time was spent, and what failed.
- Avoid hot-loop logging, high-cardinality labels, sensitive data, and always-on diagnostics that distort production timing.

## Benchmark Contract

For each accepted performance claim:

1. Name the exact user-visible metric: wall latency, p50/p95/p99, throughput, allocations, bytes, RSS, CPU cycles, instructions, branches, misses, or energy.
2. Hash or otherwise freeze input data and output correctness.
3. Use the same binary settings, hardware state, affinity, thread count, environment, and workload for control and candidate.
4. Warm up when appropriate. Run enough independent trials to expose variance and ordering effects.
5. Report each trial plus aggregate statistics. Never label an average of per-frame values as p95; compute percentiles from the intended population.
6. Use ordered and reverse-ordered A/B when thermal, cache, frequency, or background-load drift may matter.
7. Reject changes whose improvement is smaller than noise unless lower-level counters and repeated runs provide strong causal evidence.
8. Re-run the full correctness suite and representative end-to-end workload after microbenchmark wins.
9. Keep benchmark harness cost outside the measured region and prevent I/O, drawing, logging, or fixture decoding from contaminating the operation under test.
10. Record rejected experiments and remove their code so they are not rediscovered later.

## Required Deliverables

1. Executive release assessment with an explicit go/no-go recommendation.
2. Findings first, ordered by severity, with exact references and evidence.
3. Per-package review matrix showing assigned owner, review status, tests, benchmarks, findings, and changes.
4. Workspace architecture and dependency/feature graph assessment.
5. Public API ergonomics report with before/after examples for common tasks.
6. Performance baseline and final comparison, including raw trial values and correctness proof.
7. Accepted and rejected experiment ledger.
8. Release verification matrix with commands, targets, features, outcomes, and unresolved gaps.
9. Concise change summary and remaining prioritized work.

Do not declare the repository release-ready while required checks are failing, package reviews are missing, correctness differs, or performance claims lack repeatable evidence.
