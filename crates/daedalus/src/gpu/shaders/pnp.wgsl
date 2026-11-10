// `calibration.pnp` (eidos_calibration's `pnp_normal_equations` and
// `pnp_robust_cost`, the two passes of the PnP refinement) on the GPU, after
// wide.wgsl: every f64 operation of the CPU's, in soft f64 and in the CPU's
// order (Rust neither fuses nor reorders f64 arithmetic).
//
// - `ne_prepare`, `rc_prepare`: one invocation per point; whether it
//   projects (status 0 when not), and for a fisheye lens the radius whose
//   `atan` the host's libm gives (status 2): `atan` and `ln_1p` are the
//   platform libm's on the CPU, so the host evaluates them between
//   dispatches and the kernels read them back from slot 4.
// - `ne_rows`: one invocation per point, its two Jacobian rows (residual in
//   column 6) and robust weight. `ne_sums`: one invocation per entry of the
//   normal equations (21 of `J^T W J`, 6 of `J^T W r`), each a serial chain
//   over the points in the CPU's order.
// - `rc_point`: one invocation per point, its squared residual and robust
//   cost (for the Cauchy loss the argument of `ln_1p`). `rc_sum`: one
//   invocation, the two sums over the points in the CPU's order.
//
// Slots (binding = slot + 1): 0 constants (calibration, pose, loss, the f64
// literals), 1 points (object x, y, z, image u, v, weight), 2 status per
// point, 3 radius per point, 4 host values per point, 5 rows (16 per point;
// 2 for the cost), 6 sums (27, then the failure flag; the cost 2, then the
// flag).

struct Params {
    // points, lens (0 pinhole, 1 fisheye), loss (0 L2, 1 Huber, 2 Cauchy, 3 Tukey), -
    size: vec4<u32>,
}

alias F = vec2<u32>;

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> consts: array<vec2<u32>>;
@group(0) @binding(2) var<storage, read> pts: array<vec2<u32>>;
@group(0) @binding(3) var<storage, read_write> status: array<u32>;
@group(0) @binding(4) var<storage, read_write> radius: array<vec2<u32>>;
@group(0) @binding(5) var<storage, read> hostv: array<vec2<u32>>;
@group(0) @binding(6) var<storage, read_write> rows: array<vec2<u32>>;
@group(0) @binding(7) var<storage, read_write> sums: array<vec2<u32>>;

const C_FX: u32 = 0u;
const C_FY: u32 = 1u;
const C_CX: u32 = 2u;
const C_CY: u32 = 3u;
const C_SKEW: u32 = 4u;
const C_K1: u32 = 5u;
const C_K2: u32 = 6u;
const C_K3: u32 = 7u;
const C_K4: u32 = 8u;
const C_K5: u32 = 9u;
const C_K6: u32 = 10u;
const C_P1: u32 = 11u;
const C_P2: u32 = 12u;
const C_ROT: u32 = 13u;
const C_TRANS: u32 = 22u;
const C_LOSS: u32 = 25u;
const C_ONE: u32 = 26u;
const C_TWO: u32 = 27u;
const C_THREE: u32 = 28u;
const C_FIVE: u32 = 29u;
const C_SIX: u32 = 30u;
const C_SEVEN: u32 = 31u;
const C_NINE: u32 = 32u;
const C_Z_MIN: u32 = 33u;
const C_FISHEYE_JAC_MIN: u32 = 34u;
const C_E12: u32 = 35u;
const C_E24: u32 = 36u;
const C_THIRD: u32 = 37u;

const POINT_WORDS: u32 = 6u;
const ROW_WORDS: u32 = 16u;
const ENTRIES: u32 = 27u;

const LOSS_L2: u32 = 0u;
const LOSS_HUBER: u32 = 1u;
const LOSS_CAUCHY: u32 = 2u;
const LOSS_TUKEY: u32 = 3u;

const FAIL: u32 = 0u;
const OK: u32 = 1u;
const NEEDS_HOST: u32 = 2u;

fn flat64(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

fn k(i: u32) -> F {
    return consts[i];
}

fn add(a: F, b: F) -> F {
    return d_add(a, b);
}

fn sub(a: F, b: F) -> F {
    return d_sub(a, b);
}

fn mul(a: F, b: F) -> F {
    return d_mul(a, b);
}

fn div(a: F, b: F) -> F {
    return d_div(a, b);
}

// a <= b for non-NaN values.
fn le(a: F, b: F) -> bool {
    return !d_lt(b, a);
}

fn finite(a: F) -> bool {
    return d_exp(a) != 0x7ffu;
}

// `f64::max` of two non-NaN values.
fn dmax(a: F, b: F) -> F {
    if (d_lt(a, b)) {
        return b;
    }
    return a;
}

// The point in the camera frame: `R o + t`, each row summed in the order
// `m[r][0] o.x + m[r][1] o.y + m[r][2] o.z`, then `+ t`. `rotated` is `R o`.
struct Camera {
    rotated: array<F, 3>,
    p: array<F, 3>,
}

fn camera_point(i: u32) -> Camera {
    let base = i * POINT_WORDS;
    let o = array<F, 3>(pts[base], pts[base + 1u], pts[base + 2u]);
    var c: Camera;
    for (var r = 0u; r < 3u; r++) {
        let m = C_ROT + 3u * r;
        c.rotated[r] = add(add(mul(k(m), o[0]), mul(k(m + 1u), o[1])), mul(k(m + 2u), o[2]));
        c.p[r] = add(c.rotated[r], k(C_TRANS + r));
    }
    return c;
}

// `point.z.is_nan() || point.z <= 1e-9 || !x.is_finite() || !y.is_finite()`.
fn behind(c: Camera) -> bool {
    return le(c.p[2], k(C_Z_MIN)) || !finite(c.p[0]) || !finite(c.p[1]);
}

fn image_u(i: u32) -> F {
    return pts[i * POINT_WORDS + 3u];
}

fn image_v(i: u32) -> F {
    return pts[i * POINT_WORDS + 4u];
}

fn point_weight(i: u32) -> F {
    return pts[i * POINT_WORDS + 5u];
}

// ---------------------------------------------------------------- normal equations

@compute @workgroup_size(64)
fn ne_prepare(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat64(id, groups);
    if (i >= params.size.x) {
        return;
    }
    let c = camera_point(i);
    if (behind(c)) {
        status[i] = FAIL;
        return;
    }
    status[i] = OK;
    if (params.size.y == 1u) {
        let inv_z = div(k(C_ONE), c.p[2]);
        let x = mul(c.p[0], inv_z);
        let y = mul(c.p[1], inv_z);
        let r = d_sqrt(add(mul(x, x), mul(y, y)));
        // `!r.is_finite() || r <= 1e-8` keeps the near-axis series.
        if (finite(r) && !le(r, k(C_FISHEYE_JAC_MIN))) {
            status[i] = NEEDS_HOST;
            radius[i] = r;
        }
    }
}

// `distort_norm_with_jacobian`: the distorted point and its 2x2 Jacobian
// (row-major: d00, d01, d10, d11).
struct Distorted {
    x: F,
    y: F,
    d: array<F, 4>,
}

fn pinhole_with_jacobian(x: F, y: F) -> Distorted {
    let r2 = add(mul(x, x), mul(y, y));
    let r4 = mul(r2, r2);
    let r6 = mul(r4, r2);
    let numerator = add(add(add(k(C_ONE), mul(k(C_K1), r2)), mul(k(C_K2), r4)), mul(k(C_K3), r6));
    let d_numerator = add(
        add(k(C_K1), mul(mul(k(C_TWO), k(C_K2)), r2)),
        mul(mul(k(C_THREE), k(C_K3)), r4),
    );
    let denominator = add(add(add(k(C_ONE), mul(k(C_K4), r2)), mul(k(C_K5), r4)), mul(k(C_K6), r6));
    let d_denominator = add(
        add(k(C_K4), mul(mul(k(C_TWO), k(C_K5)), r2)),
        mul(mul(k(C_THREE), k(C_K6)), r4),
    );
    var radial = numerator;
    var d_radial = d_numerator;
    if (!le(d_abs(denominator), k(C_E12))) {
        radial = div(numerator, denominator);
        d_radial = div(
            sub(mul(d_numerator, denominator), mul(numerator, d_denominator)),
            mul(denominator, denominator),
        );
    }
    let two_x = mul(k(C_TWO), x);
    let two_y = mul(k(C_TWO), y);
    let xy2 = mul(two_x, y);
    var out: Distorted;
    out.x = add(add(mul(x, radial), mul(k(C_P1), xy2)), mul(k(C_P2), add(r2, mul(two_x, x))));
    out.y = add(add(mul(y, radial), mul(k(C_P1), add(r2, mul(two_y, y)))), mul(k(C_P2), xy2));
    let two_p1 = mul(k(C_TWO), k(C_P1));
    let two_p2 = mul(k(C_TWO), k(C_P2));
    let cross = add(add(mul(mul(two_x, y), d_radial), mul(two_p1, x)), mul(two_p2, y));
    out.d[0] = add(
        add(add(radial, mul(mul(two_x, x), d_radial)), mul(two_p1, y)),
        mul(mul(k(C_SIX), k(C_P2)), x),
    );
    out.d[1] = cross;
    out.d[2] = cross;
    out.d[3] = add(
        add(add(radial, mul(mul(two_y, y), d_radial)), mul(mul(k(C_SIX), k(C_P1)), y)),
        mul(two_p2, x),
    );
    return out;
}

// `fisheye_theta_d`: the value and the derivative.
fn fisheye_theta_d(theta: F) -> array<F, 2> {
    let t2 = mul(theta, theta);
    let t4 = mul(t2, t2);
    let t6 = mul(t4, t2);
    let t8 = mul(t4, t4);
    let value = mul(
        theta,
        add(add(add(add(k(C_ONE), mul(k(C_K1), t2)), mul(k(C_K2), t4)), mul(k(C_K3), t6)), mul(k(C_K4), t8)),
    );
    let derivative = add(
        add(
            add(add(k(C_ONE), mul(mul(k(C_THREE), k(C_K1)), t2)), mul(mul(k(C_FIVE), k(C_K2)), t4)),
            mul(mul(k(C_SEVEN), k(C_K3)), t6),
        ),
        mul(mul(k(C_NINE), k(C_K4)), t8),
    );
    return array<F, 2>(value, derivative);
}

fn fisheye_with_jacobian(i: u32, x: F, y: F) -> Distorted {
    let r2 = add(mul(x, x), mul(y, y));
    let r = d_sqrt(r2);
    var out: Distorted;
    if (!finite(r) || le(r, k(C_FISHEYE_JAC_MIN))) {
        let g = mul(k(C_TWO), sub(k(C_K1), k(C_THIRD)));
        let gx = mul(g, x);
        out.x = x;
        out.y = y;
        out.d[0] = add(k(C_ONE), mul(gx, x));
        out.d[1] = mul(gx, y);
        out.d[2] = mul(gx, y);
        out.d[3] = add(k(C_ONE), mul(mul(g, y), y));
        return out;
    }
    let theta = hostv[i];
    let td = fisheye_theta_d(theta);
    let scale = div(td[0], r);
    let d_scale = div(sub(mul(div(td[1], add(k(C_ONE), r2)), r), td[0]), r2);
    let g = div(d_scale, r);
    let gx = mul(g, x);
    out.x = mul(x, scale);
    out.y = mul(y, scale);
    out.d[0] = add(scale, mul(gx, x));
    out.d[1] = mul(gx, y);
    out.d[2] = mul(gx, y);
    out.d[3] = add(scale, mul(mul(g, y), y));
    return out;
}

// `robust_loss_weight(error, loss)` of a non-negative `error`.
fn loss_weight(error: F) -> F {
    let e = d_abs(error);
    let kind = params.size.z;
    if (kind == LOSS_HUBER) {
        let delta = dmax(d_abs(k(C_LOSS)), k(C_E12));
        if (le(e, delta)) {
            return k(C_ONE);
        }
        return div(delta, e);
    }
    if (kind == LOSS_CAUCHY) {
        let c = dmax(d_abs(k(C_LOSS)), k(C_E12));
        let q = div(e, c);
        return div(k(C_ONE), add(k(C_ONE), mul(q, q)));
    }
    if (kind == LOSS_TUKEY) {
        let c = dmax(d_abs(k(C_LOSS)), k(C_E12));
        if (d_lt(e, c)) {
            let q = div(e, c);
            let u = sub(k(C_ONE), mul(q, q));
            return mul(u, u);
        }
        return D_ZERO;
    }
    return k(C_ONE);
}

@compute @workgroup_size(64)
fn ne_rows(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat64(id, groups);
    if (i >= params.size.x || status[i] == FAIL) {
        return;
    }
    let c = camera_point(i);
    let inv_z = div(k(C_ONE), c.p[2]);
    let nx = mul(c.p[0], inv_z);
    let ny = mul(c.p[1], inv_z);
    var dist: Distorted;
    if (params.size.y == 1u) {
        dist = fisheye_with_jacobian(i, nx, ny);
    } else {
        dist = pinhole_with_jacobian(nx, ny);
    }
    // `project_normalized`.
    let pu = add(add(mul(k(C_FX), dist.x), mul(k(C_SKEW), dist.y)), k(C_CX));
    let pv = add(mul(k(C_FY), dist.y), k(C_CY));
    // d(normalized)/d(point), d(pixel)/d(distorted).
    var n = array<array<F, 3>, 2>(
        array<F, 3>(inv_z, D_ZERO, mul(d_neg(nx), inv_z)),
        array<F, 3>(D_ZERO, inv_z, mul(d_neg(ny), inv_z)),
    );
    var kd = array<array<F, 2>, 2>(
        array<F, 2>(
            add(mul(k(C_FX), dist.d[0]), mul(k(C_SKEW), dist.d[2])),
            add(mul(k(C_FX), dist.d[1]), mul(k(C_SKEW), dist.d[3])),
        ),
        array<F, 2>(mul(k(C_FY), dist.d[2]), mul(k(C_FY), dist.d[3])),
    );
    var jp: array<array<F, 3>, 2>;
    for (var row = 0u; row < 2u; row++) {
        for (var col = 0u; col < 3u; col++) {
            jp[row][col] = add(mul(kd[row][0], n[0][col]), mul(kd[row][1], n[1][col]));
        }
    }
    var r = array<F, 2>(sub(image_u(i), pu), sub(image_v(i), pv));
    let weight = mul(
        point_weight(i),
        loss_weight(d_sqrt(add(mul(r[0], r[0]), mul(r[1], r[1])))),
    );
    let q = c.rotated;
    var d_rot = array<array<F, 3>, 3>(
        array<F, 3>(D_ZERO, q[2], d_neg(q[1])),
        array<F, 3>(d_neg(q[2]), D_ZERO, q[0]),
        array<F, 3>(q[1], d_neg(q[0]), D_ZERO),
    );
    let base = i * ROW_WORDS;
    for (var row = 0u; row < 2u; row++) {
        for (var col = 0u; col < 3u; col++) {
            rows[base + 7u * row + col] = add(
                add(mul(jp[row][0], d_rot[0][col]), mul(jp[row][1], d_rot[1][col])),
                mul(jp[row][2], d_rot[2][col]),
            );
            rows[base + 7u * row + 3u + col] = jp[row][col];
        }
        rows[base + 7u * row + 6u] = r[row];
    }
    rows[base + 14u] = weight;
}

// Entry `e` of the sums: `normal[a][b]` (b >= a, row by row) for e < 21,
// `gradient[e - 21]` after; the last invocation writes whether any point
// failed.
@compute @workgroup_size(32)
fn ne_sums(@builtin(local_invocation_index) e: u32) {
    let n = params.size.x;
    if (e == ENTRIES) {
        var failed = 0u;
        for (var i = 0u; i < n; i++) {
            if (status[i] == FAIL) {
                failed = 1u;
            }
        }
        sums[ENTRIES] = vec2<u32>(failed, 0u);
        return;
    }
    if (e > ENTRIES) {
        return;
    }
    var a = 0u;
    var b = 6u;
    if (e < 21u) {
        var left = e;
        var width = 6u;
        while (left >= width) {
            left -= width;
            width -= 1u;
            a += 1u;
        }
        b = a + left;
    } else {
        a = e - 21u;
    }
    var sum = D_ZERO;
    for (var i = 0u; i < n; i++) {
        if (status[i] == FAIL) {
            break;
        }
        let base = i * ROW_WORDS;
        let term = add(
            mul(rows[base + a], rows[base + b]),
            mul(rows[base + 7u + a], rows[base + 7u + b]),
        );
        sum = add(sum, mul(rows[base + 14u], term));
    }
    sums[e] = sum;
}

// ---------------------------------------------------------------- robust cost

@compute @workgroup_size(64)
fn rc_prepare(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat64(id, groups);
    if (i >= params.size.x) {
        return;
    }
    let c = camera_point(i);
    if (behind(c)) {
        status[i] = FAIL;
        return;
    }
    status[i] = OK;
    if (params.size.y == 1u) {
        let x = div(c.p[0], c.p[2]);
        let y = div(c.p[1], c.p[2]);
        let r = d_sqrt(add(mul(x, x), mul(y, y)));
        // `!r.is_finite() || r <= 1e-12` passes the point through.
        if (finite(r) && !le(r, k(C_E12))) {
            status[i] = NEEDS_HOST;
            radius[i] = r;
        }
    }
}

// `RobustLoss::evaluate(s)[0]`; for the Cauchy loss the argument `s / c^2`
// of its `ln_1p`.
fn rho_or_argument(s: F) -> F {
    let kind = params.size.z;
    if (kind == LOSS_HUBER) {
        let delta = dmax(d_abs(k(C_LOSS)), k(C_E12));
        let e = d_sqrt(s);
        if (le(e, delta)) {
            return s;
        }
        return sub(mul(mul(k(C_TWO), delta), e), mul(delta, delta));
    }
    if (kind == LOSS_CAUCHY) {
        let c2 = dmax(mul(k(C_LOSS), k(C_LOSS)), k(C_E24));
        return div(s, c2);
    }
    if (kind == LOSS_TUKEY) {
        let c2 = dmax(mul(k(C_LOSS), k(C_LOSS)), k(C_E24));
        let third = div(c2, k(C_THREE));
        if (d_lt(s, c2)) {
            let u = sub(k(C_ONE), div(s, c2));
            return mul(third, sub(k(C_ONE), mul(mul(u, u), u)));
        }
        return third;
    }
    return s;
}

@compute @workgroup_size(64)
fn rc_point(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat64(id, groups);
    if (i >= params.size.x || status[i] == FAIL) {
        return;
    }
    let c = camera_point(i);
    var x = div(c.p[0], c.p[2]);
    var y = div(c.p[1], c.p[2]);
    if (params.size.y == 1u) {
        if (status[i] == NEEDS_HOST) {
            let r = radius[i];
            let theta = hostv[i];
            let t2 = mul(theta, theta);
            let t4 = mul(t2, t2);
            let t6 = mul(t4, t2);
            let t8 = mul(t4, t4);
            let theta_d = mul(
                theta,
                add(add(add(add(k(C_ONE), mul(k(C_K1), t2)), mul(k(C_K2), t4)), mul(k(C_K3), t6)), mul(k(C_K4), t8)),
            );
            let scale = div(theta_d, r);
            x = mul(x, scale);
            y = mul(y, scale);
        }
    } else {
        let r2 = add(mul(x, x), mul(y, y));
        let r4 = mul(r2, r2);
        let r6 = mul(r4, r2);
        let numerator = add(add(add(k(C_ONE), mul(k(C_K1), r2)), mul(k(C_K2), r4)), mul(k(C_K3), r6));
        let denominator = add(add(add(k(C_ONE), mul(k(C_K4), r2)), mul(k(C_K5), r4)), mul(k(C_K6), r6));
        var radial = numerator;
        if (!le(d_abs(denominator), k(C_E12))) {
            radial = div(numerator, denominator);
        }
        let xy2 = mul(mul(k(C_TWO), x), y);
        let xt = add(mul(k(C_P1), xy2), mul(k(C_P2), add(r2, mul(mul(k(C_TWO), x), x))));
        let yt = add(mul(k(C_P1), add(r2, mul(mul(k(C_TWO), y), y))), mul(k(C_P2), xy2));
        x = add(mul(x, radial), xt);
        y = add(mul(y, radial), yt);
    }
    let pu = add(add(mul(k(C_FX), x), mul(k(C_SKEW), y)), k(C_CX));
    let pv = add(mul(k(C_FY), y), k(C_CY));
    if (!finite(pu) || !finite(pv)) {
        status[i] = FAIL;
        return;
    }
    let du = sub(pu, image_u(i));
    let dv = sub(pv, image_v(i));
    let squared = add(mul(du, du), mul(dv, dv));
    rows[2u * i] = squared;
    rows[2u * i + 1u] = rho_or_argument(squared);
}

// The cost and the plain sum of squares in the CPU's order; for the Cauchy
// loss `rho = c^2 ln_1p(s / c^2)` with the host's `ln_1p` in slot 4.
@compute @workgroup_size(1)
fn rc_sum() {
    let n = params.size.x;
    var sum = D_ZERO;
    var sum_sq = D_ZERO;
    var failed = 0u;
    let cauchy = params.size.z == LOSS_CAUCHY;
    let c2 = dmax(mul(k(C_LOSS), k(C_LOSS)), k(C_E24));
    for (var i = 0u; i < n; i++) {
        if (status[i] == FAIL) {
            failed = 1u;
            break;
        }
        var rho = rows[2u * i + 1u];
        if (cauchy) {
            rho = mul(c2, hostv[i]);
        }
        sum = add(sum, mul(point_weight(i), rho));
        sum_sq = add(sum_sq, rows[2u * i]);
    }
    sums[0] = sum;
    sums[1] = sum_sq;
    sums[2] = vec2<u32>(failed, 0u);
}
