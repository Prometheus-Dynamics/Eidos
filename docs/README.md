# Documentation

This directory holds repository-level documentation for the workspace.

## Guides

- [eidos-cv-plan.md](eidos-cv-plan.md): raw CV feature inventory and migration plan
- [implementation-order.md](implementation-order.md): actionable crate-by-crate implementation order
- [pre-acceleration-baseline.md](pre-acceleration-baseline.md): baseline method, format, facade, and measurement tasks before speed-focused work
- [pre-simd-improvement-plan.md](pre-simd-improvement-plan.md): scalar memory, traversal, fixture-parity, and hot-loop improvements to finish before SIMD/parallel work
- [operation-observability.md](operation-observability.md): metrics, path insight, and runtime operation report task board
- [acceleration.md](acceleration.md): operation-level optimization taxonomy used by crate task matrices
- [simd-x86-acceleration-plan.md](simd-x86-acceleration-plan.md): crate-by-crate task board for real x86 SIMD work
- [performance-gap-task-list.md](performance-gap-task-list.md): active task list for closing current OpenCV, runtime, and scratch-memory gaps
- [performance-kernel-dependency-map.md](performance-kernel-dependency-map.md): shared kernel ownership, consumers, and duplication audit for scalar/x86 consolidation
- [development.md](development.md): repository layout, validation commands, and contribution expectations
- [testing.md](testing.md): default and extended validation surfaces

## Where To Start

- Using Eidos: start with the root [README.md](../README.md)
- Core types: read the crate README for `eidos-core`
- Public API: read the crate README for `eidos`
- Running validation: read [testing.md](testing.md) and [`../testing/README.md`](../testing/README.md)
