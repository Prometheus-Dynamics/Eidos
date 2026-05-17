# Real Video Detector Pipeline Metrics

- source: `raw-gray:./input/recording_7d7ca24f_1280x800_gray.raw`
- size: 1280x800
- sample_every: 1
- clahe: tile=64x64 clip_limit=40
- frames: 2042

## No CLAHE

| Stage | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| adaptive_mean_threshold | 3.94 ms | 4.02 ms | 4.38 ms |
| candidate_source_contours | 2.81 ms | 3.53 ms | 5.06 ms |
| decode | 7.11 us | 28.08 us | 83.57 us |
| detector_total | 6.80 ms | 7.58 ms | 9.25 ms |
| pipeline_total_excluding_input_copy | 6.81 ms | 7.59 ms | 9.25 ms |

| Count | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| candidate_quads | 1 | 5.07 | 16 |
| detections | 0 | 0.17 | 4 |

## With CLAHE

| Stage | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| clahe | 4.71 ms | 4.98 ms | 6.07 ms |
| adaptive_mean_threshold | 3.88 ms | 3.97 ms | 5.60 ms |
| candidate_source_contours | 3.95 ms | 5.05 ms | 6.85 ms |
| decode | 8.61 us | 53.82 us | 170.96 us |
| detector_total | 7.88 ms | 9.08 ms | 11.40 ms |
| pipeline_total_excluding_input_copy | 12.69 ms | 14.07 ms | 17.46 ms |

| Count | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| candidate_quads | 1 | 10.91 | 37 |
| detections | 0 | 0.28 | 4 |
