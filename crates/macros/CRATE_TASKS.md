# eidos-macros Task List

Macro crate. This crate owns optional declaration/metadata helpers for operation lifecycle, format support, scratch policy, and optimization status. It must not generate hidden kernels or dispatch complexity.

## Identity

- [x] Generate auditable metadata only.
- [x] Preserve explicit config/args/apply shape.
- [x] Add operation inventory helpers if handwritten task lists become stale.
- [x] Keep generated code predictable from invocation.

## Macro Surface

- [x] Operation metadata macro
  - [x] Name
  - [x] Lifecycle
  - [x] Supported formats
  - [x] Output policy
  - [x] Scratch policy
  - [x] Optimization labels: algorithmic, format-native, allocation-free, scratch/precompute, ROI/tiling, cache traversal, branch/dispatch, parallel CPU, portable SIMD, architecture SIMD, benchmark proof
  - [x] Owning crate/category metadata
- [x] Constructor boilerplate
  - [x] `new(config)` where obvious
  - [x] Builder helpers
  - [x] Default config marker
  - [x] No hidden allocation
- [x] Compile-fail validation
  - [x] Unsupported lifecycle
  - [x] Unsupported format label
  - [x] Unsupported optimization label
  - [x] Invalid owner/category label
- [x] Documentation generation
  - [x] Rustdoc support tables
  - [x] Markdown operation inventory
  - [x] CI check that docs match metadata

## Hard Boundaries

- [x] Do not generate pixel loops.
- [x] Do not generate unsafe code.
- [x] Do not generate complex dispatch.
- [x] Do not invent alternate execution verbs.
