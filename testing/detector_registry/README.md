# Detector Registry

This directory defines detector identity rules. The goal is to make it impossible
to confuse a reference oracle, a local port, a realtime preview, and a deployable
detector.

## Deployable Detector Policy

A detector is not deployable if it has any of these behaviors:

- filename-dependent logic
- frame-resolution-dependent logic
- manifest-aware logic
- expected-count-aware logic
- unbounded slow fallback tail
- hidden wrapper routing

All deployable detector reports must include:

```text
deployable=true
DETECTOR_ID=<stable-id>
mode=<single-mode-name>
artifact_sha=<hash>
```

Every candidate report must also include all three evidence sets:

- video metrics: frames, detections, avg/p50/p95/max latency, and source path
- still metrics: manifest count, OK/LOW/HIGH counts, detections, avg/p50/p95/max
- worst offenders: concrete labels or frame ids with count/timing failure reason

Do not replace video evidence with still evidence or still evidence with video
evidence. A detector is not evaluated until both are present.

Current deployable candidates are explicit candidates, not accepted final
detectors:

- `deployable-candidate-v0`: single current detector artifact, uniform args,
  too slow on stills.
- `deployable-fast-candidate-v1`: single frozen fast artifact, uniform args,
  low latency but misses too many hard stills.

The old hybrid remains a reference oracle only.

## Accepted Local Golden

The current local still-image golden is:

- `local-golden-universal-late-exact-20260605`
- report: `testing/detector_registry/accepted_local_golden_20260605.md`
- metrics: `metrics/current/full_stills_profile_t4_kind_split_20260605_codex`
- profile/env: `--profile cm5-universal-3000` with
  `EIDOS_DETECTION_ID_GRID_EXACT_MISSING=1`
- local still score: `73 OK / 1 LOW / 4 HIGH`, avg `2.112 ms`, p50
  `1.753 ms`, p95 `4.269 ms`, max `4.946 ms`

Use this as the comparison floor for speed work. A faster candidate should keep
the same accepted ID behavior or improve it, and should keep the worst stills
below the current `4.946 ms` tail before it replaces this golden.

Rejected probes from this pass:

- `video_aruco_component_prefilter_deployable_minmax_v2`
  (`240e42c0828694daef29d8bb8965647e2d038757e4e0848027a77274cd13ec51`):
  single artifact and uniform args, but rejected for 8-16ms hard-case tails
  and continued misses on `n20`, `n25`, and `c3`.
- normal-path `--weak-rescue-detection-lattice-quads`: rejected because it
  improves some board cases but leaves dim frames missing and costs 3-7ms on
  hard cases.
- sparse luma ROI paths: rejected because they miss dim stills and can create
  13-38ms tails.

## Reference Oracle

The old still hybrid is demoted to a reference oracle:

```text
DETECTOR_ID=reference-oracle-still-hybrid-20260531
mode=REFERENCE_ORACLE_CONDITIONAL_NOT_DEPLOYABLE
deployable=false
```

It is useful only for comparing whether a new clean detector catches the same
hard still cases. It must not be used as a realtime detector or as deployable
performance evidence.

Known policy violations in that oracle:

- filename-dependent behavior
- resolution-dependent behavior
- manifest-aware expected-count behavior
- slow fallback tail, including 10-20ms frames on the still manifest

## Commands

Print oracle provenance:

```bash
cargo run -p eidos-benches --bin detector_manager -- provenance
```

Run the oracle on the still manifest:

```bash
cargo run -p eidos-benches --bin detector_manager -- manifest
```

Run the oracle on a saved realtime capture:

```bash
cargo run -p eidos-benches --bin detector_manager -- oracle-meta ~/Pictures/Webcam/eidos-live-captures/example.txt
```

Run the current deployable fast candidate on a saved realtime capture:

```bash
cargo run -p eidos-benches --bin detector_manager -- meta ~/Pictures/Webcam/eidos-live-captures/example.txt
```

Run the current deployable fast candidate on the still manifest:

```bash
cargo run -p eidos-benches --bin detector_manager -- fast-candidate-manifest
```
