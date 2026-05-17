# Real Video Detector Pipeline Metrics

- source: `raw-gray:./input/recording_7d7ca24f_1280x800_gray.raw`
- size: 1280x800
- sample_every: 1
- clahe: tile=160x100 clip_limit=40
- frames: 2042

## No CLAHE

| Stage | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| adaptive_mean_threshold | 3.94 ms | 4.05 ms | 4.57 ms |
| candidate_source_contours | 2.80 ms | 3.53 ms | 4.76 ms |
| decode | 6.54 us | 28.06 us | 100.35 us |
| detector_total | 6.85 ms | 7.61 ms | 8.91 ms |
| pipeline_total_excluding_input_copy | 6.85 ms | 7.62 ms | 8.91 ms |

| Count | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| candidate_quads | 1 | 5.07 | 16 |
| detections | 0 | 0.17 | 4 |

## With CLAHE

| Stage | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| clahe | 3.14 ms | 3.23 ms | 4.51 ms |
| adaptive_mean_threshold | 3.89 ms | 3.97 ms | 4.71 ms |
| candidate_source_contours | 2.99 ms | 3.88 ms | 5.52 ms |
| decode | 6.61 us | 35.39 us | 114.13 us |
| detector_total | 6.92 ms | 7.89 ms | 9.60 ms |
| pipeline_total_excluding_input_copy | 10.14 ms | 11.11 ms | 13.22 ms |

| Count | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| candidate_quads | 1 | 6.80 | 24 |
| detections | 0 | 0.20 | 4 |
