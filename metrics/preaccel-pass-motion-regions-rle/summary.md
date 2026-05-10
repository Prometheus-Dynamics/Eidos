# Pre-Acceleration Pass: Motion Region RLE

Focused pass on `motion::extract_regions`.

| Operation | Before 1080p | After 1080p | Result |
| --- | ---: | ---: | --- |
| `extract_regions` R8 | ~21-24 ms | 883.34 us | Full-frame label map removed. |
| `extract_regions` GREY | ~20-23 ms | 693.44 us | Full-frame label map removed. |

Notes:

- This makes the implementation match the reported method: run-length four-connected motion-region extraction.
- The prior implementation used flood fill plus a full-frame `u32` label map.
- The new implementation stores only foreground runs, row runs, and union-find parents, which is much friendlier to CM5-class memory pressure.
- There is no direct OpenCV quick-compare row for motion-region extraction, but this path is now comfortably below the 10 ms pre-acceleration target.
