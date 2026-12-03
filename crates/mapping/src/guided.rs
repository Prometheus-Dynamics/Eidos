//! Map-guided tracking of mature tracks (tracks whose map point exists).
//!
//! A mature track keeps a reference patch: the grey samples around its pixel
//! at the frame it matured (levels 0 and 1), and the point's displacement per
//! reference pixel on the plane facing that camera. Each frame the point is
//! projected at the predicted pose, the reference is warped by the affine map
//! from reference pixels to current pixels (the projection's Jacobian times
//! that displacement), and the warped template is aligned to the current
//! frame by inverse-compositional translation steps on an 8x8 window, level 1
//! then level 0,
//! starting at the projection. The reference never follows the track frame
//! to frame, so it does not drift; it is taken again only when the warp has
//! grown too far from a similarity of scale one.

use eidos_calibration::{
    CameraCalibration, PixelCoordinate, Point3, Se3Transform, project_camera_point_with_jacobian,
};
use eidos_frame::BorrowedLuma;

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
#[cfg(all(feature = "x86", target_arch = "x86_64"))]
mod x86;

/// The aligned window's side (8x8, centred between pixels: offsets
/// -3.5..=3.5), and the template's, one sample wider on each side for its
/// central-difference gradients.
const SIDE: usize = 8;
const TSIDE: usize = SIDE + 2;
/// Offset of the window's first sample from its centre.
const LO: f32 = -(SIDE as f32 - 1.0) / 2.0;
/// The stored reference's half side: offsets `-REF_HALF..=REF_HALF + 1`
/// around the rounded reference pixel, so every warped template sample with
/// offsets up to `REF_HALF` has its four bilinear taps.
const REF_HALF: i32 = 9;
const REF_SIDE: usize = 2 * REF_HALF as usize + 2;
/// A warp whose scale (square root of its determinant) leaves this range, or
/// whose shape departs from a similarity by more than `REF_SHEAR`, asks for a
/// new reference.
const REF_SCALE: (f32, f32) = (0.8, 1.25);
const REF_SHEAR: f32 = 0.25;

/// One level's reference samples and the reference pixel's position on that
/// grid.
#[derive(Clone)]
struct RefLevel {
    px: [u8; REF_SIDE * REF_SIDE],
    x: f32,
    y: f32,
}

/// A mature track's reference.
#[derive(Clone)]
pub(crate) struct RefPatch {
    levels: [RefLevel; 2],
    /// Map-frame displacement of the point per reference pixel along u and v
    /// (on the plane through the point facing the reference camera).
    du: [f64; 3],
    dv: [f64; 3],
    /// The last warp was far from the reference's shape: take it again.
    pub(crate) stale: bool,
}

impl RefPatch {
    /// A zero patch: storage for a later `sample`, never used as a reference.
    pub(crate) fn blank() -> Self {
        let level = RefLevel {
            px: [0; REF_SIDE * REF_SIDE],
            x: 0.0,
            y: 0.0,
        };
        Self {
            levels: [level.clone(), level],
            du: [0.0; 3],
            dv: [0.0; 3],
            stale: true,
        }
    }
}

/// Level-1 coordinates of a level-0 position (2x2 box pyramid: level-1
/// pixel `i` is the centre of level-0 pixels `2i` and `2i + 1`).
fn to_level1(x: f32) -> f32 {
    (x - 0.5) * 0.5
}

fn from_level1(x: f32) -> f32 {
    2.0 * x + 0.5
}

fn rotate(m: &[[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

fn camera_point(camera_from_map: &Se3Transform, p: Point3) -> Point3 {
    let m = camera_from_map.rotation.m;
    let t = camera_from_map.translation;
    let r = rotate(&m, [p.x, p.y, p.z]);
    Point3 {
        x: r[0] + t.x,
        y: r[1] + t.y,
        z: r[2] + t.z,
    }
}

impl RefLevel {
    fn sample(img: BorrowedLuma<'_>, x: f32, y: f32) -> Option<Self> {
        let (cx, cy) = (x.round() as i32, y.round() as i32);
        let (ox, oy) = (cx - REF_HALF, cy - REF_HALF);
        if ox < 0
            || oy < 0
            || ox as usize + REF_SIDE > img.width()
            || oy as usize + REF_SIDE > img.height()
        {
            return None;
        }
        let mut px = [0u8; REF_SIDE * REF_SIDE];
        let (data, stride) = (img.data(), img.stride());
        for j in 0..REF_SIDE {
            let row = &data[(oy as usize + j) * stride + ox as usize..][..REF_SIDE];
            px[j * REF_SIDE..][..REF_SIDE].copy_from_slice(row);
        }
        Some(Self {
            px,
            x: x - ox as f32,
            y: y - oy as f32,
        })
    }

    /// Bilinear sample at grid position (`x`, `y`); `None` outside the grid.
    #[inline]
    fn at(&self, x: f32, y: f32) -> Option<f32> {
        if !(x >= 0.0 && y >= 0.0 && x < (REF_SIDE - 1) as f32 && y < (REF_SIDE - 1) as f32) {
            return None;
        }
        let (x0, y0) = (x as usize, y as usize);
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let i = y0 * REF_SIDE + x0;
        let p = &self.px;
        let (a, b) = (f32::from(p[i]), f32::from(p[i + 1]));
        let (c, d) = (f32::from(p[i + REF_SIDE]), f32::from(p[i + REF_SIDE + 1]));
        Some((a + (b - a) * fx) * (1.0 - fy) + (c + (d - c) * fx) * fy)
    }
}

impl RefPatch {
    /// The reference of a track at level-0 pixel `px` in the frame with
    /// levels `l0` and `l1`, seen by the camera `camera_from_map`; `None` when
    /// the patch leaves the image or the point is not in front.
    pub(crate) fn sample(
        l0: BorrowedLuma<'_>,
        l1: BorrowedLuma<'_>,
        px: PixelCoordinate,
        point: Point3,
        camera_from_map: &Se3Transform,
        calibration: &CameraCalibration,
    ) -> Option<Self> {
        let (x, y) = (px.u as f32, px.v as f32);
        let levels = [
            RefLevel::sample(l0, x, y)?,
            RefLevel::sample(l1, to_level1(x), to_level1(y))?,
        ];
        let pc = camera_point(camera_from_map, point);
        let (_, j) = project_camera_point_with_jacobian(pc, calibration)?;
        // Pixels per metre on the plane z = const, inverted: metres per pixel.
        let (a, b, c, d) = (j[0][0], j[0][1], j[1][0], j[1][1]);
        let det = a * d - b * c;
        if det.abs() < 1e-12 {
            return None;
        }
        let (ia, ib, ic, id) = (d / det, -b / det, -c / det, a / det);
        // Camera-frame displacement per pixel, rotated into the map frame
        // (the camera's rotation transposed).
        let r = camera_from_map.rotation.m;
        let back = |v: [f64; 3]| {
            [
                r[0][0] * v[0] + r[1][0] * v[1] + r[2][0] * v[2],
                r[0][1] * v[0] + r[1][1] * v[1] + r[2][1] * v[2],
                r[0][2] * v[0] + r[1][2] * v[1] + r[2][2] * v[2],
            ]
        };
        Some(Self {
            levels,
            du: back([ia, ic, 0.0]),
            dv: back([ib, id, 0.0]),
            stale: false,
        })
    }
}

/// Where a mature track's point projects at a camera pose, and the affine
/// map from reference pixels to current pixels there.
#[derive(Clone, Copy)]
pub(crate) struct Projected {
    pub(crate) x: f32,
    pub(crate) y: f32,
    /// Row-major 2x2: current pixel offset per reference pixel offset.
    warp: [f32; 4],
}

/// The projection of `point` at `camera_from_map` with `patch`'s warp, or
/// `None` behind the camera.
pub(crate) fn project(
    patch: &RefPatch,
    point: Point3,
    camera_from_map: &Se3Transform,
    calibration: &CameraCalibration,
) -> Option<Projected> {
    let pc = camera_point(camera_from_map, point);
    let (q, j) = project_camera_point_with_jacobian(pc, calibration)?;
    if !(q.u.is_finite() && q.v.is_finite()) {
        return None;
    }
    let r = camera_from_map.rotation.m;
    let du = rotate(&r, patch.du);
    let dv = rotate(&r, patch.dv);
    let row = |k: usize, v: &[f64; 3]| (j[k][0] * v[0] + j[k][1] * v[1] + j[k][2] * v[2]) as f32;
    Some(Projected {
        x: q.u as f32,
        y: q.v as f32,
        warp: [row(0, &du), row(0, &dv), row(1, &du), row(1, &dv)],
    })
}

/// A template: the warped reference on the aligned window, zero mean, with
/// its gradients and the inverse of their 2x2 Hessian.
struct Template {
    value: [f32; SIDE * SIDE],
    gx: [f32; SIDE * SIDE],
    gy: [f32; SIDE * SIDE],
    hinv: [f32; 4],
    norm: f32,
}

impl Template {
    /// The reference level warped by `inverse` (reference offsets per
    /// current offset) on the current level's grid.
    fn build(level: &RefLevel, inverse: [f32; 4]) -> Option<Self> {
        let mut t = [0.0f32; TSIDE * TSIDE];
        sample_rows(level, inverse, &mut t)?;
        Self::from_samples(&t)
    }

    /// The template of the warped samples `t` (`TSIDE` rows of `TSIDE`).
    fn from_samples(t: &[f32; TSIDE * TSIDE]) -> Option<Self> {
        let mut value = [0.0f32; SIDE * SIDE];
        let mut gx = [0.0f32; SIDE * SIDE];
        let mut gy = [0.0f32; SIDE * SIDE];
        let (hxx, hxy, hyy, norm) = from_samples_kernels(t, &mut value, &mut gx, &mut gy);
        let det = hxx * hyy - hxy * hxy;
        // A window without two strong gradient directions cannot fix a
        // translation (the smaller eigenvalue's floor, per pixel).
        let trace = hxx + hyy;
        let min_eig = 0.5 * (trace - ((hxx - hyy).powi(2) + 4.0 * hxy * hxy).sqrt());
        if det.is_nan() || det <= 0.0 || min_eig < MIN_EIG * (SIDE * SIDE) as f32 {
            return None;
        }
        Some(Self {
            value,
            gx,
            gy,
            hinv: [hyy / det, -hxy / det, -hxy / det, hxx / det],
            norm,
        })
    }
}

/// Computes `value` (zero-mean), `gx`, `gy`, and `(hxx, hxy, hyy, norm)` from
/// the `TSIDE x TSIDE` warped template samples, accumulating down columns so
/// scalar and SIMD backends match bit for bit.
#[inline]
fn from_samples_kernels(
    t: &[f32; TSIDE * TSIDE],
    value: &mut [f32; SIDE * SIDE],
    gx: &mut [f32; SIDE * SIDE],
    gy: &mut [f32; SIDE * SIDE],
) -> (f32, f32, f32, f32) {
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if x86::available() {
        return x86::from_samples(t, value, gx, gy);
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    return neon::from_samples(t, value, gx, gy);
    #[allow(unreachable_code)]
    from_samples_scalar(t, value, gx, gy)
}

/// [`from_samples_kernels`] sample by sample (column lane sums).
fn from_samples_scalar(
    t: &[f32; TSIDE * TSIDE],
    value: &mut [f32; SIDE * SIDE],
    gx: &mut [f32; SIDE * SIDE],
    gy: &mut [f32; SIDE * SIDE],
) -> (f32, f32, f32, f32) {
    let mut sum = [0.0f32; SIDE];
    let (mut hxx, mut hxy, mut hyy) = ([0.0f32; SIDE], [0.0f32; SIDE], [0.0f32; SIDE]);
    for j in 0..SIDE {
        for i in 0..SIDE {
            let k = (j + 1) * TSIDE + i + 1;
            let o = j * SIDE + i;
            let x = 0.5 * (t[k + 1] - t[k - 1]);
            let y = 0.5 * (t[k + TSIDE] - t[k - TSIDE]);
            let v = t[k];
            value[o] = v;
            sum[i] += v;
            gx[o] = x;
            gy[o] = y;
            hxx[i] += x * x;
            hxy[i] += x * y;
            hyy[i] += y * y;
        }
    }
    let mean = sum.iter().sum::<f32>() / (SIDE * SIDE) as f32;
    let mut norm = [0.0f32; SIDE];
    for j in 0..SIDE {
        for i in 0..SIDE {
            let o = j * SIDE + i;
            let v = value[o] - mean;
            value[o] = v;
            norm[i] += v * v;
        }
    }
    (
        hxx.iter().sum(),
        hxy.iter().sum(),
        hyy.iter().sum(),
        norm.iter().sum(),
    )
}

/// The reference level's samples at the template's positions, warped by
/// `inverse`, into `t`; `None` where a sample leaves the grid.
fn sample_rows(level: &RefLevel, inverse: [f32; 4], t: &mut [f32; TSIDE * TSIDE]) -> Option<()> {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if rvv::available() {
        return sample_rows_rvv(level, inverse, t);
    }
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if x86::available() {
        return sample_rows_x86(level, inverse, t);
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    return sample_rows_neon(level, inverse, t);
    #[allow(unreachable_code)]
    sample_rows_scalar(level, inverse, t)
}

/// [`sample_rows`] sample by sample.
fn sample_rows_scalar(
    level: &RefLevel,
    inverse: [f32; 4],
    t: &mut [f32; TSIDE * TSIDE],
) -> Option<()> {
    for j in 0..TSIDE {
        let dy = j as f32 + LO - 1.0;
        for i in 0..TSIDE {
            let dx = i as f32 + LO - 1.0;
            let sx = level.x + inverse[0] * dx + inverse[1] * dy;
            let sy = level.y + inverse[2] * dx + inverse[3] * dy;
            t[j * TSIDE + i] = level.at(sx, sy)?;
        }
    }
    Some(())
}

/// [`sample_rows`] a row at a time in RVV lanes: each lane
/// takes the scalar position and [`RefLevel::at`]'s operations in their
/// order; `None` where a sample leaves the grid.
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
fn sample_rows_rvv(
    level: &RefLevel,
    inverse: [f32; 4],
    t: &mut [f32; TSIDE * TSIDE],
) -> Option<()> {
    let dx: [f32; TSIDE] = core::array::from_fn(|i| i as f32 + LO - 1.0);
    for (j, row) in t.as_chunks_mut::<TSIDE>().0.iter_mut().enumerate() {
        let dy = j as f32 + LO - 1.0;
        let (b, d) = (inverse[1] * dy, inverse[3] * dy);
        if !rvv::template_row(
            &level.px, &dx, level.x, inverse[0], b, level.y, inverse[2], d, row,
        ) {
            return None;
        }
    }
    Some(())
}

/// [`sample_rows`] a row at a time in NEON lanes (see `neon::sample_rows`).
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
fn sample_rows_neon(
    level: &RefLevel,
    inverse: [f32; 4],
    t: &mut [f32; TSIDE * TSIDE],
) -> Option<()> {
    neon::sample_rows(&level.px, level.x, level.y, inverse, t).then_some(())
}

/// [`sample_rows`] in AVX2 lanes (see `x86::sample_rows`).
#[cfg(all(feature = "x86", target_arch = "x86_64"))]
fn sample_rows_x86(
    level: &RefLevel,
    inverse: [f32; 4],
    t: &mut [f32; TSIDE * TSIDE],
) -> Option<()> {
    x86::sample_rows(&level.px, level.x, level.y, inverse, t).then_some(())
}

/// The smallest gradient eigenvalue per window pixel (grey levels squared)
/// a template needs.
const MIN_EIG: f32 = 4.0;

/// Top-left byte offset and bilinear weights of the `SIDE x SIDE` window of
/// `img` centred at (`x`, `y`); `None` when a tap leaves the image.
#[inline]
fn window_origin(img: &BorrowedLuma<'_>, x: f32, y: f32) -> Option<(usize, [f32; 4])> {
    let (left, top) = (x + LO, y + LO);
    if !(left >= 0.0 && top >= 0.0)
        || left + SIDE as f32 >= img.width() as f32
        || top + SIDE as f32 >= img.height() as f32
    {
        return None;
    }
    let (x0, y0) = (left as usize, top as usize);
    let (fx, fy) = (left - x0 as f32, top - y0 as f32);
    let w = [
        (1.0 - fx) * (1.0 - fy),
        fx * (1.0 - fy),
        (1.0 - fx) * fy,
        fx * fy,
    ];
    Some((y0 * img.stride() + x0, w))
}

/// The window's bilinear rows from `top` (rows `stride` apart) with weights
/// `w` (`w00, w01, w10, w11`) into `out`, and each column's sum into `sums`.
#[cfg_attr(
    any(
        all(feature = "x86", target_arch = "x86_64"),
        all(feature = "neon", target_arch = "aarch64")
    ),
    allow(dead_code)
)]
#[inline]
fn window_rows(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
    out: &mut [f32; SIDE * SIDE],
    sums: &mut [f32; SIDE],
) {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if rvv::available() {
        return rvv::window_rows(data, top, stride, w, out, sums);
    }
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if x86::available() {
        return x86::window_rows(data, top, stride, w, out, sums);
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    return neon::window_rows(data, top, stride, w, out, sums);
    #[allow(unreachable_code)]
    window_rows_scalar(data, top, stride, w, out, sums);
}

/// [`window_rows`] sample by sample.
fn window_rows_scalar(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
    out: &mut [f32; SIDE * SIDE],
    sums: &mut [f32; SIDE],
) {
    let [w00, w01, w10, w11] = w;
    for (j, row) in out.as_chunks_mut::<SIDE>().0.iter_mut().enumerate() {
        let r0 = &data[top + j * stride..][..SIDE + 1];
        let r1 = &data[top + (j + 1) * stride..][..SIDE + 1];
        for i in 0..SIDE {
            let v = w00 * f32::from(r0[i])
                + w01 * f32::from(r0[i + 1])
                + w10 * f32::from(r1[i])
                + w11 * f32::from(r1[i + 1]);
            row[i] = v;
            sums[i] += v;
        }
    }
}

/// An alignment step's lane sums of `gx e` and `gy e` (`e = w - value`),
/// one lane per window column, into `bx` and `by`.
#[cfg_attr(
    any(
        all(feature = "x86", target_arch = "x86_64"),
        all(feature = "neon", target_arch = "aarch64")
    ),
    allow(dead_code)
)]
#[inline]
fn step_sums(w: &[f32; SIDE * SIDE], t: &Template, bx: &mut [f32; SIDE], by: &mut [f32; SIDE]) {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if rvv::available() {
        return rvv::step_sums(w, &t.value, &t.gx, &t.gy, bx, by);
    }
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if x86::available() {
        return x86::step_sums(w, &t.value, &t.gx, &t.gy, bx, by);
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    return neon::step_sums(w, &t.value, &t.gx, &t.gy, bx, by);
    #[allow(unreachable_code)]
    step_sums_scalar(w, &t.value, &t.gx, &t.gy, bx, by);
}

/// [`step_sums`] sample by sample (lane sums, so the loop vectorizes).
fn step_sums_scalar(
    w: &[f32; SIDE * SIDE],
    value: &[f32; SIDE * SIDE],
    gx: &[f32; SIDE * SIDE],
    gy: &[f32; SIDE * SIDE],
    bx: &mut [f32; SIDE],
    by: &mut [f32; SIDE],
) {
    for k in 0..SIDE * SIDE {
        let e = w[k] - value[k];
        bx[k % SIDE] += gx[k] * e;
        by[k % SIDE] += gy[k] * e;
    }
}

/// Fused window sample, zero-mean subtraction, and alignment step lane sums
/// (`bx`, `by`), bit-identical to [`window`] followed by [`step_sums`].
#[inline]
fn align_step(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
    t: &Template,
) -> (f32, f32) {
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if x86::available() {
        return x86::align_step(data, top, stride, w, &t.value, &t.gx, &t.gy);
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    return neon::align_step(data, top, stride, w, &t.value, &t.gx, &t.gy);
    #[allow(unreachable_code)]
    {
        let mut buf = [0.0f32; SIDE * SIDE];
        let mut sums = [0.0f32; SIDE];
        window_rows(data, top, stride, w, &mut buf, &mut sums);
        let mean = sums.iter().sum::<f32>() / (SIDE * SIDE) as f32;
        for v in &mut buf {
            *v -= mean;
        }
        let (mut bx, mut by) = ([0.0f32; SIDE], [0.0f32; SIDE]);
        step_sums(&buf, t, &mut bx, &mut by);
        (bx.iter().sum(), by.iter().sum())
    }
}

/// Fused zero-mean window sample and correlation sums `(sum(w * value), sum(w * w))`,
/// accumulated down columns so scalar and SIMD backends match bit for bit.
#[inline]
fn window_zncc(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
    value: &[f32; SIDE * SIDE],
) -> (f32, f32) {
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if x86::available() {
        return x86::window_zncc(data, top, stride, w, value);
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    return neon::window_zncc(data, top, stride, w, value);
    #[allow(unreachable_code)]
    window_zncc_scalar(data, top, stride, w, value)
}

/// [`window_zncc`] sample by sample (column lane sums).
fn window_zncc_scalar(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
    value: &[f32; SIDE * SIDE],
) -> (f32, f32) {
    let mut buf = [0.0f32; SIDE * SIDE];
    let mut sums = [0.0f32; SIDE];
    window_rows_scalar(data, top, stride, w, &mut buf, &mut sums);
    let mean = sums.iter().sum::<f32>() / (SIDE * SIDE) as f32;
    let (mut num, mut nw) = ([0.0f32; SIDE], [0.0f32; SIDE]);
    for j in 0..SIDE {
        for i in 0..SIDE {
            let k = j * SIDE + i;
            let v = buf[k] - mean;
            num[i] += v * value[k];
            nw[i] += v * v;
        }
    }
    (num.iter().sum(), nw.iter().sum())
}

/// Inverse-compositional translation steps of `t` in `img` from (`x`, `y`)
/// (level coordinates), at most `iters`; the end position.
fn align_level(
    img: BorrowedLuma<'_>,
    t: &Template,
    mut x: f32,
    mut y: f32,
    iters: usize,
) -> Option<(f32, f32)> {
    let (data, stride) = (img.data(), img.stride());
    for _ in 0..iters {
        let (top, w) = window_origin(&img, x, y)?;
        let (bx, by) = align_step(data, top, stride, w, t);
        let dx = t.hinv[0] * bx + t.hinv[1] * by;
        let dy = t.hinv[2] * bx + t.hinv[3] * by;
        if !(dx.is_finite() && dy.is_finite()) {
            return None;
        }
        x -= dx.clamp(-2.0, 2.0);
        y -= dy.clamp(-2.0, 2.0);
        if dx * dx + dy * dy < 1e-3 {
            break;
        }
    }
    Some((x, y))
}

/// A converged alignment: the level-0 position and the zero-mean normalized
/// correlation of the template with the image there.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Aligned {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) zncc: f32,
}

/// Iterations per level, coarse then fine, at most: a match stops once a step
/// is under 0.03 px, so the extra steps go to the matches that need them.
/// Two and three steps stopped short where the projection was more than 4 px
/// off: those matches lay 12% of the way back from a forward-backward
/// Lucas-Kanade track toward the projection (3% now), and the pose drifted
/// with them where no tag held it.
const ITERS: [usize; 2] = [3, 6];

/// Aligns `patch` in the frame with levels `l0` and `l1`, from the
/// projection `seed`. Marks the patch stale when the warp has left the
/// reference's shape. `None` when a template or window leaves its image,
/// the template has no texture, or the steps diverge.
pub(crate) fn align(
    patch: &mut RefPatch,
    seed: Projected,
    l0: BorrowedLuma<'_>,
    l1: BorrowedLuma<'_>,
) -> Option<Aligned> {
    let [a, b, c, d] = seed.warp;
    let det = a * d - b * c;
    if det.is_nan() || det <= 1e-3 {
        return None;
    }
    let scale = det.sqrt();
    // Departure from a similarity: the warp's symmetric difference from a
    // rotation-scale, relative to its scale.
    let shear = ((a - d).powi(2) + (b + c).powi(2)).sqrt() / (2.0 * scale);
    patch.stale = scale < REF_SCALE.0 || scale > REF_SCALE.1 || shear > REF_SHEAR;
    let inverse = [d / det, -b / det, -c / det, a / det];
    let coarse = Template::build(&patch.levels[1], inverse)?;
    let (x1, y1) = align_level(l1, &coarse, to_level1(seed.x), to_level1(seed.y), ITERS[0])?;
    let fine = Template::build(&patch.levels[0], inverse)?;
    let (x, y) = align_level(
        l0.as_borrowed(),
        &fine,
        from_level1(x1),
        from_level1(y1),
        ITERS[1],
    )?;
    let (top, w) = window_origin(&l0, x, y)?;
    let (num, nw) = window_zncc(l0.data(), top, l0.stride(), w, &fine.value);
    let zncc = if nw > 1e-6 && fine.norm > 1e-6 {
        num / (nw * fine.norm).sqrt()
    } else {
        0.0
    };
    Some(Aligned { x, y, zncc })
}

/// A guided-tracking reference level as plain parts: the `20 x 20` grey
/// samples around the rounded reference pixel and the pixel's position on
/// that grid.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct GuidedReference {
    pub px: [u8; REF_SIDE * REF_SIDE],
    pub x: f32,
    pub y: f32,
}

/// A template from plain parts ([`guided_template`]): the warped reference
/// on the 8x8 window (zero mean), its gradients, the inverse of their
/// Hessian and the window's sum of squares.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuidedTemplate {
    pub value: [f32; SIDE * SIDE],
    pub gx: [f32; SIDE * SIDE],
    pub gy: [f32; SIDE * SIDE],
    pub hinv: [f32; 4],
    pub norm: f32,
}

/// The template of `reference` warped by `inverse` (reference offsets per
/// current offset), or `None` where it leaves the grid or has no texture:
/// the `mapping.guided` op `guided_template_build` the backends are held to
/// (the GPU kernel's conformance case calls it).
#[doc(hidden)]
pub fn guided_template(reference: &GuidedReference, inverse: [f32; 4]) -> Option<GuidedTemplate> {
    let level = RefLevel {
        px: reference.px,
        x: reference.x,
        y: reference.y,
    };
    let t = Template::build(&level, inverse)?;
    Some(GuidedTemplate {
        value: t.value,
        gx: t.gx,
        gy: t.gy,
        hinv: t.hinv,
        norm: t.norm,
    })
}

/// One guided alignment from plain parts: a reference (levels 0 and 1)
/// aligned in the frame with levels `l0` and `l1` from the projection at
/// (`x`, `y`) with warp `warp` (row-major, current offsets per reference
/// offset), as the tracker runs it: the level-0 position and correlation,
/// or `None`, and whether the warp asks for a new reference. The
/// `mapping.guided` op `guided_template_align` the backends are held to
/// (the GPU kernel's conformance case calls it).
#[doc(hidden)]
pub fn guided_align(
    levels: &[GuidedReference; 2],
    x: f32,
    y: f32,
    warp: [f32; 4],
    l0: BorrowedLuma<'_>,
    l1: BorrowedLuma<'_>,
) -> (Option<(f32, f32, f32)>, bool) {
    let level = |r: &GuidedReference| RefLevel {
        px: r.px,
        x: r.x,
        y: r.y,
    };
    let mut patch = RefPatch {
        levels: [level(&levels[0]), level(&levels[1])],
        du: [0.0; 3],
        dv: [0.0; 3],
        stale: false,
    };
    let aligned = align(&mut patch, Projected { x, y, warp }, l0, l1);
    (aligned.map(|a| (a.x, a.y, a.zncc)), patch.stale)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A smooth texture with corners at every scale, sampled at (`x`, `y`).
    fn texture(x: f32, y: f32) -> f32 {
        128.0
            + 60.0 * (0.21 * x).sin() * (0.17 * y).cos()
            + 35.0 * (0.05 * x + 0.09 * y).sin()
            + 20.0 * (0.33 * x - 0.11 * y).cos()
    }

    /// An image of `f` and its 2x2 box level.
    fn levels(w: usize, h: usize, f: impl Fn(f32, f32) -> f32) -> (Vec<u8>, Vec<u8>) {
        let l0: Vec<u8> = (0..w * h)
            .map(|i| f((i % w) as f32, (i / w) as f32).round().clamp(0.0, 255.0) as u8)
            .collect();
        let (w1, h1) = (w / 2, h / 2);
        let l1 = (0..w1 * h1)
            .map(|i| {
                let (x, y) = (2 * (i % w1), 2 * (i / w1));
                let s = u32::from(l0[y * w + x])
                    + u32::from(l0[y * w + x + 1])
                    + u32::from(l0[(y + 1) * w + x])
                    + u32::from(l0[(y + 1) * w + x + 1]);
                ((s + 2) / 4) as u8
            })
            .collect();
        (l0, l1)
    }

    fn reference(l0: &[u8], l1: &[u8], w: usize, h: usize, x: f32, y: f32) -> RefPatch {
        let v0 = BorrowedLuma::tight_grey(l0, w, h).expect("view");
        let v1 = BorrowedLuma::tight_grey(l1, w / 2, h / 2).expect("view");
        RefPatch {
            levels: [
                RefLevel::sample(v0, x, y).expect("inside"),
                RefLevel::sample(v1, to_level1(x), to_level1(y)).expect("inside"),
            ],
            du: [0.0; 3],
            dv: [0.0; 3],
            stale: false,
        }
    }

    #[test]
    fn a_shifted_scene_is_found_from_a_seed_two_pixels_off() {
        crate::accel::conform_scalar(
            &[
                "eidos.mapping.guided_template_build",
                "eidos.mapping.guided_template_align",
            ],
            || {
                let (w, h) = (160, 120);
                let (a0, a1) = levels(w, h, texture);
                // The scene moved by (+1.3, -0.8).
                let (b0, b1) = levels(w, h, |x, y| texture(x - 1.3, y + 0.8));
                let mut patch = reference(&a0, &a1, w, h, 70.0, 55.0);
                let seed = Projected {
                    x: 71.3 + 1.6,
                    y: 54.2 - 1.2,
                    warp: [1.0, 0.0, 0.0, 1.0],
                };
                let found = align(
                    &mut patch,
                    seed,
                    BorrowedLuma::tight_grey(&b0, w, h).expect("view"),
                    BorrowedLuma::tight_grey(&b1, w / 2, h / 2).expect("view"),
                )
                .expect("aligns");
                assert!((found.x - 71.3).abs() < 0.1, "x {}", found.x);
                assert!((found.y - 54.2).abs() < 0.1, "y {}", found.y);
                assert!(found.zncc > 0.98, "zncc {}", found.zncc);
                assert!(!patch.stale);
            },
        );
    }

    #[test]
    fn the_warp_follows_a_scale_change_and_a_large_one_asks_for_a_new_reference() {
        let (w, h) = (160, 120);
        let (cx, cy) = (80.0, 60.0);
        let (a0, a1) = levels(w, h, texture);
        for (scale, stale) in [(1.15f32, false), (1.3, true)] {
            // The scene grown by `scale` about (cx, cy): the point at (cx - 10,
            // cy + 1) moves to (cx - 10 s, cy + s).
            let (b0, b1) = levels(w, h, |x, y| {
                texture(cx + (x - cx) / scale, cy + (y - cy) / scale)
            });
            let mut patch = reference(&a0, &a1, w, h, cx - 10.0, cy + 1.0);
            let (tx, ty) = (cx - 10.0 * scale, cy + scale);
            let seed = Projected {
                x: tx + 0.8,
                y: ty + 0.6,
                warp: [scale, 0.0, 0.0, scale],
            };
            let found = align(
                &mut patch,
                seed,
                BorrowedLuma::tight_grey(&b0, w, h).expect("view"),
                BorrowedLuma::tight_grey(&b1, w / 2, h / 2).expect("view"),
            )
            .expect("aligns");
            assert!((found.x - tx).abs() < 0.15, "x {} vs {tx}", found.x);
            assert!((found.y - ty).abs() < 0.15, "y {} vs {ty}", found.y);
            assert!(found.zncc > 0.97, "zncc {}", found.zncc);
            assert_eq!(patch.stale, stale);
        }
    }

    #[test]
    fn a_flat_reference_does_not_align() {
        let (w, h) = (64, 64);
        let (l0, l1) = levels(w, h, |_, _| 100.0);
        let mut patch = reference(&l0, &l1, w, h, 32.0, 32.0);
        let seed = Projected {
            x: 32.0,
            y: 32.0,
            warp: [1.0, 0.0, 0.0, 1.0],
        };
        let v0 = BorrowedLuma::tight_grey(&l0, w, h).expect("view");
        let v1 = BorrowedLuma::tight_grey(&l1, w / 2, h / 2).expect("view");
        assert!(align(&mut patch, seed, v0, v1).is_none());
    }
}
