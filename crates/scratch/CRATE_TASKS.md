# eidos-scratch Task List

Scratch crate. This crate owns reusable operation-local storage and diagnostics for high-throughput CV methods. It should make allocation behavior explicit without owning algorithms.

## Identity

- [x] Own reusable byte/index/row scratch buffers.
- [x] Track high-water capacity and growth diagnostics.
- [x] Keep scratch explicit and operation-owned by default.
- [x] Add typed scratch helpers only when multiple algorithm crates need them.

## Support Surface

- [x] Byte scratch
  - [x] Reuse capacity
  - [x] Clear logical length without dropping capacity
  - [x] High-water diagnostics
  - [x] Alignment request policy
  - [x] Scratch reservation failure reporting
- [x] Row scratch
  - [x] Row buffers
  - [x] Row-ring buffers
  - [x] Sliding-window row cache helper
  - [x] Pyramid level scratch helper
  - [x] Integral-image row scratch helper
- [x] Index/stack scratch
  - [x] Component labels/stacks
  - [x] Contour traversal buffers
  - [x] Flood-fill queues
  - [x] Union-find scratch
  - [x] Graph/search scratch
- [x] Diagnostics
  - [x] Peak bytes
  - [x] Growth events
  - [x] Benchmark report integration
  - [x] Per-operation named scratch regions
  - [x] Reset/report lifecycle helpers
- [x] Capacity policies
  - [x] Capped scratch
  - [x] Shrink-on-request
  - [x] Borrowed external scratch for advanced batch users

## Not Owned Here

- [x] No CV kernels.
- [x] No global mutable scratch requirement.
- [x] No frame references retained across operation calls.
