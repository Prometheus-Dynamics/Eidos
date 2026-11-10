// `draw.overlays` on the GPU (`gpu::GpuDraw`): the frame decoded into a canvas
// of one RGBA word a pixel, the overlays per pixel on it, primitives painted
// tile by tile in the CPU's draw order, and the canvas encoded back. Each
// pixel word has one writer: an overlay invocation owns its pixel and a paint
// invocation owns its tile, walking the command list in order, so a later
// primitive paints over an earlier one exactly as the CPU's does.
//
// Follows exact.wgsl and wide.wgsl (`concat!` in `gpu/draw.rs`).
//
// Slots (binding = slot + 1, binding 0 is the uniform): 0 the destination bytes
// (tight), 1 the canvas, 2 the output bytes, 3 the source image (a packed
// overlay, a mask, a heat map, u32 labels), 4 the commands.

struct Params {
    // width, height, tiles across, tiles down
    size: vec4<u32>,
    // destination: bytes per pixel, red offset, blue offset, 1 for a luma plane
    dst: vec4<u32>,
    // source overlay: bytes per pixel, red offset, blue offset, alpha offset (NONE: opaque)
    src: vec4<u32>,
    // blend, color (RGBA word), the commands, -
    op: vec4<u32>,
    // heat: min, divisor, color map, alpha; labels: background flag, background, alpha, -
    extra: vec4<u32>,
    // exact_zero (0.0), -
    fargs: vec4<f32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> dst_bytes: array<u32>;
@group(0) @binding(2) var<storage, read_write> canvas: array<u32>;
@group(0) @binding(3) var<storage, read_write> out_bytes: array<u32>;
@group(0) @binding(4) var<storage, read> src_image: array<u32>;
@group(0) @binding(5) var<storage, read> cmds: array<u32>;

const NONE: u32 = 0xffffffffu;
const BLEND_REPLACE: u32 = 0u;
const BLEND_OVER: u32 = 1u;
const BLEND_ADD: u32 = 2u;

// One command: words 0..=6 are the kind, the blend, the color and its inclusive
// box of frame pixels (x0, y0, x1, y1), the rest its geometry (`gpu/draw.rs`).
const RECORD: u32 = 24u;
const KIND_BOX: u32 = 0u;
const KIND_LINE: u32 = 1u;
const KIND_CIRCLE: u32 = 2u;
const KIND_ELLIPSE: u32 = 3u;
const KIND_FILL: u32 = 4u;
const KIND_STROKE: u32 = 5u;
const KIND_RING: u32 = 6u;

// A paint invocation owns TILE x TILE pixels.
const TILE: u32 = 32u;
var<private> tile_lo: vec2<i32>;
var<private> tile_hi: vec2<i32>;

fn byte_of(word: u32, k: u32) -> u32 {
    return (word >> (k * 8u)) & 255u;
}

fn dst_byte(i: u32) -> u32 {
    return byte_of(dst_bytes[i >> 2u], i & 3u);
}

fn src_byte(i: u32) -> u32 {
    return byte_of(src_image[i >> 2u], i & 3u);
}

fn rgba(r: u32, g: u32, b: u32, a: u32) -> u32 {
    return r | (g << 8u) | (b << 16u) | (a << 24u);
}

fn pixels() -> u32 {
    return params.size.x * params.size.y;
}

// (s * a + d * (255 - a) + 127) / 255 of each color channel, alpha 255.
fn over(d: u32, c: u32) -> u32 {
    let a = c >> 24u;
    let inv = 255u - a;
    let r = (byte_of(c, 0u) * a + byte_of(d, 0u) * inv + 127u) / 255u;
    let g = (byte_of(c, 1u) * a + byte_of(d, 1u) * inv + 127u) / 255u;
    let b = (byte_of(c, 2u) * a + byte_of(d, 2u) * inv + 127u) / 255u;
    return rgba(r, g, b, 255u);
}

// d + (s * a + 127) / 255 of each color channel, saturating, alpha 255.
fn add(d: u32, c: u32) -> u32 {
    let a = c >> 24u;
    let r = min(byte_of(d, 0u) + (byte_of(c, 0u) * a + 127u) / 255u, 255u);
    let g = min(byte_of(d, 1u) + (byte_of(c, 1u) * a + 127u) / 255u, 255u);
    let b = min(byte_of(d, 2u) + (byte_of(c, 2u) * a + 127u) / 255u, 255u);
    return rgba(r, g, b, 255u);
}

// The CPU's write of color `c` over pixel `d` of the destination.
fn write_pixel(d: u32, c: u32, blend: u32) -> u32 {
    if (params.dst.w == 1u) {
        let src = (byte_of(c, 0u) * 77u + byte_of(c, 1u) * 150u + byte_of(c, 2u) * 29u + 128u) >> 8u;
        let a = c >> 24u;
        if (blend == BLEND_ADD) {
            return min(d + (src * a + 127u) / 255u, 255u);
        }
        return (src * a + d * (255u - a) + 127u) / 255u;
    }
    if (blend == BLEND_REPLACE) {
        return c;
    }
    if (blend == BLEND_OVER) {
        return over(d, c);
    }
    return add(d, c);
}

fn flat(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 256u;
}

@compute @workgroup_size(256)
fn decode_dst(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat(id, groups);
    if (i >= pixels()) {
        return;
    }
    let l = params.dst;
    let b = i * l.x;
    if (l.w == 1u) {
        canvas[i] = dst_byte(b);
        return;
    }
    var a = 255u;
    if (l.x == 4u) {
        a = dst_byte(b + 3u);
    }
    canvas[i] = rgba(dst_byte(b + l.y), dst_byte(b + 1u), dst_byte(b + l.z), a);
}

@compute @workgroup_size(256)
fn encode_out(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let k = flat(id, groups);
    let l = params.dst;
    let bytes = pixels() * l.x;
    if (k * 4u >= bytes) {
        return;
    }
    var word = 0u;
    for (var m = 0u; m < 4u; m++) {
        let i = k * 4u + m;
        if (i >= bytes) {
            break;
        }
        let p = canvas[i / l.x];
        let at = i % l.x;
        var v: u32;
        if (l.w == 1u) {
            v = p & 255u;
        } else if (at == l.y) {
            v = byte_of(p, 0u);
        } else if (at == l.z) {
            v = byte_of(p, 2u);
        } else if (at == 1u) {
            v = byte_of(p, 1u);
        } else {
            v = byte_of(p, 3u);
        }
        word |= v << (m * 8u);
    }
    out_bytes[k] = word;
}

@compute @workgroup_size(256)
fn overlay_frame(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat(id, groups);
    if (i >= pixels()) {
        return;
    }
    let l = params.src;
    let b = i * l.x;
    var a = 255u;
    if (l.w != NONE) {
        a = src_byte(b + l.w);
    }
    let c = rgba(src_byte(b + l.y), src_byte(b + 1u), src_byte(b + l.z), a);
    let blend = params.op.x;
    if (blend == BLEND_REPLACE) {
        canvas[i] = c;
    } else if (blend == BLEND_OVER) {
        canvas[i] = over(canvas[i], c);
    } else {
        canvas[i] = add(canvas[i], c);
    }
}

@compute @workgroup_size(256)
fn overlay_mask(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat(id, groups);
    if (i >= pixels() || src_byte(i) == 0u) {
        return;
    }
    canvas[i] = write_pixel(canvas[i], params.op.y, params.op.x);
}

@compute @workgroup_size(256)
fn heat_map(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat(id, groups);
    if (i >= pixels()) {
        return;
    }
    let e = params.extra;
    let value = src_byte(i);
    let v = min((max(value, e.x) - e.x) * 255u / e.y, 255u);
    var c: u32;
    if (e.z == 1u) {
        c = rgba(v, v, v, e.w);
    } else {
        c = rgba(v, 0u, 255u - v, e.w);
    }
    canvas[i] = write_pixel(canvas[i], c, params.op.x);
}

@compute @workgroup_size(256)
fn label_map(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat(id, groups);
    if (i >= pixels()) {
        return;
    }
    let label = src_image[i];
    let e = params.extra;
    var c: u32;
    if (label == 0u) {
        if (e.x == 0u) {
            return;
        }
        c = e.y;
    } else {
        var value = label * 0x9e3779b9u;
        value ^= value >> 16u;
        c = rgba(max((value >> 16u) & 255u, 32u), max((value >> 8u) & 255u, 32u), max(value & 255u, 32u), e.z);
    }
    canvas[i] = write_pixel(canvas[i], c, params.op.x);
}

fn plot(x: i32, y: i32, c: u32, blend: u32) {
    if (x < tile_lo.x || y < tile_lo.y || x > tile_hi.x || y > tile_hi.y) {
        return;
    }
    let i = u32(y) * params.size.x + u32(x);
    canvas[i] = write_pixel(canvas[i], c, blend);
}

fn word(base: u32, k: u32) -> u32 {
    return cmds[base + k];
}

fn int_at(base: u32, k: u32) -> i32 {
    return i32(cmds[base + k]);
}

fn float_at(base: u32, k: u32) -> f32 {
    return bitcast<f32>(cmds[base + k]);
}

// a * a, saturating to i32::MAX.
fn sat_square(a: i32) -> i32 {
    let u = u32(abs(a));
    let p = mul_wide(u, u);
    if (p.y != 0u || p.x > 0x7fffffffu) {
        return 2147483647;
    }
    return i32(p.x);
}

fn sat_add(a: i32, b: i32) -> i32 {
    let s = u32(a) + u32(b);
    if (s > 0x7fffffffu) {
        return 2147483647;
    }
    return i32(s);
}

// floor(a / b): the quotient fits a u32 and b <= 2^31.
fn floor_div(a: vec2<u32>, b: u32) -> u32 {
    var rem = 0u;
    var q = 0u;
    for (var i = 0u; i < 64u; i++) {
        var bit: u32;
        if (i < 32u) {
            bit = (a.y >> (31u - i)) & 1u;
        } else {
            bit = (a.x >> (63u - i)) & 1u;
        }
        rem = (rem << 1u) | bit;
        q = q << 1u;
        if (rem >= b) {
            rem -= b;
            q |= 1u;
        }
    }
    return q;
}

// The CPU's Bresenham walk, entered where it comes into this tile: the walk's
// state after t steps has a closed form (minor = floor((2 m t + M) / (2 M))),
// and the loop then steps it as the CPU does.
fn draw_line(base: u32, c: u32, blend: u32) {
    let x0 = int_at(base, 7u);
    let y0 = int_at(base, 8u);
    let x1 = int_at(base, 9u);
    let y1 = int_at(base, 10u);
    let dx = abs(x1 - x0);
    var sx = -1;
    if (x0 < x1) {
        sx = 1;
    }
    let dy = -abs(y1 - y0);
    var sy = -1;
    if (y0 < y1) {
        sy = 1;
    }
    let x_major = dx >= -dy;
    var big = dx;
    var small = -dy;
    if (!x_major) {
        big = -dy;
        small = dx;
    }
    // The steps t that land in this tile on the major axis.
    var t_lo: i32;
    var t_hi: i32;
    if (x_major) {
        if (sx > 0) {
            t_lo = tile_lo.x - x0;
            t_hi = tile_hi.x - x0;
        } else {
            t_lo = x0 - tile_hi.x;
            t_hi = x0 - tile_lo.x;
        }
    } else {
        if (sy > 0) {
            t_lo = tile_lo.y - y0;
            t_hi = tile_hi.y - y0;
        } else {
            t_lo = y0 - tile_hi.y;
            t_hi = y0 - tile_lo.y;
        }
    }
    t_lo = max(t_lo, 0);
    t_hi = min(t_hi, big);
    if (t_lo > t_hi) {
        return;
    }
    let t = u32(t_lo);
    var minor = 0u;
    if (big != 0) {
        let m2 = mul_wide(u32(small) * 2u, t);
        minor = floor_div(u64_add(m2, vec2<u32>(u32(big), 0u)), u32(big) * 2u);
    }
    var x_steps = t;
    var y_steps = minor;
    if (!x_major) {
        x_steps = minor;
        y_steps = t;
    }
    var x = x0 + sx * i32(x_steps);
    var y = y0 + sy * i32(y_steps);
    var err = dx + dy + i32(x_steps) * dy + i32(y_steps) * dx;
    for (var k = t_lo; k <= t_hi; k++) {
        plot(x, y, c, blend);
        let e2 = err * 2;
        if (e2 >= dy) {
            err += dy;
            x += sx;
        }
        if (e2 <= dx) {
            err += dx;
            y += sy;
        }
    }
}

// Rows of a primitive's box, clipped to this tile: (low, high) on one axis.
fn span_lo(base: u32, k: u32, tile: i32) -> i32 {
    return max(int_at(base, k), tile);
}

fn span_hi(base: u32, k: u32, tile: i32) -> i32 {
    return min(int_at(base, k), tile);
}

fn draw_circle(base: u32, c: u32, blend: u32) {
    let cx = int_at(base, 7u);
    let cy = int_at(base, 8u);
    let r = int_at(base, 9u);
    let filled = word(base, 10u) == 1u;
    let r2 = sat_square(r);
    let inner = sat_square(max(r - 1, 0));
    for (var y = span_lo(base, 4u, tile_lo.y); y <= span_hi(base, 6u, tile_hi.y); y++) {
        let dy = y - cy;
        for (var x = span_lo(base, 3u, tile_lo.x); x <= span_hi(base, 5u, tile_hi.x); x++) {
            let dx = x - cx;
            let d2 = sat_add(sat_square(dx), sat_square(dy));
            if (d2 <= r2 && (filled || d2 >= inner)) {
                plot(x, y, c, blend);
            }
        }
    }
}

fn draw_ellipse(base: u32, c: u32, blend: u32) {
    let cx = int_at(base, 7u);
    let cy = int_at(base, 8u);
    let filled = word(base, 9u) == 1u;
    let rx2 = float_at(base, 10u);
    let ry2 = float_at(base, 11u);
    for (var y = span_lo(base, 4u, tile_lo.y); y <= span_hi(base, 6u, tile_hi.y); y++) {
        let dy = f32(y - cy);
        for (var x = span_lo(base, 3u, tile_lo.x); x <= span_hi(base, 5u, tile_hi.x); x++) {
            let dx = f32(x - cx);
            let value = exact_div(exact_mul(dx, dx), rx2) + exact_div(exact_mul(dy, dy), ry2);
            if ((filled && value <= 1.0) || (!filled && value >= 0.85 && value <= 1.15)) {
                plot(x, y, c, blend);
            }
        }
    }
}

// Scanline fill: the CPU sorts each row's crossings and fills between pairs.
// Whether pixel x is in a pair needs only how many crossings lie below it (G)
// and at or below it (L): it is when an odd number lies in G..=L.
fn draw_fill(base: u32, c: u32, blend: u32) {
    let offset = word(base, 7u);
    let edges = word(base, 8u);
    let start = params.op.z * RECORD + offset;
    let x_lo = span_lo(base, 3u, tile_lo.x);
    let x_hi = span_hi(base, 5u, tile_hi.x);
    for (var y = span_lo(base, 4u, tile_lo.y); y <= span_hi(base, 6u, tile_hi.y); y++) {
        let scan = f32(y) + 0.5;
        var below = array<u32, TILE>();
        var at_or_below = array<u32, TILE>();
        for (var e = 0u; e < edges; e++) {
            let at = start + e * 4u;
            let ax = bitcast<f32>(cmds[at]);
            let ay = bitcast<f32>(cmds[at + 1u]);
            let by = bitcast<f32>(cmds[at + 2u]);
            let run = bitcast<f32>(cmds[at + 3u]);
            if (scan < min(ay, by) || scan >= max(ay, by)) {
                continue;
            }
            let t = exact_div(scan - ay, by - ay);
            let v = ax + exact_mul(t, run);
            for (var x = x_lo; x <= x_hi; x++) {
                let k = u32(x - tile_lo.x);
                if (v < f32(x)) {
                    below[k] += 1u;
                }
                if (v <= f32(x)) {
                    at_or_below[k] += 1u;
                }
            }
        }
        for (var x = x_lo; x <= x_hi; x++) {
            let k = u32(x - tile_lo.x);
            if ((below[k] | 1u) <= at_or_below[k]) {
                plot(x, y, c, blend);
            }
        }
    }
}

// The CPU's `put_covered`: the color's alpha scaled by the coverage, blended.
fn plot_covered(x: i32, y: i32, c: u32, blend: u32, coverage: f32) {
    let scaled = u32(exact_mul(clamp(coverage, 0.0, 1.0), 255.0) + 0.5);
    let alpha = ((c >> 24u) * scaled + 127u) / 255u;
    if (alpha == 0u) {
        return;
    }
    var mode = BLEND_OVER;
    if (blend == BLEND_ADD) {
        mode = BLEND_ADD;
    }
    plot(x, y, (c & 0x00ffffffu) | (alpha << 24u), mode);
}

fn draw_stroke(base: u32, c: u32, blend: u32) {
    let flags = word(base, 7u);
    let x_major = (flags & 1u) == 1u;
    let aa = (flags & 2u) == 2u;
    let lo = int_at(base, 8u);
    let hi = int_at(base, 9u);
    let major_start = float_at(base, 10u);
    let minor_start = float_at(base, 11u);
    let slope = float_at(base, 12u);
    let half_band = float_at(base, 13u);
    let limit = float_at(base, 14u);
    let ddx = float_at(base, 15u);
    let ddy = float_at(base, 16u);
    let length_sq = float_at(base, 17u);
    let sx = float_at(base, 18u);
    let sy = float_at(base, 19u);
    let cover = float_at(base, 20u);
    for (var y = span_lo(base, 4u, tile_lo.y); y <= span_hi(base, 6u, tile_hi.y); y++) {
        for (var x = span_lo(base, 3u, tile_lo.x); x <= span_hi(base, 5u, tile_hi.x); x++) {
            var major = y;
            var minor = x;
            if (x_major) {
                major = x;
                minor = y;
            }
            if (major < lo || major > hi) {
                continue;
            }
            let centre = minor_start + exact_mul(f32(major) - major_start, slope);
            let minor_f = f32(minor);
            if (minor_f < floor(centre - half_band) || minor_f > ceil(centre + half_band)) {
                continue;
            }
            let px = f32(x) - sx;
            let py = f32(y) - sy;
            var t = 0.0;
            if (length_sq > 0.0) {
                t = clamp(exact_div(exact_mul(px, ddx) + exact_mul(py, ddy), length_sq), 0.0, 1.0);
            }
            let ex = px - exact_mul(t, ddx);
            let ey = py - exact_mul(t, ddy);
            let distance = exact_sqrt(exact_mul(ex, ex) + exact_mul(ey, ey));
            if (distance <= limit) {
                if (aa) {
                    plot_covered(x, y, c, blend, cover - distance);
                } else {
                    plot(x, y, c, blend);
                }
            }
        }
    }
}

fn draw_ring(base: u32, c: u32, blend: u32) {
    let aa = word(base, 7u) == 1u;
    let cx = float_at(base, 8u);
    let cy = float_at(base, 9u);
    let radius = float_at(base, 10u);
    let limit = float_at(base, 11u);
    let cover = float_at(base, 12u);
    for (var y = span_lo(base, 4u, tile_lo.y); y <= span_hi(base, 6u, tile_hi.y); y++) {
        let dy = f32(y) - cy;
        for (var x = span_lo(base, 3u, tile_lo.x); x <= span_hi(base, 5u, tile_hi.x); x++) {
            let dx = f32(x) - cx;
            let offset = abs(exact_sqrt(exact_mul(dx, dx) + exact_mul(dy, dy)) - radius);
            if (aa) {
                plot_covered(x, y, c, blend, cover - offset);
            } else if (offset <= limit) {
                plot(x, y, c, blend);
            }
        }
    }
}

@compute @workgroup_size(1)
fn paint(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = params.fargs.x;
    let tile = id.x + id.y * groups.x;
    if (tile >= params.size.z * params.size.w) {
        return;
    }
    let tile_x = tile % params.size.z;
    let tile_y = tile / params.size.z;
    tile_lo = vec2<i32>(i32(tile_x * TILE), i32(tile_y * TILE));
    tile_hi = vec2<i32>(
        min(tile_lo.x + i32(TILE), i32(params.size.x)) - 1,
        min(tile_lo.y + i32(TILE), i32(params.size.y)) - 1,
    );
    for (var n = 0u; n < params.op.z; n++) {
        let base = n * RECORD;
        if (int_at(base, 3u) > tile_hi.x || int_at(base, 5u) < tile_lo.x
            || int_at(base, 4u) > tile_hi.y || int_at(base, 6u) < tile_lo.y) {
            continue;
        }
        let blend = word(base, 1u);
        let c = word(base, 2u);
        switch word(base, 0u) {
            case KIND_BOX: {
                for (var y = span_lo(base, 4u, tile_lo.y); y <= span_hi(base, 6u, tile_hi.y); y++) {
                    for (var x = span_lo(base, 3u, tile_lo.x); x <= span_hi(base, 5u, tile_hi.x); x++) {
                        plot(x, y, c, blend);
                    }
                }
            }
            case KIND_LINE: {
                draw_line(base, c, blend);
            }
            case KIND_CIRCLE: {
                draw_circle(base, c, blend);
            }
            case KIND_ELLIPSE: {
                draw_ellipse(base, c, blend);
            }
            case KIND_FILL: {
                draw_fill(base, c, blend);
            }
            case KIND_STROKE: {
                draw_stroke(base, c, blend);
            }
            default: {
                draw_ring(base, c, blend);
            }
        }
    }
}
