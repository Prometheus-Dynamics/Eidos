// filter.blur on the GPU: the window filters of the tight luma
// (luma_source.wgsl), every tap read through the border rule.
//
// - `blur_horizontal` then `blur_vertical`: the separable box and Gaussian
//   sums with the CPU's u32 saturation, rounded by the window's area.
// - `local_window`: minimum, maximum, mean, range, rank (and the median) of
//   the window, and the speckle rule on top of the median.
// - `bilateral_float` and `bilateral_fixed`: the CPU's float route (exact f32
//   in its accumulation order) and its fixed-point radius-1 Clamp route.
//
// Slots: 2 the output bytes, 3 the horizontal sums (a u32 per pixel), 4 the
// separable weights or the fixed-point weight table, 5 the bilateral spatial
// weights, 6 its range weights.
// `args` holds the radius, the mode, the target rank and the speckle
// threshold; `extra` the constant border row's sum and the area.

@group(0) @binding(3) var<storage, read_write> dst: array<u32>;
@group(0) @binding(4) var<storage, read_write> sums: array<u32>;
@group(0) @binding(5) var<storage, read> weights: array<u32>;
@group(0) @binding(6) var<storage, read> spatial_weights: array<f32>;
@group(0) @binding(7) var<storage, read> range_weights: array<f32>;

const MAX_U32: u32 = 0xffffffffu;

const LOCAL_MIN: u32 = 0u;
const LOCAL_MAX: u32 = 1u;
const LOCAL_MEAN: u32 = 2u;
const LOCAL_RANGE: u32 = 3u;
const LOCAL_RANK: u32 = 4u;
const LOCAL_SPECKLE: u32 = 5u;

fn sat_add(a: u32, b: u32) -> u32 {
    let sum = a + b;
    return select(sum, MAX_U32, sum < a);
}

fn sat_mul(a: u32, b: u32) -> u32 {
    if (a == 0u || b == 0u) {
        return 0u;
    }
    if (a > MAX_U32 / b) {
        return MAX_U32;
    }
    return a * b;
}

@compute @workgroup_size(64)
fn blur_horizontal(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat(id, groups);
    if (i >= pixels()) {
        return;
    }
    let w = i32(params.size.x);
    let h = i32(params.size.y);
    let x = i32(i) % w;
    let y = i32(i) / w;
    let r = i32(params.args.x);
    var sum = 0u;
    for (var dx = -r; dx <= r; dx++) {
        let value = border_luma(0u, x + dx, y, w, h);
        sum = sat_add(sum, sat_mul(value, weights[u32(dx + r)]));
    }
    sums[i] = sum;
}

fn blur_vertical_pixel(x: u32, y: i32) -> u32 {
    let w = params.size.x;
    let h = i32(params.size.y);
    let r = i32(params.args.x);
    let fills = params.border.x == BORDER_CONSTANT || params.border.x == BORDER_TRANSPARENT;
    var sum = 0u;
    for (var dy = -r; dy <= r; dy++) {
        let yy = y + dy;
        var row_sum: u32;
        if ((yy < 0 || yy >= h) && fills) {
            row_sum = params.extra.x;
        } else {
            row_sum = sums[u32(border_coord(yy, h)) * w + x];
        }
        sum = sat_add(sum, sat_mul(row_sum, weights[u32(dy + r)]));
    }
    let area = params.extra.y;
    return min((sum + area / 2u) / area, 255u);
}

@compute @workgroup_size(64)
fn blur_vertical(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            out |= blur_vertical_pixel(i % params.size.x, i32(i / params.size.x)) << (k * 8u);
        }
    }
    dst[word] = out;
}

// The window's value of rank `target_rank` from the histogram: the first
// value with more than `target_rank` samples at or below it.
fn local_rank(x: i32, y: i32, target_rank: u32) -> u32 {
    let w = i32(params.size.x);
    let h = i32(params.size.y);
    let r = i32(params.args.x);
    var hist: array<u32, 256>;
    for (var dy = -r; dy <= r; dy++) {
        for (var dx = -r; dx <= r; dx++) {
            let value = border_luma(0u, x + dx, y + dy, w, h);
            hist[value] += 1u;
        }
    }
    var seen = 0u;
    for (var v = 0u; v < 256u; v++) {
        seen += hist[v];
        if (seen > target_rank) {
            return v;
        }
    }
    return 255u;
}

fn local_extremes(x: i32, y: i32) -> u32 {
    let w = i32(params.size.x);
    let h = i32(params.size.y);
    let r = i32(params.args.x);
    var lo = 255u;
    var hi = 0u;
    var sum = 0u;
    var count = 0u;
    for (var dy = -r; dy <= r; dy++) {
        for (var dx = -r; dx <= r; dx++) {
            let value = border_luma(0u, x + dx, y + dy, w, h);
            lo = min(lo, value);
            hi = max(hi, value);
            sum += value;
            count += 1u;
        }
    }
    switch (params.args.y) {
        case LOCAL_MIN: {
            return lo;
        }
        case LOCAL_MAX: {
            return hi;
        }
        case LOCAL_MEAN: {
            return min((sum + count / 2u) / count, 255u);
        }
        default: {
            return hi - lo;
        }
    }
}

fn local_pixel(x: i32, y: i32) -> u32 {
    let mode = params.args.y;
    if (mode == LOCAL_RANK) {
        return local_rank(x, y, params.args.z);
    }
    if (mode == LOCAL_SPECKLE) {
        let center = luma_at(0u, u32(x), u32(y), params.size.x);
        let threshold = params.args.w;
        if (params.args.x == 0u || threshold == 0u) {
            return center;
        }
        let median = local_rank(x, y, params.args.z);
        let diff = max(center, median) - min(center, median);
        return select(center, median, diff >= threshold);
    }
    return local_extremes(x, y);
}

@compute @workgroup_size(64)
fn local_window(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            out |= local_pixel(i32(i % params.size.x), i32(i / params.size.x)) << (k * 8u);
        }
    }
    dst[word] = out;
}

// `q.round().clamp(0.0, 255.0) as u8` for a finite q >= 0: rounding half away
// from zero, rebuilt from truncation (WGSL's `round` is half-to-even).
fn round_byte(q: f32) -> u32 {
    if (q <= 0.0) {
        return 0u;
    }
    if (q >= 255.0) {
        return 255u;
    }
    let whole = floor(q);
    return u32(whole) + select(0u, 1u, q - whole >= 0.5);
}

fn bilateral_float_pixel(x: i32, y: i32) -> u32 {
    let w = i32(params.size.x);
    let h = i32(params.size.y);
    let r = i32(params.args.x);
    let disc = params.args.y == 1u;
    let diameter = 2 * r + 1;
    let center = border_luma(0u, x, y, w, h);
    var weighted = 0.0f;
    var total = 0.0f;
    for (var dy = -r; dy <= r; dy++) {
        for (var dx = -r; dx <= r; dx++) {
            if (disc && dx * dx + dy * dy > r * r) {
                continue;
            }
            let tap = border_luma(0u, x + dx, y + dy, w, h);
            let diff = max(tap, center) - min(tap, center);
            let weight = exact_mul(spatial_weights[(dy + r) * diameter + dx + r], range_weights[diff]);
            weighted = (weighted + exact_mul(f32(tap), weight)) + exact_zero;
            total = (total + weight) + exact_zero;
        }
    }
    return round_byte(exact_div(weighted, max(total, 1.1920929e-7f)));
}

@compute @workgroup_size(64)
fn bilateral_float(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = params.fargs.x;
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            out |= bilateral_float_pixel(i32(i % params.size.x), i32(i / params.size.x)) << (k * 8u);
        }
    }
    dst[word] = out;
}

// The fixed-point radius-1 Clamp route: `weights` holds the corner table (0),
// the side table (256) and the center weight (512).
fn bilateral_fixed_pixel(x: u32, y: u32) -> u32 {
    let w = params.size.x;
    let h = params.size.y;
    let disc = params.args.y == 1u;
    let x0 = max(x, 1u) - 1u;
    let x2 = min(x + 1u, w - 1u);
    let y0 = max(y, 1u) - 1u;
    let y2 = min(y + 1u, h - 1u);
    let center = luma_at(0u, x, y, w);
    let center_weight = weights[512];
    var weighted = center * center_weight;
    var total = center_weight;
    let xs = array<u32, 3>(x0, x, x2);
    let ys = array<u32, 3>(y0, y, y2);
    for (var row = 0u; row < 3u; row++) {
        for (var col = 0u; col < 3u; col++) {
            if (row == 1u && col == 1u) {
                continue;
            }
            let corner = row != 1u && col != 1u;
            if (corner && disc) {
                continue;
            }
            let tap = luma_at(0u, xs[col], ys[row], w);
            let diff = max(tap, center) - min(tap, center);
            let weight = weights[select(256u, 0u, corner) + diff];
            weighted += tap * weight;
            total += weight;
        }
    }
    return (weighted + total / 2u) / total;
}

@compute @workgroup_size(64)
fn bilateral_fixed(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            out |= bilateral_fixed_pixel(i % params.size.x, i / params.size.x) << (k * 8u);
        }
    }
    dst[word] = out;
}
