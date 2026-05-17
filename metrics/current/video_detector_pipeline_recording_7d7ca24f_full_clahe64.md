# Real Video Detector Pipeline Metrics

- video: `/home/sozo/Downloads/recording_7d7ca24f-cccd-439b-85d2-3f7bb69be009_1760371805089.mp4`
- size: 1280x800
- sample_every: 1
- clahe: tile=64x64 clip_limit=40
- frames: 2042

## No CLAHE

| Stage | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| adaptive_mean_threshold | 1.67 ms | 1.87 ms | 3.59 ms |
| candidate_source_contours | 973.94 us | 1.38 ms | 3.07 ms |
| decode | 1.81 us | 9.27 us | 37.76 us |
| detector_total | 2.70 ms | 3.26 ms | 6.27 ms |
| pipeline_total_excluding_input_copy | 2.70 ms | 3.26 ms | 6.27 ms |

| Count | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| candidate_quads | 1 | 5.07 | 16 |
| detections | 0 | 0.17 | 4 |

## With CLAHE

| Stage | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| clahe | 1.52 ms | 1.69 ms | 3.11 ms |
| adaptive_mean_threshold | 1.66 ms | 1.81 ms | 3.44 ms |
| candidate_source_contours | 1.54 ms | 2.15 ms | 4.08 ms |
| decode | 1.89 us | 18.25 us | 74.76 us |
| detector_total | 3.27 ms | 3.98 ms | 7.10 ms |
| pipeline_total_excluding_input_copy | 4.90 ms | 5.67 ms | 9.96 ms |

| Count | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| candidate_quads | 1 | 10.91 | 37 |
| detections | 0 | 0.28 | 4 |
