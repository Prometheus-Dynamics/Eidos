# Frame Row Ownership

`eidos-frame` is the owner for format-native row access and generic row
read/write primitives. Operation crates may own algorithm-specific stencils,
state machines, and reductions, but not byte-layout interpretation.

## Owned By `eidos-frame`

| Surface | Examples |
| --- | --- |
| Format classification and validation | `FrameFormatClass`, readable/writable validation, row byte estimates |
| Borrowed source/sink row views | luma, packed color, Bayer, ROI luma, ROI packed color, multi-plane ROI |
| Generic row validation | `row_prefix`, `row_prefix_mut`, packed row prefix helpers |
| Format-native luma readers | native luma, NV12, YUYV, packed RGB/BGR/RGBA/BGRA |
| Packed channel readers/stat rows | channel extraction, alpha handling, histograms, stats |
| Row copy/fill/write primitives | u8 copy/fill, packed copy/fill, mask writes, packed blend rows |
| Pair row primitives | native/strided/packed luma SAD, absdiff, threshold-state rows |
| Shared row-kernel facade | hidden scalar/simd/x86/neon backend slots under `row_kernels` |

## Still Operation-Owned

| Area | Reason |
| --- | --- |
| Named algorithms | Suzuki-Abe, Zhang-Suen, CLAHE, Gaussian/DoG modes, Bayer demosaic modes |
| Border/interpolation policy | Geometry and sampling decide algorithm semantics; frame only owns safe row access |
| Stateful topology scratch | Mask/contour decide visited/label/frontier meaning; scratch storage should still be shared |
| Composite detector orchestration | Detector crates should call frame/mask/filter/geometry kernels, not redefine them |

## Rule

If a crate needs to know how many bytes a `FourCc` row uses, how to read luma
from a packed/video format, or how to copy/fill/blend a generic row, the helper
belongs in `eidos-frame`. If a crate needs a different mathematical algorithm,
the crate owns that algorithm and should route only the row access through
`eidos-frame`.

