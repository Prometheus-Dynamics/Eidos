# Mapper gate changes

## v1 (until 2026-11-06)

`gate10_v1.py`. Medians: a one-sided paired t-test per cell, Holm-corrected over the 15 cells at
0.05. Tail: the second-worst seed within the base's second-worst plus K = 3.5 robust scales.
K was calibrated 2026-10-31 so that two seed sets of one build fail in 3.6% of 4000 random
20/20 splits. The repo copy changes only the input paths (`MAPGATE_RUNS`, `MAPGATE_REF`,
`MAPGATE_SYNTH`) and the scoring import (`score.py`, with `real` and `synth` as before). The
judging code is the frozen v1, byte for byte.

## v2 (2026-11-06): null spread

**Why.** A null build N1 scales each tag sighting's corner sigma by `1 + 3e-4` per corrected
bit, which has no physical effect. Against the base (10 seeds), v1 still passes it, but off400
error moves 2.769 → 2.948 cm (+0.256, p 0.005, just short of the Holm cut). Real changes judged
by v1 had failed that cell by about as much (+0.33, p 0.002). The calibration measured two
seed sets of one build, not two builds that differ in nothing physical; chaos between builds
was outside it.

**Change.** `gate10.py`. Three null builds of the base are fixed before any variant is judged:
`nulls/`, with sha256 sums and the base in `nulls/MANIFEST`. A cell fails only when the new
build is worse than both spreads:

- **Median:** Holm-rejected as in v1, and the mean paired difference exceeds every null's
  mean paired difference (floored at 0).
- **Tail:** beyond v1's bound, and beyond every null's second-worst seed.

Holm across cells is kept. Each report line shows, per cell, the seed CI and bound, the
nulls' range and the new build.

**Validation** (base bd8b81c3 = RCB; nulls N1, N2, N3; 10 seeds each):

- Each null judged against the other two passes.
- RMW1 is a weighting of tag sightings by cell size, obliquity and corrected bits. It
  failed v1 on all error (tail), off400 error (tail) and synth posed (tail). It still fails
  v2 on all three:
  - all error: 2nd-worst 1.892 cm, seed bound 1.883, nulls 1.787..1.852;
  - off400 error: 3.471 cm, seed bound 3.357, nulls 2.999..3.223;
  - synth posed: 1513, seed bound 1542, nulls 1558..1560.
- off1200 error (+0.185 cm, p 0.004, tail 2.43 within 2.444) failed neither v1 nor v2.
- Mean paired difference per cell, each null against the base (worse > 0; err in cm), with
  the half-width of the base's 95% seed interval for scale:

| Cell | N1 | N2 | N3 | seed CI half-width |
| --- | ---: | ---: | ---: | ---: |
| all posed | -0.5 | +0.3 | +0.5 | 0.64 |
| all jumps | -0.1 | +0.1 | +0.1 | 0.196 |
| all err | -0.0126 | +0.0237 | -0.00966 | 0.0141 |
| off400 posed | +0 | +0 | +0 | 0.196 |
| off400 jumps | +0.1 | +0 | +0 | 0 |
| off400 err | +0.256 | +0.156 | +0.125 | 0.0929 |
| off1200 posed | +0.4 | +0.3 | +1.5 | 1.66 |
| off1200 jumps | +0.3 | -0.1 | +0.1 | 0.196 |
| off1200 err | +0.00208 | +0.0614 | +0.00375 | 0.041 |
| t300 posed | +0.1 | -37.3 | +0.2 | 0.32 |
| t300 jumps | +0 | +0 | +0.1 | 0 |
| t300 err | -0.0818 | +1.18 | +2.54 | 1.99 |
| synth posed | -0.4 | +0 | +0.9 | 2.86 |
| synth jumps | +0.6 | +0.3 | -0.1 | 0.489 |
| synth err | -0.00274 | +0.00752 | +0.00597 | 0.0292 |

All three nulls are worse on off400 error by 0.13-0.26 cm, more than the base's seed interval.
The base sits at a favourable point of that cell, and v1 reads any change there as a loss.

## Synth-only mode, null rebase, control C1 (2026-11-30)

**Why.** The 1280x800 recording and its reference map are no longer on this machine (TODO
MAPGATE-REAL-REBUILD). Nulls N1 and N3 no longer applied to `next` (mapper.rs changed in the
frame-model port and the frame-read items), so `run.sh nulls` failed for every change.

**Changes.**
- `run.sh` refuses to run without `MAPGATE_VIDEO`/`MAPGATE_REF` unless `MAPGATE_SYNTH_ONLY=1`;
  in that mode it runs and judges the synth cells only (3 of 15) and every step says so.
- N1 and N3 rebased onto f8f05879: hunks moved only, same perturbation. N1's sigma now goes
  into `sightings_into`, the buffer-reusing split of `sightings_of`; its per-frame normalisation
  stays behind knob bit 8, which N1 leaves off, as before. N2 unchanged. New sums in
  `nulls/MANIFEST`.
- `scripts/check-mapgate-patches.sh` (in `scripts/ci.sh`, so the gate's host lane) checks that
  every null and control applies to the tree under test and matches its MANIFEST.
- Positive control C1 (`controls/`): every other tag sighting of a frame dropped. Half the
  tag evidence gone must cost posed frames, jumps and error; a judge that passes it cannot fail
  any build, so it cannot gate one.

**Validation** (base f8f05879, synth only, 10 seeds each):
- Each rebased null judged against the other two: N1 PASS, N2 PASS, N3 PASS.
- C1 against the base: FAIL on all three cells, median and tail each. Posed 1564 -> 1218
  (worse by +320, seed CI +238..+392, nulls -8.4..-4.7), jumps 2 -> 4 (+4.7), error
  0.760 -> 1.414 cm (+0.683, nulls +0.014..+0.034).
- MAPPING-FRAME-READ (new vs base): PASS, every cell worse-by +0 with seed CI 0..0 (the
  synth replay is byte-equal apart from wall-clock fields).


## 2026-12-04: nulls N1 and N3 rebased

The pose solve now weights each tag's corners (weak until the tag is refined, inverse corner
variance for refined multi-tag views), so the hunk N1 and N3 touch moved and changed shape.
Both are rebased onto b2bd71a8 with the same perturbation: N1 feeds the sighting's own sigma
into that weight (and into the lone-tag weight) under the same knob bits; N3 reverses the
corner order of the same loop. N2 and C1 are unchanged. The nulls' verdicts are rebuilt with
the next mapper-gate run.
