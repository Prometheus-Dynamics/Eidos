# Neighborhood Output Reuse Pass

- Scope: `mask.filter_majority` and `mask.prune_sparse`.
- Algorithm: unchanged integral-image neighborhood majority / sparse-neighborhood pruning.
- Memory: removes the per-apply full-frame temporary output allocation by retaining an operation-owned reusable output buffer, alongside the existing reusable integral image.
- Benchmark: 1920x1080, 100 iterations, support-matrix release harness.

| Operation | Time/iter |
| --- | ---: |
| filter_majority R8 | 6.72 ms |
| filter_majority GREY | 6.59 ms |
| prune_sparse R8 | 7.04 ms |
| prune_sparse GREY | 7.18 ms |

The timing stays in the same band as prior 1080p runs, but sustained video use avoids repeatedly allocating and freeing a frame-sized output buffer.
