# Contour Suzuki-Abe Scratch Audit

This records the current contour scratch shape so memory reductions stay tied to
the actual Suzuki-Abe paths instead of hiding full-frame state behind vague
operation names.

## External Border Following

`SuzukiAbeExternalBorderFollowing` keeps the topology work scalar and stores only
binary visited state where possible.

| Buffer | Type | Scope | Purpose |
| --- | --- | --- | --- |
| `boundary_marks` | `MarkPlane` bitset | frame | Marks boundary pixels already followed. |
| `background_marks` | `MarkPlane` bitset | frame | Marks background connected to the frame edge. |
| `suzuki_background_runs_u16` | `Vec<u16>` triples | run queue | Stores `(y, start_x, end_x)` runs during edge-background marking when dimensions fit `u16`. |
| `suzuki_background_runs_u32` | `Vec<u32>` triples | run queue | Fallback run queue for dimensions wider/taller than `u16::MAX`. |
| `point_buffers` | `Vec<Vec<PointI>>` | contour output reuse | Reuses contour point capacity between frames. |
| `hierarchy` | `Vec<ContourHierarchyEntry>` | output metadata | External mode currently emits flat hierarchy entries. |

The binary state is already bitset-backed. The remaining avoidable scratch in
this path is any unnecessary full-frame background marking for callers that can
provide a known foreground ROI.

## CCOMP Border Following

`SuzukiAbeCcompBorderFollowing` crops to the foreground bounds before entering
the ROI worker. The ROI offset is adjusted so emitted contour coordinates remain
in the caller's frame coordinate system.

The CCOMP path uses progressively wider label storage and falls back only when
the border-number range exceeds the current representation.

| Buffer | Type | Scope | Purpose |
| --- | --- | --- | --- |
| `suzuki_labels_u8` | `Vec<u8>` padded ROI | first attempt | Compact Suzuki-Abe labels plus side flags for small border-number ranges. |
| `suzuki_u8_row_states` | `Vec<u8>` rows | first attempt | Tracks empty/full/mixed rows for the byte-label path. |
| `suzuki_labels_i16` | `Vec<i16>` ROI | second attempt | Wider signed label map preserving Suzuki-Abe negative border labels. |
| `suzuki_labels` | `Vec<i32>` ROI | final fallback | Full-width OpenCV-comparable border-number label map. |
| `suzuki_nbd_to_contour` | `Vec<u32>` | border metadata | Maps Suzuki-Abe border number to emitted contour index. |
| `suzuki_border_parent_nbd` | `Vec<i32>` | border metadata | Tracks parent border number for hierarchy construction. |
| `suzuki_border_is_hole` | `Vec<bool>` | border metadata | Tracks whether each border is a hole border. |
| `hierarchy` | `Vec<ContourHierarchyEntry>` | output metadata | Stores CCOMP parent/child/sibling links. |

`suzuki_abe_ccomp_scratch_bytes()` reports the retained capacities for those
label and hierarchy buffers. It intentionally excludes contour point output
capacity, because those points are operation output rather than temporary state.

## What Is Already In Place

- Binary visited/background state uses `MarkPlane` bitsets instead of byte maps.
- External edge-background marking uses `u16` run coordinates when frame
  dimensions permit it, with a `u32` fallback for oversized frames.
- Suzuki-Abe CCOMP tries byte labels first, then signed 16-bit labels, then
  signed 32-bit labels.
- CCOMP border following is ROI-bounded by the foreground mask bounds.
- Border-number scans, hierarchy construction, and tracing remain scalar so the
  operation remains the claimed Suzuki-Abe family and stays OpenCV-comparable.

## Remaining Scratch Work

- Add caller-supplied ROI support to the external border-following path so it can
  avoid full-frame background marking when the foreground bounds are already
  known.
- Selected label width and retained label bytes are now recorded through the
  `SelectedLabelStorage` metrics event for CCOMP runs. Contour count, hierarchy
  nodes, emitted points, input pixels, and scratch high-water are already
  reported through operation counters. Remaining metric gaps are explicit border
  follow counts and visited-pixel counts.
- Consider generation-marked bitsets if clearing `MarkPlane` buffers shows up as
  a measurable cost in video-like benches.
