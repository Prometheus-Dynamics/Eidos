// `contour.analysis` (eidos_contour's polygon_perimeter, polygon_area,
// convex_hull_into and approximate_contour_douglas_peucker_into) on the GPU,
// after exact.wgsl and wide.wgsl, over a batch of contours (points
// concatenated, each contour an (offset, length) pair).
//
// - `perimeter`, `area`: one invocation per contour, the CPU's sums in its
//   order (unfused f32 edge lengths from the exact differences; exact
//   cross products summed in i128, whose magnitude rounds to f32 and
//   halves).
// - The hull: `hull_keys` and `hull_pad` key every point (contour, x, y),
//   `hull_sort` sorts them (bitonic), and `hull_chain` runs the CPU's
//   monotone chain per contour over its sorted, deduplicated points.
// - Douglas-Peucker: `dp_prepare` gives each contour its point count (the
//   closing duplicate dropped), its epsilon and route, and for a closed one
//   the CPU's farthest extreme pair. The host lays out one path per open
//   contour and two per closed one (start to end, end round to start), and
//   `dp_layout` maps each path position to its point. The recursion runs as
//   rounds over segments: `dp_far` gives every active segment its farthest
//   interior point (the CPU's f32 arithmetic and first-maximum rule) or
//   none, `dp_split` splits each segment at it (each position writes only
//   its own words, ping-pong halves), until no segment is active
//   (`dp_pending_*`). The kept positions (segment starts) are compacted in
//   order (`scan_*`, `dp_emit`, `dp_counts`).
//
// Slots (binding = slot + 1): 0 points, 1 contours, 2 per-contour results,
// 3 hull keys, 4 hull (lower chain, then the hull), 5 upper chains, 6 DP
// contour info (5 words), 7 paths (6 words), 8 positions (point, path), 9
// segment starts, 10 segment ends, 11 active flags (two halves each), 12
// farthest points, 13 misc (pending, partials), 14 exclusive prefix, 15
// block sums, 16 output points, 17 per-path counts.

struct Params {
    // contours, paths, positions, closed (1)
    size: vec4<u32>,
    // epsilon policy (0 absolute, 1 perimeter fraction), epsilon bits, fraction bits, min bits
    eps: vec4<u32>,
    // bitonic k, bitonic j, padded length, points
    sort: vec4<u32>,
    // scan block count, scan length, -, -
    scan: vec4<u32>,
    // round parity, partial blocks, -, exact zero bits
    round: vec4<u32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> pts: array<vec2<i32>>;
@group(0) @binding(2) var<storage, read> contours: array<vec2<u32>>;
@group(0) @binding(3) var<storage, read_write> results: array<u32>;
@group(0) @binding(4) var<storage, read_write> hkeys: array<vec4<u32>>;
@group(0) @binding(5) var<storage, read_write> hull: array<vec2<i32>>;
@group(0) @binding(6) var<storage, read_write> upper: array<vec2<i32>>;
@group(0) @binding(7) var<storage, read_write> info: array<u32>;
@group(0) @binding(8) var<storage, read> paths: array<u32>;
@group(0) @binding(9) var<storage, read_write> pos: array<vec2<u32>>;
@group(0) @binding(10) var<storage, read_write> seg: array<u32>;
@group(0) @binding(11) var<storage, read_write> ends: array<u32>;
@group(0) @binding(12) var<storage, read_write> act: array<u32>;
@group(0) @binding(13) var<storage, read_write> far: array<u32>;
@group(0) @binding(14) var<storage, read_write> misc: array<u32>;
@group(0) @binding(15) var<storage, read_write> scanned: array<u32>;
@group(0) @binding(16) var<storage, read_write> sums: array<u32>;
@group(0) @binding(17) var<storage, read_write> outp: array<vec2<i32>>;
@group(0) @binding(18) var<storage, read_write> counts: array<u32>;

const NONE: u32 = 0xffffffffu;
const SIGN: u32 = 0x80000000u;

const MODE_EMPTY: u32 = 0u;
const MODE_COPY: u32 = 1u;
const MODE_OPEN: u32 = 2u;
const MODE_CLOSED: u32 = 3u;

const INFO_WORDS: u32 = 5u;
const PATH_WORDS: u32 = 6u;
const MISC_PENDING: u32 = 0u;
const MISC_PARTIALS: u32 = 16u;

fn flat64(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

fn flat256(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 256u;
}

// `v as f32` for an i32: to nearest, ties to even.
fn i2f(v: i32) -> f32 {
    let neg = v < 0;
    let f = u32_to_f32(select(u32(v), 0u - u32(v), neg));
    return select(f, -f, neg);
}

// `a - b` (exact in i64) as f32, to nearest, ties to even: its magnitude
// is a u32 for any two i32s.
fn diff_f32(a: i32, b: i32) -> f32 {
    let neg = a < b;
    let f = u32_to_f32(select(u32(a) - u32(b), u32(b) - u32(a), neg));
    return select(f, -f, neg);
}

// The CPU's `distance`: `sqrt(dx * dx + dy * dy)` of the exact
// differences as f32.
fn edge(a: vec2<i32>, b: vec2<i32>) -> f32 {
    let dx = diff_f32(a.x, b.x);
    let dy = diff_f32(a.y, b.y);
    return exact_sqrt(exact_keep(exact_mul(dx, dx) + exact_mul(dy, dy)));
}

// `polygon_perimeter` of the first `n` points from `off`.
fn perimeter_of(off: u32, n: u32, closed: bool) -> f32 {
    if (n < 2u) {
        return 0.0;
    }
    var sum = 0.0;
    for (var i = 1u; i < n; i++) {
        sum = exact_keep(sum + edge(pts[off + i - 1u], pts[off + i]));
    }
    if (closed) {
        sum = exact_keep(sum + edge(pts[off + n - 1u], pts[off]));
    }
    return sum;
}

@compute @workgroup_size(64)
fn perimeter(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = bitcast<f32>(params.round.w);
    let c = flat64(id, groups);
    if (c >= params.size.x) {
        return;
    }
    let range = contours[c];
    results[c] = bitcast<u32>(perimeter_of(range.x, range.y, params.size.w == 1u));
}

// The two's complement i64 `a * b`.
fn mul_i64(a: i32, b: i32) -> vec2<u32> {
    let p = mul_wide(select(u32(a), 0u - u32(a), a < 0), select(u32(b), 0u - u32(b), b < 0));
    if ((a < 0) != (b < 0)) {
        return u64_sub(vec2<u32>(0u, 0u), p);
    }
    return p;
}

fn i64_negative(v: vec2<u32>) -> bool {
    return (v.y & SIGN) != 0u;
}

@compute @workgroup_size(64)
fn area(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let c = flat64(id, groups);
    if (c >= params.size.x) {
        return;
    }
    let range = contours[c];
    let n = range.y;
    if (n < 3u) {
        results[c] = 0u;
        return;
    }
    var sum = vec4<u32>(0u);
    for (var i = 0u; i < n; i++) {
        let a = pts[range.x + i];
        let b = pts[range.x + (i + 1u) % n];
        sum = u128_add(sum, i128_of(mul_i64(a.x, b.y)));
        sum = u128_sub(sum, i128_of(mul_i64(b.x, a.y)));
    }
    if ((sum.w & SIGN) != 0u) {
        sum = u128_sub(vec4<u32>(0u), sum);
    }
    results[c] = bitcast<u32>(u128_to_f32(sum) * 0.5);
}

// A two's complement i64 widened to i128.
fn i128_of(v: vec2<u32>) -> vec4<u32> {
    let fill = select(0u, 0xffffffffu, i64_negative(v));
    return vec4<u32>(v.x, v.y, fill, fill);
}

// `a as f32` for a u128: to nearest, ties to even.
fn u128_to_f32(a: vec4<u32>) -> f32 {
    if ((a.z | a.w) == 0u) {
        return u64_to_f32(vec2<u32>(a.x, a.y));
    }
    let lz = u128_clz(a);
    let n = u128_shl(a, lz);
    var m = n.w >> 8u;
    let rest = n.w & 0xffu;
    if (rest > 0x80u || (rest == 0x80u && ((n.x | n.y | n.z) != 0u || (m & 1u) == 1u))) {
        m += 1u;
    }
    return f32(m) * pow2_f32(i32(104u - lz));
}

// ---------------------------------------------------------------- hull

// Each point's key (contour, x, y), x and y order-preserving.
@compute @workgroup_size(64)
fn hull_keys(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let c = flat64(id, groups);
    if (c >= params.size.x) {
        return;
    }
    let range = contours[c];
    for (var i = 0u; i < range.y; i++) {
        let p = pts[range.x + i];
        hkeys[range.x + i] = vec4<u32>(c, bitcast<u32>(p.x) ^ SIGN, bitcast<u32>(p.y) ^ SIGN, 0u);
    }
}

@compute @workgroup_size(64)
fn hull_pad(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat64(id, groups);
    if (i < params.sort.w || i >= params.sort.z) {
        return;
    }
    hkeys[i] = vec4<u32>(NONE, NONE, NONE, NONE);
}

fn key_less(a: vec4<u32>, b: vec4<u32>) -> bool {
    if (a.x != b.x) {
        return a.x < b.x;
    }
    if (a.y != b.y) {
        return a.y < b.y;
    }
    return a.z < b.z;
}

// One bitonic step sorting the hull keys ascending.
@compute @workgroup_size(64)
fn hull_sort(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat64(id, groups);
    let l = i ^ params.sort.y;
    if (i >= params.sort.z || l <= i) {
        return;
    }
    let a = hkeys[i];
    let b = hkeys[l];
    let first = (i & params.sort.x) == 0u;
    if (key_less(b, a) == first) {
        hkeys[i] = b;
        hkeys[l] = a;
    }
}

fn key_point(k: vec4<u32>) -> vec2<i32> {
    return vec2<i32>(bitcast<i32>(k.y ^ SIGN), bitcast<i32>(k.z ^ SIGN));
}

// `b - a` exact: whether it is negative, and its magnitude (a u32 for any
// two i32s).
fn signed_diff(b: i32, a: i32) -> vec2<u32> {
    let neg = b < a;
    return vec2<u32>(select(0u, 1u, neg), select(u32(b) - u32(a), u32(a) - u32(b), neg));
}

// The exact product of two signed differences: its sign (1 negative), and
// its magnitude as a u64.
fn diff_product(p: vec2<u32>, q: vec2<u32>) -> vec3<u32> {
    let m = mul_wide(p.y, q.y);
    let neg = (p.x ^ q.x) == 1u && !u64_is_zero(m);
    return vec3<u32>(select(0u, 1u, neg), m.x, m.y);
}

// The CPU's `cross(a, b, c) <= 0`, exact: `(b - a).x (c - a).y <=
// (b - a).y (c - a).x`.
fn turns_not_left(a: vec2<i32>, b: vec2<i32>, c: vec2<i32>) -> bool {
    let l = diff_product(signed_diff(b.x, a.x), signed_diff(c.y, a.y));
    let r = diff_product(signed_diff(b.y, a.y), signed_diff(c.x, a.x));
    if (l.x != r.x) {
        return l.x == 1u;
    }
    if (l.x == 1u) {
        return u64_le(r.yz, l.yz);
    }
    return u64_le(l.yz, r.yz);
}

// Each contour's convex hull, the CPU's monotone chain: the lower chain
// over the sorted unique points, the upper chain back over them, each
// without its last point.
@compute @workgroup_size(64)
fn hull_chain(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let c = flat64(id, groups);
    if (c >= params.size.x) {
        return;
    }
    let off = contours[c].x;
    let n = contours[c].y;
    var unique = 0u;
    for (var i = 0u; i < n; i++) {
        if (i == 0u || any(hkeys[off + i].yz != hkeys[off + i - 1u].yz)) {
            unique += 1u;
        }
    }
    if (unique <= 1u) {
        if (unique == 1u) {
            hull[off] = key_point(hkeys[off]);
        }
        results[c] = unique;
        return;
    }
    var lower = 0u;
    for (var i = 0u; i < n; i++) {
        if (i > 0u && all(hkeys[off + i].yz == hkeys[off + i - 1u].yz)) {
            continue;
        }
        let p = key_point(hkeys[off + i]);
        while (lower >= 2u && turns_not_left(hull[off + lower - 2u], hull[off + lower - 1u], p)) {
            lower -= 1u;
        }
        hull[off + lower] = p;
        lower += 1u;
    }
    var top = 0u;
    for (var k = 0u; k < n; k++) {
        let i = n - 1u - k;
        if (i + 1u < n && all(hkeys[off + i].yz == hkeys[off + i + 1u].yz)) {
            continue;
        }
        let p = key_point(hkeys[off + i]);
        while (top >= 2u && turns_not_left(upper[off + top - 2u], upper[off + top - 1u], p)) {
            top -= 1u;
        }
        upper[off + top] = p;
        top += 1u;
    }
    for (var k = 0u; k + 1u < top; k++) {
        hull[off + lower - 1u + k] = upper[off + k];
    }
    results[c] = lower - 1u + top - 1u;
}

// ---------------------------------------------------------------- Douglas-Peucker

fn sat_add(a: i32, b: i32) -> i32 {
    let r = a + b;
    if (a > 0 && b > 0 && r < 0) {
        return 2147483647;
    }
    if (a < 0 && b < 0 && r >= 0) {
        return -2147483647 - 1;
    }
    return r;
}

fn sat_sub(a: i32, b: i32) -> i32 {
    let r = a - b;
    if (a >= 0 && b < 0 && r < 0) {
        return 2147483647;
    }
    if (a < 0 && b > 0 && r >= 0) {
        return -2147483647 - 1;
    }
    return r;
}

// The eight quantities of the CPU's extremes: x, y, x + y, x - y
// (saturating).
fn extremes_of(p: vec2<i32>) -> vec4<i32> {
    return vec4<i32>(p.x, p.y, sat_add(p.x, p.y), sat_sub(p.x, p.y));
}

// The CPU's `squared_distance`, exact: the differences' squares as u64s,
// their sum as (low word, high word, carry).
fn sq_dist(a: vec2<i32>, b: vec2<i32>) -> vec3<u32> {
    let dx = signed_diff(a.x, b.x).y;
    let dy = signed_diff(a.y, b.y).y;
    let x = mul_wide(dx, dx);
    let s = u64_add(x, mul_wide(dy, dy));
    return vec3<u32>(s.x, s.y, select(0u, 1u, u64_lt(s, x)));
}

// a > b for two `sq_dist` values.
fn sq_gt(a: vec3<u32>, b: vec3<u32>) -> bool {
    if (a.z != b.z) {
        return a.z > b.z;
    }
    return u64_lt(b.xy, a.xy);
}

// The CPU's `farthest_point_pair` of the first `n` points from `off`.
fn farthest_pair(off: u32, n: u32) -> vec2<u32> {
    var lo = vec4<i32>(2147483647);
    var hi = vec4<i32>(-2147483647 - 1);
    for (var i = 0u; i < n; i++) {
        let v = extremes_of(pts[off + i]);
        lo = min(lo, v);
        hi = max(hi, v);
    }
    var first: array<u32, 8>;
    for (var k = 0u; k < 8u; k++) {
        first[k] = NONE;
    }
    for (var i = 0u; i < n; i++) {
        let v = extremes_of(pts[off + i]);
        for (var k = 0u; k < 4u; k++) {
            if (v[k] == lo[k] && first[2u * k] == NONE) {
                first[2u * k] = i;
            }
            if (v[k] == hi[k] && first[2u * k + 1u] == NONE) {
                first[2u * k + 1u] = i;
            }
        }
    }
    var best_start = 0u;
    var best_end = 1u;
    var best = sq_dist(pts[off], pts[off + 1u]);
    for (var i = 0u; i < 8u; i++) {
        for (var j = i + 1u; j < 8u; j++) {
            let a = first[i];
            let b = first[j];
            // A pair of one point twice counts as -1, below any distance.
            if (a == b) {
                continue;
            }
            let d = sq_dist(pts[off + a], pts[off + b]);
            if (sq_gt(d, best)) {
                best_start = min(a, b);
                best_end = max(a, b);
                best = d;
            }
        }
    }
    return vec2<u32>(best_start, best_end);
}

// Each contour's point count, epsilon, route and (closed) extreme pair.
@compute @workgroup_size(64)
fn dp_prepare(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = bitcast<f32>(params.round.w);
    let c = flat64(id, groups);
    if (c >= params.size.x) {
        return;
    }
    let off = contours[c].x;
    var n = contours[c].y;
    let closed = params.size.w == 1u;
    if (closed && n > 1u && all(pts[off] == pts[off + n - 1u])) {
        n -= 1u;
    }
    var eps = bitcast<f32>(params.eps.y);
    if (params.eps.x == 1u) {
        let scaled = exact_mul(perimeter_of(off, n, closed), bitcast<f32>(params.eps.z));
        let least = bitcast<f32>(params.eps.w);
        // `f32::max`: the other operand when one is NaN.
        if (scaled != scaled) {
            eps = least;
        } else {
            eps = max(scaled, least);
        }
    }
    var mode = MODE_OPEN;
    var pair = vec2<u32>(0u, 0u);
    if (n == 0u) {
        mode = MODE_EMPTY;
    } else if (n <= 2u || eps <= 0.0) {
        mode = MODE_COPY;
    } else if (closed) {
        mode = MODE_CLOSED;
        pair = farthest_pair(off, n);
    }
    let at = c * INFO_WORDS;
    info[at] = mode;
    info[at + 1u] = n;
    info[at + 2u] = pair.x;
    info[at + 3u] = pair.y;
    info[at + 4u] = bitcast<u32>(eps);
}

// Each path's positions: its points, one segment over all of them, the
// last position its own (empty) segment.
@compute @workgroup_size(64)
fn dp_layout(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = flat64(id, groups);
    if (p >= params.size.y) {
        return;
    }
    let at = p * PATH_WORDS;
    let base = paths[at];
    let n = paths[at + 1u];
    let a = paths[at + 2u];
    let len = paths[at + 3u];
    let first = paths[at + 4u];
    let last = first + len - 1u;
    for (var k = 0u; k < len; k++) {
        let q = first + k;
        pos[q] = vec2<u32>(base + (a + k) % n, p);
        seg[q] = first;
        ends[q] = last;
        act[q] = 0u;
    }
    seg[last] = last;
    act[first] = select(0u, 1u, len > 2u);
}

// Each active segment's farthest interior point, or NONE when the CPU's
// test keeps the segment whole.
@compute @workgroup_size(64)
fn dp_far(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = bitcast<f32>(params.round.w);
    let s = flat64(id, groups);
    let total = params.size.z;
    if (s >= total) {
        return;
    }
    let rd = params.round.x * total;
    if (seg[rd + s] != s) {
        return;
    }
    let e = ends[rd + s];
    if (act[rd + s] == 0u || e <= s + 1u) {
        far[s] = NONE;
        return;
    }
    let eps = bitcast<f32>(paths[pos[s].y * PATH_WORDS + 5u]);
    let eps_sq = exact_mul(eps, eps);
    let a = pts[pos[s].x];
    let b = pts[pos[e].x];
    let dx = diff_f32(b.x, a.x);
    let dy = diff_f32(b.y, a.y);
    var best = 0.0;
    var index = NONE;
    var split = false;
    if (dx == 0.0 && dy == 0.0) {
        for (var q = s + 1u; q < e; q++) {
            let p = pts[pos[q].x];
            let fx = diff_f32(p.x, a.x);
            let fy = diff_f32(p.y, a.y);
            let d = exact_keep(exact_mul(fx, fx) + exact_mul(fy, fy));
            if (d > best) {
                best = d;
                index = q;
            }
        }
        split = best > eps_sq;
    } else {
        let line_len_sq = exact_keep(exact_mul(dx, dx) + exact_mul(dy, dy));
        let line_term = exact_keep(exact_mul(i2f(b.x), i2f(a.y)) - exact_mul(i2f(b.y), i2f(a.x)));
        for (var q = s + 1u; q < e; q++) {
            let p = pts[pos[q].x];
            let numerator = abs(exact_keep(exact_keep(exact_mul(dy, i2f(p.x)) - exact_mul(dx, i2f(p.y))) + line_term));
            let v = exact_mul(numerator, numerator);
            if (v > best) {
                best = v;
                index = q;
            }
        }
        split = best > exact_mul(eps_sq, line_len_sq);
    }
    far[s] = select(NONE, index, split);
}

// Each position's segment after the splits (reads half `parity`, writes the
// other; every position writes only its own words).
@compute @workgroup_size(64)
fn dp_split(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let q = flat64(id, groups);
    let total = params.size.z;
    if (q >= total) {
        return;
    }
    let rd = params.round.x * total;
    let wr = (1u - params.round.x) * total;
    let s = seg[rd + q];
    let m = far[s];
    var start = s;
    var end = ends[rd + q];
    var live = 0u;
    if (m != NONE) {
        if (q == s) {
            end = m;
            live = 1u;
        } else if (q == m) {
            start = m;
            end = ends[rd + s];
            live = 1u;
        } else if (q > m) {
            start = m;
        }
    }
    seg[wr + q] = start;
    ends[wr + q] = end;
    act[wr + q] = live;
}

var<workgroup> red_sum: array<u32, 256>;

fn lane_sum(v: u32, lane: u32) -> u32 {
    red_sum[lane] = v;
    workgroupBarrier();
    for (var half = 128u; half > 0u; half >>= 1u) {
        if (lane < half) {
            red_sum[lane] += red_sum[lane + half];
        }
        workgroupBarrier();
    }
    return red_sum[0];
}

// Each block of 256 positions' active segments (states' first half).
@compute @workgroup_size(256)
fn dp_pending_blocks(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_index) lane: u32, @builtin(num_workgroups) groups: vec3<u32>) {
    let blk = wid.x + wid.y * groups.x;
    let q = blk * 256u + lane;
    var v = 0u;
    if (q < params.size.z) {
        v = select(0u, 1u, seg[q] == q && act[q] == 1u);
    }
    let total = lane_sum(v, lane);
    if (lane == 0u && blk < params.round.y) {
        misc[MISC_PARTIALS + blk] = total;
    }
}

@compute @workgroup_size(256)
fn dp_pending_total(@builtin(local_invocation_index) lane: u32) {
    var v = 0u;
    for (var i = lane; i < params.round.y; i += 256u) {
        v += misc[MISC_PARTIALS + i];
    }
    let total = lane_sum(v, lane);
    if (lane == 0u) {
        misc[MISC_PENDING] = total;
    }
}

var<workgroup> scan_tmp: array<u32, 256>;
var<workgroup> scan_carry: u32;

fn lane_prefix(v: u32, lane: u32) -> u32 {
    scan_tmp[lane] = v;
    workgroupBarrier();
    for (var offset = 1u; offset < 256u; offset <<= 1u) {
        var add = 0u;
        if (lane >= offset) {
            add = scan_tmp[lane - offset];
        }
        workgroupBarrier();
        scan_tmp[lane] += add;
        workgroupBarrier();
    }
    return scan_tmp[lane];
}

// Per block of 256 positions: the exclusive prefix of the kept flags
// (segment starts) inside the block, and the block's total.
@compute @workgroup_size(256)
fn scan_blocks(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_index) lane: u32, @builtin(num_workgroups) groups: vec3<u32>) {
    let blk = wid.x + wid.y * groups.x;
    let i = blk * 256u + lane;
    var v = 0u;
    if (i < params.scan.y) {
        v = select(0u, 1u, seg[i] == i);
    }
    let inclusive = lane_prefix(v, lane);
    if (i < params.scan.y) {
        scanned[i] = inclusive - v;
    }
    if (lane == 255u && blk < params.scan.x) {
        sums[blk] = inclusive;
    }
}

@compute @workgroup_size(256)
fn scan_sums(@builtin(local_invocation_index) lane: u32) {
    let blocks = params.scan.x;
    if (lane == 0u) {
        scan_carry = 0u;
    }
    workgroupBarrier();
    for (var base = 0u; base < blocks; base += 256u) {
        let i = base + lane;
        var v = 0u;
        if (i < blocks) {
            v = sums[i];
        }
        let inclusive = lane_prefix(v, lane);
        let carry = workgroupUniformLoad(&scan_carry);
        if (i < blocks) {
            sums[i] = carry + inclusive - v;
        }
        workgroupBarrier();
        if (lane == 255u) {
            scan_carry = carry + inclusive;
        }
        workgroupBarrier();
    }
    if (lane == 0u) {
        sums[blocks] = scan_carry;
    }
}

@compute @workgroup_size(256)
fn scan_add(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat256(id, groups);
    if (i < params.scan.y) {
        scanned[i] += sums[i / 256u];
    }
}

// Each kept position's point at its rank.
@compute @workgroup_size(64)
fn dp_emit(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let q = flat64(id, groups);
    if (q >= params.size.z || seg[q] != q) {
        return;
    }
    outp[scanned[q]] = pts[pos[q].x];
}

// Each path's kept count.
@compute @workgroup_size(64)
fn dp_counts(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = flat64(id, groups);
    if (p >= params.size.y) {
        return;
    }
    let first = paths[p * PATH_WORDS + 4u];
    let last = first + paths[p * PATH_WORDS + 3u] - 1u;
    counts[p] = scanned[last] + select(0u, 1u, seg[last] == last) - scanned[first];
}
