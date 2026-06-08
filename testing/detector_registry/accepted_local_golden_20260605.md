# Accepted Local Golden - 2026-06-05

This is the accepted local still-image golden for the next speed optimization
pass. It is a comparison baseline, not a claim that the CM5 production gate is
fully closed.

## Identity

```text
DETECTOR_ID=local-golden-universal-late-exact-20260605
mode=cm5-universal-3000+late-exact-env
role=accepted_local_golden
deployable_shape=true
production_gate=not_yet_rerun
```

## Artifact

- source commit: `178e20ca05b50487b4247b02fb30102c503a1b49` plus current working-tree detector changes
- local binary: `target/release/video_aruco_component_prefilter`
- local binary sha256: `57b84dcff43dd4b8d006ee31e7c8208db066f6dfe4a8ee64e4a095ffcb9d9605`
- profile: `cm5-universal-3000`
- rayon threads: `4`
- required comparable flag: `--require-production-comparable`
- env: `EIDOS_DETECTION_ID_GRID_EXACT_MISSING=1`
- metrics: `metrics/current/full_stills_profile_t4_kind_split_20260605_codex`
- speed profile change: `cm5-universal-3000` skips the ROI-only weak-rescue
  prepass for `many_fragment`, `bright_board_cluster`, `tile_roi_sheet`, and
  `low_evidence_low_contrast_board`, and uses LPT/parallel scheduling for the
  ROI quad workers and large weak-rescue full-trace ROIs. This golden also uses
  4 Rayon threads, 4 mask row bands, 4 ROI quad workers, and kind-gated large
  trace splitting for `tile_roi_sheet` and `low_evidence_bright_board`.

## Local Still Metrics

| Scope | Frames | OK/LOW/HIGH/DUP/LOW_UNIQUE/ID_MISMATCH/OTHER | Avg | P50 | P90 | P95 | P99 | Max |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| stills | 78 | `73/1/4/0/0/0/0` | 2.112 ms | 1.753 ms | 3.737 ms | 4.269 ms | 4.791 ms | 4.946 ms |

## Accepted Known Deviations

These are locked into this local golden so speed work can distinguish known
baseline behavior from new regressions.

| Label | Expected | Got | Status | Time | Note |
| --- | ---: | ---: | --- | ---: | --- |
| `cap002` | 30-30 | 29 | LOW | 3.548 ms | missing ID `0` |
| `c1` | 13-14 | 15 | HIGH | 1.236 ms | likely expectation-window ambiguity |
| `cap014` | 10-14 | 18 | HIGH | 4.269 ms | likely expectation-window ambiguity |
| `cap015` | 10-14 | 18 | HIGH | 3.325 ms | likely expectation-window ambiguity |
| `cap016` | 12-14 | 15 | HIGH | 4.420 ms | likely expectation-window ambiguity |

## Speed Targets

The next accepted speed improvement must preserve the local golden ID behavior
or improve it, while keeping the tail below the new sub-5ms floor:

- primary tail floor: max remains below `5.000 ms`
- next speed focus: reduce P50/P90 without reintroducing a >5ms still tail
- watch frames: `g5-cap002`, `j3`, `cap001`, `cap016`, `cap014`, `cap002`
- no new LOW, DUP, LOW_UNIQUE, or ID_MISMATCH rows versus this golden
- HIGH rows should not grow unless the still manifest expectation is explicitly
  relabeled
