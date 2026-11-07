//! Renders a synthetic ground-truth scene for the pose, depth and mesh
//! benches: a room of textured floor, low-texture walls and ceiling, boxes,
//! a table, thin poles and 36h11 tags at known poses, ray cast through the
//! test video's fisheye camera on one core. Motion blur, sensor noise and
//! vignetting are added to the frames.
//!
//! ```text
//! synth_scene --scene room|thin|backoff --out DIR [--frames N] [--seed S]
//!     [--floor strong|weak] [--blur SCALE] [--size WxH]
//! ```
//!
//! `--size WxH` renders through the same lens at another sensor size: the
//! intrinsics scale by `W / 1280` and the image is centred, cropping or
//! padding rows (3840x2160 is the 1280x800 view at 3x, 120 rows cropped
//! top and bottom). Motion blur scales with it; the lens blur stays about
//! 1 px, so a larger size has finer detail rather than an upscaled image.
//!
//! Writes into DIR: `frames.raw` (8-bit grey, 1280x800 by default, concatenated, read
//! by `live_map_replay`), `gt_poses.json` (per frame: `position` of the
//! camera centre and `rotation` camera-to-world, the convention of
//! `live_map_replay`'s output, and the tags seen), `gt_depth/NNNNNN.f32`
//! (quarter-size z-depth for every sixth frame), `gt_mesh.ply` (ASCII, one
//! class per triangle) and `scene.json`.
//!
//! World: Z up, the floor is `z = 0`, metres. Camera: x right, y down, z
//! forward. Tags are 36h11 with corner 0 at the top-left of the pattern.

use std::f64::consts::{PI, TAU};
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;
use std::time::Instant;

use eidos_aruco::{ArucoDictionaryKind, dictionary};

type BoxError = Box<dyn std::error::Error>;
type V3 = [f64; 3];
type M3 = [[f64; 3]; 3];

/// The default image size, the test video's.
const WIDTH: usize = 1280;
const HEIGHT: usize = 800;
const FPS: f64 = 30.0;
const TAG_SIZE: f64 = 0.1651;
/// One cell of a 36h11 tag: 8 cells across, the black border included.
const CELL: f64 = TAG_SIZE / 8.0;
/// Half the printed patch: the tag plus a one-cell white quiet zone.
const TAG_HALF_PATCH: f64 = 5.0 * CELL;
/// Half the tag: the corners the detector reports.
const TAG_HALF: f64 = 4.0 * CELL;
/// Payload bit 1 is drawn white (the other choice would invert every tag).
const BIT_IS_WHITE: bool = true;
const CAM_HEIGHT: f64 = 1.45;
const DEPTH_EVERY: usize = 6;
const NOISE_SIGMA: f64 = 1.6;
/// Lens and sensor blur (`lens_blur`): without it the point-sampled tag
/// edges alias by about 0.3 px, which corner fitting reads as noise.
const VIGNETTE: f64 = 0.18;
const ROOM_X: f64 = 3.0;
const ROOM_Y: f64 = 2.5;
const ROOM_Z: f64 = 2.6;
/// Half-axes of the walking loop the camera follows.
const LOOP_X: f64 = 2.0;
const LOOP_Y: f64 = 1.6;
const LOOP_MEAN_R: f64 = 1.8;
/// Frames of the no-tag stretch (camera faces the blank north wall).
const TAGLESS: (usize, usize) = (900, 1150);
/// Sudden yaw pulses: (first frame, amplitude in rad, 10 frames wide).
const JERKS: [(usize, f64); 4] = [(380, 0.8), (1010, -0.8), (1450, 0.7), (1760, -0.8)];
/// A bounding sphere further than this from the optical axis cannot hit
/// any pixel of the fisheye image (its corners reach about 63 degrees).
const CULL_ANGLE: f64 = 80.0 * PI / 180.0;

// The test video's calibration (`camera` of lkvar/final_all.json).
const FX: f64 = 569.0674713953285;
const FY: f64 = 567.1136836794402;
const CX: f64 = 616.9465396654647;
const CY: f64 = 356.2161226312934;
const K: [f64; 4] = [
    -0.02105610594320786,
    0.040240635428589744,
    -0.012396719679895482,
    -0.0021877309609731,
];

const CLASS_FLOOR: u8 = 0;
const CLASS_WALL: u8 = 1;
const CLASS_BOX: u8 = 2;
const CLASS_POLE: u8 = 3;
const CLASS_TAG: u8 = 4;
const CLASS_NAMES: [&str; 5] = ["floor", "wall", "box", "pole", "tag"];
const BOX_TONE: [f64; 4] = [72.0, 112.0, 152.0, 192.0];
const LIGHT: V3 = [0.35, -0.45, 0.82];

// ---------------------------------------------------------------- vectors

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn mul(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}

fn unit(a: V3) -> V3 {
    mul(a, 1.0 / norm(a))
}

fn mat_vec(m: &M3, v: V3) -> V3 {
    [dot(m[0], v), dot(m[1], v), dot(m[2], v)]
}

/// `mᵀ v`.
fn mat_t_vec(m: &M3, v: V3) -> V3 {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2],
    ]
}

// ------------------------------------------------------------- randomness

fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mix(self.0)
    }

    fn uniform(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.uniform()
    }

    fn gauss(&mut self) -> f64 {
        let u1 = self.uniform().max(1e-12);
        let u2 = self.uniform();
        (-2.0 * u1.ln()).sqrt() * (TAU * u2).cos()
    }
}

/// Value noise on a lattice, in [-1, 1], smooth between lattice points.
fn lattice(x: i64, y: i64, seed: u64) -> f64 {
    let h = mix(seed
        ^ (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F));
    (h >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
}

fn value_noise(x: f64, y: f64, seed: u64) -> f64 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (ix, iy) = (xi as i64, yi as i64);
    let a = lattice(ix, iy, seed);
    let b = lattice(ix + 1, iy, seed);
    let c = lattice(ix, iy + 1, seed);
    let d = lattice(ix + 1, iy + 1, seed);
    let top = a + (b - a) * sx;
    let bottom = c + (d - c) * sx;
    top + (bottom - top) * sy
}

// ----------------------------------------------------------------- camera

/// The rendered image: its size and the fisheye intrinsics at that size.
#[derive(Clone, Copy)]
struct Camera {
    w: usize,
    h: usize,
    fx: f64,
    fy: f64,
    cx: f64,
    cy: f64,
    /// `w / WIDTH`: pixel lengths (motion blur, the flow grid) scale by it.
    scale: f64,
}

impl Camera {
    /// The test video's lens on a `w` x `h` sensor: intrinsics scaled by
    /// `w / WIDTH` (pixel centres map as `s (u + 0.5) - 0.5`) and the image
    /// centred vertically. `WIDTH` x `HEIGHT` gives the constants exactly.
    fn new(w: usize, h: usize) -> Self {
        let s = w as f64 / WIDTH as f64;
        let crop = (HEIGHT as f64 * s - h as f64) / 2.0;
        Self {
            w,
            h,
            fx: FX * s,
            fy: FY * s,
            cx: CX * s + (s - 1.0) / 2.0,
            cy: CY * s + (s - 1.0) / 2.0 - crop,
            scale: s,
        }
    }
}

/// Unit ray through pixel `(u, v)` (integer pixel centres), camera frame.
/// Inverts the equidistant fisheye model of `live_map_replay`'s calibration.
fn ray_dir(cam: &Camera, u: f64, v: f64) -> V3 {
    let xd = (u - cam.cx) / cam.fx;
    let yd = (v - cam.cy) / cam.fy;
    let rd = xd.hypot(yd);
    if rd < 1e-12 {
        return [0.0, 0.0, 1.0];
    }
    let mut theta = rd;
    for _ in 0..25 {
        let t2 = theta * theta;
        let f = theta
            * (1.0 + K[0] * t2 + K[1] * t2 * t2 + K[2] * t2 * t2 * t2 + K[3] * t2 * t2 * t2 * t2)
            - rd;
        let df = 1.0
            + 3.0 * K[0] * t2
            + 5.0 * K[1] * t2 * t2
            + 7.0 * K[2] * t2 * t2 * t2
            + 9.0 * K[3] * t2 * t2 * t2 * t2;
        theta -= f / df;
    }
    [theta.sin() * xd / rd, theta.sin() * yd / rd, theta.cos()]
}

/// Pixel of a camera-frame point (equidistant fisheye).
fn project(cam: &Camera, p: V3) -> (f64, f64) {
    let rho = p[0].hypot(p[1]);
    if rho < 1e-12 {
        return (cam.cx, cam.cy);
    }
    let theta = rho.atan2(p[2]);
    let t2 = theta * theta;
    let thd =
        theta * (1.0 + K[0] * t2 + K[1] * t2 * t2 + K[2] * t2 * t2 * t2 + K[3] * t2 * t2 * t2 * t2);
    (
        cam.cx + cam.fx * thd * p[0] / rho,
        cam.cy + cam.fy * thd * p[1] / rho,
    )
}

#[derive(Clone, Copy)]
struct Pose {
    c: V3,
    r: M3,
}

/// Camera at `c` looking along yaw/pitch (Z up), camera-to-world rotation.
fn look_rotation(yaw: f64, pitch: f64) -> M3 {
    let f = [
        yaw.cos() * pitch.cos(),
        yaw.sin() * pitch.cos(),
        pitch.sin(),
    ];
    let r = unit([f[1], -f[0], 0.0]);
    let d = cross(f, r);
    [[r[0], d[0], f[0]], [r[1], d[1], f[1]], [r[2], d[2], f[2]]]
}

// ------------------------------------------------------------------ scene

/// A bounded planar rectangle: floor, walls, ceiling and tag patches.
#[derive(Clone, Copy)]
struct Rect {
    c: V3,
    u: V3,
    v: V3,
    n: V3,
    hu: f64,
    hv: f64,
    class: u8,
    sub: u32,
}

#[derive(Clone, Copy)]
struct BoxP {
    lo: V3,
    hi: V3,
    sub: u32,
}

#[derive(Clone, Copy)]
struct PoleP {
    x: f64,
    y: f64,
    r: f64,
    z0: f64,
    z1: f64,
}

struct Tag {
    id: u32,
    /// Centre on the printed face (1 mm off the surface).
    center: V3,
    /// Axis pointing toward the viewer's side (out of the surface).
    normal: V3,
    /// Pattern axes: `ex` right, `ey` down; corner 0 is `-ex - ey`.
    ex: V3,
    ey: V3,
    /// 10x10 patch, `true` where white: quiet zone, border, payload.
    cells: [[bool; 10]; 10],
}

struct Scene {
    floor_strong: bool,
    /// The walls carry the strong noise texture of the floor (`--walls strong`).
    walls_strong: bool,
    /// A plain 1 m checker on the floor (black and white cells).
    floor_checker: bool,
    rects: Vec<Rect>,
    boxes: Vec<BoxP>,
    poles: Vec<PoleP>,
    tags: Vec<Tag>,
}

/// Primitive indices whose bounding spheres can reach the image.
struct Active {
    rects: Vec<usize>,
    boxes: Vec<usize>,
    poles: Vec<usize>,
}

/// 36h11 bit patterns from the Eidos dictionary (rotation 0 of each id).
fn tag_cells(id: u32) -> Result<[[bool; 10]; 10], BoxError> {
    let table = dictionary(ArucoDictionaryKind::AprilTag36h11).compact_lookup_table();
    let entry = table
        .entries
        .iter()
        .find(|e| e.id == id && e.rotation == 0)
        .ok_or("tag id not in 36h11")?;
    let mut cells = [[true; 10]; 10];
    for (j, row) in cells.iter_mut().enumerate() {
        for (i, cell) in row.iter_mut().enumerate() {
            if i == 0 || i == 9 || j == 0 || j == 9 {
                *cell = true;
                continue;
            }
            let (x, y) = (i - 1, j - 1);
            if x == 0 || x == 7 || y == 0 || y == 7 {
                *cell = false;
                continue;
            }
            let idx = (y - 1) * 6 + (x - 1);
            let bit = (entry.bytes[idx / 8] >> (7 - idx % 8)) & 1 == 1;
            *cell = if BIT_IS_WHITE { bit } else { !bit };
        }
    }
    Ok(cells)
}

/// Adds a tag with its outward normal `n` and the world direction `up`
/// that is the top of the printed pattern.
fn add_tag(scene: &mut Scene, id: u32, c: V3, n: V3, up: V3) -> Result<(), BoxError> {
    let normal = unit(n);
    let ey = mul(unit(up), -1.0);
    let ez = mul(normal, -1.0);
    let ex = cross(ey, ez);
    let center = add(c, mul(normal, 0.001));
    let index = scene.tags.len() as u32;
    scene.rects.push(Rect {
        c: center,
        u: ex,
        v: ey,
        n: normal,
        hu: TAG_HALF_PATCH,
        hv: TAG_HALF_PATCH,
        class: CLASS_TAG,
        sub: index,
    });
    scene.tags.push(Tag {
        id,
        center,
        normal,
        ex,
        ey,
        cells: tag_cells(id)?,
    });
    Ok(())
}

fn add_box(scene: &mut Scene, lo: V3, hi: V3) {
    scene.boxes.push(BoxP {
        lo,
        hi,
        sub: scene.boxes.len() as u32,
    });
}

/// The walking loop: a point on the ellipse at angle `phi`, with the wobble.
fn loop_point(phi: f64) -> V3 {
    let w = 1.0 + 0.06 * (3.0 * phi).sin();
    [LOOP_X * phi.cos() * w, LOOP_Y * phi.sin() * w, 0.0]
}

/// Walls, ceiling, boxes, the table, poles and tags of the scene.
fn build_scene(name: &str, floor_strong: bool, rng: &mut Rng) -> Result<Scene, BoxError> {
    let mut scene = Scene {
        floor_strong,
        walls_strong: false,
        floor_checker: false,
        rects: Vec::new(),
        boxes: Vec::new(),
        poles: Vec::new(),
        tags: Vec::new(),
    };
    // Floor (class 0), then walls and ceiling (class 1).
    scene.rects.push(Rect {
        c: [0.0, 0.0, 0.0],
        u: [1.0, 0.0, 0.0],
        v: [0.0, 1.0, 0.0],
        n: [0.0, 0.0, 1.0],
        hu: ROOM_X,
        hv: ROOM_Y,
        class: CLASS_FLOOR,
        sub: 0,
    });
    let walls = [
        (
            [-ROOM_X, 0.0, ROOM_Z / 2.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
            ROOM_Y,
            ROOM_Z / 2.0,
        ),
        (
            [ROOM_X, 0.0, ROOM_Z / 2.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [-1.0, 0.0, 0.0],
            ROOM_Y,
            ROOM_Z / 2.0,
        ),
        (
            [0.0, -ROOM_Y, ROOM_Z / 2.0],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 1.0, 0.0],
            ROOM_X,
            ROOM_Z / 2.0,
        ),
        (
            [0.0, ROOM_Y, ROOM_Z / 2.0],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, -1.0, 0.0],
            ROOM_X,
            ROOM_Z / 2.0,
        ),
    ];
    for (c, u, v, n, hu, hv) in walls {
        scene.rects.push(Rect {
            c,
            u,
            v,
            n,
            hu,
            hv,
            class: CLASS_WALL,
            sub: 0,
        });
    }
    scene.rects.push(Rect {
        c: [0.0, 0.0, ROOM_Z],
        u: [1.0, 0.0, 0.0],
        v: [0.0, 1.0, 0.0],
        n: [0.0, 0.0, -1.0],
        hu: ROOM_X,
        hv: ROOM_Y,
        class: CLASS_WALL,
        sub: 1,
    });

    if name == "backoff" || name == "turnaway" {
        // BACKOFF_TAGS=n puts n tags in a row on the wall (ids 7..), 0.22 m apart.
        let n: usize = std::env::var("BACKOFF_TAGS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1)
            .max(1);
        for k in 0..n {
            let y = (k as f64 - (n as f64 - 1.0) / 2.0) * 0.22;
            add_tag(
                &mut scene,
                7 + k as u32,
                [ROOM_X, y, CAM_HEIGHT],
                [-1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0],
            )?;
        }
        return Ok(scene);
    }

    // Boxes, and the table (top plus four legs) with its edge near the loop.
    add_box(&mut scene, [1.2, -1.6, 0.0], [1.8, -1.0, 0.45]);
    add_box(&mut scene, [-1.8, -0.6, 0.0], [-1.2, 0.0, 0.30]);
    add_box(&mut scene, [-0.4, 1.2, 0.0], [0.2, 1.8, 0.60]);
    add_box(&mut scene, [2.0, 1.0, 0.0], [2.5, 1.5, 0.35]);
    add_box(&mut scene, [-0.1, -0.35, 0.72], [1.1, 0.35, 0.76]);
    for (x, y) in [(-0.04, -0.29), (1.04, -0.29), (-0.04, 0.29), (1.04, 0.29)] {
        add_box(
            &mut scene,
            [x - 0.025, y - 0.025, 0.0],
            [x + 0.025, y + 0.025, 0.72],
        );
    }

    // Tags: 36h11 IDs 0..13 at known poses. The north wall stays blank for
    // the no-tag stretch.
    add_tag(
        &mut scene,
        0,
        [-ROOM_X, -1.2, 1.4],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
    )?;
    add_tag(
        &mut scene,
        1,
        [-ROOM_X, 0.6, 1.1],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
    )?;
    add_tag(
        &mut scene,
        2,
        [-ROOM_X, 1.6, 1.7],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
    )?;
    add_tag(
        &mut scene,
        3,
        [-ROOM_X, -0.3, 0.45],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
    )?;
    add_tag(
        &mut scene,
        4,
        [-1.8, -ROOM_Y, 1.3],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
    )?;
    add_tag(
        &mut scene,
        5,
        [-0.2, -ROOM_Y, 1.6],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
    )?;
    add_tag(
        &mut scene,
        6,
        [1.6, -ROOM_Y, 1.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
    )?;
    add_tag(
        &mut scene,
        7,
        [2.6, -ROOM_Y, 1.9],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
    )?;
    add_tag(
        &mut scene,
        8,
        [ROOM_X, -0.5, 1.2],
        [-1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
    )?;
    add_tag(
        &mut scene,
        9,
        [ROOM_X, 1.8, 1.5],
        [-1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
    )?;
    add_tag(
        &mut scene,
        10,
        [0.3, 0.0, 0.76],
        [0.0, 0.0, 1.0],
        [0.0, 1.0, 0.0],
    )?;
    add_tag(
        &mut scene,
        11,
        [1.5, -1.6, 0.22],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 1.0],
    )?;
    add_tag(
        &mut scene,
        12,
        [-1.2, -0.3, 0.15],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
    )?;
    add_tag(
        &mut scene,
        13,
        [-0.8, -1.2, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 1.0, 0.0],
    )?;

    // Poles, 1 to 3 cm across, placed beside the loop. The room scene has a
    // few at 0.8 to 1.5 m; the thin scene has many at 0.5 to 1.0 m.
    let (count, lo, hi, r_lo, r_hi) = if name == "thin" {
        (12, 0.5, 0.95, 0.005, 0.015)
    } else {
        (4, 0.8, 1.5, 0.007, 0.012)
    };
    for k in 0..count {
        let phi = TAU * (k as f64 + 0.13) / count as f64;
        let p = loop_point(phi);
        let radial = unit([p[0] / LOOP_X, p[1] / LOOP_Y, 0.0]);
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let offset = side * rng.range(lo, hi);
        let x = (p[0] + radial[0] * offset).clamp(-2.75, 2.75);
        let y = (p[1] + radial[1] * offset).clamp(-2.3, 2.3);
        scene.poles.push(PoleP {
            x,
            y,
            r: rng.range(r_lo, r_hi),
            z0: 0.0,
            z1: ROOM_Z,
        });
    }
    Ok(scene)
}

/// Bounding sphere (centre, radius) of each primitive.
fn rect_sphere(r: &Rect) -> (V3, f64) {
    (r.c, r.hu.hypot(r.hv))
}

fn box_sphere(b: &BoxP) -> (V3, f64) {
    (mul(add(b.lo, b.hi), 0.5), norm(sub(b.hi, b.lo)) / 2.0)
}

fn pole_sphere(p: &PoleP) -> (V3, f64) {
    let half = (p.z1 - p.z0) / 2.0;
    ([p.x, p.y, (p.z0 + p.z1) / 2.0], half.hypot(p.r))
}

/// Primitives whose bounding sphere can reach the image from `pose`.
fn cull(scene: &Scene, pose: &Pose) -> Active {
    let visible = |(center, radius): (V3, f64)| -> bool {
        let cc = mat_t_vec(&pose.r, sub(center, pose.c));
        let dist = norm(cc);
        if dist <= radius {
            return true;
        }
        if cc[2] < -radius {
            return false;
        }
        (cc[2] / dist).clamp(-1.0, 1.0).acos() - (radius / dist).asin() <= CULL_ANGLE
    };
    Active {
        rects: (0..scene.rects.len())
            .filter(|&i| visible(rect_sphere(&scene.rects[i])))
            .collect(),
        boxes: (0..scene.boxes.len())
            .filter(|&i| visible(box_sphere(&scene.boxes[i])))
            .collect(),
        poles: (0..scene.poles.len())
            .filter(|&i| visible(pole_sphere(&scene.poles[i])))
            .collect(),
    }
}

// ---------------------------------------------------------------- tracing

#[derive(Clone, Copy)]
struct Hit {
    t: f64,
    n: V3,
    class: u8,
    sub: u32,
    /// Position on a tag patch, metres from its centre along `ex` and `ey`.
    a: f64,
    b: f64,
}

/// Nearest surface along the ray `o + t d` (`d` a unit vector).
fn trace(scene: &Scene, act: &Active, o: V3, d: V3) -> Option<Hit> {
    let mut best: Option<Hit> = None;
    let mut tmax = f64::INFINITY;
    for &i in &act.rects {
        let r = &scene.rects[i];
        let den = dot(r.n, d);
        if den.abs() < 1e-12 {
            continue;
        }
        let t = dot(r.n, sub(r.c, o)) / den;
        if t <= 1e-6 || t >= tmax {
            continue;
        }
        let q = sub(add(o, mul(d, t)), r.c);
        let (a, b) = (dot(q, r.u), dot(q, r.v));
        if a.abs() > r.hu || b.abs() > r.hv {
            continue;
        }
        tmax = t;
        best = Some(Hit {
            t,
            n: r.n,
            class: r.class,
            sub: r.sub,
            a,
            b,
        });
    }
    for &i in &act.boxes {
        let bx = &scene.boxes[i];
        let mut t0 = f64::NEG_INFINITY;
        let mut t1 = f64::INFINITY;
        let mut axis = 0;
        let mut sign = 0.0;
        for k in 0..3 {
            let inv = 1.0 / d[k];
            let ta = (bx.lo[k] - o[k]) * inv;
            let tb = (bx.hi[k] - o[k]) * inv;
            let (near, far, s) = if ta <= tb {
                (ta, tb, -1.0)
            } else {
                (tb, ta, 1.0)
            };
            if near > t0 {
                t0 = near;
                axis = k;
                sign = s;
            }
            t1 = t1.min(far);
        }
        if t0 > t1 || t0 <= 1e-6 || t0 >= tmax {
            continue;
        }
        let mut n = [0.0; 3];
        n[axis] = sign;
        tmax = t0;
        best = Some(Hit {
            t: t0,
            n,
            class: CLASS_BOX,
            sub: bx.sub,
            a: 0.0,
            b: 0.0,
        });
    }
    for &i in &act.poles {
        let p = &scene.poles[i];
        let (ox, oy) = (o[0] - p.x, o[1] - p.y);
        let a = d[0] * d[0] + d[1] * d[1];
        if a < 1e-12 {
            continue;
        }
        let b = 2.0 * (ox * d[0] + oy * d[1]);
        let c = ox * ox + oy * oy - p.r * p.r;
        let disc = b * b - 4.0 * a * c;
        if disc < 0.0 {
            continue;
        }
        let t = (-b - disc.sqrt()) / (2.0 * a);
        if t <= 1e-6 || t >= tmax {
            continue;
        }
        let z = o[2] + d[2] * t;
        if z < p.z0 || z > p.z1 {
            continue;
        }
        let hx = ox + d[0] * t;
        let hy = oy + d[1] * t;
        tmax = t;
        best = Some(Hit {
            t,
            n: [hx / p.r, hy / p.r, 0.0],
            class: CLASS_POLE,
            sub: i as u32,
            a: 0.0,
            b: 0.0,
        });
    }
    best
}

/// Grey level of a hit, lit from a fixed direction.
fn radiance(scene: &Scene, hit: &Hit, o: V3, d: V3) -> f64 {
    let p = add(o, mul(d, hit.t));
    let facing = if dot(hit.n, d) > 0.0 {
        mul(hit.n, -1.0)
    } else {
        hit.n
    };
    let shade = 0.72 + 0.28 * dot(facing, unit(LIGHT)).max(0.0);
    let base = match hit.class {
        CLASS_FLOOR => {
            if scene.floor_checker {
                let cell = (p[0].floor() as i64 + p[1].floor() as i64).rem_euclid(2);
                if cell == 0 { 60.0 } else { 200.0 }
            } else if scene.floor_strong {
                128.0
                    + 70.0
                        * (0.6 * value_noise(p[0] * 33.0, p[1] * 33.0, 11)
                            + 0.4 * value_noise(p[0] * 120.0, p[1] * 120.0, 12))
            } else {
                140.0
                    + 7.0
                        * (0.6 * value_noise(p[0] * 100.0, p[1] * 100.0, 13)
                            + 0.4 * value_noise(p[0] * 300.0, p[1] * 300.0, 14))
            }
        }
        CLASS_WALL if scene.walls_strong => {
            128.0
                + 70.0
                    * (0.6 * value_noise(p[0] * 33.0 + p[1] * 33.0, p[2] * 33.0, 41)
                        + 0.4 * value_noise(p[0] * 120.0 + p[1] * 120.0, p[2] * 120.0, 42))
        }
        CLASS_WALL => 178.0 + 4.0 * value_noise(p[0] * 5.0 + p[1] * 5.0, p[2] * 5.0, 21),
        CLASS_BOX => {
            BOX_TONE[hit.sub as usize % 4]
                + 22.0 * value_noise(p[0] * 12.0 + p[1] * 12.0, p[2] * 12.0, 31)
        }
        CLASS_POLE => 118.0,
        _ => {
            let tag = &scene.tags[hit.sub as usize];
            let i = ((hit.a + TAG_HALF_PATCH) / CELL).floor().clamp(0.0, 9.0) as usize;
            let j = ((hit.b + TAG_HALF_PATCH) / CELL).floor().clamp(0.0, 9.0) as usize;
            if tag.cells[j][i] { 235.0 } else { 25.0 }
        }
    };
    base * shade
}

/// Radiance and the tag bit (`1 << tag`) of the first surface along a ray.
fn shade_pixel(scene: &Scene, act: &Active, o: V3, d: V3) -> (f64, u32) {
    match trace(scene, act, o, d) {
        Some(hit) => {
            let bits = if hit.class == CLASS_TAG {
                1u32 << hit.sub
            } else {
                0
            };
            (radiance(scene, &hit, o, d), bits)
        }
        None => (40.0, 0),
    }
}

// ------------------------------------------------------------- trajectory

/// Yaw pulse of the sudden jerks at frame `i`.
fn jerk_yaw(i: usize) -> f64 {
    JERKS
        .iter()
        .filter(|(s, _)| i >= *s && i < s + 10)
        .map(|(s, amp)| amp * (PI * (i - s) as f64 / 10.0 + 0.5 * PI / 10.0).sin())
        .sum()
}

/// Angle `a` moved toward `b` along the shorter arc by fraction `w`.
fn lerp_angle(a: f64, b: f64, w: f64) -> f64 {
    let mut diff = (b - a) % TAU;
    if diff > PI {
        diff -= TAU;
    } else if diff <= -PI {
        diff += TAU;
    }
    a + diff * w
}

/// 0 on the walking loop, 1 at the no-tag stop, blended over 40 frames.
fn tagless_ramp(i: usize) -> f64 {
    if i < TAGLESS.0 - 40 {
        0.0
    } else if i < TAGLESS.0 {
        (i - (TAGLESS.0 - 40)) as f64 / 40.0
    } else if i <= TAGLESS.1 {
        1.0
    } else if i < TAGLESS.1 + 40 {
        ((TAGLESS.1 + 40 - i) as f64) / 40.0
    } else {
        0.0
    }
}

/// The `backoff` scene: one tag on the east wall at x = ROOM_X, the camera
/// on the axis (y = 0, height CAM_HEIGHT) holds 0.5 s at 1.5 m, backs off to
/// 2.5 m at a constant 0.33 m/s, and holds 1 s more. Sampled at `fps`.
const BACKOFF_S: f64 = 4.5;
fn trajectory_backoff(n: usize, fps: f64) -> Vec<Pose> {
    (0..n)
        .map(|i| {
            let t = i as f64 / fps;
            let far: f64 = std::env::var("BACKOFF_FAR")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(2.5);
            // BACKOFF_START: the distance the camera starts at (default 1.5 m).
            let start: f64 = std::env::var("BACKOFF_START")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1.5);
            let d = start + (far - start) * ((t - 0.5) / 3.0).clamp(0.0, 1.0);
            let off: f64 = std::env::var("BACKOFF_Y")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.35);
            let c = [ROOM_X - d, off, CAM_HEIGHT];
            Pose {
                c,
                r: look_rotation(0.0, 0.0),
            }
        })
        .collect()
}

/// The `turnaway` scene's loop (seconds, camera x, camera y, yaw in degrees),
/// the tag on the east wall at x = ROOM_X: the camera backs from 1.5 m to
/// 4 m, turns away 110 degrees for about 2 s, turns back, does the same the
/// other way, and walks back. Ramps are smoothsteps of the stated length.
const TURN_S: f64 = 28.0;
const TURN_KEYS: [(f64, f64, f64, f64); 14] = [
    (0.0, 1.5, 0.35, 0.0),
    (2.0, 1.5, 0.35, 0.0),
    (6.0, -1.0, 0.35, 0.0),
    (8.0, -1.0, 0.35, 0.0),
    (9.0, -1.0, 0.35, 110.0),
    (11.0, -1.0, 0.35, 110.0),
    (12.0, -1.0, 0.35, 0.0),
    (16.0, -1.0, 0.35, 0.0),
    (17.0, -1.0, 0.35, -110.0),
    (19.0, -1.0, 0.35, -110.0),
    (20.0, -1.0, 0.35, 0.0),
    (23.0, -2.5, 0.35, 0.0),
    (25.0, -2.5, 0.35, 0.0),
    (28.0, 1.5, 0.35, 0.0),
];

/// Camera poses for the `turnaway` scene at `fps`, frames `0..n`.
fn trajectory_turnaway(n: usize, fps: f64) -> Vec<Pose> {
    (0..n)
        .map(|i| {
            let tau = (i as f64 / fps) % TURN_S;
            let k = TURN_KEYS
                .windows(2)
                .find(|w| tau <= w[1].0)
                .unwrap_or(&TURN_KEYS[TURN_KEYS.len() - 2..]);
            let (t0, t1) = (k[0].0, k[1].0);
            let u = ((tau - t0) / (t1 - t0)).clamp(0.0, 1.0);
            let w = u * u * (3.0 - 2.0 * u);
            let lerp = |a: f64, b: f64| a + (b - a) * w;
            let (x, y) = (lerp(k[0].1, k[1].1), lerp(k[0].2, k[1].2));
            let yaw = lerp(k[0].3, k[1].3).to_radians();
            Pose {
                c: [x, y, CAM_HEIGHT],
                r: look_rotation(yaw, 0.0),
            }
        })
        .collect()
}

/// Camera poses for frames `0..n`: the walking loop at about 0.9 m/s with
/// bob and sway, the head sweeping 35 degrees, jerks, and a stretch that
/// looks at the blank north wall.
fn trajectory(n: usize) -> Vec<Pose> {
    let mut phi = 0.4;
    let mut poses = Vec::with_capacity(n);
    for i in 0..n {
        let tau = i as f64 / FPS;
        let speed = 0.9 + 0.12 * (TAU * tau / 5.0).sin();
        let p = loop_point(phi);
        let q = loop_point(phi + 1e-4);
        let heading = (q[1] - p[1]).atan2(q[0] - p[0]);
        let sway = 0.012 * (TAU * 0.95 * tau).sin();
        let bob = CAM_HEIGHT + 0.02 * (TAU * 1.9 * tau).sin();
        let ramp = tagless_ramp(i);
        // In the no-tag stretch the camera stands at the north point of the
        // loop, facing the blank wall; it blends in and out of that point.
        let stop = loop_point(PI / 2.0);
        let c = [
            (1.0 - ramp) * (p[0] - heading.sin() * sway) + ramp * stop[0],
            (1.0 - ramp) * (p[1] + heading.cos() * sway) + ramp * stop[1],
            bob,
        ];
        let mut yaw = heading + 0.6 * (TAU * tau / 7.0).sin() + jerk_yaw(i);
        let pitch = -0.10 + 0.05 * (TAU * tau / 11.0).sin();
        if ramp > 0.0 {
            // Yaw from the camera towards the centre of the north wall.
            let target = (ROOM_Y - c[1]).atan2(0.0 - c[0]);
            yaw = lerp_angle(yaw, target, ramp);
        }
        poses.push(Pose {
            c,
            r: look_rotation(yaw, pitch),
        });
        phi += speed / LOOP_MEAN_R / FPS;
    }
    poses
}

/// Image motion of the scene (pixels per frame), averaged over a grid of
/// rays at 2 m: the length and direction of the motion blur.
fn image_flow(cam: &Camera, a: &Pose, b: &Pose) -> (f64, f64) {
    let (mut sx, mut sy, mut count) = (0.0, 0.0, 0.0);
    // The grid of the default size, scaled and centred like the image.
    let crop = (HEIGHT as f64 * cam.scale - cam.h as f64) / 2.0;
    for v in [100.0, 300.0, 500.0, 700.0] {
        for u in [160.0, 480.0, 800.0, 1120.0] {
            let (u, v) = (u * cam.scale, v * cam.scale - crop);
            let dc = ray_dir(cam, u, v);
            let x = add(a.c, mat_vec(&a.r, mul(dc, 2.0 / dc[2])));
            let pb = mat_t_vec(&b.r, sub(x, b.c));
            if pb[2] <= 0.1 {
                continue;
            }
            let (ub, vb) = project(cam, pb);
            sx += ub - u;
            sy += vb - v;
            count += 1.0;
        }
    }
    if count == 0.0 {
        (0.0, 0.0)
    } else {
        (sx / count, sy / count)
    }
}

/// Separable binomial blur `[1 4 6 4 1] / 16` along both axes (the lens PSF,
/// about 1 px sigma).
fn lens_blur(cam: &Camera, src: &[f32]) -> Vec<f32> {
    let (width, height) = (cam.w, cam.h);
    const KERNEL: [f32; 5] = [1.0 / 16.0, 4.0 / 16.0, 6.0 / 16.0, 4.0 / 16.0, 1.0 / 16.0];
    let mut tmp = vec![0.0f32; width * height];
    for y in 0..height {
        let row = &src[y * width..(y + 1) * width];
        for x in 0..width {
            let mut acc = 0.0f32;
            for (k, w) in KERNEL.iter().enumerate() {
                acc += w * row[(x + k).saturating_sub(2).min(width - 1)];
            }
            tmp[y * width + x] = acc;
        }
    }
    let mut out = vec![0.0f32; width * height];
    for y in 0..height {
        for x in 0..width {
            let mut acc = 0.0f32;
            for (k, w) in KERNEL.iter().enumerate() {
                let yy = (y + k).saturating_sub(2).min(height - 1);
                acc += w * tmp[yy * width + x];
            }
            out[y * width + x] = acc;
        }
    }
    out
}

/// Averages `src` along a line of `len` pixels centred on each pixel.
fn line_blur(cam: &Camera, src: &[f32], dir: (f64, f64), len: f64) -> Vec<f32> {
    let (width, height) = (cam.w, cam.h);
    let steps = (len.ceil() as usize).clamp(1, (60.0 * cam.scale) as usize);
    let (dx, dy) = dir;
    let sample = |x: f64, y: f64| -> f32 {
        let x = x.clamp(0.0, (width - 1) as f64);
        let y = y.clamp(0.0, (height - 1) as f64);
        let (x0, y0) = (x.floor() as usize, y.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(width - 1), (y0 + 1).min(height - 1));
        let (fx, fy) = ((x - x0 as f64) as f32, (y - y0 as f64) as f32);
        let top = src[y0 * width + x0] * (1.0 - fx) + src[y0 * width + x1] * fx;
        let bottom = src[y1 * width + x0] * (1.0 - fx) + src[y1 * width + x1] * fx;
        top * (1.0 - fy) + bottom * fy
    };
    let mut out = vec![0.0f32; width * height];
    for y in 0..height {
        for x in 0..width {
            let mut acc = 0.0f32;
            for k in 0..=steps {
                let s = len * (k as f64 / steps as f64 - 0.5);
                acc += sample(x as f64 + s * dx, y as f64 + s * dy);
            }
            out[y * width + x] = acc / (steps + 1) as f32;
        }
    }
    out
}

// ------------------------------------------------------------------- mesh

/// Ground-truth triangles with a class each.
fn mesh_triangles(scene: &Scene) -> Vec<([V3; 3], u8)> {
    let mut tris = Vec::new();
    let quad = |q: [V3; 4], class: u8, tris: &mut Vec<([V3; 3], u8)>| {
        tris.push(([q[0], q[1], q[2]], class));
        tris.push(([q[0], q[2], q[3]], class));
    };
    for r in &scene.rects {
        if r.class == CLASS_TAG {
            continue;
        }
        let corner = |sa: f64, sb: f64| add(add(r.c, mul(r.u, sa * r.hu)), mul(r.v, sb * r.hv));
        quad(
            [
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ],
            r.class,
            &mut tris,
        );
    }
    for bx in &scene.boxes {
        let (lo, hi) = (bx.lo, bx.hi);
        let p = |x: bool, y: bool, z: bool| {
            [
                if x { hi[0] } else { lo[0] },
                if y { hi[1] } else { lo[1] },
                if z { hi[2] } else { lo[2] },
            ]
        };
        quad(
            [
                p(false, false, false),
                p(false, true, false),
                p(false, true, true),
                p(false, false, true),
            ],
            CLASS_BOX,
            &mut tris,
        );
        quad(
            [
                p(true, false, false),
                p(true, true, false),
                p(true, true, true),
                p(true, false, true),
            ],
            CLASS_BOX,
            &mut tris,
        );
        quad(
            [
                p(false, false, false),
                p(true, false, false),
                p(true, false, true),
                p(false, false, true),
            ],
            CLASS_BOX,
            &mut tris,
        );
        quad(
            [
                p(false, true, false),
                p(true, true, false),
                p(true, true, true),
                p(false, true, true),
            ],
            CLASS_BOX,
            &mut tris,
        );
        quad(
            [
                p(false, false, false),
                p(true, false, false),
                p(true, true, false),
                p(false, true, false),
            ],
            CLASS_BOX,
            &mut tris,
        );
        quad(
            [
                p(false, false, true),
                p(true, false, true),
                p(true, true, true),
                p(false, true, true),
            ],
            CLASS_BOX,
            &mut tris,
        );
    }
    for pole in &scene.poles {
        let n = 16;
        for k in 0..n {
            let a0 = TAU * k as f64 / n as f64;
            let a1 = TAU * (k + 1) as f64 / n as f64;
            let at = |a: f64, z: f64| [pole.x + pole.r * a.cos(), pole.y + pole.r * a.sin(), z];
            quad(
                [
                    at(a0, pole.z0),
                    at(a1, pole.z0),
                    at(a1, pole.z1),
                    at(a0, pole.z1),
                ],
                CLASS_POLE,
                &mut tris,
            );
        }
    }
    for t in &scene.tags {
        let corner = |sa: f64, sb: f64| {
            add(
                add(t.center, mul(t.ex, sa * TAG_HALF)),
                mul(t.ey, sb * TAG_HALF),
            )
        };
        quad(
            [
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ],
            CLASS_TAG,
            &mut tris,
        );
    }
    tris
}

fn write_ply(path: &Path, tris: &[([V3; 3], u8)]) -> Result<(), BoxError> {
    let mut out = BufWriter::new(File::create(path)?);
    writeln!(
        out,
        "ply\nformat ascii 1.0\ncomment Eidos synthetic scene, Z up, metres"
    )?;
    writeln!(out, "element vertex {}", tris.len() * 3)?;
    writeln!(out, "property float x\nproperty float y\nproperty float z")?;
    writeln!(out, "element face {}", tris.len())?;
    writeln!(
        out,
        "property list uchar int vertex_indices\nproperty uchar class"
    )?;
    writeln!(out, "end_header")?;
    for (t, _) in tris {
        for v in t {
            writeln!(out, "{:.5} {:.5} {:.5}", v[0], v[1], v[2])?;
        }
    }
    for (k, (_, class)) in tris.iter().enumerate() {
        writeln!(out, "3 {} {} {} {}", 3 * k, 3 * k + 1, 3 * k + 2, class)?;
    }
    out.flush()?;
    Ok(())
}

// --------------------------------------------------------------- argument

struct Args {
    scene: String,
    out: String,
    frames: Option<usize>,
    seed: u64,
    floor: Option<bool>,
    blur: f64,
    noise: f64,
    fps: f64,
    checker: bool,
    walls_strong: bool,
    supersample: usize,
    size: (usize, usize),
}

fn parse() -> Result<Args, BoxError> {
    let mut it = std::env::args().skip(1);
    let mut args = Args {
        scene: String::new(),
        out: String::new(),
        frames: None,
        seed: 1,
        floor: None,
        blur: 0.5,
        noise: NOISE_SIGMA,
        fps: FPS,
        checker: false,
        walls_strong: false,
        supersample: 1,
        size: (WIDTH, HEIGHT),
    };
    while let Some(flag) = it.next() {
        let value = it.next().ok_or("flag value")?;
        match flag.as_str() {
            "--scene" => args.scene = value,
            "--out" => args.out = value,
            "--frames" => args.frames = Some(value.parse()?),
            "--seed" => args.seed = value.parse()?,
            "--blur" => args.blur = value.parse()?,
            "--noise" => args.noise = value.parse()?,
            "--fps" => args.fps = value.parse()?,
            "--checker" => args.checker = value == "1",
            "--supersample" => args.supersample = value.parse::<usize>()?.max(1),
            "--size" => {
                let (w, h) = value.split_once('x').ok_or("--size WxH")?;
                args.size = (w.parse()?, h.parse()?);
                if args.size.0 < 16 || args.size.1 < 16 {
                    return Err("--size: at least 16x16".into());
                }
            }
            "--walls" => {
                args.walls_strong = match value.as_str() {
                    "strong" => true,
                    "weak" => false,
                    other => return Err(format!("unknown walls {other}").into()),
                }
            }
            "--floor" => {
                args.floor = Some(match value.as_str() {
                    "strong" => true,
                    "weak" => false,
                    other => return Err(format!("unknown floor {other}").into()),
                })
            }
            other => return Err(format!("unknown flag {other}").into()),
        }
    }
    if !matches!(
        args.scene.as_str(),
        "room" | "thin" | "backoff" | "turnaway"
    ) {
        return Err("--scene room|thin|backoff|turnaway".into());
    }
    if args.out.is_empty() {
        return Err("--out DIR".into());
    }
    Ok(args)
}

// ------------------------------------------------------------------- main

fn main() -> Result<(), BoxError> {
    let args = parse()?;
    // The room has a strong-textured floor, the thin scene the weak one, so
    // the pair covers both floor variants.
    let floor_strong = args.floor.unwrap_or(matches!(
        args.scene.as_str(),
        "room" | "backoff" | "turnaway"
    ));
    let frames = args.frames.unwrap_or(match args.scene.as_str() {
        "room" => 2000,
        "backoff" => (BACKOFF_S * args.fps) as usize,
        "turnaway" => (TURN_S * args.fps) as usize,
        _ => 800,
    });
    let out = Path::new(&args.out);
    fs::create_dir_all(out.join("gt_depth"))?;

    let mut rng = Rng(args.seed ^ 0x5EED_0000);
    let mut scene = build_scene(&args.scene, floor_strong, &mut rng)?;
    scene.floor_checker = args.checker;
    scene.walls_strong = args.walls_strong;
    let poses = if args.scene == "backoff" {
        trajectory_backoff(frames, args.fps)
    } else if args.scene == "turnaway" {
        trajectory_turnaway(frames, args.fps)
    } else {
        trajectory(frames)
    };
    // `--supersample N` traces N x N rays per pixel on a regular grid over
    // the pixel's square and averages them (area sampling); 1 is the one ray
    // through the pixel centre, whose tag edges alias by up to half a pixel.
    let ss = args.supersample;
    let cam = Camera::new(args.size.0, args.size.1);
    let (width, height) = (cam.w, cam.h);
    let (quarter_w, quarter_h) = (width / 4, height / 4);
    let mut rays = Vec::with_capacity(width * height * ss * ss);
    for y in 0..height {
        for x in 0..width {
            for j in 0..ss {
                for i in 0..ss {
                    let du = (i as f64 + 0.5) / ss as f64 - 0.5;
                    let dv = (j as f64 + 0.5) / ss as f64 - 0.5;
                    rays.push(ray_dir(&cam, x as f64 + du, y as f64 + dv));
                }
            }
        }
    }

    let mut frames_file = BufWriter::new(File::create(out.join("frames.raw"))?);
    let mut gt_frames = Vec::with_capacity(frames);
    let mut seen_per_frame = Vec::with_capacity(frames);
    let started = Instant::now();
    for (i, pose) in poses.iter().enumerate() {
        let act = cull(&scene, pose);
        let mut image = vec![0.0f32; width * height];
        let mut bits = 0u32;
        for (idx, pixel_rays) in rays.chunks_exact(ss * ss).enumerate() {
            let mut sum = 0.0f64;
            for dc in pixel_rays {
                let dw = mat_vec(&pose.r, *dc);
                let (value, seen) = shade_pixel(&scene, &act, pose.c, dw);
                sum += value;
                bits |= seen;
            }
            image[idx] = (sum / (ss * ss) as f64) as f32;
        }
        let mut seen = Vec::new();
        for (t, tag) in scene.tags.iter().enumerate() {
            if bits & (1 << t) != 0 {
                seen.push(tag.id);
            }
        }
        seen_per_frame.push(seen.len());

        // Motion blur over the frame's exposure.
        let next = if i + 1 < poses.len() {
            i + 1
        } else {
            i.saturating_sub(1)
        };
        let (fx, fy) = image_flow(&cam, pose, &poses[next]);
        let length = 0.5 * args.blur * fx.hypot(fy);
        let image = if length >= 0.75 {
            let len = length.min(40.0 * cam.scale);
            line_blur(&cam, &image, (fx / fx.hypot(fy), fy / fx.hypot(fy)), len)
        } else {
            image
        };

        // Lens blur, vignetting, sensor noise and quantisation.
        let image = lens_blur(&cam, &image);
        let mut rng =
            Rng(args.seed.wrapping_mul(0x1_0000_0001) ^ (i as u64).wrapping_mul(0x9E37_79B9));
        let rmax2 = (width as f64 / 2.0).powi(2) + (height as f64 / 2.0).powi(2);
        let (mid_x, mid_y) = ((width as f64 - 1.0) / 2.0, (height as f64 - 1.0) / 2.0);
        let mut bytes = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                let r2 = ((x as f64 - mid_x).powi(2) + (y as f64 - mid_y).powi(2)) / rmax2;
                let v =
                    image[y * width + x] as f64 * (1.0 - VIGNETTE * r2) + args.noise * rng.gauss();
                bytes.push(v.round().clamp(0.0, 255.0) as u8);
            }
        }
        frames_file.write_all(&bytes)?;

        if i % DEPTH_EVERY == 0 {
            let mut depth = Vec::with_capacity(quarter_w * quarter_h * 4);
            for qy in 0..quarter_h {
                for qx in 0..quarter_w {
                    let dc = ray_dir(&cam, 4.0 * qx as f64 + 1.5, 4.0 * qy as f64 + 1.5);
                    let dw = mat_vec(&pose.r, dc);
                    let z = trace(&scene, &act, pose.c, dw).map_or(0.0, |h| h.t * dc[2]);
                    depth.extend_from_slice(&(z as f32).to_le_bytes());
                }
            }
            fs::write(out.join(format!("gt_depth/{i:06}.f32")), depth)?;
        }

        let rot = pose.r;
        gt_frames.push(serde_json::json!({
            "frame": i,
            "position": pose.c,
            "rotation": rot,
            "tags_seen": seen,
        }));
        if i % 100 == 0 {
            eprintln!(
                "frame {i}/{frames} ({:.1}s, blur {length:.1}px)",
                started.elapsed().as_secs_f64()
            );
        }
    }
    frames_file.flush()?;

    let tris = mesh_triangles(&scene);
    write_ply(&out.join("gt_mesh.ply"), &tris)?;

    fs::write(
        out.join("gt_poses.json"),
        serde_json::to_string(&serde_json::json!({
            "scene": args.scene,
            "fps": args.fps,
            "frames": frames,
            "width": width,
            "height": height,
            "frame_convention": "position: camera centre, world; rotation: camera-to-world (X_world = R X_cam + t), camera x right y down z forward; world Z up",
            "poses": gt_frames,
        }))?,
    )?;

    // Stats for the scene description.
    let tagless: Vec<usize> = seen_per_frame
        .iter()
        .enumerate()
        .filter(|(_, n)| **n == 0)
        .map(|(i, _)| i)
        .collect();
    let mut longest = 0;
    let mut run = 0;
    for n in &seen_per_frame {
        run = if *n == 0 { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    let in_stretch: usize = seen_per_frame
        .get(TAGLESS.0..=TAGLESS.1.min(frames.saturating_sub(1)))
        .map_or(0, |s| s.iter().sum());

    let tag_json: Vec<_> = scene
        .tags
        .iter()
        .map(|t| {
            let corner = |sa: f64, sb: f64| add(add(t.center, mul(t.ex, sa * TAG_HALF)), mul(t.ey, sb * TAG_HALF));
            serde_json::json!({
                "id": t.id,
                "centre": t.center,
                "normal": t.normal,
                "corners": [corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0)],
            })
        })
        .collect();
    let floor = if floor_strong { "strong" } else { "weak" };
    let scene_json = serde_json::json!({
        "name": args.scene,
        "floor_variant": floor,
        "description": if args.scene == "room" {
            format!("Room 6 x 5 x 2.6 m: {floor} floor texture, low-texture walls and ceiling, four boxes, a table, four thin poles, 14 tags on walls, boxes, table and floor, with a no-tag stretch, a loop revisit and four yaw jerks.")
        } else {
            format!("Same room with a {floor} floor, twelve 1-3 cm poles 0.5-1.0 m from the walking path and the table edge within 1 m of the loop; shorter trajectory.")
        },
        "seed": args.seed,
        "frames": frames,
        "fps": args.fps,
        "image": {
            "width": width,
            "height": height,
            "format": "8-bit grey, frames.raw holds the frames back to back, row-major (as live_map_replay reads them)",
            "floor_texture": if floor_strong { "strong" } else { "weak" },
            "noise_sigma_levels": NOISE_SIGMA,
            "lens_blur": "binomial [1 4 6 4 1]/16 along both axes, before noise",
            "supersample": format!("{0}x{0} rays per pixel averaged (1 = one ray through the pixel centre)", args.supersample),
            "vignetting": VIGNETTE,
            "motion_blur": format!("line integral along the mean image flow of each frame, length {:.2} of the inter-frame motion (0 = off)", args.blur * 0.5),
        },
        "camera": {
            "model": "equidistant fisheye, as live_map_replay's calibration (--lens fisheye)",
            "fx": cam.fx, "fy": cam.fy, "cx": cam.cx, "cy": cam.cy, "k": K,
            "pixel_centres": "integer coordinates",
        },
        "depth": {
            "files": "gt_depth/NNNNNN.f32, every 6th frame (frame % 6 == 0)",
            "format": format!("little-endian f32, {quarter_w} x {quarter_h} row-major, z-depth in metres along the optical axis, 0 where no surface"),
            "intrinsics": {"fx": cam.fx / 4.0, "fy": cam.fy / 4.0, "cx": (cam.cx - 1.5) / 4.0, "cy": (cam.cy - 1.5) / 4.0, "k": K},
            "pixel_mapping": "quarter pixel (i, j) is the full-resolution pixel centre (4i + 1.5, 4j + 1.5)",
        },
        "mesh": {
            "file": "gt_mesh.ply",
            "format": "ASCII PLY, triangles, face property `class`",
            "classes": CLASS_NAMES,
            "triangles": tris.len(),
        },
        "world": {"up": "Z", "floor": "z = 0", "room": {"x": [-ROOM_X, ROOM_X], "y": [-ROOM_Y, ROOM_Y], "ceiling": ROOM_Z}},
        "tags": {"family": "36h11", "size_m": TAG_SIZE, "corner_order": "corner 0 top-left of the pattern, then top-right, bottom-right, bottom-left (as the detector)", "list": tag_json},
        "boxes": scene.boxes.iter().map(|b| serde_json::json!({"lo": b.lo, "hi": b.hi})).collect::<Vec<_>>(),
        "poles": scene.poles.iter().map(|p| serde_json::json!({"x": p.x, "y": p.y, "radius": p.r, "z": [p.z0, p.z1]})).collect::<Vec<_>>(),
        "table": {"top": [[-0.1, -0.35, 0.72], [1.1, 0.35, 0.76]], "legs": 4},
        "trajectory": {
            "loop": {"centre": [0.0, 0.0], "half_axes": [LOOP_X, LOOP_Y], "speed_mps": "0.9 +- 0.12"},
            "camera_height": CAM_HEIGHT,
            "jerks": JERKS.iter().map(|(s, a)| serde_json::json!({"start": s, "frames": 10, "amplitude_rad": a})).collect::<Vec<_>>(),
            "no_tag_stretch": TAGLESS,
            "frames_without_tags": tagless.len(),
            "longest_tagless_run": longest,
            "tags_seen_in_stretch_total": in_stretch,
        },
    });
    fs::write(
        out.join("scene.json"),
        serde_json::to_string_pretty(&scene_json)?,
    )?;
    eprintln!(
        "wrote {} frames to {} in {:.1}s; {} frames with no tag (longest run {longest}); {} triangles",
        frames,
        args.out,
        started.elapsed().as_secs_f64(),
        tagless.len(),
        tris.len()
    );
    Ok(())
}
