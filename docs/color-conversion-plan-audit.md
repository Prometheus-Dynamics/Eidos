# Color Conversion Plan Audit

`eidos-color` now chooses packed conversion shape before row iteration through `PackedColorConversionPlan`.

## Cold-Path Split

| Mode | Covered layouts | Hot-path behavior |
| --- | --- | --- |
| `SameLayout` | `RGB->RGB`, `BGR->BGR`, `RGBA->RGBA`, `BGRA->BGRA` | Uses layout-specific loops with no per-pixel format map. |
| `AlphaChange` | `RGB->RGBA`, `RGBA->RGB`, `BGR->BGRA`, `BGRA->BGR` | Uses direct add/drop alpha loops and preserves the named color transform. |
| `RgbBgrSwap` | `RGB<->BGR`, `RGBA<->BGRA` | Uses direct channel swap rows; packed4 can route to frame-owned swap helpers. |
| `MixedLayout` | Remaining layout-change pairs such as `RGB->BGRA` | Uses precomputed source/destination offsets and byte widths from the plan. |

`PreparedColorConvertPlan` is the public operation-level plan for repeated video conversions. It caches:

- the named conversion algorithm;
- source and destination formats;
- packed source and destination channel layouts;
- frame dimensions.

The packed row layer keeps `PackedColorConversionPlan` as the lower-level layout/output-shape plan. Together, these plans move format/mode decisions out of repeated row loops while preserving the exact same scalar conversion functions and table-backed Lab paths.

## Guardrails

- `packed_conversion_plan_classifies_layout_modes` pins every mode class.
- `prepared_rgb_to_hsv_matches_direct_conversion` proves prepared dispatch matches direct conversion byte-for-byte on padded rows and mixed packed layouts.
- `prepared_conversion_rejects_wrong_algorithm_for_operation` prevents a prepared plan for one named algorithm from being applied through another operation type.
- Existing alpha add/drop and HSV alpha-drop tests prove the refactor preserves output behavior.
- The previously rejected same-layout indexed-loop experiment remains rejected; this plan only removes repeated mode matching and keeps the existing accepted row loops.
