# ArUco 16h5 Webcam Cases

Repo-local regression images copied from `/home/sozo/Pictures/Webcam` and renamed to the shorthand IDs used during detector debugging.

Each case has `{id}.md` with expected result notes. Each case now has `{id}.gray.raw` for detector benchmarking. Live captures keep the original `{id}.pgm`; standalone JPGs also have derived grayscale `{id}.pgm`.

## Files

- `manifest.csv`: machine-readable index.
- `{id}.md`: expected result and source metadata.
- `{id}.pgm` / `{id}.jpg`: visual image.
- `{id}.gray.raw`: raw 8-bit grayscale detector input.
- `reference.csv`: every tag in every still, reviewed by eye, with its id and corners in
  image pixels (corner order as the detector reports it). `corner_off_frame` marks tags cut by
  the frame edge (their off-frame corners are extrapolated), `corners_poor` tags whose corners
  are only approximate, and `notes` the review remarks. 1392 tags over the 78 stills.
- `false_positives.csv`: detections reviewed as not being tags, with the reason.

To score a detector, match a detection to a reference tag of the same still when the ids agree
and the centres lie within 0.35 of the tag's mean side; a detection with no reference tag near
it is a false positive unless it is listed in neither file (then it needs review).

## Standalone JPG captures

| ID | Expected | Resolution | Image | Gray PGM | Raw |
| --- | --- | --- | --- | --- | --- |
| `j1` | 32 tags expected. | `1280x960` | `j1.jpg` | `j1.pgm` | `j1.gray.raw` |
| `j2` | 30 tags expected. | `1280x960` | `j2.jpg` | `j2.pgm` | `j2.gray.raw` |
| `j3` | 30 tags expected. This image has been contentious; do not overfit the detector solely around this case. | `1280x960` | `j3.jpg` | `j3.pgm` | `j3.gray.raw` |
| `j4` | 30 tags expected. | `1280x960` | `j4.jpg` | `j4.pgm` | `j4.gray.raw` |
| `j5` | 30 tags expected. | `1280x960` | `j5.jpg` | `j5.pgm` | `j5.gray.raw` |

## First 640x480 live batch

| ID | Expected | Resolution | Image | Gray PGM | Raw |
| --- | --- | --- | --- | --- | --- |
| `c1` | 13 or 14 tags expected. | `640x480` | `c1.pgm` | `c1.pgm` | `c1.gray.raw` |
| `c2` | 9 tags expected. | `640x480` | `c2.pgm` | `c2.pgm` | `c2.gray.raw` |
| `c3` | 30 tags expected. | `640x480` | `c3.pgm` | `c3.pgm` | `c3.gray.raw` |
| `c4` | 30 tags expected. | `640x480` | `c4.pgm` | `c4.pgm` | `c4.gray.raw` |
| `c5` | Not many expected; source is too blurry, do not stress this case heavily. | `640x480` | `c5.pgm` | `c5.pgm` | `c5.gray.raw` |
| `c6` | 30 tags expected. | `640x480` | `c6.pgm` | `c6.pgm` | `c6.gray.raw` |
| `c7` | 30 tags expected. | `640x480` | `c7.pgm` | `c7.pgm` | `c7.gray.raw` |
| `c8` | 30 tags expected. | `640x480` | `c8.pgm` | `c8.pgm` | `c8.gray.raw` |
| `c9` | Around 30 expected; image is somewhat blurry and decoding may reasonably fail for some. | `640x480` | `c9.pgm` | `c9.pgm` | `c9.gray.raw` |

## 25-image 640x480 live batch

| ID | Expected | Resolution | Image | Gray PGM | Raw |
| --- | --- | --- | --- | --- | --- |
| `n1` | 30 tags expected. | `640x480` | `n1.pgm` | `n1.pgm` | `n1.gray.raw` |
| `n2` | 9 tags expected. | `640x480` | `n2.pgm` | `n2.pgm` | `n2.gray.raw` |
| `n3` | 9 tags expected. | `640x480` | `n3.pgm` | `n3.pgm` | `n3.gray.raw` |
| `n4` | 9 tags expected. | `640x480` | `n4.pgm` | `n4.pgm` | `n4.gray.raw` |
| `n5` | 9 tags expected. | `640x480` | `n5.pgm` | `n5.pgm` | `n5.gray.raw` |
| `n6` | 9 tags expected. | `640x480` | `n6.pgm` | `n6.pgm` | `n6.gray.raw` |
| `n7` | 9 tags expected. | `640x480` | `n7.pgm` | `n7.pgm` | `n7.gray.raw` |
| `n8` | 7 to 9 tags expected; two tags are very close to the image edge. | `640x480` | `n8.pgm` | `n8.pgm` | `n8.gray.raw` |
| `n9` | 6 to 9 tags expected; three tags are very close to the image edge. | `640x480` | `n9.pgm` | `n9.pgm` | `n9.gray.raw` |
| `n10` | At least 3 tags expected; the other 6 tags are blurry but may be reasonable. | `640x480` | `n10.pgm` | `n10.pgm` | `n10.gray.raw` |
| `n11` | 9 tags expected. | `640x480` | `n11.pgm` | `n11.pgm` | `n11.gray.raw` |
| `n12` | At least 3 tags expected; the other 6 tags are blurry but may be reasonable. | `640x480` | `n12.pgm` | `n12.pgm` | `n12.gray.raw` |
| `n13` | 4 tags expected. | `640x480` | `n13.pgm` | `n13.pgm` | `n13.gray.raw` |
| `n14` | 4 tags expected. | `640x480` | `n14.pgm` | `n14.pgm` | `n14.gray.raw` |
| `n15` | 4 tags expected. | `640x480` | `n15.pgm` | `n15.pgm` | `n15.gray.raw` |
| `n16` | 2 tags expected. | `640x480` | `n16.pgm` | `n16.pgm` | `n16.gray.raw` |
| `n17` | 2 tags expected. | `640x480` | `n17.pgm` | `n17.pgm` | `n17.gray.raw` |
| `n18` | 2 tags expected. | `640x480` | `n18.pgm` | `n18.pgm` | `n18.gray.raw` |
| `n19` | 1 tag expected. | `640x480` | `n19.pgm` | `n19.pgm` | `n19.gray.raw` |
| `n20` | 1 tag expected. | `640x480` | `n20.pgm` | `n20.pgm` | `n20.gray.raw` |
| `n21` | 20 tags expected. | `640x480` | `n21.pgm` | `n21.pgm` | `n21.gray.raw` |
| `n22` | At least 6 tags expected; the other 3 are a bit blurry. | `640x480` | `n22.pgm` | `n22.pgm` | `n22.gray.raw` |
| `n23` | 4 tags expected. | `640x480` | `n23.pgm` | `n23.pgm` | `n23.gray.raw` |
| `n24` | 2 tags expected. | `640x480` | `n24.pgm` | `n24.pgm` | `n24.gray.raw` |
| `n25` | 1 tag expected. | `640x480` | `n25.pgm` | `n25.pgm` | `n25.gray.raw` |

## 8-image 640x480 live batch

| ID | Expected | Resolution | Image | Gray PGM | Raw |
| --- | --- | --- | --- | --- | --- |
| `m1` | 29 tags expected. If id 29 is found here it is considered wrong because one of its corners is cut off. | `640x480` | `m1.pgm` | `m1.pgm` | `m1.gray.raw` |
| `m2` | 29 tags expected. If id 29 is found here it is considered wrong because one of its corners is cut off. | `640x480` | `m2.pgm` | `m2.pgm` | `m2.gray.raw` |
| `m3` | 29 tags expected. If id 29 is found here it is considered wrong because one of its corners is cut off. | `640x480` | `m3.pgm` | `m3.pgm` | `m3.gray.raw` |
| `m4` | 29 tags expected. If id 29 is found here it is considered wrong because one of its corners is cut off. | `640x480` | `m4.pgm` | `m4.pgm` | `m4.gray.raw` |
| `m5` | 29 tags expected. If id 29 is found here it is considered wrong because one of its corners is cut off. | `640x480` | `m5.pgm` | `m5.pgm` | `m5.gray.raw` |
| `m6` | 30 tags expected. | `640x480` | `m6.pgm` | `m6.pgm` | `m6.gray.raw` |
| `m7` | 30 tags expected. | `640x480` | `m7.pgm` | `m7.pgm` | `m7.gray.raw` |
| `m8` | 30 tags expected. | `640x480` | `m8.pgm` | `m8.pgm` | `m8.gray.raw` |

## Unlabeled 1280x720 live batch

| ID | Expected | Resolution | Image | Gray PGM | Raw |
| --- | --- | --- | --- | --- | --- |
| `g5-cap001` | Expected count not provided in the conversation. Keep in the suite as an unscored regression image until labeled. | `1280x720` | `g5-cap001.pgm` | `g5-cap001.pgm` | `g5-cap001.gray.raw` |
| `g5-cap002` | Expected count not provided in the conversation. Keep in the suite as an unscored regression image until labeled. | `1280x720` | `g5-cap002.pgm` | `g5-cap002.pgm` | `g5-cap002.gray.raw` |
| `g5-cap003` | Expected count not provided in the conversation. Keep in the suite as an unscored regression image until labeled. | `1280x720` | `g5-cap003.pgm` | `g5-cap003.pgm` | `g5-cap003.gray.raw` |
| `g5-cap004` | Expected count not provided in the conversation. Keep in the suite as an unscored regression image until labeled. | `1280x720` | `g5-cap004.pgm` | `g5-cap004.pgm` | `g5-cap004.gray.raw` |
| `g5-cap005` | Expected count not provided in the conversation. Keep in the suite as an unscored regression image until labeled. | `1280x720` | `g5-cap005.pgm` | `g5-cap005.pgm` | `g5-cap005.gray.raw` |
| `g5-cap006` | Expected count not provided in the conversation. Keep in the suite as an unscored regression image until labeled. | `1280x720` | `g5-cap006.pgm` | `g5-cap006.pgm` | `g5-cap006.gray.raw` |
| `g5-cap007` | Expected count not provided in the conversation. Keep in the suite as an unscored regression image until labeled. | `1280x720` | `g5-cap007.pgm` | `g5-cap007.pgm` | `g5-cap007.gray.raw` |
| `g5-cap008` | Expected count not provided in the conversation. Keep in the suite as an unscored regression image until labeled. | `1280x720` | `g5-cap008.pgm` | `g5-cap008.pgm` | `g5-cap008.gray.raw` |
| `g5-cap009` | Expected count not provided in the conversation. Keep in the suite as an unscored regression image until labeled. | `1280x720` | `g5-cap009.pgm` | `g5-cap009.pgm` | `g5-cap009.gray.raw` |

## Latest 1280x720 live batch

| ID | Expected | Resolution | Image | Gray PGM | Raw |
| --- | --- | --- | --- | --- | --- |
| `cap001` | 30 tags expected. | `1280x720` | `cap001.pgm` | `cap001.pgm` | `cap001.gray.raw` |
| `cap002` | 30 tags expected. | `1280x720` | `cap002.pgm` | `cap002.pgm` | `cap002.gray.raw` |
| `cap003` | 12 to 14 tags expected. | `1280x720` | `cap003.pgm` | `cap003.pgm` | `cap003.gray.raw` |
| `cap004` | 14 to 18 tags expected. | `1280x720` | `cap004.pgm` | `cap004.pgm` | `cap004.gray.raw` |
| `cap005` | 4 tags expected. | `1280x720` | `cap005.pgm` | `cap005.pgm` | `cap005.gray.raw` |
| `cap006` | 4 tags expected. | `1280x720` | `cap006.pgm` | `cap006.pgm` | `cap006.gray.raw` |
| `cap007` | 10 tags expected. | `1280x720` | `cap007.pgm` | `cap007.pgm` | `cap007.gray.raw` |
| `cap008` | 20 tags expected. | `1280x720` | `cap008.pgm` | `cap008.pgm` | `cap008.gray.raw` |
| `cap009` | 25 tags expected. | `1280x720` | `cap009.pgm` | `cap009.pgm` | `cap009.gray.raw` |
| `cap010` | 30 tags expected. | `1280x720` | `cap010.pgm` | `cap010.pgm` | `cap010.gray.raw` |
| `cap011` | 30 tags expected. | `1280x720` | `cap011.pgm` | `cap011.pgm` | `cap011.gray.raw` |
| `cap012` | 30 tags expected. | `1280x720` | `cap012.pgm` | `cap012.pgm` | `cap012.gray.raw` |
| `cap013` | 9 to 14 tags expected. | `1280x720` | `cap013.pgm` | `cap013.pgm` | `cap013.gray.raw` |
| `cap014` | 10 to 14 tags expected. | `1280x720` | `cap014.pgm` | `cap014.pgm` | `cap014.gray.raw` |
| `cap015` | 10 to 14 tags expected. | `1280x720` | `cap015.pgm` | `cap015.pgm` | `cap015.gray.raw` |
| `cap016` | 12 to 14 tags expected. | `1280x720` | `cap016.pgm` | `cap016.pgm` | `cap016.gray.raw` |
| `cap017` | 2 tags expected. | `1280x720` | `cap017.pgm` | `cap017.pgm` | `cap017.gray.raw` |
| `cap018` | 6 tags expected. | `1280x720` | `cap018.pgm` | `cap018.pgm` | `cap018.gray.raw` |
| `cap019` | 6 tags expected. | `1280x720` | `cap019.pgm` | `cap019.pgm` | `cap019.gray.raw` |
| `cap020` | 14 tags expected. | `1280x720` | `cap020.pgm` | `cap020.pgm` | `cap020.gray.raw` |
| `cap021` | 29 tags expected. | `1280x720` | `cap021.pgm` | `cap021.pgm` | `cap021.gray.raw` |
| `cap022` | 18 to 19 tags expected. | `1280x720` | `cap022.pgm` | `cap022.pgm` | `cap022.gray.raw` |
