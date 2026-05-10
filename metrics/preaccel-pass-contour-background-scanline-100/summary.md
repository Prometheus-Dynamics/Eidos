# Contour Background Scanline Pass

- Scope: `contour.connected_component_boundaries` default four-connected hierarchy path, plus external-only comparison rows.
- Algorithm: unchanged scanline four-connected foreground components with boundary pixels and background-component hole hierarchy. The background/hole pass now uses scanline run traversal for four-connectivity; eight-connectivity keeps the existing pixel queue.
- Memory: unchanged. Full hierarchy mode still peaks at `8.16 MiB` from the `u32` label map. External-only remains around `253.58 KiB`.
- Benchmark: 1920x1080, 100 iterations, support-matrix release harness.

| Operation | Latest measured |
| --- | ---: |
| connected_component_boundaries R8 | 11.15 ms |
| connected_component_boundaries GREY | 11.18 ms |
| connected_component_external_boundaries R8 | 10.00 ms |
| connected_component_external_boundaries GREY | 9.97 ms |

OpenCV quick-compare is still about `0.553 ms`, so the remaining gap is still structural: label-map size, hierarchy discovery, and contour materialization strategy.
