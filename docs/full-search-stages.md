# The full search, stage by stage

This page explains, without assuming any computer-vision background, what Eidos's tag
detector does when it searches a whole image, and where the time goes. It is a companion
to [the NAPA comparison](napa-comparison.md), whose corpus rows ("Eidos full") time this
search.

## What is timed

- **The bare detector.** Eidos gets the raw grey frame and nothing else. It builds every
  smaller copy of the image and every intermediate map on the CPU, exactly as NAPA does.
  This is the row that "beating NAPA" is judged on.
- **ISP-assisted paths are tabled separately.** On the live camera path, the camera's image
  processor can supply the half-size image for free. Those numbers are in the comparison's
  Summary (the live-path column), not here.
- **Where and on what.**
  - Board: Raze #2 (CM5, one Cortex-A76 core at 2.4 GHz, CPU 3), image
    2026.2.0-dev.993+e1097ec7, with the board's vision service stopped and under the board
    lock.
  - Code: dev 6afac23e, the `graph,neon,simd` aarch64 build, with a local stage probe (a
    clock read at each stage boundary; not in the repo).
  - Input: the 1000 frames of NAPA's 1920x1080 corpus, and the 1000 frames of its
    3840x2160 corpus.
- **The numbers.**
  - The probed run's totals are p50 / p99 1.603 / 6.095 ms at 1920x1080 (a second run gave
    1.587 / 5.953) and 4.502 / 24.07 ms at 3840x2160. The detections are the same as
    without the probe.
  - "Median" is each stage's own median over the 1000 frames.
  - "p98" is each stage's own 98th percentile.
  - "Slowest 2%" is the stage's mean over the 20 frames whose total time is highest. These
    are mostly the corpus's noise, jpeg, many-tags and small-tags frames. This column adds
    up to the slowest frames' total; the medians and p98s of separate stages do not add up.

## The stages

The search runs the same chain twice: once on a half-size copy of the image (the main
pass), and once on a quarter-size copy (the coarse pass), which catches what the main pass
misses.

1. **Half-size image.** Each 2x2 block of pixels is averaged into one. A tag must be about
   20 pixels across to be readable at all, so nothing is lost. Every later step then has a
   quarter of the pixels to look at. The step has to read the whole frame (2 MB at 1080p,
   8 MB at 4K), so its time is mostly memory traffic.
2. **Dark-pixel map (threshold).** Each pixel is compared with the average of the 7x7 pixels
   around it. If it is darker than that average by more than 7 grey levels, it is marked
   dark. Comparing with the neighbourhood, not with a fixed level, keeps a tag's black
   border visible in shadow and in glare. The marked pixels are written out as runs, which
   are stretches of dark pixels along a row.
3. **Shapes (quads).** The search looks for four-cornered shapes in the dark pixels:
   - Runs that touch are joined into blobs.
   - Blobs too small to be a tag are dropped.
   - The outline of each blob that is left is traced.
   - The outline is simplified to a polygon.
   - Polygons with four corners that bulge outward are kept as candidates.

   A tag's black border makes one such blob. So do the many specks of a noisy or textured
   image, and that is why this stage dominates the slowest frames.
4. **Decode.** The candidate's inside is read as a grid of cells, black or white, on the
   full-size frame. The cells are looked up in the tag family's dictionary. Most candidates
   from texture fail here.
5. **Validate.** The candidates that decoded are checked again. The checks cover size,
   corner spacing, contrast between the black and the white cells, and whether the border
   is really dark. This turns away look-alikes that read as a valid code by chance.
6. **Refine.** For each tag that is kept, straight lines are fitted to its four edges on the
   full-size frame. Where they cross are its corners, to a fraction of a pixel. The edges
   are located in linear light, through the curve the frame declares
   (`CornerRefinerConfig::input_transfer`, default `FromFrame`; frames of unknown colour
   space are read as codes). For gamma-encoded frames that declare nothing, set it to
   `Srgb` or `Bt709`, or pass the camera's tone curve as `InputTransfer::Table`: read as
   codes, such edges sit 0.15 to 0.19 px toward the dark side (see docs/daedalus.md,
   "Input transfer").
7. **The coarse pass (steps 1 to 6 on a quarter-size image).** The 7x7 comparison of step 2
   hollows out a large tag's black border into a thin ring, and that can break it. The
   quarter-size image sees the same tag at half the size, where the ring stays whole. The
   coarse pass also helps with blurred tags.
   - A candidate whose corners match a tag the main pass already found is not decoded
     again.
   - The decode, validate and refine rows below are for the candidates that are left.
8. **Other.** Bookkeeping between the stages: scaling candidates to frame coordinates, the
   repeat check of step 7, and merging the two passes' tags.

## 1920x1080, µs per frame

| Stage | Median | p98 | Slowest 2% |
| --- | ---: | ---: | ---: |
| 1. Half-size image | 281 | 350 | 309 |
| 2. Dark-pixel map | 402 | 591 | 594 |
| 3. Shapes | 243 | 1874 | 2165 |
| 4. Decode | 69 | 1015 | 848 |
| 5. Validate | 5 | 15 | 10 |
| 6. Refine | 134 | 601 | 202 |
| 7. Coarse: quarter-size image | 67 | 94 | 94 |
| 7. Coarse: dark-pixel map | 125 | 186 | 186 |
| 7. Coarse: shapes | 104 | 1082 | 993 |
| 7. Coarse: decode | 43 | 818 | 729 |
| 7. Coarse: validate and refine | 1 | 3 | 2 |
| 8. Other | 36 | 107 | 98 |
| **Total** | **1603** | **5913** | **6230** |

What the shape stage handles, per frame (median / slowest 2%):

| | Main pass | Coarse pass |
| --- | ---: | ---: |
| Runs of dark pixels | 4062 / 38005 | 1697 / 11702 |
| Blobs | 130 / 8740 | 63 / 1159 |
| Blobs large enough to trace | 20 / 741 | 14 / 467 |
| Candidates decoded | 14 / 183 | 8 / 158 |
| Tags kept | 2 / 2.8 | |

## 3840x2160, µs per frame

| Stage | Median | p98 | Slowest 2% |
| --- | ---: | ---: | ---: |
| 1. Half-size image | 1161 | 1441 | 1193 |
| 2. Dark-pixel map | 1373 | 2260 | 2238 |
| 3. Shapes | 471 | 7325 | 10007 |
| 4. Decode | 86 | 3876 | 3161 |
| 5. Validate | 6 | 22 | 9 |
| 6. Refine | 178 | 909 | 168 |
| 7. Coarse: quarter-size image | 294 | 354 | 305 |
| 7. Coarse: dark-pixel map | 391 | 616 | 612 |
| 7. Coarse: shapes | 188 | 4262 | 3904 |
| 7. Coarse: decode | 64 | 3271 | 2933 |
| 7. Coarse: validate and refine | 1 | 4 | 3 |
| 8. Other | 99 | 375 | 295 |
| **Total** | **4502** | **22664** | **24828** |

In the slowest 2% at 4K, the main pass traces 3405 blobs and decodes 700 candidates a
frame, and the coarse pass traces 1817 and decodes 639. A median frame traces 24 and 19.

## In plain terms

- **On a typical frame, most of the time goes on preparing the image, before any shape is
  looked at.** Steps 1 and 2 of both passes take 875 of the 1603 µs at 1080p (55%). They
  touch every pixel, whatever the picture shows. NAPA's whole median frame is about 690 µs
  on this corpus, which is less than these steps alone.
- **On the slowest frames, the time goes on shapes that are not tags.** Noise, jpeg
  artefacts and busy backgrounds make thousands of small blobs. Each one is traced and
  simplified, and the few hundred that look like four-cornered shapes are decoded and fail.
  At 1080p, shapes and decode of both passes are 4.7 of the slowest frames' 6.2 ms. At 4K
  they are 20 of 24.8 ms.
- **Finding the tags is cheap once they are candidates.** Validation and refinement of the
  real tags are a few hundred µs at most.
- **The coarse pass costs about a fifth of a median frame.** At 1080p it is 340 of the
  1603 µs. It is what finds large and blurred tags that the main pass breaks up.
