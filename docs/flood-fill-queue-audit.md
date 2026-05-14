# Flood Fill Queue Audit

## Scope

Reviewed mask flood-fill traversal paths in `crates/mask/src/filters/baseline/flood_fill/mod.rs` and shared enqueue helpers in `crates/mask/src/filters/baseline/cleanup_integral/mod.rs`.

## Findings

| Path | Queue unit | Duplicate enqueue guard | Bounds behavior | Notes |
| --- | --- | --- | --- | --- |
| `seeded_flood_fill` in-place | `u32` linear seed per discovered run | Destination is marked before enqueue, so a pixel/run cannot be queued twice | Main loop expands left/right, then only probes bounded neighbor rows | Uses mask itself as visited state; no visited scratch. |
| `seeded_flood_fill_output_mask` | `u32` linear seed per discovered run | Output mask is marked before enqueue | Main loop expands spans and only probes `y - 1` / `y + 1` when in range | Covers `Mask` and nonzero `Fill` output modes. |
| `seeded_flood_fill_output` bitset fallback | `u32` linear seed per discovered run | Bitset is set before enqueue | Same span expansion and bounded neighbor-row probes | Covers `Copy` and fill-zero output modes with `ceil(width / 8) * height` visited scratch. |
| `tolerance_luma_flood_fill_mask` | `u32` linear seed per discovered run | Output mask is marked before enqueue | Same span expansion and bounded neighbor-row probes | Preserves tolerance-luma semantics while avoiding byte visited scratch. |
| `tolerance_luma_flood_fill` bitset fallback | `u32` linear seed per discovered run | Bitset is set before enqueue | Same span expansion and bounded neighbor-row probes | Covers `Copy` and fill-zero output modes. |

## Current Queue Cost

The traversal queue stores one seed index for each discovered horizontal run segment, not one entry for every visited pixel in the common span paths. Queue high-water is exposed through `FloodFillDiagnostics::queue_high_water`; because these queues are append-only during traversal, final queue length is also the high-water mark.

## Remaining Opportunities

- ROI-bounded flood fill can skip known-unreachable rows/columns when callers already have a component bounding box.
- Existing span expansion still scans left/right from each queued seed. A future row-run frontier could carry `(left, right, y)` directly and avoid rediscovering span width in the pop phase.
- Generation-marked bitsets could avoid clearing the visited bitset for repeated video-frame calls, but that requires a reusable generation primitive wider than a binary bitset.
