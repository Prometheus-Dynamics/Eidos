# Packed Layout And Histogram Audit

This note records the current closure points for packed-format dispatch, shared
layout descriptors, and histogram scratch sizing.

## Packed Luma Dispatch

Packed luma-derived row work dispatches by layout once at the row-kernel entry
point, before per-pixel loops:

- `eidos_frame::threshold_packed_luma_row`
- `eidos_frame::packed_luma_row`
- `eidos_frame::abs_diff_packed_luma_pair_row`
- `eidos_frame::sum_abs_diff_packed_luma_pair_row`
- `eidos_frame::threshold_state_packed_luma_pair_row`

Those functions select exact `PackedChannels` layout combinations and then call
const-generic scalar/x86 row loops. The inner loops no longer branch on generic
format maps for the common RGB/BGR/RGBA/BGRA/YUYV packed-luma paths.

## Shared Channel Layouts

`eidos-frame` owns the shared packed layout descriptors used by color, draw,
motion, mask, and IO-facing row paths:

- `PackedChannels`
- `PackedChannelOffsets`
- `packed_channel_offsets`
- `packed_rgb_offsets`
- `packed_channel_offset`
- packed color row/view/sink types

Callers should use these descriptors or frame-owned row helpers instead of
recreating channel maps locally. Local const-generic layout parameters are still
allowed inside a selected backend because they remove dynamic indexing from the
hot loop without changing the public format semantics.

## Joint Histogram Scratch

Exact joint histograms remain `256 * 256 * sizeof(u32) = 256 KiB` because that
is the exact 8-bit two-channel result shape. Smaller storage is available only
through the explicit quantized APIs:

- `JointHistogram::calculate_quantized`
- `JointHistogram::calculate_quantized_into`

The reusable `calculate_into` path avoids repeated owned-result allocation for
video loops, while quantized callers can provide `bins_per_channel^2` storage.
The default exact path should not silently down-bin, because that would change
the algorithm/output contract.
