# ArUco Bit-Grid Sampling Audit

This audit records the current ownership boundary for ArUco marker bit sampling.

## Current Path

`eidos-aruco::BitGridSampler` does not own a local interpolation or border sampler. It:

- creates a `SampleQuad` from the detector quad corners,
- calls `eidos_sampling::sample_quad_point` for normalized cell-center to frame-coordinate mapping,
- reads source luma through `eidos_frame::luma_source` with `LumaPolicy::PreferNative`,
- calls `eidos_sampling::sample_luma` with `BorderMode::Clamp`,
- applies only the ArUco-specific threshold-to-bit decision and `BitGrid` construction locally.

## Ownership Decision

The mapping and luma sampling primitives are consolidated under `eidos-sampling` and `eidos-frame`. `eidos-aruco` keeps only marker-domain policy: grid size, cell-center positions, threshold, and dictionary decode handoff.

## Guardrails

- Future SIMD/x86/neon sampling work should land in `eidos-sampling` or `eidos-frame`, then be consumed by ArUco through the same APIs.
- If marker sampling moves from nearest/cell-center sampling to a warped patch or majority-cell mode, that must be named as a separate sampling mode and still reuse sampling/geometry primitives.
- Detector reports should keep exposing bit-grid sampling as a substage so sampling cost remains visible separately from dictionary decode.
