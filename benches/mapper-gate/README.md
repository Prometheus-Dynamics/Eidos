# Mapper gate

Judges a change that reaches `live_map` (the detector, the tracker or the mapper) by what it does
to the map. One box and two CPUs; no board.

## Runs

`live_map_replay` runs five times per noise seed:

| Run | Input | Scores |
| --- | --- | --- |
| `all` | the recording, every tag | posed frames, jumps, refined path vs the offline path (cm) |
| `off400` | tags hidden in frames 400-1100 | as `all` |
| `off1200` | tags hidden in frames 1200-1700 | as `all` |
| `t300` | tags only up to frame 300 | as `all` |
| `synth` | the synth scene | posed frames, jumps over 10 cm, live ATE median (cm), against ground truth |

That makes 15 cells. The real runs use the offline calibration with the fisheye model. Seed 0
runs without `--noise-seed`; seed K runs with `--noise-seed K`.

## Inputs (not in the repo)

- `MAPGATE_VIDEO`: the 1280x800 grey recording (2042 frames), the file or comma-separated chunks
  as `live_map_replay` takes them.
- `MAPGATE_REF`: the recording's reference map, a JSON file with `camera` (the offline
  calibration, passed as `--intrinsics`) and `smoothed` (the offline path, `tag_map_replay`'s
  output on the recording; frames and positions).
- `MAPGATE_SYNTH`: the synth scene directory, from
  `synth_scene --scene room --out DIR --seed 1` (2000 frames).
- `MAPGATE_RUNS`: an empty directory for the outputs.

## Use

```sh
export MAPGATE_VIDEO=... MAPGATE_REF=... MAPGATE_SYNTH=... MAPGATE_RUNS=...
benches/mapper-gate/run.sh runs  path/to/base/live_map_replay BASE
benches/mapper-gate/run.sh runs  path/to/new/live_map_replay  NEW
benches/mapper-gate/run.sh nulls path/to/base-checkout        # N1..N3, once per base
benches/mapper-gate/run.sh judge BASE NEW                     # exit 0 = PASS
```

`MAPGATE_CORES` picks the two CPUs, and `MAPGATE_SEEDS` sets the seed count (10). `JUDGE=v1`
judges with the old rule.

### Synth only

Without the recording (`MAPGATE_VIDEO` and `MAPGATE_REF` unset), `run.sh` refuses to run unless
`MAPGATE_SYNTH_ONLY=1` is set. With it, each step prints that the real-recording check is skipped,
`runs` and `nulls` run only the synth scene, and `judge` (v2 only; `JUDGE=v1` is refused) judges
the synth run's 3 cells with the same rule: Holm at the same alpha over the judged cells, the same
tail bound and the same null tests. A synth-only verdict says nothing about the recording's 12
cells (posed frames, jumps and path error on `all`, `off400`, `off1200`, `t300`).

```sh
export MAPGATE_SYNTH=... MAPGATE_RUNS=... MAPGATE_SYNTH_ONLY=1
benches/mapper-gate/run.sh runs  path/to/base/live_map_replay BASE
benches/mapper-gate/run.sh runs  path/to/new/live_map_replay  NEW
benches/mapper-gate/run.sh nulls path/to/base-checkout
benches/mapper-gate/run.sh judge BASE NEW
```

The recording and its reference were lost from this machine in 2026-11; until they are rebuilt
(TODO MAPGATE-REAL-REBUILD: a new 1280x800 grey sequence, its offline reference, both kept with
`SHA256SUMS` under `/mnt/ssd-samsung/eidos-mapgate/`, their paths and sums written here), every
mapper-gate verdict is synth-only and says so. A change that touches tracking, detection or the
map is judged on the recording again once it is back.

## Screen: temporal side jitter

`side_jitter.py BASE NEW` takes two runs' tracked detections of the recording (napa-compare's
tracked `.jsonl` dumps or `live_map_replay --tag-log` CSVs) and prints, by tag size, the rms
second time difference of each side's length over three frames. Smooth motion nearly cancels, so
it reads the detector's frame-to-frame size noise, which the map takes as depth noise. It runs in
seconds; a detector change that raises it on the 40-80 px tags (most of the recording) is worth
fixing before a full gate run.

## Rule

- **v1** (`gate10_v1.py`, frozen). Medians: a one-sided paired t-test per cell, Holm-corrected
  over the 15 cells at 0.05. Tail: the second-worst seed must lie within the base's second-worst
  plus 3.5 robust scales (`1.4826 * MAD`, calibrated so that two seed sets of one build fail in
  under 5% of splits).
- **v2** (`gate10.py`). The mapper is chaotic: a build that changes nothing physical moves some
  cells as far as real changes do. v2 therefore also judges against three null builds of the
  base (`nulls/`, `nulls/MANIFEST`). A cell fails only when the new build is beyond both the
  seed spread (the v1 test) and the null spread:
  - its mean difference exceeds every null's;
  - or its second-worst seed lies beyond every null's.

  Each report line shows the seed spread, the null spread and the new build. History and
  validation are in `GATE-CHANGES.md`.

## Nulls

| Patch | Change |
| --- | --- |
| `N1-hamming-sigma-3e-4.patch` | each tag sighting's corner sigma scaled by `1 + 3e-4` per corrected bit (window adjustment, pose weights, tag excess) |
| `N2-weak-point-weight-1e-4.patch` | the weak map point weight scaled by `1 + 1e-4` |
| `N3-tag-corner-order.patch` | a tag's four equal-weight corners added to the pose solve in reverse order |

The patches are fixed for every judgement made with v2, and their sha256 sums are in
`nulls/MANIFEST`. They apply to the base named there; for a later base they are rebased as they
are, with no change of size. The gate's host lane checks that every null still applies
(`scripts/check-mapgate-patches.sh`, run by `scripts/ci.sh`), so a mapper edit that moves a
null's context fails at once; rebase it then and note it in `GATE-CHANGES.md`.

A null must PASS when judged against the other two (`MAPGATE_NULLS=N2,N3 run.sh judge BASE N1`);
a null the judge rejects means the judge is broken, not the null.

## Controls

| Patch | Change |
| --- | --- |
| `C1-drop-every-other-sighting.patch` | every other tag sighting of each frame dropped before the mapper |

A positive control is a build the gate must REJECT: it shows the judge (synth-only included)
can still fail a build. `run.sh controls path/to/base-checkout` builds and runs them like the
nulls; `run.sh judge BASE C1` must exit 1. Sums are in `controls/MANIFEST`, and the host-lane
check covers them too.
