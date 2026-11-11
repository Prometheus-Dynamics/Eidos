// filter.edges on the GPU: gradients and their orientation, the edge kernels,
// Canny, Laplacian and difference of Gaussians, non-max suppression. Each is
// the CPU op's rule over the tight luma (luma_source.wgsl), read through the
// border where the CPU reads outside the image.
//
// Slots: 2 the output bytes, 3 the gradient pair or horizontal Gaussian sum
// of each pixel (one word a pixel, `extra.z` words for the exact Gaussian), 4 the orientation bytes, 5 the
// propagation flags, 6 and 7 the Canny states (propagate.wgsl), 9 the
// binomial weights, 10 and 11 the two blurred planes, 12 the orientation
// tables.

@group(0) @binding(3) var<storage, read_write> dst: array<u32>;
@group(0) @binding(4) var<storage, read_write> grad: array<u32>;
@group(0) @binding(5) var<storage, read_write> orient: array<u32>;
@group(0) @binding(6) var<storage, read_write> level: array<u32>;
@group(0) @binding(7) var<storage, read_write> buf6: array<u32>;
@group(0) @binding(8) var<storage, read_write> buf7: array<u32>;
@group(0) @binding(10) var<storage, read> weights: array<u32>;
@group(0) @binding(11) var<storage, read_write> blur0: array<u32>;
@group(0) @binding(12) var<storage, read_write> blur1: array<u32>;
@group(0) @binding(13) var<storage, read> table: array<u32>;

const KIND_SOBEL: u32 = 0u;
const KIND_PREWITT: u32 = 1u;
const KIND_SCHARR: u32 = 2u;
const KIND_LAPLACIAN: u32 = 3u;

fn tap(x: i32, y: i32) -> i32 {
    return i32(border_luma(0u, x, y, i32(params.size.x), i32(params.size.y)));
}

// The side and centre weights and the divisor of a directional kernel.
fn gradient_plan(kind: u32) -> vec3<i32> {
    switch (kind) {
        case KIND_SOBEL: {
            return vec3<i32>(1, 2, 4);
        }
        case KIND_PREWITT: {
            return vec3<i32>(1, 1, 3);
        }
        default: {
            return vec3<i32>(3, 10, 16);
        }
    }
}

fn gradient_components(kind: u32, x: i32, y: i32) -> vec2<i32> {
    let plan = gradient_plan(kind);
    let tl = tap(x - 1, y - 1);
    let tc = tap(x, y - 1);
    let tr = tap(x + 1, y - 1);
    let ml = tap(x - 1, y);
    let mr = tap(x + 1, y);
    let bl = tap(x - 1, y + 1);
    let bc = tap(x, y + 1);
    let br = tap(x + 1, y + 1);
    let gx = plan.x * (tr - tl + br - bl) + plan.y * (mr - ml);
    let gy = plan.x * (bl + br - tl - tr) + plan.y * (bc - tc);
    return vec2<i32>(gx, gy);
}

fn gradient_magnitude(kind: u32, g: vec2<i32>) -> u32 {
    return u32(min((abs(g.x) + abs(g.y)) / gradient_plan(kind).z, 255));
}

fn edge_pixel(kind: u32, x: i32, y: i32) -> u32 {
    if (kind <= KIND_SCHARR) {
        return gradient_magnitude(kind, gradient_components(kind, x, y));
    }
    if (kind == KIND_LAPLACIAN) {
        let response = 4 * tap(x, y) - tap(x, y - 1) - tap(x, y + 1) - tap(x - 1, y) - tap(x + 1, y);
        return u32(min(abs(response), 255));
    }
    // Roberts.
    let gx = tap(x, y) - tap(x + 1, y + 1);
    let gy = tap(x + 1, y) - tap(x, y + 1);
    return u32(min(abs(gx) + abs(gy), 255));
}

@compute @workgroup_size(64)
fn edge_magnitude(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            out |= edge_pixel(params.args.x, i32(i % params.size.x), i32(i / params.size.x)) << (k * 8u);
        }
    }
    dst[word] = out;
}

// ------------------------------------------------------------- orientation

// `table` holds, in order: the count of exceptions; the half-integer
// thresholds (`ORIENT_HALF` pairs of Q31 (cos, sin) of `(k + 0.5) / scale`,
// k from 0); the integer thresholds (`ORIENT_WHOLE` pairs for `m / scale`, m
// from 1); and the exceptions as (key, byte) pairs sorted by key.
const ORIENT_HALF: u32 = 64u;
const ORIENT_WHOLE: u32 = 63u;
const ORIENT_EXCEPTIONS: u32 = 1u + 2u * (ORIENT_HALF + ORIENT_WHOLE);

// How many of `n` thresholds at `base` the angle of (ax, ay) is past: their
// count is monotonic, `ay * cos` against `ax * sin` is the exact comparison.
fn thresholds_below(base: u32, n: u32, ax: u32, ay: u32) -> u32 {
    var lo = 0u;
    var hi = n;
    while (lo < hi) {
        let mid = (lo + hi) / 2u;
        let at = base + 2u * mid;
        if (u64_lt(mul_wide(ax, table[at + 1u]), mul_wide(ay, table[at]))) {
            lo = mid + 1u;
        } else {
            hi = mid;
        }
    }
    return lo;
}

// The exception recorded for `key`, or NONE.
fn orientation_exception(key: u32) -> u32 {
    var lo = 0u;
    var hi = table[0];
    while (lo < hi) {
        let mid = (lo + hi) / 2u;
        let at = table[ORIENT_EXCEPTIONS + 2u * mid];
        if (at == key) {
            return table[ORIENT_EXCEPTIONS + 2u * mid + 1u];
        }
        if (at < key) {
            lo = mid + 1u;
        } else {
            hi = mid;
        }
    }
    return NONE;
}

// `gradient_orientation`: the CPU's byte for a nonzero gradient and the zero
// rules. A table entry is the true rounding of the angle (the sign pattern
// picks the half-integer or the integer thresholds), corrected by the
// exceptions the host found where the CPU's float steps round the other way.
fn orientation_of(gx: i32, gy: i32) -> u32 {
    if (gy == 0) {
        if (gx == 0) {
            return 0u;
        }
        return select(255u, 128u, gx > 0);
    }
    if (gx == 0) {
        return select(64u, 191u, gy > 0);
    }
    let ax = u32(abs(gx));
    let ay = u32(abs(gy));
    let right = gx > 0;
    let down = gy > 0;
    let quadrant = select(select(0u, 3u, down), select(2u, 1u, down), right);
    let exception = orientation_exception((quadrant << 24u) | (ay << 12u) | ax);
    if (exception != NONE) {
        return exception;
    }
    switch (quadrant) {
        case 0u: {
            return thresholds_below(1u, ORIENT_HALF, ax, ay);
        }
        case 3u: {
            return 255u - thresholds_below(1u, ORIENT_HALF, ax, ay);
        }
        case 1u: {
            return 128u + thresholds_below(1u + 2u * ORIENT_HALF, ORIENT_WHOLE, ax, ay);
        }
        default: {
            return 127u - thresholds_below(1u + 2u * ORIENT_HALF, ORIENT_WHOLE, ax, ay);
        }
    }
}

@compute @workgroup_size(64)
fn gradient_angle(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            let g = gradient_components(params.args.x, i32(i % params.size.x), i32(i / params.size.x));
            out |= orientation_of(g.x, g.y) << (k * 8u);
        }
    }
    orient[word] = out;
}

// ------------------------------------------------------------------- canny

fn pack_gradient(g: vec2<i32>) -> u32 {
    return (u32(g.x) & 0xffffu) | (u32(g.y) << 16u);
}

fn gradient_at(x: i32, y: i32) -> vec2<i32> {
    if (x < 0 || y < 0 || x >= i32(params.size.x) || y >= i32(params.size.y)) {
        return vec2<i32>(0, 0);
    }
    let v = grad[u32(y) * params.size.x + u32(x)];
    return vec2<i32>(bitcast<i32>(v << 16u) >> 16u, bitcast<i32>(v) >> 16u);
}

@compute @workgroup_size(64)
fn canny_gradient(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat(id, groups);
    if (i >= pixels()) {
        return;
    }
    let x = i32(i % params.size.x);
    let y = i32(i / params.size.x);
    grad[i] = pack_gradient(gradient_components(params.args.x, x, y));
}

fn gradient_l2_or_l1(g: vec2<i32>) -> i32 {
    if (params.args.w == 1u) {
        return g.x * g.x + g.y * g.y;
    }
    return abs(g.x) + abs(g.y);
}

// `suppress_half`: the Canny state of pixel (x, y) from the 3x3
// neighbourhood of gradients.
fn canny_state(x: i32, y: i32) -> u32 {
    let centre = gradient_at(x, y);
    let m = gradient_l2_or_l1(centre);
    let ax = abs(centre.x);
    let ay_q15 = abs(centre.y) * 32768;
    let tg22x = ax * 13573;
    let tg67x = ax * (13573 + 65536);
    let horizontal = tg22x > ay_q15;
    let vertical = ay_q15 > tg67x;
    let anti = (centre.x ^ centre.y) < 0;
    var first: vec2<i32>;
    var second: vec2<i32>;
    if (horizontal) {
        first = vec2<i32>(x - 1, y);
        second = vec2<i32>(x + 1, y);
    } else if (vertical) {
        first = vec2<i32>(x, y - 1);
        second = vec2<i32>(x, y + 1);
    } else if (anti) {
        first = vec2<i32>(x + 1, y - 1);
        second = vec2<i32>(x - 1, y + 1);
    } else {
        first = vec2<i32>(x - 1, y - 1);
        second = vec2<i32>(x + 1, y + 1);
    }
    let m_first = gradient_l2_or_l1(gradient_at(first.x, first.y));
    let m_second = gradient_l2_or_l1(gradient_at(second.x, second.y));
    let diagonal = !horizontal && !vertical;
    let beats_second = select(m >= m_second, m > m_second, diagonal);
    let low = bitcast<i32>(params.args.y);
    let high = bitcast<i32>(params.args.z);
    if (m > low && m > m_first && beats_second) {
        return select(WEAK, STRONG, m > high);
    }
    return 0u;
}

@compute @workgroup_size(64)
fn canny_suppress(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat(id, groups);
    if (i >= pixels()) {
        return;
    }
    buf6[i] = canny_state(i32(i % params.size.x), i32(i / params.size.x));
}

// The edges: 255 where the state is strong (the state ends in slot 6).
@compute @workgroup_size(64)
fn canny_emit(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n && buf6[i] == STRONG) {
            out |= 255u << (k * 8u);
        }
    }
    dst[word] = out;
}

// --------------------------------------------------------------- gaussian

fn saturating_mul(a: u32, b: u32) -> u32 {
    let wide = mul_wide(a, b);
    return select(wide.x, 0xffffffffu, wide.y != 0u);
}

fn saturating_add(a: u32, b: u32) -> u32 {
    let sum = a + b;
    return select(sum, 0xffffffffu, sum < a);
}

// The horizontal pass: `args` x the radius and y the weights' offset.
@compute @workgroup_size(64)
fn gauss_horizontal(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat(id, groups);
    let n = pixels();
    if (i >= n) {
        return;
    }
    let x = i32(i % params.size.x);
    let y = i32(i / params.size.x);
    let radius = i32(params.args.x);
    var sum = 0u;
    for (var k = 0i; k <= 2 * radius; k++) {
        let wx = weights[params.args.y + u32(k)];
        let value = border_luma(0u, x + k - radius, y, i32(params.size.x), i32(params.size.y));
        sum = saturating_add(sum, saturating_mul(value, wx));
    }
    grad[i] = sum;
}

fn gauss_vertical_pixel(i: u32) -> u32 {
    let x = i % params.size.x;
    let y = i32(i / params.size.x);
    let w = params.size.x;
    let h = i32(params.size.y);
    let radius = i32(params.args.x);
    var sum = 0u;
    for (var k = 0i; k <= 2 * radius; k++) {
        let yy = y + k - radius;
        let wy = weights[params.args.y + u32(k)];
        if (yy < 0 || yy >= h) {
            if (params.border.x == BORDER_CONSTANT) {
                let horizontal = saturating_mul(params.border.y, params.args.z);
                sum = saturating_add(sum, saturating_mul(horizontal, wy));
                continue;
            }
            if (params.border.x == BORDER_TRANSPARENT) {
                continue;
            }
        }
        var row = yy;
        if (yy < 0 || yy >= h) {
            row = border_coord(yy, h);
        }
        sum = saturating_add(sum, saturating_mul(grad[u32(row) * w + x], wy));
    }
    let area = params.args.w;
    return min((sum + area / 2u) / area, 255u);
}

// The vertical pass: `args` x the radius, y the weights' offset, z the
// kernel's sum and w the area; the output plane is `extra.x` (0 or 1).
@compute @workgroup_size(64)
fn gauss_vertical(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            out |= gauss_vertical_pixel(i) << (k * 8u);
        }
    }
    if (params.extra.x == 0u) {
        blur0[word] = out;
    } else {
        blur1[word] = out;
    }
}

// ------------------------------------------------- exact Gaussian
//
// Past radius 6 a window sum (up to 255 * 16^r) outgrows u32, and the CPU
// blurs with exact sums: multi-word unsigned integers here, limb 0 lowest. A
// weight (a binomial of order 2r, four limbs each from `args.y`) is below
// 2^(2r), a horizontal sum below 2^(2r + 8) (`extra.z` limbs a pixel in slot
// 3) and a window sum plus its rounding half below 2^(4r + 9) (`extra.w`
// limbs): 261 bits at radius 63.
const EXACT_LIMBS: u32 = 10u;

// acc += a (first `la` limbs) * b, in `n` limbs.
fn exact_mac(acc: ptr<function, array<u32, 10>>, n: u32, a: array<u32, 10>, la: u32, b: u32) {
    var carry = 0u;
    for (var i = 0u; i < n; i++) {
        var p = vec2<u32>(0u, 0u);
        if (i < la) {
            p = mul_wide(a[i], b);
        }
        let s = u64_add(u64_add(p, vec2<u32>((*acc)[i], 0u)), vec2<u32>(carry, 0u));
        (*acc)[i] = s.x;
        carry = s.y;
    }
}

// acc += a (first `la` limbs) * the weight at word `at` (four limbs), in `n`
// limbs.
fn exact_mac_weight(acc: ptr<function, array<u32, 10>>, n: u32, a: array<u32, 10>, la: u32, at: u32) {
    for (var j = 0u; j < 4u; j++) {
        let b = weights[at + j];
        if (b == 0u) {
            continue;
        }
        var carry = 0u;
        for (var i = 0u; i + j < n; i++) {
            var p = vec2<u32>(0u, 0u);
            if (i < la) {
                p = mul_wide(a[i], b);
            }
            let s = u64_add(u64_add(p, vec2<u32>((*acc)[i + j], 0u)), vec2<u32>(carry, 0u));
            (*acc)[i + j] = s.x;
            carry = s.y;
        }
    }
}

// The exact horizontal pass: `args` x the radius and y the weights' offset.
@compute @workgroup_size(64)
fn gauss_horizontal_exact(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat(id, groups);
    if (i >= pixels()) {
        return;
    }
    let w = i32(params.size.x);
    let h = i32(params.size.y);
    let x = i32(i) % w;
    let y = i32(i) / w;
    let r = i32(params.args.x);
    let hl = params.extra.z;
    var acc: array<u32, 10>;
    for (var dx = -r; dx <= r; dx++) {
        var weight: array<u32, 10>;
        let at = params.args.y + 4u * u32(dx + r);
        for (var l = 0u; l < 4u; l++) {
            weight[l] = weights[at + l];
        }
        exact_mac(&acc, hl, weight, 4u, border_luma(0u, x + dx, y, w, h));
    }
    for (var l = 0u; l < hl; l++) {
        grad[u32(i) * hl + l] = acc[l];
    }
}

fn gauss_vertical_exact_pixel(x: u32, y: i32) -> u32 {
    let w = params.size.x;
    let h = i32(params.size.y);
    let r = i32(params.args.x);
    let hl = params.extra.z;
    let vl = params.extra.w;
    let constant = params.border.x == BORDER_CONSTANT;
    let transparent = params.border.x == BORDER_TRANSPARENT;
    var acc: array<u32, 10>;
    for (var dy = -r; dy <= r; dy++) {
        let yy = y + dy;
        var row: array<u32, 10>;
        if (yy < 0 || yy >= h) {
            if (transparent) {
                continue;
            }
        }
        if ((yy < 0 || yy >= h) && constant) {
            // A row of the constant: the value times the weights' total,
            // 4^r.
            let bit = 2u * u32(r);
            let limb = bit / 32u;
            let offset = bit % 32u;
            row[limb] = params.border.y << offset;
            if (offset > 24u) {
                row[limb + 1u] = params.border.y >> (32u - offset);
            }
        } else {
            var mapped = yy;
            if (yy < 0 || yy >= h) {
                mapped = border_coord(yy, h);
            }
            let at = (u32(mapped) * w + x) * hl;
            for (var l = 0u; l < hl; l++) {
                row[l] = grad[at + l];
            }
        }
        exact_mac_weight(&acc, vl, row, hl, params.args.y + 4u * u32(dy + r));
    }
    // (sum + 2^(4r - 1)) >> 4r: the weights of the window total 16^r.
    let shift = 4u * u32(r);
    var half: array<u32, 10>;
    half[(shift - 1u) / 32u] = 1u << ((shift - 1u) % 32u);
    var carry = 0u;
    for (var l = 0u; l < EXACT_LIMBS; l++) {
        let s = u64_add(u64_add(vec2<u32>(acc[l], 0u), vec2<u32>(half[l], 0u)), vec2<u32>(carry, 0u));
        acc[l] = s.x;
        carry = s.y;
    }
    let limb = shift / 32u;
    let offset = shift % 32u;
    var out = acc[limb] >> offset;
    if (offset != 0u) {
        out |= acc[limb + 1u] << (32u - offset);
    }
    return out & 0xffu;
}

// The exact vertical pass: `args` x the radius and y the weights' offset;
// the output plane is `extra.x` (0 or 1).
@compute @workgroup_size(64)
fn gauss_vertical_exact(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            out |= gauss_vertical_exact_pixel(i % params.size.x, i32(i / params.size.x)) << (k * 8u);
        }
    }
    if (params.extra.x == 0u) {
        blur0[word] = out;
    } else {
        blur1[word] = out;
    }
}

fn blur0_byte(i: u32) -> u32 {
    return byte_of(blur0[i >> 2u], i & 3u);
}

fn blur1_byte(i: u32) -> u32 {
    return byte_of(blur1[i >> 2u], i & 3u);
}

// The Laplacian of the blurred plane, its reads clamped to the image.
fn log_pixel(x: u32, y: u32) -> u32 {
    let w = params.size.x;
    let h = params.size.y;
    let left = u32(max(i32(x) - 1, 0));
    let right = min(x + 1u, w - 1u);
    let up = u32(max(i32(y) - 1, 0));
    let down = min(y + 1u, h - 1u);
    let c = i32(blur0_byte(y * w + x));
    let u = i32(blur0_byte(up * w + x));
    let d = i32(blur0_byte(down * w + x));
    let l = i32(blur0_byte(y * w + left));
    let r = i32(blur0_byte(y * w + right));
    return u32(min(abs(4 * c - u - d - l - r), 255));
}

@compute @workgroup_size(64)
fn log_final(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            out |= log_pixel(i % params.size.x, i / params.size.x) << (k * 8u);
        }
    }
    dst[word] = out;
}

@compute @workgroup_size(64)
fn dog_final(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            let a = blur0_byte(i);
            let b = blur1_byte(i);
            out |= (max(a, b) - min(a, b)) << (k * 8u);
        }
    }
    dst[word] = out;
}

// -------------------------------------------------- non-max suppression

fn nms_magnitude(x: u32, y: u32) -> u32 {
    return luma_at(0u, x, y, params.size.x);
}

// `non_max_suppression_pixel`: slot 1 holds the magnitude, slot 0 the
// orientation; args.x the threshold.
fn nms_pixel(x: u32, y: u32) -> u32 {
    let w = params.size.x;
    let h = params.size.y;
    let value = nms_magnitude(x, y);
    if (value < params.args.x) {
        return 0u;
    }
    let orientation = src_byte(y * w + x);
    let sector = ((orientation + 16u) / 32u) & 3u;
    let left = u32(max(i32(x) - 1, 0));
    let right = min(x + 1u, w - 1u);
    let up = u32(max(i32(y) - 1, 0));
    let down = min(y + 1u, h - 1u);
    var a: u32;
    var b: u32;
    switch (sector) {
        case 0u: {
            a = nms_magnitude(left, y);
            b = nms_magnitude(right, y);
        }
        case 1u: {
            a = nms_magnitude(right, up);
            b = nms_magnitude(left, down);
        }
        case 2u: {
            a = nms_magnitude(x, up);
            b = nms_magnitude(x, down);
        }
        default: {
            a = nms_magnitude(left, up);
            b = nms_magnitude(right, down);
        }
    }
    return select(0u, value, value >= a && value >= b);
}

@compute @workgroup_size(64)
fn nms(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            out |= nms_pixel(i % params.size.x, i / params.size.x) << (k * 8u);
        }
    }
    dst[word] = out;
}
