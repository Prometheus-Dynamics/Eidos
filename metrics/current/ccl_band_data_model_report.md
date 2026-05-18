# CCL Band Data Model

This pass defines the no-rayon data contract for an exact banded CCL prototype.
It does not change the connected-component algorithm yet.

## Types

| Type | Purpose |
| --- | --- |
| `CclBandPlan` | Splits an image height into non-empty sequential bands. |
| `CclBandRange` | Owns `[start_y, end_y)` for one band. |
| `CclBandComponent` | Carries one band-local component and local label. |
| `CclBandBoundaryRun` | Carries a first/last row run that can cross a band boundary. |
| `CclBoundaryMerge` | Records that two band-local labels must be unioned globally. |

## Merge Rule

Only adjacent band boundary rows need cross-band checks. For four-connectivity,
runs merge when their x ranges overlap. For eight-connectivity, the upper run is
expanded by one pixel on each side before testing overlap, matching the current
row-run CCL semantics.

## Scratch Implication

The intended prototype can process each band into compact local components and
boundary runs without allocating a full label image. The merge table only needs
one boundary between adjacent bands plus a compact union table for survivor
band-local labels.

## Tests

Added unit coverage for:

- `CclBandPlan::new(1280, 800, 3)` producing non-empty contiguous ranges.
- `CclBandBoundaryRun::overlaps_or_touches` matching four- and
  eight-connectivity run merge semantics.
