// Pyramidal sparse Lucas-Kanade (eidos-motion `SparseLucasKanade`, OpenCV
// `calcOpticalFlowPyrLK`). `lk_reduce` builds a pyramid level from the one
// below it ((a + b + c + d + 2) / 4 per 2x2 block, four output bytes an
// invocation); `lk_track` tracks a point a workgroup, coarse to fine, as the
// CPU's `track_point` does.
//
// The windows are integers as on the CPU (14-bit bilinear weights, values
// with five fractional bits, Scharr derivatives computed from the previous
// level's pixels around the window, zero outside the level), and their sums
// are exact: each invocation sums at most 16 window pixels in an i32, the
// workgroup sums the halves of those (16 bits each) in i32, and the 64-bit
// total is rounded to f32 once, as the CPU's `i64 as f32`. The 2x2 solve,
// the eigenvalue and the error are the CPU's f32 operations in its order,
// kept from fused multiply-adds (`product`), with the divisions and the
// square root corrected from a fused residual (`quotient`, `root`), so a
// driver's contraction or division does not move a track.
//
// Slots (binding = slot + 1): 0 the pyramids (bytes, four a word: every
// level of the previous image, then every level of the current one, each
// starting on a word), 1 the levels (width, height, previous byte offset,
// current byte offset), 2 the points (x, y, guess x, guess y), 3 the results
// (end x, end y as f32 bits; status; error as f32 bits).

struct Params {
    // lk_reduce: source byte offset, destination byte offset, source width, 0
    // lk_track: points, window radius, levels, iteration limit
    size: vec4<u32>,
    // lk_reduce: destination width, height, 0, 0
    // lk_track: top level of a guessed point, whether points carry guesses, 0, 0
    extra: vec4<u32>,
    // lk_track: squared epsilon, minimum eigenvalue, 0, zero (see `product`)
    limits: vec4<f32>,
}

// The window state, written by invocation 0 between the workgroup's passes.
struct Track {
    point: vec2<f32>,
    // The window centre in the current image, in the level's pixels.
    next: vec2<f32>,
    // The current window's top-left while iterating.
    pos: vec2<f32>,
    previous_step: vec2<f32>,
    // The gradient matrix (a11, a12, a22) and its inverse determinant.
    gradient: vec3<f32>,
    inverse: f32,
    error: f32,
    level: i32,
    top: u32,
    status: u32,
    iteration: u32,
    // The window a stage reads: top-left pixel and bilinear weights.
    window: vec2<i32>,
    weights: vec4<i32>,
    // Whether the difference stage measures the final error.
    measure: u32,
}

const TRACKED: u32 = 1u;
const OUT_OF_BOUNDS: u32 = 2u;
const LOW_TEXTURE: u32 = 3u;
const NOT_CONVERGED: u32 = 4u;

const DONE: u32 = 0u;
const SAMPLE: u32 = 1u;
const DIFFERENCE: u32 = 2u;

const WEIGHT_BITS: u32 = 14u;
const WEIGHT_ONE: i32 = 16384;
const VALUE_SHIFT: u32 = 9u;
// 2^-20 (OpenCV's FLT_SCALE).
const GRADIENT_SCALE: f32 = 9.5367431640625e-7;
// f32::EPSILON.
const DETERMINANT_MIN: f32 = 1.1920928955078125e-7;

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read_write> pyramid: array<u32>;
@group(0) @binding(2) var<storage, read> levels: array<vec4<u32>>;
@group(0) @binding(3) var<storage, read> points: array<vec4<f32>>;
@group(0) @binding(4) var<storage, read_write> results: array<vec4<u32>>;

// The previous level's pixels around the window, (size + 3)^2 bytes at
// most 34^2 (radius 15).
var<workgroup> tile: array<u32, 289>;
// The previous window: values, and dx (low half) and dy (high half).
var<workgroup> values: array<i32, 961>;
var<workgroup> grads: array<u32, 961>;
// Each invocation's three sums, split into low and high 16 bits.
var<workgroup> partial: array<array<i32, 6>, 64>;
var<workgroup> track: Track;
var<workgroup> phase: u32;

fn byte_at(i: u32) -> u32 {
    return (pyramid[i >> 2u] >> ((i & 3u) * 8u)) & 255u;
}

@compute @workgroup_size(64)
fn lk_reduce(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = id.x + id.y * groups.x * 64u;
    let width = params.extra.x;
    let len = width * params.extra.y;
    if (word * 4u >= len) {
        return;
    }
    let source = params.size.x;
    let stride = params.size.z;
    var out = 0u;
    for (var b = 0u; b < 4u; b++) {
        let i = word * 4u + b;
        if (i >= len) {
            break;
        }
        let s = source + 2u * (i / width) * stride + 2u * (i % width);
        let sum = byte_at(s) + byte_at(s + 1u) + byte_at(s + stride) + byte_at(s + stride + 1u);
        out |= ((sum + 2u) >> 2u) << (8u * b);
    }
    pyramid[(params.size.y >> 2u) + word] = out;
}

fn reflect101(index: i32, len: i32) -> i32 {
    if (len == 1) {
        return 0;
    }
    var i = index;
    if (i < 0) {
        i = -i;
    }
    if (i >= len) {
        i = 2 * len - 2 - i;
    }
    return clamp(i, 0, len - 1);
}

// Rust's `f32::round` (half away from zero) of a non-negative value.
fn round_away(v: f32) -> f32 {
    let t = trunc(v);
    return select(t, t + 1.0, v - t >= 0.5);
}

fn round_weight(v: i32) -> i32 {
    return (v + (1 << (WEIGHT_BITS - 1u))) >> WEIGHT_BITS;
}

fn round_value(v: i32) -> i32 {
    return (v + (1 << (VALUE_SHIFT - 1u))) >> VALUE_SHIFT;
}

// Floors `p` into `track.window` and its fraction into `track.weights`.
fn split(p: vec2<f32>) {
    let f = floor(p);
    track.window = vec2<i32>(f);
    let a = p - f;
    let fx = clamp(i32(round_away(a.x * 16384.0)), 0, WEIGHT_ONE);
    let fy = clamp(i32(round_away(a.y * 16384.0)), 0, WEIGHT_ONE);
    let w00 = round_weight((WEIGHT_ONE - fx) * (WEIGHT_ONE - fy));
    let w01 = round_weight(fx * (WEIGHT_ONE - fy));
    let w10 = round_weight((WEIGHT_ONE - fx) * fy);
    track.weights = vec4<i32>(w00, w01, w10, WEIGHT_ONE - w00 - w01 - w10);
}

fn window_lost(level: vec4<u32>) -> bool {
    let size = 2 * i32(params.size.y) + 1;
    let w = track.window;
    return w.x < -size || w.y < -size || w.x >= i32(level.x) || w.y >= i32(level.y);
}

// The two's complement 64-bit (low, high) of `hi * 2^16 + lo`.
fn wide(hi: i32, lo: i32) -> vec2<u32> {
    let shifted = u32(hi) << 16u;
    let low = shifted + u32(lo);
    return vec2<u32>(low, u32(hi >> 16u) + select(0u, 1u, low < shifted));
}

// A 64-bit integer rounded to the nearest f32 (ties to even), as `i64 as f32`.
fn wide_to_f32(v: vec2<u32>) -> f32 {
    let negative = (v.y >> 31u) != 0u;
    var lo = v.x;
    var hi = v.y;
    if (negative) {
        lo = ~lo + 1u;
        hi = ~hi + select(0u, 1u, lo == 0u);
    }
    if (hi == 0u && lo < 0x1000000u) {
        let m = f32(lo);
        return select(m, -m, negative);
    }
    var top: u32;
    if (hi != 0u) {
        top = 32u + firstLeadingBit(hi);
    } else {
        top = firstLeadingBit(lo);
    }
    let s = top - 23u;
    var mantissa: u32;
    var rest_hi = 0u;
    var rest_lo: u32;
    if (s >= 32u) {
        mantissa = hi >> (s - 32u);
        rest_hi = hi & ((1u << (s - 32u)) - 1u);
        rest_lo = lo;
    } else {
        mantissa = (lo >> s) | (hi << (32u - s));
        rest_lo = lo & ((1u << s) - 1u);
    }
    var half_hi = 0u;
    var half_lo = 0u;
    if (s >= 33u) {
        half_hi = 1u << (s - 33u);
    } else {
        half_lo = 1u << (s - 1u);
    }
    let above = rest_hi > half_hi || (rest_hi == half_hi && rest_lo > half_lo);
    let tie = rest_hi == half_hi && rest_lo == half_lo;
    if (above || (tie && (mantissa & 1u) == 1u)) {
        mantissa += 1u;
    }
    var exponent = top;
    if (mantissa == 0x1000000u) {
        mantissa >>= 1u;
        exponent += 1u;
    }
    let bits = ((exponent + 127u) << 23u) | (mantissa & 0x7fffffu) | select(0u, 0x80000000u, negative);
    return bitcast<f32>(bits);
}

// 2^-level, exactly.
fn level_scale(level: u32) -> f32 {
    return bitcast<f32>((127u - level) << 23u);
}

fn is_finite(v: f32) -> bool {
    return (bitcast<u32>(v) & 0x7f800000u) != 0x7f800000u;
}

// Invocation 0: the end of a point.
fn finish(index: u32) {
    var status = track.status;
    if (status == TRACKED && !(is_finite(track.next.x) && is_finite(track.next.y))) {
        status = NOT_CONVERGED;
    }
    let error = select(0.0, track.error, status == TRACKED);
    results[index] = vec4<u32>(bitcast<u32>(track.next.x), bitcast<u32>(track.next.y), status, bitcast<u32>(error));
    phase = DONE;
}

// Invocation 0: enters `track.level`, or the first coarser-to-finer level
// whose previous window is inside, and asks for its sampling stage.
fn enter_level(index: u32) {
    let half = f32(params.size.y);
    loop {
        if (track.level < 0) {
            finish(index);
            return;
        }
        let l = u32(track.level);
        if (l != track.top) {
            track.next *= 2.0;
        }
        split(track.point * level_scale(l) - half);
        if (window_lost(levels[l])) {
            if (l == 0u) {
                track.status = OUT_OF_BOUNDS;
            }
            track.level -= 1;
            continue;
        }
        phase = SAMPLE;
        return;
    }
}

// Invocation 0: the level's result starts the next finer level (or, on
// the full-size one, the error stage).
fn end_level(index: u32) {
    let half = f32(params.size.y);
    track.next = track.pos + half;
    if (track.level == 0 && track.status == TRACKED) {
        split(track.pos);
        if (window_lost(levels[0])) {
            track.status = OUT_OF_BOUNDS;
            finish(index);
        } else {
            track.measure = 1u;
            phase = DIFFERENCE;
        }
        return;
    }
    track.level -= 1;
    enter_level(index);
}

// Invocation 0: the next Newton step's difference stage, or the level's end.
fn step_or_end(index: u32) {
    if (track.iteration >= params.size.w) {
        end_level(index);
        return;
    }
    split(track.pos);
    if (window_lost(levels[u32(track.level)])) {
        if (track.level == 0) {
            track.status = OUT_OF_BOUNDS;
        }
        end_level(index);
        return;
    }
    track.measure = 0u;
    phase = DIFFERENCE;
}

// `a * b` rounded on its own, whether or not the driver fuses it into a
// following add: the uniform zero added here (params.limits.w) can only be
// fused into this product (a fused multiply-add of a zero rounds the product
// once, as a multiply does), so the CPU's unfused f32 arithmetic is kept.
fn product(a: f32, b: f32) -> f32 {
    return a * b + params.limits.w;
}

// `a / b` correctly rounded where the driver's division is within an ulp
// or two: one correction from the fused residual (exact with a fused `fma`).
fn quotient(a: f32, b: f32) -> f32 {
    let q = a / b;
    let r = fma(-q, b, a);
    return fma(r, 1.0 / b, q);
}

// `sqrt(a)` correctly rounded the same way: one correction from the fused
// residual.
fn root(a: f32) -> f32 {
    let s = sqrt(a);
    if (s == 0.0) {
        return s;
    }
    return fma(fma(-s, s, a), 0.5 / s, s);
}

// Invocation 0: the gradient matrix from the sampling stage's sums.
fn after_sample(index: u32, xx: f32, xy: f32, yy: f32) {
    let size = 2u * params.size.y + 1u;
    let area = f32(size * size);
    let a11 = xx * GRADIENT_SCALE;
    let a12 = xy * GRADIENT_SCALE;
    let a22 = yy * GRADIENT_SCALE;
    let determinant = product(a11, a22) - product(a12, a12);
    let spread = a11 - a22;
    let min_eigenvalue = quotient(a22 + a11 - root(product(spread, spread) + product(4.0 * a12, a12)), 2.0 * area);
    if (min_eigenvalue < params.limits.y || determinant < DETERMINANT_MIN) {
        if (track.level == 0) {
            track.status = LOW_TEXTURE;
        }
        track.level -= 1;
        enter_level(index);
        return;
    }
    track.gradient = vec3<f32>(a11, a12, a22);
    track.inverse = quotient(1.0, determinant);
    track.pos = track.next - f32(params.size.y);
    track.previous_step = vec2<f32>(0.0);
    track.iteration = 0u;
    step_or_end(index);
}

// Invocation 0: a Newton step from the difference stage's sums, or the error.
fn after_difference(index: u32, d1: f32, d2: f32, absolute: f32) {
    if (track.measure != 0u) {
        let size = 2u * params.size.y + 1u;
        // (absolute / 32) / area: 32 * area is exact, so one rounded
        // division gives the CPU's two.
        track.error = quotient(absolute, 32.0 * f32(size * size));
        finish(index);
        return;
    }
    let a = track.gradient;
    let b1 = d1 * GRADIENT_SCALE;
    let b2 = d2 * GRADIENT_SCALE;
    let step = vec2<f32>(
        product(product(a.y, b2) - product(a.z, b1), track.inverse),
        product(product(a.y, b1) - product(a.x, b2), track.inverse),
    );
    track.pos += step;
    let first = track.iteration == 0u;
    track.iteration += 1u;
    if (product(step.x, step.x) + product(step.y, step.y) <= params.limits.x) {
        end_level(index);
        return;
    }
    if (!first && abs(step.x + track.previous_step.x) < 0.01 && abs(step.y + track.previous_step.y) < 0.01) {
        track.pos -= step * 0.5;
        end_level(index);
        return;
    }
    track.previous_step = step;
    step_or_end(index);
}

fn tile_at(r: u32, c: u32, n: u32) -> i32 {
    let i = r * n + c;
    return i32((tile[i >> 2u] >> ((i & 3u) * 8u)) & 255u);
}

// The Scharr derivatives (dx, dy) at tile pixel (r + 1, c + 1).
fn scharr(r: u32, c: u32, n: u32) -> vec2<i32> {
    let s0 = 3 * (tile_at(r, c, n) + tile_at(r + 2u, c, n)) + 10 * tile_at(r + 1u, c, n);
    let s2 = 3 * (tile_at(r, c + 2u, n) + tile_at(r + 2u, c + 2u, n)) + 10 * tile_at(r + 1u, c + 2u, n);
    let d0 = tile_at(r + 2u, c, n) - tile_at(r, c, n);
    let d1 = tile_at(r + 2u, c + 1u, n) - tile_at(r, c + 1u, n);
    let d2 = tile_at(r + 2u, c + 2u, n) - tile_at(r, c + 2u, n);
    return vec2<i32>(s2 - s0, 3 * (d0 + d2) + 10 * d1);
}

@compute @workgroup_size(64)
fn lk_track(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_id) lid: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let index = wid.x + wid.y * groups.x;
    let radius = params.size.y;
    let size = 2u * radius + 1u;
    let area = size * size;
    if (lid.x == 0u) {
        if (index < params.size.x) {
            let p = points[index];
            let guessed = params.extra.y != 0u;
            track.point = p.xy;
            track.top = select(params.size.z - 1u, params.extra.x, guessed);
            let start = select(p.xy, p.zw, guessed);
            track.next = start * level_scale(track.top);
            track.status = TRACKED;
            track.error = 0.0;
            track.level = i32(track.top);
            enter_level(index);
        } else {
            phase = DONE;
        }
    }
    loop {
        let stage = workgroupUniformLoad(&phase);
        if (stage == DONE) {
            break;
        }
        let level = levels[u32(track.level)];
        let width = i32(level.x);
        let height = i32(level.y);
        let window = track.window;
        let w = track.weights;
        var s0 = 0;
        var s1 = 0;
        var s2 = 0;
        if (stage == SAMPLE) {
            let n = size + 3u;
            for (var word = lid.x; word < (n * n + 3u) / 4u; word += 64u) {
                var packed = 0u;
                for (var b = 0u; b < 4u; b++) {
                    let t = word * 4u + b;
                    if (t < n * n) {
                        let x = reflect101(window.x - 1 + i32(t % n), width);
                        let y = reflect101(window.y - 1 + i32(t / n), height);
                        packed |= byte_at(level.z + u32(y * width + x)) << (8u * b);
                    }
                }
                tile[word] = packed;
            }
            workgroupBarrier();
            for (var k = lid.x; k < area; k += 64u) {
                let r = k / size;
                let c = k % size;
                let value = tile_at(r + 1u, c + 1u, n) * w.x + tile_at(r + 1u, c + 2u, n) * w.y
                    + tile_at(r + 2u, c + 1u, n) * w.z + tile_at(r + 2u, c + 2u, n) * w.w;
                values[k] = round_value(value);
                // The derivative taps (r, c) .. (r + 1, c + 1) of the window,
                // zero outside the level.
                var g = vec2<i32>(0);
                for (var tap = 0u; tap < 4u; tap++) {
                    let tr = r + tap / 2u;
                    let tc = c + tap % 2u;
                    let x = window.x + i32(tc);
                    let y = window.y + i32(tr);
                    if (x >= 0 && y >= 0 && x < width && y < height) {
                        g += scharr(tr, tc, n) * w[tap];
                    }
                }
                let dx = round_weight(g.x);
                let dy = round_weight(g.y);
                grads[k] = (u32(dx) & 0xffffu) | (u32(dy) << 16u);
                s0 += dx * dx;
                s1 += dx * dy;
                s2 += dy * dy;
            }
        } else {
            for (var k = lid.x; k < area; k += 64u) {
                let r = i32(k / size);
                let c = i32(k % size);
                let x0 = u32(reflect101(window.x + c, width));
                let x1 = u32(reflect101(window.x + c + 1, width));
                let y0 = level.w + u32(reflect101(window.y + r, height)) * level.x;
                let y1 = level.w + u32(reflect101(window.y + r + 1, height)) * level.x;
                let value = i32(byte_at(y0 + x0)) * w.x + i32(byte_at(y0 + x1)) * w.y
                    + i32(byte_at(y1 + x0)) * w.z + i32(byte_at(y1 + x1)) * w.w;
                let d = round_value(value) - values[k];
                let g = grads[k];
                let dx = i32(g << 16u) >> 16u;
                let dy = i32(g) >> 16u;
                s0 += d * dx;
                s1 += d * dy;
                s2 += abs(d);
            }
        }
        partial[lid.x] = array<i32, 6>(s0 & 0xffff, s0 >> 16u, s1 & 0xffff, s1 >> 16u, s2 & 0xffff, s2 >> 16u);
        workgroupBarrier();
        for (var stride = 32u; stride > 0u; stride >>= 1u) {
            if (lid.x < stride) {
                for (var s = 0u; s < 6u; s++) {
                    partial[lid.x][s] += partial[lid.x + stride][s];
                }
            }
            workgroupBarrier();
        }
        if (lid.x == 0u) {
            let p = partial[0];
            let a = wide_to_f32(wide(p[1], p[0]));
            let b = wide_to_f32(wide(p[3], p[2]));
            let c = wide_to_f32(wide(p[5], p[4]));
            if (stage == SAMPLE) {
                after_sample(index, a, b, c);
            } else {
                after_difference(index, a, b, c);
            }
        }
    }
}
