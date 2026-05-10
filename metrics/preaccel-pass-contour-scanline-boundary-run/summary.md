# Contour Scanline Boundary Run Pass

- Scope: `contour.connected_component_boundaries` and `contour.connected_component_external_boundaries` scanline four-connected paths.
- Algorithm: unchanged scanline four-connected component traversal. Boundary classification inside a labeled foreground run now uses the known run edges and vertical neighbors instead of the generic per-pixel helper.
- Memory: unchanged. Full hierarchy mode still peaks at `8.16 MiB` scratch from the `u32` label map; external-only and raster scan remain around `253.58 KiB`.
- Benchmark: 1920x1080, 30 iterations, support-matrix release harness.

| Operation | Current compare baseline | Run-specialized |
| --- | ---: | ---: |
| connected_component_boundaries R8 | 11.56 ms | 11.17 ms |
| connected_component_boundaries GREY | 11.76 ms | 11.28 ms |
| connected_component_external_boundaries R8 | 10.93 ms | 10.15 ms |
| connected_component_external_boundaries GREY | 11.24 ms | 10.08 ms |
| raster_boundary_scan R8 | 5.65 ms | 5.85 ms |
| raster_boundary_scan GREY | 5.66 ms | 5.88 ms |

OpenCV quick-compare is still about `0.553 ms` for connected-component boundaries, so the remaining gap is still dominated by the full label-map traversal and hierarchy strategy rather than this local boundary predicate.
