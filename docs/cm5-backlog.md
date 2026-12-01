# CM5 measurement backlog

Board timings that need a Raze (CM5, Cortex-A76) slot; x86 underestimates the board, by about 3x on refine. Judge timing from per-frame logs, not bench p99. The list was rebuilt on 2026-11-24 from TODO.md after the scratch copy and the board kit were deleted. The kit gets rebuilt as a script in this repo when D9 starts.

- live_map per-frame timing (tags + live_map + dense on one core: D1, 120 fps target, p99 ≤ 8.33 ms)
- dense per-tick budget and the point-budget worst tick (D4)
- covariance
- coasting
- forward-backward tracking check
- mesh extraction
- map ticks
- map save/load plus relocalize with live frames (D6)
- GPU dense on V3D, the v3d19 run (E4; deferred with the GPU layer)
