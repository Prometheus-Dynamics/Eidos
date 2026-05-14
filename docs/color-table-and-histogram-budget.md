# Color Table And Histogram Budget

This is the current memory budget for color lookup tables and reusable histogram
state. The goal is to keep video-loop memory predictable before adding more
architecture-specific acceleration.

## Static Lookup Tables

These tables are initialized lazily through `OnceLock`; they do not allocate per
frame, but they do add process-resident memory after first use.

| Table | Owner | Approx Bytes | Purpose | Budget Decision |
| --- | --- | ---: | --- | --- |
| Encoded HSV hue ratio | `color_math` | 383 KiB | Avoid per-pixel hue division for encoded RGB->HSV. | Keep; shared by all packed layouts. |
| Encoded HSV saturation | `color_math` | 64 KiB | Avoid per-pixel saturation division. | Keep. |
| Encoded HSV value | `color_math` | 512 KiB | Precompute chroma/m for encoded HSV->RGB. | Watch; useful but already large. |
| Encoded hue sector table | `color_math` | 1 KiB | HSV->RGB sector and x-factor. | Keep. |
| sRGB->linear float table | `color_math` | 1 KiB | RGB->Lab/XYZ setup. | Keep. |
| RGB->XYZ float contribution tables | `color_math` | 9 KiB | Direct RGB->Lab float contribution. | Keep. |
| RGB->XYZ unit-index tables | `color_math` | 9 KiB | Encoded Lab contribution indices. | Keep. |
| Lab fixed-f table | `color_math` | 32 KiB | Encoded RGB->Lab fixed function. | Keep. |
| Encoded Lab channel tables | `color_math` | 72 KiB | L/a/b channel encoding. | Keep. |
| Encoded Lab inverse XY/Z tables | `color_math` | 768 KiB | Lab->RGB inverse contribution tables. | Watch; no larger direct RGB->Lab LUT without proof. |
| Linear->sRGB unit table | `color_math` | 8 KiB | Lab->RGB encoded output. | Keep. |
| Alpha unpremultiply table | `frame` | 64 KiB | Avoid divide in alpha unpremultiply rows. | Keep; frame-owned and reusable. |
| Rec.601 luma tables | `frame` | 1.5 KiB | Shared packed luma contribution tables. | Keep. |

## Conversion Plans

`PreparedColorConvertPlan` stores only the operation id, source/destination
formats, packed-channel descriptors, and frame dimensions. It is `Copy` and is
intended for video loops where the format and dimensions remain stable. The
heavy HSV/Lab lookup tables are process-static `OnceLock` tables owned by the
row math layer, so reusing a plan avoids per-frame validation work without
allocating per-frame table state.

Current prepared conversions cover RGB/HSV, RGB/YCbCr, and RGB/Lab forward and
inverse packed-frame conversions. The direct and prepared paths call the same
row kernels; prepared plans are not a separate algorithm mode.

## RGB To Lab LUT Evaluation

The current encoded RGB->Lab path uses small per-channel contribution tables
plus encoded Lab channel tables. That keeps static memory under roughly
`122 KiB` for the forward Lab path:

| Strategy | Approx Static Bytes | Expected Benefit | Decision |
| --- | ---: | --- | --- |
| Current per-channel XYZ + fixed Lab tables | `~122 KiB` | Removes most per-pixel float work while keeping memory bounded. | Keep. |
| Full `RGB888 -> Lab888` LUT | `256^3 * 3 = 48 MiB` | One lookup per pixel. | Reject for CM5-class memory pressure. |
| Partitioned `RGB565 -> Lab888` LUT | `65,536 * 3 = 192 KiB` | Smaller direct lookup with visible quantization risk. | Reject until a tolerance mode explicitly allows quantized Lab. |
| Two-channel partition plus residual correction | `256^2 * 3 = 192 KiB` plus correction math | Could reduce one axis of work. | Defer; not enough memory/perf evidence versus current tables. |
| Per-format direct row tables | Duplicates above per layout | Avoids channel-map work only. | Reject; same-layout Lab rows already avoid generic maps. |

The next acceptable Lab speed work should target row scheduling, backend
selection, or exact SIMD over the existing fixed encoded math. A larger LUT
needs a benchmark win across random and camera fixtures and must stay under the
static-table rules above, or expose a named lower-precision conversion policy.

## Histogram State

| Operation | Current Shape | Bytes | Reuse Status | Remaining Work |
| --- | --- | ---: | --- | --- |
| `ColorHistogram` | `[[u32; 256]; 4]` owned result | 4 KiB | Result-owned; no scratch allocation beyond the result. | Good for full 8-bit channel histograms. |
| `JointHistogram::calculate` | `Vec<u32>` 256x256 owned result | 256 KiB | Owned-result API still allocates. | Kept for compatibility. |
| `JointHistogram::calculate_into` | caller-owned `&mut [u32]` 256x256 | 0 B per call if reused | Added for video loops. | Exact full-resolution path. |
| `JointHistogram::calculate_quantized_into` | caller-owned `&mut [u32]` NxN | 0 B per call if reused | Added for video loops. | Caller explicitly chooses quantized bins; exact 256x256 remains default. |
| Mask Otsu/Triangle luma histogram | `[u32; 256]` row-built | 1 KiB | Shared frame-owned packed luma histogram rows. | Good. |

## Rules For New Tables

- Tables above `100 KiB` need a benchmark win on at least `random` and
  `camera_frame`, plus a fallback path that does not require the table.
- Tables above `512 KiB` need a CM5 memory note and should replace repeated
  expensive work across multiple operations, not just one narrow format.
- Do not add a direct encoded `RGB -> Lab` 3D LUT unless it is partitioned or
  compressed; full `256^3` storage is not acceptable for the constrained target.
- Prefer caller-owned reusable buffers for histograms or plans in video loops.
