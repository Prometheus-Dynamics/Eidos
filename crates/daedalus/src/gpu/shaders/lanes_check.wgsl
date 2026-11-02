// Every lane operation of lanes.wgsl (prepended) over two byte rows, one
// invocation per 16-byte register: the U8x16 operations, the integer tower
// through I16x8 and I32x4 (as eidos_frame's vector-layer tests run it),
// and the exact F32x4 operations on floats made from the bytes.
//
// Slots (binding = slot + 1): 0 and 1 the rows (bytes packed four a word),
// 2 the byte outputs (one row of the input's length per operation), 3 the
// f32 outputs (one value per lane and operation).

const BYTE_OPS: u32 = 18u;
const FLOAT_OPS: u32 = 7u;

struct Params {
    // registers, 0, 0, 0
    size: vec4<u32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> lhs: array<vec4<u32>>;
@group(0) @binding(2) var<storage, read> rhs: array<vec4<u32>>;
@group(0) @binding(3) var<storage, read_write> bytes_out: array<vec4<u32>>;
@group(0) @binding(4) var<storage, read_write> floats_out: array<vec4<f32>>;

fn tower16(op: u32, x: vec4<u32>, y: vec4<u32>) -> vec4<u32> {
    let bias = i16_splat(128);
    switch op {
        case 0u: {
            return i16_wrapping_add(x, y);
        }
        case 1u: {
            return i16_wrapping_sub(x, y);
        }
        case 2u: {
            return i16_wrapping_add(i16_shr(i16_wrapping_mul(i16_wrapping_sub(x, bias), i16_wrapping_sub(y, bias)), 7u), bias);
        }
        default: {
            return i16_shl(i16_min(x, y), 1u);
        }
    }
}

fn tower32(op: u32, x: vec4<i32>, y: vec4<i32>) -> vec4<i32> {
    let bias = vec4<i32>(128);
    switch op {
        case 4u: {
            return (x * 19595 + y * 38470 + 32768) >> vec4<u32>(16u);
        }
        case 5u: {
            return (((x - bias) * (y - bias) * -7) >> vec4<u32>(8u)) + bias;
        }
        default: {
            return clamp(x - y, vec4<i32>(-40), vec4<i32>(40)) + bias;
        }
    }
}

fn tower(op: u32, a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    let a0 = u8_widen_low(a);
    let a1 = u8_widen_high(a);
    let b0 = u8_widen_low(b);
    let b1 = u8_widen_high(b);
    if (op < 4u) {
        return u8_narrow_sat(tower16(op, a0, b0), tower16(op, a1, b1));
    }
    let lo = i16_narrow_sat(tower32(op, i16_widen_low(a0), i16_widen_low(b0)), tower32(op, i16_widen_high(a0), i16_widen_high(b0)));
    let hi = i16_narrow_sat(tower32(op, i16_widen_low(a1), i16_widen_low(b1)), tower32(op, i16_widen_high(a1), i16_widen_high(b1)));
    return u8_narrow_sat(lo, hi);
}

fn byte_op(op: u32, a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    switch op {
        case 0u: {
            return u8_min(a, b);
        }
        case 1u: {
            return u8_max(a, b);
        }
        case 2u: {
            return u8_saturating_add(a, b);
        }
        case 3u: {
            return u8_saturating_sub(a, b);
        }
        case 4u: {
            return u8_and(a, b);
        }
        case 5u: {
            return u8_or(a, b);
        }
        case 6u: {
            return u8_xor(a, b);
        }
        case 7u: {
            return u8_eq_mask(a, b);
        }
        case 8u: {
            return u8_gt_mask(a, b);
        }
        case 9u: {
            return u8_abs_diff(a, b);
        }
        case 10u: {
            return u8_select(u8_gt_mask(a, b), a, u8_saturating_add(b, u8_splat(7u)));
        }
        default: {
            return tower(op - 11u, a, b);
        }
    }
}

// Lanes `4 q..4 q + 4` of a register as floats: `(a - 128) * 0.37` and
// `(b + 1) * 1.3`.
fn float_lanes(r: vec4<u32>, q: u32) -> vec4<u32> {
    return lanes_b4(r[q]);
}

fn float_op(op: u32, a: vec4<f32>, b: vec4<f32>) -> vec4<f32> {
    switch op {
        case 0u: {
            return a + b;
        }
        case 1u: {
            return a - b;
        }
        case 2u: {
            return a * b;
        }
        case 3u: {
            return min(a, b);
        }
        case 4u: {
            return max(a, b);
        }
        case 5u: {
            return abs(a);
        }
        default: {
            return f32_select(i32_mask(a > b), a, b);
        }
    }
}

@compute @workgroup_size(64)
fn lanes_check(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let r = id.x + id.y * groups.x * 64u;
    let n = params.size.x;
    if (r >= n) {
        return;
    }
    let a = lhs[r];
    let b = rhs[r];
    for (var op = 0u; op < BYTE_OPS; op = op + 1u) {
        bytes_out[op * n + r] = byte_op(op, a, b);
    }
    for (var q = 0u; q < 4u; q = q + 1u) {
        let fa = (vec4<f32>(float_lanes(a, q)) - vec4<f32>(128.0)) * 0.37;
        let fb = (vec4<f32>(float_lanes(b, q)) + vec4<f32>(1.0)) * 1.3;
        for (var op = 0u; op < FLOAT_OPS; op = op + 1u) {
            floats_out[(op * n + r) * 4u + q] = float_op(op, fa, fb);
        }
    }
}
