# Box-Local High-Pass Compare

- source: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- size: `1280x800`
- frames: `200`
- new primitive: `BoxLocalHighPassThreshold(radius=3, dark_contrast=7)`
- reference: `AdaptiveMeanThreshold(radius=3, offset=7, BinaryInv)`

`BoxLocalHighPassThreshold` defines marker-style foreground as a pixel being
darker than its local box mean by more than `dark_contrast`. That is the same
mask rule previously expressed through adaptive mean + inverted binary output,
but it is now a named reusable `eidos-mask` primitive.

| Check | Result |
| --- | --- |
| raw mask bytes | exact match |
| compared bytes | 204,800,000 |
| component counts | exact match |
| ROI counts | exact match |
| detections | exact match |

| Stage | Adaptive Mean | Box-Local High-Pass |
| --- | ---: | ---: |
| mask prep avg | 331.08 us | 330.92 us |
| column init avg | 445 ns | 501 ns |
| column update avg | 63.39 us | 63.55 us |
| threshold rows avg | 220.34 us | 219.97 us |
| block2x2 CCL avg | 1.12 ms | 1.12 ms |
| ROI quads avg | 4.00 ms | 4.00 ms |
| ROI decode avg | 4.46 us | 4.71 us |
| ROI total avg | 4.01 ms | 4.01 ms |

Conclusion: this pass adds a correctly named segmentation primitive without
changing output. It does not introduce a new faster kernel yet; the measured
delta is run noise around the same optimized radius-3 adaptive mean backend.
Adaptive-threshold scratch remains below the 100 KiB target for this mode
because the hot path uses one retained `u16` column-sum buffer.
