# Upstream asks

What Eidos needs from Styx and Daedalus and does not build itself (Eidos doesn't copy dependency features). The state of each is kept in TODO.md section B; this page holds the text of each open ask. It was rebuilt on 2026-11-24 from TODO.md after the scratch copies were deleted.

## Styx

- **B2 (G2): row progress on frames.** Rows become final while the frame is still arriving. Needed for row-slice detection (A5.7); the sliced paths were removed on next and come back with it (dev 66b14d66 crates/daedalus/src/aruco/sliced.rs).
- **B3 (G4): a cached/uncached hint on buffer memory.** Lets the CPU copy uncached rows once (Rockchip, F1). The copy-once path was removed on next (dev 66b14d66 crates/frame/src/resident.rs).
- **B4 (G5): a safe wrapper for caller-owned or static memory,** so A5.5 has no `unsafe` of its own.
- **B6 (G8): Styx's Daedalus feature without wgpu and the shared-memory ring,** so a CPU-only build pulls in neither.
- **B7 (G10): a frame crop on the frame entry,** or a ruling that crop is Eidos's. Crop reuse was removed on next (A5.2).

## Daedalus

- **B11: `HostInputPolicy::Held` for single-consumer slots.** The host's slot layout ignores Held when one consumer reads the input.
- **B14: fan-out host inputs and ticking.** `Domain::has_work()` treats an input with more than one consumer as held and skips the tick.
