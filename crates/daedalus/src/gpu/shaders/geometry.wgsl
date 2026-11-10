// geometry.resample on the GPU (`gpu/geometry.rs`): the byte moves (flip,
// rotate, crop, identity and integer translation), the resizes (tables built
// on the host the way the CPU builds them) and the remap and warp samplers,
// each the CPU's arithmetic in its own order: floats in exact f32, the
// fixed-point routes in integers.
//
// Slots (binding = slot + 1, binding 0 the uniform): 0 the tight source
// bytes, 1 the output bytes, 2 the source point of each output pixel (two
// f32 as bits, a non-finite point stays non-finite), 3 and 4 an axis table
// each, 5 the transform's coefficients, 6 a refusal flag per output word (the
// CPU's error, for which the host returns `Err`).

struct Params {
    // width, height, bytes per pixel, -
    src: vec4<u32>,
    // width, height, words of the output, -
    dst: vec4<u32>,
    // the border mode (BORDER_*), the constant, kernel taps, -
    border: vec4<u32>,
    // move: source x = x0 * x + x1 * y + x2, source y = y0 * x + y1 * y + y2
    // (dst coordinates); the last is the clamp flag on `move_x`.
    move_x: vec4<i32>,
    move_y: vec4<i32>,
    // the window origin, then the sampler (sample) or point mode
    extra: vec4<u32>,
    // exact_zero (0.0), -, -, -
    fargs: vec4<f32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> src: array<u32>;
@group(0) @binding(2) var<storage, read_write> dst: array<u32>;
@group(0) @binding(3) var<storage, read_write> points: array<vec2<u32>>;
@group(0) @binding(4) var<storage, read> tab_x: array<u32>;
@group(0) @binding(5) var<storage, read> tab_y: array<u32>;
@group(0) @binding(6) var<storage, read> coef: array<u32>;
@group(0) @binding(7) var<storage, read_write> flags: array<u32>;

const REFUSE: u32 = 0xffffffffu;

const BORDER_CLAMP: u32 = 0u;
const BORDER_CONSTANT: u32 = 1u;
const BORDER_MIRROR: u32 = 2u;
const BORDER_REPEAT: u32 = 3u;
const BORDER_REFLECT101: u32 = 4u;
const BORDER_TRANSPARENT: u32 = 5u;
const BORDER_SKIP: u32 = 6u;

const SAMPLE_NEAREST: u32 = 0u;
const SAMPLE_LINEAR: u32 = 1u;
const SAMPLE_FIXED: u32 = 2u;
const SAMPLE_CUBIC: u32 = 3u;

const POINT_GENERAL: u32 = 0u;
const POINT_AXIS: u32 = 1u;
const FIXED_FLOAT: u32 = 0u;
const FIXED_ROUND: u32 = 1u;

fn flat(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

fn byte_of(word: u32, k: u32) -> u32 {
    return (word >> (k * 8u)) & 255u;
}

fn src_byte(i: u32) -> u32 {
    return byte_of(src[i >> 2u], i & 3u);
}

// The byte of channel `ch` of source pixel `(x, y)`.
fn src_at(x: u32, y: u32, ch: u32) -> u32 {
    return src_byte((y * params.src.x + x) * params.src.z + ch);
}

fn finite_bits(bits: u32) -> bool {
    return (bits & 0x7f800000u) != 0x7f800000u;
}

// `f32::round`: halves away from zero (WGSL's `round` takes them to even).
fn rust_round(x: f32) -> f32 {
    let t = trunc(x);
    let d = abs(x - t);
    return select(t, t + select(-1.0, 1.0, x >= 0.0), d >= 0.5);
}

// `as i32`: truncation, saturating at the i32 range.
fn to_i32(v: f32) -> i32 {
    if (v >= 2147483648.0) {
        return 2147483647i;
    }
    if (v <= -2147483648.0) {
        return -2147483647i - 1i;
    }
    return i32(v);
}

fn rem_euclid(v: i32, period: i32) -> i32 {
    let m = v % period;
    return select(m, m + period, m < 0);
}

// The tap at integer coordinates, through the border rule (`border_coord`),
// or REFUSE where the mode has no value for it.
fn tap(x: i32, y: i32, ch: u32) -> u32 {
    let w = i32(params.src.x);
    let h = i32(params.src.y);
    if (x >= 0 && y >= 0 && x < w && y < h) {
        return src_at(u32(x), u32(y), ch);
    }
    var sx = 0;
    var sy = 0;
    switch params.border.x {
        case BORDER_CONSTANT: {
            return params.border.y;
        }
        case BORDER_TRANSPARENT: {
            return 0u;
        }
        case BORDER_SKIP: {
            return REFUSE;
        }
        case BORDER_CLAMP: {
            sx = clamp(x, 0, w - 1);
            sy = clamp(y, 0, h - 1);
        }
        case BORDER_MIRROR: {
            if (w > 1) {
                let period = (w - 1) * 2;
                let m = rem_euclid(x, period);
                sx = select(period - m, m, m < w);
            }
            if (h > 1) {
                let period = (h - 1) * 2;
                let m = rem_euclid(y, period);
                sy = select(period - m, m, m < h);
            }
        }
        case BORDER_REPEAT: {
            sx = rem_euclid(x, w);
            sy = rem_euclid(y, h);
        }
        default: {
            // Reflect101.
            if (w > 1) {
                let period = w * 2;
                let m = rem_euclid(x, period);
                sx = select(period - m - 1, m, m < w);
            }
            if (h > 1) {
                let period = h * 2;
                let m = rem_euclid(y, period);
                sy = select(period - m - 1, m, m < h);
            }
        }
    }
    return src_at(u32(sx), u32(sy), ch);
}

// A non-finite point: the constant border's value, or the CPU's error.
fn non_finite_value() -> u32 {
    if (params.border.x == BORDER_CONSTANT) {
        return params.border.y;
    }
    if (params.border.x == BORDER_TRANSPARENT) {
        return 0u;
    }
    return REFUSE;
}

// Byte moves: flip, rotate, crop, the identity and integer translations.
// The Clamp flag (`move_x.w`) clamps the source coordinate into the image.
@compute @workgroup_size(64)
fn move_pixels(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    if (word >= params.dst.z) {
        return;
    }
    let bpp = params.src.z;
    let dw = params.dst.x;
    let total = dw * params.dst.y * bpp;
    let mx = params.move_x;
    let my = params.move_y;
    let sw = i32(params.src.x);
    let sh = i32(params.src.y);
    var v = 0u;
    for (var k = 0u; k < 4u; k++) {
        let byte = word * 4u + k;
        if (byte < total) {
            let pixel = byte / bpp;
            let x = i32(pixel % dw);
            let y = i32(pixel / dw);
            var sx = mx.x * x + mx.y * y + mx.z;
            var sy = my.x * x + my.y * y + my.z;
            if (mx.w != 0) {
                sx = clamp(sx, 0, sw - 1);
                sy = clamp(sy, 0, sh - 1);
            }
            v |= src_at(u32(sx), u32(sy), byte % bpp) << (k * 8u);
        }
    }
    dst[word] = v;
}

// Nearest resize: the source column and row of each output coordinate.
@compute @workgroup_size(64)
fn resize_index(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    if (word >= params.dst.z) {
        return;
    }
    let bpp = params.src.z;
    let dw = params.dst.x;
    let total = dw * params.dst.y * bpp;
    var v = 0u;
    for (var k = 0u; k < 4u; k++) {
        let byte = word * 4u + k;
        if (byte < total) {
            let pixel = byte / bpp;
            let sx = tab_x[pixel % dw];
            let sy = tab_y[pixel / dw];
            v |= src_at(sx, sy, byte % bpp) << (k * 8u);
        }
    }
    dst[word] = v;
}

// `bilinear_u8`: (top << 16 + (bottom - top) * wy + 2^31) >> 32 in i32, the
// i64 product of the 25-bit difference and `wy` split at bit 12.
fn bilinear_u8(p00: u32, p10: u32, p01: u32, p11: u32, wx: u32, wy: u32) -> u32 {
    let w = i32(wx);
    let top = (i32(p00) << 16u) + (i32(p10) - i32(p00)) * w;
    let bottom = (i32(p01) << 16u) + (i32(p11) - i32(p01)) * w;
    let d = bottom - top;
    let dh = d >> 12u;
    let dl = d & 0xfffi;
    let wyi = i32(wy);
    let s = top * 16i + dh * wyi + (1i << 19u);
    return u32((s + ((dl * wyi) >> 12u)) >> 20u);
}

// General bilinear resize: a (first, weight) pair per output coordinate.
@compute @workgroup_size(64)
fn resize_bilinear(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    if (word >= params.dst.z) {
        return;
    }
    let bpp = params.src.z;
    let dw = params.dst.x;
    let total = dw * params.dst.y * bpp;
    var v = 0u;
    for (var k = 0u; k < 4u; k++) {
        let byte = word * 4u + k;
        if (byte < total) {
            let pixel = byte / bpp;
            let dx = pixel % dw;
            let dy = pixel / dw;
            let x0 = tab_x[2u * dx];
            let wx = tab_x[2u * dx + 1u];
            let y0 = tab_y[2u * dy];
            let wy = tab_y[2u * dy + 1u];
            let x1 = x0 + select(0u, 1u, wx != 0u);
            let y1 = y0 + select(0u, 1u, wy != 0u);
            let ch = byte % bpp;
            v |= bilinear_u8(src_at(x0, y0, ch), src_at(x1, y0, ch), src_at(x0, y1, ch), src_at(x1, y1, ch), wx, wy) << (k * 8u);
        }
    }
    dst[word] = v;
}

// ROI bilinear resize in the CPU's f32 lerp: (first, second, weight bits)
// triples per output coordinate.
@compute @workgroup_size(64)
fn resize_bilinear_roi(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = params.fargs.x;
    let word = flat(id, groups);
    if (word >= params.dst.z) {
        return;
    }
    let bpp = params.src.z;
    let dw = params.dst.x;
    let total = dw * params.dst.y * bpp;
    var v = 0u;
    for (var k = 0u; k < 4u; k++) {
        let byte = word * 4u + k;
        if (byte < total) {
            let pixel = byte / bpp;
            let dx = pixel % dw;
            let dy = pixel / dw;
            let x0 = tab_x[3u * dx];
            let x1 = tab_x[3u * dx + 1u];
            let wx = bitcast<f32>(tab_x[3u * dx + 2u]);
            let y0 = tab_y[3u * dy];
            let y1 = tab_y[3u * dy + 1u];
            let wy = bitcast<f32>(tab_y[3u * dy + 2u]);
            let ch = byte % bpp;
            let p00 = f32(src_at(x0, y0, ch));
            let p10 = f32(src_at(x1, y0, ch));
            let p01 = f32(src_at(x0, y1, ch));
            let p11 = f32(src_at(x1, y1, ch));
            let top = p00 + exact_mul(p10 - p00, wx);
            let bottom = p01 + exact_mul(p11 - p01, wx);
            let out = rust_round(top + exact_mul(bottom - top, wy));
            v |= u32(clamp(out, 0.0, 255.0)) << (k * 8u);
        }
    }
    dst[word] = v;
}

// The exact 2x linear enlargement: 3/4 and 1/4 horizontal sums, then
// OpenCV's vertical truncations.
@compute @workgroup_size(64)
fn resize_double(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    if (word >= params.dst.z) {
        return;
    }
    let bpp = params.src.z;
    let dw = params.dst.x;
    let dh = params.dst.y;
    let total = dw * dh * bpp;
    let sw = params.src.x;
    let sh = params.src.y;
    var v = 0u;
    for (var k = 0u; k < 4u; k++) {
        let byte = word * 4u + k;
        if (byte < total) {
            let pixel = byte / bpp;
            let dx = pixel % dw;
            let dy = pixel / dw;
            let ch = byte % bpp;
            var row0 = 0u;
            var row1 = 0u;
            var top_near = dy % 2u == 1u;
            if (dy == 0u) {
                top_near = false;
            } else if (dy + 1u == dh) {
                row0 = sh - 1u;
                row1 = sh - 1u;
                top_near = true;
            } else {
                row0 = (dy - 1u) / 2u;
                row1 = row0 + 1u;
            }
            var top_sum = 0u;
            var bottom_sum = 0u;
            if (dx == 0u) {
                top_sum = src_at(0u, row0, ch) * 4u;
                bottom_sum = src_at(0u, row1, ch) * 4u;
            } else if (dx + 1u == dw) {
                top_sum = src_at(sw - 1u, row0, ch) * 4u;
                bottom_sum = src_at(sw - 1u, row1, ch) * 4u;
            } else {
                let i = (dx - 1u) / 2u;
                let first = dx % 2u == 1u;
                let a = select(1u, 3u, first);
                let b = select(3u, 1u, first);
                top_sum = src_at(i, row0, ch) * a + src_at(i + 1u, row0, ch) * b;
                bottom_sum = src_at(i, row1, ch) * a + src_at(i + 1u, row1, ch) * b;
            }
            var sum = 0u;
            if (top_near) {
                sum = ((top_sum * 3u) >> 2u) + (bottom_sum >> 2u);
            } else {
                sum = (top_sum >> 2u) + ((bottom_sum * 3u) >> 2u);
            }
            v |= ((sum + 2u) >> 2u) << (k * 8u);
        }
    }
    dst[word] = v;
}

// Area resize: the rounded box average of the integer ratio `move_x.xy`.
@compute @workgroup_size(64)
fn resize_area(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    if (word >= params.dst.z) {
        return;
    }
    let bpp = params.src.z;
    let dw = params.dst.x;
    let total = dw * params.dst.y * bpp;
    let scale_x = u32(params.move_x.x);
    let scale_y = u32(params.move_x.y);
    let area = scale_x * scale_y;
    var v = 0u;
    for (var k = 0u; k < 4u; k++) {
        let byte = word * 4u + k;
        if (byte < total) {
            let pixel = byte / bpp;
            let dx = pixel % dw;
            let dy = pixel / dw;
            let ch = byte % bpp;
            var sum = 0u;
            for (var oy = 0u; oy < scale_y; oy++) {
                for (var ox = 0u; ox < scale_x; ox++) {
                    sum += src_at(dx * scale_x + ox, dy * scale_y + oy, ch);
                }
            }
            v |= ((sum + area / 2u) / area) << (k * 8u);
        }
    }
    dst[word] = v;
}

// Cubic and Lanczos3 resize: per output coordinate `taps` source indices
// then their fixed-point weights; the 11-bit horizontal then vertical sum
// with (sum + 2^21) >> 22, in i32 by splitting the horizontal sum at bit 11.
@compute @workgroup_size(64)
fn resize_kernel(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    if (word >= params.dst.z) {
        return;
    }
    let bpp = params.src.z;
    let dw = params.dst.x;
    let total = dw * params.dst.y * bpp;
    let taps = params.border.z;
    var v = 0u;
    for (var k = 0u; k < 4u; k++) {
        let byte = word * 4u + k;
        if (byte < total) {
            let pixel = byte / bpp;
            let dx = pixel % dw;
            let dy = pixel / dw;
            let ch = byte % bpp;
            var a = 0i;
            var b = 1i << 21u;
            for (var ky = 0u; ky < taps; ky++) {
                let sy = tab_y[dy * 2u * taps + ky];
                let beta = i32(tab_y[dy * 2u * taps + taps + ky]);
                var horizontal = 0i;
                for (var kx = 0u; kx < taps; kx++) {
                    let sx = tab_x[dx * 2u * taps + kx];
                    let alpha = i32(tab_x[dx * 2u * taps + taps + kx]);
                    horizontal += i32(src_at(sx, sy, ch)) * alpha;
                }
                a += (horizontal >> 11u) * beta;
                b += (horizontal & 2047i) * beta;
            }
            let value = (a + (b >> 11u)) >> 11u;
            v |= u32(clamp(value, 0i, 255i)) << (k * 8u);
        }
    }
    dst[word] = v;
}

// ---------------------------------------------------------------- points

fn plain_div_range(a: f32) -> bool {
    return abs(a) >= 1e30 || (a != 0.0 && abs(a) < 1e-25);
}

// `a / b` in exact f32 where the operands and quotient keep to the exact
// division's range; outside it (a non-finite or vanishing point) the
// correction would be garbage, and the plain quotient rounds the same to a
// pixel.
fn safe_div(a: f32, b: f32) -> f32 {
    if (plain_div_range(a) || plain_div_range(b)) {
        return a / b;
    }
    let q = a / b;
    if (!finite_bits(bitcast<u32>(q)) || plain_div_range(q)) {
        return q;
    }
    return exact_div(a, b);
}

fn coef_f32(i: u32) -> f32 {
    return bitcast<f32>(coef[i]);
}

fn window_point(i: u32) -> vec2<u32> {
    let w = params.dst.x;
    return vec2<u32>(i % w + params.extra.x, i / w + params.extra.y);
}

fn point_count() -> u32 {
    return params.dst.x * params.dst.y;
}

// Float affine points, in the CPU's unfused order, or the fused axis-aligned
// nearest route.
@compute @workgroup_size(64)
fn points_affine(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = params.fargs.x;
    let i = flat(id, groups);
    if (i >= point_count()) {
        return;
    }
    let p = window_point(i);
    let x = f32(p.x);
    let y = f32(p.y);
    if (params.extra.z == POINT_AXIS) {
        let sx = coef_f32(0u);
        let tx = coef_f32(2u);
        let sy = coef_f32(4u);
        let ty = coef_f32(5u);
        points[i] = vec2<u32>(bitcast<u32>(exact_fma(x, sx, tx)), bitcast<u32>(exact_fma(y, sy, ty)));
        return;
    }
    let px = exact_mul(coef_f32(0u), x) + exact_mul(coef_f32(1u), y) + coef_f32(2u);
    let py = exact_mul(coef_f32(3u), x) + exact_mul(coef_f32(4u), y) + coef_f32(5u);
    points[i] = vec2<u32>(bitcast<u32>(px), bitcast<u32>(py));
}

// Float perspective points; `w` too close to zero makes the point NaN.
@compute @workgroup_size(64)
fn points_perspective(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = params.fargs.x;
    let i = flat(id, groups);
    if (i >= point_count()) {
        return;
    }
    let p = window_point(i);
    let x = f32(p.x);
    let y = f32(p.y);
    let nx = exact_mul(coef_f32(0u), x) + exact_mul(coef_f32(1u), y) + coef_f32(2u);
    let ny = exact_mul(coef_f32(3u), x) + exact_mul(coef_f32(4u), y) + coef_f32(5u);
    let w = exact_mul(coef_f32(6u), x) + exact_mul(coef_f32(7u), y) + coef_f32(8u);
    if (abs(w) <= 1.1920929e-7) {
        points[i] = vec2<u32>(0x7fc00000u, 0x7fc00000u);
        return;
    }
    points[i] = vec2<u32>(bitcast<u32>(safe_div(nx, w)), bitcast<u32>(safe_div(ny, w)));
}

// The i64 coefficient at word `i` of `coef`.
fn coef_i64(i: u32) -> vec2<u32> {
    return vec2<u32>(coef[i], coef[i + 1u]);
}

fn i64_is_neg(a: vec2<u32>) -> bool {
    return (a.y >> 31u) == 1u;
}

fn i64_neg(a: vec2<u32>) -> vec2<u32> {
    return u64_add(vec2<u32>(~a.x, ~a.y), vec2<u32>(1u, 0u));
}

// `value as f32` for an i64.
fn i64_to_f32(v: vec2<u32>) -> f32 {
    if (i64_is_neg(v)) {
        return -u64_to_f32(i64_neg(v));
    }
    return u64_to_f32(v);
}

// m0 * x + m1 * y + m2, wrapping (the host keeps this exact).
fn i64_linear(m: u32, x: u32, y: u32) -> vec2<u32> {
    return u64_add(u64_add(u64_mul32(coef_i64(m), x), u64_mul32(coef_i64(m + 2u), y)), coef_i64(m + 4u));
}

// `fixed_round_to_i32`, as the f32 the nearest sampler takes (exact to the
// image's coordinates, which is all it clamps to).
fn fixed_round(v: vec2<u32>) -> f32 {
    let negative = i64_is_neg(v);
    let mag = select(v, i64_neg(v), negative);
    let rounded = u64_shr(u64_add(mag, vec2<u32>(32768u, 0u)), 16u);
    var value = 2147483648.0;
    if (rounded.y == 0u) {
        value = f32(rounded.x);
    }
    return select(value, -value, negative);
}

// Fixed-point (16.16) affine points: the float a linear sample takes, or the
// rounded nearest coordinates.
@compute @workgroup_size(64)
fn points_affine_fixed(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = params.fargs.x;
    let i = flat(id, groups);
    if (i >= point_count()) {
        return;
    }
    let p = window_point(i);
    let fx = i64_linear(0u, p.x, p.y);
    let fy = i64_linear(6u, p.x, p.y);
    if (params.extra.z == FIXED_ROUND) {
        points[i] = vec2<u32>(bitcast<u32>(fixed_round(fx)), bitcast<u32>(fixed_round(fy)));
        return;
    }
    let scale = 1.0 / 65536.0;
    points[i] = vec2<u32>(bitcast<u32>(exact_mul(i64_to_f32(fx), scale)), bitcast<u32>(exact_mul(i64_to_f32(fy), scale)));
}

// Fixed-point perspective points: the num / den quotient of the i64 rows.
@compute @workgroup_size(64)
fn points_perspective_fixed(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = params.fargs.x;
    let i = flat(id, groups);
    if (i >= point_count()) {
        return;
    }
    let p = window_point(i);
    let nx = i64_linear(0u, p.x, p.y);
    let ny = i64_linear(6u, p.x, p.y);
    let w = i64_linear(12u, p.x, p.y);
    if (w.x == 0u && w.y == 0u) {
        points[i] = vec2<u32>(0x7fc00000u, 0x7fc00000u);
        return;
    }
    let wf = i64_to_f32(w);
    points[i] = vec2<u32>(bitcast<u32>(safe_div(i64_to_f32(nx), wf)), bitcast<u32>(safe_div(i64_to_f32(ny), wf)));
}

// ---------------------------------------------------------------- samplers

// The result byte of a sampled value.
fn round_byte(sum: f32) -> u32 {
    return u32(clamp(rust_round(sum), 0.0, 255.0));
}

fn sample_nearest(p: vec2<f32>, ch: u32) -> u32 {
    return tap(to_i32(rust_round(p.x)), to_i32(rust_round(p.y)), ch);
}

fn sat_add1(a: i32) -> i32 {
    return select(a + 1i, a, a == 2147483647i);
}

fn sample_linear(p: vec2<f32>, ch: u32) -> u32 {
    let x0f = floor(p.x);
    let y0f = floor(p.y);
    let wx = p.x - x0f;
    let wy = p.y - y0f;
    let x0 = to_i32(x0f);
    let y0 = to_i32(y0f);
    let x1 = sat_add1(x0);
    let y1 = sat_add1(y0);
    let p00 = tap(x0, y0, ch);
    let p10 = tap(x1, y0, ch);
    let p01 = tap(x0, y1, ch);
    let p11 = tap(x1, y1, ch);
    if (p00 == REFUSE || p10 == REFUSE || p01 == REFUSE || p11 == REFUSE) {
        return REFUSE;
    }
    let top = exact_fma(f32(p00), 1.0 - wx, exact_mul(f32(p10), wx));
    let bottom = exact_fma(f32(p01), 1.0 - wx, exact_mul(f32(p11), wx));
    return round_byte(exact_fma(top, 1.0 - wy, exact_mul(bottom, wy)));
}

fn sample_fixed(p: vec2<f32>, ch: u32) -> u32 {
    let qx = to_i32(round(exact_mul(p.x, 32.0)));
    let qy = to_i32(round(exact_mul(p.y, 32.0)));
    let x = qx >> 5u;
    let y = qy >> 5u;
    let fx = u32(qx & 31i);
    let fy = u32(qy & 31i);
    let p00 = tap(x, y, ch);
    let p10 = tap(x + 1i, y, ch);
    let p01 = tap(x, y + 1i, ch);
    let p11 = tap(x + 1i, y + 1i, ch);
    if (p00 == REFUSE || p10 == REFUSE || p01 == REFUSE || p11 == REFUSE) {
        return REFUSE;
    }
    let top = (32u - fx) * p00 + fx * p10;
    let bottom = (32u - fx) * p01 + fx * p11;
    return ((32u - fy) * top + fy * bottom + 512u) >> 10u;
}

// OpenCV's interpolateCubic, in the CPU's order of operations (A = -0.75).
fn cubic_weights(x: f32) -> array<f32, 4> {
    let t = x + 1.0;
    let w0 = exact_mul(exact_mul(exact_mul(-0.75, t) + 3.75, t) - 6.0, t) + 3.0;
    let w1 = exact_mul(exact_mul(exact_mul(1.25, x) - 2.25, x), x) + 1.0;
    let u = 1.0 - x;
    let w2 = exact_mul(exact_mul(exact_mul(1.25, u) - 2.25, u), u) + 1.0;
    // The chain keeps its order through `exact_keep`: NVIDIA's compiler
    // reassociates a plain chain of adds (half of these weights came out an
    // ulp off).
    return array<f32, 4>(w0, w1, w2, exact_keep(exact_keep(1.0 - w0) - w1) - w2);
}

fn sample_cubic(p: vec2<f32>, ch: u32) -> u32 {
    let x_floor = floor(p.x);
    let y_floor = floor(p.y);
    let wx = cubic_weights(p.x - x_floor);
    let wy = cubic_weights(p.y - y_floor);
    let x_first = sat_sub(to_i32(x_floor), 1i);
    let y_first = sat_sub(to_i32(y_floor), 1i);
    var sum = 0.0;
    for (var ky = 0u; ky < 4u; ky++) {
        var horizontal = 0.0;
        let y = y_first + i32(ky);
        for (var kx = 0u; kx < 4u; kx++) {
            let value = tap(x_first + i32(kx), y, ch);
            if (value == REFUSE) {
                return REFUSE;
            }
            horizontal = exact_fma(f32(value), wx[kx], horizontal);
        }
        sum = exact_fma(horizontal, wy[ky], sum);
    }
    return round_byte(sum);
}

fn sat_sub(a: i32, b: i32) -> i32 {
    return select(a - b, -2147483647i - 1i, a <= -2147483647i - 1i + b);
}

@compute @workgroup_size(64)
fn run_sample(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = params.fargs.x;
    let word = flat(id, groups);
    if (word >= params.dst.z) {
        return;
    }
    let bpp = params.src.z;
    let total = params.dst.x * params.dst.y * bpp;
    let mode = params.extra.z;
    var v = 0u;
    var refused = 0u;
    for (var k = 0u; k < 4u; k++) {
        let byte = word * 4u + k;
        if (byte < total) {
            let pixel = byte / bpp;
            let ch = byte % bpp;
            let raw = points[pixel];
            var value = 0u;
            if (!finite_bits(raw.x) || !finite_bits(raw.y)) {
                value = non_finite_value();
            } else {
                let p = vec2<f32>(bitcast<f32>(raw.x), bitcast<f32>(raw.y));
                switch mode {
                    case SAMPLE_NEAREST: {
                        value = sample_nearest(p, ch);
                    }
                    case SAMPLE_LINEAR: {
                        value = sample_linear(p, ch);
                    }
                    case SAMPLE_FIXED: {
                        value = sample_fixed(p, ch);
                    }
                    default: {
                        value = sample_cubic(p, ch);
                    }
                }
            }
            if (value == REFUSE) {
                refused = 1u;
            } else {
                v |= value << (k * 8u);
            }
        }
    }
    dst[word] = v;
    flags[word] = refused;
}
