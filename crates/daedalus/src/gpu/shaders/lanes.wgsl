// The vector layer's lane traits in WGSL (eidos_frame::vector), for GPU
// kernels written like the CPU's vector-layer kernels: a register is a
// vec4<u32> of packed lanes (U8x16: four bytes a word; I16x8: two halves a
// word, low lane in the low half) or a vec4 of 32-bit lanes (I32x4,
// F32x4). Lane order is the CPU's: lane i of a U8x16 is byte i % 4 of word
// i / 4, as a little-endian load of the same 16 bytes. Every integer
// operation is exact (wrapping or saturating as the trait's); the f32
// lanes are WGSL's f32 arithmetic (add, sub, mul, min, max and the
// comparisons exact; division and square root within the device's
// rounding).

// ---------------------------------------------------------------- U8x16

fn lanes_b4(w: u32) -> vec4<u32> {
    return vec4<u32>(w & 0xffu, (w >> 8u) & 0xffu, (w >> 16u) & 0xffu, w >> 24u);
}

fn lanes_p4(v: vec4<u32>) -> u32 {
    return (v.x & 0xffu) | ((v.y & 0xffu) << 8u) | ((v.z & 0xffu) << 16u) | ((v.w & 0xffu) << 24u);
}

fn u8_splat(v: u32) -> vec4<u32> {
    return vec4<u32>((v & 0xffu) * 0x01010101u);
}

fn u8_min(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    var out: vec4<u32>;
    for (var k = 0u; k < 4u; k = k + 1u) {
        out[k] = lanes_p4(min(lanes_b4(a[k]), lanes_b4(b[k])));
    }
    return out;
}

fn u8_max(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    var out: vec4<u32>;
    for (var k = 0u; k < 4u; k = k + 1u) {
        out[k] = lanes_p4(max(lanes_b4(a[k]), lanes_b4(b[k])));
    }
    return out;
}

fn u8_saturating_add(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    var out: vec4<u32>;
    for (var k = 0u; k < 4u; k = k + 1u) {
        out[k] = lanes_p4(min(lanes_b4(a[k]) + lanes_b4(b[k]), vec4<u32>(255u)));
    }
    return out;
}

fn u8_saturating_sub(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    var out: vec4<u32>;
    for (var k = 0u; k < 4u; k = k + 1u) {
        let x = lanes_b4(a[k]);
        out[k] = lanes_p4(x - min(x, lanes_b4(b[k])));
    }
    return out;
}

fn u8_and(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    return a & b;
}

fn u8_or(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    return a | b;
}

fn u8_xor(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    return a ^ b;
}

fn u8_not(a: vec4<u32>) -> vec4<u32> {
    return ~a;
}

fn u8_eq_mask(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    var out: vec4<u32>;
    for (var k = 0u; k < 4u; k = k + 1u) {
        out[k] = lanes_p4(select(vec4<u32>(0u), vec4<u32>(255u), lanes_b4(a[k]) == lanes_b4(b[k])));
    }
    return out;
}

fn u8_gt_mask(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    var out: vec4<u32>;
    for (var k = 0u; k < 4u; k = k + 1u) {
        out[k] = lanes_p4(select(vec4<u32>(0u), vec4<u32>(255u), lanes_b4(a[k]) > lanes_b4(b[k])));
    }
    return out;
}

fn u8_abs_diff(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    return u8_saturating_sub(u8_max(a, b), u8_min(a, b));
}

// Lanes of `if_set` where `mask` is all ones, of `if_clear` where zero.
fn u8_select(mask: vec4<u32>, if_set: vec4<u32>, if_clear: vec4<u32>) -> vec4<u32> {
    return (mask & if_set) | (~mask & if_clear);
}

fn u8_any(a: vec4<u32>) -> bool {
    return any(a != vec4<u32>(0u));
}

// The first lane that is not zero, or 16.
fn u8_first_set_lane(a: vec4<u32>) -> u32 {
    for (var k = 0u; k < 4u; k = k + 1u) {
        if (a[k] != 0u) {
            return 4u * k + firstTrailingBit(a[k]) / 8u;
        }
    }
    return 16u;
}

fn u8_sum_abs_diff(a: vec4<u32>, b: vec4<u32>) -> u32 {
    let d = u8_abs_diff(a, b);
    var s = 0u;
    for (var k = 0u; k < 4u; k = k + 1u) {
        let v = lanes_b4(d[k]);
        s = s + v.x + v.y + v.z + v.w;
    }
    return s;
}

fn u8_reverse(a: vec4<u32>) -> vec4<u32> {
    var out: vec4<u32>;
    for (var k = 0u; k < 4u; k = k + 1u) {
        let w = a[3u - k];
        out[k] = (w >> 24u) | ((w >> 8u) & 0xff00u) | ((w << 8u) & 0xff0000u) | (w << 24u);
    }
    return out;
}

// The lanes as 16-bit lanes: lanes 0..8, then 8..16.
fn u8_widen_low(a: vec4<u32>) -> vec4<u32> {
    let w0 = lanes_b4(a.x);
    let w1 = lanes_b4(a.y);
    return vec4<u32>(w0.x | (w0.y << 16u), w0.z | (w0.w << 16u), w1.x | (w1.y << 16u), w1.z | (w1.w << 16u));
}

fn u8_widen_high(a: vec4<u32>) -> vec4<u32> {
    return u8_widen_low(vec4<u32>(a.z, a.w, 0u, 0u));
}

// Two 16-bit registers to bytes, each lane saturated to 0..=255.
fn u8_narrow_sat(lo: vec4<u32>, hi: vec4<u32>) -> vec4<u32> {
    var out: vec4<u32>;
    for (var k = 0u; k < 2u; k = k + 1u) {
        let a = i16_unpack(lo[2u * k]);
        let b = i16_unpack(lo[2u * k + 1u]);
        out[k] = lanes_p4(vec4<u32>(clamp(vec4<i32>(a, b), vec4<i32>(0), vec4<i32>(255))));
        let c = i16_unpack(hi[2u * k]);
        let d = i16_unpack(hi[2u * k + 1u]);
        out[k + 2u] = lanes_p4(vec4<u32>(clamp(vec4<i32>(c, d), vec4<i32>(0), vec4<i32>(255))));
    }
    return out;
}

// Two 16-bit masks (lanes 0 or -1) to byte masks.
fn u8_narrow_mask(lo: vec4<u32>, hi: vec4<u32>) -> vec4<u32> {
    var out: vec4<u32>;
    for (var k = 0u; k < 2u; k = k + 1u) {
        out[k] = (lo[2u * k] & 0xffu) | ((lo[2u * k] >> 8u) & 0xff00u)
            | ((lo[2u * k + 1u] & 0xffu) << 16u) | ((lo[2u * k + 1u] << 8u) & 0xff000000u);
        out[k + 2u] = (hi[2u * k] & 0xffu) | ((hi[2u * k] >> 8u) & 0xff00u)
            | ((hi[2u * k + 1u] & 0xffu) << 16u) | ((hi[2u * k + 1u] << 8u) & 0xff000000u);
    }
    return out;
}

// Sums of neighbouring lane pairs as 16-bit lanes: of `a` then of `b`.
fn u8_pair_sums_low(a: vec4<u32>) -> vec4<u32> {
    var out: vec4<u32>;
    for (var k = 0u; k < 4u; k = k + 1u) {
        let v = lanes_b4(a[k]);
        out[k] = (v.x + v.y) | ((v.z + v.w) << 16u);
    }
    return out;
}

// ---------------------------------------------------------------- I16x8

fn i16_unpack(w: u32) -> vec2<i32> {
    return vec2<i32>(i32(w << 16u) >> 16u, i32(w) >> 16u);
}

fn i16_pack(v: vec2<i32>) -> u32 {
    return (u32(v.x) & 0xffffu) | (u32(v.y) << 16u);
}

fn i16_splat(v: i32) -> vec4<u32> {
    return vec4<u32>(i16_pack(vec2<i32>(v, v)));
}

fn i16_wrapping_add(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    var out: vec4<u32>;
    for (var k = 0u; k < 4u; k = k + 1u) {
        out[k] = i16_pack(i16_unpack(a[k]) + i16_unpack(b[k]));
    }
    return out;
}

fn i16_wrapping_sub(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    var out: vec4<u32>;
    for (var k = 0u; k < 4u; k = k + 1u) {
        out[k] = i16_pack(i16_unpack(a[k]) - i16_unpack(b[k]));
    }
    return out;
}

fn i16_wrapping_mul(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    var out: vec4<u32>;
    for (var k = 0u; k < 4u; k = k + 1u) {
        out[k] = i16_pack(i16_unpack(a[k]) * i16_unpack(b[k]));
    }
    return out;
}

fn i16_min(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    var out: vec4<u32>;
    for (var k = 0u; k < 4u; k = k + 1u) {
        out[k] = i16_pack(min(i16_unpack(a[k]), i16_unpack(b[k])));
    }
    return out;
}

fn i16_max(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    var out: vec4<u32>;
    for (var k = 0u; k < 4u; k = k + 1u) {
        out[k] = i16_pack(max(i16_unpack(a[k]), i16_unpack(b[k])));
    }
    return out;
}

fn i16_eq_mask(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    var out: vec4<u32>;
    for (var k = 0u; k < 4u; k = k + 1u) {
        out[k] = i16_pack(select(vec2<i32>(0), vec2<i32>(-1), i16_unpack(a[k]) == i16_unpack(b[k])));
    }
    return out;
}

fn i16_gt_mask(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    var out: vec4<u32>;
    for (var k = 0u; k < 4u; k = k + 1u) {
        out[k] = i16_pack(select(vec2<i32>(0), vec2<i32>(-1), i16_unpack(a[k]) > i16_unpack(b[k])));
    }
    return out;
}

fn i16_shr(a: vec4<u32>, n: u32) -> vec4<u32> {
    var out: vec4<u32>;
    for (var k = 0u; k < 4u; k = k + 1u) {
        out[k] = i16_pack(i16_unpack(a[k]) >> vec2<u32>(n));
    }
    return out;
}

fn i16_shl(a: vec4<u32>, n: u32) -> vec4<u32> {
    var out: vec4<u32>;
    for (var k = 0u; k < 4u; k = k + 1u) {
        out[k] = i16_pack(i16_unpack(a[k]) << vec2<u32>(n));
    }
    return out;
}

fn i16_shr_logical(a: vec4<u32>, n: u32) -> vec4<u32> {
    var out: vec4<u32>;
    for (var k = 0u; k < 4u; k = k + 1u) {
        let w = a[k];
        out[k] = ((w & 0xffffu) >> n) | (((w >> 16u) >> n) << 16u);
    }
    return out;
}

// The high halves of the signed and the unsigned 32-bit products.
fn i16_mul_high(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    var out: vec4<u32>;
    for (var k = 0u; k < 4u; k = k + 1u) {
        out[k] = i16_pack((i16_unpack(a[k]) * i16_unpack(b[k])) >> vec2<u32>(16u));
    }
    return out;
}

fn i16_mul_high_unsigned(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    var out: vec4<u32>;
    for (var k = 0u; k < 4u; k = k + 1u) {
        let x = vec2<u32>(a[k] & 0xffffu, a[k] >> 16u);
        let y = vec2<u32>(b[k] & 0xffffu, b[k] >> 16u);
        let p = (x * y) >> vec2<u32>(16u);
        out[k] = p.x | (p.y << 16u);
    }
    return out;
}

// Lane pairs multiplied and summed as 32-bit lanes (wrapping).
fn i16_mul_add_pairs(a: vec4<u32>, b: vec4<u32>) -> vec4<i32> {
    var out: vec4<i32>;
    for (var k = 0u; k < 4u; k = k + 1u) {
        let p = i16_unpack(a[k]) * i16_unpack(b[k]);
        out[k] = p.x + p.y;
    }
    return out;
}

// The lanes as 32-bit lanes: lanes 0..4, then 4..8.
fn i16_widen_low(a: vec4<u32>) -> vec4<i32> {
    return vec4<i32>(i16_unpack(a.x), i16_unpack(a.y));
}

fn i16_widen_high(a: vec4<u32>) -> vec4<i32> {
    return vec4<i32>(i16_unpack(a.z), i16_unpack(a.w));
}

// Two 32-bit registers to 16-bit lanes, each saturated.
fn i16_narrow_sat(lo: vec4<i32>, hi: vec4<i32>) -> vec4<u32> {
    let a = clamp(lo, vec4<i32>(-32768), vec4<i32>(32767));
    let b = clamp(hi, vec4<i32>(-32768), vec4<i32>(32767));
    return vec4<u32>(i16_pack(a.xy), i16_pack(a.zw), i16_pack(b.xy), i16_pack(b.zw));
}

// ---------------------------------------------------------------- I32x4

fn i32_mask(c: vec4<bool>) -> vec4<i32> {
    return select(vec4<i32>(0), vec4<i32>(-1), c);
}

fn i32_select(mask: vec4<i32>, if_set: vec4<i32>, if_clear: vec4<i32>) -> vec4<i32> {
    return (mask & if_set) | (~mask & if_clear);
}

// ---------------------------------------------------------------- F32x4

fn f32_select(mask: vec4<i32>, if_set: vec4<f32>, if_clear: vec4<f32>) -> vec4<f32> {
    return bitcast<vec4<f32>>(i32_select(mask, bitcast<vec4<i32>>(if_set), bitcast<vec4<i32>>(if_clear)));
}
