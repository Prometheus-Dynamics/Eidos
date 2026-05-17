# Real Video Detector Pipeline Metrics

- video: `/home/sozo/Downloads/recording_7d7ca24f-cccd-439b-85d2-3f7bb69be009_1760371805089.mp4`
- size: 1280x800
- sample_every: 1
- frames: 2042

## No CLAHE

| Stage | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| adaptive_mean_threshold | 1.66 ms | 1.83 ms | 3.33 ms |
| candidate_source_contours | 995.45 us | 1.36 ms | 2.75 ms |
| decode | 1.80 us | 8.56 us | 38.80 us |
| detector_total | 2.67 ms | 3.21 ms | 5.68 ms |
| pipeline_total_excluding_input_copy | 2.67 ms | 3.21 ms | 5.68 ms |

| Count | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| candidate_quads | 1 | 5.07 | 16 |
| detections | 0 | 0.17 | 4 |

## With CLAHE

| Stage | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| clahe | 3.83 ms | 4.43 ms | 6.69 ms |
| adaptive_mean_threshold | 1.64 ms | 1.76 ms | 3.23 ms |
| candidate_source_contours | 3.50 ms | 4.25 ms | 6.86 ms |
| decode | 28.73 us | 63.62 us | 141.90 us |
| detector_total | 5.24 ms | 6.08 ms | 9.75 ms |
| pipeline_total_excluding_input_copy | 9.28 ms | 10.51 ms | 14.69 ms |

| Count | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| candidate_quads | 21 | 44.26 | 78 |
| detections | 0 | 1.71 | 7 |
