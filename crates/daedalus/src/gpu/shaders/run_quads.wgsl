// `contour.runs`, the quad stage (eidos_contour's quad extractor on each
// traced contour), after exact.wgsl, wide.wgsl and contour_analysis.wgsl,
// whose bindings and helpers it shares: one invocation per contour.
//
// Each contour comes with six point lists in `pts` (an (offset, length) pair
// each in `contours`): the contour, its convex hull, its Douglas-Peucker
// approximation, that approximation's convex hull, and the Douglas-Peucker
// approximation of that hull and of the hull reversed (all from
// `GpuContourAnalysis`). `quads` takes the CPU's route: the point and
// bounds gates, the four-point contour's hull, the Douglas-Peucker quad with
// the hull fallback (the hull in the contour's winding by the signed areas,
// the quad started at the corner the contour reaches first, the fill check
// below 16 px), the area and convexity tests, and the candidate's area,
// perimeter and score.
//
// `paths` holds the settings (min points, min width, min height, hull
// fallback side, Douglas-Peucker on) and then each contour's bounds width
// and height; `results` takes QUAD_WORDS words per contour: accepted (1),
// the corners (f32 x, y), area, perimeter, score.

const LISTS: u32 = 6u;
const QUAD_WORDS: u32 = 12u;
const SETTINGS: u32 = 8u;
const SMALL_HULL_FALLBACK_SIDE: u32 = 16u;
const FALLBACK_OFF: u32 = 0u;
const FALLBACK_ON: u32 = 1u;
const FALLBACK_FILLED: u32 = 2u;

fn list(c: u32, k: u32) -> vec2<u32> {
    return contours[c * LISTS + k];
}

// The sign of the CPU's `cross(a, b, c)` (exact differences, i128
// products): -1, 0 or 1.
fn cross_sign(a: vec2<i32>, b: vec2<i32>, c: vec2<i32>) -> i32 {
    let l = diff_product(signed_diff(b.x, a.x), signed_diff(c.y, a.y));
    let r = diff_product(signed_diff(b.y, a.y), signed_diff(c.x, a.x));
    if (all(l == r)) {
        return 0;
    }
    if (l.x != r.x) {
        return select(1, -1, l.x == 1u);
    }
    // Same sign: the larger magnitude decides, flipped when negative.
    let greater = !u64_le(l.yz, r.yz);
    return select(-1, 1, greater != (l.x == 1u));
}

// Twice the signed area of the points of `r`, the CPU's `signed_area2`:
// i64 terms summed in i128 (the sum's order does not matter).
fn signed_area2(r: vec2<u32>) -> vec4<u32> {
    var sum = vec4<u32>(0u);
    for (var i = 0u; i < r.y; i++) {
        let a = pts[r.x + i];
        let b = pts[r.x + (i + 1u) % r.y];
        sum = u128_add(sum, i128_of(mul_i64(a.x, b.y)));
        sum = u128_sub(sum, i128_of(mul_i64(b.x, a.y)));
    }
    return sum;
}

fn i128_negative(v: vec4<u32>) -> bool {
    return (v.w & SIGN) != 0u;
}

fn abs_to_f32(v: vec4<u32>) -> f32 {
    var m = v;
    if (i128_negative(m)) {
        m = u128_sub(vec4<u32>(0u), m);
    }
    return u128_to_f32(m);
}

// `polygon_area` of four points (an i128 sum).
fn quad_area(q: array<vec2<i32>, 4>) -> f32 {
    var sum = vec4<u32>(0u);
    for (var i = 0u; i < 4u; i++) {
        let a = q[i];
        let b = q[(i + 1u) % 4u];
        sum = u128_add(sum, i128_of(mul_i64(a.x, b.y)));
        sum = u128_sub(sum, i128_of(mul_i64(b.x, a.y)));
    }
    return abs_to_f32(sum) * 0.5;
}

// `polygon_is_convex` of four points.
fn quad_convex(q: array<vec2<i32>, 4>) -> bool {
    var sign = 0;
    for (var i = 0u; i < 4u; i++) {
        let current = cross_sign(q[i], q[(i + 1u) % 4u], q[(i + 2u) % 4u]);
        if (current == 0) {
            continue;
        }
        if (sign == 0) {
            sign = current;
        } else if (sign != current) {
            return false;
        }
    }
    return sign != 0;
}

// `quad_candidate_from_hull_points` of four points into `results`.
fn emit(c: u32, q: array<vec2<i32>, 4>) {
    let area = quad_area(q);
    if (!(area > 1.1920929e-7)) {
        return;
    }
    var perimeter = 0.0;
    for (var i = 1u; i < 4u; i++) {
        perimeter = exact_keep(perimeter + edge(q[i - 1u], q[i]));
    }
    perimeter = exact_keep(perimeter + edge(q[3], q[0]));
    let x0 = i2f(q[0].x);
    let y0 = i2f(q[0].y);
    var min_x = x0;
    var max_x = x0;
    var min_y = y0;
    var max_y = y0;
    let out = c * QUAD_WORDS;
    for (var i = 0u; i < 4u; i++) {
        let x = i2f(q[i].x);
        let y = i2f(q[i].y);
        min_x = min(min_x, x);
        max_x = max(max_x, x);
        min_y = min(min_y, y);
        max_y = max(max_y, y);
        results[out + 1u + 2u * i] = bitcast<u32>(x);
        results[out + 2u + 2u * i] = bitcast<u32>(y);
    }
    let width = exact_keep(max_x - min_x);
    let height = exact_keep(max_y - min_y);
    var extent = 0.0;
    if (width > 0.0 && height > 0.0) {
        extent = exact_div(area, exact_mul(width, height));
    }
    results[out + 9u] = bitcast<u32>(area);
    results[out + 10u] = bitcast<u32>(perimeter);
    results[out + 11u] = bitcast<u32>(clamp(extent, 0.0, 1.0));
    results[out] = 1u;
}

fn four(r: vec2<u32>) -> array<vec2<i32>, 4> {
    return array<vec2<i32>, 4>(pts[r.x], pts[r.x + 1u], pts[r.x + 2u], pts[r.x + 3u]);
}

@compute @workgroup_size(64)
fn quads(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = bitcast<f32>(params.round.w);
    let c = flat64(id, groups);
    if (c >= params.size.x) {
        return;
    }
    results[c * QUAD_WORDS] = 0u;
    let contour = list(c, 0u);
    let n = contour.y;
    let box_width = paths[SETTINGS + 2u * c];
    let box_height = paths[SETTINGS + 2u * c + 1u];
    if (n < paths[0] || box_width < paths[1] || box_height < paths[2]) {
        return;
    }
    if (n == 4u || paths[4] == 0u) {
        // The contour's hull, when it has four points.
        let hull = list(c, 1u);
        if (hull.y == 4u) {
            emit(c, four(hull));
        }
        return;
    }
    let dp = list(c, 2u);
    var q = array<vec2<i32>, 4>();
    var count = dp.y;
    if (count == 4u) {
        q = four(dp);
    }
    let side = max(box_width, box_height);
    var fallback = FALLBACK_ON;
    if (paths[3] == 0u || side < paths[3]) {
        fallback = FALLBACK_OFF;
    } else if (side < SMALL_HULL_FALLBACK_SIDE) {
        fallback = FALLBACK_FILLED;
    }
    if (fallback != FALLBACK_OFF && count >= 5u && count <= 8u) {
        let hull = list(c, 3u);
        if (hull.y >= 4u) {
            // The hull is counter-clockwise; follow the contour's winding.
            let reversed = i128_negative(signed_area2(contour)) != i128_negative(signed_area2(hull));
            let quad = list(c, select(4u, 5u, reversed));
            if (quad.y == 4u) {
                let corners = four(quad);
                var first = 0u;
                var found = false;
                for (var i = 0u; i < n && !found; i++) {
                    let p = pts[contour.x + i];
                    for (var k = 0u; k < 4u; k++) {
                        if (all(corners[k] == p)) {
                            first = k;
                            found = true;
                            break;
                        }
                    }
                }
                for (var k = 0u; k < 4u; k++) {
                    q[k] = corners[(k + first) % 4u];
                }
                count = 4u;
            }
        }
        if (fallback == FALLBACK_FILLED && count == 4u) {
            let enclosed = abs_to_f32(signed_area2(contour)) * 0.5;
            if (enclosed < exact_mul(0.88, quad_area(q))) {
                count = 0u;
            }
        }
    }
    if (count != 4u || !(quad_area(q) > 1.1920929e-7) || !quad_convex(q)) {
        return;
    }
    emit(c, q);
}
