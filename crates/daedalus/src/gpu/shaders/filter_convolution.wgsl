// filter.convolution on the GPU: `ConvolveLuma` and `ConvolveLumaF32` of the
// tight luma (luma_source.wgsl), every tap read through the border rule.
//
// Slots: 2 the output bytes, 3 the integer weights, 4 the f32 weights.
// `args` holds the kernel's width, height, anchor x and y; for the integer
// form `extra.x` the divisor and `extra.y` the offset (both as i32 bits);
// `fargs` the f32 scale and offset.

@group(0) @binding(3) var<storage, read_write> dst: array<u32>;
@group(0) @binding(4) var<storage, read> kernel_i: array<i32>;
@group(0) @binding(5) var<storage, read> kernel_f: array<f32>;

fn int_pixel(x: i32, y: i32) -> u32 {
    let w = i32(params.size.x);
    let h = i32(params.size.y);
    let kw = i32(params.args.x);
    let kh = i32(params.args.y);
    let ax = i32(params.args.z);
    let ay = i32(params.args.w);
    var sum = 0i;
    for (var ky = 0i; ky < kh; ky++) {
        for (var kx = 0i; kx < kw; kx++) {
            let value = i32(border_luma(0u, x + kx - ax, y + ky - ay, w, h));
            sum += value * kernel_i[ky * kw + kx];
        }
    }
    let divisor = bitcast<i32>(params.extra.x);
    let offset = bitcast<i32>(params.extra.y);
    return u32(clamp(sum / divisor + offset, 0, 255));
}

@compute @workgroup_size(64)
fn convolve_int(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            out |= int_pixel(i32(i % params.size.x), i32(i / params.size.x)) << (k * 8u);
        }
    }
    dst[word] = out;
}

// One f32 source: its sign, the mantissa as an integer and the exponent of
// its unit bit (zero and subnormal inputs included).
struct Unpacked {
    negative: bool,
    mantissa: u32,
    exponent: i32,
}

fn unpack_f32(v: f32) -> Unpacked {
    let bits = bitcast<u32>(v);
    let e = i32((bits >> 23u) & 255u);
    let fraction = bits & 0x7fffffu;
    if (e == 0) {
        return Unpacked((bits >> 31u) == 1u, fraction, -149);
    }
    return Unpacked((bits >> 31u) == 1u, fraction | 0x800000u, e - 150);
}

fn u128_of(m: vec2<u32>) -> vec4<u32> {
    return vec4<u32>(m.x, m.y, 0u, 0u);
}

// The byte `a.mul_add(b, c).round().clamp(0.0, 255.0) as u8` produces, in
// integers (no float operation can be fused or contracted): the exact
// product and sum with a sticky bit, rounded once to 24 bits, ties to even,
// then rounded half away from zero to an integer and clamped.
fn fused_byte(a: f32, b: f32, c: f32) -> u32 {
    let ua = unpack_f32(a);
    let ub = unpack_f32(b);
    let uc = unpack_f32(c);
    let product = mul_wide(ua.mantissa, ub.mantissa);
    let product_negative = ua.negative != ub.negative;
    var p = u128_of(product);
    var q = vec4<u32>(uc.mantissa, 0u, 0u, 0u);
    var ep = ua.exponent + ub.exponent;
    var eq = uc.exponent;
    let p_zero = u64_is_zero(product);
    let q_zero = uc.mantissa == 0u;
    if (p_zero && q_zero) {
        return 0u;
    }
    // Each operand with its top bit at bit 120.
    if (!p_zero) {
        let s = u128_clz(p) - 7u;
        p = u128_shl(p, s);
        ep -= i32(s);
    }
    if (!q_zero) {
        let s = u128_clz(q) - 7u;
        q = u128_shl(q, s);
        eq -= i32(s);
    }
    var hi = p;
    var lo = q;
    var e_hi = ep;
    var e_lo = eq;
    var neg_hi = product_negative;
    var neg_lo = uc.negative;
    if (p_zero || (!q_zero && (eq > ep || (eq == ep && u128_lt(p, q))))) {
        hi = q;
        lo = p;
        e_hi = eq;
        e_lo = ep;
        neg_hi = uc.negative;
        neg_lo = product_negative;
    }
    let lo_zero = (p_zero || q_zero);
    if (!lo_zero) {
        let gap = u32(e_hi - e_lo);
        if (gap >= 128u) {
            lo = vec4<u32>(1u, 0u, 0u, 0u);
        } else {
            let kept = u128_shr(lo, gap);
            // Bits shifted out stick to the lowest bit.
            if (any(u128_shl(kept, gap) != lo)) {
                lo = vec4<u32>(kept.x | 1u, kept.y, kept.z, kept.w);
            } else {
                lo = kept;
            }
        }
    }
    var mag: vec4<u32>;
    var negative = neg_hi;
    if (lo_zero) {
        mag = hi;
    } else if (neg_hi == neg_lo) {
        mag = u128_add(hi, lo);
    } else {
        mag = u128_sub(hi, lo);
        // Cancellation to exactly zero is +0.
        if (u128_is_zero(mag)) {
            return 0u;
        }
    }
    let clz = u128_clz(mag);
    let top = 127u - clz;
    // `mag` = m * 2^(top - 23) and bits below; round to 24 bits, ties to even.
    var m24: u32;
    var e = e_hi;
    if (top <= 23u) {
        m24 = mag.x << (23u - top);
        e -= i32(23u - top);
    } else {
        let s = top - 23u;
        let kept = u128_shr(mag, s);
        let remainder = u128_sub(mag, u128_shl(kept, s));
        let half = u128_shl(vec4<u32>(1u, 0u, 0u, 0u), s - 1u);
        m24 = kept.x;
        e += i32(s);
        let above = u128_lt(half, remainder);
        let tie = !any(remainder != half);
        if (above || (tie && (m24 & 1u) == 1u)) {
            m24 += 1u;
        }
    }
    if (negative) {
        return 0u;
    }
    // `m24` is at least 2^23 here: e >= 0 is far above 255, and past 25 bits of
    // shift the value is below a half.
    if (e >= 0) {
        return 255u;
    }
    let shift = u32(-e);
    if (shift >= 26u) {
        return 0u;
    }
    let whole = m24 >> shift;
    let fraction = m24 - (whole << shift);
    let half = 1u << (shift - 1u);
    return min(whole + select(0u, 1u, fraction >= half), 255u);
}

fn u128_is_zero(a: vec4<u32>) -> bool {
    return (a.x | a.y | a.z | a.w) == 0u;
}

fn f32_pixel(x: i32, y: i32) -> u32 {
    let w = i32(params.size.x);
    let h = i32(params.size.y);
    let kw = i32(params.args.x);
    let kh = i32(params.args.y);
    let ax = i32(params.args.z);
    let ay = i32(params.args.w);
    var sum = 0.0f;
    for (var ky = 0i; ky < kh; ky++) {
        for (var kx = 0i; kx < kw; kx++) {
            let value = f32(border_luma(0u, x + kx - ax, y + ky - ay, w, h));
            sum = (sum + exact_mul(value, kernel_f[ky * kw + kx])) + exact_zero;
        }
    }
    return fused_byte(sum, params.fargs.y, params.fargs.z);
}

@compute @workgroup_size(64)
fn convolve_f32(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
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
            out |= f32_pixel(i32(i % params.size.x), i32(i / params.size.x)) << (k * 8u);
        }
    }
    dst[word] = out;
}
