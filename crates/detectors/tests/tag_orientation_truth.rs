//! Tag orientation against an outside reference: which physical corner of a
//! printed tag is corner 0, and which way the tag's axes point, checked on
//! tags Eidos did not draw.
//!
//! The tags are the AprilTag library's own images (`apriltag_to_image` of
//! AprilTag 3.4.5, the function the official prints come from, from its
//! `codedata`, `bit_x` and `bit_y` tables; the common tag generators give
//! the same bitmaps), and for one ArUco dictionary OpenCV's `generateImageMarker`. They
//! are placed the way a field layout places them: a centre and roll, pitch,
//! yaw (`R = Rz(yaw) Ry(pitch) Rx(roll)`) of a tag frame with `+X` out of the
//! printed face, `+Z` up the print and `+Y` to the right of a viewer facing it,
//! the print upright and unmirrored from the front. A known pinhole renders
//! them, the default detector finds them, and
//! - each detection's corners are the projected printed top-left, top-right,
//!   bottom-right and bottom-left corners, in that order;
//! - each tag's own pose (`solve_square_pnp`) is the true pose of the tag
//!   frame of `docs/pose.md` (`x` right as printed, `y` down, `z` into the
//!   tag);
//! - the multi-tag camera pose from the layout's centres and angles, turned
//!   into that frame with one fixed rotation, is the true camera pose.
//!
//! A tag printed upside down (a half turn about its face normal) where the
//! layout says upright fails the check.

use eidos_aruco::ArucoDictionaryKind;
use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, KnownTag, KnownTagPoses,
    LensModel, MultiTagPose, MultiTagPoseConfig, MultiTagPoseSolver, PixelCoordinate,
    PnpRefineConfig, RotationMatrix3, Se3Transform, TagCorners, Translation3, flu_from_optical,
    rotation_angle_between, se3_compose, se3_inverse, solve_square_pnp,
};
use eidos_core::FrameLeaseCompat as _;
use eidos_core::catalog::OpParams;
use eidos_detectors::aruco::{TrackedTagArgs, TrackedTagOutput};
use eidos_detectors::catalog::TrackedDetectorParams;
use eidos_frame::pyramid::box_downscale_luma;
use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture};

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 800;
/// Side of the black square, as a layout gives it.
const SIDE: f64 = 0.2;

/// A reference tag: its printed bitmap, rows top-down, `#` black, with the
/// one-cell white ring around the black square.
struct RefTag {
    kind: ArucoDictionaryKind,
    id: u32,
    rows: &'static [&'static str],
}

#[rustfmt::skip]
static REFERENCE: &[RefTag] = &[
    // tag16h5: 30 codes; sha256 over every id (one byte per pixel, 1 = white,
    // ids in order, rows top-down) 98d98498968c4d702f8e2e46b66c677d26ecd6415aed323ba10a6851a7279a3c.
    RefTag { kind: ArucoDictionaryKind::AprilTag16h5, id: 0, rows: &[
        "........",
        ".######.",
        ".###.##.",
        ".###..#.",
        ".####.#.",
        ".#.#..#.",
        ".######.",
        "........",
    ] },
    RefTag { kind: ArucoDictionaryKind::AprilTag16h5, id: 5, rows: &[
        "........",
        ".######.",
        ".##...#.",
        ".#....#.",
        ".##..##.",
        ".#.#..#.",
        ".######.",
        "........",
    ] },
    RefTag { kind: ArucoDictionaryKind::AprilTag16h5, id: 7, rows: &[
        "........",
        ".######.",
        ".#...##.",
        ".##...#.",
        ".##.###.",
        ".##.#.#.",
        ".######.",
        "........",
    ] },
    RefTag { kind: ArucoDictionaryKind::AprilTag16h5, id: 29, rows: &[
        "........",
        ".######.",
        ".#.#.##.",
        ".#....#.",
        ".###.##.",
        ".#...##.",
        ".######.",
        "........",
    ] },
    // tag25h9: 35 codes; sha256 over every id (one byte per pixel, 1 = white,
    // ids in order, rows top-down) 7ec8c59b983f960182e0001cb2c5437529b775c011c75a18d52ebe10d6eee618.
    RefTag { kind: ArucoDictionaryKind::AprilTag25h9, id: 0, rows: &[
        ".........",
        ".#######.",
        ".#.#.#.#.",
        ".##.#..#.",
        ".#.##.##.",
        ".#.....#.",
        ".#.###.#.",
        ".#######.",
        ".........",
    ] },
    RefTag { kind: ArucoDictionaryKind::AprilTag25h9, id: 5, rows: &[
        ".........",
        ".#######.",
        ".####..#.",
        ".##.#.##.",
        ".#.##.##.",
        ".###.#.#.",
        ".#..#..#.",
        ".#######.",
        ".........",
    ] },
    RefTag { kind: ArucoDictionaryKind::AprilTag25h9, id: 7, rows: &[
        ".........",
        ".#######.",
        ".#.#####.",
        ".##..###.",
        ".#.#...#.",
        ".##..#.#.",
        ".##.#..#.",
        ".#######.",
        ".........",
    ] },
    RefTag { kind: ArucoDictionaryKind::AprilTag25h9, id: 34, rows: &[
        ".........",
        ".#######.",
        ".##.#..#.",
        ".#.##..#.",
        ".###.###.",
        ".##...##.",
        ".##...##.",
        ".#######.",
        ".........",
    ] },
    // tag36h10: 2320 codes; sha256 over every id (one byte per pixel, 1 = white,
    // ids in order, rows top-down) 5f50ab3cbd9c9d2844c36bab67c5c093ff13c0eefa7fb679854d0a1b060f9211.
    RefTag { kind: ArucoDictionaryKind::AprilTag36h10, id: 0, rows: &[
        "..........",
        ".########.",
        ".####...#.",
        ".###.#.##.",
        ".#.##.###.",
        ".#.#.#.##.",
        ".##..#.##.",
        ".####...#.",
        ".########.",
        "..........",
    ] },
    RefTag { kind: ArucoDictionaryKind::AprilTag36h10, id: 5, rows: &[
        "..........",
        ".########.",
        ".###...##.",
        ".##.....#.",
        ".#####.##.",
        ".#.#..#.#.",
        ".##.##.##.",
        ".#.#....#.",
        ".########.",
        "..........",
    ] },
    RefTag { kind: ArucoDictionaryKind::AprilTag36h10, id: 7, rows: &[
        "..........",
        ".########.",
        ".##.###.#.",
        ".###...##.",
        ".#.#..#.#.",
        ".#.....##.",
        ".##.#...#.",
        ".#.....##.",
        ".########.",
        "..........",
    ] },
    RefTag { kind: ArucoDictionaryKind::AprilTag36h10, id: 2319, rows: &[
        "..........",
        ".########.",
        ".#..#...#.",
        ".#.##.#.#.",
        ".#.#....#.",
        ".####.###.",
        ".###..#.#.",
        ".#.#.##.#.",
        ".########.",
        "..........",
    ] },
    // tag36h11: 587 codes; sha256 over every id (one byte per pixel, 1 = white,
    // ids in order, rows top-down) 833ba77db0efcc45dcdc02c15caa42af23a4b81c3823f7f7fdf292dd577a3a5c.
    RefTag { kind: ArucoDictionaryKind::AprilTag36h11, id: 0, rows: &[
        "..........",
        ".########.",
        ".#..#.#.#.",
        ".##...#.#.",
        ".##..####.",
        ".#.#.####.",
        ".##.#..##.",
        ".####.###.",
        ".########.",
        "..........",
    ] },
    RefTag { kind: ArucoDictionaryKind::AprilTag36h11, id: 5, rows: &[
        "..........",
        ".########.",
        ".#....###.",
        ".#..###.#.",
        ".#..#..##.",
        ".#.#.#..#.",
        ".###...##.",
        ".#.#..###.",
        ".########.",
        "..........",
    ] },
    RefTag { kind: ArucoDictionaryKind::AprilTag36h11, id: 7, rows: &[
        "..........",
        ".########.",
        ".####.###.",
        ".####..##.",
        ".##.#.###.",
        ".#.#...##.",
        ".####...#.",
        ".##.#.###.",
        ".########.",
        "..........",
    ] },
    RefTag { kind: ArucoDictionaryKind::AprilTag36h11, id: 586, rows: &[
        "..........",
        ".########.",
        ".#...#.##.",
        ".#####..#.",
        ".#.#....#.",
        ".#.##.###.",
        ".#.#..#.#.",
        ".#..##..#.",
        ".########.",
        "..........",
    ] },
    // OpenCV 4.13 generateImageMarker(DICT_4X4_50, id, 6, 1), with a one-cell white ring added.
    RefTag { kind: ArucoDictionaryKind::Aruco4x4_50, id: 0, rows: &[
        "........",
        ".######.",
        ".#.#..#.",
        ".##.#.#.",
        ".###..#.",
        ".###.##.",
        ".######.",
        "........",
    ] },
    RefTag { kind: ArucoDictionaryKind::Aruco4x4_50, id: 5, rows: &[
        "........",
        ".######.",
        ".##...#.",
        ".#.##.#.",
        ".#..###.",
        ".#..#.#.",
        ".######.",
        "........",
    ] },
    RefTag { kind: ArucoDictionaryKind::Aruco4x4_50, id: 7, rows: &[
        "........",
        ".######.",
        ".#..###.",
        ".##.###.",
        ".#....#.",
        ".###.##.",
        ".######.",
        "........",
    ] },
    RefTag { kind: ArucoDictionaryKind::Aruco4x4_50, id: 49, rows: &[
        "........",
        ".######.",
        ".##.#.#.",
        ".######.",
        ".####.#.",
        ".###..#.",
        ".######.",
        "........",
    ] },

];

type V3 = [f64; 3];

fn mat_vec(m: &[[f64; 3]; 3], v: V3) -> V3 {
    [0, 1, 2].map(|r| m[r][0] * v[0] + m[r][1] * v[1] + m[r][2] * v[2])
}

fn mat_mul(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut out = [[0.0; 3]; 3];
    for (r, row) in out.iter_mut().enumerate() {
        for (c, value) in row.iter_mut().enumerate() {
            *value = (0..3).map(|k| a[r][k] * b[k][c]).sum();
        }
    }
    out
}

fn column(m: &[[f64; 3]; 3], c: usize) -> V3 {
    [m[0][c], m[1][c], m[2][c]]
}

fn add(a: V3, b: V3, s: f64) -> V3 {
    [a[0] + s * b[0], a[1] + s * b[1], a[2] + s * b[2]]
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `Rz(yaw) Ry(pitch) Rx(roll)`.
fn rpy(roll: f64, pitch: f64, yaw: f64) -> [[f64; 3]; 3] {
    let (sr, cr) = roll.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    let (sy, cy) = yaw.sin_cos();
    let rz = [[cy, -sy, 0.0], [sy, cy, 0.0], [0.0, 0.0, 1.0]];
    let ry = [[cp, 0.0, sp], [0.0, 1.0, 0.0], [-sp, 0.0, cp]];
    let rx = [[1.0, 0.0, 0.0], [0.0, cr, -sr], [0.0, sr, cr]];
    mat_mul(&rz, &mat_mul(&ry, &rx))
}

/// A tag of a field layout: centre and the rotation of its `+X`-out-of-face,
/// `+Z`-up frame in the field frame.
struct Placed<'a> {
    tag: &'a RefTag,
    centre: V3,
    field_from_layout_tag: [[f64; 3]; 3],
    /// The print turned a half turn about its face normal (upside down).
    half_turned: bool,
}

impl Placed<'_> {
    fn right(&self) -> V3 {
        column(&self.field_from_layout_tag, 1)
    }

    fn up(&self) -> V3 {
        column(&self.field_from_layout_tag, 2)
    }

    /// The printed corners of the black square in the field frame: top-left,
    /// top-right, bottom-right, bottom-left as printed, the print placed
    /// upright as the layout says.
    fn printed_corners(&self) -> [V3; 4] {
        let h = SIDE / 2.0;
        [(-h, h), (h, h), (h, -h), (-h, -h)]
            .map(|(r, u)| add(add(self.centre, self.right(), r), self.up(), u))
    }

    /// The tag frame of `docs/pose.md` in the field frame: `x` right as
    /// printed, `y` down the print, `z` into the tag, from the layout's
    /// frame by one fixed rotation (columns `+Y`, `-Z`, `-X`).
    fn field_from_tag(&self) -> Se3Transform {
        let layout_from_tag = [[0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0]];
        Se3Transform {
            rotation: RotationMatrix3 {
                m: mat_mul(&self.field_from_layout_tag, &layout_from_tag),
            },
            translation: Translation3 {
                x: self.centre[0],
                y: self.centre[1],
                z: self.centre[2],
            },
        }
    }

    /// The print's luma where the field point `p` of the tag plane lies, or
    /// `None` off the bitmap.
    fn luma_at(&self, p: V3) -> Option<f32> {
        let n = self.tag.rows.len();
        let cell = SIDE / (n - 2) as f64;
        let d = add(p, self.centre, -1.0);
        let (mut r, mut u) = (dot(d, self.right()), dot(d, self.up()));
        if self.half_turned {
            (r, u) = (-r, -u);
        }
        let i = (r / cell + n as f64 / 2.0).floor();
        let j = (n as f64 / 2.0 - u / cell).floor();
        if !(0.0..n as f64).contains(&i) || !(0.0..n as f64).contains(&j) {
            return None;
        }
        let black = self.tag.rows[j as usize].as_bytes()[i as usize] == b'#';
        Some(if black { 30.0 } else { 225.0 })
    }
}

fn calibration() -> CameraCalibration {
    CameraCalibration {
        intrinsics: CameraIntrinsics::new(900.0, 900.0, 640.0, 400.0),
        distortion: DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    }
}

/// The camera at the field origin looking along field `+X` (forward), level.
fn field_from_camera() -> Se3Transform {
    flu_from_optical()
}

fn project(camera_from_field: &Se3Transform, p: V3) -> (f64, f64) {
    let c = add(
        mat_vec(&camera_from_field.rotation.m, p),
        [
            camera_from_field.translation.x,
            camera_from_field.translation.y,
            camera_from_field.translation.z,
        ],
        1.0,
    );
    let k = calibration().intrinsics;
    (k.fx * c[0] / c[2] + k.cx, k.fy * c[1] / c[2] + k.cy)
}

/// Renders the tags, 4x4 area samples per pixel, on a mid-grey background.
fn render(tags: &[Placed<'_>]) -> Vec<u8> {
    let (w, h) = (WIDTH as usize, HEIGHT as usize);
    let mut image = vec![128u8; w * h];
    let camera = field_from_camera();
    let camera_from_field = se3_inverse(camera);
    let origin = [
        camera.translation.x,
        camera.translation.y,
        camera.translation.z,
    ];
    let k = calibration().intrinsics;
    for tag in tags {
        let n = tag.tag.rows.len() as f64;
        let ring = SIDE * n / (n - 2.0) / 2.0 * 1.5;
        let bounds = [(-ring, ring), (ring, ring), (ring, -ring), (-ring, -ring)].map(|(r, u)| {
            project(
                &camera_from_field,
                add(add(tag.centre, tag.right(), r), tag.up(), u),
            )
        });
        let x0 = bounds.iter().map(|b| b.0).fold(f64::MAX, f64::min).max(0.0) as usize;
        let x1 = (bounds.iter().map(|b| b.0).fold(f64::MIN, f64::max) as usize + 1).min(w);
        let y0 = bounds.iter().map(|b| b.1).fold(f64::MAX, f64::min).max(0.0) as usize;
        let y1 = (bounds.iter().map(|b| b.1).fold(f64::MIN, f64::max) as usize + 1).min(h);
        let normal = column(&tag.field_from_layout_tag, 0);
        for y in y0..y1 {
            for x in x0..x1 {
                let (mut sum, mut hits) = (0.0f32, 0u32);
                for sy in 0..4 {
                    for sx in 0..4 {
                        let u = x as f64 + (sx as f64 + 0.5) / 4.0;
                        let v = y as f64 + (sy as f64 + 0.5) / 4.0;
                        let ray = mat_vec(
                            &camera.rotation.m,
                            [(u - k.cx) / k.fx, (v - k.cy) / k.fy, 1.0],
                        );
                        let t = dot(add(tag.centre, origin, -1.0), normal) / dot(ray, normal);
                        if let Some(luma) = tag.luma_at(add(origin, ray, t)) {
                            sum += luma;
                            hits += 1;
                        }
                    }
                }
                if hits > 0 {
                    let old = f32::from(image[y * w + x]);
                    image[y * w + x] = ((sum + old * (16 - hits) as f32) / 16.0).round() as u8;
                }
            }
        }
    }
    image
}

/// Four tags of one family facing the camera about 2 m away, each with its
/// own roll, pitch and yaw; `half_turn` prints the second one upside down.
fn scene(kind: ArucoDictionaryKind, half_turn: bool) -> Vec<Placed<'static>> {
    let tags: Vec<&RefTag> = REFERENCE.iter().filter(|t| t.kind == kind).collect();
    assert_eq!(tags.len(), 4, "{kind:?}: four reference tags");
    let deg = core::f64::consts::PI / 180.0;
    let poses = [
        ([2.0, 0.35, 0.22], (0.0, 0.0, 180.0)),
        ([2.2, -0.35, 0.25], (35.0, 8.0, 160.0)),
        ([1.9, 0.38, -0.25], (-20.0, -10.0, 200.0)),
        ([2.3, -0.4, -0.22], (90.0, 5.0, 175.0)),
    ];
    tags.into_iter()
        .zip(poses)
        .enumerate()
        .map(|(i, (tag, (centre, (roll, pitch, yaw))))| Placed {
            tag,
            centre,
            field_from_layout_tag: rpy(roll * deg, pitch * deg, yaw * deg),
            half_turned: half_turn && i == 1,
        })
        .collect()
}

/// The check: every way the scene's poses can disagree with the truth.
fn check(kind: ArucoDictionaryKind, tags: &[Placed<'_>]) -> Vec<String> {
    let pixels = render(tags);
    let mut frame = FrameFixture::new(FixtureSize {
        width: WIDTH,
        height: HEIGHT,
    })
    .pattern(FixturePattern::Solid(128))
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let w = WIDTH as usize;
            row.data()[..w].copy_from_slice(&pixels[y * w..(y + 1) * w]);
        });
    let level = box_downscale_luma(&frame, 1).expect("pyramid");
    let mut params = TrackedDetectorParams::from_params(&[]);
    params.dictionary = kind;
    let mut detector = params.detector();
    let mut out = TrackedTagOutput::default();
    detector
        .apply_into(
            TrackedTagArgs {
                frame: (&frame).into(),
                level: (&level).into(),
            },
            &mut out,
        )
        .expect("detect");

    let calibration = calibration();
    let camera_from_field = se3_inverse(field_from_camera());
    let mut failures = Vec::new();
    let mut observations = Vec::new();
    for tag in tags {
        let id = tag.tag.id;
        let Some(corners) = out
            .validated
            .kept
            .items
            .iter()
            .zip(&out.refined.items)
            .find(|(d, _)| d.id == id)
            .map(|(_, r)| r.corners)
        else {
            failures.push(format!("{kind:?} id {id}: not detected"));
            continue;
        };
        let corners = corners.map(|p| PixelCoordinate {
            u: f64::from(p.x),
            v: f64::from(p.y),
        });
        // Corner order: the projected printed corners, top-left first.
        for (k, (seen, printed)) in corners.iter().zip(tag.printed_corners()).enumerate() {
            let (u, v) = project(&camera_from_field, printed);
            let error = (seen.u - u).hypot(seen.v - v);
            if error > 1.0 {
                failures.push(format!(
                    "{kind:?} id {id}: corner {k} at ({:.1}, {:.1}), the printed corner {k} is at ({u:.1}, {v:.1})",
                    seen.u, seen.v
                ));
            }
        }
        // The tag's own pose against the true camera_from_tag.
        let truth = se3_compose(camera_from_field, tag.field_from_tag());
        match solve_square_pnp(&corners, SIDE, &calibration, PnpRefineConfig::default()) {
            Some(solution) => {
                let pose = solution.best.camera_from_object;
                let angle = rotation_angle_between(&pose.rotation, &truth.rotation).to_degrees();
                let t = pose.translation;
                let distance = (t.x - truth.translation.x)
                    .hypot(t.y - truth.translation.y)
                    .hypot(t.z - truth.translation.z);
                if angle > 2.0 || distance > 0.03 {
                    failures.push(format!(
                        "{kind:?} id {id}: tag pose {angle:.1} deg and {distance:.3} m from the truth"
                    ));
                }
            }
            None => failures.push(format!("{kind:?} id {id}: no tag pose")),
        }
        observations.push(TagCorners { id, corners });
    }
    // The camera pose from the layout (centres and angles), as a caller gives it.
    let known = KnownTagPoses::new(
        tags.iter()
            .map(|t| KnownTag::new(t.tag.id, SIDE, t.field_from_tag()))
            .collect(),
    );
    let mut solver = MultiTagPoseSolver::new(known, MultiTagPoseConfig::default());
    let mut pose = MultiTagPose::default();
    let truth = field_from_camera();
    if solver.solve_into(&observations, &calibration, None, &mut pose) && pose.valid {
        let p = pose.reference_from_camera;
        let angle = rotation_angle_between(&p.rotation, &truth.rotation).to_degrees();
        let distance = (p.translation.x - truth.translation.x)
            .hypot(p.translation.y - truth.translation.y)
            .hypot(p.translation.z - truth.translation.z);
        if angle > 0.5 || distance > 0.02 || pose.inlier_tags as usize != tags.len() {
            failures.push(format!(
                "{kind:?}: camera pose {angle:.2} deg and {distance:.3} m from the truth, {} of {} tags inliers",
                pose.inlier_tags,
                tags.len()
            ));
        }
    } else {
        failures.push(format!("{kind:?}: no valid camera pose"));
    }
    failures
}

const KINDS: [ArucoDictionaryKind; 5] = [
    ArucoDictionaryKind::AprilTag16h5,
    ArucoDictionaryKind::AprilTag25h9,
    ArucoDictionaryKind::AprilTag36h10,
    ArucoDictionaryKind::AprilTag36h11,
    ArucoDictionaryKind::Aruco4x4_50,
];

#[test]
fn printed_tags_placed_by_a_field_layout_give_their_true_corners_and_poses() {
    let failures: Vec<String> = KINDS
        .into_iter()
        .flat_map(|kind| check(kind, &scene(kind, false)))
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_tag_printed_upside_down_fails_the_check() {
    for kind in KINDS {
        let failures = check(kind, &scene(kind, true));
        let turned = REFERENCE
            .iter()
            .filter(|t| t.kind == kind)
            .nth(1)
            .expect("tag")
            .id;
        assert!(
            failures
                .iter()
                .any(|f| f.contains(&format!("id {turned}: corner"))),
            "{kind:?}: the half-turned id {turned} passed: {failures:?}"
        );
        assert!(
            failures
                .iter()
                .any(|f| f.contains(&format!("id {turned}: tag pose"))),
            "{kind:?}: the half-turned id {turned}'s pose passed: {failures:?}"
        );
    }
}
