#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! PnP refinement in RVV 1.0 (inline assembly in `.option arch, +v`, the V
//! bit read from `AT_HWCAP` by `eidos_frame::rvv`; without V the scalar code
//! runs). Written, untested on board.
//!
//! The normal equations' sums run over the entries, not the points: each
//! point adds `w (J0a J0b + J1a J1b)` to the 21 entries of the upper
//! triangle of `J^T W J` and `w (J0a r0 + J1a r1)` to the 6 of `J^T W r`, so
//! the 27 entries are 27 lanes, each the scalar entry's own sequence of
//! separate `f64` multiplies and adds, point by point in the scalar order.
//! The results are the scalar results bit for bit; the projection and the
//! robust weight stay the scalar code's (the lens models call `libm`).
//!
//! The robust cost runs its points in lanes, a chunk at a time: the pose
//! transform, the normalization, the lens model and the pixel residual,
//! each lane taking the scalar operations in their order (separate
//! multiplies and adds, correctly rounded divisions and square roots). The
//! fisheye model's `atan` is the one call per point left in scalar code, so
//! it is the target `libm`'s; the robust loss and the sums stay scalar.

use core::arch::asm;

use crate::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, PixelCoordinate,
    Point3, Se3Transform,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
pub(super) use eidos_frame::rvv::available;

/// Entries of the normal equations: the 21 upper-triangle `(a, b)` of
/// `J^T W J` row by row, then `(a, 6)` for `J^T W r` (column 6 of a point's
/// row holds its residual).
pub(super) const ENTRIES: usize = 27;

/// Byte offsets of each entry's `a` and `b` into a point's 8-value row.
const fn offsets() -> ([u64; ENTRIES], [u64; ENTRIES]) {
    let (mut a, mut b) = ([0u64; ENTRIES], [0u64; ENTRIES]);
    let mut i = 0;
    let mut row = 0;
    while row < 6 {
        let mut col = row;
        while col < 6 {
            a[i] = row as u64 * 8;
            b[i] = col as u64 * 8;
            i += 1;
            col += 1;
        }
        row += 1;
    }
    let mut row = 0;
    while row < 6 {
        a[i] = row as u64 * 8;
        b[i] = 6 * 8;
        i += 1;
        row += 1;
    }
    (a, b)
}

static OFFSETS: ([u64; ENTRIES], [u64; ENTRIES]) = offsets();

/// Adds one point to the 27 sums: `sums[i] += w * (j0[a] * j0[b] + j1[a] *
/// j1[b])` with `(a, b)` entry `i`'s, `j0` and `j1` the point's two
/// Jacobian rows with the residual in column 6.
pub(super) fn accumulate(sums: &mut [f64; ENTRIES], j0: &[f64; 8], j1: &[f64; 8], w: f64) {
    let (a, b) = &OFFSETS;
    // SAFETY: V is present (checked by the caller); the offsets index the
    // 8-value rows; `sums` holds 27 values.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "frrm {rm}",
            "fsrmi 0",
            "1:",
            "vsetvli {vl}, {n}, e64, m2, ta, ma",
            "vle64.v v2, ({a})",
            "vle64.v v4, ({b})",
            "vluxei64.v v6, ({j0}), v2",
            "vluxei64.v v8, ({j0}), v4",
            "vluxei64.v v10, ({j1}), v2",
            "vluxei64.v v12, ({j1}), v4",
            "vfmul.vv v6, v6, v8",
            "vfmul.vv v10, v10, v12",
            "vfadd.vv v6, v6, v10",
            "vfmul.vf v6, v6, {w}",
            "vle64.v v14, ({s})",
            "vfadd.vv v14, v14, v6",
            "vse64.v v14, ({s})",
            "slli {t}, {vl}, 3",
            "add {a}, {a}, {t}",
            "add {b}, {b}, {t}",
            "add {s}, {s}, {t}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            "fsrm {rm}",
            ".option pop",
            vl = out(reg) _,
            t = out(reg) _,
            rm = out(reg) _,
            n = inout(reg) ENTRIES => _,
            a = inout(reg) a.as_ptr() => _,
            b = inout(reg) b.as_ptr() => _,
            s = inout(reg) sums.as_mut_ptr() => _,
            j0 = in(reg) j0.as_ptr(),
            j1 = in(reg) j1.as_ptr(),
            w = in(freg) w,
            out("v2") _, out("v3") _, out("v4") _, out("v5") _, out("v6") _, out("v7") _,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _, out("v12") _, out("v13") _,
            out("v14") _, out("v15") _,
            options(nostack),
        );
    }
}

/// Points per chunk of the robust cost: its lane arrays live on the stack.
pub(super) const CHUNK: usize = 32;

/// One chunk of the robust cost's points through the lens model in lanes.
pub(super) struct CostChunk {
    ox: [f64; CHUNK],
    oy: [f64; CHUNK],
    oz: [f64; CHUNK],
    iu: [f64; CHUNK],
    iv: [f64; CHUNK],
    cx: [f64; CHUNK],
    cy: [f64; CHUNK],
    cz: [f64; CHUNK],
    nx: [f64; CHUNK],
    ny: [f64; CHUNK],
    r: [f64; CHUNK],
    theta: [f64; CHUNK],
    dx: [f64; CHUNK],
    dy: [f64; CHUNK],
    u: [f64; CHUNK],
    v: [f64; CHUNK],
    squared: [f64; CHUNK],
}

impl CostChunk {
    pub(super) fn new() -> Self {
        let z = [0.0; CHUNK];
        Self {
            ox: z,
            oy: z,
            oz: z,
            iu: z,
            iv: z,
            cx: z,
            cy: z,
            cz: z,
            nx: z,
            ny: z,
            r: z,
            theta: z,
            dx: z,
            dy: z,
            u: z,
            v: z,
            squared: z,
        }
    }

    /// Projects `object` (at most [`CHUNK`] points) through `pose` and the
    /// lens model, against `image`, every lane taking
    /// `project_camera_point_checked`'s operations in its order; returns the
    /// points projected. [`Self::squared`] then reads each point's result.
    pub(super) fn project(
        &mut self,
        object: &[Point3],
        image: &[PixelCoordinate],
        calibration: &CameraCalibration,
        pose: &Se3Transform,
    ) -> usize {
        let n = object.len().min(image.len()).min(CHUNK);
        for (k, (o, i)) in object.iter().zip(image).take(n).enumerate() {
            (self.ox[k], self.oy[k], self.oz[k]) = (o.x, o.y, o.z);
            (self.iu[k], self.iv[k]) = (i.u, i.v);
        }
        let m = pose.rotation.m;
        let t = [pose.translation.x, pose.translation.y, pose.translation.z];
        let d = calibration.distortion;
        // SAFETY: V is present (checked by the caller); every array holds
        // `CHUNK >= n` values.
        unsafe {
            transform(self, n, m, t);
            match calibration.lens_model {
                LensModel::Pinhole => pinhole(self, n, d),
                LensModel::Fisheye => {
                    radius(self, n);
                    for k in 0..n {
                        let r = self.r[k];
                        self.theta[k] = if passes_through(r) { 0.0 } else { r.atan() };
                    }
                    fisheye(self, n, d);
                    for k in 0..n {
                        if passes_through(self.r[k]) {
                            (self.dx[k], self.dy[k]) = (self.nx[k], self.ny[k]);
                        }
                    }
                }
            }
            pixel(self, n, calibration.intrinsics);
        }
        n
    }

    /// Point `k`'s `|r|^2`, or `None` where the scalar projection is `None`
    /// (a point not in front of the camera, or a non-finite pixel).
    pub(super) fn squared(&self, k: usize) -> Option<f64> {
        let (x, y, z) = (self.cx[k], self.cy[k], self.cz[k]);
        if z.is_nan() || z <= 1e-9 || !x.is_finite() || !y.is_finite() {
            return None;
        }
        (self.u[k].is_finite() && self.v[k].is_finite()).then_some(self.squared[k])
    }
}

/// Whether the fisheye model leaves a point of radius `r` as it is.
fn passes_through(r: f64) -> bool {
    !r.is_finite() || r <= 1e-12
}

/// `R o + t` (each row `(m0 x + m1 y) + m2 z`, then `+ t`) into `cx, cy, cz`,
/// and `x / z`, `y / z` into `nx, ny`.
unsafe fn transform(c: &mut CostChunk, n: usize, m: [[f64; 3]; 3], t: [f64; 3]) {
    asm!(
        ".option push",
        ".option arch, +v",
        "frrm {rm}",
        "fsrmi 0",
        "1:",
        "vsetvli {vl}, {n}, e64, m2, ta, ma",
        "vle64.v v2, ({ox})",
        "vle64.v v4, ({oy})",
        "vle64.v v6, ({oz})",
        // x
        "vfmul.vf v8, v2, {m00}",
        "vfmul.vf v10, v4, {m01}",
        "vfadd.vv v8, v8, v10",
        "vfmul.vf v10, v6, {m02}",
        "vfadd.vv v8, v8, v10",
        "vfadd.vf v8, v8, {tx}",
        // y
        "vfmul.vf v12, v2, {m10}",
        "vfmul.vf v10, v4, {m11}",
        "vfadd.vv v12, v12, v10",
        "vfmul.vf v10, v6, {m12}",
        "vfadd.vv v12, v12, v10",
        "vfadd.vf v12, v12, {ty}",
        // z
        "vfmul.vf v14, v2, {m20}",
        "vfmul.vf v10, v4, {m21}",
        "vfadd.vv v14, v14, v10",
        "vfmul.vf v10, v6, {m22}",
        "vfadd.vv v14, v14, v10",
        "vfadd.vf v14, v14, {tz}",
        "vse64.v v8, ({cx})",
        "vse64.v v12, ({cy})",
        "vse64.v v14, ({cz})",
        "vfdiv.vv v8, v8, v14",
        "vfdiv.vv v12, v12, v14",
        "vse64.v v8, ({nx})",
        "vse64.v v12, ({ny})",
        "slli {s}, {vl}, 3",
        "add {ox}, {ox}, {s}",
        "add {oy}, {oy}, {s}",
        "add {oz}, {oz}, {s}",
        "add {cx}, {cx}, {s}",
        "add {cy}, {cy}, {s}",
        "add {cz}, {cz}, {s}",
        "add {nx}, {nx}, {s}",
        "add {ny}, {ny}, {s}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 1b",
        "fsrm {rm}",
        ".option pop",
        vl = out(reg) _,
        s = out(reg) _,
        rm = out(reg) _,
        n = inout(reg) n => _,
        ox = inout(reg) c.ox.as_ptr() => _,
        oy = inout(reg) c.oy.as_ptr() => _,
        oz = inout(reg) c.oz.as_ptr() => _,
        cx = inout(reg) c.cx.as_mut_ptr() => _,
        cy = inout(reg) c.cy.as_mut_ptr() => _,
        cz = inout(reg) c.cz.as_mut_ptr() => _,
        nx = inout(reg) c.nx.as_mut_ptr() => _,
        ny = inout(reg) c.ny.as_mut_ptr() => _,
        m00 = in(freg) m[0][0], m01 = in(freg) m[0][1], m02 = in(freg) m[0][2],
        m10 = in(freg) m[1][0], m11 = in(freg) m[1][1], m12 = in(freg) m[1][2],
        m20 = in(freg) m[2][0], m21 = in(freg) m[2][1], m22 = in(freg) m[2][2],
        tx = in(freg) t[0], ty = in(freg) t[1], tz = in(freg) t[2],
        out("v2") _, out("v3") _, out("v4") _, out("v5") _, out("v6") _, out("v7") _,
        out("v8") _, out("v9") _, out("v10") _, out("v11") _, out("v12") _, out("v13") _,
        out("v14") _, out("v15") _,
        options(nostack),
    );
}

/// `distort_norm_pinhole` of `nx, ny` into `dx, dy`.
unsafe fn pinhole(c: &mut CostChunk, n: usize, d: DistortionCoefficients) {
    asm!(
        ".option push",
        ".option arch, +v",
        "frrm {rm}",
        "fsrmi 0",
        "1:",
        "vsetvli {vl}, {n}, e64, m2, ta, ma",
        "vle64.v v2, ({x})",
        "vle64.v v4, ({y})",
        // r2 = x x + y y, r4 = r2 r2, r6 = r4 r2
        "vfmul.vv v6, v2, v2",
        "vfmul.vv v8, v4, v4",
        "vfadd.vv v6, v6, v8",
        "vfmul.vv v8, v6, v6",
        "vfmul.vv v10, v8, v6",
        // numerator = ((1 + k1 r2) + k2 r4) + k3 r6
        "vfmul.vf v12, v6, {k1}",
        "vfadd.vf v12, v12, {one}",
        "vfmul.vf v14, v8, {k2}",
        "vfadd.vv v12, v12, v14",
        "vfmul.vf v14, v10, {k3}",
        "vfadd.vv v12, v12, v14",
        // denominator = ((1 + k4 r2) + k5 r4) + k6 r6
        "vfmul.vf v16, v6, {k4}",
        "vfadd.vf v16, v16, {one}",
        "vfmul.vf v14, v8, {k5}",
        "vfadd.vv v16, v16, v14",
        "vfmul.vf v14, v10, {k6}",
        "vfadd.vv v16, v16, v14",
        // radial = |den| <= 1e-12 ? num : num / den
        "vfdiv.vv v18, v12, v16",
        "vfsgnjx.vv v14, v16, v16",
        "vmfle.vf v0, v14, {eps}",
        "vmerge.vvm v18, v18, v12, v0",
        // xy2 = (2 x) y
        "vfmul.vf v14, v2, {two}",
        "vfmul.vv v14, v14, v4",
        // xt = p1 xy2 + p2 (r2 + (2 x) x)
        "vfmul.vf v20, v2, {two}",
        "vfmul.vv v20, v20, v2",
        "vfadd.vv v20, v6, v20",
        "vfmul.vf v20, v20, {p2}",
        "vfmul.vf v22, v14, {p1}",
        "vfadd.vv v22, v22, v20",
        // yt = p1 (r2 + (2 y) y) + p2 xy2
        "vfmul.vf v20, v4, {two}",
        "vfmul.vv v20, v20, v4",
        "vfadd.vv v20, v6, v20",
        "vfmul.vf v20, v20, {p1}",
        "vfmul.vf v24, v14, {p2}",
        "vfadd.vv v20, v20, v24",
        // dx = x radial + xt, dy = y radial + yt
        "vfmul.vv v26, v2, v18",
        "vfadd.vv v26, v26, v22",
        "vfmul.vv v28, v4, v18",
        "vfadd.vv v28, v28, v20",
        "vse64.v v26, ({dx})",
        "vse64.v v28, ({dy})",
        "slli {s}, {vl}, 3",
        "add {x}, {x}, {s}",
        "add {y}, {y}, {s}",
        "add {dx}, {dx}, {s}",
        "add {dy}, {dy}, {s}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 1b",
        "fsrm {rm}",
        ".option pop",
        vl = out(reg) _,
        s = out(reg) _,
        rm = out(reg) _,
        n = inout(reg) n => _,
        x = inout(reg) c.nx.as_ptr() => _,
        y = inout(reg) c.ny.as_ptr() => _,
        dx = inout(reg) c.dx.as_mut_ptr() => _,
        dy = inout(reg) c.dy.as_mut_ptr() => _,
        one = in(freg) 1.0f64,
        two = in(freg) 2.0f64,
        eps = in(freg) 1e-12f64,
        k1 = in(freg) d.k1, k2 = in(freg) d.k2, k3 = in(freg) d.k3,
        k4 = in(freg) d.k4, k5 = in(freg) d.k5, k6 = in(freg) d.k6,
        p1 = in(freg) d.p1, p2 = in(freg) d.p2,
        out("v0") _,
        out("v2") _, out("v3") _, out("v4") _, out("v5") _, out("v6") _, out("v7") _,
        out("v8") _, out("v9") _, out("v10") _, out("v11") _, out("v12") _, out("v13") _,
        out("v14") _, out("v15") _, out("v16") _, out("v17") _, out("v18") _, out("v19") _,
        out("v20") _, out("v21") _, out("v22") _, out("v23") _, out("v24") _, out("v25") _,
        out("v26") _, out("v27") _, out("v28") _, out("v29") _,
        options(nostack),
    );
}

/// `sqrt(x x + y y)` of `nx, ny` into `r`.
unsafe fn radius(c: &mut CostChunk, n: usize) {
    asm!(
        ".option push",
        ".option arch, +v",
        "frrm {rm}",
        "fsrmi 0",
        "1:",
        "vsetvli {vl}, {n}, e64, m2, ta, ma",
        "vle64.v v2, ({x})",
        "vle64.v v4, ({y})",
        "vfmul.vv v6, v2, v2",
        "vfmul.vv v8, v4, v4",
        "vfadd.vv v6, v6, v8",
        "vfsqrt.v v6, v6",
        "vse64.v v6, ({r})",
        "slli {s}, {vl}, 3",
        "add {x}, {x}, {s}",
        "add {y}, {y}, {s}",
        "add {r}, {r}, {s}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 1b",
        "fsrm {rm}",
        ".option pop",
        vl = out(reg) _,
        s = out(reg) _,
        rm = out(reg) _,
        n = inout(reg) n => _,
        x = inout(reg) c.nx.as_ptr() => _,
        y = inout(reg) c.ny.as_ptr() => _,
        r = inout(reg) c.r.as_mut_ptr() => _,
        out("v2") _, out("v3") _, out("v4") _, out("v5") _, out("v6") _, out("v7") _,
        out("v8") _, out("v9") _,
        options(nostack),
    );
}

/// `distort_norm_fisheye` past its `atan`: `theta (1 + k1 theta^2 + ... +
/// k4 theta^8) / r` times `nx, ny` into `dx, dy`.
unsafe fn fisheye(c: &mut CostChunk, n: usize, d: DistortionCoefficients) {
    asm!(
        ".option push",
        ".option arch, +v",
        "frrm {rm}",
        "fsrmi 0",
        "1:",
        "vsetvli {vl}, {n}, e64, m2, ta, ma",
        "vle64.v v2, ({th})",
        "vfmul.vv v4, v2, v2",
        "vfmul.vv v6, v4, v4",
        "vfmul.vv v8, v6, v4",
        "vfmul.vv v10, v6, v6",
        "vfmul.vf v12, v4, {k1}",
        "vfadd.vf v12, v12, {one}",
        "vfmul.vf v14, v6, {k2}",
        "vfadd.vv v12, v12, v14",
        "vfmul.vf v14, v8, {k3}",
        "vfadd.vv v12, v12, v14",
        "vfmul.vf v14, v10, {k4}",
        "vfadd.vv v12, v12, v14",
        "vfmul.vv v12, v2, v12",
        "vle64.v v14, ({r})",
        "vfdiv.vv v12, v12, v14",
        "vle64.v v2, ({x})",
        "vle64.v v4, ({y})",
        "vfmul.vv v2, v2, v12",
        "vfmul.vv v4, v4, v12",
        "vse64.v v2, ({dx})",
        "vse64.v v4, ({dy})",
        "slli {s}, {vl}, 3",
        "add {th}, {th}, {s}",
        "add {r}, {r}, {s}",
        "add {x}, {x}, {s}",
        "add {y}, {y}, {s}",
        "add {dx}, {dx}, {s}",
        "add {dy}, {dy}, {s}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 1b",
        "fsrm {rm}",
        ".option pop",
        vl = out(reg) _,
        s = out(reg) _,
        rm = out(reg) _,
        n = inout(reg) n => _,
        th = inout(reg) c.theta.as_ptr() => _,
        r = inout(reg) c.r.as_ptr() => _,
        x = inout(reg) c.nx.as_ptr() => _,
        y = inout(reg) c.ny.as_ptr() => _,
        dx = inout(reg) c.dx.as_mut_ptr() => _,
        dy = inout(reg) c.dy.as_mut_ptr() => _,
        one = in(freg) 1.0f64,
        k1 = in(freg) d.k1, k2 = in(freg) d.k2, k3 = in(freg) d.k3, k4 = in(freg) d.k4,
        out("v2") _, out("v3") _, out("v4") _, out("v5") _, out("v6") _, out("v7") _,
        out("v8") _, out("v9") _, out("v10") _, out("v11") _, out("v12") _, out("v13") _,
        out("v14") _, out("v15") _,
        options(nostack),
    );
}

/// `project_normalized` of `dx, dy` into `u, v` (`(fx dx + skew dy) + cx`,
/// `fy dy + cy`), and `squared = du du + dv dv` against `iu, iv`.
unsafe fn pixel(c: &mut CostChunk, n: usize, k: CameraIntrinsics) {
    asm!(
        ".option push",
        ".option arch, +v",
        "frrm {rm}",
        "fsrmi 0",
        "1:",
        "vsetvli {vl}, {n}, e64, m2, ta, ma",
        "vle64.v v2, ({dx})",
        "vle64.v v4, ({dy})",
        "vfmul.vf v6, v2, {fx}",
        "vfmul.vf v8, v4, {skew}",
        "vfadd.vv v6, v6, v8",
        "vfadd.vf v6, v6, {cx}",
        "vfmul.vf v8, v4, {fy}",
        "vfadd.vf v8, v8, {cy}",
        "vse64.v v6, ({u})",
        "vse64.v v8, ({v})",
        "vle64.v v10, ({iu})",
        "vle64.v v12, ({iv})",
        "vfsub.vv v6, v6, v10",
        "vfsub.vv v8, v8, v12",
        "vfmul.vv v6, v6, v6",
        "vfmul.vv v8, v8, v8",
        "vfadd.vv v6, v6, v8",
        "vse64.v v6, ({sq})",
        "slli {s}, {vl}, 3",
        "add {dx}, {dx}, {s}",
        "add {dy}, {dy}, {s}",
        "add {u}, {u}, {s}",
        "add {v}, {v}, {s}",
        "add {iu}, {iu}, {s}",
        "add {iv}, {iv}, {s}",
        "add {sq}, {sq}, {s}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 1b",
        "fsrm {rm}",
        ".option pop",
        vl = out(reg) _,
        s = out(reg) _,
        rm = out(reg) _,
        n = inout(reg) n => _,
        dx = inout(reg) c.dx.as_ptr() => _,
        dy = inout(reg) c.dy.as_ptr() => _,
        u = inout(reg) c.u.as_mut_ptr() => _,
        v = inout(reg) c.v.as_mut_ptr() => _,
        iu = inout(reg) c.iu.as_ptr() => _,
        iv = inout(reg) c.iv.as_ptr() => _,
        sq = inout(reg) c.squared.as_mut_ptr() => _,
        fx = in(freg) k.fx, fy = in(freg) k.fy, cx = in(freg) k.cx, cy = in(freg) k.cy,
        skew = in(freg) k.skew,
        out("v2") _, out("v3") _, out("v4") _, out("v5") _, out("v6") _, out("v7") _,
        out("v8") _, out("v9") _, out("v10") _, out("v11") _, out("v12") _, out("v13") _,
        options(nostack),
    );
}

#[cfg(test)]
mod tests {
    use super::super::{
        normal_equations, normal_equations_rvv, normal_equations_scalar, robust_cost,
        robust_cost_rvv, robust_cost_scalar,
    };
    use crate::{
        CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, PixelCoordinate,
        Point3, RobustLoss, RodriguesVector, Se3Transform, Translation3, rodrigues_to_matrix,
    };

    /// A small deterministic generator for the test inputs.
    struct Lcg(u64);

    impl Lcg {
        fn unit(&mut self) -> f64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }

        fn range(&mut self, lo: f64, hi: f64) -> f64 {
            lo + (hi - lo) * self.unit()
        }
    }

    const LOSSES: [RobustLoss; 4] = [
        RobustLoss::L2,
        RobustLoss::Huber { delta: 1.5 },
        RobustLoss::Cauchy { c: 2.0 },
        RobustLoss::Tukey { c: 4.0 },
    ];

    /// One random refinement problem: a pinhole (even `case`) or fisheye
    /// camera, a pose, `count` points in front of it with pixels and weights.
    struct Problem {
        calibration: CameraCalibration,
        pose: Se3Transform,
        object: Vec<Point3>,
        image: Vec<PixelCoordinate>,
        weights: Vec<f64>,
    }

    fn problem(rng: &mut Lcg, case: usize, count: usize) -> Problem {
        let fisheye = case % 2 == 1;
        let calibration = CameraCalibration {
            intrinsics: CameraIntrinsics::new(
                rng.range(300.0, 900.0),
                rng.range(300.0, 900.0),
                rng.range(300.0, 700.0),
                rng.range(200.0, 500.0),
            ),
            distortion: DistortionCoefficients {
                k1: rng.range(-0.1, 0.1),
                k2: rng.range(-0.1, 0.1),
                k3: rng.range(-0.02, 0.02),
                k4: rng.range(-0.01, 0.01),
                k5: if fisheye { 0.0 } else { rng.range(-0.01, 0.01) },
                k6: if fisheye { 0.0 } else { rng.range(-0.01, 0.01) },
                p1: if fisheye {
                    0.0
                } else {
                    rng.range(-0.001, 0.001)
                },
                p2: if fisheye {
                    0.0
                } else {
                    rng.range(-0.001, 0.001)
                },
            },
            undistort_iters: 5,
            lens_model: if fisheye {
                LensModel::Fisheye
            } else {
                LensModel::Pinhole
            },
        };
        let pose = Se3Transform {
            rotation: rodrigues_to_matrix(RodriguesVector {
                x: rng.range(-0.4, 0.4),
                y: rng.range(-0.4, 0.4),
                z: rng.range(-0.4, 0.4),
            }),
            translation: Translation3 {
                x: rng.range(-0.2, 0.2),
                y: rng.range(-0.2, 0.2),
                z: rng.range(0.5, 3.0),
            },
        };
        let object = (0..count)
            .map(|_| Point3 {
                x: rng.range(-0.3, 0.3),
                y: rng.range(-0.3, 0.3),
                z: rng.range(-0.05, 0.05),
            })
            .collect();
        let image = (0..count)
            .map(|_| PixelCoordinate {
                u: rng.range(0.0, 1280.0),
                v: rng.range(0.0, 800.0),
            })
            .collect();
        let weights = (0..count).map(|_| rng.range(0.0, 2.0)).collect();
        Problem {
            calibration,
            pose,
            object,
            image,
            weights,
        }
    }

    #[test]
    fn normal_equations_match_scalar_exactly() {
        crate::accel::conform_rvv(&["eidos.calibration.pnp_normal_equations"], || {
            let mut rng = Lcg(5);
            for case in 0..200 {
                let p = problem(&mut rng, case, 1 + case % 40);
                let loss = LOSSES[case % LOSSES.len()];
                for w in [None, Some(&p.weights[..])] {
                    let args = (&p.object[..], &p.image[..], &p.calibration, &p.pose);
                    let want = normal_equations_scalar(args.0, args.1, args.2, args.3, loss, w);
                    // Without V the dispatch is the scalar code itself.
                    let got = if super::available() {
                        normal_equations_rvv(args.0, args.1, args.2, args.3, loss, w)
                    } else {
                        normal_equations(args.0, args.1, args.2, args.3, loss, w)
                    };
                    let bits = |r: Option<([[f64; 6]; 6], [f64; 6])>| {
                        r.map(|(n, g)| (n.map(|row| row.map(f64::to_bits)), g.map(f64::to_bits)))
                    };
                    assert_eq!(bits(got), bits(want), "case {case}");
                }
            }
        });
    }

    #[test]
    fn robust_cost_matches_scalar_exactly() {
        crate::accel::conform_rvv(&["eidos.calibration.pnp_robust_cost"], || {
            let mut rng = Lcg(9);
            for case in 0..240 {
                let count = [0, 1, 3, 4, 31, 32, 33, 64, 100][case % 9];
                let mut p = problem(&mut rng, case, count);
                // Points on the optical axis (the fisheye model's pass-through)
                // and, in some cases, one behind the camera.
                if count > 2 {
                    let on_axis = crate::pnp::transform_point(
                        &crate::se3_inverse(p.pose),
                        Point3 {
                            x: 0.0,
                            y: 0.0,
                            z: 1.0,
                        },
                    );
                    p.object[1] = on_axis;
                }
                if count > 0 && case % 5 == 0 {
                    let k = (rng.unit() * count as f64) as usize % count;
                    p.object[k].z = -10.0;
                    p.object[k].x = 0.0;
                    p.object[k].y = 0.0;
                }
                let loss = LOSSES[case % LOSSES.len()];
                for w in [None, Some(&p.weights[..])] {
                    let args = (&p.object[..], &p.image[..], &p.calibration, &p.pose);
                    let want = robust_cost_scalar(args.0, args.1, args.2, args.3, loss, w);
                    let got = if super::available() {
                        robust_cost_rvv(args.0, args.1, args.2, args.3, loss, w)
                    } else {
                        robust_cost(args.0, args.1, args.2, args.3, loss, w)
                    };
                    let bits = |r: Option<(f64, f64)>| r.map(|(a, b)| (a.to_bits(), b.to_bits()));
                    assert_eq!(bits(got), bits(want), "case {case} count {count}");
                }
            }
        });
    }
}
