// Wide integers and soft f64 for WGSL kernels (`gpu::WIDE_WGSL`): the CPU's
// u64 and f64 arithmetic, bit for bit, on GPUs with neither (WGSL has no
// 64-bit integers or f64; see docs/gpu.md, "Wide integers and soft f64").
//
// - u64 is `vec2<u32>(lo, hi)`; u128 is `vec4<u32>` (limb 0 lowest).
// - `u32_to_f32` / `u64_to_f32` round to nearest, ties to even, as Rust's
//   `as f32` does (WGSL leaves the rounding of an inexact conversion to the
//   driver).
// - Soft f64 is `vec2<u32>(lo, hi)` holding the IEEE binary64 bits. `d_add`,
//   `d_sub`, `d_mul`, `d_div` and `d_sqrt` are correctly rounded (to nearest,
//   ties to even) for zeros and normal numbers, which is every value the
//   kernels that use them make (integer counts and their ratios); a result
//   below the normal range flushes to zero and one above it saturates to
//   infinity. No NaN inputs.

// ---------------------------------------------------------------- u64

fn u64_of(lo: u32) -> vec2<u32> {
    return vec2<u32>(lo, 0u);
}

fn u64_add(a: vec2<u32>, b: vec2<u32>) -> vec2<u32> {
    let lo = a.x + b.x;
    return vec2<u32>(lo, a.y + b.y + select(0u, 1u, lo < a.x));
}

fn u64_sub(a: vec2<u32>, b: vec2<u32>) -> vec2<u32> {
    return vec2<u32>(a.x - b.x, a.y - b.y - select(0u, 1u, a.x < b.x));
}

fn u64_lt(a: vec2<u32>, b: vec2<u32>) -> bool {
    return a.y < b.y || (a.y == b.y && a.x < b.x);
}

fn u64_le(a: vec2<u32>, b: vec2<u32>) -> bool {
    return !u64_lt(b, a);
}

fn u64_is_zero(a: vec2<u32>) -> bool {
    return (a.x | a.y) == 0u;
}

// The full product of two u32s.
fn mul_wide(a: u32, b: u32) -> vec2<u32> {
    let a0 = a & 0xffffu;
    let a1 = a >> 16u;
    let b0 = b & 0xffffu;
    let b1 = b >> 16u;
    let p00 = a0 * b0;
    let p01 = a0 * b1;
    let p10 = a1 * b0;
    let p11 = a1 * b1;
    let mid = (p00 >> 16u) + (p01 & 0xffffu) + (p10 & 0xffffu);
    return vec2<u32>((p00 & 0xffffu) | (mid << 16u), p11 + (p01 >> 16u) + (p10 >> 16u) + (mid >> 16u));
}

// `a * b` for a u64 `a` and a u32 `b`, modulo 2^64.
fn u64_mul32(a: vec2<u32>, b: u32) -> vec2<u32> {
    let lo = mul_wide(a.x, b);
    return vec2<u32>(lo.x, lo.y + a.y * b);
}

fn u64_shl(a: vec2<u32>, n: u32) -> vec2<u32> {
    if (n == 0u) {
        return a;
    }
    if (n >= 64u) {
        return vec2<u32>(0u, 0u);
    }
    if (n >= 32u) {
        return vec2<u32>(0u, a.x << (n - 32u));
    }
    return vec2<u32>(a.x << n, (a.y << n) | (a.x >> (32u - n)));
}

fn u64_shr(a: vec2<u32>, n: u32) -> vec2<u32> {
    if (n == 0u) {
        return a;
    }
    if (n >= 64u) {
        return vec2<u32>(0u, 0u);
    }
    if (n >= 32u) {
        return vec2<u32>(a.y >> (n - 32u), 0u);
    }
    return vec2<u32>((a.x >> n) | (a.y << (32u - n)), a.y >> n);
}

// Whether any of the low `n` bits of `a` is set.
fn u64_low_bits(a: vec2<u32>, n: u32) -> bool {
    if (n == 0u) {
        return false;
    }
    if (n >= 64u) {
        return !u64_is_zero(a);
    }
    return !u64_is_zero(u64_sub(a, u64_shl(u64_shr(a, n), n)));
}

fn u64_clz(a: vec2<u32>) -> u32 {
    if (a.y != 0u) {
        return countLeadingZeros(a.y);
    }
    return 32u + countLeadingZeros(a.x);
}

// ---------------------------------------------------------------- u128

fn u128_add(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    var out: vec4<u32>;
    var carry = 0u;
    for (var i = 0u; i < 4u; i++) {
        let s = a[i] + b[i];
        let c1 = select(0u, 1u, s < a[i]);
        let t = s + carry;
        let c2 = select(0u, 1u, t < s);
        out[i] = t;
        carry = c1 + c2;
    }
    return out;
}

fn u128_sub(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    var out: vec4<u32>;
    var borrow = 0u;
    for (var i = 0u; i < 4u; i++) {
        let d = a[i] - b[i];
        let b1 = select(0u, 1u, a[i] < b[i]);
        let t = d - borrow;
        let b2 = select(0u, 1u, d < borrow);
        out[i] = t;
        borrow = b1 + b2;
    }
    return out;
}

fn u128_lt(a: vec4<u32>, b: vec4<u32>) -> bool {
    for (var i = 3; i >= 0; i--) {
        if (a[i] != b[i]) {
            return a[i] < b[i];
        }
    }
    return false;
}

fn u128_shr(a: vec4<u32>, n: u32) -> vec4<u32> {
    let words = n / 32u;
    let bits = n % 32u;
    var out = vec4<u32>(0u);
    for (var i = 0u; i < 4u; i++) {
        let src = i + words;
        if (src < 4u) {
            var v = a[src] >> bits;
            if (bits != 0u && src + 1u < 4u) {
                v |= a[src + 1u] << (32u - bits);
            }
            out[i] = v;
        }
    }
    return out;
}

fn u128_shl(a: vec4<u32>, n: u32) -> vec4<u32> {
    let words = n / 32u;
    let bits = n % 32u;
    var out = vec4<u32>(0u);
    for (var i = 0u; i < 4u; i++) {
        if (i >= words) {
            let src = i - words;
            var v = a[src] << bits;
            if (bits != 0u && src >= 1u) {
                v |= a[src - 1u] >> (32u - bits);
            }
            out[i] = v;
        }
    }
    return out;
}

fn u128_clz(a: vec4<u32>) -> u32 {
    for (var i = 3; i >= 0; i--) {
        if (a[i] != 0u) {
            return u32(3 - i) * 32u + countLeadingZeros(a[i]);
        }
    }
    return 128u;
}

// The full product of two u64s.
fn u64_mul_full(a: vec2<u32>, b: vec2<u32>) -> vec4<u32> {
    let p00 = mul_wide(a.x, b.x);
    let p01 = mul_wide(a.x, b.y);
    let p10 = mul_wide(a.y, b.x);
    let p11 = mul_wide(a.y, b.y);
    var out = vec4<u32>(p00.x, p00.y, p11.x, p11.y);
    out = u128_add(out, vec4<u32>(0u, p01.x, p01.y, 0u));
    out = u128_add(out, vec4<u32>(0u, p10.x, p10.y, 0u));
    return out;
}

// ---------------------------------------------------------------- f32

// 2^k for -126 <= k <= 127.
fn pow2_f32(k: i32) -> f32 {
    return bitcast<f32>(u32(127 + k) << 23u);
}

// `a as f32`: to nearest, ties to even.
fn u32_to_f32(a: u32) -> f32 {
    if (a < 0x1000000u) {
        return f32(a);
    }
    let lz = countLeadingZeros(a);
    let n = a << lz;
    var m = n >> 8u;
    let rest = n & 0xffu;
    if (rest > 0x80u || (rest == 0x80u && (m & 1u) == 1u)) {
        m += 1u;
    }
    // m <= 2^24: exact as an f32.
    return f32(m) * pow2_f32(i32(8u - lz));
}

// `a as f32` for a u64: to nearest, ties to even.
fn u64_to_f32(a: vec2<u32>) -> f32 {
    if (a.y == 0u) {
        return u32_to_f32(a.x);
    }
    let lz = countLeadingZeros(a.y);
    let n = u64_shl(a, lz);
    var m = n.y >> 8u;
    let rest = n.y & 0xffu;
    if (rest > 0x80u || (rest == 0x80u && (n.x != 0u || (m & 1u) == 1u))) {
        m += 1u;
    }
    return f32(m) * pow2_f32(i32(40u - lz));
}

// ---------------------------------------------------------------- soft f64

const D_ZERO: vec2<u32> = vec2<u32>(0u, 0u);

fn d_sign(a: vec2<u32>) -> u32 {
    return a.y >> 31u;
}

// The biased exponent.
fn d_exp(a: vec2<u32>) -> u32 {
    return (a.y >> 20u) & 0x7ffu;
}

fn d_is_zero(a: vec2<u32>) -> bool {
    return d_exp(a) == 0u;
}

// The 53-bit significand with its leading one.
fn d_mant(a: vec2<u32>) -> vec2<u32> {
    return vec2<u32>(a.x, (a.y & 0xfffffu) | 0x100000u);
}

fn d_neg(a: vec2<u32>) -> vec2<u32> {
    return vec2<u32>(a.x, a.y ^ 0x80000000u);
}

fn d_abs(a: vec2<u32>) -> vec2<u32> {
    return vec2<u32>(a.x, a.y & 0x7fffffffu);
}

// `m` (leading one at bit 63, the lowest bit jammed with whatever was
// shifted out) times 2^(e - 63), with sign `s`, rounded to a binary64.
fn d_round(s: u32, e: i32, m: vec2<u32>) -> vec2<u32> {
    var keep = u64_shr(m, 11u);
    let rest = m.x & 0x7ffu;
    var ee = e;
    if (rest > 0x400u || (rest == 0x400u && (keep.x & 1u) == 1u)) {
        keep = u64_add(keep, vec2<u32>(1u, 0u));
        if (keep.y == 0x200000u) {
            keep = u64_shr(keep, 1u);
            ee += 1;
        }
    }
    let biased = ee + 1023;
    if (biased <= 0) {
        return vec2<u32>(0u, s << 31u);
    }
    if (biased >= 2047) {
        return vec2<u32>(0u, (s << 31u) | 0x7ff00000u);
    }
    return vec2<u32>(keep.x, (s << 31u) | (u32(biased) << 20u) | (keep.y & 0xfffffu));
}

fn d_from_u64(a: vec2<u32>) -> vec2<u32> {
    if (u64_is_zero(a)) {
        return D_ZERO;
    }
    let lz = u64_clz(a);
    var m = u64_shl(a, lz);
    // Jam nothing: a u64 has no bits below bit 0.
    return d_round(0u, 63 - i32(lz), m);
}

fn d_from_u32(a: u32) -> vec2<u32> {
    return d_from_u64(vec2<u32>(a, 0u));
}

// `m` shifted right by `n`, its lowest bit or-ed with every bit shifted out.
fn shr_jam(m: vec2<u32>, n: u32) -> vec2<u32> {
    let out = u64_shr(m, n);
    if (u64_low_bits(m, n)) {
        return vec2<u32>(out.x | 1u, out.y);
    }
    return out;
}

// |a| < |b|.
fn d_mag_lt(a: vec2<u32>, b: vec2<u32>) -> bool {
    return u64_lt(vec2<u32>(a.x, a.y & 0x7fffffffu), vec2<u32>(b.x, b.y & 0x7fffffffu));
}

fn d_add(x: vec2<u32>, y: vec2<u32>) -> vec2<u32> {
    if (d_is_zero(y)) {
        if (d_is_zero(x)) {
            // -0 + -0 is -0; any other pair of zeros +0.
            return vec2<u32>(0u, (x.y & y.y) & 0x80000000u);
        }
        return x;
    }
    if (d_is_zero(x)) {
        return y;
    }
    var a = x;
    var b = y;
    if (d_mag_lt(a, b)) {
        a = y;
        b = x;
    }
    let ea = i32(d_exp(a)) - 1023;
    let eb = i32(d_exp(b)) - 1023;
    // Leading one at bit 62, 10 guard bits below the significand.
    let ma = u64_shl(d_mant(a), 10u);
    let mb = shr_jam(u64_shl(d_mant(b), 10u), u32(ea - eb));
    var sum: vec2<u32>;
    if (d_sign(a) == d_sign(b)) {
        sum = u64_add(ma, mb);
    } else {
        sum = u64_sub(ma, mb);
    }
    if (u64_is_zero(sum)) {
        return D_ZERO;
    }
    let lz = u64_clz(sum);
    return d_round(d_sign(a), ea + 1 - i32(lz), u64_shl(sum, lz));
}

fn d_sub(a: vec2<u32>, b: vec2<u32>) -> vec2<u32> {
    return d_add(a, d_neg(b));
}

fn d_mul(a: vec2<u32>, b: vec2<u32>) -> vec2<u32> {
    let s = d_sign(a) ^ d_sign(b);
    if (d_is_zero(a) || d_is_zero(b)) {
        return vec2<u32>(0u, s << 31u);
    }
    let ea = i32(d_exp(a)) - 1023;
    let eb = i32(d_exp(b)) - 1023;
    let p = u64_mul_full(d_mant(a), d_mant(b));
    let lz = u128_clz(p);
    let n = u128_shl(p, lz);
    var m = vec2<u32>(n.z, n.w);
    if ((n.x | n.y) != 0u) {
        m.x |= 1u;
    }
    return d_round(s, ea + eb + 23 - i32(lz), m);
}

fn d_div(a: vec2<u32>, b: vec2<u32>) -> vec2<u32> {
    let s = d_sign(a) ^ d_sign(b);
    if (d_is_zero(a)) {
        // 0 / 0 is the canonical NaN.
        return select(vec2<u32>(0u, s << 31u), vec2<u32>(0u, 0x7ff80000u), d_is_zero(b));
    }
    if (d_is_zero(b)) {
        return vec2<u32>(0u, (s << 31u) | 0x7ff00000u);
    }
    let ea = i32(d_exp(a)) - 1023;
    let eb = i32(d_exp(b)) - 1023;
    var rem = d_mant(a);
    let div = d_mant(b);
    var q = vec2<u32>(0u, 0u);
    for (var i = 0u; i < 64u; i++) {
        q = u64_shl(q, 1u);
        if (!u64_lt(rem, div)) {
            rem = u64_sub(rem, div);
            q.x |= 1u;
        }
        rem = u64_shl(rem, 1u);
    }
    let lz = u64_clz(q);
    var m = u64_shl(q, lz);
    if (!u64_is_zero(rem)) {
        m.x |= 1u;
    }
    return d_round(s, ea - eb - i32(lz), m);
}

fn d_sqrt(a: vec2<u32>) -> vec2<u32> {
    if (d_is_zero(a)) {
        return a;
    }
    var e = i32(d_exp(a)) - 1023;
    var m = d_mant(a);
    if ((e & 1) != 0) {
        m = u64_shl(m, 1u);
        e -= 1;
    }
    // x = m * 2^74 (under 2^128), its root at least 2^63.
    var x = u128_shl(vec4<u32>(m.x, m.y, 0u, 0u), 74u);
    var res = vec4<u32>(0u);
    var bit = vec4<u32>(0u, 0u, 0u, 0x40000000u);
    for (var i = 0u; i < 64u; i++) {
        let trial = u128_add(res, bit);
        res = u128_shr(res, 1u);
        if (!u128_lt(x, trial)) {
            x = u128_sub(x, trial);
            res = u128_add(res, bit);
        }
        bit = u128_shr(bit, 2u);
    }
    var root = vec2<u32>(res.x, res.y);
    if ((x.x | x.y | x.z | x.w) != 0u) {
        root.x |= 1u;
    }
    return d_round(0u, e / 2, root);
}

// a < b for non-NaN values.
fn d_lt(a: vec2<u32>, b: vec2<u32>) -> bool {
    let za = d_is_zero(a);
    let zb = d_is_zero(b);
    if (za && zb) {
        return false;
    }
    let sa = d_sign(a) == 1u && !za;
    let sb = d_sign(b) == 1u && !zb;
    if (sa != sb) {
        return sa;
    }
    if (sa) {
        return d_mag_lt(b, a);
    }
    return d_mag_lt(a, b);
}

fn d_gt(a: vec2<u32>, b: vec2<u32>) -> bool {
    return d_lt(b, a);
}
