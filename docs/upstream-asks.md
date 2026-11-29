# Upstream asks

What Eidos needs from Styx and Daedalus and does not build itself (Eidos doesn't copy dependency features). The state of each is kept in TODO.md section B; this page holds the text of each open ask. It was rebuilt on 2026-11-24 from TODO.md after the scratch copies were deleted.

## Styx

- **B1 (G1): the graph frame exposes its planes.** `styx_daedalus::StyxFrame` (`styx:frame`) hides its `FrameLease` behind a boxed holder. It exposes only id, timestamp, format, buffer index, holders, memory kind and whole-buffer bytes. Smallest form: `layouts()` (or `entry()`) and a bracketed CPU read of its planes, or a `lease()` accessor when the frame is held as a `FrameLease`. Needed so Eidos nodes can take `styx:frame` from a Styx graph (TODO A6.1); today they take `styx:framelease` (crates/daedalus/src/types.rs).
- **B2 (G2): row progress on frames.** Rows become final while the frame is still arriving. Needed for row-slice detection (A5.7); the sliced paths were removed on next and come back with it (dev 66b14d66 crates/daedalus/src/aruco/sliced.rs).
- **B3 (G4): a cached/uncached hint on buffer memory.** Lets the CPU copy uncached rows once (Rockchip, F1). The copy-once path was removed on next (dev 66b14d66 crates/frame/src/resident.rs).
- **B4 (G5): a safe wrapper for caller-owned or static memory,** so A5.5 has no `unsafe` of its own.
- **B6 (G8): Styx's Daedalus feature without wgpu and the shared-memory ring,** so a CPU-only build pulls in neither.
- **B7 (G10): a frame crop on the frame entry,** or a ruling that crop is Eidos's. Crop reuse was removed on next (A5.2).
- **B9 (G12): a frame for loader plugins,** a handle for `styx:frame` that crosses the `daedalus_loader` boundary without copying pixels. A plugin edge carries only a type's crossing form or a foreign value (Daedalus `docs/plugins.md`, `docs/foreign-values.md`; Daedalus `next` has no Rust-ABI plugin path, `docs/migration-from-dev.md`), so the handle is a Styx foreign value (FRAME-FOREIGN-VALUE, routed to Styx 2026-11-29). Needed for frame nodes in the plugin (A7).

## Daedalus

- **B11: `HostInputPolicy::Held` for single-consumer slots.** The host's slot layout ignores Held when one consumer reads the input.
- **B14: fan-out host inputs and ticking.** `Domain::has_work()` treats an input with more than one consumer as held and skips the tick.
- **B15 PR B: plan-time enforcement of port rules** (min, max, step, odd). It waits on the Eidos list of constants and defaults the rules would refuse (TODO DO-2).
