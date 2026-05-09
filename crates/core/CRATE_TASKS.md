# eidos-core Task List

Core crate. This crate owns shared contracts: Styx frame re-exports, semantic raster wrappers, common errors, IDs, and small cross-crate value types. It must stay free of CV kernels.

## Identity

- [x] Re-export the Styx `FrameLease` contract Eidos exposes publicly.
- [x] Own zero-cost semantic raster wrappers over `FrameLease`.
- [x] Own common error/result types.
- [x] Own shared pixel value structs used across crates.
- [ ] Add shared traits only after multiple crates prove the same abstraction.

## Contract Surface

- [x] Frame contract exports
  - [x] `FrameLease`
  - [x] `FrameLeaseDescriptor`
  - [x] `FrameMeta`
  - [x] Plane/visible-row types
  - [x] `FourCc`/`MediaFormat`
  - [ ] Residency policy wording remains descriptive, not algorithmic
- [x] Raster wrappers
  - [x] `MaskFrame`
  - [x] `LumaFrame`
  - [x] `EdgeFrame`
  - [x] `MotionMask`
  - [x] `HeatMapFrame`
  - [x] `OverlayFrame`
  - [ ] Semantic metadata attachment beyond format checks
- [x] Shared value types
  - [x] `Rgb8`
  - [x] `Rgba8`
  - [x] `PixelValue`
  - [ ] High-bit-depth pixel value decision
  - [ ] Normalized float color value decision
  - [ ] Serde audit for value types
- [x] Error model
  - [x] Unsupported format
  - [x] Residency/readability
  - [x] Mutability/writability
  - [x] Incompatible frames
  - [x] Invalid raster role
  - [x] Invalid descriptor/layout
  - [ ] Allocation-specific error detail
  - [ ] Operation context wrapper

## Not Owned Here

- [ ] No CV algorithms.
- [ ] No packed byte layout helpers beyond type contracts.
- [ ] No detector-specific structs.
- [ ] No operation-specific config.
