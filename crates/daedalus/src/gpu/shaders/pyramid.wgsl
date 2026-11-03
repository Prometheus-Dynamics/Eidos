// The ORB scale pyramid (eidos-features `orb_pyramid`, OpenCV `ORB`):
// level l resized from level l - 1 with OpenCV's bit-exact bilinear resize
// (8-bit fixed-point weights from the host's tables, 16-bit accumulation),
// padded with reflected pixels (BORDER_REFLECT_101), and smoothed with the
// 7x7 Gaussian of sigma 2 in f32 (row taps left to right, then the column
// as k3 c + k4 (d1 + u1) + ..., rounded half to even), the padding
// unsmoothed. A dispatch a level and pass, each with its own uniform block.
//
// Slots (binding = slot + 1): 0 the image (level 0, tight), 1 the padded
// levels (each block 4-byte aligned), 2 their smoothed copies, 3 the resize
// tables (per destination index: source offset, weight of the next), 4 the
// staged uniform blocks, 5 the levels (smoothed origin, stride), 6 the
// keypoints to describe (level, column, row, cos and sin bits, 3 unused),
// 7 the test points (x, y; test t compares points 2t and 2t + 1), 8 the
// descriptors (8 words a keypoint, test 32 w + i at bit i of word w).

struct Params {
    // width, height, stride, block start (bytes)
    level: vec4<u32>,
    // source level: width, height, stride, interior start (bytes)
    source: vec4<u32>,
    // border, x table start, y table start, level index
    misc: vec4<u32>,
    // 0, 0, 0, 0 (`exact_zero`)
    zero: vec4<f32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> image: array<u32>;
@group(0) @binding(2) var<storage, read_write> data: array<u32>;
@group(0) @binding(3) var<storage, read_write> smoothed: array<u32>;
@group(0) @binding(4) var<storage, read> tables: array<vec2<u32>>;
@group(0) @binding(6) var<storage, read> levels: array<vec2<u32>>;
@group(0) @binding(7) var<storage, read> keypoints: array<u32>;
@group(0) @binding(8) var<storage, read> pattern: array<vec2<i32>>;
@group(0) @binding(9) var<storage, read_write> descriptors: array<u32>;

fn image_byte(i: u32) -> u32 {
    return (image[i >> 2u] >> ((i & 3u) * 8u)) & 255u;
}

fn data_byte(i: u32) -> u32 {
    return (data[i >> 2u] >> ((i & 3u) * 8u)) & 255u;
}

fn reflect101(i: i32, len: i32) -> i32 {
    if (len == 1) {
        return 0;
    }
    var p = i;
    loop {
        if (p < 0) {
            p = -p;
        } else if (p >= len) {
            p = 2 * len - p - 2;
        } else {
            break;
        }
    }
    return p;
}

// The source level's interior pixel (x, y).
fn source_at(x: u32, y: u32) -> u32 {
    return data_byte(params.source.w + y * params.source.z + x);
}

// Interior pixel (x, y) of the level: level 0 the image, otherwise the
// exact bilinear resize of the source level.
fn interior(x: u32, y: u32) -> u32 {
    if (params.misc.w == 0u) {
        return image_byte(y * params.level.x + x);
    }
    let row = tables[params.misc.z + y];
    let column = tables[params.misc.y + x];
    let last_row = params.source.y - 1u;
    let last_column = params.source.x - 1u;
    let r0 = row.x;
    let r1 = min(r0 + 1u, last_row);
    let c1 = row.y;
    let c0 = 256u - c1;
    let x0 = column.x;
    let x1 = min(x0 + 1u, last_column);
    let w1 = column.y;
    let w0 = 256u - w1;
    let t0 = c0 * source_at(x0, r0) + c1 * source_at(x0, r1);
    let t1 = c0 * source_at(x1, r0) + c1 * source_at(x1, r1);
    return min((w0 * t0 + w1 * t1 + 32768u) >> 16u, 255u);
}

// Byte `p` of the level's padded block.
fn padded_at(p: u32) -> u32 {
    let w = i32(params.level.x);
    let h = i32(params.level.y);
    if (w == 0 || h == 0) {
        return 0u;
    }
    let b = i32(params.misc.x);
    let stride = params.level.z;
    let x = reflect101(i32(p % stride) - b, w);
    let y = reflect101(i32(p / stride) - b, h);
    return interior(u32(x), u32(y));
}

fn block_len() -> u32 {
    return params.level.z * (params.level.y + 2u * params.misc.x);
}

@compute @workgroup_size(64)
fn pyramid_build(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = id.x + id.y * groups.x * 64u;
    let len = block_len();
    let first = word * 4u;
    if (first >= len) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        if (first + k < len) {
            out |= padded_at(first + k) << (k * 8u);
        }
    }
    data[(params.level.w >> 2u) + word] = out;
}

// 0x3d8fafb1
const K0: f32 = 7.015932351e-02;
// 0x3e06387e
const K1: f32 = 1.310748756e-01;
// 0x3e434a39
const K2: f32 = 1.907128245e-01;
// 0x3e5d4ae0
const K3: f32 = 2.161059380e-01;

// The row taps of padded row `py` centred on padded column `px`.
fn row_taps(start: u32, px: u32, py: u32) -> f32 {
    let at = start + py * params.level.z + px - 3u;
    var s = exact_mul(K0, f32(data_byte(at)));
    s += exact_mul(K1, f32(data_byte(at + 1u)));
    s += exact_mul(K2, f32(data_byte(at + 2u)));
    s += exact_mul(K3, f32(data_byte(at + 3u)));
    s += exact_mul(K2, f32(data_byte(at + 4u)));
    s += exact_mul(K1, f32(data_byte(at + 5u)));
    s += exact_mul(K0, f32(data_byte(at + 6u)));
    return s;
}

fn smoothed_at(p: u32) -> u32 {
    let start = params.level.w;
    let stride = params.level.z;
    let b = params.misc.x;
    let px = p % stride;
    let py = p / stride;
    if (px < b || px >= b + params.level.x || py < b || py >= b + params.level.y) {
        return data_byte(start + p);
    }
    var s = exact_mul(K3, row_taps(start, px, py));
    s += exact_mul(K2, row_taps(start, px, py + 1u) + row_taps(start, px, py - 1u));
    s += exact_mul(K1, row_taps(start, px, py + 2u) + row_taps(start, px, py - 2u));
    s += exact_mul(K0, row_taps(start, px, py + 3u) + row_taps(start, px, py - 3u));
    return u32(clamp(round(s), 0.0, 255.0));
}

@compute @workgroup_size(64)
fn pyramid_smooth(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = id.x + id.y * groups.x * 64u;
    exact_zero = params.zero.x;
    let len = block_len();
    let first = word * 4u;
    if (first >= len) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        if (first + k < len) {
            out |= smoothed_at(first + k) << (k * 8u);
        }
    }
    smoothed[(params.level.w >> 2u) + word] = out;
}

fn smoothed_byte(i: u32) -> u32 {
    return (smoothed[i >> 2u] >> ((i & 3u) * 8u)) & 255u;
}

// BRIEF tests on the smoothed levels: an invocation a descriptor word (32
// tests) of a keypoint (params.level.x of them). The points rotate by the
// keypoint's (cos, sin) as OpenCV's GET_VALUE: x = px a - py b,
// y = px b + py a, each rounded half to even.
@compute @workgroup_size(64)
fn describe(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = id.x + id.y * groups.x * 64u;
    let point = i / 8u;
    let word = i % 8u;
    exact_zero = params.zero.x;
    if (point >= params.level.x) {
        return;
    }
    let at = point * 8u;
    let level = levels[keypoints[at]];
    let stride = i32(level.y);
    let centre = i32(level.x) + i32(keypoints[at + 2u]) * stride + i32(keypoints[at + 1u]);
    let a = bitcast<f32>(keypoints[at + 3u]);
    let b = bitcast<f32>(keypoints[at + 4u]);
    var bits = 0u;
    for (var k = 0u; k < 32u; k++) {
        let t = word * 32u + k;
        var value: array<u32, 2>;
        for (var side = 0u; side < 2u; side++) {
            let p = vec2<f32>(pattern[2u * t + side]);
            let x = exact_mul(p.x, a) - exact_mul(p.y, b);
            let y = exact_mul(p.x, b) + exact_mul(p.y, a);
            value[side] = smoothed_byte(u32(centre + i32(round(y)) * stride + i32(round(x))));
        }
        bits |= select(0u, 1u << k, value[0] < value[1]);
    }
    descriptors[point * 8u + word] = bits;
}
