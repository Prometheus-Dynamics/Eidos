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
