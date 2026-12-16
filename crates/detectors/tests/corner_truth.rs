//! Corner error against truth on the hard kinds of tag: motion-blurred,
//! low-contrast (a quiet zone darker than the background) and steeply
//! tilted. Each tag is rendered alone at a known pose (4x4 area samples,
//! then motion blur as a line integral, then noise), the default detector's
//! still search runs on the frame, and every refined corner is compared with
//! the projected corner of the tag's black square.
//!
//! The gate is on the whole set and on each kind: every tag found, and per
//! kind the median, the 95th percentile and the worst corner error (each tag
//! counted by its worst corner) and the number of tags over 1 px stay within
//! [`LIMITS`]. The limits hold the refiner to the accuracy it has on these
//! tags, so a change that ships a rough corner on a blurred or pale tag fails
//! here (the refiner of 2026-12-10 did: motion blur worst 4.16 px with 5
//! tags over 1 px, low contrast worst 7.95 px).
//! `CORNER_TRUTH_REPORT=1` prints every tag's errors. The renderer is
//! `support/tag_scene.rs`, which the detection digest
//! (`examples/detect_digest.rs`) shares.
#![allow(clippy::print_stdout)] // the per-kind figures are the test's report

#[path = "support/tag_scene.rs"]
mod tag_scene;

use eidos_aruco::ArucoDictionaryKind;
use eidos_core::FrameLeaseCompat as _;
use eidos_core::catalog::OpParams;
use eidos_detectors::aruco::TrackedTagOutput;
use eidos_detectors::catalog::TrackedDetectorParams;
use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture};
use tag_scene::{Look, Noise, Region, TagCells, View, motion_blur, paint, quantise};

const WIDTH: usize = 640;
const HEIGHT: usize = 480;
/// Focal length of the rendering pinhole, px.
const FOCAL: f64 = 600.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    MotionBlur,
    LowContrast,
    Steep,
}

/// One rendered tag.
#[derive(Clone, Copy, Debug)]
struct Case {
    kind: Kind,
    id: u32,
    /// Side of the black square seen face-on, px.
    side: f64,
    /// Roll in the image, then tilt about an in-plane axis at `axis`, degrees.
    roll: f64,
    tilt: f64,
    axis: f64,
    /// Motion blur length (px) and direction (degrees); 0 for none.
    blur: f64,
    blur_angle: f64,
    black: f32,
    white: f32,
    background: f32,
}

/// Per kind: most median, 95th percentile and worst error (px) of a tag's
/// worst corner, and most tags over 1 px.
const LIMITS: [(Kind, f64, f64, f64, usize); 3] = [
    (Kind::MotionBlur, 0.35, 1.5, 2.0, 2),
    (Kind::LowContrast, 0.05, 0.15, 0.3, 0),
    (Kind::Steep, 0.05, 0.15, 0.3, 0),
];

/// Low-contrast tags the still search does not find (a recall gap, not a
/// corner one: pale quiet zone, bright background). A miss not listed fails
/// the test; a listed id that is found should be taken off the list.
const KNOWN_MISSES: [u32; 6] = [5, 42, 116, 227, 264, 375];

fn cases() -> Vec<Case> {
    let mut cases = Vec::new();
    let mut id = 0u32;
    let mut next_id = || {
        id += 37;
        id % 587
    };
    // Motion blur: mid-size tags, 7 to 11 px of blur in eight directions.
    let sides = [50.0, 56.0, 62.0, 70.0, 100.0];
    for (i, &side) in sides.iter().enumerate() {
        for (j, &blur) in [7.0, 9.0, 11.0].iter().enumerate() {
            let k = (i * 3 + j) as f64;
            cases.push(Case {
                kind: Kind::MotionBlur,
                id: next_id(),
                side,
                roll: 17.0 + 23.0 * k,
                tilt: 15.0 + (k * 7.0) % 25.0,
                axis: 40.0 * k,
                blur,
                blur_angle: 13.0 + 47.0 * k,
                black: 30.0,
                white: 220.0,
                background: (140.0 + (k * 11.0) % 60.0) as f32,
            });
        }
    }
    // Low contrast: 40 to 90 levels between black and white, the quiet zone
    // often darker than the background, tilted up to 50 degrees.
    for k in 0..12 {
        let kf = f64::from(k);
        let black = 90.0 + (k * 7 % 31) as f32;
        let white = 160.0 + (k * 11 % 31) as f32;
        cases.push(Case {
            kind: Kind::LowContrast,
            id: next_id(),
            side: 42.0 + (kf * 5.0) % 24.0,
            roll: 11.0 + 29.0 * kf,
            tilt: 10.0 + (kf * 13.0) % 40.0,
            axis: 25.0 + 53.0 * kf,
            blur: 0.0,
            blur_angle: 0.0,
            black,
            white,
            background: if k % 3 == 2 {
                white - 15.0
            } else {
                225.0 + (k % 4) as f32 * 6.0
            },
        });
    }
    // Steep: 60 to 75 degrees of tilt.
    for k in 0..10 {
        let kf = f64::from(k);
        cases.push(Case {
            kind: Kind::Steep,
            id: next_id(),
            side: 60.0 + (kf * 9.0) % 50.0,
            roll: 7.0 + 37.0 * kf,
            tilt: 60.0 + (kf * 3.0) % 16.0,
            axis: 31.0 * kf,
            blur: 0.0,
            blur_angle: 0.0,
            black: 35.0,
            white: 215.0,
            background: 120.0 + (k % 5) as f32 * 25.0,
        });
    }
    cases
}

/// The view [`Case`] renders: the tag at the image centre through a pinhole
/// of [`FOCAL`] px.
fn view(case: &Case) -> View {
    View {
        centre: (WIDTH as f64 * 0.5, HEIGHT as f64 * 0.5),
        focal: FOCAL,
        side: case.side,
        roll: case.roll,
        tilt: case.tilt,
        axis: case.axis,
    }
}

/// The black square's corners in the image (corner 0 the printed top-left).
fn black_square(case: &Case) -> [(f64, f64); 4] {
    tag_scene::black_square(&view(case))
}

/// The tag alone on its background: 4x4 area samples, then motion blur as
/// a line integral, then noise of 1.5 levels.
fn render(case: &Case, truth: [(f64, f64); 4]) -> Vec<u8> {
    let cells = TagCells::new(ArucoDictionaryKind::AprilTag36h11, case.id).expect("36h11 id");
    let (w, h) = (WIDTH, HEIGHT);
    let mut sharp = vec![case.background; w * h];
    let reach = case.side * 1.2 + case.blur + 4.0;
    let region = Region::around((w as f64 * 0.5, h as f64 * 0.5), reach, w, h);
    let look = Look {
        black: case.black,
        white: case.white,
        background: case.background,
    };
    paint(&mut sharp, w, &cells, truth, look, region);
    let mut image = sharp.clone();
    motion_blur(
        &sharp,
        &mut image,
        (w, h),
        case.blur,
        case.blur_angle,
        region,
    );
    let mut noise = Noise(0x9e37_79b9_7f4a_7c15 ^ u64::from(case.id));
    quantise(&image, &mut noise, 1.5)
}

/// The detected tag's worst corner error against `truth`, each truth corner
/// matched to the nearest detected corner; `None` when the id is not found.
fn detect(case: &Case, pixels: &[u8], truth: [(f64, f64); 4]) -> Option<f64> {
    let mut frame = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .pattern(FixturePattern::Solid(0))
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[..WIDTH].copy_from_slice(&pixels[y * WIDTH..(y + 1) * WIDTH]);
        });
    let mut params = TrackedDetectorParams::from_params(&[]);
    params.dictionary = ArucoDictionaryKind::AprilTag36h11;
    let mut detector = params.detector();
    let mut out = TrackedTagOutput::default();
    detector
        .apply_still_frame_into(&frame, &mut out)
        .expect("detect");
    let corners = out
        .validated
        .kept
        .items
        .iter()
        .zip(&out.refined.items)
        .find(|(d, _)| d.id == case.id)
        .map(|(_, r)| r.corners)?;
    Some(
        truth
            .iter()
            .map(|&(u, v)| {
                corners
                    .iter()
                    .map(|p| (f64::from(p.x) - u).hypot(f64::from(p.y) - v))
                    .fold(f64::MAX, f64::min)
            })
            .fold(0.0, f64::max),
    )
}

fn stats(errors: &mut [f64]) -> (f64, f64, f64, usize) {
    errors.sort_by(f64::total_cmp);
    let n = errors.len();
    let median = if n % 2 == 1 {
        errors[n / 2]
    } else {
        0.5 * (errors[n / 2 - 1] + errors[n / 2])
    };
    let p95 = errors[((n - 1) as f64 * 0.95).round() as usize];
    (
        median,
        p95,
        errors[n - 1],
        errors.iter().filter(|&&e| e > 1.0).count(),
    )
}

#[test]
fn hard_tags_corners_stay_within_their_limits_against_truth() {
    let report = std::env::var_os("CORNER_TRUTH_REPORT").is_some();
    let mut failures = Vec::new();
    let mut by_kind: Vec<(Kind, Vec<f64>)> = LIMITS.iter().map(|l| (l.0, Vec::new())).collect();
    for case in cases() {
        let truth = black_square(&case);
        let pixels = render(&case, truth);
        match detect(&case, &pixels, truth) {
            Some(error) => {
                if report {
                    println!(
                        "{:?} id {} side {:.0} blur {:.0}: {error:.3} px",
                        case.kind, case.id, case.side, case.blur
                    );
                }
                by_kind
                    .iter_mut()
                    .find(|(k, _)| *k == case.kind)
                    .expect("kind")
                    .1
                    .push(error);
            }
            None if KNOWN_MISSES.contains(&case.id) => {
                println!("{:?} id {}: not detected (known miss)", case.kind, case.id);
            }
            None => failures.push(format!("{:?} id {}: not detected", case.kind, case.id)),
        }
    }
    for ((kind, errors), &(_, max_median, max_p95, max_worst, max_over)) in
        by_kind.iter_mut().zip(&LIMITS)
    {
        let (median, p95, worst, over) = stats(errors);
        println!(
            "{kind:?}: {} tags, median {median:.3} p95 {p95:.3} worst {worst:.3} px, {over} over 1 px",
            errors.len()
        );
        if median > max_median || p95 > max_p95 || worst > max_worst || over > max_over {
            failures.push(format!(
                "{kind:?}: median {median:.3} p95 {p95:.3} worst {worst:.3} px, {over} over 1 px; limits {max_median} {max_p95} {max_worst} px, {max_over}"
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
