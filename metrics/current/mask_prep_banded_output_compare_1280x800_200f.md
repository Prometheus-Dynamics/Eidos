# Mask Prep Banded Output Compare

- source: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- size: `1280x800`
- frames: `200`
- operation: `AdaptiveMeanThreshold(radius=3, offset=7, BinaryInv)`
- comparison: full-frame mask prep versus 4 sequential exact row bands

| Check | Result |
| --- | --- |
| raw mask bytes | exact match |
| compared bytes | 204,800,000 |

| Mode | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| full-frame | 330.66 us | 322.35 us | 398.00 us | 686.10 us |
| 4 sequential bands | 338.96 us | 328.10 us | 399.58 us | 746.39 us |

Conclusion: the row-band API is output-correct on the real 200-frame fixture.
It is not a speed win by itself yet; the measured single-thread overhead is
about `8.30 us` on local x86 because each band reinitializes its column halo.
