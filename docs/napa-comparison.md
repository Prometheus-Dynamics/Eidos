# Eidos against NAPA: tag detection head to head

This compares Eidos's AprilTag 36h11 detector with NAPA (github.com/zwatx/NAPA, GPLv3, a C
core with a Python package), upstream AprilTag 3.4.5 and OpenCV ArUco. It covers:

- speed on one Cortex-A76 core of a CM5;
- tags found, worst-corner error, wrong IDs and false positives on NAPA's own rendered corpus;
- agreement with the labels of a public real-image set;
- sightings on a 2042-frame recording.

For a plain-language account of what Eidos's full search does stage by stage, with each
stage's CM5 time at 1920x1080 and 3840x2160, see [The full search, stage by
stage](full-search-stages.md).

Every number is from the harness in `benches/napa-compare/`, which contains no NAPA code: it
clones NAPA at a pinned revision and compiles its C core next to our runner. Raw files are
under `/mnt/ssd-samsung/napa-bench/results` (named per section below).

Reproduce (host side; the environment each step needs is in the script's header):

```sh
VIDEO=.../recording_7d7ca24f_1280x800_gray.raw PINCPU=.../pincpu STOP_SERVICES=<vision unit> \
APRILTAG_SRC=... APRILTAG_A76=... OPENCV_X86=... OPENCV_A76=... ZIG_A76_LINK=... \
CARGO_TARGET_DIR=... benches/napa-compare/run.sh WORK_DIR
```

## Summary

Every number in this section is from one run on 2026-11-07:
- **Eidos:** dev b0c54991, the aarch64 build `graph,neon,simd` with `target-cpu=cortex-a76`.
- **The other detectors:** the same NAPA, AprilTag and OpenCV binaries as the dev.931 run
  (section "Builds").
- **Board:** Raze #2 (CM5, 2.4 GHz), board image 2026.2.0-dev.993+e1097ec7, one Cortex-A76
  core (CPU 3).
- **Procedure:** each group ran in short slots under the board lock with the vision service
  stopped, all in one session on that image.
- **Accuracy:** from desktop dumps of the same sha. The board's detection counts match them
  on every group.

Earlier summaries were from Raze #1 (dev.931 and dev.934), so their timing is not directly
comparable with these: the boards and images differ. Rounds, "Full rerun 2026-11-07", lists
what moved.

| Detector | Recording 1280x800 p50 / p99 ms | Sightings | Consensus found | Corpus 1920x1080 p50 / p99 ms | Live path (ISP companion) p50 / p99 ms: box2 companion (the PiSP level: same recall) | Corpus found | Worst corner median / p95 px | All found from |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Eidos tracked (shipping default) | 0.548 / 1.026 | 3684.5 (3670-3703) | 95.28% | n/a (stills) | recording 0.451 / 0.934 | n/a | n/a | n/a |
| Eidos full | 1.212 / 1.474 | 3626 | 94.43% | 1.693 / 6.311 | 1920x1080 1.339 / 5.806 | 99.44% | 0.019 / 0.067 | 20 px |
| NAPA | 0.612 / 0.825 | 3629 | 91.77% | 0.691 / 4.634 | n/a | 99.84% | 0.020 / 0.092 | 22 px |
| NAPA m16 | 3.116 / 4.453 | 4119 | 98.84% | 2.487 / 14.377 | n/a | 99.96% | 0.020 / 0.092 | 12 px |
| AprilTag c300 | 19.10 / 22.80 | 665 | 17.55% | 65.94 / 104.1 | n/a | 86.49% | 0.044 / 0.314 | 80 px |
| AprilTag d2 | 27.02 / 32.46 | 2821 | 74.32% | 91.57 / 141.1 | n/a | 99.67% | 0.043 / 0.305 | 24 px |
| AprilTag d1 | 83.25 / 99.08 | 3126 | 82.40% | 365.6 / 556.9 | n/a | 99.93% | 0.042 / 0.247 | 14 px |
| OpenCV | 46.11 / 72.68 | 3152 | 83.14% | 66.55 / 507.5 | n/a | 99.35% | 0.289 / 0.739 | never |

How the columns are made:
- **Recording and corpus timing:** round r1 of `board.sh`, 1000 corpus frames, all 2042
  recording frames. The recording ran two rounds in alternating order, with identical dumps.
- **Sightings and consensus:** from the desktop dumps.
  - Eidos tracked is the median of its 12 sweep starts, with the worst and best in brackets.
  - The consensus has 3789 tags, against 3754 in the dev.931 run, because Eidos now reports
    35 more tags that another family confirms.
  - So NAPA's, AprilTag's and OpenCV's shares are lower than in the dev.931 table, although
    their dumps are byte for byte the same.
- **Corpus found and corners:** the three main sizes pooled (5521 tags), with the range sweep
  at 640x480.
- **Wrong IDs and false positives:** Eidos has 0 wrong IDs and 1 false positive (the decoy
  that almost every detector reports). The dev.931 run had 2 false positives.

The live-path column is Eidos on the live camera path. There the camera ISP supplies the
half-size level as a companion of the frame, the Daedalus nodes take it when the frame
carries one, and the level costs no CPU. The column uses a prebuilt box2 companion, attached
before the timer. It measures timing only, and the detections are byte-identical to the CPU
level. A tagged recording with the PiSP's own level ("Live path, round 1" in Rounds) gives
the same recall and corners as box2, so the column stands for the PiSP path.

It was measured in this session with `tag_compare_bench --companion on|off`, 3 alternating
rounds, as the median of the rounds. Against the CPU level in the same slot:

| Measure | CPU level | Box2 companion | Difference |
| --- | ---: | ---: | ---: |
| Recording tracked, all 2042 frames, p50 / p99 | 0.549 / 1.042 | 0.451 / 0.934 | -18% / -10% |
| Corpus 1920x1080, all 1000 frames, full, p50 / p99 | 1.626 / 6.135 | 1.339 / 5.806 | -18% / -5% |

The companion here was built just before the timer, so it is still in cache. On the camera
the frame and the PiSP level arrive from DRAM. On that tagged PiSP recording, with the caches
flushed before each frame, the tracked detector takes 0.690 / 0.986 ms p50 / p99 on the PiSP
level, 0.12 ms more p50 than the same frames in cache, and 0.31 ms less than building the
level on the CPU from the same cold frame (1.003 / 1.460). The other detectors take no level
input, hence n/a.

The dev.934 measurement used the corpus's first 300 frames. This one uses all 1000, like the
corpus column. A PiSP level arrives from DRAM, not from cache: on Raze #1 Styx measured its
first read at about 34-44 µs a frame more than a level the CPU has just built.

In plain terms:

- **On stills, NAPA is still faster than Eidos.**
  - Per frame, Eidos full search takes a median 2.51x NAPA's time at 1920x1080, and Eidos
    is faster on 24 frames in 1000.
  - At 4K, it is 2.66x.
- **On the corpus, the two now find about as many tags.**
  - Eidos finds 99.44% of the corpus's tags, against NAPA's 99.84% (96.16% on dev.931).
  - Steep angles went from 118 to 299 of 317.
  - Eidos's remaining misses: steep-angle 18, underexposed 8, motion-blur 3, low-contrast 2.
- **On the corpus, Eidos's corners are now tighter than NAPA's.**
  - The worst-corner median is 0.019 px against NAPA's 0.020, and the p95 0.067 against
    0.092. On dev.931 they were 0.030 and 0.335.
  - Eidos's largest error is still the 16.3 px steep-angle corner (NAPA 3.4 px).
  - Eidos finds every size from 20 px, NAPA from 22.
- **On the recording, Eidos's shipping tracked path has the fastest median frame here.**
  - Per frame, it takes 0.91x NAPA's time and is faster on 1245 of 2042 frames.
  - NAPA's p99 is lower: 0.83 against 1.03 ms.
  - Eidos tracked has more sightings (a median of 3684.5 against 3629) and a higher
    consensus share (95.3% against 91.8%).
  - Eidos's full search per frame is 1.97x NAPA's.
- **NAPA m16 finds the most** (4119 sightings, 98.8% of consensus tags), at 5.1x NAPA's
  default time per frame.
- **Every AprilTag and OpenCV configuration is 30x or more slower than NAPA** on the
  recording's median frame.

### 4K (3840x2160)

The same run: Raze #2, image dev.993+e1097ec7, Eidos dev b0c54991, one A76 core (CPU 3).
- **Corpus:** one round, the whole 1000 frames in one file.
- **Sequence:** two rounds in alternating order, with identical dumps, the tracked path
  continuous over all 600 frames.
- **Accuracy:** from desktop dumps, which have the board's detection counts. Section "4K"
  has the inputs. Its detailed tables are from the earlier Raze #1 pass.

| Detector | Corpus p50 / p99 ms | Corpus found | Wrong IDs, false pos. | Worst corner median / p95 px | All found from | Sequence p50 / p99 ms | Sequence found | Sequence wrong IDs, false pos. |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Eidos tracked | n/a (stills) | n/a | n/a | n/a | n/a | 2.566 / 5.414 | 77.44% (2111/2726) | 0, 0 |
| Eidos full | 4.926 / 25.712 | 98.30% (1855/1887) | 0, 0 | 0.0167 / 0.0604 | 40 px | 5.622 / 7.607 | 82.10% (2238/2726) | 0, 0 |
| NAPA | 1.893 / 18.603 | 100.00% (1887/1887) | 0, 0 | 0.0187 / 0.1822 | 22 px | 2.604 / 3.424 | 83.93% (2288/2726) | 0, 0 |
| NAPA m16 | 8.998 / 66.110 | 99.89% (1885/1887) | 0, 0 | 0.0183 / 0.1799 | 12 px | 14.378 / 17.197 | 84.19% (2295/2726) | 0, 0 |

What the columns are:
- **Corpus:** NAPA's renderer at 3840x2160 with NAPA's own seed scheme: 1000 new frames, not
  upscaled.
- **All found from:** the range sweep, rendered at 3840x2160.
- **Sequence:** Eidos's synthetic room, rendered at 4K with motion and ground truth (600
  frames). Its found counts are tags in full view.

In plain terms:
- **Speed on the corpus.** At 4K, NAPA's median frame is 2.66x faster than Eidos's full search
  per frame, and Eidos is faster on 29 frames of 1000.
- **Corners.** Eidos's corners are the tightest: 0.0167 / 0.0604 px against NAPA's
  0.0187 / 0.1822.
- **Small tags.** Eidos misses 32 of 1887 tags and sees no tag under 36 px. Its validation
  gate scales with the frame (section "4K").
- **The sequence.**
  - The tracked path's median frame is 0.99x NAPA's (2.57 against 2.60 ms), with 5% fewer
    tags found. Its p99 is 1.58x NAPA's.
  - Corners on the sequence (fisheye, so they measure the lens more than the detector):
    Eidos tracked 0.311 / 1.588 px, full 0.321 / 1.940, NAPA 0.394 / 2.523.
- **locus-tag-bench.** On its public 4K renders (section "locus-tag-bench at 3840x2160"),
  every detector finds all 50 tags. Eidos's median frame is 2.33x NAPA's, on Raze #2 at
  dev.936.

### Earlier summary: dev.931 and dev.934 on Raze #1

Kept for the record; the tables above replace it.

The dev.931 Summary (Raze #1, image 2026.2.0-dev.931+3fde4b97, Styx 9d5a3bf):

| Detector | Recording 1280x800 p50 / p99 ms | Sightings | Consensus found | Corpus 1920x1080 p50 / p99 ms | Corpus found | Worst corner median / p95 px | All found from |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Eidos tracked (shipping default) | 0.605 / 1.150 | 3615 (3590-3651) | 94.38% | n/a (stills) | n/a | n/a | n/a |
| Eidos full | 1.253 / 1.947 | 3573 | 94.01% | 1.747 / 6.213 | 96.16% | 0.030 / 0.335 | 24 px |
| NAPA | 0.671 / 1.020 | 3629 | 92.19% | 0.728 / 4.310 | 99.84% | 0.020 / 0.092 | 22 px |
| NAPA m16 | 3.310 / 5.089 | 4119 | 98.91% | 2.676 / 14.598 | 99.96% | 0.020 / 0.092 | 12 px |
| AprilTag c300 | 18.97 / 23.83 | 665 | 17.71% | 68.05 / 106.7 | 86.49% | 0.044 / 0.314 | 80 px |
| AprilTag d2 | 27.42 / 33.11 | 2821 | 75.01% | 92.77 / 141.8 | 99.67% | 0.043 / 0.305 | 24 px |
| AprilTag d1 | 85.64 / 101.2 | 3126 | 83.08% | 376.5 / 565.6 | 99.93% | 0.042 / 0.247 | 14 px |
| OpenCV | 46.74 / 73.68 | 3152 | 83.94% | 69.74 / 511.5 | 99.35% | 0.289 / 0.739 | never |

The live-path A/B, on dev 02d9095f, board image dev.934, CPU 3, in one session under the
board lock, 6 alternating rounds:

| Measure | CPU level | Box2 companion | Per-round difference |
| --- | ---: | ---: | --- |
| Recording tracked, all frames p50 / p99 | 0.598 / 1.138 | 0.445 / 0.952 | p50 -0.193 -0.148 -0.147 -0.144 -0.140 -0.141 |
| Recording tracked, 304 full-search frames p50 / p99 | 0.918 / 1.370 | 0.764 / 1.110 | p50 -0.194 -0.145 -0.146 -0.142 -0.151 -0.146 |
| Corpus 1920x1080, first 300 frames, full p50 / p99 | 1.263 / 5.411 | 0.937 / 5.082 | p50 -0.360 -0.262 -0.335 -0.305 -0.377 -0.319 |

After the Styx pin of 23dc6803 (Styx a8fa1b4, box2 prefetch), the CPU-level path was
re-timed against its parent on dev.934, in 6 alternating rounds, with unchanged detections:
- recording tracked: all frames p50 / p99 0.554 / 1.054 ms, the 304 full-search frames
  0.874 / 1.207;
- first 300 corpus 1920x1080 frames, full: p50 / p99 1.259 / 5.295.

The 4K summary of the Raze #1 pass (image dev.934+599c63cd, Eidos dev 2a619403):

| Detector | Corpus p50 / p99 ms | Corpus found | Worst corner median / p95 px | Sequence p50 / p99 ms | Sequence found |
| --- | ---: | ---: | ---: | ---: | ---: |
| Eidos tracked | n/a | n/a | n/a | 2.528 / 5.551 | 77.44% (2111/2726) |
| Eidos full | 4.756 / 25.970 | 98.30% (1855/1887) | 0.0195 / 0.0659 | 5.644 / 8.150 | 82.10% (2238/2726) |
| NAPA | 2.003 / 19.401 | 100.00% (1887/1887) | 0.0187 / 0.1822 | 2.774 / 4.142 | 83.93% (2288/2726) |
| NAPA m16 | 9.854 / 67.270 | 99.89% (1885/1887) | 0.0183 / 0.1799 | 14.902 / 19.719 | 84.19% (2295/2726) |

## Detectors

| Name | What runs |
| --- | --- |
| Eidos full | `TrackedGroupConfig { dictionary: AprilTag36h11, ..default() }.detector()` (the stream node's default), `apply_still_into`: a full search of every frame. |
| Eidos search | the same detector, `reset` then `apply_into` each frame (video only). |
| Eidos tracked | the same detector, `apply_into` on consecutive frames: the shipping stream path (video only). |
| NAPA | `napa_detect` with the Python package's defaults: `min_tag_px` 32, the layout's recommended Hamming (3), `min_contrast` 20, `min_border_cells` 22, `sharpening_x100` 25, 64 outputs (never saturated). | | n/a
| NAPA m16 | the same with `min_tag_px` 16. | | n/a
| AprilTag c300 | AprilTag 3.4.5, decimate 2, quad thresholds min cluster 300 px and critical angle 45° (the configuration a widely shipped wrapper uses by default and NAPA's README compares against), one thread. | | n/a
| AprilTag d2, d1 | AprilTag 3.4.5 with upstream defaults, decimate 2 and 1, one thread. |
| OpenCV | OpenCV 5.0.0 ArUco, `DICT_APRILTAG_36h11`, default parameters, `CORNER_REFINE_SUBPIX`, one thread. | | n/a

Eidos's time includes building the level it detects on (`with_box_pyramid_in(1, 1)`).

Builds (`benches/napa-compare/build.sh`):

- **NAPA** de613adcd5a047e0f9345b7cfebcfd879cac8d98. Its own flags: `-O3 -std=c99
  -fvisibility=hidden -fno-wrapv`. SIMD is NAPA's default: SSE2 plus runtime SSSE3 on
  x86-64, NEON on aarch64.
- **AprilTag** 3.4.5 (94be783). CMake Release, `-O3`.
- **OpenCV** 5.0.0 (40738fb1). Static, one thread pool; on aarch64 with KleidiCV and carotene.
- **Eidos** from this commit's parent dev:
  - aarch64: `--features graph,neon,simd`, `-C target-cpu=cortex-a76`.
  - x86: `graph,simd,x86`.
- **Compilers:** aarch64 builds use zig 0.15.2 (`aarch64-linux-musl`, `-mcpu=cortex_a76`).
  x86 builds use gcc 16.2.1 and rustc 1.99.0.

The C core of NAPA is timed directly. The Python wrapper could not be timed on the CM5 (no
Python there, see "Not measured").

## Method

- **Detector set.** Routine runs are Eidos against NAPA, with NAPA m16 as the optional
  second NAPA row. This is the default of `run.sh`, `accuracy_x86.sh` and the gates;
  `board.sh` takes the list it is given. AprilTag and OpenCV are references for one final
  check, once Eidos beats NAPA:
  - set `NAPA_COMPARE_REFS=1` to add them;
  - `run_group.sh` refuses `at_*` and `ocv_*` without it;
  - `build.sh` builds their runners only with it, and the runners stay in `runners/`.

  Their rows in the tables above are from runs with the flag set (dev.931, and the
  2026-11-07 rerun).
- **Same input for all.** Every runner reads the same 8-bit grey raw file (frames back to
  back). It mmaps or reads one frame and times only the detect call. Loading, the first
  (warm-up) call and output writing are outside the clock.
- **Timing (CM5 only).**
  - Raze #1 (CM5, Cortex-A76 at 2.4 GHz, performance governor); the 2026-11-07 Summary is
    Raze #2, the same CM5 module type.
  - One core: CPU 3, pinned with `pincpu`.
  - Each detector runs under `flock /run/lock/raze-gpu.lock`.
  - The board's vision service is stopped for each group (under a trap that restarts it).
  - Clock 2.4 GHz in every run, 35-39 °C, load average 0.6-1.9 (the runner itself counts
    as 1). Clock, temperature and load are logged per run in
    `env_*.txt`.
  - p50/p99 interpolate at (n-1)q.
  - Video ran two rounds in alternating detector order. The dumps of the two rounds are
    identical.
- **Desktop.** Accuracy also ran on the desktop (Ryzen 9 5900XT). Its dumps match the
  board's: see "Board and desktop agree". No timing number below comes from the desktop.
- **Corners.**
  - Every output is converted to pixel-centre coordinates. NAPA, OpenCV and Eidos already
    report them; AprilTag reports pixel-corner coordinates and is shifted by -0.5 px.
  - Corner order is matched as the best of the 8 rotations and reflections.
  - The error is the worst of the four corners' Euclidean distances to the truth.
- **Matching.**
  - *Found:* a detection with the truth tag's id whose centre is within one tag side of
    the truth centre.
  - *Wrong ID:* a detection whose centre is within half a side of a truth tag with another
    id.
  - *False positive:* any other detection.
- **Range.**
  - 18 tag sizes, 50 frames each, at 640x480.
  - "All found from" is the smallest nominal side from which every larger size is also
    found 50 of 50.
- **Video.**
  - No truth exists, so a tag (frame, id) counts as present when at least two detector
    families report it.
  - The families are Eidos, NAPA, AprilTag and OpenCV.
  - "Consensus found" is the share of those a detector reports.
  - "Sightings no other family has" counts detections that no other family confirms. They
    are real tags or false positives. Twelve sampled from NAPA m16 and twelve from Eidos
    tracked were all real tags on inspection.
  - *Eidos tracked is quoted as a median.* Its full-resolution band sweep (12 overlapping
    bands at 800 rows, one per light tracked frame) finds an entering tag when it reaches
    the tag's band, so the band it starts on alone moves the recording's sightings by about
    60 (Rounds, quad pyramid round 4). The recording is therefore run from every start
    (`tag_compare_bench --fine-start B`, `eidos_tracked_pB` in `run_group.sh`), and its
    sightings and consensus share are the median of the 12 runs, with the worst and best in
    brackets. Every start's dump takes part in the consensus, so it has 3759 tags instead of
    3754. The other detectors' shares below were scored against the 3754 tags of the board
    run, and the start-0 run is still the timed one.

## Inputs

- **NAPA corpus.**
  - Rendered locally with NAPA's own renderer (`benchmarks/performance_matrix.py`,
    `render_frame`, seed 2468), through `export_napa_corpus.py`: NAPA's link to a rendered
    copy is not in its README.
  - 20 scenarios x 50 frames at 640x480, 1280x720 and 1920x1080 (3000 frames, 5521 tags),
    plus the 640x480 range sweep.
  - Truth: the rendered black squares' corners in OpenCV order, pixel-centre coordinates.
  - The harness reproduces NAPA's own script exactly. The script ran unmodified on the
    desktop (`results/napa-own-x86/`) and gave NAPA 5512/5521 found, 1 false positive, and
    a worst-corner median of 0.0205 px. The harness's runner and scorer give the same.
- **Real images.**
  - `wt200999/apriltag-dataset` at 527979f5, 9535 images, through `prep_real.py`.
  - Each image is converted to grey (`cvtColor` BGR2GRAY) and fitted into the target size
    with its aspect kept: INTER_AREA when shrinking, INTER_LINEAR when enlarging. It is
    centred, and the border padded with grey 128.
  - Labels are mapped with `(p + 0.5) s - 0.5 + offset`.
  - `real-sub-*` is every 10th image (954), for board timing.
  - **The labels are not ground truth.** Every detector's corners sit off the labels by the
    same amount: -0.28 px at 640x480, -0.50 at 1280x720, -0.73 at 1920x1080. The offset
    grows with the scale, which fits labels half a source pixel off our convention. The
    labels also miss tags.
  - So this set gives label recall and "not in labels" counts, not accuracy.
- **Recording.**
  - 7d7ca24f: 2042 frames at 1280x800, grey, sha256 116c24de….
  - Only at its own size, since resizing a video would change the motion blur the
    detectors see.

## CM5 timing (one A76 core, dev.931)

From the dev.931 run on Raze #1, before the 2026-11-07 rerun: the Summary has that run's
numbers for the recording and the 1920x1080 corpus.

Raw: `/mnt/ssd-samsung/napa-bench/results/cm5/<group>/` (`*_r1_ms.csv`, `*_dets.jsonl`,
`env_*.txt`), scored in `results/cm5.json`, tables in `results/tables.md`.

NAPA's corpus, 1000 frames per size, p50 / p99 / max ms:

| Detector | 640x480 | 1280x720 | 1920x1080 |
| --- | ---: | ---: | ---: |
| Eidos, full search (single image) | 0.462 / 1.056 / 1.571 | 0.951 / 2.965 / 3.910 | 1.747 / 6.213 / 8.616 |
| NAPA, defaults (min_tag_px 32) | 0.237 / 0.620 / 0.747 | 0.383 / 1.752 / 2.498 | 0.728 / 4.310 / 5.289 |
| NAPA, min_tag_px 16 | 0.591 / 2.050 / 2.834 | 1.273 / 6.637 / 9.779 | 2.676 / 14.598 / 23.575 |
| AprilTag 3.4.5, d2, cluster 300 px, 45° | 8.520 / 13.972 / 15.539 | 27.475 / 43.646 / 49.727 | 68.049 / 106.717 / 116.193 |
| AprilTag 3.4.5, decimate 2 | 12.092 / 19.780 / 21.259 | 39.057 / 61.559 / 66.101 | 92.766 / 141.768 / 153.164 |
| AprilTag 3.4.5, decimate 1 | 47.139 / 76.300 / 82.270 | 156.510 / 242.708 / 252.016 | 376.530 / 565.614 / 576.588 |
| OpenCV 5.0.0 ArUco, subpixel | 25.067 / 345.617 / 557.678 | 40.723 / 471.740 / 650.401 | 69.738 / 511.459 / 683.789 |

Per-frame time ratios to NAPA (median over frames of detector ms / NAPA ms; the minimum in brackets):

| Detector | 640x480 | 1280x720 | 1920x1080 | Recording 1280x800 |
| --- | ---: | ---: | ---: | ---: |
| Eidos full | 2.09 (0.71) | 2.53 (0.62) | 2.47 (0.63) | 1.88 |
| Eidos search | n/a | n/a | n/a | 1.37 |
| Eidos tracked | n/a | n/a | n/a | 0.89 |
| NAPA m16 | n/a | n/a | n/a | 4.94 | | n/a
| AprilTag c300 | 29.4 (6.5) | 51.4 (5.7) | 83.2 (7.0) | 28.1 | | n/a
| AprilTag d2 | 42.4 (6.9) | 71.8 (7.6) | 108.9 (7.8) | 40.6 | | n/a
| AprilTag d1 | 164.8 (18.9) | 308.0 (21.8) | 456.9 (25.4) | 126.1 | | n/a
| OpenCV | 101.8 (16.4) | 85.4 (16.2) | 79.1 (14.0) | 69.1 | | n/a

Median frame time of the frames with no tag, ms:

| Size | Scene | NAPA | NAPA m16 | Eidos full |
| --- | --- | ---: | ---: | ---: |
| 640x480 | empty (uniform) | 0.026 | 0.111 | 0.133 |
| 640x480 | clutter only | 0.204 | 0.778 | 0.518 |
| 1280x720 | empty | 0.077 | 0.359 | 0.392 |
| 1280x720 | clutter only | 0.504 | 2.259 | 1.600 |
| 1920x1080 | empty | 0.234 | 1.093 | 0.915 |
| 1920x1080 | clutter only | 0.586 | 2.818 | 1.993 |

Recording 7d7ca24f (2042 frames, 1280x800), two rounds:

| Detector | p50 / p99 / max ms (r1) | p50 / p99 / max ms (r2) | Sightings | Frames with a tag | Consensus tags found | Sightings no other family has |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Eidos, full search (single image) | 1.253 / 1.947 / 3.029 | 1.242 / 1.800 / 2.807 | 3573 | 1928 | 94.01% (3529/3754) | 44 |
| Eidos, search (reset each frame) | 0.917 / 1.246 / 2.477 | 0.913 / 1.287 / 1.985 | 3541 | 1916 | 93.26% (3501/3754) | 40 |
| Eidos, tracked (default stream path) | 0.605 / 1.150 / 1.786 | 0.599 / 1.135 / 1.873 | 3615 (3590-3651, 12 starts) | 1940 | 94.38% (3548/3759, 12-start median) | 70 |
| NAPA, defaults (min_tag_px 32) | 0.671 / 1.020 / 1.813 | 0.683 / 1.034 / 2.089 | 3629 | 1947 | 92.19% (3461/3754) | 168 |
| NAPA, min_tag_px 16 | 3.310 / 5.089 / 9.693 | 3.369 / 4.964 / 6.397 | 4119 | 1998 | 98.91% (3713/3754) | 406 |
| AprilTag 3.4.5, d2, cluster 300 px, 45° | 18.972 / 23.827 / 34.467 | 19.042 / 23.149 / 29.017 | 665 | 422 | 17.71% (665/3754) | 0 |
| AprilTag 3.4.5, decimate 2 | 27.417 / 33.113 / 37.227 | 27.330 / 33.019 / 38.340 | 2821 | 1689 | 75.01% (2816/3754) | 5 |
| AprilTag 3.4.5, decimate 1 | 85.642 / 101.169 / 107.593 | 85.019 / 102.511 / 108.032 | 3126 | 1814 | 83.08% (3119/3754) | 7 |
| OpenCV 5.0.0 ArUco, subpixel | 46.738 / 73.678 / 91.716 | 46.824 / 73.631 / 91.791 | 3152 | 1803 | 83.94% (3151/3754) | 1 |

AprilTag d2 also reports id 262, which is not in the recording's tag set. The two rounds'
dumps are identical for every detector.

Real-image subset (954 images, every 10th), CM5 timing:

| Detector | 640x480 p50 / p99 / max ms | 1280x720 p50 / p99 / max ms | 1920x1080 p50 / p99 / max ms |
| --- | ---: | ---: | ---: |
| Eidos, full search (single image) | 0.551 / 0.907 / 1.552 | 1.447 / 2.743 / 3.118 | 2.722 / 5.224 / 8.733 |
| NAPA, defaults (min_tag_px 32) | 0.183 / 0.364 / 0.575 | 0.539 / 1.007 / 1.337 | 1.213 / 2.384 / 3.938 |
| NAPA, min_tag_px 16 | 0.921 / 1.705 / 3.820 | 2.710 / 5.538 / 9.428 | 5.745 / 11.708 / 23.003 |
| AprilTag 3.4.5, d2, cluster 300 px, 45° | 4.012 / 6.053 / 8.480 | 13.988 / 21.145 / 28.182 | 30.418 / 45.609 / 62.089 |
| AprilTag 3.4.5, decimate 2 | 5.542 / 8.984 / 13.858 | 19.684 / 31.250 / 42.325 | 42.100 / 67.966 / 88.368 |
| AprilTag 3.4.5, decimate 1 | 18.348 / 28.923 / 47.772 | 60.358 / 94.660 / 137.658 | 129.891 / 208.322 / 264.904 |
| OpenCV 5.0.0 ArUco, subpixel | 43.426 / 129.435 / 268.511 | 81.272 / 234.824 / 604.568 | 104.568 / 250.990 / 680.058 |

Its label agreement, from the board's dumps:

| Detector | 640x480: label recall / not in labels | 1280x720: label recall / not in labels | 1920x1080: label recall / not in labels |
| --- | ---: | ---: | ---: |
| Eidos, full search (single image) | 44.53% (851/1911) / 14 | 79.54% (1520/1911) / 57 | 90.06% (1721/1911) / 107 |
| NAPA, defaults (min_tag_px 32) | 32.29% (617/1911) / 8 | 67.82% (1296/1911) / 48 | 85.09% (1626/1911) / 69 |
| NAPA, min_tag_px 16 | 76.56% (1463/1911) / 66 | 94.98% (1815/1911) / 119 | 98.38% (1880/1911) / 175 |
| AprilTag 3.4.5, d2, cluster 300 px, 45° | 7.01% (134/1911) / 1 | 17.06% (326/1911) / 1 | 30.56% (584/1911) / 5 |
| AprilTag 3.4.5, decimate 2 | 42.60% (814/1911) / 7 | 76.92% (1470/1911) / 22 | 89.06% (1702/1911) / 38 |
| AprilTag 3.4.5, decimate 1 | 74.25% (1419/1911) / 15 | 92.52% (1768/1911) / 47 | 97.75% (1868/1911) / 57 |
| OpenCV 5.0.0 ArUco, subpixel | 59.50% (1137/1911) / 18 | 79.85% (1526/1911) / 30 | 84.46% (1614/1911) / 46 |

## Accuracy on NAPA's corpus (desktop dumps)

Pooled over the three sizes (5521 tags). Worst-corner error in px. This table and the
range sweep's Eidos row are from the 2026-11-07 rerun (dev b0c54991). The other detectors'
binaries and dumps are those of the dev.931 run. The per-scenario tables below are from the
dev.931 run.

| Detector | Found | Wrong IDs | False pos. | Median | p95 | Max | All found from |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Eidos, full search (single image) | 99.44% (5490/5521) | 0 | 1 | 0.019 | 0.067 | 16.33 | 20 px |
| NAPA, defaults (min_tag_px 32) | 99.84% (5512/5521) | 0 | 1 | 0.020 | 0.092 | 3.39 | 22 px |
| NAPA, min_tag_px 16 | 99.96% (5519/5521) | 0 | 1 | 0.020 | 0.092 | 3.69 | 12 px |
| AprilTag 3.4.5, d2, cluster 300 px, 45° | 86.49% (4775/5521) | 0 | 0 | 0.045 | 0.314 | 0.92 | 80 px |
| AprilTag 3.4.5, decimate 2 | 99.67% (5503/5521) | 0 | 2 | 0.043 | 0.305 | 2.09 | 24 px |
| AprilTag 3.4.5, decimate 1 | 99.93% (5517/5521) | 0 | 2 | 0.042 | 0.247 | 2.39 | 14 px |
| OpenCV 5.0.0 ArUco, subpixel | 99.35% (5485/5521) | 0 | 1 | 0.289 | 0.739 | 12.63 | never |

The one false positive almost everyone shares is a decoy in NAPA's `decoys` scenario that
decodes as a valid code. The "Max" column is the largest worst-corner error of any found
tag. NAPA's is on motion blur. Eidos's 16.3 and 12.9 px (dev.931) are on steep angles: right id and
centre, corners far off (not inspected further).

Found per scenario, all three sizes (only rows where someone misses):

| Scenario | Eidos, full search (single image) | NAPA, defaults (min_tag_px 32) | NAPA, min_tag_px 16 | AprilTag 3.4.5, d2, cluster 300 px, 45° | AprilTag 3.4.5, decimate 2 | AprilTag 3.4.5, decimate 1 | OpenCV 5.0.0 ArUco, subpixel |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| blur | 282/282 | 282/282 | 282/282 | 268/282 | 282/282 | 282/282 | 282/282 |
| busy-background | 286/286 | 286/286 | 286/286 | 273/286 | 286/286 | 286/286 | 286/286 |
| dark-background | 308/308 | 308/308 | 308/308 | 251/308 | 308/308 | 308/308 | 308/308 |
| decoys | 0/0, 1 bad | 0/0, 1 bad | 0/0, 1 bad | 0/0 | 0/0, 1 bad | 0/0, 1 bad | 0/0, 1 bad |
| frame-edge | 295/295 | 295/295 | 295/295 | 265/295 | 295/295 | 295/295 | 277/295 |
| jpeg | 304/304 | 304/304 | 304/304 | 292/304 | 304/304 | 304/304 | 304/304 |
| large-tags | 150/150 | 150/150 | 150/150 | 150/150 | 150/150, 1 bad | 150/150 | 149/150 |
| low-contrast | 307/309 | 308/309 | 307/309 | 273/309 | 291/309 | 305/309 | 309/309 |
| many-tags | 906/906 | 906/906 | 906/906 | 835/906 | 906/906 | 906/906 | 902/906 |
| motion-blur | 296/299 | 298/299 | 299/299 | 275/299 | 299/299 | 299/299 | 288/299 |
| noise | 314/314 | 314/314 | 314/314 | 297/314 | 314/314 | 314/314 | 313/314 |
| noise-free | 310/310 | 310/310 | 310/310 | 295/310 | 310/310 | 310/310 | 309/310 |
| one-tag | 150/150 | 150/150 | 150/150 | 146/150 | 150/150 | 150/150 | 150/150 |
| overexposed | 312/312 | 312/312 | 312/312 | 294/312 | 312/312 | 312/312 | 312/312 |
| small-tags | 373/373 | 371/373 | 373/373 | 0/373 | 373/373 | 373/373 | 373/373 |
| steep-angle | 118/317 | 312/317 | 317/317 | 285/317 | 317/317 | 317/317 | 317/317 |
| underexposed | 296/304, 1 bad | 304/304 | 304/304 | 290/304 | 304/304 | 304/304 | 304/304 |
| uneven-light | 302/302 | 302/302 | 302/302 | 286/302 | 302/302 | 302/302, 1 bad | 302/302 |

Worst-corner median per scenario where the detectors differ most, px (640x480 / 1280x720 / 1920x1080):

| Scenario | Eidos, full search (single image) | NAPA, defaults (min_tag_px 32) | NAPA, min_tag_px 16 | AprilTag 3.4.5, d2, cluster 300 px, 45° | AprilTag 3.4.5, decimate 2 | AprilTag 3.4.5, decimate 1 | OpenCV 5.0.0 ArUco, subpixel |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| blur | 0.047/0.044/0.057 | 0.023/0.022/0.020 | 0.022/0.021/0.018 | 0.050/0.055/0.063 | 0.057/0.055/0.063 | 0.036/0.031/0.026 | 0.450/0.401/0.409 |
| motion-blur | 0.365/0.155/0.273 | 0.028/0.018/0.017 | 0.028/0.020/0.017 | 0.187/0.087/0.124 | 0.223/0.087/0.124 | 0.078/0.052/0.047 | 1.117/0.516/0.588 |
| noise-free | 0.020/0.019/0.018 | 0.014/0.012/0.011 | 0.014/0.012/0.012 | 0.036/0.038/0.025 | 0.037/0.038/0.025 | 0.036/0.038/0.023 | 0.267/0.278/0.245 |
| overexposed | 0.313/0.313/0.306 | 0.066/0.092/0.173 | 0.065/0.094/0.176 | 0.334/0.299/0.303 | 0.336/0.299/0.303 | 0.348/0.307/0.305 | 0.618/0.540/0.550 |
| steep-angle | 0.022/0.023/0.021 | 0.019/0.017/0.012 | 0.020/0.016/0.013 | 0.049/0.044/0.035 | 0.046/0.044/0.035 | 0.045/0.041/0.031 | 0.304/0.293/0.275 |

Range sweep at 640x480, tags found of 50 per nominal side. The Eidos row is the 2026-11-07
rerun's (dev.931: 2, 9, 31, 45, 50, 49, then 50 from 24 px):

| Detector (of 50 per size) | 12 px | 14 px | 16 px | 18 px | 20 px | 22 px | 24 px | 28 px | 32 px | 36 px | 40 px | 48 px | 56 px | 64 px | 72 px | 80 px | 88 px | 96 px |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Eidos, full search (single image) | 12 | 26 | 38 | 47 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 |
| NAPA, defaults (min_tag_px 32) | 0 | 0 | 14 | 37 | 47 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 |
| NAPA, min_tag_px 16 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 |
| AprilTag 3.4.5, d2, cluster 300 px, 45° | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 26 | 39 | 48 | 50 | 50 | 50 |
| AprilTag 3.4.5, decimate 2 | 4 | 8 | 9 | 20 | 33 | 45 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 |
| AprilTag 3.4.5, decimate 1 | 49 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 |
| OpenCV 5.0.0 ArUco, subpixel | 40 | 44 | 49 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 49 |

## Real images: agreement with the labels (desktop dumps, all 9535 images)

Label recall, then detections with no matching label (wrong IDs plus unlabelled detections).
The second number mixes tags the labels miss with false positives, which this set cannot
separate, so it is not a false-positive count. The Eidos row is the 2026-11-07 rerun's (dev
b0c54991; dev.931: 7735 / 163, 14626 / 627, 16991 / 1072). The other rows are the dev.931
run's, from the same binaries.

| Detector | 640x480: label recall / not in labels | 1280x720: label recall / not in labels | 1920x1080: label recall / not in labels |
| --- | ---: | ---: | ---: |
| Eidos, full search (single image) | 45.65% (8741/19148) / 203 | 79.27% (15179/19148) / 696 | 89.70% (17175/19148) / 1135 |
| NAPA, defaults (min_tag_px 32) | 29.29% (5608/19148) / 98 | 64.83% (12414/19148) / 468 | 82.10% (15721/19148) / 754 |
| NAPA, min_tag_px 16 | 74.00% (14169/19148) / 695 | 93.84% (17969/19148) / 1218 | 97.96% (18757/19148) / 1836 |
| AprilTag 3.4.5, d2, cluster 300 px, 45° | 6.38% (1222/19148) / 9 | 15.29% (2928/19148) / 18 | 28.71% (5498/19148) / 62 |
| AprilTag 3.4.5, decimate 2 | 39.42% (7548/19148) / 89 | 73.74% (14120/19148) / 233 | 87.46% (16747/19148) / 419 |
| AprilTag 3.4.5, decimate 1 | 71.28% (13648/19148) / 199 | 91.17% (17457/19148) / 461 | 97.81% (18728/19148) / 718 |
| OpenCV 5.0.0 ArUco, subpixel | 55.35% (10599/19148) / 240 | 77.17% (14777/19148) / 405 | 83.11% (15914/19148) / 511 |

## 4K (3840x2160)

### Inputs

- **Corpus.**
  - `export_napa_corpus.py NAPA_SRC OUT --resolutions 3840x2160 --range-resolution 3840x2160`:
    NAPA's renderer, unmodified, at seed 2468.
  - Each frame's seed is (seed, scenario, width, height, index), NAPA's own scheme, so these
    are new frames of the same 20 scenarios and not upscaled copies. Tag sizes scale with
    the frame as NAPA's do (`min(width, height) / 480`).
  - Size: 1000 frames, 1887 tags with sides of 32 to 1195 px, and the 18-size range sweep
    (900 frames, 12 to 96 px).
  - Re-rendering NAPA's 1920x1080 frames this way gives them byte for byte.
  - `SHA256SUMS`:

    ```text
    652d3c85258f15e9d7db637c4db151b21b4b077e3947ef410da2ce64fffcafc1  main-3840x2160/frames.raw
    168ce18b12c535bca9fd5f0bea1e9e55c68d50d8e29f5b5344e8080d0c3472df  main-3840x2160/truth.jsonl
    2a7366c8c82af31665da8f9507d9b49fc6f4d06096a1d90405732523f4e12aba  range-3840x2160/frames.raw
    89628ece641dafcb415ceff27f51806eca1ee6f3b057ff24e6cd9071e776ba17  range-3840x2160/truth.jsonl
    ```

- **Sequence.**
  - Rendered with `synth_scene --scene room --seed 1 --frames 600 --supersample 2 --size
    3840x2160`: the synth corner gate's room and trajectory, through the same fisheye lens.
  - The intrinsics are scaled 3x, and 120 rows are cropped at the top and at the bottom.
  - The 4K pixel is a third of the 1280x800 pixel's size, so 2 x 2 rays per pixel sample
    the scene more finely than the gate's 3 x 3 at 1280x800.
  - Motion blur scales with the image (up to 120 px). The lens blur stays about 1 px, so
    tag edges are 4K-sharp, not upscaled.
  - It is not an upscale of the 1280x800 recording: upscaling would give blurred tags that
    no 4K camera sees.
  - The render took 3 h on the loaded desktop.

### Timing (CM5, one A76 core)

From the Raze #1 pass. The 2026-11-07 rerun's 4K timing on Raze #2 is in the Summary.

Board, build and procedure:
- Raze #1, image 2026.2.0-dev.934+599c63cd, CPU 3, pinned with `pincpu`.
- Builds: Eidos dev 2a619403, `graph,neon,simd`, `target-cpu=cortex-a76`, aarch64 musl; NAPA
  as in "Builds".
- 8.3 MB a frame does not fit the board's 5 GB free in one file. So each input is pushed in
  chunks: 4 x 250 corpus frames, 2 x 300 sequence frames.
- Each chunk runs in one session:
  - one hold of `raze-gpu.lock`;
  - the vision socket and service stopped, then restored, socket first;
  - `board.sh` with `RAZE_LOCK_HELD=1`.
- Corpus, one round. Sequence, two rounds in alternating order, whose dumps are identical.
- Percentiles are over all frames, interpolated at (n - 1) q.
- The tracked path restarts at the second sequence chunk (frame 300) with an empty track.
  Accuracy is from the desktop's one continuous run.

| Detector | Corpus p50 / p99 / max ms | Empty frame (median) | Clutter, no tag (median) | Sequence r1 p50 / p99 / max | Sequence r2 p50 / p99 / max |
| --- | ---: | ---: | ---: | ---: | ---: |
| Eidos tracked | n/a | n/a | n/a | 2.528 / 5.551 / 7.181 | 2.436 / 5.359 / 5.872 |
| Eidos full | 4.756 / 25.970 / 31.495 | 3.248 | 5.897 | 5.644 / 8.150 / 9.623 | 5.609 / 8.463 / 94.746 |
| NAPA | 2.003 / 19.401 / 93.517 | 1.026 | 2.682 | 2.774 / 4.142 / 7.529 | 2.821 / 4.005 / 6.497 |
| NAPA m16 | 9.854 / 67.270 / 97.563 | 5.417 | 11.650 | 14.902 / 19.719 / 21.355 | 14.834 / 19.071 / 25.805 |

- **Per-frame ratio on the corpus:** the median Eidos full / NAPA frame is 2.42, the same
  as at 1080p (2.47 on dev.931). Eidos is faster on 32 frames of 1000.
- **The empty 4K frame:**
  - Eidos takes 3.25 ms, against NAPA's 1.03.
  - At 1080p the empty frame costs 0.915 / 0.234 ms, so both scale with the 4x pixel count.
  - The fixed per-pixel cost (level and mask) is Eidos's 4K floor.
- **One-frame outliers:** NAPA's 93.5 ms corpus maximum and Eidos full's 94.7 ms in sequence
  round 2 each appear in one round only. The other round of the same frame is normal.
- **Against an earlier pass:** an earlier pass at dev 89f8c99b, before 29dbadca, timed Eidos
  full at 4.717 / 26.316 ms in the same way. The lobe refinement does not move the 4K
  timing.

### Accuracy (desktop dumps)

From the Raze #1 pass's desktop dumps (dev 2a619403). The 2026-11-07 rerun's are in the
Summary.

Corpus, all 1000 frames:
- The board's dumps have the same detections as the desktop's, with corners within 0.008 px.
- Misses, by scenario:
  - Eidos: small-tags 111/131, steep-angle 99/106, underexposed 105/110.
  - NAPA: none.
  - NAPA m16: low-contrast 98/100.
- No detector has a wrong ID or a false positive, decoys included.

Worst-corner median / p95 per scenario, px:

| Scenario | Eidos full | NAPA | NAPA m16 |
| --- | ---: | ---: | ---: |
| blur | 0.017 / 0.036 | 0.022 / 0.053 | 0.020 / 0.043 |
| motion-blur | 0.017 / 0.036 | 0.019 / 0.040 | 0.018 / 0.037 |
| noise-free | 0.015 / 0.035 | 0.012 / 0.047 | 0.011 / 0.052 |
| overexposed | 0.033 / 0.161 | 0.310 / 0.772 | 0.310 / 0.770 |
| steep-angle | 0.016 / 0.060 | 0.015 / 0.056 | 0.016 / 0.055 |
| small-tags | 0.022 / 0.064 | 0.028 / 0.072 | 0.028 / 0.070 |

Range sweep at 3840x2160, found of 50 per size:

| Detector (of 50 per size) | 12 px | 14 px | 16 px | 18 px | 20 px | 22 px | 24 px | 28 px | 32 px | 36 px | 40 px | 48 px | 56 px | 64 px | 72 px | 80 px | 88 px | 96 px |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Eidos full | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 31 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 |
| NAPA | 0 | 0 | 14 | 36 | 48 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 |
| NAPA m16 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 | 50 |

**Why Eidos sees no tag under 36 px at 4K.**
- The marker validator turns away a quad whose perimeter is under `min_perimeter_permille`
  (38) of the frame's longest side. That is 146 px of perimeter at 3840, a 36.5 px side.
  At 1920 it is an 18 px side, and at 640 a 6 px side.
- At 1920x1080 the same sweep (rendered for this check) finds 0 at 16 px and 29 at 18 px,
  and all from 22 px. NAPA also finds all from 22 px.
- All 20 of Eidos's 4K small-tags misses are 32-36 px.
- A local trial capped the gate's frame length at 1280 (the gate stops growing past a
  1280-wide frame). Against dev:
  - 4K range: 431 to 817 found, all found from 20 px;
  - 1080 range: 728 to 820;
  - 4K corpus: 1855 to 1875;
  - the corpus's corner median and p95 within 0.001 px;
  - 640, 720 and 1080 corpus and the generated gate: unchanged.
- But the trial adds 2 false positives on the 4K corpus (noise, steep-angle), and moves real
  1080 stills from 9 to 16 wrong IDs (label recall 17175 to 17514). It needs a decode guard
  before it can land, so it is left to the validation stage's lane. Not landed.

Sequence, 600 frames. A tag counts when it is in full view: all four corners inside the
frame and a side of at least 8 px. Values are found, then worst-corner median / p95 in px:

| Detector | 3840x2160 (2726 in view) | 1280x800, same trajectory (`--supersample 3`, 2725 in view) |
| --- | ---: | ---: |
| Eidos tracked | 77.44% (2111), 0.343 / 1.706 | 60.04% (1636), 0.274 / 0.729 |
| Eidos full | 82.10% (2238), 0.357 / 1.990 | 61.50% (1676), 0.275 / 0.719 |
| NAPA | 83.93% (2288), 0.394 / 2.523 | 62.13% (1693), 0.317 / 0.870 |
| NAPA m16 | 84.19% (2295), 0.395 / 2.545 | 74.79% (2038), 0.353 / 0.901 |

No wrong IDs or false positives at either size.

- **Recall at 4K.** The same tags are three times larger in pixels, so every detector finds
  more. Eidos full and NAPA find the same 24 of 82 tags with sides of 24-32 px.
- **The sequence's corners measure the lens, not the detectors.** The room is seen through
  an equidistant fisheye, so a tag's edges are curved in the image. Every detector fits
  straight edges. The error grows with the tag's size in pixels: Eidos full reads 0.28 px
  on 30-60 px sides and 2.26 px on tags over 240 px, and NAPA reads 0.37 and 2.47. So the
  4K corner numbers are worse than the 1280x800 ones for every detector. Corner accuracy
  is judged on the corpus, which is pinhole.

Raw files:
- corpus and range: `results/cm5-4k-v2/` (board chunks), `results/cm5-4k-v2-merged/`,
  `results/cm5-4k-v2.json`;
- desktop: `results/x86-dev2/`, `results/dev2.json`;
- NAPA's desktop dumps: `results/x86-4k/`;
- the gate-cap trial: `results/x86-exp/`, `results/exp-cand.json`;
- sequence: `results/cm5-4k-v2-merged/synth-3840x2160/`,
  `results/x86-dev2/synth-{3840x2160,1280x800}.json`.

### locus-tag-bench at 3840x2160 (public, rendered truth)

The 4K subset of locus-tag-bench (section "locus-tag-bench") is 50 Blender Cycles renders,
one 36h11 tag each, 48-377 px sides. It is a second 4K check that NAPA's renderer did not
make. Timing is Raze #2: image dev.936+429a89d7, one A76 core (CPU 3), under the board lock
with the vision service stopped, round r1 of 3. Raze #1 is not comparable, because its image
differs. Eidos is dev b10dcba7.

| Detector | p50 / p99 ms | Found | Wrong IDs, false pos. | Worst corner median / p95 px |
| --- | ---: | ---: | ---: | ---: |
| Eidos full | 14.344 / 54.853 | 50/50 | 0, 0 | 0.663 / 0.855 |
| NAPA | 6.155 / 37.838 | 50/50 | 0, 0 | 0.658 / 0.861 |
| NAPA m16 | 33.160 / 209.887 | 50/50 | 0, 0 | 0.654 / 0.861 |

- Eidos full's median frame is 2.33x NAPA's. On the corpus it is 2.4x, measured on Raze #1.
- The corners cannot separate the detectors. This subset is tone-mapped "filmic", which
  puts every detector's corners 0.5-0.7 px inside the rendered square (the filmic floor,
  section "locus-tag-bench"). Only found, wrong IDs and timing count here.

## Generated stills gate (desktop dumps)

NAPA's corpus leaves gaps:
- few tags under 22 px outside the 640x480 range sweep;
- steep views only from 40 to 65 degrees;
- no lens distortion;
- one exposure model.

Its renderer is GPL and is only run, never copied. So Eidos renders its own gate set:
`tag_still_corpus` (crates/benches), run through `benches/napa-compare/gate_stills.sh BIN_DIR
WORK_DIR [DETECTORS]`.

How it renders:
- 36h11 tags on a plane, under a pinhole camera (f = image width) with two-term radial
  distortion.
- Each pixel averages 8 x 8 rays traced to the tag plane. Each truth corner is the plane's
  corner pushed through the same projection, so the truth is exact, distortion included.
- Blur is applied as symmetric kernels (a Gaussian lens PSF of 0.5 px everywhere, more in
  `blur`, a centred line in `motion-blur`), so the corners stay in place.
- Exposure is a gain and an offset, clipped after the blur, as a sensor does.
- The background is a smooth level, gradient and value noise.

The output is `frames.raw` and `truth.jsonl` in the corpus's format, so `score.py` scores it
unchanged. Two groups at 1280x720, seed 1:

| Group, scenario | Frames | What varies |
| --- | ---: | --- |
| `gate-1280x720` clean | 50 | 2-4 tags, 40-160 px, tilt 0-30°, noise 1.5 |
| steep | 50 | 1-3 tags, 60-220 px face-on, tilt 55-78° |
| steep-small | 50 | 3-5 tags, 24-48 px, tilt 45-70° |
| blur | 50 | Gaussian sigma 1.0-2.5 px |
| motion-blur | 50 | centred line, 3-14 px, any direction |
| overexposed | 50 | gain 1.5-2.6, offset 10-40, white clipped |
| underexposed | 50 | gain 0.12-0.3 (contrast 20-60 levels), noise 1-2 |
| noise | 50 | sigma 5-14 |
| distortion | 50 | barrel, k1 -0.32 to -0.15, k2 0-0.05 (normalised by f), tilt 0-35° |
| `gate-small-1280x720` | 550 | 8 tags a frame, 10-30 px in 2 px steps (50 frames, 400 tags per side), tilt 0-15° |

The render is deterministic. On x86-64, `SHA256SUMS` (also in
`/mnt/ssd-samsung/napa-bench/inputs/eidos-gate/`):

```text
10c1ada87f71c5b5022109c87dc3177615936a99a5941a22a509bf4aaebafc08  gate-1280x720/frames.raw
a35afc78d2af30502f371d68f56f6c04b86d725fd964ed197a08a05ccd490d21  gate-1280x720/truth.jsonl
ddcaaed17f6690f05a21419d0237902dd7f779380c208c7944685a0e92fe9de4  gate-small-1280x720/frames.raw
8d48d5f16a9df4ca4281979390a972f03124ba6c8059e489733e31d0643b52f2  gate-small-1280x720/truth.jsonl
```

Found, then worst-corner median / p95 in px. Desktop dumps: Eidos at dev 2a619403, with the
lobe corner refinement of 29dbadca (`results/x86-dev2/`, `results/dev2.json`); the other
detectors from `results/x86-gate/`. Dev 89f8c99b, before 29dbadca, read 0.069 / 0.989 over
all nine, 0.730 / 1.045 on overexposed and 0.602 / 2.766 on motion blur, with the same found
counts. No detector has a wrong ID or a false positive on either group.

| Scenario | Eidos full | NAPA | NAPA m16 | AprilTag d2 | AprilTag d1 | OpenCV |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| blur | 148/149, 0.027 / 0.369 | 149/149, 0.030 / 0.297 | 149/149, 0.031 / 0.296 | 149/149, 0.127 / 0.429 | 149/149, 0.066 / 0.402 | 142/149, 0.664 / 2.144 |
| clean | 148/148, 0.013 / 0.027 | 148/148, 0.017 / 0.039 | 148/148, 0.017 / 0.042 | 148/148, 0.021 / 0.057 | 148/148, 0.021 / 0.060 | 146/148, 0.238 / 0.338 |
| distortion | 148/148, 0.093 / 0.337 | 148/148, 0.106 / 0.355 | 148/148, 0.104 / 0.363 | 148/148, 0.100 / 0.316 | 148/148, 0.099 / 0.322 | 146/148, 0.242 / 0.328 |
| motion-blur | 143/150, 0.033 / 1.651 | 146/150, 0.031 / 2.003 | 147/150, 0.032 / 2.062 | 143/150, 0.263 / 1.135 | 140/150, 0.098 / 1.107 | 129/150, 1.289 / 4.673 |
| noise | 152/152, 0.063 / 0.112 | 152/152, 0.070 / 0.118 | 152/152, 0.072 / 0.123 | 152/152, 0.072 / 0.124 | 152/152, 0.076 / 0.133 | 147/152, 0.277 / 0.477 |
| overexposed | 150/150, 0.051 / 0.212 | 150/150, 0.045 / 0.233 | 150/150, 0.043 / 0.234 | 150/150, 0.706 / 1.055 | 150/150, 0.705 / 1.032 | 150/150, 0.952 / 1.334 |
| steep | 84/109, 0.020 / 0.095 | 81/109, 0.022 / 0.048 | 88/109, 0.025 / 0.102 | 92/109, 0.038 / 0.262 | 98/109, 0.039 / 0.347 | 96/109, 0.398 / 2.857 |
| steep-small | 163/206, 0.078 / 0.220 | 92/206, 0.061 / 0.247 | 188/206, 0.102 / 0.366 | 112/206, 0.056 / 0.197 | 185/206, 0.094 / 0.311 | 186/206, 0.775 / 2.033 |
| underexposed | 141/155, 0.046 / 0.096 | 151/155, 0.053 / 0.103 | 151/155, 0.056 / 0.100 | 155/155, 0.058 / 0.116 | 155/155, 0.060 / 0.120 | 153/155, 0.278 / 0.494 |
| all nine | 1277/1367, 0.047 / 0.284 | 1217/1367, 0.044 / 0.258 | 1321/1367, 0.048 / 0.298 | 1249/1367, 0.078 / 0.856 | 1325/1367, 0.073 / 0.809 | 1295/1367, 0.397 / 2.180 |

Small tags (`gate-small-1280x720`), found of 400 per nominal side:

| Detector | 10 px | 12 px | 14 px | 16 px | 18 px | 20 px | 22 px | 24 px | 26 px | 28 px | 30 px | All found from | Median / p95 px |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Eidos full | 0 | 20 | 160 | 218 | 354 | 392 | 400 | 400 | 400 | 400 | 400 | 22 px | 0.065 / 0.159 |
| NAPA | 0 | 0 | 3 | 55 | 160 | 162 | 196 | 232 | 272 | 306 | 357 | never | 0.036 / 0.142 |
| NAPA m16 | 372 | 399 | 400 | 400 | 400 | 400 | 400 | 400 | 400 | 400 | 400 | 14 px | 0.060 / 0.294 |
| AprilTag d2 | 0 | 25 | 45 | 79 | 174 | 250 | 373 | 400 | 400 | 400 | 400 | 24 px | 0.060 / 0.646 |
| AprilTag d1 | 228 | 396 | 400 | 400 | 400 | 400 | 400 | 400 | 400 | 400 | 400 | 14 px | 0.105 / 0.407 |
| OpenCV | 0 | 136 | 332 | 396 | 400 | 400 | 396 | 397 | 397 | 397 | 398 | never | 0.608 / 1.287 |

What the set shows, beyond NAPA's corpus:

- **Corners at dev are close to NAPA everywhere.** Over all nine scenarios, the p95 is 0.284
  against 0.258. The tails left are Gaussian blur (p95 0.369 against 0.297) and steep views
  (0.095 against 0.048). On motion blur Eidos's p95 is lower (1.651 against 2.003), and the
  median nearly ties (0.033 against 0.031). Overexposure reads 0.051 / 0.212 against NAPA's
  0.045 / 0.233. Before 29dbadca it
  read 0.730 / 1.045, the same as AprilTag: an edge set at a fixed threshold between the
  local black and white moves outward once the white clips after the blur.
- **Eidos is at least as good as NAPA** on clean, noise, distortion and steep tags at the
  median. Distortion costs every detector about 0.1 px, because each fits straight edges to
  curved ones.
- **Small tags:** Eidos finds all of them from 22 px, against NAPA m16 and AprilTag d1 from
  14 px. Eidos finds 20 of 400 at 12 px and 160 at 14 px.
- **Steep views at 55-78°:** every detector misses some (Eidos 84/109, AprilTag d1 98/109).
  At 45-70° and 24-48 px, Eidos finds 163/206, against NAPA m16's 188/206.
- **Underexposure:** Eidos misses 14 of 155. NAPA misses 4, and AprilTag none.

These are gate inputs, like the corpus: a detector change must not lose a found tag, add a
wrong ID or false positive, or worsen a scenario's corner median or p95 here.

### Public datasets with corner truth (survey)

The survey was done for the gaps above. Downloads wait for approval; locus-tag-bench and the FlyingArUco v2 base were approved and downloaded.

| Dataset | License | Size | Corner truth | Use here |
| --- | --- | --- | --- | --- |
| locus-tag-bench (huggingface.co/datasets/NoeFontana/locus-tag-bench) | MIT | about 850 synthetic images, 640x480 to 3840x2160 | rendered from the scene, pixel-corner coordinates | downloaded (9 subsets) and run: section "locus-tag-bench" |
| FlyingArUco v2 (zenodo.org/records/14053985) | CC BY 4.0; backgrounds are MS COCO (Flickr licenses) | 12.2 GB (base 278 MB) | synthetic, probably exact | base downloaded and run (ARUCO_MIP_36h12, Eidos only): section "FlyingArUco v2" |
| TUM-VI calib-cam (cvg.cit.tum.de/data/datasets/vi-dataset) | CC BY 4.0 (not checked on TUM's own page) | about 12 GB | board geometry plus calibration only | real fisheye distortion at 1024x1024, few small or steep tags |
| Shadow-ArUco (zenodo.org/record/10791293) | CC BY 4.0 | 8652 frames, 800x600 | no: detector labels | lighting only |
| TopoTag, DeepTag (herohuyongtao.github.io) | not stated | 247 GB, 104 GB | no corner labels | recall under blur and noise only |
| wt200999/apriltag-dataset (in use) | not stated | 9535 images | no: detector labels | label recall only |
| FMAC (github.com/vernierlib/fmac) | not stated | renderer, no data | exact when rendered | a reference renderer: thin lens, OpenCV distortion, diffraction |

No public set found has exact truth for 10-30 px or 55-78° tags. The generated set above
covers both.

## locus-tag-bench (public, rendered truth; desktop dumps and Raze #2)

locus-tag-bench (huggingface.co/datasets/NoeFontana/locus-tag-bench, MIT, Noé Fontana
2026) is rendered with Blender Cycles by `render-tag`. Its ground truth comes from the
scene, not from a detector. Nine subsets were downloaded, 1.5 GB:
- 36h11 at 640x480, 1280x720, 1920x1080 and 3840x2160;
- high_iso, low_key and raw_pipeline, at 1920x1080;
- the AprilGrid 6x6 boards with Brown-Conrady and Kannala-Brandt distortion, at 1920x1080.

Each subset is 50 images. The download sits outside the repo, with its SHA256SUMS and a
SOURCE.txt (URL, license, retrieval date). MIT would allow redistribution, but the data is
not copied here. `gate_locus.sh` reads it from a path and skips when it is absent.

`prep_locus.py` converts each subset to raw grey plus `truth.jsonl`:
- **Reader:** `parquet_min.py`, a standard-library Parquet reader, so no pyarrow. The
  images are PNGs in the parquet; they are decoded with OpenCV and made grey with
  `cvtColor(BGR2GRAY)`.
- **Corner convention, checked:** against the raw truth, every detector sat at
  (-0.50, -0.50) px on every subset, so the truth is in pixel-corner coordinates. The
  converter subtracts 0.5. After that, every detector's mean offset is under 0.02 px, and
  the corner order matches the truth's (`order_fixed` 0).
- **Ignored detections:** tags with a corner out of view go to `partial`. On the AprilGrid
  subsets, board ids that a frame's truth leaves out go to `ignore_ids` (see the second
  caveat). `score.py` counts a detection of either apart from the false positives.

Two caveats before reading the tables:
- **The filmic floor.** Seven subsets are tone-mapped "filmic": the four 36h11 sizes,
  high_iso and both AprilGrid sets. low_key and raw_pipeline are linear. The filmic curve
  moves the black-white edge's mid-grey into the black, so the detected square is smaller
  than the rendered one.
  - Every detector reads 0.5-0.7 px inward along the diagonal (radial mean -0.57 px,
    tangential 0.00 on high_iso). The shift is constant in pixels from 48 to 377 px sides
    and at all four resolutions.
  - The linear subsets of the same scenes, poses and seeds show no such bias (radial +0.003
    px on low_key).
  - So on the filmic subsets the worst-corner error is about 0.66 px for every detector.
    Only found, wrong IDs and differences between detectors mean anything there.
- **The AprilGrid truth is incomplete.**
  - Only 29 of 50 Brown-Conrady frames and 2 of 50 Kannala-Brandt frames list all 36 board
    tags.
  - Example: frame 0 (`scene_0000_cam_0000`) has no truth for ids 5, 30 and 31. Id 31 is
    fully in view, and Eidos reads it correctly.
  - A detection of a board id the frame does not list is "unlisted", and one of a tag with a
    corner out of view is "partial". Both are reported but not counted as false positives.
    The raw count is given too.

Accuracy (desktop dumps, dev b10dcba7; the board's dumps have the same counts, with corners
within 0.0003 px). Worst-corner median / p95 in px; the false-positive column shows
counted (raw):

| Subset | Tags | Eidos full found, wrong, false | Eidos corners | NAPA found, wrong, false | NAPA corners | NAPA m16 found, wrong, false | NAPA m16 corners |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 36h11 640x480 (filmic) | 50 | 50, 0, 0 | 0.677 / 0.901 | 50, 0, 0 | 0.685 / 0.902 | 50, 0, 0 | 0.683 / 0.897 |
| 36h11 1280x720 (filmic) | 50 | 50, 0, 0 | 0.683 / 0.852 | 50, 0, 0 | 0.675 / 0.862 | 50, 0, 0 | 0.677 / 0.862 |
| 36h11 1920x1080 (filmic) | 50 | 50, 0, 0 | 0.673 / 0.870 | 50, 0, 0 | 0.672 / 0.867 | 50, 0, 0 | 0.675 / 0.871 |
| 36h11 3840x2160 (filmic) | 50 | 50, 0, 0 | 0.663 / 0.855 | 50, 0, 0 | 0.658 / 0.861 | 50, 0, 0 | 0.654 / 0.861 |
| high_iso (filmic, noise) | 50 | 50, 0, 0 | 0.675 / 0.874 | 50, 0, 0 | 0.668 / 0.871 | 50, 0, 0 | 0.672 / 0.871 |
| low_key (linear, dark) | 50 | 50, 0, 0 | 0.038 / 0.082 | 50, 0, 0 | 0.048 / 0.105 | 50, 0, 0 | 0.049 / 0.102 |
| raw_pipeline (linear) | 50 | 50, 0, 0 | 0.047 / 0.253 | 50, 0, 0 | 0.113 / 0.371 | 50, 0, 0 | 0.114 / 0.375 |
| AprilGrid Brown-Conrady (filmic) | 1740 | 1393, 0, 1 (13) | 0.137 / 14.893 | 705, 0, 0 (4) | 0.122 / 0.625 | 1394, 0, 0 (5) | 0.135 / 0.804 |
| AprilGrid Kannala-Brandt (filmic) | 1496 | 1104, 1, 0 (27) | 1.176 / 28.410 | 351, 0, 0 (11) | 1.183 / 2.933 | 626, 0, 0 (8) | 1.134 / 2.193 |

CM5 timing. This is Raze #2, image dev.936+429a89d7, one A76 core (CPU 3), under the board
lock with the vision service stopped. Values are round r1 p50 / p99 ms. Each subset has 50
frames, so p99 is close to the slowest frame. The p50 moved under 3% over the three rounds.

| Subset | Eidos full | NAPA | NAPA m16 | Eidos / NAPA p50 |
| --- | ---: | ---: | ---: | ---: |
| 36h11 3840x2160 | 14.344 / 54.853 | 6.155 / 37.838 | 33.160 / 209.887 | 2.33 |
| 36h11 1920x1080 | 3.939 / 13.815 | 1.530 / 7.316 | 8.234 / 38.274 | 2.57 |
| high_iso | 4.056 / 13.875 | 1.636 / 8.012 | 8.917 / 37.408 | 2.48 |
| low_key | 1.668 / 11.631 | 0.879 / 4.106 | 4.862 / 25.334 | 1.90 |
| raw_pipeline | 3.301 / 15.056 | 1.334 / 5.165 | 8.217 / 31.117 | 2.47 |
| AprilGrid Brown-Conrady | 7.165 / 18.024 | 2.893 / 9.108 | 11.476 / 34.767 | 2.48 |
| AprilGrid Kannala-Brandt | 5.511 / 9.237 | 1.368 / 3.150 | 6.921 / 15.710 | 4.03 |

What the misses and outliers are (Eidos full; frame numbers are the converted order,
`truth.jsonl`'s `name` gives the image id):
- **Single tags (seven subsets, 350 tags):** nothing is missed, there are no wrong IDs or
  false positives, and the same holds for NAPA. On the linear subsets Eidos has the tightest
  corners: low_key p95 0.082 against NAPA's 0.105 px, raw_pipeline 0.253 against 0.371.
- **AprilGrid corner bridging, the Eidos defect found here.**
  - The black corner squares of an AprilGrid touch each tag's border at its corners. Eidos's
    quad then runs one corner (sometimes more) diagonally out through that square, while the
    other corners stay right.
  - Brown-Conrady: 70 detections with one far corner (more than 0.1 side off, the other
    three within 2 px), and 10 with several.
  - Kannala-Brandt: 48 with one far corner, 46 with several.
  - This is the whole of Eidos's AprilGrid p95. NAPA m16 has no such corner: all 1394 of its
    Brown-Conrady corners are within 2 px.
  - Samples: BC frame 16 id 25 (65.6 px off); frame 0 ids 12, 18, 33, 34 and 35; frame 1
    ids 3, 19 and 21. KB frame 23 id 10 (128.6 px off); frame 4 ids 22 and 27; frame 5 ids
    14, 20 and 22.
- **Kannala-Brandt curvature.** 115 Eidos and 57 NAPA m16 detections are 2 px to 0.1 side
  off on every corner. Strong fisheye bends the edges, and straight-edge quads do not follow
  them. Samples: KB frame 1 ids 3 and 11, frame 3 ids 17, 23 and 29.
- **Misses.**
  - Brown-Conrady: 347. 190 of them are 20-40 px sides, the rest are spread out. The worst
    frames are 43 (36 misses), 10, 11 and 26.
  - Kannala-Brandt: 392, mostly 40-100 px sides at the fisheye's edge. The worst frames
    are 19, 10 and 47.
  - NAPA's default misses far more: 1035 and 1145.
- **Genuine false positives and wrong IDs.** Eidos has one false positive on Brown-Conrady
  (id 340, frame 49) and one wrong ID on Kannala-Brandt (id 52 read on a truth tag, frame
  18). NAPA has none. Every other raw false positive, for every detector, is a partial or an
  unlisted tag.

These are gate inputs. `gate_locus.sh` holds Eidos full to the bounds below, each just
outside its values at b10dcba7. It skips when the dataset is absent.
- **The seven single-tag subsets:** all found, no wrong IDs or false positives, and the
  corner median and p95 within about 0.02-0.03 px of today's.
- **Brown-Conrady:** at least 1385 found, no wrong IDs, at most 1 false positive, corners
  0.145 / 15.5 px.
- **Kannala-Brandt:** at least 1095 found, at most 1 wrong ID, no false positives, corners
  1.20 / 29.5 px.

The AprilGrid p95 bounds are today's corner-bridging defect. The fix should tighten them.

Raw files:
- inputs: `inputs/locus/<subset>/`;
- desktop: `results/locus-x86/`, `results/locus-x86.json`;
- board: `results/locus-raze2-v2/`, `results/locus-raze2-v2.json`.

## FlyingArUco v2 (public, synthetic truth; desktop dumps, Eidos only)

FlyingArUco v2 (zenodo.org/records/14053985) is by Berral-Soler, Muñoz-Salinas,
Medina-Carnicer and Marín-Jiménez. It goes with "DeepArUco++", Image and Vision Computing
105313 (2024). The base archive is 278 MB: 2500 JPEGs at 640x360, each with a JSON of marker
ids and corners. Markers are composited over MS COCO 2017 photos, with untagged squares as
distractors.

**License caveat.** The dataset is CC BY 4.0, but the COCO backgrounds keep their own
per-image Flickr licenses, and some are non-commercial. So it is not redistributable, and
it is not in this repo. The archive and its checksums sit outside the repo, and nothing in
it is run. `gate_flyingaruco.sh` reads the extracted directory from a path and skips when
it is absent.

Checked before scoring:
- **Dictionary: ARUCO_MIP_36h12.** That is the ArUco library's 250-marker 6x6 dictionary;
  the truth ids run 0-249. On 200 frames, OpenCV's ArUco detector with
  `DICT_ARUCO_MIP_36h12` agrees with 894 of 1004 truth markers. Every OpenCV `DICT_*` at
  4x4-7x7 and AprilTag 36h11 agrees with none. Eidos runs it with
  `tag_compare_bench --dictionary aruco_mip_36h12`. NAPA and the AprilTag runners cannot
  read it, so the numbers are Eidos's, with OpenCV (outside the repo) as a reference.
- **Corner convention:** against the raw truth, Eidos and OpenCV (both pixel-centre) sit at
  (-0.25, -0.25) px on all 2500 frames. `prep_flyingaruco.py` shifts the truth by -0.25 px.
  After that, both mean offsets are under 0.005 px.
- **Corner order:** the truth corners run anticlockwise in image coordinates. `score.py`
  takes the best of the 8 orders.

Accuracy (12970 tags in view, sides 7-142 px):

| Detector | Found | Wrong IDs | False positives | Worst corner median / p95 px | All found from |
| --- | ---: | ---: | ---: | ---: | ---: |
| Eidos full, with the cross-placement re-read and the nested-read rule | 9384 (72.4%) | 190 | 2251 | 0.605 / 1.314 | |
| Eidos full at dev fb37e3e8 | 8768 (67.6%) | 695 | 2266 | 0.598 / 1.217 | 140 px |
| OpenCV ArUco, `cornerSubPix` (reference) | 11631 (89.7%) | 63 | 2199 | 0.662 / 2.066 | 142 px |

The first row is on dev f65cd076, where the a48d9d50 lobe floor puts the base at 0.599 /
1.229 px. On the 8767 tags both runs find, the worst corner is 0.599 / 1.229 px before and
0.599 / 1.204 px after. The overall p95 rises because the 617 added tags are mostly steep
views, at 0.670 / 2.373 px. The decode rounds are in "Decode 1" below. The tables that
follow are dev fb37e3e8's.

Found by side, Eidos against OpenCV:

| Side px | Tags | Eidos | OpenCV |
| --- | ---: | ---: | ---: |
| 10-19 | 3756 | 36% | 83% |
| 20-29 | 3391 | 74% | 93% |
| 30-39 | 2064 | 82% | 95% |
| 40-59 | 1964 | 84% | 93% |
| 60-99 | 1228 | 88% | 92% |
| 100+ | 549 | 84% | 84% |

What the misses and errors are:
- **Wrong IDs and false positives come from the 7-bit correction allowance** (dev
  fb37e3e8; "Decode 1" attributes them to decode paths and cuts the wrong IDs to 190).
  - MIP_36h12's minimum distance is 12. Eidos applies OpenCV's 60% of the table's 12 bits,
    so up to 7 corrected bits.
  - At 7 bits, about 15% of random 36-bit patterns lie within reach of one of the 1000
    rotated codewords. So a quad on background texture decodes often: deck chairs and
    pillow folds read as ids 240, 32, 94, 159 and 101 in frames 1 and 7.
  - The wrong IDs are such misreads (652 distinct pairs, almost none repeated), not a
    dictionary mapping error.
- **The correction-allowance experiment.** This is a local trial, not landed.

  | Bits | Found | Wrong IDs | False positives | Worst corner p95 px |
  | ---: | ---: | ---: | ---: | ---: |
  | 7 | 8768 | 695 | 2266 | 1.217 |
  | 6 | 8442 | 135 | 541 | 1.141 |
  | 5 | 8064 | 28 | 150 | 1.047 |
  | 4 | 7663 | 5 | 81 | 0.970 |

  OpenCV at 7 bits has 63 wrong IDs. The suspicion was that Eidos's extra decode paths
  (the weak-decode retry, the perspective retry) let the misreads in. "Decode 1" measured
  it: the first bilinear read admits most of them, and the decoder's perspective re-read
  never runs in the tracked detector. tag36h11 corrects 0 bits here, which is why the 36h11
  sets have no wrong IDs.
- **The small-tag recall gap.** At 10-29 px Eidos finds 54% of tags, against OpenCV's 88%.
  That is 2383 of the 2863 tags between them. The perimeter gate is not the cause:
  at 640 wide it admits sides from 6 px.
- **Clear large tags Eidos misses (293 of 40 px or more that OpenCV finds):**
  - grey margins and grey "white" bits on a gradient: frame 11 ids 3 and 70, frame 24 id
    109, frame 37 id 176;
  - dark low-contrast tags: frame 10 id 78;
  - steep views: frame 56 id 21.

  Frame numbers are `truth.jsonl`'s; its `name` is the COCO image id.

The gate: `gate_flyingaruco.sh` holds Eidos full to at least 9370 found, at most 195 wrong
IDs and 2260 false positives, and corners at most 0.61 / 1.32 px. With `REF` set to an
earlier run's detections, the worst-corner p95 on the tags both runs find must not rise
either. It skips when the dataset is absent.

Raw files:
- inputs: `inputs/flyingaruco/flyingaruco-640x360/`;
- Eidos: `results/flyingaruco-x86/`, `results/flyingaruco-x86.json`.

## NAPA's published claims

NAPA's README states these. The i7, Orin Nano and CUDA ones could not be rerun here: timing
is CM5-only, and there is no Orin or CUDA detector. Each has a verdict on what was measured.

| Claim | Measured here | Verdict |
| --- | --- | --- |
| About 25x faster than the widely shipped AprilTag configuration (c300) on one i7 core | CM5, median per-frame ratio: 29.4x at 640x480, 51.4x at 1280x720, 83.2x at 1920x1080; 28.1x on the recording | Supported on the CM5 (at least 25x everywhere); the i7 itself not tested |
| 99.9% of tags found | 99.84% (5512 of 5521) on its own corpus, matching its own script; m16 99.96% | Supported to rounding (99.84% rounds to 99.8%) |
| Median worst-corner error 0.020 px | 0.0205 px (p95 0.092, max 3.39 on motion blur) | Supported |
| 1 wrong ID | 0 wrong IDs on a truth tag; 1 false positive, a decoy that decodes as a valid code (the same decoy fools every detector but c300) | Supported, if its "wrong ID" is that decoy |
| Every tag from 22 px up; 12 px with `min_tag_px=16` | All 50 of 50 from 22 px (20 px: 47); m16 from 12 px | Supported |
| 1080p in 0.48 ms on an i7 | Not tested on an i7; CM5 1920x1080 p50 0.728 ms, p99 4.31 | Not tested |
| Pi 5 CM: 1080p empty frame in 0.49 ms | CM5, empty uniform 1920x1080 frames: median 0.234 ms; clutter without tags 0.586 ms | Supported (faster than claimed on this board) |
| Orin Nano, 54k frames at 1280x800: 0.48 ms by default | Orin not available; CM5 on the 2042-frame recording: p50 0.671 ms | Not tested |
| Orin Nano: 13% fewer sightings than a CUDA detector | No CUDA detector. On the recording NAPA has 11.9% fewer sightings than NAPA m16 and 0.6% fewer than Eidos tracked | Not tested |
| `min_tag_px=16`: +12.8% sightings at 2.38 ms | +13.5% sightings (4119 vs 3629); CM5 p50 3.31 ms (Orin not available) | Sightings supported; time not tested |
| Known weakness: heavy motion blur | Rendered motion blur: 298 of 299 found, median corner 0.017-0.028 px (the best here), but its largest corner error (3.39 px) is there | Partly supported: it still finds the tags, and its worst corners are there |

## Board and desktop agree

The same inputs on the CM5 and on the desktop give the same detections. Compared dump by
dump (`main-*`, `range-640x480`, `video-1280x800`), no detection is found on one machine and
not the other. The corners differ by at most:

- Eidos: 0.0004 px.
- NAPA and AprilTag: 0.0001 px.
- OpenCV: up to 1.39 px, on 19 of 3152 recording corners and 1 of 882 range corners. This is
  the aarch64 build with KleidiCV and carotene.

So the desktop accuracy tables hold for the board.

## Not measured, and why

- **NAPA's `performance_matrix.py` on the CM5, and the Python wrapper's overhead.** The
  board has no Python. No aarch64 Python or numpy exists on this machine, and installing one
  was ruled out. The script ran unmodified on the desktop only, for accuracy
  (`results/napa-own-x86/`). Its AprilTag backends through a third-party Python binding were skipped there: the binding is not
  installed and installing nothing was a rule.
- **NAPA's own rendered dataset.** Its link is not in the README, so the corpus was rendered
  with NAPA's renderer at its seed. NAPA's script on that render gives exactly the numbers
  above.
- **i7, Orin Nano and CUDA figures.** No such hardware or detector is in this comparison.
- **The real-image set's accuracy.** Its labels are offset and incomplete (see "Inputs"), so
  only label recall is given.
- **Board images.**
  - The first run ended when another session's deploy rebooted the board into a new slot.
  - Groups finished before that (the recording and 640x480) ran on the earlier image. They
    are kept apart in `results/cm5-prev-image/` and are in no table here.
  - Every number above is from a full rerun on 2026.2.0-dev.931+3fde4b97 (stock kernel
    modules, Styx 9d5a3bf), recorded in each group's `env_*.txt`.
  - The two images agree: the same detections, and p50s within 2%.
  - The 2026-11-07 rerun (Raze #2) also lost a first pass to a deploy, from dev.936 to
    dev.993. Its Summary is entirely from dev.993 (Rounds, "Full rerun 2026-11-07").

## Board kit: the three detectors with pose, on named frames (2026-12-09)

The docs page's board rows need a run that anyone can repeat, on frames that are kept.
These scripts give one.

- **Frames.** `prep_subset.py` takes the first N frames of every scenario of a NAPA corpus
  group, so a board-sized set keeps all 20 scenarios. It writes the truth and `SHA256SUMS`
  with each set. `--halve` also makes the 320x240 set and its truth.
  - The 1280x800 set is new frames from NAPA's renderer
    (`export_napa_corpus.py --resolutions 1280x800 --frames 10`).
  - The sets are 320x240, 640x480 and 1280x800 (200 frames each), 1920x1080 (100) and
    3840x2160 (40).
- **Runners.**
  - All runners read each frame with `pread` before the timer starts, so peak RSS is the
    detector's own.
  - `runners/measure.c` runs each one pinned to one core and reports wall time, CPU % and
    peak RSS (`wait4`).
  - The pose rows solve every tag's 6-DOF pose inside the timed region, with one pinhole
    camera for all (fx = fy = 0.8 W, tags 0.1651 m):
    - Eidos uses `estimate_tag_pose_from_corners`, its square IPPE.
    - OpenCV uses `solvePnP` with `SOLVEPNP_IPPE_SQUARE`.
    - AprilTag uses `estimate_tag_pose`, as WPILib calls it.
    - NAPA has no pose.
- **Build.**
  - `build-opencv-a76.sh` builds OpenCV 5.0.0 static for aarch64 with zig (KleidiCV NEON and
    carotene on, no host packages). The runners and `measure` build with `zig cc`.
- **Run.**
  - `run-kit.sh KIT FRAMES OUT [CPU] [ROUNDS]` runs every detector on every set, alternating
    the order by round. It logs load, clock and temperature beside each run.
  - A set may hold a `family` file (`36h11`, the default, or `16h5`) and a `tag_size_m` file
    (the pose rows' tag side, default 0.1651). Every detector then reads that family: Eidos
    through `--dictionary apriltag_16h5`, the NAPA, AprilTag and OpenCV runners through
    `TAG_FAMILY` (OpenCV's runner also takes `--dict`). A recording with no truth file is
    timed and its detections kept; recall is scored by hand per id.
  - `kit_table.py OUT FRAMES` scores the runs against the truth with `score.py`'s rules. It
    prints one row per set and detector: AVG and P99 ms, fps, recall, false positives,
    poses, CPU % and peak RSS.

### Results: Raze #2 and SystemCore (2026-12-10)

These are run-kit.sh runs on both boards. HeliOS ran them; this repo scores them (kit_table.py).
- **Raze #2:** HeliOS dev.1232 (f8e024f4), ondemand governor at a 2.4 GHz maximum, under the board's timing lock. Load across runs: 1.4 to 2.9.
- **SystemCore:** limelightosr-2027.0.0-alpha18, PREEMPT_RT kernel, with Limelight's stock services running. Load across runs: 3.2 to 5.8.

Settings, the same on both boards:
- CPU 3, one thread.
- Two rounds; the second runs the detectors in reverse order.
- Eidos binary from dev e6c942aa.
- NAPA v0.6.2 defaults.
- OpenCV 5.0.0 with KleidiCV.
- AprilTag 3.4.5, decimate 2.

Checks:
- All 180 runs exited cleanly.
- The two boards' detection dumps are byte-identical: 90 of 90.
- The two rounds agree within a few percent.

The table below gives:
- AVG and P99: per frame, from round 1.
- Recall: against the frames' truth. No detector had a false positive.
- Peak RSS: the whole process.

| Frames | Detector | Raze #2 AVG / P99 ms | SystemCore AVG / P99 ms | Recall | Peak RSS MiB (Raze / SC) |
|---|---|---:|---:|---:|---:|
| 1280x800 | Eidos | 1.19 / 2.97 | 1.22 / 3.90 | 371/371 | 6.5 / 7.0 |
| 1280x800 | Eidos + pose | 1.24 / 3.41 | 1.21 / 3.15 | 371/371 | 6.5 / 6.5 |
| 1280x800 | NAPA v0.6.2 (no pose) | 1.14 / 4.20 | 1.07 / 3.70 | 371/371 | 2.3 / 2.5 |
| 1280x800 | OpenCV 5.0.0 + IPPE_SQUARE | 78.43 / 443.89 | 77.50 / 477.54 | 370/371 | 14.8 / 15.0 |
| 1280x800 | AprilTag 3.4.5 + pose | 48.05 / 75.49 | 46.53 / 73.15 | 371/371 | 43.5 / 43.7 |
| 640x480 | Eidos | 0.43 / 0.96 | 0.41 / 0.89 | 349/350 | 3.0 / 3.0 |
| 640x480 | Eidos + pose | 0.46 / 1.06 | 0.44 / 1.03 | 349/350 | 3.0 / 3.0 |
| 640x480 | NAPA v0.6.2 (no pose) | 0.43 / 1.24 | 0.43 / 1.22 | 350/350 | 1.2 / 1.5 |
| 640x480 | OpenCV 5.0.0 + IPPE_SQUARE | 51.38 / 316.68 | 49.37 / 321.57 | 345/350 | 7.0 / 7.2 |
| 640x480 | AprilTag 3.4.5 + pose | 15.84 / 25.05 | 14.28 / 23.56 | 349/350 | 37.9 / 38.0 |
| 320x240 | Eidos | 0.18 / 0.42 | 0.18 / 0.47 | 332/350 | 2.0 / 2.0 |
| 320x240 | Eidos + pose | 0.21 / 0.51 | 0.21 / 0.52 | 332/350 | 2.0 / 2.0 |
| 320x240 | NAPA v0.6.2 (no pose) | 0.26 / 0.79 | 0.26 / 0.74 | 342/350 | 0.8 / 1.0 |
| 320x240 | OpenCV 5.0.0 + IPPE_SQUARE | 26.81 / 164.04 | 26.41 / 156.42 | 345/350 | 4.4 / 4.1 |
| 320x240 | AprilTag 3.4.5 + pose | 5.47 / 12.57 | 5.11 / 12.75 | 331/350 | 35.9 / 35.5 |
| 1920x1080 | Eidos | 2.18 / 6.05 | 2.09 / 5.35 | 177/177 | 10.9 / 11.5 |
| 1920x1080 | Eidos + pose | 2.20 / 5.83 | 2.08 / 5.54 | 177/177 | 10.9 / 11.5 |
| 1920x1080 | NAPA v0.6.2 (no pose) | 2.40 / 7.83 | 2.46 / 8.25 | 177/177 | 3.9 / 4.0 |
| 1920x1080 | OpenCV 5.0.0 + IPPE_SQUARE | 101.10 / 495.53 | 99.36 / 511.92 | 177/177 | 26.4 / 26.3 |
| 1920x1080 | AprilTag 3.4.5 + pose | 96.91 / 157.46 | 94.29 / 155.15 | 177/177 | 51.3 / 52.1 |
| 3840x2160 | Eidos | 7.27 / 21.81 | 6.45 / 21.39 | 74/74 | 38.9 / 39.5 |
| 3840x2160 | Eidos + pose | 7.36 / 23.43 | 6.63 / 22.47 | 74/74 | 38.9 / 39.5 |
| 3840x2160 | NAPA v0.6.2 (no pose) | 7.95 / 30.18 | 8.50 / 30.25 | 74/74 | 12.7 / 13.0 |
| 3840x2160 | OpenCV 5.0.0 + IPPE_SQUARE | 219.55 / 846.69 | 208.34 / 801.01 | 73/74 | 94.0 / 94.2 |
| 3840x2160 | AprilTag 3.4.5 + pose | 386.89 / 649.85 | 350.66 / 591.79 | 74/74 | 96.5 / 99.2 |

- **Limelight's own detector:** it is closed and runs only inside Limelight's services, so there is no row for it. SystemCore's stock AprilTag library is 3.4.5, the version of the AprilTag rows.
- **Full record:** every detector, both rounds, fps, CPU %, the revs, frame hashes and commands are in RESULTS.md, beside the raw OUT directories in the lab results area (`/mnt/nvme-wd/agy/lab/eidos-kit/`).
- **Live 120 fps row:** still waits for Raze #2's camera to be aimed at a tag wall.

## Rounds

Speed rounds against the numbers above. CM5 Raze #1 (dev.931), one A76 core (CPU 3), the
neon,simd build, under the board lock. A/B runs alternate A, B, B, A; p50 / p99 ms are the
bench's own numbers, one per run. Losers are kept here too.

### Detector speed, round 1 (2026-11-06)

Profile of the full search on the 1080p corpus (p50 band of frames): level 0.34, mask 0.42,
quads 0.26, decode/validate/refine about 0.20 ms; then the coarse pass (quarter level) with
build 0.08, mask 0.13, quads 0.12 and decode/refine about 0.16. In the slowest 2% of frames,
quad finding dominates: 2.57 ms full plus 1.05 ms coarse, for 40k runs, 12k components,
2030 contours and 222 quads a frame. Of that, DP is 1.05, trace 0.78, run join 0.67,
bounds 0.28 and paint 0.25 ms.

| Attempt | Output | Result | 1080p p50 / p99 | Other rows |
| --- | --- | --- | ---: | --- |
| Base (dev 9c657765) | - | - | 1.723 / 6.262, 1.717 / 6.525 | 720p 0.952 / 2.939, 0.962 / 2.920; 640 0.461 / 1.022, 0.468 / 1.029; recording tracked 0.617 / 1.178, 0.604 / 1.136 |
| Coarse repeat skip: a coarse quad whose four corners are a kept quad's corners (each within a quarter of the smaller side) is not decoded | identical | **kept** | 1.603 / 6.018, 1.584 / 6.287 | 720p 0.875 / 2.799, 0.876 / 2.820; 640 0.413 / 0.977, 0.410 / 0.962; recording tracked 0.597 / 1.145, 0.599 / 1.133 |
| Coarse repeat skip, centre within half a side (as the merge tests) | 1 detection lost | dropped | 1.599 / 6.12, 1.608 / 6.28 | recording full search, frame 383: a 200 px tag cut by the image edge has its centre within half a side of a 85 px tag, and was skipped |
| Same, half the smaller side | same detection lost | dropped | 1.589 / 6.513, 1.586 / 6.026 | the two centres are 35 px apart, under half of 85 |
| Flat-block skip in the mask (uniform 16x16 blocks skip the threshold) | identical | lost | 1.714 / 6.225, 1.727 / 6.142 against 1.719 / 6.268, 1.722 / 6.410 | mask p50 0.420 to 0.445: empty frames 0.379 to 0.287, but busy ones slower (noise 0.597 to 0.640); the strip bookkeeping costs about 0.07 ms a frame. Three versions (generic chunks, strips with backoff, NEON loads) |
| DP early exit (stop the farthest-point split once a contour cannot be a quad) | identical | lost | quads p50 0.257 to 0.253, p99 2.53 to 2.51 | within noise |
| Tile min/max threshold in place of the radius-3 mean (AprilTag-style tiles on the level, 3x3-tile neighbourhood, contrast skip; desktop prototype, scored only) | changes | dropped | not timed | corpus found (the three main sizes) at tile 2 px 96.18%, 3 px 96.11%, 4 px 95.94-96.00%, 8 px 95.78-96.02%, against 96.16%; steep angles 111-116 of 317 against 118 at every tile size; worst-corner median 0.0297 against 0.0296 px; no wrong ids, false positives 1-2 against 2. Fails the steep-angle gate, and the mask is at most 0.42 ms of the 1.6 ms frame |
| NEON neighbour codes for the run tracer (the RVV lanes' codes on AArch64: after the paint, one occupancy byte per plane pixel, so a trace step reads one byte instead of its 3x3 window) | identical | lost | 1.879 / 6.703, 1.890 / 6.683 against 1.632 / 6.575, 1.602 / 6.328 | the codes are a full pass over the painted rows (about 0.5 MB a 1080p frame), more than the shorter step saves; 720p 0.954 / 2.910, 0.927 / 2.886 against 0.895 / 2.850, 0.841 / 2.890; recording tracked 0.660 / 1.232, 0.650 / 1.240 against 0.616 / 1.176, 0.606 / 1.127 |

Where lane work stands on the neon,simd build (the build the board numbers and the stream
consumer use): the level's box halving (Styx, NEON), the adaptive-mean mask and its run
emission, the contour perimeter, the farthest-point extremes and the farthest-from-line scan
of Douglas-Peucker have NEON paths. The run join (union-find), the bounds gate, the paint and
the border walk are scalar: each step depends on the one before. Building the half level
inside the mask pass would not cut the 2 MB read of the frame, and the coarse level is built
from the half level, which must still be written; the saving is the mask's read of a
0.5 MB level from cache, so it was not built.

The repeat skip takes the coarse refine from p50 0.078 / p99 0.489 ms to 0 / 0.002 on the
1080p corpus. Dumps are byte-identical to the base on the corpus (all sizes and the range
set), the three real-image sets and the recording (full, search, tracked) on the desktop;
the board's corpus and recording dumps are identical between base and the change.

### Detector speed, round 2 (2026-11-06)

Tools: a board profile with the A76's virtual counter read around each phase (a few cycles
a read, so per-contour phases are no longer inflated as the `Instant` laps of round 1
were), and a quad-stage microbench that replays the half and coarse run images of the 20
slowest and the 100 median 1080p corpus frames through `apply_runs_quads_into` on CPU 3
(stable to 0.5% between rounds, with a hash of every candidate). Per frame of the slowest
2% (both levels): about 2700 contours of 16 chain points on average, 53.5k runs.

| Phase, slowest 2% of 1080p frames | ms |
| --- | ---: |
| Run join (union-find) | 0.84 |
| Bounds gate | 0.26 |
| Gather and paint | 0.33 |
| Border walks (emitted) | 0.77 |
| Hole walks | 0.07 |
| Extraction: perimeter 0.07, farthest pair 0.41, the two chains of Douglas-Peucker 0.76, the rest 0.22 | 1.46 |

Counters (`daedalus-bench-counters`, microbench): extraction is 1253 cycles and 2649
instructions a contour, 19 branch misses; the farthest pair alone 428 cycles (its eight
extremes 200); the join 31 cycles and 67 instructions a run, 0.74 branch misses, 0.12 LLC
misses.

| Attempt | Output | Result | 1080p p50 / p99 | Other rows |
| --- | --- | --- | ---: | --- |
| Base (dev 2a159b40) | - | - | 1.667 / 6.353, 1.611 / 6.081 | 720p 0.881 / 2.826, 0.878 / 2.934; 640 0.417 / 0.987, 0.413 / 0.956; recording tracked 0.590 / 1.095, 0.596 / 1.101; recording full 1.210 / 1.729, 1.209 / 1.775 |
| Smallest traced component on the half level: larger box side 6 px (12 px in the frame); coarse and full-resolution searches unchanged | identical on every input | **kept** | 1.613 / 5.909, 1.600 / 5.889 | 720p 0.877 / 2.576, 0.894 / 2.658; 640 0.411 / 0.894, 0.416 / 0.895; recording tracked 0.592 / 1.094, 0.594 / 1.084; recording full 1.207 / 1.635, 1.205 / 1.662. Slowest 2% of 1080p frames 6.32 to 5.67 ms (per-frame minimum of the runs); microbench quad stage of those frames 3.44 to 3.12 ms |
| Same, 7 px | 4 tags lost on the 640x480 real set | dropped | | |
| Same, 8 px | 35 frames lose a tag on the 640x480 real set, 4 on 1280x720 (corpus and recording unchanged) | dropped | | microbench 3.44 to 2.70 ms |
| Same gate on the coarse level, 6 / 8 px | corpus found 6095 to 6092 / 6090 (of 6421 with the range set) | dropped | | |
| Douglas-Peucker of the two chains with an explicit range stack, the wrapped chain read as two slices (no copy), and a plain scan for ranges under eight points | identical | lost | 1.636 / 6.039, 1.619 / 6.279 against 1.624 / 6.443, 1.608 / 6.009 | microbench 3.43 to 3.41 ms (-0.5%); slowest 2% 6.22 to 6.25 ms |
| Farthest pair: the 28 extreme-pair distances as selects, the largest by reduction, the first pair reaching it from a bit mask | identical | lost | | microbench 3.43 to 3.46 ms; the pair alone 181 to 190 ns a contour |
| Run join on dense set labels (one label per set; union-find, bounds and the gate on labels, so the gate reads its bounds front to back) | identical | lost | | microbench slowest frames 3.43 to 3.42 ms, median frames 0.342 to 0.346 ms |

The kept gate: the half level's contours on the textured corpus frames are mostly small blobs
(larger side 3 to 11 px), and a component whose larger side is under 6 px never became a
detection on any input (corpus at all sizes and the range set, the three real sets, the
recording in full, search and tracked modes; x86 and board dumps byte-identical to the base).
It is set by the tracked detector for its search level only
(`CandidateQuadFinderConfig::min_side`, 0 by default); the coarse pass keeps every size, as it
recovers blurred small tags. The mapper consumes the same detections: live_map_replay outputs
are identical to the base apart from timings for all five gate runs on seeds 0 and 3.

Second pass, on dev 8d4efdb4 (the gate above landed), same session tooling. The recording
target is the full-search frames inside the tracked run (304 of 2042; the tracked detector's
`plan.full_search`), not the full-search mode. On them, per frame (probe build, CM5): level
0.146, mask 0.279, quads 0.387 (join 0.092, bounds 0.012, paint 0.056, border walks 0.102,
hole walks 0.017, extraction 0.087 for 117 contours of 41 points, the rest 0.016), decode
0.077, refine 0.035; no coarse pass. A/B tables give their p50 / p99 as "tracked, full-search
frames".

| Attempt | Output | Result | 1080p p50 / p99 | Tracked, full-search frames p50 / p99 | Other rows |
| --- | --- | --- | ---: | ---: | --- |
| Base (dev 8d4efdb4), session 1 / session 2 | - | - | 1.625 / 5.907, 1.617 / 5.748; 1.641 / 5.784, 1.680 / 5.872 | 0.925 / 1.399, 0.929 / 1.357; 0.928 / 1.251, 0.918 / 1.178 | |
| Farthest-pair extremes and the contour bounds kept by the border walk (packed value and first index, one min or max each per stored point), so extraction skips its extremes pass and the bounds loop | identical | lost | 1.629 / 5.953, 1.640 / 5.893 (session 1) | 0.944 / 1.191, 0.951 / 1.225 | microbench slowest frames 3.43 to 3.47-3.49 ms, median 0.343 to 0.364 ms: the walk takes several steps per stored point, so eight extremes a step cost more than one pass over the points |
| The bit planes cleared only on the rows painted since the last reset (same size) | identical | no gain, not kept | 1.611 / 5.991, 1.648 / 5.818 (session 2) | 0.928 / 1.164, 0.925 / 1.352 | microbench 3.44-3.46 to 3.44-3.46 ms, median 0.343 both: about 140 KB a call, never a real cost |
| A three-row window in one load (each pixel's three vertical bits side by side, the 3x3 window one 16-bit read) | - | not built | | | bound from the measured phases: the window's three loads already run in parallel, so one load shortens a step's dependency chain by two or three ALU steps and saves about four instructions; the walks are 0.18 ms of a median 1080p frame (0.12 on the recording's full-search frames), so a 10-15% faster walk gains at most 0.02 ms. Painting three spread bits per pixel into three rows' streams costs 1.5-3x the paint (0.06 ms on those frames), so the paint alone eats the gain |

Board image dev.934 from here (Raze #1 was updated mid-round; base rerun in the same session,
not comparable with the dev.931 rows above).

| Attempt (dev.934) | Output | Result | 1080p p50 / p99 | Tracked, full-search frames p50 / p99 | Other rows |
| --- | --- | --- | ---: | ---: | --- |
| Base (dev 8d4efdb4) | - | - | 1.608 / 6.097, 1.603 / 6.053 | 0.928 / 1.368, 0.929 / 1.279 | microbench slowest frames 3.45 ms, median 0.343 ms |
| Run join with fewer branches: the touching range in the row above moved by two branch-free steps each (a loop for longer moves), no-touch and touch cases as selects into one bounds update (root lookup always run, every run writes a root slot), the merge loop only for two or more touching runs | identical | lost | 1.669 / 6.239, 1.652 / 6.218 | 0.978 / 1.324, 0.988 / 1.388 | microbench 3.45 to 3.84-3.86 ms, median 0.343 to 0.390 ms: the join's branches predict better than their cost suggested (0.74 misses a run), and the always-run root lookup and stores cost more than the misses |
| Straight horizontal stretches skipped in the chain walk: after an east (west) step, one 64-bit read of the row above (below) and one of the row itself give how many more steps go straight on (the stretch keeps the row above clear and the row set), the walk jumps to the stretch's end, marks its visited bits in one mask and keeps one point (a westward stretch stops one short of the walk's start, so the stop test still sees it) | identical (x86 all 10 inputs, board 12 run pairs) | lost | 6 paired rounds, base / candidate: 1.648 / 1.633, 1.652 / 1.650, 1.624 / 1.629, 1.692 / 1.631, 1.653 / 1.617, 1.655 / 1.591 (p50, median difference -0.026, faster in 5 of 6); p99 median difference +0.055, faster in 2 of 6 | p50 0.911 / 0.920, 0.913 / 0.919, 0.905 / 0.917, 0.915 / 0.918, 0.913 / 0.909, 0.912 / 0.919 (median difference +0.006, slower in 5 of 6); p99 median difference +0.035 | recording tracked p50 median difference -0.000, p99 +0.012 (slower in 5 of 6). Base dev 066def6f. On those frames 27% of emitted walk steps are straight horizontal continuations (19% on 1080p), so the ceiling was about 0.027 ms. Their stretches are short, though, and the two wide reads, the bit reversal for westward stretches and the extra branch on every east or west step cost more than the skipped steps. Only 1080p, with its longer straight borders, gains |

Exact rejects before extraction (asked for the recording's full-search frames): none. On those
frames 26% of the traced contours become candidates; the quad test has no area, perimeter or
point-count rule of its own (a convex, non-degenerate four-point approximation is a candidate),
and the accepted ones span 5 to 1315 points and area / perimeter² down to 0.0004, so no such
threshold is exact. 35% of the rejects end at a two- or three-point approximation after one
split scan; an early stop once a contour cannot be a quad lost in round 1.

The quad stage (join, paint, walks, extraction) is closed for this round: every lever in reach is measured above. The run tracer was bounded before it was built. Its ceiling on the recording's full-search frames is about 0.05 ms, which is the paint's 0.02 ms plus the skippable 0.027 ms of walk; that is likely under 0.02 ms net, and the stretch skip took the walk half of it. The remaining distance to 0.85 ms on those frames has to come from the level and mask stages.

### Corner refinement, round 1 (2026-11-06)

The stage is `CornerRefiner` (`crates/aruco/src/detect/corner_refine.rs`), run by the
tracked detector on the validated detections. Scored with `score.py` on the main corpus
(pooled over the three sizes, 5309 found tags, 0 wrong ids, 2 false positives in every row:
refinement after decode changes no detection on stills). Worst-corner error, px.
Per-scenario cells are 640x480 / 1280x720 / 1920x1080 medians.

| Attempt | Pooled median / p95 | Motion blur | Overexposed | Kept |
| --- | ---: | ---: | ---: | --- |
| Base (dev 9c657765): bilinear profiles, strongest step, then 1-2 gradient-centroid polishes in a tenth-of-side window | 0.0296 / 0.3347 | 0.365 / 0.155 / 0.273 | 0.313 / 0.313 / 0.306 | |
| Bilinear gradient-lobe polish (lobe to 0.05 of peak, uniform weights) | 0.0216 / 0.2384 | | | superseded (x86 refine about 4.7x) |
| Same, lobe floor 0.1 | 0.0233 | | | lost |
| Same, peak weights instead of uniform | worse than uniform | | | lost |
| Same, mid-level crossing off | | 640 p95 1.54 | | lost |
| + clipping correction from the border width (bilinear lobe profiles) | 0.0188 / 0.0650 | | about 0.03 | superseded |
| + shrinking final window | 0.028 | | | lost |
| One pass of 64 profiles | 0.0196 | bad | | lost |
| Whole-pixel axis profiles, two polishes (A2) | 0.0122 / 0.0591 | | | superseded |
| A2 with one polish / three polishes | 0.0140 / 0.0842; no gain | | | lost |
| Axis wide first pass (v1) | 0.0122 / 0.0590 | 0.029 / 0.016 / 0.015 | 0.027 / 0.023 / 0.021 | superseded |
| v1, lobe floor 0.1 / 0.15 / 0.2 | 0.0146 / 0.0183 / 0.0195 | | | lost |
| Plateau means of 2 / 3 / 8 pixels (v2 = 3) | 0.0112 / 0.0109 (p95 0.0513) / 0.0107 | 0.024 / 0.012 / 0.011 (v2) | 0.029 / 0.023 / 0.022 (v2) | v2 superseded: range sweep 12-20 px tags worse than v1, p95 0.075 to 0.242 |
| v2, plateau pixels within 0.25 of the rise on every cell | 0.0108 / 0.0512 | | | lost: tracked signature 3500/149 to 3493/140, 16 fewer sightings |
| v6: plateau within 0.1 of the rise only on cells under 4.1 px; a corner moved over 2 cells falls back to the decoder retry's refinement | 0.0109 / 0.0513 | 0.024 / 0.013 / 0.011 | 0.029 / 0.023 / 0.022 | not landed (gates below) |
| v6 with a cell limit of 3.1 / 3.6 px | range 20 px median 0.0279 / 0.0278 against 0.0252 at 4.1 | | | lost |
| v6, move guard falling back to the decoded corners instead | range 12-16 px p95 0.62-1.87 | | | lost |
| v6, second polish of 64 / 32 / 16 profiles per side | 0.0172 / 0.0249 / 0.0356 | | | lost (CM5 refine 0.073 / 0.058 / 0.052 ms) |
| v6, first polish of 16 profiles | 0.0108 / 0.0511 | | | CM5 refine 0.066 ms |
| v6, no first polish (second polish sized from the wide pass's ramp) | 0.0109 / 0.0514 | 640 p95 1.21 against 1.06 | | CM5 refine 0.052 ms |

v6 on the other inputs (x86): range sweep median / p95 / max 0.030 / 0.117 / 0.27 to 0.015 /
0.078 / 0.62 px. The video and real detection sets are unchanged. Tracked signature 3541/3501/150
to 3541/3500/149. Tracked recording: sightings 3651 to 3649; consensus found 3581 to 3580, out of
3754 to 3753 consensus tags, so the missed count holds at 173.

v6 gates that failed:

- CM5 (Raze #1, dev.931+3fde4b97, CPU 3, 5 alternating rounds):
  - Recording, tracked: p50 0.603 to 0.641 ms, p99 (median of rounds) 1.121 to 1.203 ms.
  - Corpus, full search: 640x480 p50 0.465 to 0.546 ms; 1920x1080 p50 1.733 to 1.888 ms.
  - Staged refine stage on the recording: 0.039 to 0.073 ms p50.
  - x86 instruction counts showed no change in cost.
- Mapper gate (10 seeds): FAIL.
  - all: error median 1.78 to 2.46.
  - off400: 2.77 to 3.55.
  - off1200: 2.10 to 2.94.
  - synth: posed 1564 to 1410, error 0.68 to 1.13.
  - v1 is already worse (2 seeds: all 1.79 to 1.97, synth 0.68 to 0.99). The clipping correction makes no difference to the mapper.
- Synth room against its ground truth (corners projected through the scene's poses and fisheye camera; tracked mode):
  - Worst-corner median: base 0.464, v1 0.572, v2 0.649, v6 0.603 px.
  - The errors are not tied to radius from the image centre, image flow speed or scale.
  - The tags there are low contrast (floor about 50 grey levels, noise sigma 1.6).
  - Lobe floor 0.1 / 0.2 / 0.35 / 0.5 gives 0.591 / 0.550 / 0.519 / 0.504 px: the 0.05 lobe takes in noise.

Nothing of this round is landed. The synth room's ground-truth corner score
(`benches/napa-compare/synth_score.py SCENE_DIR DETS.jsonl`, on a `tag_compare_bench`
tracked dump of the scene's frames; base 0.464 / 0.946 px median / p95) becomes a
standing corner gate next to the corpus (no regression on either). The next attempt
weights the edge by its measured contrast over noise, inside the one default
estimator, and must keep the refine stage near the base's 0.039 ms on the board.

### Recording tracking layer, round 1 (2026-11-06)

The tracked detector's own scheduling (`crates/detectors/src/aruco/tracked.rs`): where the
tail of the recording comes from, and two attempts on it. CM5 Raze #1 (dev.931), CPU 3,
the neon,simd build, one session (engine stopped once, restored under a trap, checked
active), 6 rounds alternating base / split / split+retry. p50 / p99 are interpolated per
round as above; the per-frame minimum over the rounds is a supporting figure only. Sightings
and consensus are scored on x86 against the published dumps of the other detectors.

Where the tail is (base, per-frame minimum of 6 rounds): the 304 full-search frames (the
every-8 schedule plus losses) run p50 0.916 / max 1.141 ms, the same as a plain search
(0.917), and 29 of the 34 frames over 1.02 ms are full searches. Every other frame type
stays under 0.9 ms at p90. The rest of each round's 60-75 frames over 1.02 ms is jitter:
frames of 0.2-0.3 ms on x86 that take 1.4-1.8 ms in one round only.

Where the misses are (x86): 106 of the 173 consensus tags tracked misses, and 230 of the
tags only NAPA m16 reports, have a tracked sighting of the same id one or two frames away:
one-frame dropouts of held tracks, mostly 32-64 px. 121 consensus tags are found by no
Eidos mode (detector stages, not tracking).

| Attempt | Output (x86, recording) | Result | Tracked p50 / p99 per round (median of 6) | Other |
| --- | --- | --- | ---: | --- |
| Base (dev 1dc62318) | 3651 sightings, 3581/3754 consensus (95.39%) | - | 0.602 / 1.121 (p99 1.115-1.183) | min of rounds 0.574 / 1.042, 34 frames over 1.02 |
| Split full search: a scheduled full search with live tracks searches the top half of the level plus every track's predicted window; the next frame searches the bottom half (96 frame rows shared about the middle), at the mask offset, with the interior rule | 3646, 3577/3752 (95.33%) | lost | 0.643 / 1.215 (1.186-1.241) | full-search frames 0.916 to 0.777 p50, but the next frame carries the other half (0.38 ms) on top of its own passes: 0.746 alone, 0.934 with the band, 0.906 with a recovery pass; 64 frames over 1.02. The two halves cost about 30% more than one whole search. Of 507 base detections on split frames 505 are found the same frame, one new tag one frame later; over the stream 15 other sightings are lost and 11 gained, from the full-resolution band sweep running a different phase. Tallest tag in the recording 152 rows, inside the shared rows |
| Split plus a full-resolution retry: after the recovery pass, each still-missed track's window (shrunk to 32768 px) on the frame, at the window offset, at most 65536 px a frame | 3754, 3657/3806 (96.09%) | lost | 0.704 / 1.364 (1.330-1.384) | the retry costs 0.24 ms on a recovery frame (p50 0.553 to 0.797), against the 0.08 ms its area suggests: decoding the frame windows' quads dominates. +108 sightings |

Nothing of this round is landed. A split pays only if no frame carries a part on top of a
recovery pass, the band or the coarse pass, and its parts cost no more than the whole: the
next attempt spreads the search over more, smaller parts and defers a part off frames that
already run another pass, within a bounded delay. The retry needs a cheaper read of the
dropped tag than a frame-window search and decode.


### Recording tracking layer, round 2: direct decode of missed tracks (2026-11-06)

A track the recovery pass still misses is read straight from its predicted corners: the
full-search decode, validation and refinement on that frame, no quad search, at most 8 a
frame. Kept only with the track's own id, converged refined corners inside the frame, the
centre within a quarter side of the prediction and the side within 1.25x; merged after the
tracks' update, so tracks and the search schedule are those of the base. Base dev bd8b81c3.
CM5 as in round 1 (one session, 6 alternating rounds); x86 accuracy; mapper gate 20 seeds.

| Attempt | Output (x86, recording) | Result | Tracked p50 / p99 per round (median of 6) | Other |
| --- | --- | --- | ---: | --- |
| Base (dev bd8b81c3) | 3651 sightings, 3581/3754 consensus (95.39%) | - | 0.602 / 1.133 (p99 1.120-1.152) | min of rounds 0.575 / 1.047 |
| Direct decode, track's id, any Hamming distance the decoder accepts | identical plus 24 detections: 3675, 3594/3766 (95.43%); board dumps identical to x86 | lost (mapper gate) | 0.595 / 1.105 (1.085-1.127) | no cost on the board. Stills (corpus, range, real sets) byte-identical (no recovery pass). Of the 25 reads before the in-frame check, 17 match another family; two inspected are real tags (one motion-ghosted, one cut by the image edge: dropped by the in-frame check). gate10 FAIL on synth: posed 1564 to 1536, error 0.682 to 0.736 cm (both p < 0.001); real runs pass. On the synth room the 51 added reads have worst-corner error median 0.54 px (base detections 0.46), three near 3 px |
| Same, Hamming distance 0 only | identical plus 2 detections | dropped | not timed | synth posed 1562 mean over 6 seeds against base 1566 (the any-distance version 1537): the gain is gone with the harm |
| Same, plus every refined corner within 0.1 side of its prediction | - | dropped | not timed | synth posed 1530 mean over 6 seeds: worse |

Why so few reads: over the recording, 752 direct decodes were tried and 34 decoded. The
predicted centre is a median 0.41 sides (p75 0.77) from where another family sees the tag
on the frames the track drops: the dropouts are the frames the motion model predicts worst.
A direct decode needs the prediction aligned to the image first (a few Lucas-Kanade
iterations of the tag's last appearance, or an edge snap of the predicted sides), and its
corners must not be worse than a full search's, or the mapper loses posed frames.

Skipping the full search's work on tags that tracks already hold, measured as an upper
bound first: a full-search frame that drops every candidate quad at a track's prediction
before decode (its output loses those tags, timing only). The recording's full-search frames
hold 26.2 candidate quads and 2.2 tracks on average. CM5, one session, 6 alternating rounds
against dev bd8b81c3: full-search frames p50 0.918 to 0.876 ms (per-frame minimum of the
rounds); tracked p50 / p99 per round 0.606 / 1.140 against 0.614 / 1.125, within the rounds'
spread. At most 0.04 ms of the full search is decode and refinement of held tags, before
paying for the window pass that would have to stand in for them: not pursued.

Jitter on both sides, same session: Eidos base (dev bd8b81c3, tracked) and NAPA defaults
(min_tag_px 32, the published binary, dumps identical to the published ones) interleaved in
one session, 6 rounds, alternating order.

| Detector | p50 / p99 per round (median of 6) | p99 range | Frames over 1.02 ms per round | Of those, frames whose minimum over the rounds is under 0.85 ms | Frames whose minimum is over 0.85 ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Eidos, tracked | 0.594 / 1.146 | 1.115-1.161 | 58-95 | 4-12 | 303 |
| NAPA, defaults | 0.680 / 0.993 | 0.976-1.021 | 13-21 | 10-21 | 22 |

Both see the same jitter: 10-20 frames a round that are fast in other rounds go over
1.02 ms. NAPA's p99 holds at about 1.0 because almost none of its frames are slow in every
round (minimum-of-rounds p99 0.854, no frame over 1.02). Eidos's tail is its own: about 300
frames (the full-search frames, 0.92 ms) sit above 0.85 ms in every round, and jitter lifts
some 50-80 of them over 1.02 ms each round. The target compares like with like, and the gap
is the full-search frame's cost; jitter is not the gap. (Round 1's estimate of 25-40 jitter
frames a round counted these full-search frames as jitter.)

### Recall 1: repeated detections and the view's perspective (2026-11-06)

Misses of Eidos full on the corpus at the start (212 of 5521):

| Cause | All | Steep angle | Underexposed | Motion blur | Low contrast |
| --- | ---: | ---: | ---: | ---: | ---: |
| Candidate quad, no decode | 154 | 148 | 2 | 2 | 2 |
| Decoded, rejected: too many corrections | 39 | 38 | | 1 | |
| Decoded, rejected: payload mismatch | 2 | 2 | | | |
| Decoded to another id, rejected | 7 | 7 | | | |
| No candidate quad | 10 | 4 | 6 | | |

Steep tags were missed whatever their size (up to 250 px): a tag was found when its longest side
was under 1.5 times its shortest, and almost never above. The decoder and the validator place the
grid's cells by the bilinear blend of the corners. On a foreshortened square that puts the middle
cells half a cell to more than a cell off.

**Kept: repeat filter.** Two kept detections of one id whose centres lie within half a side are
one tag. The one with fewer corrected bits stays, and on a tie the first. A tag's outline can be
found twice (1280x720 frame 663), and on a blurred tag an inner quad can decode as well. Corpus
false positives 2 → 1; every other dump (the corpus, the real-image sets, the recording full,
search and tracked) is byte-identical, and the 10-seed mapper gate's outputs are identical too.

**Not landed: cells placed by the view's perspective.** The decoder and validator placed cells by
the plane projection of the unit square (the corners' homogeneous weights), shrunk towards the
bilinear grid by `d^2 / (d^2 + 1 px^2)` for a quad whose projected centre lies within about a
pixel of its corners' mean. The NEON and RVV grid kernels took one position per cell. Projective
sampling is an idea every detector here uses (NAPA, AprilTag and OpenCV). x86:

| Set | Before | Every cell projective | Cells under 4 px bilinear |
| --- | ---: | ---: | ---: |
| Corpus found, pooled | 96.16% (5309) | 99.66% (5502) | 99.66% (5502) |
| Steep angle | 118/317 | 311/317 | 311/317 |
| Corpus wrong IDs / false positives (with the repeat filter) | 0 / 1 | 0 / 2 | 0 / 2 |
| Range 640x480, found of 900 / all found from | 786 / 24 px | 788 / 24 px | 786 / 24 px |
| Recording, tracked: sightings / consensus | 3651 / 95.39% | 3693 / 95.82% | 3677 / 95.66% |
| Real subset label recall, 640 / 1280 / 1920 | 851 / 1520 / 1721 | 837 / 1512 / 1725 | 856 / 1524 / 1728 |
| Mapper gate | | FAIL | FAIL |

- **Every cell projective** failed the mapper gate. Synth error median went 0.682 → 0.826 cm
  (rejected), and the off400 and off1200 errors rose too (p 0.008).
  - Scored against the synth scene's ground truth, it lost 233 small tags (about 23 px,
    mostly head-on) and gained 122 steep ones.
  - CM5 (Raze #1, 2026.2.0-dev.931+3fde4b97, CPU 3, two rounds), p50 / p99 ms:
    - 1080p full: 1.712-1.743 / 6.44-6.45 before, 1.732-1.738 / 6.38-6.55 after.
    - Recording tracked: 0.598-0.603 / 1.115-1.131 before, 0.605-0.612 / 1.153-1.202 after.
  - The board's detections matched x86's (corners within 0.0005 px).
- **Cells under 4 px bilinear** (candidate corners on a small tag are off by a good part of a
  cell, so the perspective read from them is noise) was synth-neutral. Synth error went
  0.682 → 0.623, but it failed on the recording:
  - all-tags posed 1979 → 1976 (rejected);
  - off400 error 2.77 → 3.07 cm (rejected);
  - off1200 posed 1582 → 1578 and error 2.10 → 2.25 cm (both rejected).
  - The offline reference is not the cause. Regenerated with the new detector, it moves by
    0.48 cm, and every build scores about 0.1-0.3 cm lower against it with the same ordering.
  - With projective placement the recording gains 55 tracked sightings, mostly steep. It loses
    29, among them ids 9 and 10 near frames 1554-1586 (about 40 px), whose candidate corners
    read as 1.5 px of perspective.
- **Point samples for cells under 3 or 4 px** (cell centres instead of 3x3 means; the window is
  wider than such a cell):
  - The detector gains are large. Range 854/900, all found from 20 px (the 22 px miss, frame
    283 id 231, reads with 1 wrong cell from centres and 7 from means). Real label recall
    1015 / 1600 / 1743, and every new detection outside the labels has an id of the set.
    Recording tracked 3729 / 95.95%.
  - It failed the mapper gate: all-tags error 1.78 → 2.47 cm and off1200 2.10 → 3.24 cm
    (t 86 and 44), though synth error improved (0.682 → 0.644). The new sightings are real,
    heavily blurred, distant tags (for example id 5 beside id 8 in frames 6-42), with rough
    corners.
- **Smaller tries** with projective placement:
  - Shrink scale 0.5 / 2 / 3 / 4 / 6 px (1 kept), and a scale relative to the tag's side
    (0.03 / 0.05 / 0.08): recording full sightings 3586 / 3581 / 3578, below 1 px.
  - A sharper shrink `d^4 / (d^4 + s^4)`, s 1.5 / 2 / 2.5 px.
  - Bilinear first with a projective retry: steep 295/317, and the recording still changes.
  - A bilinear retry after a failed projective grid: +1 to +12% x86 instructions, recording
    sightings unchanged.
- **Decoy guard** (for a 2-bit decoy only the projective grid reads, 1280x720 frame 147, id 55):
  - On cells of 6 px or more, a grid that needs a corrected bit is rejected when more than 4
    border cells are as bright as the payload's bright cells. Measured on every validated grid
    of the corpus, the real sets, the recording and synth, it drops only that decoy.
  - At 4 px it also drops a real tag. Border errors plus corrections cannot separate the decoy.
  - It waits for the projective change.

Remaining misses: as at the start. The projective change would leave 19 (no candidate quad 10,
candidate but no decode 7, too many corrections 2).

### Recall 2: mapper gate v2, calibrated against null changes (2026-11-06)

Scoring the recall work on gate10 showed that changes which cannot move the map in any useful
way still fail it. A per-observation sigma with constants that round to the old weights
(N1) lifted off400 err by +0.256 cm, against a seed CI half-width of 0.093 cm. The mapper is
chaotic, and the base sits at a favourable point. So v1 can't tell harm from noise on that
cell.

Gate v2 (`benches/mapper-gate/`, commit 6058f4cb) keeps v1's tests and adds a second spread.
Three null changes are fixed once and never re-picked (`nulls/MANIFEST`, base bd8b81c3):

- N1: hamming sigma 3e-4;
- N2: weak-point weight times (1 + 1e-4);
- N3: tag corners in reverse order.

A cell fails on its median only when Holm rejects it and its mean change exceeds every null's.
It fails on its tail only when it is beyond the v1 bound and beyond every null's second-worst.
`gate10_v1.py` is frozen next to it, and `GATE-CHANGES.md` records the change.

Null mean change per cell (10 seeds, against the base):

| Cell | N1 | N2 | N3 | Seed CI half-width |
| --- | ---: | ---: | ---: | ---: |
| all err | -0.013 | +0.024 | -0.010 | 0.014 |
| off400 err | +0.256 | +0.156 | +0.125 | 0.093 |
| off1200 err | +0.002 | +0.061 | +0.004 | 0.041 |
| t300 err | -0.08 | +1.18 | +2.54 | 1.99 |
| t300 posed | +0.1 | -37.3 | +0.2 | 0.32 |
| synth err | -0.003 | +0.008 | +0.006 | 0.029 |

Each null passes v2 when judged against the other two.

**Check: RMW1 still fails.** RMW1 is the first mapper weighting: per-tag sigma from cell size,
obliquity and Hamming distance, in both the pose weight and the window BA. It failed v1. The
v2 rerun used `benches/mapper-gate/run.sh judge RCB RMW1` at 6058f4cb, on the seeds 0-9 runs of
base bd8b81c3 (RCB), RMW1 and N1-N3. The reference was `video_map_v3.json` (sha256
d45a1e0cbb58...) and the synth scene was `synth/room`. RMW1 still fails v2, on three tails:

| Cell | RMW1 2nd-worst | v1 bound | Null 2nd-worsts |
| --- | ---: | ---: | ---: |
| all err | 1.892 | 1.883 | 1.787-1.852 |
| off400 err | 3.471 | 3.357 | 2.999-3.223 |
| synth posed | 1513 | 1542 | 1558-1560 |

The same verdict is reproducible from that commit and those inputs.

off1200 err (+0.185 cm, p 0.004) misses Holm's 0.0033 in v1 as well. So v1 never failed it,
and v2 doesn't either; "still fails off1200" could not hold.

RMW4 (renormalised per frame) and RMW5 (excess term only) were screened on two seeds before the
calibration was approved. Those screens are not used for any decision. Both are rescored on
ten seeds under v2.

### Recording tracking layer, round 3: aligning the prediction before the direct decode (2026-11-06)

Round 2's direct decode, with the predicted outline first aligned to the image: a
coarse-to-fine shift search of the predicted quad (steps of 0.15, 0.05 and 0.017 side) that
maximises the grey difference between a thin band just outside the four sides and one just
inside (the black border), bilinear samples into fixed stack buffers, at most 8 tracks a
frame, then the same decode and checks as round 2. No alignment below a contrast of 20 grey
levels. Base dev 159e52db; CM5 one session per attempt, 6 alternating rounds. Mapper gate v2
(`benches/mapper-gate/run.sh judge`, commit 6058f4cb), seeds 0-9 against the base runs and
nulls N1-N3 of bd8b81c3 (the same `live_map_replay` as 159e52db: its seeds 0-9 judge identical
to them), reference `video_map_v3.json`, synth scene `synth/room`.

| Attempt | Output (x86, recording) | Result | Tracked p50 / p99 per round (median of 6) | Other |
| --- | --- | --- | ---: | --- |
| Base (dev 159e52db) | 3651 sightings, 3581/3754 consensus (95.39%) | - | 0.605 / 1.122 (ab5); 0.599 / 1.118 (ab6) | |
| Align, 8 points a side, 7x7 then 5x5 shifts, every track in recovery | base plus 224 detections, none lost or moved: 3875, 3718/3857 (96.40%) | dropped (board) | 0.688 / 1.572 | recovery frames p50 0.555 to 0.915 ms |
| Align, 4 points a side, 7x7 / 3x3 / 3x3 shifts, tracks missed at most one frame | base plus 141 detections, none lost or moved: 3792, 3673/3821 (96.13%) | lost (mapper gate) | 0.613 / 1.121 (1.095-1.132) | recovery frames p50 0.550 to 0.583 ms; min of rounds 0.587 / 1.041 (base 0.575 / 1.035). Of the 141, 63 match another family at the same place, none has another family's different id there, and all but 6 of the rest are seen by another family within 3 frames (the 6 within 4-10 frames, each continuing the track). gate v2 (6058f4cb) FAIL on 7 cells, each beyond the seed and the null spread: synth posed 1564 to 1536 (median and tail), synth error 0.682 to 0.750 cm, all error 1.782 to 1.882 cm and off1200 error 2.101 to 2.490 cm (median and tail each) |

The alignment finds the tags (consensus recall +92 with no wrong id), and at the cheaper
setting costs the board nothing measurable. The mapper loses more than in round 2, now also
on the real runs: these reads' corners come from a refinement started on a shifted outline
of a motion-blurred tag, and live_map weighs them like any detection. Parked with round 2's
direct decode until detections carry per-corner uncertainty; direct reads then get
max(refinement residual, a measured direct-read floor). Round 2's direct decode judged again on
gate v2 (6058f4cb, seeds 0-9): FAIL on synth posed only, 1564 to 1538 (median and tail).

Three checks on the alignment's reads (cheaper setting):

- **Corners against the synth room's truth.** The 80 added reads, against base detections of
  the same tag 1-2 frames away:
  - worst-corner error, paired: median +0.02 px, p75 +0.11, p90 +0.34 (three reads near
    2.9 px);
  - the tags are smaller: side p50 22.7 px, against 31.2 px for all base detections.

  They are harder tags rather than rougher corners. The refinement already starts from the
  aligned outline; a second refinement seeded from the first changes nothing (p50 0.557 to
  0.564 px).
- **Only predictions of at least 30 px a side.** 125 of the 141 reads remain. Gate v2
  (6058f4cb) still fails:
  - synth posed 1564 to 1560 (median only);
  - all error 1.782 to 1.869 cm;
  - off1200 error 2.101 to 2.519 cm.

  The small tags cost the synth posed frames; the real runs' error rise is not theirs.
- **Reference rebuilt with the alignment's detector.** `tag_map_replay` on the current code
  with the base detector reproduces `video_map_v3.json`'s path exactly. With the alignment's
  detector the path moves a median 0.55 cm (p90 3.99). Against that reference the build
  still fails gate v2, and by more:
  - all error 1.886 to 2.064 cm;
  - off1200 error 2.661 to 3.331 cm.

  The real-run error rise is the map's, not the reference's.

### Corner refinement, round 2: the bilinear lobe polish against the board budget (2026-11-06)

Round 1's bilinear gradient-lobe polish with the clipping correction (e1), cut toward the base
refine stage's cost. Corpus as in round 1 (pooled worst corner, px; motion blur at 640x480).
Synth is the area-sampled room (`synth_scene --scene room --frames 600 --supersample 3`,
`synth_score.py`, tracked dump; base 0.272 / 0.690). Board: Raze #1, dev.931+3fde4b97, CPU 3,
staged refine stage on the recording, p50 per frame. The Daedalus bench counters (local
measurement build only) add about 0.013 ms per call, so rows marked * read high by that much.

| Attempt | Corpus median / p95 | Synth median / p95 | Motion blur 640 | Board refine (ms) | Result |
| --- | ---: | ---: | ---: | ---: | --- |
| Base (dev eb0f5b56) | 0.0296 / 0.3347 | 0.272 / 0.690 | 0.365 | 0.039 (0.052*) | |
| e1: 4 passes of 24 profiles, half-pixel profile step, 64-profile final pass, crossing iterated 3 times | 0.0195 / 0.0651 | 0.260 / 0.649 | 0.024 | 0.25* | superseded |
| Profile step 1 px | 0.0195 / 0.0651 | 0.249 | | 0.187* | superseded |
| + 8 profiles per mid pass (S1F8) | 0.0202 / 0.0677 | 0.252 / 0.626 | 0.024 | 0.127* | superseded |
| S1F8, final pass of 32 / 24 profiles | 0.029 / 0.034 | 0.252 | 0.029 / 0.033 | 0.111* (32) | lost |
| S1F8, 1 or 2 mid passes | 0.045-0.068 (1); 0.0203, motion blur p95 at 1280 0.050 to 0.131 (2) | | | 0.117* (2) | lost |
| S1F8, crossing only in the final pass | 0.0202 | 0.270 | 0.026 | | lost (synth) |
| S1F8, no crossing | 0.0199 / 0.0717 | 0.285 | 0.035, p95 1.69 | | lost |
| Final pass sized from the previous pass's line-fit residual (target 0.01 / 0.015 px) | 0.049 / 0.059 | 0.256 | | 0.096* | lost: clean edges have a small residual but still need many profiles against pixel-phase bias |
| Golden-ratio phase dither of the profile start | 0.0223 | 0.381 | | | lost |
| Profile step from the cell (0.2-0.33 cell, 0.5-1 px) | 0.0203 | 0.253 | | | no gain, small tags unchanged |
| Crossing reach 0.35 / 0.7 / 1.0 cell (0.5 kept); crossing above 0.4 / 0.9 cell (0.6 kept) | | | 0.030 / 0.085 / 0.766; 0.024 / 0.035 | | lost |
| e2: S1F8 with one crossing iteration, reused profile buffers | 0.0201 / 0.0678 | 0.255 / 0.650 | 0.025 | 0.087 (0.103*) | parked on board cost |

e2 against the base (dev eb0f5b56): 0 wrong ids and 1 false positive in both; tracked signature
1738 tracked / 304 full unchanged; tracked sightings 3651 to 3649. Per scenario, motion blur
1280x720 0.155 / 1.74 to 0.017 / 0.051 and overexposed 1920x1080 0.31 to 0.03, while small tags get
worse (640x480 median 0.0215 to 0.0272, 1920x1080 p95 0.083 to 0.164). Board, 5 alternating
rounds: recording tracked p99 (median of rounds) 1.119 to 1.167 ms, p50 0.600 to 0.645; corpus
640x480 p99 0.966 to 1.075, 1920x1080 p99 6.14 to 6.27.

e2 is parked on board cost: the recording p99 is already the widest gap to NAPA (1.12 against
0.99 ms). About 470 lobe profiles a frame run at about 1000 instructions each on the A76; the
crossing ran 1.6 times a profile before the cap. Next: lanes over four profiles under the neon
feature (byte-identical to scalar), and the base refinement below a measured cell size, where the
lobe polish loses on small tags. 640 motion blur stays at 0.025 against NAPA's 0.02.

### Corner refinement, round 3: why e2i's better corners make a worse map (2026-11-06)

e2i is e2 with lanes over four profiles (neon feature, bit-identical to scalar) and the base
refinement for cells under 5 px. Corpus 0.0200 / 0.0667, synth 0.2645 / 0.673, small tags back to
base (0.023 / 0.023 / 0.022), 0 wrong ids, 1 false positive, tracked signature unchanged. Board
(Raze #1, dev.934): refine 0.039 to 0.061 ms, recording p99 1.173 to 1.171. Targeted CI green. The
mapper gate (`benches/mapper-gate`, v2 at 6058f4cb, nulls at bd8b81c3, 10 seeds, against the base
RCB) fails it: error `all` +0.060 cm, `off400` +0.30, `off1200` +0.12. The rows below find the
cause. Shift is the mean signed move of a side along its outward normal, new against base, on the
recording's tracked detections; label mean is the same against the real-image labels, tags of 80
px and up (640x480 / 1280x720 / 1920x1080; base -0.013 / -0.102 / -0.050).

| Check | Result |
| --- | --- |
| Signed shift on the recording | 40-80 px tags +0.016 px (area ratio 1.0013); under 40 and 80 px and up 0. Label means of e2i +0.106 / +0.119 / +0.075 |
| Lobe floor 0.15 / 0.25 (0.05 kept) | corpus 0.0268 / 0.0283, shift +0.015 / +0.014: lost |
| Plateau mid-level crossing on untruncated lobes | corpus 0.0343, label means +0.077 / +0.090 / +0.054, shift unchanged: lost |
| Clipping correction off | corpus p95 0.2321, shift unchanged: lost |
| Truncated crossing reach 0.75 cell / crossing off | shift +0.051 / +0.018: lost, and the truncated path is not the shift's source |
| Own calibration (e2i corners into `tag_map_replay`, fx 566.6 against 566.5) | gate fails: `all` +0.084, `off1200` +0.21 |
| Own calibration and own offline path | gate fails: `all` +0.107 (1.786 to 1.899 cm; the base against the same path 1.786) |
| The base with every side moved 0.016 px outward, nothing else | error unchanged in every cell (`all` -0.015); one posed tail seed (p 0.07) |
| Temporal side jitter (`side_jitter.py`) | 40-80 px tags 0.663 to 0.688 px (+3.8%); under 40 and 80 px and up unchanged; the injected bias +0.0% |

The reference is not the cause: `video_map_v3.json` is the base's own `tag_map_replay` output, and
the base still wins on a path built from e2i's corners. Neither is the size bias: injected alone it
costs nothing. What e2i adds is frame-to-frame noise in the apparent size of the mid-size tags
(cells of 5-10 px), which the map reads as depth noise; the corpus and synth score each image alone
and cannot see it. `benches/mapper-gate/side_jitter.py` now screens for it in seconds. Next: the
base refinement up to 10 px cells, then the jitter's source in the lobe polish (window flips
between frames, the final pass's profile set moving with pixel phase).

### Corner refinement, round 4: C10 lands (2026-11-06)

C10 is e2i (round 3) with the base refinement for every quad whose shortest side is under 80 px,
that is, for cells under 10 px (`LOBE_MIN_CELL` 10). The lobe polish therefore runs only on cells
of 10 px and up. On the recording that is 180 of 3651 sightings, so the recording keeps the base
refinement for its mid-size tags: the lobe polish's frame-to-frame jitter there (round 3) is not
fixed, only avoided. Base dev 066def6f; x86 accuracy, CM5 timing. The dumps are byte-identical
before and after the rebase from 7452b778.

| Metric | Base | C10 | NAPA |
| --- | ---: | ---: | ---: |
| Corpus worst corner, pooled median / p95 (px) | 0.0296 / 0.3347 | 0.0208 / 0.0730 | 0.020 / 0.092 |
| Motion blur 640 / 1280 / 1920 median | 0.365 / 0.155 / 0.273 | 0.034 / 0.018 / 0.017 | 0.02 |
| Overexposed 640 / 1280 / 1920 median | 0.313 / 0.313 / 0.306 | 0.041 / 0.029 / 0.033 | 0.07-0.17 |
| Small tags 640 / 1280 / 1920 median | 0.022 / 0.025 / 0.023 | 0.022 / 0.025 / 0.023 | |
| Found / wrong ids / false positives | 5309 / 0 / 1 | 5309 / 0 / 1 | |
| Synth room-ss3, median / p95 | 0.272 / 0.690 | 0.272 / 0.690 | |
| Recording side jitter, 40-80 px tags | 0.6628 | 0.6628 | |
| Recording sightings | 3651 | 3651 | |
| Mapper gate v2 (6058f4cb, 10 seeds, nulls N1-N3, against RCB) | | PASS | |

The pooled median misses NAPA's 0.020 by 0.0008 px. The p95 and the motion-blur cells at 1280 and
1920 beat NAPA. The 640x480 motion-blur median is 0.034 against 0.02.

CM5 Raze #1, image 2026.2.0-dev.934+599c63cd, CPU 3, one session (`session.sh`, the lock held
once), 6 rounds alternating base and C10. Each cell is the median of the rounds' bench p50 / p99,
with the range over the rounds in brackets (ms).

| Input | Base p50 | C10 p50 | Base p99 | C10 p99 |
| --- | ---: | ---: | ---: | ---: |
| Recording 1280x800, tracked | 0.587 [0.584-0.605] | 0.593 [0.588-0.601] | 1.075 [1.058-1.132] | 1.089 [1.068-1.143] |
| Corpus 640x480, full search | 0.411 [0.399-0.417] | 0.424 [0.415-0.435] | 0.887 [0.857-0.938] | 0.907 [0.884-1.000] |
| Corpus 1920x1080, full search | 1.625 [1.608-1.631] | 1.673 [1.654-1.687] | 5.758 [5.723-5.795] | 5.841 [5.736-5.957] |

The recording's tracked p99 stays inside the base's round range (+0.014 ms on the median; the
paired round differences run -0.046 to +0.078), which is the landing rule. The still images pay
for the better corners: the full-search p50 is 3.2% slower at 640x480 and 3.0% at 1920x1080, both
outside the rounds' spread, and the p99 rises 2.3% and 1.4%. Next: win that cost back in the refine
stage on stills (for example, skip the lobe polish where the base pass's line-fit residual is
already small), and find the jitter's source so the lobe polish can run on cells under 10 px.

### Corner refinement, round 5: the mid-size jitter, and half-floor lobe weights (2026-11-06)

What makes the lobe polish jitter on 40-80 px tags (cells of 5-10 px), screened with
`benches/mapper-gate/side_jitter.py` on the recording's tracked dump: the 40-80 px side second
difference, rms, against dev 89f8c99b (0.6700 px). Each row runs the lobe polish from 5 px cells
(as e2i) with one change; the corpus column is the pooled worst-corner median / p95 (x86).

| Lobe from 5 px cells, plus | 40-80 px side jitter | Corpus median / p95 | Result |
| --- | ---: | ---: | --- |
| nothing (e2i on this dev) | 0.6958 (+3.9%) | 0.0199 / 0.0667 | |
| soft lobe weights (gradient less the floor) | 0.6958 (+3.9%) | 0.0182 / 0.0688 | jitter unchanged: the lobe's hard ends are not the source |
| lobe floor 0.15 / 0.25 | +4.7% / +4.2% | 0.0192 / 0.0869; 0.0305 / 0.1175 | lost |
| window radius kept from the first pass | +4.4% | 0.0193 / 0.0936, motion blur 640 0.144 | lost |
| radius not rounded to the half pixel | +13.3% | 0.0249 / 0.1131 | lost |
| fixed 5% side margin (not the ramp width) | +2.7% | 0.0181 / 0.0688 | partial |
| profile step 0.5 / 0.33 px, with the fixed margin | +2.8% / +3.7% | 0.0183 / 0.0734; 0.0188 / 0.0740 | lost: pixel phase is not the source |
| two / three final passes | +3.9% / +3.9% | 0.0177 / 0.0713; 0.0177 / 0.0720 | lost: not convergence |
| six mid passes, no early stop | +5.1% | 0.0183 / 0.0691 | lost |

The excess does not depend on image motion: binned by corner speed it is +4.5% under 4 px per
frame and +2.3% to +5.3% above (`$S/corners/jitmotion.py`), so it is not motion blur either. On the
same recording, against the base's tracked dump, NAPA's detections jitter +12.2% (m16 +12.9%),
AprilTag 3 +3.0% and OpenCV +140%. The base is already the smoothest, and every detector that
is more accurate per image moves more from frame to frame. Nothing in the refiner's window,
weights, sampling or convergence removes the excess. Under the 2026-11-06 ruling, the cost of this
jitter in the map is a mapper question (observation weighting), and it is with the mapper work.
The lobe polish stays at cells of 10 px and up.

Half-floor weights (kept). With the lobe at 10 px cells, weighting each gradient by its excess over
part of the floor (x86):

| Variant | Corpus median / p95 | Motion blur 640 / 1280 / 1920 | Result |
| --- | ---: | ---: | --- |
| C10 (dev 29dbadca) | 0.0207 / 0.0724 | 0.034 / 0.018 / 0.017 | |
| whole floor subtracted | 0.0194 / 0.0747 | 0.032 / 0.017 / 0.016 | lost on p95 (noise-free 1920 p95 0.058 to 0.085) |
| floor 0.1 | 0.0203 / 0.0849 | 0.040 / 0.017 / 0.016 | lost |
| floor 0.025, whole floor subtracted | 0.0194 / 0.0730 | 0.033 / 0.017 / 0.015 | close |
| floor 0.025, twice the floor subtracted | 0.0211 / 0.0813 | | lost |
| S1h: half the floor subtracted | 0.0194 / 0.0728 | 0.033 / 0.017 / 0.015 | kept |

S1h against C10: per-scenario medians fall in most cells, among them noise 1920 0.040 to 0.034,
underexposed 640 0.046 to 0.041, blur 1920 0.018 to 0.016. A few p95 cells rise: noise-free 1920
0.058 to 0.074, large tags 1920 0.059 to 0.066, low contrast 1920 0.049 to 0.060. Real-image label
medians are unchanged to the third decimal (p95 slightly lower). Small tags, the synth room-ss3
(0.274 / 0.730), the recording's side jitter (0.6700) and its sightings are unchanged, with
0 wrong ids and 1 false positive. Pooled, the corpus now meets NAPA's 0.020 / 0.092 on both
figures. The NEON lanes compute the same weights (bit-identical test). CM5 Raze #1 (image
2026.2.0-dev.934+599c63cd, CPU 3, one session, 6 alternating rounds, median of rounds with the range
over the rounds, ms) against C10 at dev 29dbadca:

| Input | C10 p50 | S1h p50 | C10 p99 | S1h p99 |
| --- | ---: | ---: | ---: | ---: |
| Recording 1280x800, tracked | 0.586 [0.575-0.617] | 0.579 [0.577-0.637] | 1.154 [1.115-1.226] | 1.139 [1.112-1.381] |
| Corpus 640x480, full search | 0.451 [0.439-0.459] | 0.452 [0.441-0.467] | 1.009 [0.981-1.070] | 1.022 [0.973-1.101] |
| Corpus 1920x1080, full search | 1.661 [1.644-1.695] | 1.666 [1.644-1.728] | 6.362 [6.260-6.423] | 6.358 [6.312-6.465] |

The cost is within the rounds' spread everywhere (one subtraction per lobe sample).

S1h after landing, on the generated stills gate (`tag_still_corpus`, 2a619403) and the 4K corpus
(x86, against C10 at 29dbadca; worst corner median / p95, px):

| Set | C10 | S1h |
| --- | ---: | ---: |
| Gate, all nine scenarios | 0.0470 / 0.2835 | 0.0440 / 0.2835 |
| Gate, overexposed | 0.0510 / 0.2123 | 0.0477 / 0.2168 |
| Gate, noise | 0.0635 / 0.1117 | 0.0581 / 0.1031 |
| Gate, clean / steep / blur | 0.0127 / 0.0270; 0.0198 / 0.0954; 0.0274 / 0.3688 | 0.0118 / 0.0272; 0.0188 / 0.0954; 0.0267 / 0.3688 |
| Gate small sweep | 0.0651 / 0.1595 | 0.0651 / 0.1595 |
| 4K corpus, pooled | 0.0195 / 0.0659 | 0.0178 / 0.0679 |
| 4K noise-free | 0.0146 / 0.0346 | 0.0124 / 0.0429 |
| 4K low contrast | 0.0229 / 0.0415 | 0.0207 / 0.0510 |
| 4K large tags | 0.0161 / 0.0499 | 0.0160 / 0.0584 |
| 4K underexposed | 0.0492 / 0.1047 | 0.0396 / 0.0965 |

Found, wrong ids (0) and false positives (0) are unchanged on both sets. The pattern is the same as
on NAPA's corpus: medians fall almost everywhere, while on clean, large, high-resolution tags the
p95 rises 10-25%, beyond the noise of those cells. The next step is a tail fix on those (or a
revert of S1h if the tail outweighs the medians).

### Corner refinement, round 6: the lobe floor from the quad's noise (2026-11-07)

Why S1h's half-floor weights widen the p95 on clean, large tags (round 5's 4K table): the
subtraction is a constant taken off every sample of a lobe whose length (2 to 4 samples) depends on
where the edge falls between pixels, so on a sharp edge it adds an error that varies with the pixel
phase. An ideal area-sampled step, profiles a pixel apart, gives an rms phase error of 0.015 px with
C10's hard weights and 0.019 px with S1h's at no blur, while S1h is the better from 0.5 px of blur
on (`$S/corners2/phase.py`). Both weightings drop the lobe's tails under the 0.05 floor, and that
loss is what biases the centroid; a lower floor keeps the tails, but on noisy edges it takes in
noise. So the floor follows the quad's noise: the first lobe pass that has gradients a sample or
more outside its lobes (at C10's 0.05 floor) measures their mean magnitude over the whole quad, and
the later passes end the lobe at twice that noise, at least 0.025 of the peak, with S1h's half-floor
weights. The NEON lanes compute the same floor and noise sums (bit-identical test).

x86 worst corner, median / p95 px; NAPA's corpus per size, the 4K corpus, the generated stills gate.
Every row has 0 wrong ids and found tags unchanged. "4K p95 above C10" counts the per-scenario cells
whose paired bootstrap 95% interval of the p95 change against C10 lies above zero
(`$S/corners2/crit.py`).

| Variant | Corpus pooled | 4K pooled | Gate | 4K p95 above C10 | Result |
| --- | ---: | ---: | ---: | --- | --- |
| C10 (29dbadca) | 0.0207 / 0.0724 | 0.0195 / 0.0659 | 0.0470 / 0.2835 | | |
| S1h (dev) | 0.0194 / 0.0728 | 0.0178 / 0.0679 | 0.0440 / 0.2835 | many-tags, overexposed | |
| floor 0.025, whole floor subtracted | 0.0194 / 0.0730 | 0.0171 / 0.0646 | 0.0440 | | lost: 4K low contrast p95 0.056, noise medians up |
| floor 0.025, half subtracted | 0.0195 / 0.0738 | 0.0173 / 0.0690 | 0.0452 | | lost: noise 640 median 0.045 to 0.050, jpeg up |
| floor 0.0125 / 0.035, whole subtracted | 0.0202 / 0.0766; 0.0194 / 0.0748 | 0.0189 / 0.0732; 0.0172 / 0.0669 | | | lost |
| subtraction only on lobes of 4+ samples | 0.0195 / 0.0716 | 0.0178 / 0.0669 | 0.0442 | many-tags | lost |
| weight ramping from 0 at the floor to whole at twice it | 0.0205 / 0.0741 | 0.0193 / 0.0714 | 0.0452 | | lost |
| per-profile noise, k = 2 / 3 / 4 (floor max(0.025 peak, k noise)) | 0.0207 / 0.0773; 0.0194 / 0.0703; 0.0198 / 0.0704 | 0.0196 / 0.0718; 0.0180 / 0.0627; 0.0180 / 0.0620 | | k 2: busy, many, one-tag | lost: not monotone in k, the lobe's own tails count as noise |
| per-profile noise, one sample guard, k 3, at least 3 grey levels | 0.0195 / 0.0725 | 0.0172 / 0.0614 | 0.0428 | | lost: 640 uneven light p95 0.064 to 0.078 (2-4 noise samples a profile) |
| lobe ends where the gradient stops falling | | | 0.0480 / 0.7081 | motion blur everywhere | lost: motion-blur plateaus |
| quad noise, k 2 / 3 / 4 (each pass re-measured) | 0.0186 / 0.0676; 0.0187 / 0.0678; 0.0185 / 0.0702 | 0.0166 / 0.0582; 0.0166 / 0.0583; 0.0166 / 0.0603 | 0.0430; 0.0430; 0.0433 | | close |
| quad noise k 2, at least 3 grey levels | 0.0186 / 0.0676 | 0.0166 / 0.0584 | 0.0430 | | close |
| quad noise k 2, soft whole floor / floor 0.0125 | 0.0187 / 0.0686; 0.0185 / 0.0675 | 0.0167 / 0.0616; 0.0166 / 0.0588 | | | close |
| **Q2: quad noise k 2, measured once, floor 0.025** | **0.0187 / 0.0686** | **0.0167 / 0.0604** | **0.0433 / 0.2835** | **none** | **kept** |

Q2 per scenario (C10 / S1h / Q2):

| Cell | C10 | S1h | Q2 |
| --- | ---: | ---: | ---: |
| 4K noise-free | 0.0146 / 0.0346 | 0.0124 / 0.0429 | 0.0112 / 0.0310 |
| 4K large tags | 0.0161 / 0.0499 | 0.0160 / 0.0584 | 0.0131 / 0.0425 |
| 4K low contrast | 0.0229 / 0.0415 | 0.0207 / 0.0510 | 0.0206 / 0.0378 |
| 4K busy background | 0.0151 / 0.0391 | 0.0136 / 0.0462 | 0.0116 / 0.0352 |
| 4K many tags | 0.0163 / 0.0530 | 0.0143 / 0.0596 | 0.0131 / 0.0468 |
| 4K noise | 0.0482 / 0.0890 | 0.0417 / 0.0833 | 0.0378 / 0.0769 |
| 4K underexposed | 0.0492 / 0.1047 | 0.0396 / 0.0965 | 0.0393 / 0.0877 |
| 4K blur | 0.0170 / 0.0355 | 0.0141 / 0.0296 | 0.0157 / 0.0284 |
| 1920 noise-free | 0.0152 / 0.0584 | 0.0128 / 0.0744 | 0.0109 / 0.0405 |
| 1920 large tags | 0.0162 / 0.0592 | 0.0144 / 0.0663 | 0.0132 / 0.0451 |
| 640 motion blur | 0.0342 / 1.665 | 0.0332 / 1.665 | 0.0331 / 1.665 |
| Gate clean / noise / steep | 0.0127 / 0.0270; 0.0635 / 0.1117; 0.0198 / 0.0954 | 0.0118 / 0.0272; 0.0581 / 0.1031; 0.0188 / 0.0954 | 0.0110 / 0.0267; 0.0531 / 0.1024; 0.0181 / 0.0954 |
| Gate overexposed / motion blur | 0.0510 / 0.2123; 0.0327 / 1.651 | 0.0477 / 0.2168; 0.0327 / 1.651 | 0.0506 / 0.2165; 0.0332 / 1.651 |

Every 4K per-scenario p95 is at or under C10's, and every 4K median at or under S1h's except blur
(0.0141 to 0.0157, still under C10). The gate's overexposed and motion-blur medians give back S1h's
small gain. Real-image labels (median to the fourth decimal), the range sweep (0.0296 to 0.0297 /
0.127), the synth room-ss3 (0.2749 / 0.7295), the recording's sightings (3707 tracked, 3626 full),
consensus found and its side jitter (40-80 px 0.6693 unchanged, 80 px and up 1.1901 to 1.1914) are
unchanged or within the fourth decimal, with 0 wrong ids and 1 false positive. CM5 Raze #1 (image
2026.2.0-dev.969+114b3ec9, a new image: not comparable with the dev.934 tables; CPU 3, one locked
session, 6 alternating rounds, median of rounds with the range, ms) against dev bc310279 (S1h):

| Input | S1h p50 | Q2 p50 | S1h p99 | Q2 p99 |
| --- | ---: | ---: | ---: | ---: |
| Recording 1280x800, tracked | 0.593 [0.590-0.598] | 0.594 [0.588-0.598] | 1.221 [1.176-1.301] | 1.244 [1.146-1.292] |
| Corpus 640x480, full search | 0.451 [0.442-0.463] | 0.456 [0.446-0.468] | 1.019 [0.974-1.113] | 1.041 [0.989-1.103] |
| Corpus 1920x1080, full search | 1.672 [1.651-1.694] | 1.674 [1.656-1.686] | 6.402 [6.364-6.647] | 6.471 [6.328-6.686] |

Within the rounds' spread everywhere: the noise sum runs once per quad's first measuring pass.

### Corner refinement, round 7: the lobe polish on blurred mid-size tags (2026-11-07)

The generated gate's blur tail (p95 0.369 px, NAPA 0.297) is all tags under 80 px (cells under 10
px) behind a lens blur of sigma about 2.3: the base refinement's gradient-centroid polish keeps a
window of 0.1 of the side, at most 3 px, and cuts off a ramp that wide (median 0.143 px there,
against 0.018 on the larger tags). The 640 corpus's motion blur (median 0.033, NAPA 0.020; p95
1.66) is the same case. The lobe polish (round 4) handles wide ramps, but taking it down to 5 px
cells on every quad widens the recording's 40-80 px side jitter by 4.8%. So the base path's first
(wide) pass now also measures each accepted profile's contrast over its steepest one-pixel rise,
the ramp width in pixels, averaged over the quad: about 1.5 on a sharp edge, 2.3-2.9 (p99) on the
recording's tags and over 4 on the gate's and corpus's blur. A quad from 5 px cells whose ramp
reads over 3.2 takes the lobe polish. The measure is a min/max over values the pass already loads,
so it costs nothing measurable; approach studied in NAPA (it refines blurred edges over the whole
ramp).

x86 worst corner, median / p95 px, against dev a48d9d50 (Q2). Every row has 0 wrong ids and found
tags unchanged.

| Variant | Corpus pooled | Gate | Recording 40-80 px jitter | Result |
| --- | ---: | ---: | ---: | --- |
| Q2 (dev) | 0.0187 / 0.0686 | 0.0433 / 0.2835 | 0.6693 | |
| lobe polish from 5 px cells, every quad | | | +4.8% | lost |
| from 5 px cells after a probe pass reads a lobe of 5+ samples | | | +0.4% | lost: an extra pass a quad |
| **ramp gate 3.2** | **0.0186 / 0.0665** | **0.0406 / 0.2257** | **-0.0%** | **kept** |
| ramp gate 3.6 / 4.2 | 0.0187 / 0.0667; 0.0187 / 0.0671 | 0.0411 / 0.2300; 0.0427 / 0.2374 | 0.0% | less gain |

Per scenario (Q2 / ramp gate), the cells that move; every other cell of the corpus at 640, 1280,
1920 and 4K is unchanged to the fourth decimal:

| Cell | Q2 | Ramp gate |
| --- | ---: | ---: |
| Gate blur | 0.0267 / 0.3688 | 0.0220 / 0.2149 |
| Gate motion blur | 0.0332 / 1.651 | 0.0259 / 1.081 |
| 640 blur | 0.0212 / 0.1477 | 0.0193 / 0.0794 |
| 640 motion blur | 0.0331 / 1.665 | 0.0242 / 0.8213 |
| 1280 blur | 0.0156 / 0.0389 | 0.0156 / 0.0344 |
| 1280 motion blur | 0.0169 / 0.3578 | 0.0165 / 0.0499 |

No per-scenario p95 interval lies above Q2's (`$S/corners2/crit.py`). The gate's blur p95 is now
under NAPA's (0.215 against 0.297). The 640 motion-blur median is at 0.024 against NAPA's 0.020, and
the gate's steep p95 (0.095 against 0.048: one 0.97 px corner and the small steep tags) is untouched;
both stay open. Real-image labels: medians unchanged to the fourth decimal, p95 1280 1.847 to 1.821,
1920 3.015 to 2.885, 640 0.988 to 0.989. The range sweep, the recording's sightings (3707 tracked)
and its side jitter (40-80 px 0.6693 to 0.6691, 80 px and up 1.1914 unchanged) are unchanged; the
synth room-ss3 improves (0.2749 / 0.7295 to 0.2689 / 0.7148). On dev f65cd076 (the staged group's
probation windows and the joint lock) both arms give the same dumps byte for byte. CM5 Raze #1
(image 2026.2.0-dev.980+7dc8031f, a new image: not comparable with the dev.934 or dev.969 tables;
CPU 3, one locked session, 6 alternating rounds, median of rounds with the range, ms), a48d9d50
against the change on it:

| Input | Q2 p50 | Ramp gate p50 | Q2 p99 | Ramp gate p99 |
| --- | ---: | ---: | ---: | ---: |
| Recording 1280x800, tracked | 0.581 [0.578-0.586] | 0.582 [0.579-0.595] | 1.073 [1.062-1.087] | 1.071 [1.059-1.088] |
| Corpus 640x480, full search | 0.446 [0.439-0.468] | 0.451 [0.444-0.458] | 0.957 [0.952-1.071] | 0.966 [0.946-1.079] |
| Corpus 1920x1080, full search | 1.641 [1.619-1.692] | 1.641 [1.633-1.646] | 6.267 [6.205-6.459] | 6.234 [6.070-6.277] |

Within the rounds' spread everywhere.

### Corner refinement, round 8: profiles clear of the adjacent side at acute corners (2026-11-07)

The generated gate's steep p95 (0.095 px against NAPA's 0.048) is not the line offsets: on the tail
tags the fitted sides pass within 0.01 px of the truth at their midpoints. The error sits at the
corners under 90 degrees (29-45 degrees on a steep view), where the base refinement's
gradient-centroid polish (cells under 10 px) starts a side's profiles 5% of the side from the
corner. Within `radius / tan(angle)` of an acute corner (5.2 px for a 3 px window at 30 degrees) a
profile also crosses the adjacent side, whose falling ramp eats into the inner half of this edge's
lobe and pulls the centroid outward. The line tilts toward the corner, and the corner, where two
lines meet at 30 degrees, moves by twice that. So on quads whose sides are all 32 px or more (4 px
cells), each side's profiles now start past that distance from an acute end (at most 30% of the
side). On smaller quads the dropped profiles cost more in line noise than the bias they remove.

Gate, x86 worst corner, median / p95 px (paired against dev; "better / worse" counts tags that
move by more than 0.005 px):

| Variant | Steep | Steep small | Gate pooled | Result |
| --- | ---: | ---: | ---: | --- |
| dev (round 7) | 0.0180 / 0.0927 | 0.0785 / 0.2201 | 0.0406 / 0.2248 | |
| trim every side, window + 0 / 1 / 2 px | 0.0180 / 0.0630; 0.0164 / 0.0646; 0.0163 / 0.0697 | 0.0766 / 0.2289; 0.0683 / 0.2417; 0.0680 / 0.2839 | 0.0398 / 0.2290; 0.0392 / 0.2362; 0.0391 / 0.2415 | lost: small steep tags' tail (46 better, 24 worse at + 0) |
| trim by window - 0.75 / - 1.5 px | 0.0180 / 0.0874; 0.0180 / 0.0927 | 0.0785 / 0.2277; 0.0785 / 0.2201 | | lost: no steep gain |
| trim sides of 40 px and up only | 0.0180 / 0.0630 | 0.0785 / 0.2287 (2 better, 3 worse) | 0.0403 / 0.2297 | lost: one 29 px tag's long sides |
| **trim on quads whose sides are all 32 px and up** | **0.0180 / 0.0630 (11 better, 0 worse)** | **0.0784 / 0.2201 (4 better, 0 worse)** | **0.0400 / 0.2248** | **kept** |

On the 77 steep tags both find, Eidos is now 0.0162 / 0.0466 and NAPA 0.0210 / 0.0456; the
remaining gap over all 84 is the 7 steep tags NAPA does not find, and the 0.97 px corner (a 31 px
tag) is unchanged. The corpus at 1280, 1920 and 4K gives the same dumps byte for byte; at 640 three
steep-angle tags move (0.042 to 0.032, 0.0557 to 0.0577, one under 0.001), so that cell's p95 is
0.0555 to 0.0574 (paired interval [0, +0.002]). No per-scenario p95 interval lies above dev's. Real
image labels (medians 0.6212 to 0.6211, 0.8302 to 0.8304, 0.5199 to 0.5195), the recording's
sightings (3681 tracked, the same as dev at d5ab9b09 after the band stride) and side jitter (40-80
px 0.6696 to 0.6697), the range sweep and the synth room-ss3 (0.2679 / 0.6743) are unchanged.
CM5 Raze #2 (image 2026.2.0-dev.993+e1097ec7, CPU 3, one locked session, 6 alternating rounds,
median of rounds with the range, ms) against dev d5ab9b09:

| Input | dev p50 | Trim p50 | dev p99 | Trim p99 |
| --- | ---: | ---: | ---: | ---: |
| Recording 1280x800, tracked | 0.576 [0.573-0.579] | 0.576 [0.571-0.579] | 1.064 [1.054-1.078] | 1.065 [1.049-1.082] |
| Corpus 640x480, full search | 0.451 [0.444-0.458] | 0.448 [0.444-0.454] | 0.976 [0.966-1.019] | 0.980 [0.949-1.046] |
| Corpus 1920x1080, full search | 1.623 [1.609-1.631] | 1.635 [1.624-1.669] | 6.187 [6.125-6.291] | 6.172 [6.081-6.251] |

Within the rounds' spread: the trim is four side lengths a pass and two corner cosines a side.

### Recording tracking layer, round 4: an adaptive full-search schedule (2026-11-06)

What drives the base's 304 full-search frames on the recording:

- the schedule (every 8 frames): 225;
- the change cue: 46;
- track losses: 32;
- the start: 1.

Only 14 of them start a track. Another 23 tracks start on tracked frames, for tags that come
into view inside another tag's window.

The variants back the schedule off: the interval doubles after each full search that starts
no track, up to a cap, and returns to 8 frames when a full search starts a track. The reset
variants also return it to 8 on:

- a track started on a tracked frame;
- a dropped track;
- no live track.

New-tag latency counts the frames from a tag's appearance until tracked reports it. An
appearance is a frame where at least two of NAPA, AprilTag, OpenCV and Eidos full report the
tag, with no such frame in the 15 before: 36 appearances. As references, Eidos full has mean
latency 1.42 frames and NAPA 1.86.

CM5: one session, 6 alternating rounds, same binary for all three (the variants set the cap
and resets through the environment, an experiment only).

| Variant | Full-search frames | Output (x86, recording) | New-tag latency, mean / p90 / max (frames) | Tracked p50 / p99 per round (median of 6) |
| --- | ---: | --- | --- | ---: |
| Base (dev 159e52db) | 304 | 3651 sightings, 3581/3754 consensus | 2.94 / 7 / 16 | 0.602 / 1.119 (1.103-1.162) |
| Cap 16, every reset | 211 | 3627, 3562/3760 | 4.03 / 10 / 22 | 0.573 / 1.111 (1.077-1.151) |
| Cap 32, reset on any started or dropped track | 171 | 3616, 3549/3760 | 4.83 / 14 / 23 | 0.566 / 1.118 (1.086-1.145) |
| Cap 32, full-search starts only (x86 only) | 136 | 3583, 3515/3761 | 5.63 / 13 / 23 | - |
| Cap 64, full-search starts only (x86 only) | 107 | 3516, 3450/3761 | 8.49 / 23 / 32 | - |

Not pursued: no variant was judged on the mapper gate.

- **Recall.** Every variant loses sightings. Of the 66 that the cap-32 reset variant loses,
  48 are on tracked frames, of tags no track held: tags found later, so missed on every frame
  in between.
- **p99.** It does not move. The 21 slowest frames of a round are still 11-18 full searches;
  the rest are recovery and tracked frames lifted by jitter. Full-search frames run p50
  0.93 ms, max 1.15. p99 would only fall below them with fewer than about 20 full searches
  over the 2042 frames.
- **p50.** It falls 0.03-0.04 ms, by the fewer full searches.
- **Cue check.** The change cue does not separate the scheduled full searches that find a
  new tag: their change values were 2.9-19.1, the same range as the rest.

On this recording the p99 gap is the full-search frame's cost (the speed lane's 0.85 ms
target), not the number of full searches.

### Full search front half, round 1: the mask's run emission (2026-11-06)

The full search's front half on one A76 core, per 1280x800 recording frame (dev 8d4efdb4,
p50, counters from `perf_event_open` in a local probe):

| Stage | ms | Notes |
| --- | ---: | --- |
| Half level (Styx `box_downscale_luma_in`) | 0.143 | 412K cycles, IPC 0.63, 15.1K last-level misses: memory-bound |
| Half-level mask (adaptive mean, radius 3, runs) | 0.283 | 677K cycles, IPC 2.1; run emission 137K, column sums 166K |
| Coarse level | 0.019 | |
| Coarse mask | 0.087 | |

About 7300 runs a frame on the half level. The NEON radius-3 emitter cut each 64-pixel word's
runs with a push per run and a loop exit per word that mispredicts on busy rows. It now
writes each flip's x straight into the run buffer, read as alternating starts and ends
(`RowRun` is `repr(C)`), the first eight flips of a word without a branch each. The runs are
byte-identical (`compact_runs_match_mask_runs_on_rows_of_many_words`, aarch64 under qemu).

CM5 Raze #1 (image dev.934), CPU 3, services stopped, one session, 6 alternating rounds:

| Measure | Base (dev 8d4efdb4) | Flat emission |
| --- | ---: | ---: |
| Probe, half-level mask p50 | 0.287 | 0.276 |
| Probe, coarse mask p50 | 0.088 | 0.086 |
| Probe 1080p, half-level mask p50 | 0.412 | 0.408 |
| Recording tracked, 304 full-search frames, p50 (mean of 6 rounds) | 0.922 (0.918-0.930) | 0.913 (0.906-0.922) |
| Recording tracked, all frames p50 / p99 | 0.591 / 1.121 | 0.587 / 1.142 |
| 1080p full search (300 frames), p50 (mean of 6 rounds) | 1.332 (1.305-1.373) | 1.346 (1.324-1.364) |

Dumps: byte-identical in all 12 board runs of each input, and on x86 (recording full and
tracked). The 1080p rows move with the half level's time, which both binaries build with the
same Styx code (0.33-0.37 ms by round): the frame's order in its round moves that by up to
0.03 ms, more than the mask's gain at 1080p (0.004 ms in the probe).

Tried and lost: the column-sum update fused into the threshold pass (0.344 and 0.285 ms with
one block or one word of lookahead, against 0.276: stores forwarded into the next loads stall).

### Full search front half, round 2: prefetching the mask's entering row (2026-11-06)

The column update of the adaptive mask (`add_sub_u8_rows_to_u16_row`, NEON stride 1) adds the
row entering the 7-row window and subtracts the one leaving it, about 166K cycles a half
level. The leaving row was read 7 rows earlier and is still cached; the entering one starts a
new stream each row. One `prfm pldl1keep` per 64 columns, 1 KB ahead in the entering row
(about one 640-pixel row of the half level). An earlier probe found 640 to 2560 bytes alike.

CM5 Raze #1 (image dev.934), CPU 3, services stopped once, one session under the board lock,
6 alternating rounds, base dev 066def6f. Differences are candidate minus base, per round:

| Measure | Base mean | Prefetch mean | Per-round difference | Rounds faster |
| --- | ---: | ---: | --- | ---: |
| Probe, half-level mask p50 | 0.2763 | 0.2666 | -0.008 -0.007 -0.008 -0.012 -0.015 -0.007 | 6/6 |
| Probe, coarse mask p50 | 0.0854 | 0.0847 | -0.001 each round | 6/6 |
| Recording tracked, 304 full-search frames, p50 | 0.922 | 0.915 | +0.007 +0.007 -0.019 -0.015 -0.013 -0.008 | 4/6 |
| Recording tracked, all frames p50 | 0.601 | 0.597 | +0.005 +0.008 -0.018 -0.007 -0.001 -0.007 | 4/6 |
| Recording tracked, all frames p99 | 1.165 | 1.119 | -0.201 -0.009 -0.019 -0.029 -0.050 +0.031 | 5/6 |

Runs (probe hash) and dumps byte-identical in all 12 runs. Kept.

Tried on top of the prefetch and lost. Same board, same method, one session each; every
candidate's runs and dumps were byte-identical to the base:

| Attempt | Half-level mask p50, per-round difference | Coarse mask | Full-search frames p50 | Result |
| --- | --- | ---: | ---: | --- |
| Window sums split by even and odd pixels: four `ld2` deinterleaving loads and 7 adds per 16 windows (12 before), one `umlal` per 8 pixels, the masks put back in order with `trn1` | +0.001 (5 of 6 rounds slower) | -0.0004 | +0.002 (3/6 slower) | lost: fewer vector operations, no gain. The threshold pass is not bound by its adds |
| Run emission with two flip chains per 64-bit word (the low and the high 32 bits, four slots each without a branch) instead of one chain of eight | +0.010 (6/6 slower) | +0.002 | +0.019 (6/6 slower) | lost |
| The NEON radius-3 kernel also on the first and last three rows (window count 28-42 in place of 49), which the portable bit route takes today | +0.012 (6/6 slower) | +0.002 | +0.018 (6/6 slower) | lost |

The last two were checked against a control: an unchanged build of the base from the same
worktree, which matched the base to 0.0004 ms. Both lose about 0.01 ms on the half level
and 0.002 on the coarse level, by much more than the cost of the code they change. That
points to a code-placement effect on the hot loop, which was not followed up.

Fusing the coarse build into the coarse mask, so the coarse level is never written, was not
built. The whole coarse build costs 0.019 ms, and the box filter's arithmetic stays, so
removing the coarse level's store and reload saves less than that. The coarse level is never
built on a full-search frame (below), so the fusion cannot move the 0.85 ms target.

Where the coarse pass runs: in the tracked detector it runs on the first tracked frame after a
full search, not on the full-search frame (`TrackedTagDetector::begin_frame_state`). The coarse
build and coarse mask therefore do not count toward the full-search frames' 0.85 ms target;
they count toward the frame after it and toward a still's full search (`apply_still_into`).

### Full search front half, round 3: a noise-floor-gated tile threshold (2026-11-06)

The idea: raise the radius-3 mask's offset where the image is noisy or textured, so noise
emits fewer runs and the quad stage has fewer candidates. The floor is computed inside the
mask pass, with no separate pass. Every fourth row adds `|p(x + 1) - p(x)|` into 16x16 tiles.
A tile's floor is the lowest mean of the tiles in its own column and the two next to it, over
the two complete bands above. The tile's offset is `max(7, k * floor)`, and the first band
keeps the plain offset. The floor uses only the level's pixels and rows already read. Because
of that it does not depend on how the level is built, and the sliced and whole-frame passes
give the same offsets. Portable only, x86. With the gate off, all 10 inputs were
byte-identical to dev.

Recall, napa-compare gates, gate off / k = 2.0 / k = 2.5:

| Measure | Off | k 2.0 | k 2.5 |
| --- | ---: | ---: | ---: |
| Corpus pooled found (wrong IDs 0 throughout) | 5309/5521 (96.16%) | 5301 (96.02%) | 5287 (95.76%) |
| Steep-angle / noise / many-tags found | 118 / 314 / 906 | 115 / 312 / 904 | 114 / 311 / 901 |
| Small-tags / motion-blur / blur found | 373 / 296 / 282 | 373 / 296 / 282 | 371 / 294 / 281 |
| Low-contrast, range | 307/309, 786 | unchanged | unchanged |
| Real stills label recall, 640 / 720 / 1080 | 7735 / 14626 / 16991 | 7490 / 14465 / 16883 | 7350 / 14340 / 16755 |
| Real stills wrong IDs, 640 and 720 | 4 | 5 | 5 |
| Recording tracked sightings, consensus | 3651, 95.39% | 3647, 95.34% | 3651, 95.42% |
| Recording full sightings | 3573 | 3564 | 3565 |

Corners did not change.

Time, x86 core 10, p50 ms, median of 3 alternating rounds (front probe):

| Input | Runs per frame, off / 2.0 / 2.5 | Mask, off / 2.0 / 2.5 | Quads, off / 2.0 / 2.5 |
| --- | --- | --- | --- |
| Noise 1080p | 30033 / 18533 / 14025 | 0.35 / 1.9 / 1.9 | 1.33 / 0.62 / 0.47 |
| Overexposed 1080p | 15472 / 14339 / 13511 | 0.31 / 1.8 / 1.4 | 0.45 / 0.71 / 0.54 |
| One tag 1080p | 918 / 918 / 918 | 0.19 / 0.54 / 0.51 | 0.06 / 0.07 / 0.06 |
| Recording 1280x800 | 6838 / 6721 / 6580 | 0.15 / 0.70 / 0.67 | 0.30 / 0.29 / 0.25 |

The floor alone, measured with k = 0.1 so that no tile is raised and the runs are identical:
recording mask 0.150 to 0.221 ms (+0.07, +47%), noise 1080p 0.31 to 0.45 ms. The rest of the
added time is the prototype's gated row kernel, which runs once per 16-pixel tile.

Lost, at both k. Quad time does follow the runs on noise, but the recording frames lose only
2 to 4% of their runs. Even with a perfect gated kernel, the floor's cost (+0.07 ms on x86)
is larger than the best-case quad saving on those frames (0.01 to 0.05 ms). Recall also drops
on the real stills (0.6 to 5%) and on steep angles. No SIMD kernel and no board time were
spent on it.

### Quad pyramid, round 1: a point-sampled level and size bands (2026-11-06)

There were two ideas, both meant to cut the work before the quad stage, and both prototyped
on x86 only:

- **Point-sampled level.** Build the level by taking one pixel every `s` pixels instead of a
  2x2 box average, and choose the box only on noisy frames. The prototype gathers the level
  in the bench. Detections do not depend on whether the sampling is fused into the mask
  pass, so no mask kernel was written.
- **Size bands.** Keep the half level for components whose smaller side is below a band, and
  leave the bigger ones to the quarter-size coarse pass. The quads come from run extremes
  (round 2 of this lane, still open), with the coarse minimum lowered so the two levels
  overlap.

Recall, napa-compare gates (corners unchanged throughout):

| Measure | Dev | Stride 2 | Stride 3 | Band 120 / 50 | Band 80 / 34 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Corpus pooled found (wrong IDs 0 throughout) | 5309 (96.16%) | 5308 (96.14%) | 5301 (96.02%) | 5281 (95.65%) | 5286 (95.74%) |
| Steep-angle found | 118 | 116 | 125 | 95 | 98 |
| Range 640 found | 786 | 743 | 677 | 782 | 782 |
| Small-tags found | 373 | 373 | 364 | 373 | 373 |
| Real stills label recall, 640 / 720 / 1080 | 7735 / 14626 / 16991 | 6998 / 14040 / 16589 | 4791 / 10327 / 15511 | 8143 / 14822 / 16969 | 8146 / 14831 / 16997 |
| Recording tracked sightings | 3651 | 3572 | 3163 | 3675 | 3675 |

Cost, user instructions on the 1080p corpus and on the recording (tracked), compared with
the same quads without bands: 120 / 50 gives -23% and -5%, and 80 / 34 gives -23% and -6%.
The point-sampled arm was not costed, because its gather sits in the bench.

Both lost:

- **Point sampling.** At stride 2 it loses 43 range tags, 400 to 740 real-still labels and
  79 recording sightings; stride 3 is far worse. The box average is what keeps borders 1 to
  2 px wide visible on the level. A point sample can step over them, and on sensor frames
  the averaging also takes out noise. A noise-floor choice would pick the box on nearly
  every real frame, so the saving would not show up live. When the camera hardware builds
  the level (Styx's `PreferHardware` source), the box costs no CPU anyway.
- **Bands.** They save work, but they lose 23 to 28 corpus tags, mostly steep-angle ones,
  and most of the run-extremes gain on the real stills. The band was tried on both the
  larger and the smaller side; the larger side reached 95.63%.

### Quad pyramid, round 2: quads from run extremes (2026-11-06)

The idea: read each component's quad from the outermost pixels of its runs instead of
tracing its border. One fold per row gives the component's extremes in 16 directions. The
candidate is the largest quad on those points. It is accepted when no other hull point lies
more than 5% of the perimeter outside it, and no row end lies more than 10% of the perimeter
inside it (the row-end test catches concave outlines). With no trace, no bit planes and no
Douglas-Peucker step, this should have been a cheaper quad stage.

Arms, napa-compare gates on x86:

- **Extremes:** the extremes quads replace the traced ones.
- **Both:** trace every component and also decode every extremes quad.
- **Bothd:** as both, but leave out an extremes quad that matches a traced quad within 1.5 px.
- **Missed:** as bothd, but emit extremes quads only for components the trace kept no quad
  for.
- **Missed 24:** missed, with extremes quads only below 24 level pixels a side.

| Measure | Dev | Extremes | Both | Bothd | Missed | Missed 24 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Corpus pooled found (wrong IDs 0 throughout) | 5309 (96.16%) | 5302 (96.03%) | 5309 | 5309 | 5309 | 5309 |
| Steep-angle found | 118 | 111 | 118 | 118 | 118 | 118 |
| Real stills label recall, 640 / 720 / 1080 | 7735 / 14626 / 16991 | 8230 / 14967 / 17140 | 8285 / 15005 / 17174 | 8229 / 14967 / 17134 | 8215 / 14957 / 17127 | 8204 / 14931 / 17072 |
| Real stills wrong IDs, 640 / 720 / 1080 | 4 / 4 / 9 | 4 / 4 / 8 | 4 / 4 / 9 | 4 / 4 / 9 | 4 / 4 / 9 | 4 / 4 / 9 |
| Recording tracked sightings (consensus) | 3651 (3581) | 3682 (3602) | 3690 (3606) | 3671 (3592) | 3666 (3588) | 3642 (3572) |

Corners stayed the same, or within 0.002 px at the p95.

The corpus loss with extremes alone is 7 steep-angle tags. In the one traced, the trace
quad has a corner about 12 px off the truth and still decodes, at hamming 3. The extremes
quad is within about 1 px of the truth but does not decode, so these are marginal decodes.

Cost, user instructions per frame. "Tail" is the 20 slowest 1080p corpus frames:
textured overexposed, noise, clutter, blur and jpeg frames.

| Arm | 1080p corpus mean | Recording mean | Tail |
| --- | ---: | ---: | ---: |
| Dev | 13.4 M | 3.42 M | 32.5 M |
| Extremes | +9.8% | -1.9% | +70% |
| Both | +59% | +29% | not measured |
| Bothd | +58% | +24% | +144% |
| Missed | +55% | +23% | +136% |
| Missed 24 | +53% | +21% | +135% |
| Missed, no extremes quad emitted | +24% | +14% | +43% |

A profile shows where the cost goes. Grid sampling for decode rises from 6% to 15% of
instructions, and the Otsu level and dictionary lookup rise with it. The extremes quads let
through many small convex texture blobs that the trace's Douglas-Peucker step turns away,
and every one of them is decoded. The size cap barely helps because the blobs are small.
The last row shows that even computing the extremes for every component costs more than the
budget, before anything is decoded.

A pre-decode check was also tried: the decoder's own border rule (at most 50% of the border
ring bright at the grid's Otsu level) on one point per cell, before the 3x3 grid read. It
added instructions: +7% on dev's corpus with no slack, and missed + check reached 23.1 M. The
blobs have dark borders, so the check rejects almost nothing, and what turns them away is
the dictionary lookup.

Lost. The recall gain is real, but no arm met the cost budget: at most +10% on the tail and
+5% on the corpus and recording means. The best arm was +135% on the tail.

**The real-still labels are incomplete.** The extremes arm found 80 new "false positives" on
the 640 real stills, and 76 of them decode to IDs 0 to 32, the labels' own range. A random
junk decode would land there about 6% of the time. 27 of them are found at the same place
and ID by NAPA, OpenCV or the AprilTag detector. All 24 in a random sample of crops are real,
unlabelled tags, most of them under 20 px a side. At 720 the picture is the same: 136 new,
56 confirmed by another detector. So the "false positives" counts on the real-still sets
include real tags the labels miss, and should be read that way. The label files are
external and were not changed.

### Quad pyramid, round 3: why the trace route loses small tags (2026-11-06)

Round 2's missed arm decoded about 480 / 331 / 136 real-still tags (640 / 720 / 1080) that
the trace route loses. For each one gained at 640 and 720, the traced contour with the same
bounding box was logged with its outcome:

| Cause | 640 (481) | 720 (333) |
| --- | ---: | ---: |
| Douglas-Peucker leaves 5 to 9 vertices; contour under 16 level px, so no hull fallback | 428 | 247 |
| Douglas-Peucker collapses to 2 or 3 vertices (a larger contour joined to a nearby dark edge) | 18 | 39 |
| 5 to 9 vertices at 16 px or more, still not four after the hull fallback | 7 | 10 |
| Not convex (a notch in the border) | 7 | 4 |
| No matching extremes quad or traced contour, or the trace quad's box is off | 21 | 33 |

The size, aspect and hole gates cost nothing: both routes see the same components. The main
cause is small tags, about 14 to 20 px a side in the frame. Their outlines step at pixel
scale, and the perimeter-fraction tolerance keeps those steps as extra vertices.

Fixing it in the trace route, x86 (dev cost: 13.39 M instructions on the 1080p corpus, 3.43 M
on the recording, 32.56 M on the 20-frame tail):

| Hull fallback for small contours | Real stills gained, 640 / 720 / 1080 | Recording tracked | Corpus mean | Recording mean | Tail |
| --- | --- | ---: | ---: | ---: | ---: |
| Dev (from 16 px) | 0 / 0 / 0 | 3651 | 0 | 0 | 0 |
| From 8 px | +430 / +260 / +57 | 3627 | +12% | +1.9% | +36% |
| From 4 px (1 px: the same output) | +476 / +292 / +71 | 3627 | +18% | +3.4% | +58% |
| From 4 px, at most 5 vertices | not gated | not gated | +9.3% | +2.2% | +30% |
| From 8 / 10 / 12 px, the contour filling 88% of the hull quad | +70 / +38 / +12 at 8 px (+29 / +20 / +9 at 12) | 3626 | +3.3% / +1.8% / +0.7% | ~0 | +8.4% / +3.6% / +0.7% |

The corpus stayed at 96.16% with 0 wrong IDs, and corners and real-still wrong IDs stayed
the same in every arm. The new real-still "false positives" grow with the gain. Like the
round 2 ones, they are most likely the unlabelled real tags.

Recording tracked sightings drop by 24 or 25 in every arm, while the full search gains up to
45. The tracked losses are runs of frames where a tag entering the view is picked up a few
frames later (1176 to 1185 and 1631 to 1684), so the schedule changes when the extra
candidates appear.

Lost. Hull-fitting the small contours costs about +12% on the tail before anything extra is
decoded: the fallback with a fill check that rejects every small quad still adds 3.9 M per
frame. The fill check that brings the cost within budget keeps only 15% of the gain, because
a small tag's traced outline fills less of its quad than texture does. A cap on the vertex
count does not separate tags from texture either. This agrees with the earlier hard-tags
finding that a wider hull fallback adds cost. Its "false positives" are, at least in part,
these real small tags.

### Quad pyramid, round 4: the recording's tracked count depends on the fine sweep's phase (2026-11-06)

Round 3's fill-checked arm from 12 px (+0.7% on the corpus mean, about 0 on the recording,
+0.7% on the tail; +29 / +20 / +9 real-still tags, 0 wrong IDs) failed only on recording
tracked sightings, 3651 to 3626, while the full search rose. I traced frames 1176 to 1185 and
1631 to 1684 with the per-frame tracked report:

- The full-search schedule matches on those frames, and no spurious track takes a slot.
  Nothing suppresses a re-detect.
- The entering tags (2 and 11 at 1176) are first found by the full-resolution fine band, the
  sweep of 12 overlapping bands that runs on light tracked frames. On dev the sweep reaches
  their band (2) at frame 1176. With the arm it is at band 11 there.
- The sweep moves one band per fine pass, and the arm runs 600 fine passes against dev's 588
  (frames shift between light and heavy). So its phase drifts, and each entering tag is found
  earlier or later.
- Most of the remaining losses follow from that. A track picked up later re-finds its tag
  later through its own window, at frames 1217 to 1229.

The sweep's phase alone moves the count. Tracked sightings with the sweep started at each
of its 12 bands (the gate always starts at band 0):

| Start band | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | Median |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Dev | 3651 | 3606 | 3607 | 3623 | 3625 | 3643 | 3632 | 3596 | 3590 | 3590 | 3648 | 3602 | 3615 |
| Fill from 12 px | 3626 | 3652 | 3647 | 3611 | 3623 | 3636 | 3638 | 3632 | 3635 | 3597 | 3623 | 3648 | 3633.5 |

Dev's gate value (3651) is its best start of the 12. Over the starts, the arm is +18.5 on the
median and +12.9 on the mean, its worst (3597) is above dev's worst (3590), and it is better
at 8 of the 12 starts. So it does not pick up entering tags later on average. The single
gate number moves by about 60 with the phase, so a change that adds or drops fine passes
should be judged over the starts, as the mapper gate is judged over seeds.

No scheduler defect was found, so no tracked-path fix was made. A sweep driven by the frame
number would not drift, but it would trade the drift for aliasing with the full-search
period. That is not a small change.

### Full search front half, round 4: code alignment of the hot mask loop (2026-11-06)

Round 2 found unrelated edits moving the half-level mask by 0.01-0.02 ms, which pointed at code
placement. This round tested whether aligning the code recovers that time. CM5 Raze #1
(dev.934), CPU 3, one session under the board lock, 6 alternating rounds, base dev 02d9095f.
Runs (probe hash) and dumps were byte-identical in every run. Differences are the candidate's
mean minus the base's, with the number of faster rounds of 6:

| Variant | Half-level mask p50 | Full-search frames p50 (304) | All frames p50 / p99 |
| --- | ---: | ---: | ---: |
| Base | 0.2654 | 0.8945 | 0.573 / 1.086 |
| Control: the base binary again (same md5) | -0.0003 (5/6) | -0.0025 (3/6) | +0.001 / -0.001 |
| The column update and the radius-3 compact-run row kernel (NEON, stride 1) `#[inline(never)]` | -0.0004 (6/6) | +0.0028 (2/6) | +0.003 / +0.024 (0/6) |
| `-C llvm-args=-align-loops=64`, whole program | -0.0001 | +0.0017 (2/6) | +0.003 / +0.011 |
| The two kernels `#[inline(never)]` plus `-align-all-functions=6` (64-byte entries) | -0.0002 | +0.0084 (0/6) | +0.008 / +0.018 |

Lost: no variant moves the mask by more than the control does. Two notes:

- The release profile uses `lto = "fat"`, so machine code is generated only when the final
  binary links. A codegen flag given to one library crate (here `-C llvm-args` on
  `eidos-mask`) has no effect: that build's binary was byte-identical to the base. Any
  alignment flag therefore applies to the whole program and belongs in the consumer's build.
  Stable Rust has no source-level function alignment.
- The half-level mask stays within 0.0005 ms of the base under every layout tried. The
  0.01-0.02 ms swings in round 2 do not come from this loop's alignment.

### Full search front half, round 5: the Styx box2 prefetch in place (2026-11-06)

This round re-times the joint pin 23dc6803 (Daedalus 6d651e1, Styx a8fa1b4, which carries
the box2 prefetch) against its parent 6b352282. CM5 Raze #1 (dev.934), CPU 3, one session
under the board lock, 6 alternating rounds. Runs, the probe hash and the dumps were
byte-identical in every round.

| Measure | 6b352282 | 23dc6803 | Per-round difference | Rounds faster |
| --- | ---: | ---: | --- | ---: |
| Probe, half-level build p50 | 0.1378 | 0.1233 | -0.017 -0.014 -0.014 -0.013 -0.016 -0.013 | 6/6 |
| Probe, coarse build p50 | 0.0197 | 0.0187 | -0.001 -0.001 -0.001 -0.001 -0.001 -0.000 | 6/6 |
| Recording tracked, level build (median of `level_ms`) | 0.137 | 0.111 | -0.028 -0.025 -0.023 -0.029 -0.026 -0.028 | 6/6 |
| Recording tracked, 304 full-search frames p50 | 0.9025 | 0.8744 | -0.040 -0.031 -0.020 -0.025 -0.028 -0.023 | 6/6 |
| Recording tracked, 304 full-search frames p99 | 1.219 | 1.207 | -0.153 +0.236 +0.060 -0.096 -0.156 +0.037 | 3/6 |
| Recording tracked, all frames p50 / p99 | 0.582 / 1.079 | 0.554 / 1.054 | p50 -0.027 -0.024 -0.030 -0.024 -0.029 -0.033 | 6/6 |
| Corpus 1920x1080, first 300 frames, full p50 / p99 | 1.287 / 5.487 | 1.259 / 5.295 | p50 -0.098 +0.083 -0.065 -0.027 -0.037 -0.025 | 5/6 |

On the board the prefetch saves 0.028 ms per recording frame, against an estimate of -0.05
ms from the Styx micro-bench. The whole saving is in the level build: its in-place time falls
by 0.026 ms, the same on every kind of frame. These benches copy each frame into its buffer
just before the timer starts, so part of the frame is still in the A76's caches when the
level is built. That leaves less for the prefetch to hide than a cold frame would. Whether the
build also overlaps other work was not measured.

On the live path the ISP supplies the level, so this saving applies only to the CPU-level path
(stills, and cameras without an ISP level). There, the full-search frames are at 0.874 ms
against the 0.85 target.

### Full search front half, round 6: the PiSP's half-size level against box2 (2026-11-06)

On the live path the PiSP back end supplies the half-size level. This round checks what its
pixels cost the detector, using 300 live tagless frames from Raze #1's camera recorded by Styx.
Each frame has the full luma, the PiSP level and Styx's CPU box2 level of the same luma. The
level was attached as a companion, untimed. Raze #1 (dev.934), CPU 3, one session under the
board lock per set, 6 alternating rounds. The per-frame counts were identical in every round,
and identical to x86.

| Per frame (mean), box2 → PiSP | Lanczos-3 resampler (66.5% of pixels identical, max diff 38) | 2x2 box (89.7% identical, max diff 2) |
| --- | ---: | ---: |
| Runs | 4951 → 5302 (+7.1%) | 4982 → 4978 (-0.1%) |
| Components / traced | 435 → 515 (+18.4%) / 80 → 90 | 472.5 → 471.5 (-0.2%) / 77.5 → 77.5 |
| Contours | 89.6 → 104.4 (+16.5%) | 87.2 → 87.3 (+0.1%) |
| Candidate quads / decode attempts | 19.2 → 19.5 / 18.4 → 18.0 | 16.7 → 16.6 / 14.3 → 14.2 |
| Detections (none expected) | 0 / 0 | 0 / 0 |
| Quad stage p50, ms | 0.216 → 0.242 (+0.026, 6/6 rounds) | 0.212 → 0.210 (-0.001) |
| Full search p50, ms | 0.510 → 0.537 (+0.027, 6/6 rounds) | 0.499 → 0.498 (-0.001) |
| Mask p50, ms | 0.237 → 0.238 | 0.238 → 0.236 |

The PiSP resampler ran Lanczos-3 at exactly 2x. Its edges gave the quad stage 18% more small
components to trace, which cost 0.026 ms per full search but produced no extra candidates.
Styx now configures the PiSP's half-size output as a 2x2 box (`NativeHalfFilter::Box`, the
default from Styx 7cff38cc). With it, the counts and times match box2 within noise. The
remaining differences are one grey level, because the back end rounds after averaging.
Recall on PiSP levels is checked on a tagged recording in "Live path, round 1": the same
frames found and the same corners as box2.

### Recall 3: why more correct tags make a worse map (2026-11-06)

The recall build G (cells placed by the view's perspective, point samples for cells under 3 px,
the border decoy guard; 0 wrong ids) fails the mapper gate on the recording: error `all` 1.78 to
2.45 cm, `off1200` 2.10 to 3.25, both beyond the nulls. The user's rule is that this is a mapper
defect. An investigation build of `live_map_replay` (not landed) dumps each frame's sightings
and replays a dump in place of the detector. The base replaying its own dumps reproduces the gate
base (RCB) byte for byte on all 50 runs.

Attribution on seeds 0 and 1 (error `all` / `off1200`, cm; base 1.78 / 2.02 and 1.79 / 2.12, G
2.47 / 3.23 and 2.51 / 3.24):

| Replayed sightings | Seed 0 | Seed 1 |
| --- | --- | --- |
| Base plus G's added sightings | 2.48 / 3.23 | 2.46 / 3.07 |
| Base with G's corners on shared sightings | 1.75 / 2.05 | 1.86 / 2.23 |
| Base without the sightings G loses | 1.77 / 2.11 | 1.66 / 1.96 |
| Base plus added sightings of 40-80 px only | 2.06 / 3.10 | 2.06 / 3.29 |
| Base plus added under 40 px / 80 px and up | 1.71 / 2.04, 1.81 / 2.19 | 1.79 / 2.01, 1.79 / 2.12 |
| Base plus 6 added sightings of tag 4 (frames 750-761, 42-51 px) | 2.03 / 3.11 | 2.06 / 3.10 |

The six tag-4 sightings only place tag 4 at frame 758 instead of 766, 1.3 cm from the base's
placement. Tag 1 (placed at 960) then lands 1.6-2.9 cm off, and the tag-map refit moves it to 7-9
cm off. Tag 12 (placed at 1141) is placed 10 cm off. With G's trajectory no static tag 1 fits
frames 955-1026: refitted from all 73 of its sightings, 1.4-1.5 / 7-11 px median / p90, against
0.28 / 0.50 on the base's.

The refit (`tag_map`: every keyframe's tag sightings, keyframe poses free, no points) has two
problems:

- **Unreached variables came back at the identity.** `solve_rig` initialises poses by a
  breadth-first walk from the reference. A target or frame the walk never reaches (no co-visible
  placed target) kept the identity and was still reported. Tags 15 and 16 "moved" 4.9 m in every
  refit, so the consistency check failed in every refit of every run, and the refit's keyframe
  poses were never applied. In the base, tags 1-4, 11 and 12 are also unreached; the 15 cm check
  drops them, so they keep their live placements. Fixed: only reached variables are reported.
- **Its flat directions.** G's extra sightings link those tags through frames that see two small
  tags. The refit then moves the far tags along directions the pixels barely fix, and the live
  solve follows them. Tag corners there are always kept at weight 1.

Mapper arms on seeds 0 and 1 (all with the reach fix; error `all` / `off1200` for the base, then G):

| Arm | Base | G | Kept? |
| --- | --- | --- | --- |
| Reach fix only | 1.81 / 2.18, 1.88 / 2.25 | 2.50 / 3.45, 2.45 / 3.24 | landed (10-seed gate below) |
| Tag gate in the live solve (2 px, 20 supporting points) | | 2.41 / 3.17, 2.40 / 3.08 | lost |
| Placement from 12 sightings | 1.71 / 2.08, 1.91 / 2.40 | 2.28 / 2.92, 2.31 / 2.96 | lost |
| Placement from sightings of 40 px and up | 1.77 / 2.22, 1.80 / 2.17 | 2.43 / 3.18, 2.42 / 3.08 | lost |
| Live-solve tag weight from placement sigma (1 px) | 1.66 / 1.96, 1.69 / 2.07 | 2.48 / 3.18, 2.41 / 3.09 | 10-seed gate |
| Window adjustment tag sigma 0.1 px | 1.66 / 1.97, 1.63 / 1.86 | 2.48 / 3.10, 2.45 / 2.99 | 10-seed gate |
| Window adjustment tag sigma 1.0 px | 1.97 / 2.52, 1.92 / 2.25 | 2.53 / 4.01, 2.61 / 3.84 | lost |
| Refit tag moves capped at 2 cm | 1.80 / 2.00, 1.87 / 2.15 | 2.49 / 2.62, 2.62 / 2.89 | lost |
| Refit tag moves within 2 x placement sigma | 1.82 / 2.18, 1.88 / 2.25 | 2.45 / 2.83, 2.38 / 2.73 | lost |
| Refit off | 5.90 / 6.10, 5.61 / 5.61 | 5.25 / 5.35, 5.04 / 5.06 | lost |
| New-tag keyframe admission off | identical | identical | no effect |
| Refit with keyframe pose priors 0.01 / 0.03 / 0.1 m | 4.7 / 4.3 / 3.1 (`all`) | 4.6 / 3.9 / 2.4 | lost |
| Refit with keyframe pose priors 0.2 m, 0.05 rad | 1.82 / 2.40, 1.90 / 2.52 | 1.81 / 2.25, 1.79 / 2.17 | 10-seed gate |
| Refit with keyframe pose priors 0.5 m, 0.1 rad | 1.78 / 2.15, 1.71 / 2.05 | 2.10 / 2.21, 2.20 / 2.37 | 10-seed gate |

**Landed: the reach fix** (`RigCalibrationFit::frame_poses` and `static_targets` list only
solved poses). Gate v2 (`benches/mapper-gate`, 6058f4cb, nulls N1-N3 at bd8b81c3, 10 seeds,
against RCB) passes. Synth error goes 0.682 to 0.642 cm, beyond every null (seed CI -0.077 to
-0.012). The other cells don't move: `all` 1.782 to 1.767, `off400` 2.769 to 2.784, `off1200`
2.101 to 2.070, `t300` 7.08 to 7.68 (null spread -0.08 to +2.54). With G it still fails (`all`
2.45, `off1200` 3.25), and G also fails synth (0.682 to 0.842 cm). On synth G loses small head-on
tags (about 23 px) to the projective grid, a detector loss rather than a mapper one.

CM5 (Raze #1, 2026.2.0-dev.934+599c63cd, CPU 3, 3 interleaved rounds, whole recording, known
intrinsics), `live_map_replay` per-call stage CSVs, base 6b352282 against the reach fix:

| | Base | Reach fix |
| --- | ---: | ---: |
| Refit calls (23): `map optimize` total | 126.5 ms | 126.3 ms |
| Refit calls: tick p50 / max | 18.6 / 32 ms | 17.5-18.5 / 32 ms |
| Frame p50 / p99 | 8.29 / 26.7-27.0 ms | 8.48 / 25.8-25.9 ms |
| Frames over 16.67 ms | 207-209 | 194-201 |
| Frames over 8.33 ms | 1006-1012 | 1053-1069 |
| Mean tick / run total | 10.25 ms / 20.9 s | 10.27 ms / 20.9 s |

The frame p50 sits on the 8.33 ms line, so a small shift moves about 50 frames over it. The
growth is not work the fix adds. The outputs are identical up to frame 275, and over those
frames `map update` already costs 9.5% more (0.520 to 0.570 ms) and `BA graph` 7.2% more, with
no refit pose applied yet. The fix changes only `solve_rig`'s output loop, which neither stage
calls, so the difference is the binary's code layout rather than a per-frame cost.

Gated at 10 seeds against RCB and lost: window adjustment tag sigma 0.1 px (synth error 0.869
cm, though the recording improves: `all` 1.65, `off400` 2.56, `off1200` 1.98); live-solve tag
weight from the placement sigma (posed frames fall: `all` 1979 to 1945, `off1200` 1582 to 1496,
the synth tail fails).

### Recall 4: the perspective retry for near misses (2026-11-06)

**Landed.** A grid quad the bilinear grid turns away is read again with cells placed by the
view's perspective (`CellPlacement::Perspective`: the plane projection of the quad, shrunk
towards the bilinear grid by `d^2 / (d^2 + 1 px^2)`, `d` the projected centre's shift; cells
under 3 px as point samples), in the decoder and in the validator. The decoder retries only a
near miss: a grid that decoded and failed validation, or whose nearest code is within 3 bits of
the allowed corrections. One default, no setting. The bilinear read comes first and is
unchanged, so nothing it found is lost.

Found (0 wrong ids everywhere; lost against the base 0 on every set):

| Set | Base | Retry |
| --- | ---: | ---: |
| Corpus pooled (640 / 720 / 1080) | 5309 (96.16%) | 5490 (99.44%) |
| Steep-angle (640 / 720 / 1080) | 40 / 42 / 36 | 102 / 106 / 91 |
| Range 640 | 786 | 823 |
| Real stills, 640 / 720 / 1080 (detections added) | | +92 / +59 / +12 |
| Recording, full search | 3573 | 3618 |
| Synth (`synth/room`, full search) | 3802 | 3936 |

Recording tracked, at every start of the fine sweep (12 phases; the same phase for both):

| Phase | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Base | 3651 | 3606 | 3607 | 3623 | 3625 | 3643 | 3632 | 3596 | 3590 | 3590 | 3648 | 3602 |
| Retry | 3672 | 3706 | 3687 | 3689 | 3693 | 3693 | 3682 | 3695 | 3682 | 3658 | 3669 | 3702 |
| Lost | 39 | 9 | 11 | 22 | 23 | 21 | 21 | 9 | 9 | 8 | 39 | 9 |
| Gained | 60 | 109 | 91 | 88 | 91 | 71 | 71 | 108 | 101 | 76 | 60 | 109 |
| Net | +21 | +100 | +80 | +66 | +68 | +50 | +50 | +99 | +92 | +68 | +21 | +100 |

Median 3688 against 3615 (worst 3658 against 3590). The null is the base against itself at a
shifted phase (all 132 pairs): lost median 12, p95 55, max 63; net median per shift -11 to +11.
The retry's loss (median 16, max 39) is within the null, and its median net is +68.

Corners against ground truth, worst corner (median / p95, px):

| | Base | Retry |
| --- | --- | --- |
| Corpus pooled, every found tag | 0.0296 / 0.3347 | 0.0293 / 0.3279 |
| Corpus, tags both find (5309) | 0.0296 / 0.3347 | 0.0295 / 0.3329 |
| Corpus, added tags (181) | | 0.0226 / 0.0632 |
| Range, added tags (37, 12-16 px) | | 0.126 / 0.248 |
| Synth, tags both find (3802) | 0.4653 / 0.9774 | 0.4653 / 0.9774 |
| Synth, added tags (134) | | 0.486 / 0.880 |

Of the shared tags, 24 of 5309 corpus and 9 of 3802 synth moved: by under 0.02 and 0.22 px,
except two corpus tags that went from 11-13 px wrong to 0.02-0.03 px (a neighbour that now
decodes). Calibrations: the recording's mapper runs use `demo/video_map_v3.json`'s `camera`
block, the offline calibration recovered after the 2026-10-29 drive loss (its note: "PARTIAL,
k1 per seq 20807"; calibration rms 0.110 px, bundle rms 0.296 px), with `--lens fisheye`; synth
uses `synth/room/scene.json`'s camera (the render's truth); the corpus has pixel truth and needs
no camera model. The detector gates use no calibration.

Retry rules tried (x86 user instructions against the base on the 1080p corpus, the recording
tracked and the 20 slowest 1080p frames; kept of the 693 detections the unconditional retry adds;
0 lost in every row):

| Retry when | Kept | Corpus | Recording | Tail |
| --- | ---: | ---: | ---: | ---: |
| Always | 693 | +11.9% | +4.2% | +18.5% |
| Near miss, 3 bits (landed; 2 and 5 keep the same) | 560 | +8.0% | +2.4% | +12.7% |
| Near miss, 1 bit | 46 | +1.3% | +0.7% | +2.3% |
| Border mostly dark, or decoded | 560 | +9.6% | +3.1% | +15.2% |
| Near miss and border | 560 | +8.9% | +2.8% | +14.2% |
| Perspective centre shift 0.25 / 0.5 px | 356 / 274 | +9.4 / +8.6% | +2.6 / +2.9% | +14.9 / +13.5% |
| Near miss, or cells under 3 px | 693 | +11.0% | +4.0% | +17.2% |
| Cells under 3 px only | 454 | +8.9% | +4.0% | +15.1% |

The 133 the near-miss rule drops are small tags (cells under 3 px): their bilinear 3x3 read is
blurred past any margin and their border reads bright, so no near-miss test sees them, and the
small candidate quads they share the rule with are most of the cost. They are the next round:
read cells under 3 px with perspective point samples first, instead of the bilinear 3x3 read.

CM5 (Raze #1, CPU 3, `tag_compare_bench` aarch64 `neon,simd`, 6 interleaved rounds, base
59270d30):

| | Base | Retry |
| --- | --- | --- |
| 1080p corpus p50 / p99 (median of rounds) | 1.584 / 5.833 ms | 1.656 / 6.326 ms (+4.6 / +8.5%) |
| Recording tracked p50 / p99 | 0.558 / 1.079 ms | 0.570 / 1.099 ms (+2.1 / +1.9%) |
| Recording tracked, frames over 1 ms (min of rounds) | 13 | 35 |
| Recording full search p50 / p99 | 1.165 / 1.658 ms | 1.247 / 1.779 ms (+7.0 / +7.3%) |

Open (the mapper's bug, not a gate): the unconditional retry's sightings through the base mapper
at 10 seeds (gate v2 against RCB) give `all` 3.01, `off400` 3.44, `off1200` 3.18 cm and synth
0.693 cm, against 1.78 / 2.77 / 2.10 / 0.642. The tag refit only solves the component around the
reference tag: in the base, 43% of each refit's variables are unreached (with the retry 62%),
because keyframes that share no tag with that component are joined only by the camera motion,
which the refit does not see. Relative keyframe links from the live odometry are being added.

### Quad pyramid, round 5: the 12 px fill-checked hull fallback, landed (2026-11-06)

Round 3's fill-checked arm from 12 px is now the trace route's default
(`hull_fallback_min_side` 12; from 12 to 15 px the re-fitted quad is kept only when the
contour encloses at least 88% of it). It is judged over the 12 sweep starts (round 4) and on
detector metrics only.

| Gate (x86 unless noted) | Dev | Fill from 12 px |
| --- | ---: | ---: |
| NAPA corpus found, wrong IDs | 96.16%, 0 | 96.16%, 0 |
| Real stills found, 640 / 720 / 1080 | 7735 / 14626 / 16991 | 7764 / 14646 / 17000 |
| Real-still wrong IDs | 4 / 4 / 9 | 4 / 4 / 9 |
| Corpus corner error, median / p95 (px) | 0.0296 / 0.3347 | 0.0296 / 0.3347 |
| Synth room corners (600 frames, tracked, 1641 scored), median / p95 (px) | 0.2720 / 0.6901 | 0.2720 / 0.6901 (same dump) |
| Recording tracked, 12-start median / mean | 3615 / 3617.8 | 3633.5 / 3630.7 |
| Recording tracked, worst / best start | 3590 / 3651 | 3597 / 3652 |
| Recording consensus, 12-start median / worst | 3548 / 3528 | 3569 / 3535 |
| Instructions: 1080p corpus / recording per frame / 20-frame tail | 13.39 M / 3.43 M / 32.56 M per frame | +0.6% / -0.6% / +0.6% |
| CM5 1080p p50 / p99 (ms; paired median diff) | 1.512 / 5.42 | 1.510 / 5.52 (+0.017 / +0.07) |
| CM5 recording tracked p50 / p99 (ms; paired median diff) | 0.532 / 0.972 | 0.526 / 0.981 (-0.006 / +0.006) |
| CM5 recording full-search frames p50 (ms) | 0.852 | 0.849 |

CM5 is one A76 core on image dev.934, 6 alternating rounds, per-frame minimum over the
rounds; the 1080p p99 moves by up to 0.38 ms between rounds. A unit test covers a 15 px
marker outline whose Douglas-Peucker leaves 5 to 7 vertices: kept from 12 px and not from
16, while a blob of the same size filling less than 88% is turned away and its 2x copy
(above 16 px) is still re-fitted.

On top of the perspective retry (recall 4, dev f0030ee8), the same change, x86 (retry base
then with the fallback): corpus 99.44%, 0 wrong IDs, both; real stills 8707 / 15159 / 17166
to 8741 / 15179 / 17175, wrong IDs 4 / 5 / 9 both; corpus corners 0.0293 / 0.3279 px both;
instructions +0.76% on the 1080p corpus, -0.1% on the recording. Recording tracked per sweep
start, against the retry base at the same start (lost and gained are frame-and-id
sightings):

| Start | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Retry base | 3672 | 3706 | 3687 | 3689 | 3693 | 3693 | 3682 | 3695 | 3682 | 3658 | 3669 | 3702 |
| With the fallback | 3662 | 3710 | 3676 | 3681 | 3679 | 3701 | 3688 | 3663 | 3663 | 3652 | 3659 | 3706 |
| Lost | 18 | 0 | 22 | 17 | 18 | 0 | 2 | 44 | 31 | 16 | 18 | 0 |
| Gained | 8 | 4 | 11 | 9 | 4 | 8 | 8 | 12 | 12 | 10 | 8 | 4 |

The median falls 3688 to 3677.5 (-0.3%). Against the phase null, the base against itself at
two different starts: the recall lane's 132 pairs lose a median of 12 sightings, p95 55, max
63; recomputed on the retry base, 13, p95 38, max 50, net p5 / p95 -33 / +33, and the
12-start median difference moves -7.5 to +7.5 between start shifts. Every start's loss is
within the first null and under the second's max (start 7 is over its p95). The losses are
the same entering-tag runs at every losing start: tags 2 and 11 at frames 1172 to 1185, tags
15 and 16 at 396 to 440, tag 16 at 1932 to 1934 (and tag 5 at 20 to 62 at start 7). That is
the sweep's pickup latency, not a misread quad, to be fixed by the pickup work.

Landed.

### Whole graph on one core, round 1: tags, live map and dense together (2026-11-06)

This is the first measurement of the deployed graph as one graph: the tracked tag group, `mapping.live_map`
on its tags and `dense.map` on the mapper's pose. `templates::tracked_detector_graph` builds it with
every node config at its default (dense: CPU sweep, `budget_ms` 2, `key_every` 6), and it ticks
once per frame on one thread. The bench is `whole_graph_bench` (new): the 2042-frame recording,
frames stamped at 120 fps, and the camera that `live_map_node_bench` fits from the first 600 frames
(`node_calibration.json`), as a graph constant. Eidos dev 59270d30 with this lock: Daedalus ce45a6a, Styx 925ae6b, Lemnos
cf3a4ac. Build: aarch64 musl static, `target-cpu=cortex-a76`, `graph,neon,simd`; the
consumer path enables the NEON kernels of every node crate. Runs are pinned to CPU 3 under
`raze-gpu.lock`, with the board's vision service and its socket stopped. Each board ran three runs with
`--metrics off`, then one with `--metrics detailed` (per-node handler times). Percentiles
come from the per-frame `--ticks` CSVs, interpolated at (n - 1) q, frame 0 included. All runs
posed 1965 frames.

Whole graph per frame (push + tick + take), ms. The target is 8.33 ms (120 fps):

| Board (image) | p50 | p99 | max | frames over 8.33 ms |
| --- | --- | --- | --- | --- |
| Raze #1 (dev.934+599c63cd) | 11.43 / 11.47 / 11.52 | 29.81 / 29.89 / 29.94 | 36.15 / 38.06 / 36.95 | 1988 / 1989 / 1989 of 2042 |
| Raze #2 (dev.936+429a89d7) | 11.10 / 11.06 / 11.08 | 29.53 / 29.61 / 29.28 | 36.32 / 36.26 / 35.29 | 1979 / 1976 / 1981 of 2042 |

Per stage, from the `detailed` run (handler times; the probe adds about 0.2 ms to the whole graph
against the `off` runs). The p50 / p99 / max values are in ms. The two boards are in separate rows:

| Stage | Raze #1 | Raze #2 |
| --- | --- | --- |
| tags (tracked group, every stage node) | 0.71 / 1.38 / 2.20 | 0.66 / 1.16 / 1.94 |
| live_map | 8.15 / 26.47 / 32.60 | 7.78 / 26.04 / 32.36 |
| dense.map (2 ms budget) | 2.47 / 2.98 / 4.32 | 2.43 / 2.85 / 3.58 |
| runtime and host (tick minus handlers) | 0.34 / 0.56 / 1.40 | 0.33 / 0.43 / 0.53 |
| whole graph | 11.70 / 30.22 / 36.08 | 11.24 / 29.51 / 35.63 |

The live mapper's own stages, Raze #1 `off` run 1. The values are p50 / p99 / max in ms, and nested stages are listed too:
- `new corners` 0.00 / 17.70 / 19.11;
- `LK forward` 1.47 / 5.00 / 6.95;
- `LK backward` 1.28 / 3.67 / 6.26;
- `pose solve` 1.59 / 3.40 / 4.59;
- `window BA` 0.00 / 5.54 / 17.62, which contains `BA solve` 0.00 / 4.35 / 14.32;
- `map optimize` 0.00 / 2.07 / 12.08;
- `map track` 0.64 / 1.27 / 1.97;
- `map update` 0.49 / 1.04 / 3.60;
- `LK scouts` 0.52 / 0.71 / 1.20;
- `frame+level` 0.38 / 0.67 / 1.11.

Dense spends its 2 ms slice on almost every tick, with the sweep at 2.01 / 2.43 / 2.80. At that slice it finishes only
5 keyframes in 2042 frames (6 on Raze #2), against 1 per 6 posed frames asked.

Top three p99 drivers. These are the mean ms per part over the 21 frames at or above the whole-graph p99, and they are the same on every run and on both boards:
1. **`new corners` (the GFTT refill), 17.2-17.7 ms.** Each frame in the tail is a full refill.
   The refill does more than 1 ms of work on 616 frames (median gap 2 frames, 4.8 ms there),
   and 15% of the run's time.
2. **LK forward and backward, 6.3-6.9 ms together**, against 2.75 ms at p50.
3. **dense.map's slice, 2.0-2.5 ms.** That is 15% of the run's time on a tick that is already over the line.

`window BA` (1.1-1.4) and `pose solve` (1.0-1.2) follow. Tags and the runtime together are
1.4-1.6 ms in the tail and 1.05 ms at p50.

The target fails by a wide margin. Even the p50 frame is 2.7-3.2 ms over 8.33. Without the
dense slice the p50 is still 9.07-9.39 ms. 1365-1372 frames are over budget without a refill.
The live mapper's steady per-frame cost (LK 2.75, pose 1.6, map track and update 1.1, scouts 0.5,
frame 0.4) is the floor. No single stage closes the gap: at 120 fps, LK, the refill spikes and
the dense slice all have to shrink. Raze #2 runs about 3% faster at p50 than Raze #1 on the same
binary, so keep the two boards' tables apart.

### Datasets, round 1: a generated stills gate and a public-set survey (2026-11-06)

New: `tag_still_corpus` and `gate_stills.sh`, which render and score the generated stills
gate (section "Generated stills gate"). It is checked against the same scorer as the corpus.
On its `clean` scenario every detector reads its corpus noise-free level (Eidos 0.015 /
0.031 px, NAPA 0.017 / 0.039). The set reproduces the corpus gaps (motion blur, overexposure)
and widens them: overexposed corners are 0.730 / 1.045 px against NAPA's 0.045 / 0.233.

`synth_score.py`'s percentiles moved from the sorted list at `int(q n)` to interpolation at
`(n - 1) q`, as `score.py` and `scripts/run_percentiles.py` use, and it now also scores
found, wrong IDs and false positives against the tags in full view. The synth corner gate's
published 0.272 / 0.690 px was read the old way.

Survey of public sets: see "Public datasets with corner truth". Nothing was downloaded.
Kept.
### Recall 5: the replay's placement step and the mapper gate reference (2026-11-06)

`live_map_replay` has set the chain's placement step to 0 since ca6a2701 (`--placement-step-m`,
`--placement-step-rad`, default 0). At the time that turned off only the reported walk covariance.
The Daedalus node pins the mapper's defaults (2 mm, 0.6 mrad per frame). The replay now keeps the
mapper's default, and a step that is not positive and finite means the default (0 included), since
the tag refit's motion links (Recall 6) are weighted by it and a zero step would give them infinite
weight.

Re-baseline: mapper gate v2 (10 seeds, nulls N1-N3) on the base at the default step (DB), against
the walk-0 reference RCB.

| Cell | RCB (walk 0, before the reach fix) | DB (default step) |
| --- | ---: | ---: |
| all | 1.782 | 1.767 |
| off400 | 2.769 | 2.784 |
| off1200 | 2.101 | 2.070 |
| t300 | 7.08 | 7.68 |
| synth | 0.682 | 0.642 |

DB's numbers are the reach fix's (Recall 3). The live, refined and point outputs are byte-identical
to the walk-0 runs (six runs diffed), and only the tags' reported `placement_covariance` changes.
In the live mapper the placement covariance feeds only reported covariances (the tags' and the
alignment's).
So the walk-0 gates stand, and DB is the reference from here, recorded alongside RCB. Fixed G at the
default step (DGF) and the dearly arm (DDe) are the references for the link gate.

### 4K, round 1: corpus, range sweep and a rendered sequence at 3840x2160 (2026-11-06)

Added 4K to the comparison:
- the corpus, at NAPA's seed scheme;
- a range sweep at 4K;
- the synth room rendered at 4K with motion.

The section "4K" and the Summary's 4K table have the numbers. Harness changes:
`export_napa_corpus.py --resolutions/--range-resolution`, `synth_scene --size WxH`, and
`board.sh` honouring `RAZE_LOCK_HELD`. The board runs are chunked to fit `/data`.

Measured:
- Eidos full is 2.4x NAPA on the median 4K frame, the same ratio as at 1080p.
- Eidos has the tightest corner p95 (0.066 against 0.182 px). NAPA's overexposed corners
  are 0.31 px at 4K.
- Eidos finds 98.30% of the tags against NAPA's 100%.
- Eidos is blind under 36 px, because of the validator's relative perimeter gate.

Lost: capping that gate at a 1280-wide frame takes the 4K range from 40 to 20 px. But it
adds 2 false positives on the corpus and 7 wrong IDs on real 1080 stills. Not landed, and
left to the validation lane, which needs a decode guard for it.

### Recording tracking layer, round 5: picking up entering tags whatever the sweep phase (2026-11-06)

On the perspective-retry dev, tag 9's first tracked sighting depends on the start of the
band sweep: frame 163 at 5 of the 12 starts, 146 to 156 at the others, and tags 9 and 10
have 22 to 32 sightings over frames 150 to 175. The reset-each-frame search reads tag 9
from frame 152. The tag is about 40 x 58 px in the middle of the frame, so an edge scan
does not help. At start 0 the full search on frame 155 has its quad and reads id 9, but the
validator turns it away (one correction too many); the next full search is frame 163, and
the bands of the light frames between do not cover its rows.

Arms, x86, 12 starts (cost: recording instructions per frame, mean over the starts; one
start alone moves by up to 1.5% with how many tags it tracks):

| Arm | 12-start median | Worst / best | First tag-9 sighting, worst start | Tags 9/10 over 150-175 | Lost / net vs dev, same start | Cost |
| --- | ---: | --- | ---: | --- | --- | ---: |
| Dev | 3677.5 | 3652 / 3710 | 163 | 22-32 | - | - |
| Probation windows around the full search's rejected quads | 3686.5 | 3652 / 3710 | 156 | 31-33 | max 16 / +75 | +0.78% |
| The same, a window dropped once its quad reads (or after 1-4 frames) | 3675.5 | 3652 / 3710 | 156 | 31-32 | max 18 / +21 | +0.3 to +0.5% |
| Band order stride 5 (co-prime with 12) | 3674 | 3664 / 3694 | 163 | 22-32 | max 39 / +2 | +0.31% |
| Probation and stride 5 | 3684.5 | 3670 / 3703 | 156 | 31-32 | max 37 / +65 | +0.99% |
| Probation and stride 7 | 3680.5 | 3652 / 3695 | 156 | 31-33 | max 39 / +20 | not measured |
| Full-resolution probes around the full search's small undecoded quads | 3668 | 3660 / 3684 | 163 | 22-33 | max 42 / -113 | about +4.5% |
| Probes, probation and stride 5 | 3686 | 3663 / 3710 | 156 | 31-33 | max 34 / +96 | +4.3% |

A window dropped once its own quad reads loses the gain: the window around tag 9 is what
also reads tag 10 at frame 157. The phase null (dev against itself at another start) loses a
median of 15 sightings, p95 50, max 61.

The spread that is left comes from small tags only the full-resolution band reads (tag 5
at frames 4 to 62, 22 x 28 px; tags 15 and 16 at 396 to 440; tag 2 at the left edge at 1172
to 1180). The level has no usable candidate for them (at tag 5 the full search's quad is
6 px), so a proposal pass on the half-size level would not see them either. The
full-resolution probes reach them, but at about seven times the probation's cost.

Landed: the probation windows. Corpus, real stills and their corners are unchanged, since
the windows run on tracked frames only. On the recording, consensus median 3604 to 3612. Synth
room (supersampled, 600 frames, tracked): 1649 to 1672 scored, worst-corner median 0.2742 to
0.2747 px, p95 0.7294 unchanged. CM5 (one A76 core, dev.934, 6 alternating rounds, start 0, which gains 45 sightings): recording tracked p50 0.559 -> 0.566 ms (paired median +0.006), p99 1.050 -> 1.050 (paired -0.025); full-search frames p50 0.908 -> 0.904; 1080p full (no tracked frames) p50 -0.037 ms, a layout effect. The first sighting of tag 9 cannot come before frame 156 at
the starts whose full search falls on 155 without a look at the level between full
searches. The band order (stride 5) is the next change, measured on top.

The staged tracked group got the probation windows next (`detectors.track_probation`). Until
then it differed from the single node on 0 to 69 frames per start. Through the group, 12
starts: median 3677.5 to 3686.5, total +75, now equal to the single node at every start.
On the CM5 (Raze #2, dev.936, 6 rotating rounds) the group's tracked frames cost 18 us more
at p50 (the single node: 16 us). A first layout that ran the node on every frame cost 31
us. The node took about 10 us a tick even with nothing to search, as the coarse, fine-band
and fine-window nodes do on their idle frames (`track_loss`: 2.8 us). Resolving the config
is not that cost: Daedalus decodes each node's config once, and every later call reuses it
(probed on x86: one miss per node, the rest const-list hits). The probation node now runs only on
frames that have windows (91 of 2042).

### Datasets, round 2: locus-tag-bench, nine subsets, desktop and Raze #2 (2026-11-06)

The first public set with rendered truth, run end to end on dev b10dcba7. Section
"locus-tag-bench" has the tables, and "locus-tag-bench at 3840x2160" the 4K subset. New:
`prep_locus.py` and `parquet_min.py` (the converter, standard library plus OpenCV),
`gate_locus.sh` (the gate, which skips without the data), and `score.py`'s `partial` /
`ignore_ids` rule (raw counts kept).

Measured:
- **Truth convention:** the truth is in pixel-corner coordinates. Every detector sat at
  (-0.50, -0.50) px against it.
- **The filmic floor:** the filmic subsets cap every detector at about 0.66 px worst corner.
  This is tone-curve edge shift, not detector error. The linear subsets resolve the
  detectors: low_key 0.038 / 0.082 px for Eidos against NAPA's 0.048 / 0.105.
- **Single tags:** all 350 are found by every detector, with no wrong IDs or false
  positives. CM5 p50 is 1.9-2.6x NAPA's, on Raze #2.
- **AprilGrid:** Eidos finds 2x NAPA's default (1393 against 705 on Brown-Conrady), about
  the same as NAPA m16. But it bridges corners into the board's corner squares on 80 and 94
  detections, which makes its p95 14.9 and 28.4 px. NAPA m16 has no such corner.

Board note: Raze #1 was being reimaged, so the timing is from Raze #2, whose image
(dev.936) differs. Its numbers are not mixed with Raze #1's tables.

Lost: nothing landed in the detector. The AprilGrid bridging went to a fix lane. FlyingArUco
is not run: it needs a dictionary flag on `tag_compare_bench`, and NAPA cannot read ArUco.

### Datasets, round 3: FlyingArUco v2, Eidos only (2026-11-07)

New: `tag_compare_bench --dictionary NAME`, where `apriltag_36h11` is the default and its
detections are byte-identical to before. Also new: `prep_flyingaruco.py` and
`gate_flyingaruco.sh`. Section "FlyingArUco v2" has the tables.

Measured:
- The markers are ARUCO_MIP_36h12, found by decoding the truth quads.
- The truth sits +0.25 px off pixel-centre coordinates.
- Eidos finds 67.6% of tags, against OpenCV's 89.7%. Most of the gap is 10-29 px tags.
- Eidos reads 695 wrong IDs, against OpenCV's 63. Both have about 2200 false positives,
  because 7 corrected bits of 36 lets random texture decode. At 5 bits Eidos keeps 92% of
  its found tags with 28 wrong IDs and 150 false positives.

Lost: nothing landed in the detector. The correction allowance and the small-tag recall go
to the decode and recall lanes.

### Recording tracking layer, round 6: a band order that does not decide pickup (2026-11-06)

On top of the probation windows (round 5), the full-resolution sweep steps by the largest
stride up to half the band count that shares no factor with it (5 of 12 bands at 800 rows,
8 of 17 at 1080). Every band is still visited once a sweep, but consecutive bands lie far
apart, so a small tag entering just behind the sweep is not left waiting for a whole sweep.

| Start | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| One band a step | 3707 | 3710 | 3675 | 3685 | 3674 | 3688 | 3688 | 3663 | 3663 | 3652 | 3704 | 3706 |
| Stride 5 | 3681 | 3688 | 3678 | 3690 | 3674 | 3674 | 3695 | 3670 | 3691 | 3673 | 3688 | 3703 |
| Lost | 27 | 24 | 6 | 7 | 0 | 23 | 19 | 12 | 6 | 1 | 22 | 12 |
| Gained | 1 | 2 | 9 | 12 | 0 | 9 | 26 | 19 | 34 | 22 | 6 | 9 |

Worst start 3652 to 3670, best 3710 to 3703, spread 58 to 33; median 3686.5 to 3684.5 and
mean 3684.6 to 3683.8, inside the phase null (lost median 11, p95 50; the 12-start median
moves -16 to +16 between start shifts). Consensus median 3612 to 3610, worst 3585 to 3596.
Tags 9 and 10 have 31 or 32 sightings over frames 150 to 175 at every start. Synth room
(supersampled, 600 frames, tracked): 1672 to 1669 scored, worst-corner median 0.2747 to
0.2741 px, p95 0.7276 to 0.6920. Instructions on the recording +0.21% (mean over the
starts). CM5 (one A76 core, dev.934, 6 alternating rounds): recording tracked p50 paired
-0.004 ms, p99 -0.026 ms; full-search frames p50 -0.003 ms. Landed.

### Full rerun 2026-11-07

This round is a fresh pass of every Summary group on one sha and one board session, which
replaces the dev.931 Summary. Pins:
- Eidos dev b0c54991, which includes the lobe polish on blurred mid-size tags.
- The NAPA, AprilTag and OpenCV binaries of the dev.931 run: their sources and runners are
  unchanged.
- Raze #2, image 2026.2.0-dev.993+e1097ec7, CPU 3.

Slots:
- Each slot held `raze-gpu.lock`, stopped the vision service, and ran `board.sh` with
  `RAZE_LOCK_HELD=1`.
- After each slot the service was restored and checked active.
- The slots were: recording (Eidos and NAPA), recording (AprilTag c300 and d2), recording
  (AprilTag d1), recording (OpenCV), the companion A/B, 1920x1080 (Eidos, NAPA, AprilTag c300
  and d2), 1920x1080 (AprilTag d1), 1920x1080 (OpenCV), the 4K corpus and the 4K sequence.

The image changed during the session:
- A first pass began on image dev.936+429a89d7.
- After four of its slots, a deploy rebooted the board into dev.993.
- Those slots are kept apart and are in no table. On the recording and the 1080p corpus,
  their p50s are within 5% of the dev.993 ones.
- Every slot was then rerun on dev.993.

Desktop dumps of the same sha:
- the three main sizes and the 640x480 range sweep, every detector;
- the recording, every detector and the 12 tracked sweep starts;
- the 4K corpus, range and sequence: Eidos and NAPA;
- the three real-image sets: Eidos only.

The board's detection counts match the desktop's on every group.

What moved since the dev.931 Summary (Raze #1):

| Measure | dev.931, Raze #1 | b0c54991, Raze #2 |
| --- | ---: | ---: |
| Corpus found, Eidos full | 96.16% (5309/5521) | 99.44% (5490/5521) |
| Steep-angle found | 118/317 | 299/317 |
| Worst corner median / p95, Eidos full | 0.030 / 0.335 px | 0.019 / 0.067 px |
| All found from (640x480 range) | 24 px | 20 px |
| False positives, Eidos full | 2 | 1 |
| Recording sightings, Eidos tracked (12-start median) | 3615 | 3684.5 |
| Recording sightings, Eidos full | 3573 | 3626 |
| Real stills label recall, Eidos | 7735 / 14626 / 16991 | 8741 / 15179 / 17175 |
| Recording tracked p50 / p99 ms | 0.605 / 1.150 | 0.548 / 1.026 |
| Recording full p50 / p99 ms | 1.253 / 1.947 | 1.212 / 1.474 |
| Corpus 1920x1080 full p50 / p99 ms | 1.747 / 6.213 | 1.693 / 6.311 |
| NAPA recording p50 / p99 ms | 0.671 / 1.020 | 0.612 / 0.825 |
| NAPA corpus 1920x1080 p50 / p99 ms | 0.728 / 4.310 | 0.691 / 4.634 |
| 4K corpus, Eidos full p50 / p99 ms (Raze #1 at dev.934) | 4.756 / 25.970 | 4.926 / 25.712 |
| 4K corpus, NAPA p50 / p99 ms (Raze #1 at dev.934) | 2.003 / 19.401 | 1.893 / 18.603 |

Worse, or no better:
- **Per-frame ratios to NAPA are a little worse on this board.**
  - The ratios: 1920x1080 2.47 to 2.51, 4K corpus 2.42 to 2.66, recording full search 1.88
    to 1.97, recording tracked 0.89 to 0.91.
  - NAPA itself runs 5-9% faster on Raze #2 at dev.993 than on Raze #1 at dev.931 (recording
    p50 0.671 to 0.612 ms).
  - Eidos's own times fell less (recording full 1.253 to 1.212), or rose: the 4K corpus p50
    went from 4.756 to 4.926 ms, against a Raze #1 dev.934 number.
  - The boards and images differ, so this round cannot split the board from the code. A
    same-board A/B of b0c54991 against the dev.931 sha is the test that would.
- **Small regressions on the 1080p corpus and the 4K sequence.**
  - The 1080p corpus p99 rose from 6.213 to 6.311 ms.
  - The 4K sequence's tracked p50 rose from 2.528 to 2.566 ms.
  - Its p99 fell, from 5.551 to 5.414.
- **The recall gaps that remain.**
  - Eidos still misses 32 of 1887 4K tags (under 36 px, the validation gate) and 18
    steep-angle tags.
  - Its largest corner error is still 16.3 px on a steep angle.
- **What the consensus shares mean.** The recording's consensus grew from 3754 to 3789 tags,
  so the other detectors' shares fell (NAPA 92.19% to 91.77%) with identical dumps.

Raw files:
- board: `$S/napa-run/cm5/results/`, with the dev.936 pass in `$S/napa-run/cm5-dev936/`;
- desktop: `$S/napa-run/x86/` and `x86-4k/`;
- scores: `x86.json`, `x86-4k.json`, `cm5.json`, `cm5-4k.json` and `synth4k.json`, with
  `$S = /mnt/nvme-wd/eidos-session`.

### Quad stage join, round 1: dense set numbers for the run join (2026-11-07)

Landed: the run quad tracer's union-find runs over set numbers in start order. Each run
keeps the number of the set it joined. Parents, bounds and gate flags are per set and dense.
The bounds shrink from 24 to 16 bytes (u16 x extent, links less runs as one count). The gate
walks the sets in order and points each at its root, and the gather no longer writes
per-run parents. Same sets, roots, bounds and trace order: detections byte-identical on
locus 3840/1920, Kannala-Brandt, the 1080p corpus and the recording (tracked).

Measured:
- x86 instructions a frame: 3840 -2.64M (-1.5%), 1920 -0.68M, KB -0.54M, corpus -0.23M,
  recording -55k; branch misses at 3840 -3.8%.
- CM5 Raze #2 (dev.936, CPU 3, 6 alternating rounds, control = base rebuilt): locus 3840
  p50 14.508 -> 14.058 ms (paired median -0.45, 6/6 below 0; control within +-0.4), mean
  18.21 -> 17.63; locus 1920 3.909 -> 3.859; KB 1920 5.462 -> 5.432. The board gains more
  than the instruction count suggests: the smaller working set misses cache less.

Lost (all byte-identical, all dropped):
- A branchless attach (a new run takes its own root through the same path): +5.2M
  instructions a 3840 frame, no fewer branch misses.
- Each set taking its root's keep flag in the gate, so the gather reads one array less:
  +0.6M instructions a frame.
- Clearing only the painted words after the trace instead of resetting the planes: +4.2M
  instructions a 3840 frame, since about 40% of the runs pass the gate.
- Not tried: fusing the join into the threshold's row loop. It needs a row hook in every
  threshold route and the join state carried between the staged mask and quad nodes.

### Full search, skipping work, round 1 (2026-11-07)

The question: can the full search skip parts of the image, or skip pixels, and still give
the same output? Every candidate below was scored against identical output, or at least no
lost tag on any gate. The board was Raze #2 (image dev.993+e1097ec7), CPU 3, under the
board lock with the vision service stopped. The code was dev 6afac23e with a local stage
probe, which adds a clock read at each stage boundary and leaves the detections unchanged.
All timings are of the bare detector, which builds every level on the CPU.

Profile of the 1000-frame corpora (stage table in
[full-search-stages.md](full-search-stages.md)):
- **1920x1080:** p50 / p98 1.603 / 5.913 ms. The slowest 2% are mostly noise (9 of 20),
  small-tags (4), jpeg and many-tags frames.
- **Where the slowest frames' time goes (1080p):** 6.23 ms in all. Shapes take 2.17 ms on
  the main pass and 0.99 on the coarse pass. Decode takes 0.85 and 0.73 ms, for 183 and 158
  candidates (about 4.6 µs each, nearly all junk).
- **4K, the same split:** 10.0 and 3.9 ms of shapes, and 3.2 and 2.9 ms of decode, out of
  24.8 ms.

| Idea | What was measured | Result | Verdict |
| --- | --- | --- | --- |
| (3) Coarse steers fine: the main pass skips what a coarse-found tag explains | Candidates lying inside a kept tag (probe count, 1080p): main pass median 2, p98 13, slowest-2% mean 3.8; coarse candidates inside a main-pass tag: median 1, slowest-2% mean 1.9. At the measured 4.6-4.9 µs a decode, plus an estimated 1 µs a traced outline, the ceiling is about 10-25 µs a median frame (under 1.5%) and about 20 µs of a 6.2 ms slowest frame | Not built. The coarse pass runs after the main pass so that its repeats are never decoded (round 1's repeat skip). Running it first to steer the main pass would pay the coarse decode of every tag both passes find, about the size of the saving. The same skip inside one pass (decode large candidates first and skip those inside a tag) is not exact either: the validator keeps the copy of a tag with fewer corrected bits, which can be the inner candidate on a blurred tag | drop |
| (4) Clutter tail: reject components before tracing | Kept components on the main pass, slowest 2%: 741 a frame, of which 456 have no hole. Hole-less, off-edge, larger side 12 px or more: 0 at 1080p and at 4K (coarse pass the same). Kept components by width plus height on the main pass, slowest 2%: 8-11 px 157, 12-15 px 252, 16-19 px 124, 20 px and up 208 | A solid-blob gate rejects nothing on these frames. Fill, runs and hole gates lose close-up tags on stills (an earlier finding), and no exact shape reject exists before extraction (round 2). What is left is a size gate (next row) | drop (no exact gate) |
| (4/5) Trace gate implied by the validator's perimeter rule (38 per mille of the frame's longer side: 73 px at 1080p, 146 px at 4K), as width plus height of the component's box | Temporary knob, CM5, paired per-frame differences against the base run of the same slot. 1080p main pass W+H >= 13: p50 -0.022 ms, p98 5.788 (mean of the slot's two base runs) to 5.697 ms. W+H >= 16: p50 -0.026, p98 to 5.580. 4K main / coarse >= 24 / 12: p50 -0.126, p98 22.85 to 21.29. 4K >= 32 / 14: p50 -0.107, p98 to 20.30, p99 24.62 to 20.90. Corpus dumps byte-identical to the base at every setting (1080p and 4K) | Not provable for every shape. The validator checks the perimeter of the final quad, not of the contour, and two steps sit in between. First, the outline is offset by half a level pixel with mitred corners, which moves a corner of angle a by 0.5 / sin(a/2): unbounded as a goes to 0, and the quad finder has no angle limit (a thin diagonal streak of a few pixels makes such a sliver). Second, the weak-decode refine moves each corner by up to 2 x (3 + 1.5) px. Any bound that covers the mitre allows every component through | drop (not provable; measured gain logged) |
| (5) Flat cells, min/max fused into the half-level build | CM5 microbench, Styx's NEON box2 against the same loop also keeping each 16-pixel chunk's min and max over 8-row strips (alternating order, per frame). 1080p 221-224 to 256-264 µs (paired +35 to +43 µs). 4K 1038-1052 to 1334-1344 µs (+272 to +285). A strip-major order, with min and max kept in registers, was slower still (344-368 µs at 1080p) | No dark pixel can appear where a window spans at most 7 levels: dark needs round(mean) - p >= 8, and round(mean) <= max, p >= min. So the skip is exact. The radius-3 kernel skips by 64-pixel blocks (80 columns over the band and the strips above and below). Share of those blocks that are flat, main / coarse pass: recording 0.001 / 0.000, real 1920x1080 stills 0.035 / 0.017, real 1280x720 0.021 / 0.002, rendered 1080p corpus 0.395 / 0.355, rendered 4K corpus 0.509 / 0.471. Round 1's flat-block skip saved 0.09 ms net on all-flat 1080p frames, after a flag pass of about 0.07 ms, so about 0.16 ms gross; the coarse mask is about 0.055 ms. Net on real 1080p stills: 0.035 x 0.16 + 0.017 x 0.055 = 0.007 ms saved, against 0.035-0.043 ms added: about +0.03 ms. On the recording, under 0.001 ms saved against about 0.02 added (box2 cost scaled to 1280x800). Flat cells cost nothing in the shape stage, which gets no runs from them. Only the rendered corpora gain: about 0.08 ms gross at 1080p, before the mask's flag reads | drop (a loss on camera frames) |

Raw files: `$S/skip/cm5/` (prof, span) and `$S/skip/mb/` (the microbench), with
`$S = /mnt/nvme-wd/eidos-session`.

### Decode 1: where FlyingArUco's wrong IDs get in, and two decode rules (2026-11-07)

The question was whether the weak-decode retry and the perspective re-read let random
patterns in within 7 corrected bits. Every final detection was traced to the decode path
that accepted it, with its Hamming distance, its gap to the second-best code, its border
cells and its bit margins (a local trace, not landed). The validator's read is the
validator's own bilinear check, or its perspective retry.

FlyingArUco v2, Eidos full at dev 7b093a2c (found / wrong IDs / false positives):

| Accepting decode path | Validator bilinear | Validator perspective retry |
| --- | ---: | ---: |
| First read, bilinear | 8019 / 562 / 1401 | 49 / 15 / 63 |
| Weak-decode retry, refined corners, 3x3 means | 675 / 113 / 508 | 8 / 0 / 18 |
| Weak-decode retry, cell centres | 17 / 2 / 8 | - |
| Masked border decode | 0 / 1 / 174 | 0 / 2 / 93 |
| Decoder perspective re-read (f0030ee8) | 0 / 0 / 0 | 0 / 0 / 0 |
| Total | 8768 / 695 / 2266 | |

What the trace shows:
- **The first read admits most misreads, not the retries.** The decoder's perspective
  re-read never runs here. The tracked detector decodes with the decoder's own validation off
  (validation is its next stage), so a bilinear read within 12 bits of any code is passed on
  as read. The validator's perspective retry then re-checks the same id. The decoder's own
  re-read stays off there, an open item. The two rules below do run on the tracked path,
  since they sit in the shared decode loop, the validator and the merge ("Tracked path" at
  the end of this section).
- **The wrong IDs are of two kinds:**
  - about 420 are quads inside a tag, 0.2-0.9 of its side: a dark payload region framed like
    a border, read as noise;
  - about 250 are tag outlines misread on a steep view, and for 141 of them the perspective
    grid reads the true id.
- **Bad reads sit at 6-7 bits; correct reads spread over 0-7.** The gap to the second-best
  code is 3 for correct reads and 2 for bad ones (medians). Correct reads' corrected cells
  sit nearer the class midpoint, but no single cut on the gap, the corrected cells' margins,
  the border cells or the payload/border separation keeps every found tag and removes more
  than a few hundred bad reads.
- **The listed background false positives** (frame 1 ids 240, 32, 94, 159; frame 7 id 101)
  are first reads or weak retries at 6-7 bits with confidently wrong cells, on distractor
  squares. Nothing here separates them from real tags read at 7 bits, so they stay.

The rounds, FlyingArUco found / wrong IDs / false positives (base 8768 / 695 / 2266); each
row includes the rows above it:

| Round | Rule | Found | Wrong | False | Lost (other gates) |
| --- | --- | ---: | ---: | ---: | --- |
| x1 | over half the allowance: re-read with the other placement; another code 2+ bits better replaces the read | 9469 | 712 | 2928 | 1 |
| x2 | it replaces only within half the allowance; better but beyond half drops the quad | 9384 | 504 | 2261 | 1 |
| x3 | a smaller detection inside a marker that needed fewer corrections is dropped (validator, per pass) | 9384 | 368 | 2256 | 1 |
| x4 | the same across passes (`merge_new_detections`) | 9384 | 190 | 2250 | 1 (real stills 10 / 13 / 2) |
| x5 | the inner side must be at least 1/8 of the outer's | 9384 | 190 | 2251 | 1 (none) |
| x6 | the re-read stops 3 bits past the allowance | 9384 | 190 | 2251 | 1 (none), same output as x5 |
| x7 | no re-read under a quarter cell of perspective shift | 9261 | | | not landed: drops 123 of the gains for -3.2% instructions |

x4's real-still losses were real tags inside a large false quad (id 323, 240-440 px); the
1/8 bound stops that. x6 landed, as two commits: the re-read and the nested-read rule.

The one known lost tag is frame 1292 id 236. Its bilinear read is correct at 7 bits. The
perspective read at its 2.4 px cells is point sampled and names another code at 4-5 bits, so
the quad is dropped as ambiguous. Keeping such a quad would bring back the wrong IDs it
drops, so it is not chased.

Gates, dev 7b093a2c against x6 (found / wrong IDs / false positives; lost / gained tags):
- FlyingArUco v2: 8768 / 695 / 2266 -> 9384 / 190 / 2251, 1 lost, 617 gained.
  - Worst corner overall: 0.598 / 1.217 -> 0.604 / 1.299 px. Rebased on dev f65cd076
    (after the a48d9d50 lobe floor): 0.599 / 1.229 -> 0.605 / 1.314 px, with the same
    counts on every gate.
  - On the 8767 common tags: 0.598 / 1.217 -> 0.598 / 1.199 px; rebased, 0.599 / 1.229 ->
    0.599 / 1.204 px.
- NAPA corpus: 640 1799 -> 1800, 1280 1876 -> 1877, 1920 1815 -> 1816, 0 lost, 0 wrong
  IDs. The range set is unchanged at 823, and corners hold (640: 0.0934 -> 0.0933 px p95).
- Real stills: 8741 -> 8742, 15179 and 17175 unchanged, 0 lost; wrong IDs 4 / 5 / 9 and
  false positives as before.
- Generated stills (1277 and 3144), all nine locus-tag-bench subsets (the AprilGrid ones
  1393 and 1104): unchanged, as are corners, wrong IDs and false positives.
- Recording, full, search and tracked at all 12 sweep starts: the same sightings frame
  for frame.
- Synth room (supersampled, tracked): unchanged, 1672 scored, 0.2747 / 0.7276 px.
- r1 tag-16 frames: id 16 on 60 of 60 frames, full and tracked.

Cost, x86 user instructions: 1080p corpus +0.05%, real 1080p stills +0.09%, recording
tracked +0.41%, FlyingArUco +10.5%. On FlyingArUco most decoded quads spend 4-10 bits, so
most get a second grid read, and that buys the 617 tags.

Cost on the CM5 (Raze #2, dev.936, one core, the camera service stopped, 6 interleaved
rounds, medians of rounds; dev b3528a32 against the same two commits on it):
- NAPA corpus 1920x1080, full: p50 1.639 -> 1.626 ms, p99 6.176 -> 6.256 ms; paired
  per-frame mean +0.011 ms.
- FlyingArUco v2, full: p50 0.901 -> 0.977 ms, p99 1.772 -> 1.964 ms.
- Recording 1280x800, tracked: p50 0.557 -> 0.558 ms, p99 1.070 -> 1.073 ms, frames over
  1 ms 37 -> 47; paired per-frame mean 0.5759 -> 0.5786 ms (+0.47%). The detections are
  the same (3707).
### Tracked group on sliced frames, round 1: group against the one-node detector (2026-11-08)

The tracked groups now start on a sliced frame's first rows, on one detector per group
driven by `detectors.track_plan`. CM5 Raze #2 (dev.993, CPU 3, 1280x800 at 120 fps, 700
frames, `aruco_slice_graph`, slices at rows 640 and 800, 12 runs ABBA, detections identical):

| | After the last row p50 / p99 (ms) | Sliced frame cycles (median) | IPC | Instructions |
| --- | --- | --- | --- | --- |
| One-node detector | 0.203 / 0.869 | 1.298 M | 2.05 | 2.781 M |
| Tracked group | 0.247 / 1.016 | 1.386 M | 1.99 | 2.859 M |

The group costs 6.8% more cycles and 44 µs at p50. Before the coarse and band stages were
gated and the four stages lost their config ports, it was 8.5% and 91k instructions; it is
78k now. The split, measured before that change (`aruco_graph_overhead --graph tracked`):
33 µs in the handlers and 37 µs in the engine, 4.0 µs per node run over about 11 runs. The
rest is Daedalus's to win back: the per-node-run cost (inputs, node I/O, dispatch, inject)
and the per-port `ConfigCache::get` check (`has_edge_input` per port name on every call).

Slice points (same setup, after the last row p50 / p99 ms, one-node then group):

| Slice rows before the last | One-node detector | Tracked group |
| --- | --- | --- |
| 640 | 0.199 / 0.817 | 0.249 / 0.871 |
| 600 | 0.208 / 0.806 | 0.254 / 0.966 |
| 400 | 0.311 / 0.916 | 0.362 / 0.992 |
| 400, 640 | 0.197 / 0.794 | 0.242 / 0.946 |
| 400, 600, 640 | 0.197 / 0.792 | 0.243 / 0.941 |
| every 64 rows | 0.159 / 0.631 | 0.208 / 0.772 |

One slice at row 640 or 600 is enough. More points before it change nothing at p50; every
64 rows buys 40 µs at p50 for 0.10 M cycles (8%) more per frame, which one core does not
repay. The stages take whatever `FrameLease::progress` reports.

Raw files: `$S/sliced-staged/board/` (`asg1.log`, `asg2.log`, `ago1.log`, `ago2.log`).

The same A/B again at landing (Raze #2, dev.993, CPU 3, 6 interleaved rounds, medians of
rounds; dev a8030b9c against ac94a777, the two commits on it):

| Input | p50 ms | p99 ms | Mean of per-frame medians ms | Frames over 1 ms |
| --- | ---: | ---: | ---: | ---: |
| NAPA corpus 1920x1080, full | 1.626 -> 1.629 | 6.040 -> 6.147 | 2.434 -> 2.450 (+0.65%) | 928 -> 925 |
| FlyingArUco v2, full | 0.902 -> 0.979 | 1.776 -> 1.976 | 0.932 -> 1.014 (+8.78%) | 887 -> 1168 |
| Recording 1280x800, tracked | 0.576 -> 0.578 | 1.088 -> 1.068 | 0.5939 -> 0.5944 (+0.08%) | 54 -> 53 |

The recording's detections are the same (3681). FlyingArUco pays for its second reads: it
has the most quads spending 4-10 bits, and they buy the 617 tags.

### Decode 1, tracked path

Both rules are in code the tracked detector runs: the re-read in the decode loop (it takes
the default allowance when the decoder's validation is off), the nesting rule in the
validator and in `merge_new_detections`. So no further change was needed. Measured
(dev 6afac23e, base against the two commits; found / wrong IDs / false positives):

| Input, tracked | Base | With the rules | Lost / gained |
| --- | ---: | ---: | ---: |
| FlyingArUco v2 (12970 tags) | 8524 / 413 / 1577 | 9141 / 120 / 1574 | 1 / 618 |
| `synth_scene --scene turnaway --supersample 3` (840 frames, 36h11) | 503 / 0 / 0 of 664 | 503 / 0 / 0 of 664 | 0 / 0 |
| Recording 1280x800, all 12 sweep starts | same sightings | same sightings | 0 / 0 |
| r1 tag-16 frames | id 16 on 60 of 60 | id 16 on 60 of 60 | 0 / 0 |

Worst corner on FlyingArUco tracked: 0.596 / 1.146 -> 0.602 / 1.228 px, overall (the added
tags are steep views). On `turnaway`, unchanged at 0.2175 / 0.3002 px.

What these do and do not show:
- FlyingArUco's frames are independent images, not a sequence, so its tracked run tests the
  tracked detector's decode and merge paths and not tracking across frames. The lost tag is
  frame 1292 id 236, as on the full path.
- `turnaway` is 36h11 (3 allowed bits), which has no wrong IDs before or after, so it shows
  no loss on a steep sequence and cannot show the wrong-ID gain. The render is at
  /mnt/ssd-samsung/eidos-targets/retryid/turnaway-ss3 and is not in this repo.

### Live map storage, round 1: revisits stop growing the map (2026-11-07)

The tags and live map graph made 168,650 steady allocations over clip a (1021 frames) against
1 for the tags alone. The frame path, the tag map refit, long tracks, the new corners' spacing
test and LK's scalar windows now reuse their storage (same output). Two map rules grew the map
on a revisit of mapped space: the keyframe admission kept a covered view every 300 frames, and
budget cells opened around mapped surfaces as triangulation noise carried settling points past
a cell face. Both changes go through mapper gate v2. Base: clean dev bbd634a6. Nulls N1-N3
rebuilt on it. 10 noise seeds a side. Each cell gives the median, base to new, then worse-by
(the new build's mean difference, positive is worse) with the null range.

| Arm | Change | Verdict | Cells that moved (posed frames; err in cm) |
| --- | --- | --- | --- |
| A | admission: no forced 300-frame keep; a tag counts as new only in a sighting large enough to place it (20 px) | PASS | none: worse-by +0 in all 15 cells (the forced keep never fired on these inputs) |
| A + B | B: a point settling within half a side past an open cell's face joins that cell | PASS | off1200 posed 1582 -> 1582, +20.3 (null -3..+19.7; seed CI -10.9..+70.7, p 0.21), err -0.049; t300 posed +2.5, err -0.021; synth posed 1568 -> 1564, +4.6 (null +5.3..+15.9), err -0.007; all and off400 +0. Map points on `all` 2015 -> 1783 |

On the sweep test (tags and the live map, the camera going back and forth over a mapped
scene, `mapping_live.rs`): before A, B and the setup pools, 19 of 240 ticks allocated after
720 frames of warm-up. After them, 0 of 240 ticks allocate after 1800 frames, with the budget
cells (six per track, 2100 at the default 250 tracks) and the refit's views (1200) made at
setup: 672 KB more heap at setup, peak live heap +350 KB (28.70 to 29.05 MiB) and max RSS
29.1 to 30.0 MiB on the recording. The refit's sampled views keep growing
until its log holds 300 keyframes (1500 frames), hence the warm-up. The recording's runs open
446-983 cells.

On the CM5 (Raze #2, image dev.993, one core, 2042-frame recording, tags and the live map through
the graph, base dev 1a8c8c0b, three interleaved rounds each):

| Per tick | Base | With this series |
| --- | --- | --- |
| p50 | 8.25-8.27 ms | 8.22-8.42 ms |
| p90 | 16.63-16.76 ms | 15.61-15.79 ms |
| max | 33.14-33.52 ms | 31.54-31.71 ms |
| RSS at frame 2000 | 34.5-35.2 MB | 38.0-38.4 MB |
| Posed frames | 1979 | 1979 |
| Points in the last snapshot | 1997 | 1742 |

Max RSS rises about 3 MB on the board against about 1 MB on x86. The mapper's setup heap, whole
series, goes 409,431 -> 2,112,831 bytes (1280x800, `calibrator_heap`; the same at 640x400, so it
does not scale with the frame), of which the budget cells and refit views are 672 KB; the rest of
the rise is not attributed yet. These board numbers were taken before the mapper borrowed its
frame, with the series' frame shares still in it (since removed; replay output is the same
without them). The smaller last snapshot is the admission and budget
join change (A + B above), which passed gate v2.

## Notes

- **A bug in an earlier comparison.** The OpenCV runner used before this harness
  (`$S/compare`, v2) read OpenCV 5's marker ids as a column (`at<int>(i, 0)`), but OpenCV 5
  returns them as one row. So every marker in a frame got the first marker's id. The v3
  runner here reads a `std::vector<int>`. Earlier OpenCV misdecode counts from that runner
  are invalid.
- **Eidos's weak spots on this corpus:**
  - steep angles: 118 of 317 found, where every other detector finds 285-317;
  - motion-blur corners: median 0.16-0.37 px, against NAPA's 0.02-0.03;
  - overexposure: 0.31 px, against NAPA's 0.07-0.17;
  - the 22 px size: 49 of 50.

  They are recorded here as measured; nothing in Eidos was changed for this comparison.

### Uncached frames, round 1: the copy-once policy and the tracked node's row waits (2026-11-06)

The fused tracked node measured here has since been removed in favour of the staged group,
and its `last_timing` and `eidos.tracked_detect.*` metrics went with it. The node columns and
the row-wait table stay as the record of this round.

Reported: the tracked node took 0.91-0.95 ms with the ISP's L1 against 0.50-0.54 ms with a
CPU L1, the staged group the same on both, and the L1 was flagged uncached. Over IPC the
frame and L1 turned out to be cached, so the copy was not running. Two things were measured
on CM5 Raze #1 (dev.934), one A76 core (CPU 3), with a bench outside the repo that puts the
L1 in host memory, a cached dma-heap buffer, or an uncached V4L2 (vb2 dma-contig) buffer.

Copy of one 640x400 level (256 KB), median of 400:

| Kernel | Warm host | Cold host | Cold dma-heap | Uncached V4L2 |
| --- | ---: | ---: | ---: | ---: |
| In-place read (no copy) | 5.9 us | 79 us | 71 us | 149 us (1.72 GB/s) |
| `ResidentLuma` (two 64 B ld1 x4 before the stores) | 8.6 | 113 | 103 | 155-160 (1.6 GB/s) |
| memcpy | 8.6 | 119 | 103 | 172-180 |
| ldp q, 128 / 256 / 512 B in flight | 8.4 / 8.4 / 9.6 | 107 / 109 / 113 | 101 / 104 / 108 | 156-181 / 158-176 / 178-192 |
| ldnp q, 256 B | 9.0 | 107 | 101 | 156-173 |
| Prefetch 1 KB / 4 KB ahead | 9.1 | 116 | 117 | 157-180 |
| `dc zva` on the destination | 16.6 | 124 | 115 | 163-198 |
| Four streams | 8.9 | 158 | 131 | 211-269 |

The copy runs at what the memory allows: uncached reads are 1.7 GB/s on the A76 whatever
the load width or the number in flight, and the copy adds 4% to that. Nothing beat the
existing kernel; it stays.

Tracked detection on the recording, 700 frames, 6 alternating rounds, p50 / mean / p99 ms
(ranges over rounds). Base dev 3d0e4527, candidate the shared copy (one per frame, made by
the first stage that reads the level, taken by every other):

| Source of the L1 | Node, base | Node, candidate | Staged group, base | Staged group, candidate |
| --- | --- | --- | --- | --- |
| Host (CPU box2) | 0.447-0.477 / 0.47-0.50 / 0.97-1.08 | 0.448-0.454 / 0.47-0.48 / 0.96-1.03 | 0.534-0.576 / 0.56-0.59 / 1.07-1.19 | 0.534-0.547 / 0.55-0.57 / 1.07-1.26 |
| Cached dma-heap | 0.455-0.483 / 0.48-0.51 / 0.97-1.09 | 0.456-0.468 / 0.48-0.49 / 0.98-1.05 | 0.542-0.582 / 0.57-0.61 / 1.10-1.33 | 0.546-0.561 / 0.57-0.58 / 1.10-1.15 |
| Uncached V4L2 | 0.618-0.655 / 0.65-0.68 / 1.16-1.22 | 0.632-0.648 / 0.65-0.67 / 1.17-1.32 | 0.898-0.920 / 1.24-1.26 / 3.24-3.44 | 0.728-0.751 / 0.75-0.77 / 1.30-1.44 |

Detections and refined corners are bit-identical in every cell. **Kept**: the staged group
read an uncached level in place (2x the copy at the mean, 2.5x at p99), now it reads the one
shared copy; cached sources are read in place as before.

Where the reported 0.4 ms goes: the node takes its row-progressive path when the level comes
attached to a frame whose rows are still arriving, and that call blocks until the frame
completes. The node now times every call (`TrackedDetectState::last_timing`, and with `stage-timing`
the `eidos.tracked_detect.*` metrics; the camera simulated by a thread on CPU 2 publishing
the recording's frames and L1, node on CPU 3):

| Frames | Compute p50 / p99 | Row wait p50 | Wall p50 |
| --- | ---: | ---: | ---: |
| Complete, L1 attached | 0.484 / 1.04 | 0.000 | 0.52 |
| 16 slices, 0.5 ms apart | 0.633 / 1.46 | 9.17 | 9.98 |
| 16 slices, no gap | 0.644 / 1.43 | 0.87 | 1.70 |
| 4 slices, 2 ms apart | 0.610 / 1.33 | 6.88 | 7.67 |
| 32 slices, 0.25 ms apart | 0.658 / 1.46 | 10.26 | 11.11 |

The row-progressive detection costs about 0.15 ms of CPU a frame more than detecting the
complete frame (with or without gaps between slices, so it is the per-slice work, not cold
caches), and the rest of a sliced call is waiting for the camera. A node time that includes
the wait is not CPU time; `compute` is the number to compare with the stage nodes, whose
timers start once the frame is complete. Raze #2's live path confirms it: every frame there
arrives cached and row-progressive with either L1, the copy never runs, and the longer handler
time with the ISP's L1 is row wait (same CPU per frame).

### Live path, round 1: a tagged PiSP recording (2026-11-06)

A 36h11 tag (id 16, 216-284 px a side) stood still in front of Raze #1's camera. Styx
recorded 1200 live frames at 1280x800, 30 fps (`Frames::gray().size(1280, 800).fps(30)
.pyramid(1)`): each frame's luma and the PiSP's half-size output (the companion, a cached
`pispbe` dma-buf, 2x2 box filter as Styx 7cff38cc sets it). The ISP skipped 9 frames, and
every recorded frame has its level. The PiSP level against a box2 of the same luma: 88.95%
of pixels identical, the rest 1 grey level off, max 2 (the back end averages before
rounding). Only that half-size level came from the ISP: the coarse pass's quarter-size level
was built on the CPU from it, here and on the board. So the Lanczos L2 and L3 on output 0 in
Styx e756892 (fixed in d471bd2b) do not touch these numbers. A run on that Styx's hardware
L2 or L3 would be suspect.

`tag_compare_bench --level` attaches each recorded level as the frame's companion; without it
the bench builds the CPU box2 level. Recall and corners, x86 (the board gives the same frames
and ids, corners within 0.0002 px):

| Mode | Found id 16, PiSP level | Found id 16, CPU box2 | Corners PiSP vs box2, median / p95 / max px | Frames with identical corners |
| --- | ---: | ---: | ---: | ---: |
| Tracked (stream path) | 1197 / 1200 | 1197 / 1200 | 0.0000 / 0.0001 / 0.173 | 1136 / 1197 |
| Search (every frame a full search) | 1197 / 1200 | 1197 / 1200 | 0.0000 / 0.0000 / 0.032 | 1183 / 1197 |

Both paths miss the same three frames: frames 0-2, where the exposure was still settling. No
other id was reported. The corners are refined on the full-size luma, so the level only
changes which candidates reach the refinement, and the corners agree. The tracked path's
0.173 px is one frame whose window came from a slightly different previous fix.

Corner stability on the static tag, per corner over the 1197 frames: the standard deviation
of x and y is 0.010-0.023 px (mean radial 0.021 px), the same on the PiSP level and on box2
to the fourth decimal. Half the frame-to-frame difference, which ignores slow drift, is
0.004-0.012 px per axis (mean radial 0.010 px).

Timing on the live path: Raze #1, image dev.934+599c63cd, `tag_compare_bench` from dev
f0030ee8 with `--level` and `--cold`, CPU 3, one session under the board lock, 6 alternating
rounds of all twelve runs, all 1200 frames, warmup 1. `--cold on` writes through 16 MB before
each frame's timer, so the frame and the level are read from DRAM as a camera's are. Medians
over the rounds of each run's p50 / p99, ms:

| Level | Tracked p50 / p99 | Search p50 / p99 |
| --- | ---: | ---: |
| CPU box2, built in the timed region, frame in cache | 0.655 / 0.870 | 0.797 / 0.903 |
| Box2 companion, in cache (the column above) | 0.559 / 0.759 | 0.703 / 0.795 |
| PiSP level, in cache | 0.569 / 0.771 | 0.717 / 0.804 |
| CPU box2 built from a cold frame | 1.003 / 1.460 | 1.158 / 1.609 |
| PiSP level and frame cold (the live path) | 0.690 / 0.986 | 0.839 / 1.123 |

Per-round p50 differences, tracked: PiSP cold minus CPU cold -0.218 to -0.338 (6/6); PiSP
cold minus PiSP in cache +0.098 to +0.133; PiSP minus box2 companion, both in cache, +0.008
to +0.017 (6/6; search +0.013 to +0.016), so the PiSP's one-grey-level differences cost the
detector about 0.01 ms. Each run's detections were identical across rounds. (A cold box2
companion is not listed: the bench builds it after the flush, which warms the frame again.)

On the live path the PiSP level saves about 0.31 ms p50 per tracked frame over building the
level on the CPU, at the same recall and the same corners.
