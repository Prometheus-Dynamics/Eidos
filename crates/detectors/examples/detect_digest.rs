//! A digest of what the default tag detector outputs on a fixed corpus, to
//! prove that a change leaves the output bit-for-bit as it was.
//!
//! ```text
//! cargo run --release -p eidos-detectors --example detect_digest [--features x86,simd]
//! ```
//!
//! The corpus is rendered in-process from fixed seeds (`tests/support/tag_scene.rs`,
//! the corner-truth test's renderer): 320x240, 640x480 and 1280x800 frames,
//! each a grid of tags of one dictionary (ArUco 4x4, 5x5, 6x6; AprilTag
//! 16h5, 25h9, 36h11) in one style: mixed, motion-blurred, low-contrast,
//! steeply tilted, small, or noisy. Every frame goes through the default
//! detector's still search (`apply_still_frame_into`, a fresh detector per
//! frame); then per size a ten-frame sequence of drifting tags (one leaving
//! at frame 6) goes through the tracked path (`apply_frame_into`, one
//! detector across the sequence). With `EIDOS_DETECT_CORPUS` naming a
//! directory, each `corpus-WxH/frames.raw` in it (8-bit grey, `W * H` bytes
//! per frame) adds its frames: the still search with the default dictionary
//! and with 36h11, and the tracked path over the file's frames in order.
//!
//! Output, one line per frame and a total:
//!
//! ```text
//! frame 0007 still-320x240-Aruco4x4_50-pale dets=11 rej=0 hash=89ab...
//! total frames=168 detections=2961 hash=0123...
//! ```
//!
//! `hash` is FNV-1a over every kept detection (id, rotation, Hamming
//! distance, integer quad, the sub-pixel and the refined corners as exact
//! `f32` bits with their `refined` flags) and every rejected one (index, id,
//! rotation, Hamming distance, quad, reason). Below each frame line, lines
//! starting with a space show those values (corners as `x/y` with their bits)
//! for a reader of a difference; `scripts/check-same-detections.sh` compares
//! the frame lines.
#![allow(clippy::print_stdout)]

#[path = "../tests/support/tag_scene.rs"]
mod tag_scene;

use eidos_aruco::{ArucoDictionaryKind, dictionary};
use eidos_core::FrameLease;
use eidos_core::FrameLeaseCompat as _;
use eidos_core::catalog::OpParams;
use eidos_detectors::aruco::TrackedTagOutput;
use eidos_detectors::catalog::TrackedDetectorParams;
use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture};
use tag_scene::{Look, Noise, Region, TagCells, View, black_square, motion_blur, paint, quantise};

use ArucoDictionaryKind as D;

const SIZES: [(usize, usize); 3] = [(320, 240), (640, 480), (1280, 800)];
const DICTS: [D; 6] = [
    D::Aruco4x4_50,
    D::Aruco5x5_100,
    D::Aruco6x6_250,
    D::AprilTag16h5,
    D::AprilTag25h9,
    D::AprilTag36h11,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    Mixed,
    Blur,
    Pale,
    Steep,
    Small,
    Noisy,
}

const STYLES: [Style; 6] = [
    Style::Mixed,
    Style::Blur,
    Style::Pale,
    Style::Steep,
    Style::Small,
    Style::Noisy,
];

/// One tag of a frame: where it is and how it looks.
struct Tag {
    cells: TagCells,
    view: View,
    blur: f64,
    blur_angle: f64,
    black: f32,
    white: f32,
    /// Image drift per frame of a sequence, px.
    drift: (f64, f64),
}

struct Scene {
    w: usize,
    h: usize,
    background: f32,
    sigma: f64,
    tags: Vec<Tag>,
}

/// Uniform in `lo..hi`.
fn range(rng: &mut Noise, lo: f64, hi: f64) -> f64 {
    lo + (hi - lo) * rng.uniform()
}

/// A grid of tags of `dict` in `style` on a `w` x `h` frame, drawn from
/// `seed`; `travel` px of drift room is kept around each tag.
fn scene(w: usize, h: usize, dict: D, style: Style, seed: u64, travel: f64) -> Scene {
    let mut rng = Noise(seed);
    let cell = if style == Style::Small {
        48.0
    } else {
        (w as f64 / 6.0).clamp(80.0, 160.0)
    };
    let (cols, rows) = ((w as f64 / cell) as usize, (h as f64 / cell) as usize);
    let (ox, oy) = (
        (w as f64 - cols as f64 * cell) * 0.5,
        (h as f64 - rows as f64 * cell) * 0.5,
    );
    let pale = style == Style::Pale;
    let background = if pale {
        if seed.is_multiple_of(2) { 232.0 } else { 160.0 }
    } else {
        range(&mut rng, 100.0, 200.0).round() as f32
    };
    let sigma = match style {
        Style::Noisy => 8.0,
        _ => 2.0,
    };
    let count = u32::try_from(dictionary(dict).marker_count).expect("marker count");
    let mut tags = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            let blur = match style {
                Style::Blur => range(&mut rng, 4.0, 11.0),
                Style::Mixed | Style::Noisy if rng.uniform() < 0.5 => range(&mut rng, 1.0, 4.0),
                _ => 0.0,
            };
            let tilt = match style {
                Style::Steep => range(&mut rng, 55.0, 75.0),
                Style::Blur => range(&mut rng, 0.0, 30.0),
                _ => range(&mut rng, 0.0, 50.0),
            };
            // The painted reach (1.2 sides + blur + 4) and the drift stay inside the cell.
            let most = ((cell * 0.5 - blur - 4.0 - travel) / 1.2).max(6.0);
            let side = most * range(&mut rng, 0.6, 1.0);
            let slack = (cell * 0.5 - side * 1.2 - blur - 4.0 - travel).max(0.0);
            let centre = (
                ox + (c as f64 + 0.5) * cell + range(&mut rng, -slack, slack),
                oy + (r as f64 + 0.5) * cell + range(&mut rng, -slack, slack),
            );
            let (black, white) = if pale {
                (
                    range(&mut rng, 85.0, 120.0).round() as f32,
                    range(&mut rng, 150.0, 190.0).round() as f32,
                )
            } else {
                (
                    range(&mut rng, 20.0, 50.0).round() as f32,
                    range(&mut rng, 180.0, 235.0).round() as f32,
                )
            };
            let id = (rng.uniform() * f64::from(count)) as u32 % count;
            tags.push(Tag {
                cells: TagCells::new(dict, id).expect("id in the dictionary"),
                view: View {
                    centre,
                    focal: w as f64 * 0.9,
                    side,
                    roll: range(&mut rng, 0.0, 360.0),
                    tilt,
                    axis: range(&mut rng, 0.0, 180.0),
                },
                blur,
                blur_angle: range(&mut rng, 0.0, 180.0),
                black,
                white,
                drift: (range(&mut rng, -1.5, 1.5), range(&mut rng, -1.5, 1.5)),
            });
        }
    }
    Scene {
        w,
        h,
        background,
        sigma,
        tags,
    }
}

/// Frame `t` of the scene (tags moved by `t` drifts; tags whose index is in
/// `hidden` left out), with noise from `seed`.
fn render(scene: &Scene, t: f64, hidden: &[usize], seed: u64) -> Vec<u8> {
    let (w, h) = (scene.w, scene.h);
    let mut sharp = vec![scene.background; w * h];
    let mut moved = Vec::new();
    for (k, tag) in scene.tags.iter().enumerate() {
        if hidden.contains(&k) {
            continue;
        }
        let view = View {
            centre: (
                tag.view.centre.0 + tag.drift.0 * t,
                tag.view.centre.1 + tag.drift.1 * t,
            ),
            ..tag.view
        };
        let reach = view.side * 1.2 + tag.blur + 4.0;
        let region = Region::around(view.centre, reach, w, h);
        let look = Look {
            black: tag.black,
            white: tag.white,
            background: scene.background,
        };
        paint(&mut sharp, w, &tag.cells, black_square(&view), look, region);
        moved.push((tag, region));
    }
    let mut image = sharp.clone();
    for (tag, region) in moved {
        motion_blur(&sharp, &mut image, (w, h), tag.blur, tag.blur_angle, region);
    }
    quantise(&image, &mut Noise(seed), scene.sigma)
}

fn frame_of(pixels: &[u8], w: usize, h: usize) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize {
        width: w as u32,
        height: h as u32,
    })
    .pattern(FixturePattern::Solid(0))
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[..w].copy_from_slice(&pixels[y * w..(y + 1) * w]);
        });
    frame
}

fn detector(dict: D) -> eidos_detectors::aruco::TrackedTagDetector {
    let mut params = TrackedDetectorParams::from_params(&[]);
    params.dictionary = dict;
    params.detector()
}

/// FNV-1a, 64 bits.
struct Fnv(u64);

impl Fnv {
    fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }

    fn bytes(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    }

    fn u32(&mut self, v: u32) {
        self.bytes(&v.to_le_bytes());
    }

    fn u64(&mut self, v: u64) {
        self.bytes(&v.to_le_bytes());
    }
}

fn point(x: f32, y: f32) -> String {
    format!("{x}/{y} ({:08x}/{:08x})", x.to_bits(), y.to_bits())
}

/// The frame's digest line and detail lines; returns (hash, detections).
fn digest(index: usize, name: &str, out: &TrackedTagOutput) -> (u64, usize) {
    let mut fnv = Fnv::new();
    let mut detail = Vec::new();
    let kept = &out.validated.kept.items;
    fnv.u64(kept.len() as u64);
    for (k, d) in kept.iter().enumerate() {
        fnv.u32(d.id);
        fnv.bytes(&[d.rotation, d.hamming_distance]);
        for p in d.quad.corners {
            fnv.bytes(&p.x.to_le_bytes());
            fnv.bytes(&p.y.to_le_bytes());
        }
        let mut line = format!(
            " kept {k} id {} rot {} ham {} quad {:?}",
            d.id,
            d.rotation,
            d.hamming_distance,
            d.quad.corners.map(|p| (p.x, p.y))
        );
        for (what, set) in [("sub", &out.corners.items), ("refined", &out.refined.items)] {
            match set.get(k) {
                Some(q) => {
                    fnv.bytes(&[1, u8::from(q.refined)]);
                    line.push_str(&format!(
                        " {what}{} [",
                        if q.refined { "" } else { "(unrefined)" }
                    ));
                    for (i, p) in q.corners.iter().enumerate() {
                        fnv.u32(p.x.to_bits());
                        fnv.u32(p.y.to_bits());
                        line.push_str(&format!(
                            "{}{}",
                            if i > 0 { ", " } else { "" },
                            point(p.x, p.y)
                        ));
                    }
                    line.push(']');
                }
                None => {
                    fnv.bytes(&[0]);
                    line.push_str(&format!(" {what} none"));
                }
            }
        }
        detail.push(line);
    }
    // Lengths beyond the kept ones (they should be parallel).
    fnv.u64(out.corners.items.len() as u64);
    fnv.u64(out.refined.items.len() as u64);
    let rejected = &out.validated.rejected;
    fnv.u64(rejected.len() as u64);
    for r in rejected {
        let d = &r.detection;
        fnv.u64(r.index as u64);
        fnv.u32(d.id);
        fnv.bytes(&[d.rotation, d.hamming_distance]);
        for p in d.quad.corners {
            fnv.bytes(&p.x.to_le_bytes());
            fnv.bytes(&p.y.to_le_bytes());
        }
        let reason = format!("{:?}", r.reason);
        fnv.bytes(reason.as_bytes());
        detail.push(format!(
            " rejected {} id {} rot {} ham {} quad {:?} {reason}",
            r.index,
            d.id,
            d.rotation,
            d.hamming_distance,
            d.quad.corners.map(|p| (p.x, p.y))
        ));
    }
    println!(
        "frame {index:04} {name} dets={} rej={} hash={:016x}",
        kept.len(),
        rejected.len(),
        fnv.0
    );
    for line in detail {
        println!("{line}");
    }
    (fnv.0, kept.len())
}

struct Totals {
    frames: usize,
    detections: usize,
    fnv: Fnv,
}

impl Totals {
    fn add(&mut self, name: &str, out: &TrackedTagOutput) {
        let (hash, dets) = digest(self.frames, name, out);
        self.frames += 1;
        self.detections += dets;
        self.fnv.u64(hash);
    }
}

fn still(totals: &mut Totals, name: &str, pixels: &[u8], w: usize, h: usize, dict: D) {
    let frame = frame_of(pixels, w, h);
    let mut out = TrackedTagOutput::default();
    detector(dict)
        .apply_still_frame_into(&frame, &mut out)
        .expect("still search");
    totals.add(name, &out);
}

fn video(totals: &mut Totals, name: &str, frames: &[Vec<u8>], w: usize, h: usize, dict: D) {
    let mut det = detector(dict);
    let mut out = TrackedTagOutput::default();
    for (i, pixels) in frames.iter().enumerate() {
        det.apply_frame_into(&frame_of(pixels, w, h), &mut out)
            .expect("tracked frame");
        totals.add(&format!("{name}-f{i:02}"), &out);
    }
}

/// Frames of `corpus-WxH/frames.raw` files under `dir`, by file.
fn recorded(dir: &str) -> Vec<(String, usize, usize, Vec<Vec<u8>>)> {
    let mut found = Vec::new();
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("EIDOS_DETECT_CORPUS={dir}: {e}"))
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    entries.sort();
    for name in entries {
        let Some((w, h)) = name
            .strip_prefix("corpus-")
            .and_then(|s| s.split_once('x'))
            .and_then(|(w, h)| Some((w.parse::<usize>().ok()?, h.parse::<usize>().ok()?)))
        else {
            continue;
        };
        let path = format!("{dir}/{name}/frames.raw");
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        assert!(
            w > 0 && h > 0 && bytes.len() % (w * h) == 0,
            "{path}: {} bytes is not a whole number of {w}x{h} frames",
            bytes.len()
        );
        let frames = bytes.chunks_exact(w * h).map(<[u8]>::to_vec).collect();
        found.push((name, w, h, frames));
    }
    found
}

fn main() {
    let mut totals = Totals {
        frames: 0,
        detections: 0,
        fnv: Fnv::new(),
    };
    let mut seed = 0x5eed_0000_u64;
    for &(w, h) in &SIZES {
        for &dict in &DICTS {
            for &style in &STYLES {
                seed += 1;
                let scene = scene(w, h, dict, style, seed, 0.0);
                let pixels = render(&scene, 0.0, &[], seed ^ 0x0a15e);
                let name = format!("still-{w}x{h}-{dict:?}-{style:?}").to_lowercase();
                still(&mut totals, &name, &pixels, w, h, dict);
            }
        }
        for dict in [D::Aruco4x4_50, D::AprilTag36h11] {
            seed += 1;
            let scene = scene(w, h, dict, Style::Mixed, seed, 15.0);
            let frames: Vec<Vec<u8>> = (0..10u32)
                .map(|t| {
                    let hidden: &[usize] = if t >= 6 { &[0] } else { &[] };
                    render(&scene, f64::from(t), hidden, seed ^ (u64::from(t) << 20))
                })
                .collect();
            video(
                &mut totals,
                &format!("video-{w}x{h}-{dict:?}").to_lowercase(),
                &frames,
                w,
                h,
                dict,
            );
        }
    }
    if let Ok(dir) = std::env::var("EIDOS_DETECT_CORPUS") {
        for (name, w, h, frames) in recorded(&dir) {
            for (i, pixels) in frames.iter().enumerate() {
                for dict in [D::Aruco4x4_50, D::AprilTag36h11] {
                    still(
                        &mut totals,
                        &format!("{name}/{i:05}-{dict:?}").to_lowercase(),
                        pixels,
                        w,
                        h,
                        dict,
                    );
                }
            }
            video(
                &mut totals,
                &format!("{name}/tracked"),
                &frames,
                w,
                h,
                D::Aruco4x4_50,
            );
        }
    }
    println!(
        "total frames={} detections={} hash={:016x}",
        totals.frames, totals.detections, totals.fnv.0
    );
}
