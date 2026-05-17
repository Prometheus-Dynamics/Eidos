# Real Video Detector Pipeline Metrics

- video: `/home/sozo/Downloads/recording_7d7ca24f-cccd-439b-85d2-3f7bb69be009_1760371805089.mp4`
- size: 1280x800
- sample_every: 10
- frames: 205

## No CLAHE

| Stage | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| adaptive_mean_threshold | 1.70 ms | 1.97 ms | 3.39 ms |
| candidate_source_contours | 1.08 ms | 1.61 ms | 3.38 ms |
| decode | 2.42 us | 11.31 us | 36.82 us |
| total | 2.88 ms | 3.59 ms | 6.30 ms |

| Count | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| candidate_quads | 1 | 4.95 | 14 |
| detections | 0 | 0.21 | 3 |

## With CLAHE

| Stage | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| clahe | 4.14 ms | 4.93 ms | 6.81 ms |
| adaptive_mean_threshold | 1.66 ms | 2.02 ms | 3.42 ms |
| candidate_source_contours | 3.66 ms | 4.61 ms | 7.16 ms |
| decode | 35.15 us | 75.47 us | 169.10 us |
| total | 5.61 ms | 6.70 ms | 10.12 ms |

| Count | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| candidate_quads | 21 | 42.66 | 67 |
| detections | 0 | 1.74 | 6 |
