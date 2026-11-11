// The one-byte luma plane of the ArUco decode and corner refinement
// kernels (`gpu::aruco`), with Rust's f32 semantics where the CPU relies on
// them, and the refiner's line passes. Concatenated after exact.wgsl,
// exact_fma.wgsl, wide.wgsl and aruco_libm.wgsl; the including shader
// declares `luma` (the plane's bytes, four to a word, tight rows) and
// a `plane()` of (width, height).
//
// Every float operation is the CPU's, rounded on its own: products through
// `exact_mul`, quotients and roots through `exact_div` and `exact_sqrt`,
// `mul_add` through `exact_fma`, and every add whose order matters through
// `exact_keep`. Literals are f32 (`0.7f` is Rust's `0.7f32`); no float
// constant expression is folded, since WGSL folds those in higher precision.

// ---------------------------------------------------------------- Rust f32

fn rs_is_nan(x: f32) -> bool {
    return (bitcast<u32>(x) & 0x7fffffffu) > 0x7f800000u;
}

fn rs_is_finite(x: f32) -> bool {
    return (bitcast<u32>(x) & 0x7f800000u) != 0x7f800000u;
}

fn rs_abs(x: f32) -> f32 {
    return bitcast<f32>(bitcast<u32>(x) & 0x7fffffffu);
}

fn rs_neg(x: f32) -> f32 {
    return bitcast<f32>(bitcast<u32>(x) ^ 0x80000000u);
}

// `f32::round`: half away from zero; NaN and infinities unchanged.
fn rs_round(x: f32) -> f32 {
    if (!rs_is_finite(x) || rs_abs(x) >= 8388608.0f) {
        return x;
    }
    let t = trunc(x);
    let d = exact_keep(rs_abs(exact_keep(x - t)));
    if (d >= 0.5f) {
        return exact_keep(t + select(-1.0f, 1.0f, bitcast<u32>(x) < 0x80000000u));
    }
    // trunc keeps the sign of a negative fraction's zero.
    return t;
}

// `x as i32`: toward zero, saturating, NaN to 0.
fn rs_i32(x: f32) -> i32 {
    if (rs_is_nan(x)) {
        return 0i;
    }
    if (x >= 2147483648.0f) {
        return 2147483647i;
    }
    if (x <= -2147483648.0f) {
        return -2147483647i - 1i;
    }
    return i32(x);
}

// `x as usize` for the counts the kernels take: toward zero, saturating
// at 0 and at u32::MAX, NaN to 0.
fn rs_usize(x: f32) -> u32 {
    if (rs_is_nan(x) || x <= 0.0f) {
        return 0u;
    }
    if (x >= 4294967296.0f) {
        return 0xffffffffu;
    }
    return u32(x);
}

// `a.min(b)` and `a.max(b)`: a NaN operand yields the other.
fn rs_min(a: f32, b: f32) -> f32 {
    if (rs_is_nan(a)) {
        return b;
    }
    if (rs_is_nan(b)) {
        return a;
    }
    return select(b, a, a < b);
}

fn rs_max(a: f32, b: f32) -> f32 {
    if (rs_is_nan(a)) {
        return b;
    }
    if (rs_is_nan(b)) {
        return a;
    }
    return select(b, a, a > b);
}

// `x.clamp(lo, hi)` (lo <= hi): NaN stays NaN.
fn rs_clamp(x: f32, lo: f32, hi: f32) -> f32 {
    if (x < lo) {
        return lo;
    }
    if (x > hi) {
        return hi;
    }
    return x;
}

fn rs_hypot(x: f32, y: f32) -> f32 {
    return bitcast<f32>(lm_hypotf(bitcast<u32>(x), bitcast<u32>(y)));
}

// `a.mul_add(1.0 - t, b * t)`, the lerp of the decode samplers.
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    return exact_fma(a, exact_keep(1.0f - t), exact_mul(b, t));
}

// `(a - b).hypot(...)` of two points.
fn distance(a: vec2<f32>, b: vec2<f32>) -> f32 {
    return rs_hypot(exact_keep(a.x - b.x), exact_keep(a.y - b.y));
}

// ---------------------------------------------------------------- plane

fn plane_byte(x: u32, y: u32) -> u32 {
    let i = y * plane().x + x;
    return (luma[i >> 2u] >> ((i & 3u) * 8u)) & 0xffu;
}

fn plane_clamped(x: i32, y: i32) -> u32 {
    let size = plane();
    let cx = u32(clamp(x, 0i, i32(size.x) - 1i));
    let cy = u32(clamp(y, 0i, i32(size.y) - 1i));
    return plane_byte(cx, cy);
}

// `StridedLuma::mean3x3`: the rounded 3x3 mean, edges clamped (the
// interior and lane forms read the same value).
fn mean3x3(sx: i32, sy: i32) -> u32 {
    var sum = 0u;
    for (var dy = -1i; dy <= 1i; dy++) {
        for (var dx = -1i; dx <= 1i; dx++) {
            sum += plane_clamped(sx + dx, sy + dy);
        }
    }
    return (sum + 4u) / 9u;
}

// `StridedLuma::bilinear`: clamped to the plane, not rounded.
fn plane_bilinear(x_in: f32, y_in: f32) -> f32 {
    let size = plane();
    let max_x = f32(size.x - 1u);
    let max_y = f32(size.y - 1u);
    let x = rs_clamp(x_in, 0.0f, max_x);
    let y = rs_clamp(y_in, 0.0f, max_y);
    let x0 = rs_usize(x);
    let y0 = rs_usize(y);
    let fx = exact_keep(x - f32(x0));
    let fy = exact_keep(y - f32(y0));
    let x1 = min(x0 + 1u, size.x - 1u);
    let y1 = min(y0 + 1u, size.y - 1u);
    return bilinear_taps(f32(plane_byte(x0, y0)), f32(plane_byte(x1, y0)), f32(plane_byte(x0, y1)), f32(plane_byte(x1, y1)), fx, fy);
}

fn bilinear_taps(p00: f32, p10: f32, p01: f32, p11: f32, fx: f32, fy: f32) -> f32 {
    let top = exact_keep(exact_mul(exact_keep(p10 - p00), fx) + p00);
    let bottom = exact_keep(exact_mul(exact_keep(p11 - p01), fx) + p01);
    return exact_keep(exact_mul(exact_keep(bottom - top), fy) + top);
}

// A cell read at its exact centre: the bilinear luma rounded into a byte.
fn point_cell(x: f32, y: f32) -> u32 {
    return u32(rs_i32(rs_clamp(rs_round(plane_bilinear(x, y)), 0.0f, 255.0f)));
}

// `StridedLuma::segment_is_interior`.
fn segment_is_interior(a: vec2<f32>, b: vec2<f32>) -> bool {
    let size = plane();
    let hx = exact_keep(f32(size.x - 1u) - 0.01f);
    let hy = exact_keep(f32(size.y - 1u) - 0.01f);
    return a.x >= 0.01f && a.y >= 0.01f && a.x <= hx && a.y <= hy && b.x >= 0.01f && b.y >= 0.01f && b.x <= hx && b.y <= hy;
}

// `x * 65536` rounded to an integer (|x| < 2^15, so it fits an i32).
fn fixed16(x: f32) -> i32 {
    return rs_i32(rs_round(exact_mul(x, 65536.0f)));
}

// Sample `j` of `StridedLuma::bilinear_interior_steps` from `start` in
// `step`s: a 16.16 walk, the taps unclamped.
fn plane_step(x16: i32, y16: i32) -> f32 {
    let x0 = u32(x16 >> 16u);
    let y0 = u32(y16 >> 16u);
    let fx = exact_mul(f32(u32(x16) & 0xffffu), 1.52587890625e-5f);
    let fy = exact_mul(f32(u32(y16) & 0xffffu), 1.52587890625e-5f);
    return bilinear_taps(f32(plane_byte(x0, y0)), f32(plane_byte(x0 + 1u, y0)), f32(plane_byte(x0, y0 + 1u)), f32(plane_byte(x0 + 1u, y0 + 1u)), fx, fy);
}

// ---------------------------------------------------------------- line passes

// The refiner's profile along a side's normal: `values` holds its samples.
var<private> profile: array<f32, 64>;

// Edge points of the side being fit, and their weights.
var<private> side_points: array<vec2<f32>, 64>;
var<private> side_weights: array<f32, 64>;

const PASS_WIDE: u32 = 0u;
const PASS_PEAK: u32 = 1u;
const PASS_CENTROID: u32 = 2u;

// The `n`-sample profile of `edge_offset` at `p` along `normal`, `radius`
// either side, into `profile`.
fn sample_profile(p: vec2<f32>, normal: vec2<f32>, radius: f32, n: u32) {
    let start = vec2<f32>(exact_keep(p.x - exact_mul(normal.x, radius)), exact_keep(p.y - exact_mul(normal.y, radius)));
    let step = vec2<f32>(exact_mul(normal.x, 0.5f), exact_mul(normal.y, 0.5f));
    let last = f32(n - 1u);
    let end = vec2<f32>(exact_keep(exact_mul(step.x, last) + start.x), exact_keep(exact_mul(step.y, last) + start.y));
    if (segment_is_interior(start, end)) {
        var x = fixed16(start.x);
        var y = fixed16(start.y);
        let dx = fixed16(step.x);
        let dy = fixed16(step.y);
        for (var j = 0u; j < n; j++) {
            profile[j] = plane_step(x, y);
            x += dx;
            y += dy;
        }
    } else {
        for (var j = 0u; j < n; j++) {
            let s = f32(j);
            profile[j] = plane_bilinear(exact_keep(exact_mul(step.x, s) + start.x), exact_keep(exact_mul(step.y, s) + start.y));
        }
    }
}

fn gradient_at(g: u32) -> f32 {
    return exact_keep(profile[g + 2u] - profile[g]);
}

// `edge_offset` of the peak passes: the strongest step's sub-sample
// offset along `normal` (x), or a miss (y = 0).
fn edge_offset_peak(p: vec2<f32>, normal: vec2<f32>, radius: f32, min_step: f32) -> vec2<f32> {
    let n = min(rs_usize(exact_div(exact_mul(2.0f, radius), 0.5f)) + 1u, 64u);
    if (n < 3u) {
        return vec2<f32>(0.0f, 0.0f);
    }
    sample_profile(p, normal, radius, n);
    let len = n - 2u;
    var best = 0u;
    var peak = gradient_at(0u);
    for (var g = 1u; g < len; g++) {
        let value = gradient_at(g);
        if (value >= peak) {
            peak = value;
            best = g;
        }
    }
    if (rs_is_nan(peak) || peak < min_step) {
        return vec2<f32>(0.0f, 0.0f);
    }
    var shift = 0.0f;
    if (best > 0u && best + 1u < len) {
        let left = gradient_at(best - 1u);
        let right = gradient_at(best + 1u);
        let denom = exact_keep(exact_keep(left - exact_mul(2.0f, peak)) + right);
        if (rs_abs(denom) > 1.1920929e-7f) {
            shift = rs_clamp(exact_div(exact_mul(0.5f, exact_keep(left - right)), denom), -0.5f, 0.5f);
        }
    }
    let at = exact_keep(rs_neg(radius) + exact_mul(f32(best + 1u), 0.5f));
    return vec2<f32>(exact_keep(at + exact_mul(shift, 0.5f)), 1.0f);
}

// A fitted line: a point on it (xy) and its unit direction (zw).
fn fit_line(count: u32) -> vec4<f32> {
    var total = 0.0f;
    var sum_x = 0.0f;
    var sum_y = 0.0f;
    for (var i = 0u; i < count; i++) {
        let w = side_weights[i];
        total = exact_keep(total + w);
        sum_x = exact_keep(sum_x + exact_mul(w, side_points[i].x));
        sum_y = exact_keep(sum_y + exact_mul(w, side_points[i].y));
    }
    let mean = vec2<f32>(exact_div(sum_x, total), exact_div(sum_y, total));
    var sxx = 0.0f;
    var sxy = 0.0f;
    var syy = 0.0f;
    for (var i = 0u; i < count; i++) {
        let w = side_weights[i];
        let dx = exact_keep(side_points[i].x - mean.x);
        let dy = exact_keep(side_points[i].y - mean.y);
        sxx = exact_keep(sxx + exact_mul(exact_mul(w, dx), dx));
        sxy = exact_keep(sxy + exact_mul(exact_mul(w, dx), dy));
        syy = exact_keep(syy + exact_mul(exact_mul(w, dy), dy));
    }
    let a = lm_atan2f(bitcast<u32>(exact_mul(2.0f, sxy)), bitcast<u32>(exact_keep(sxx - syy)));
    let angle = exact_mul(0.5f, bitcast<f32>(a));
    // Sine then cosine from one call site (the kernels inline every call).
    var sin_cos: array<f32, 2>;
    for (var k = 0u; k < 2u; k++) {
        sin_cos[k] = bitcast<f32>(lm_sincosf(bitcast<u32>(angle), k == 0u));
    }
    return vec4<f32>(mean, sin_cos[1], sin_cos[0]);
}

// `intersect`: the crossing of two lines (xy), or none (z = 0).
fn intersect(first: vec4<f32>, second: vec4<f32>) -> vec3<f32> {
    let cross = exact_keep(exact_mul(first.z, second.w) - exact_mul(first.w, second.z));
    if (rs_is_nan(cross) || rs_abs(cross) < 1.0e-3f) {
        return vec3<f32>(0.0f, 0.0f, 0.0f);
    }
    let qx = exact_keep(second.x - first.x);
    let qy = exact_keep(second.y - first.y);
    let t = exact_div(exact_keep(exact_mul(qx, second.w) - exact_mul(qy, second.z)), cross);
    return vec3<f32>(exact_keep(exact_mul(first.z, t) + first.x), exact_keep(exact_mul(first.w, t) + first.y), 1.0f);
}

// The refiner settings (`CornerRefinerConfig`) as the kernels pass them.
struct RefineConfig {
    search_rate: f32,
    min_radius: f32,
    max_radius: f32,
    polish_radius: f32,
    min_step: f32,
    max_side_samples: u32,
}

// `refine_pass` of a Wide (`density` edge points per pixel of side) or
// Peak (`radius`) pass on `corners`: the refined corners, `ok` false where
// the pass fails.
struct Corners {
    c: array<vec2<f32>, 4>,
    ok: bool,
}

fn refine_line_pass(corners: array<vec2<f32>, 4>, kind: u32, arg: f32, config: RefineConfig) -> Corners {
    var out: Corners;
    out.c = corners;
    out.ok = false;
    let max_samples = clamp(config.max_side_samples, 4u, 64u);
    let cx = exact_mul(exact_keep(exact_keep(exact_keep(corners[0].x + corners[1].x) + corners[2].x) + corners[3].x), 0.25f);
    let cy = exact_mul(exact_keep(exact_keep(exact_keep(corners[0].y + corners[1].y) + corners[2].y) + corners[3].y), 0.25f);
    var max_radius = 0.0f;
    var lines: array<vec4<f32>, 4>;
    for (var side = 0u; side < 4u; side++) {
        let a = corners[side];
        let b = corners[(side + 1u) % 4u];
        let length = distance(a, b);
        if (rs_is_nan(length) || length < 8.0f) {
            return out;
        }
        let bx = exact_keep(b.x - a.x);
        let by = exact_keep(b.y - a.y);
        let dir = vec2<f32>(exact_div(bx, length), exact_div(by, length));
        var normal = vec2<f32>(rs_neg(dir.y), dir.x);
        let mid = vec2<f32>(exact_mul(exact_keep(a.x + b.x), 0.5f), exact_mul(exact_keep(a.y + b.y), 0.5f));
        let facing = exact_keep(exact_mul(exact_keep(mid.x - cx), normal.x) + exact_mul(exact_keep(mid.y - cy), normal.y));
        if (facing < 0.0f) {
            normal = vec2<f32>(rs_neg(normal.x), rs_neg(normal.y));
        }
        var side_radius = arg;
        if (kind == PASS_WIDE) {
            side_radius = rs_clamp(exact_mul(config.search_rate, length), config.min_radius, config.max_radius);
        }
        side_radius = rs_min(side_radius, 15.75f);
        max_radius = rs_max(max_radius, side_radius);
        var samples: u32;
        if (kind == PASS_WIDE) {
            samples = clamp(rs_usize(exact_mul(length, arg)), 4u, max_samples);
        } else {
            samples = clamp(rs_usize(exact_div(length, 2.0f)), 4u, max_samples);
        }
        let span = exact_keep(0.7f);
        let first = exact_mul(exact_keep(1.0f - span), 0.5f);
        var count = 0u;
        for (var k = 0u; k < samples; k++) {
            let t = exact_keep(first + exact_div(exact_mul(span, f32(k)), f32(samples - 1u)));
            let p = vec2<f32>(exact_keep(exact_mul(bx, t) + a.x), exact_keep(exact_mul(by, t) + a.y));
            let edge = edge_offset_peak(p, normal, side_radius, config.min_step);
            if (edge.y != 0.0f) {
                side_points[count] = vec2<f32>(exact_keep(exact_mul(normal.x, edge.x) + p.x), exact_keep(exact_mul(normal.y, edge.x) + p.y));
                side_weights[count] = 1.0f;
                count += 1u;
            }
        }
        if (count < samples / 2u + 1u) {
            return out;
        }
        lines[side] = fit_line(count);
    }
    var refined: array<vec2<f32>, 4>;
    for (var corner = 0u; corner < 4u; corner++) {
        let point = intersect(lines[(corner + 3u) % 4u], lines[corner]);
        if (point.z == 0.0f) {
            return out;
        }
        refined[corner] = point.xy;
        if (distance(point.xy, corners[corner]) > exact_mul(2.0f, max_radius)) {
            return out;
        }
    }
    out.c = refined;
    out.ok = true;
    return out;
}

// `refine_corners`, the decoder's corner retry: a Wide pass of 0.5 edge
// points per pixel and, unless `polish_radius` is 0, one Peak polish of
// 1.5 px that keeps the first pass where it fails. One call site of the
// pass for both (the kernels inline every call).
fn refine_corners(corners: array<vec2<f32>, 4>, config: RefineConfig) -> Corners {
    var current: Corners;
    current.c = corners;
    current.ok = false;
    for (var stage = 0u; stage < 2u; stage++) {
        if (stage == 1u && !(config.polish_radius > 0.0f)) {
            break;
        }
        let next = refine_line_pass(current.c, select(PASS_PEAK, PASS_WIDE, stage == 0u), select(1.5f, 0.5f, stage == 0u), config);
        if (stage == 0u && !next.ok) {
            return next;
        }
        if (next.ok) {
            current = next;
        }
    }
    return current;
}
