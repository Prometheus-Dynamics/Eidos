// The f32 libm of the ArUco decode and corner refinement kernels
// (`gpu::aruco`), bit for bit this machine's glibc where the CPU calls it:
//
// - `lm_hypotf` is glibc's (2.35 and later): the double square root of
//   the double sum of squares, rounded to f32, in soft f64 (wide.wgsl).
// - `lm_atan2f` is correctly rounded but for an error under 2^-88 of the
//   result: a vectoring CORDIC on 128-bit integers (64 steps, the residual
//   angle from one division) for ratios down to 2^-25, `t - t^3 / 3` in
//   integers below that, and the quarter and half turns added in 2.126
//   fixed point. glibc's `atan2f` (2.41 and later, from CORE-MATH) is
//   correctly rounded.
// - `lm_sinf` and `lm_cosf` are glibc's x86_64 FMA variants (the ifunc a
//   CPU with FMA and AVX2 runs), not correctly rounded: the same double
//   operations in soft f64 (wide.wgsl) with a soft fused multiply-add,
//   for every argument below 2^7 in magnitude (the kernels pass at most
//   pi / 2). Their tables are glibc's `__sincosf_table`.
//
// Measured against glibc 2.43 on this machine by a Rust mirror of these
// functions (the same integer and double steps): sinf and cosf equal on
// every f32 of magnitude up to 4 (4.3e9 arguments each), atan2f and hypotf
// on 3.2e9 pairs each, no mismatch; the conformance probe compares the
// kernels with the CPU's libm on the adapter. A musl or older glibc board
// computes other sinf/cosf values (musl's kernels are FreeBSD's) and,
// before glibc 2.41, other atan2f values, and before 2.35 other hypotf
// values: the GPU then matches this machine, not the board's CPU.

const ATAN_Q126 = array<vec4<u32>, 64>(
    vec4<u32>(0xe0370734u, 0x313198a2u, 0x885a308du, 0x3243f6a8u),
    vec4<u32>(0x978751a0u, 0xadfc88bdu, 0x61bb4f68u, 0x1dac6705u),
    vec4<u32>(0x5f7a217eu, 0x56dc79efu, 0x96406eb1u, 0x0fadbafcu),
    vec4<u32>(0xf9f44478u, 0x9644bcc4u, 0xab0bdb71u, 0x07f56ea6u),
    vec4<u32>(0x7038b835u, 0xdb2c9e4bu, 0xe59fbd38u, 0x03feab76u),
    vec4<u32>(0xdbb518c4u, 0x84ef3aeeu, 0xba97624au, 0x01ffd55bu),
    vec4<u32>(0x4015f760u, 0xbbe78c56u, 0xdddb94d5u, 0x00fffaaau),
    vec4<u32>(0xfddf3058u, 0xb40311a8u, 0x56eeea5cu, 0x007fff55u),
    vec4<u32>(0xdadb53e0u, 0x52ec4abeu, 0xaab7776eu, 0x003fffeau),
    vec4<u32>(0xaac08947u, 0xa9729ab7u, 0x5555bbbbu, 0x001ffffdu),
    vec4<u32>(0x8067ef3bu, 0xddb94b96u, 0xaaaaadddu, 0x000fffffu),
    vec4<u32>(0x5d895893u, 0xeeeea5cau, 0xf555556eu, 0x0007ffffu),
    vec4<u32>(0x2e5356f5u, 0x777776e5u, 0xfeaaaaabu, 0x0003ffffu),
    vec4<u32>(0x972972d0u, 0x5bbbbbbau, 0xffd55555u, 0x0001ffffu),
    vec4<u32>(0xdb94b94cu, 0xaaddddddu, 0xfffaaaaau, 0x0000ffffu),
    vec4<u32>(0xeeea5ca6u, 0x5556eeeeu, 0xffff5555u, 0x00007fffu),
    vec4<u32>(0x77776e53u, 0xaaaab777u, 0xffffeaaau, 0x00003fffu),
    vec4<u32>(0xbbbbbba9u, 0x555555bbu, 0xfffffd55u, 0x00001fffu),
    vec4<u32>(0xdddddddeu, 0xaaaaaaadu, 0xffffffaau, 0x00000fffu),
    vec4<u32>(0x6eeeeeefu, 0x55555555u, 0xfffffff5u, 0x000007ffu),
    vec4<u32>(0xab777777u, 0xaaaaaaaau, 0xfffffffeu, 0x000003ffu),
    vec4<u32>(0x555bbbbcu, 0xd5555555u, 0xffffffffu, 0x000001ffu),
    vec4<u32>(0xaaaadddeu, 0xfaaaaaaau, 0xffffffffu, 0x000000ffu),
    vec4<u32>(0x555556efu, 0xff555555u, 0xffffffffu, 0x0000007fu),
    vec4<u32>(0xaaaaaab7u, 0xffeaaaaau, 0xffffffffu, 0x0000003fu),
    vec4<u32>(0x55555556u, 0xfffd5555u, 0xffffffffu, 0x0000001fu),
    vec4<u32>(0xaaaaaaabu, 0xffffaaaau, 0xffffffffu, 0x0000000fu),
    vec4<u32>(0x55555555u, 0xfffff555u, 0xffffffffu, 0x00000007u),
    vec4<u32>(0xaaaaaaabu, 0xfffffeaau, 0xffffffffu, 0x00000003u),
    vec4<u32>(0x55555555u, 0xffffffd5u, 0xffffffffu, 0x00000001u),
    vec4<u32>(0xaaaaaaabu, 0xfffffffau, 0xffffffffu, 0x00000000u),
    vec4<u32>(0x55555555u, 0xffffffffu, 0x7fffffffu, 0x00000000u),
    vec4<u32>(0xeaaaaaabu, 0xffffffffu, 0x3fffffffu, 0x00000000u),
    vec4<u32>(0xfd555555u, 0xffffffffu, 0x1fffffffu, 0x00000000u),
    vec4<u32>(0xffaaaaabu, 0xffffffffu, 0x0fffffffu, 0x00000000u),
    vec4<u32>(0xfff55555u, 0xffffffffu, 0x07ffffffu, 0x00000000u),
    vec4<u32>(0xfffeaaabu, 0xffffffffu, 0x03ffffffu, 0x00000000u),
    vec4<u32>(0xffffd555u, 0xffffffffu, 0x01ffffffu, 0x00000000u),
    vec4<u32>(0xfffffaabu, 0xffffffffu, 0x00ffffffu, 0x00000000u),
    vec4<u32>(0xffffff55u, 0xffffffffu, 0x007fffffu, 0x00000000u),
    vec4<u32>(0xffffffebu, 0xffffffffu, 0x003fffffu, 0x00000000u),
    vec4<u32>(0xfffffffdu, 0xffffffffu, 0x001fffffu, 0x00000000u),
    vec4<u32>(0x00000000u, 0x00000000u, 0x00100000u, 0x00000000u),
    vec4<u32>(0x00000000u, 0x00000000u, 0x00080000u, 0x00000000u),
    vec4<u32>(0x00000000u, 0x00000000u, 0x00040000u, 0x00000000u),
    vec4<u32>(0x00000000u, 0x00000000u, 0x00020000u, 0x00000000u),
    vec4<u32>(0x00000000u, 0x00000000u, 0x00010000u, 0x00000000u),
    vec4<u32>(0x00000000u, 0x00000000u, 0x00008000u, 0x00000000u),
    vec4<u32>(0x00000000u, 0x00000000u, 0x00004000u, 0x00000000u),
    vec4<u32>(0x00000000u, 0x00000000u, 0x00002000u, 0x00000000u),
    vec4<u32>(0x00000000u, 0x00000000u, 0x00001000u, 0x00000000u),
    vec4<u32>(0x00000000u, 0x00000000u, 0x00000800u, 0x00000000u),
    vec4<u32>(0x00000000u, 0x00000000u, 0x00000400u, 0x00000000u),
    vec4<u32>(0x00000000u, 0x00000000u, 0x00000200u, 0x00000000u),
    vec4<u32>(0x00000000u, 0x00000000u, 0x00000100u, 0x00000000u),
    vec4<u32>(0x00000000u, 0x00000000u, 0x00000080u, 0x00000000u),
    vec4<u32>(0x00000000u, 0x00000000u, 0x00000040u, 0x00000000u),
    vec4<u32>(0x00000000u, 0x00000000u, 0x00000020u, 0x00000000u),
    vec4<u32>(0x00000000u, 0x00000000u, 0x00000010u, 0x00000000u),
    vec4<u32>(0x00000000u, 0x00000000u, 0x00000008u, 0x00000000u),
    vec4<u32>(0x00000000u, 0x00000000u, 0x00000004u, 0x00000000u),
    vec4<u32>(0x00000000u, 0x00000000u, 0x00000002u, 0x00000000u),
    vec4<u32>(0x00000000u, 0x00000000u, 0x00000001u, 0x00000000u),
    vec4<u32>(0x00000000u, 0x80000000u, 0x00000000u, 0x00000000u),
);
const HALF_PI_Q126 = vec4<u32>(0xc06e0e69u, 0x62633145u, 0x10b4611au, 0x6487ed51u);
const PI_Q126 = vec4<u32>(0x80dc1cd1u, 0xc4c6628bu, 0x2168c234u, 0xc90fdaa2u);
// ---------------------------------------------------------------- rounding

fn lm_is_zero128(a: vec4<u32>) -> bool {
    return (a.x | a.y | a.z | a.w) == 0u;
}

// `m * 2^e` (m > 0), a nonzero tail below `m` when `sticky`, rounded to
// nearest even as f32 bits with sign `sign`; subnormal and infinite results
// as IEEE rounds them.
fn lm_round(sign: u32, m: vec4<u32>, e: i32, sticky: bool) -> u32 {
    let top = 127 - i32(u128_clz(m));
    let ex = top + e;
    var keep = 24;
    if (ex < -126) {
        keep = 24 - (-126 - ex);
    }
    if (keep < 0) {
        return sign << 31u;
    }
    let drop = top + 1 - keep;
    var q = 0u;
    if (drop <= 0) {
        q = u128_shl(m, u32(-drop)).x;
    } else {
        var rem = m;
        var half = vec4<u32>(0u, 0u, 0u, 0x80000000u);
        if (drop < 128) {
            let kept = u128_shr(m, u32(drop));
            q = kept.x;
            rem = u128_sub(m, u128_shl(kept, u32(drop)));
            half = u128_shl(vec4<u32>(1u, 0u, 0u, 0u), u32(drop - 1));
        }
        let tie = all(rem == half);
        if (u128_lt(half, rem) || (tie && (sticky || (q & 1u) == 1u))) {
            q += 1u;
        }
    }
    var bits = q;
    if (ex >= -126) {
        bits = (u32(ex + 127) << 23u) + (q - 0x800000u);
    }
    return (sign << 31u) | min(bits, 0x7f800000u);
}

// The significand (leading one at bit 23) and exponent of the nonzero
// finite magnitude `bits`: its value is m * 2^e.
fn lm_norm(bits: u32) -> vec2<i32> {
    let ex = i32(bits >> 23u);
    if (ex == 0) {
        let m = bits & 0x7fffffu;
        let s = countLeadingZeros(m) - 8u;
        return vec2<i32>(i32(m << s), -149 - i32(s));
    }
    return vec2<i32>(i32((bits & 0x7fffffu) | 0x800000u), ex - 150);
}

// ---------------------------------------------------------------- i128

fn i128_neg(a: vec4<u32>) -> vec4<u32> {
    return u128_sub(vec4<u32>(0u), a);
}

fn i128_is_neg(a: vec4<u32>) -> bool {
    return (a.w >> 31u) == 1u;
}

// Arithmetic shift right (floor), n < 128.
fn i128_sar(a: vec4<u32>, n: u32) -> vec4<u32> {
    if (i128_is_neg(a)) {
        return ~u128_shr(~a, n);
    }
    return u128_shr(a, n);
}

// floor(n / d) for d < 2^63, bit by bit.
fn u128_div_u64(n: vec4<u32>, d: vec2<u32>) -> vec4<u32> {
    var q = vec4<u32>(0u);
    var r = vec2<u32>(0u);
    for (var i = 127; i >= 0; i--) {
        let k = u32(i);
        r = u64_shl(r, 1u);
        r.x |= (n[k / 32u] >> (k % 32u)) & 1u;
        q = u128_shl(q, 1u);
        if (!u64_lt(r, d)) {
            r = u64_sub(r, d);
            q.x |= 1u;
        }
    }
    return q;
}

// ---------------------------------------------------------------- atan2f

const LM_PI = 0x40490fdbu;
const LM_HALF_PI = 0x3fc90fdbu;
const LM_QUARTER_PI = 0x3f490fdbu;
const LM_THREE_QUARTER_PI = 0x4016cbe4u;

// `y.atan2(x)` (f32 bits in and out), correctly rounded.
fn lm_atan2f(yb: u32, xb: u32) -> u32 {
    let sy = yb >> 31u;
    let sx = xb >> 31u;
    let ay = yb & 0x7fffffffu;
    let ax = xb & 0x7fffffffu;
    if (ay > 0x7f800000u || ax > 0x7f800000u) {
        return 0x7fc00000u;
    }
    if (ay == 0x7f800000u || ax == 0x7f800000u) {
        var r = LM_HALF_PI;
        if (ay == 0x7f800000u && ax == 0x7f800000u) {
            r = select(LM_THREE_QUARTER_PI, LM_QUARTER_PI, sx == 0u);
        } else if (ax == 0x7f800000u) {
            r = select(LM_PI, 0u, sx == 0u);
        }
        return (sy << 31u) | r;
    }
    if (ay == 0u) {
        return (sy << 31u) | select(LM_PI, 0u, sx == 0u);
    }
    if (ax == 0u) {
        return (sy << 31u) | LM_HALF_PI;
    }
    let swap = ay > ax;
    var na = lm_norm(ay);
    var nb = lm_norm(ax);
    if (swap) {
        na = lm_norm(ax);
        nb = lm_norm(ay);
    }
    let ma = u32(na.x);
    let mb = u32(nb.x);
    let d = u32(nb.y - na.y);
    let offset = swap || sx == 1u;
    var theta: vec4<u32>;
    if (d <= 25u) {
        var xx = u128_shl(vec4<u32>(mb, 0u, 0u, 0u), 98u);
        var yy = u128_shr(u128_shl(vec4<u32>(ma, 0u, 0u, 0u), 98u), d);
        var z = vec4<u32>(0u);
        for (var i = 0u; i < 64u; i++) {
            let xs = u128_shr(xx, i);
            let ys = i128_sar(yy, i);
            if (!i128_is_neg(yy)) {
                xx = u128_add(xx, ys);
                yy = u128_sub(yy, xs);
                z = u128_add(z, ATAN_Q126[i]);
            } else {
                xx = u128_sub(xx, ys);
                yy = u128_add(yy, xs);
                z = u128_sub(z, ATAN_Q126[i]);
            }
        }
        let den = u128_shr(xx, 62u);
        let neg = i128_is_neg(yy);
        var mag = yy;
        if (neg) {
            mag = i128_neg(yy);
        }
        let q = u128_div_u64(u128_shl(mag, 64u), vec2<u32>(den.x, den.y));
        if (neg) {
            theta = u128_sub(z, q);
        } else {
            theta = u128_add(z, q);
        }
    } else {
        let t = u128_div_u64(u128_shl(vec4<u32>(ma, 0u, 0u, 0u), 100u), vec2<u32>(mb, 0u));
        let v = u128_shr(t, 38u);
        let w = u128_shr(u64_mul_full(v.xy, v.xy), 62u);
        let p = u64_mul_full(u128_shr(t, 37u).xy, w.xy);
        let shift = 25u + 2u * d;
        var corr = vec4<u32>(0u);
        if (shift < 128u) {
            corr = u128_div_u64(u128_shr(p, shift), vec2<u32>(3u, 0u));
        }
        let th = u128_sub(t, corr);
        // An exact quotient whose cubic term rounds away lies just above
        // the angle: one unit below it with the sticky bit (a tie there
        // rounds down, as the angle does).
        var m = th;
        var below = false;
        if (lm_is_zero128(corr)) {
            let back = u128_add(u64_mul_full(t.xy, vec2<u32>(mb, 0u)), u128_shl(u64_mul_full(t.zw, vec2<u32>(mb, 0u)), 64u));
            if (all(back == u128_shl(vec4<u32>(ma, 0u, 0u, 0u), 100u))) {
                m = u128_sub(th, vec4<u32>(1u, 0u, 0u, 0u));
                below = true;
            }
        }
        if (!offset) {
            return lm_round(sy, m, -100 - i32(d), below);
        }
        theta = vec4<u32>(0u);
        if (d - 26u < 128u) {
            theta = u128_shr(th, d - 26u);
        }
    }
    var r = theta;
    if (swap) {
        r = u128_sub(HALF_PI_Q126, r);
    }
    if (sx == 1u) {
        r = u128_sub(PI_Q126, r);
    }
    return lm_round(sy, r, -126, false);
}

// ---------------------------------------------------------------- hypotf

// `x.hypot(y)` (f32 bits in and out) as glibc 2.35 and later computes it:
// the double sum of the double squares (each exact), its correctly rounded
// double square root, rounded to f32. Twice rounded, so not always the
// correctly rounded f32 (glibc's 5.8787246e-6 for (2.8319609e-9,
// -5.8787236e-6), against 5.878724e-6).
fn lm_hypotf(xb: u32, yb: u32) -> u32 {
    let ax = xb & 0x7fffffffu;
    let ay = yb & 0x7fffffffu;
    if (ax == 0x7f800000u || ay == 0x7f800000u) {
        return 0x7f800000u;
    }
    if (ax > 0x7f800000u || ay > 0x7f800000u) {
        return 0x7fc00000u;
    }
    let x = lm_d_from_f32(ax);
    let y = lm_d_from_f32(ay);
    return lm_d_to_f32(d_sqrt(d_add(d_mul(x, x), d_mul(y, y))));
}

// ---------------------------------------------------------------- soft f64 extras

// The f64 of the f32 `bits` (finite), exactly.
fn lm_d_from_f32(bits: u32) -> vec2<u32> {
    let s = bits >> 31u;
    let a = bits & 0x7fffffffu;
    if (a == 0u) {
        return vec2<u32>(0u, s << 31u);
    }
    let n = lm_norm(a);
    // value = m * 2^e, m with its leading one at bit 23: biased exponent
    // e + 23 + 1023, significand m << 29.
    let m = u32(n.x) & 0x7fffffu;
    let biased = u32(n.y + 23 + 1023);
    return vec2<u32>(m << 29u, (s << 31u) | (biased << 20u) | (m >> 3u));
}

// The f64 `a` (zero or normal) rounded to f32 bits, to nearest even.
fn lm_d_to_f32(a: vec2<u32>) -> u32 {
    if (d_is_zero(a)) {
        return a.y & 0x80000000u;
    }
    let m = d_mant(a);
    return lm_round(d_sign(a), vec4<u32>(m.x, m.y, 0u, 0u), i32(d_exp(a)) - 1075, false);
}

// `a as i32` (toward zero) for |a| < 2^31.
fn lm_d_trunc(a: vec2<u32>) -> i32 {
    if (d_is_zero(a)) {
        return 0;
    }
    let e = i32(d_exp(a)) - 1075;
    var m = d_mant(a);
    if (e >= 0) {
        m = u64_shl(m, u32(e));
    } else if (e > -64) {
        m = u64_shr(m, u32(-e));
    } else {
        m = vec2<u32>(0u);
    }
    let v = i32(m.x);
    return select(v, -v, d_sign(a) == 1u);
}

fn lm_d_from_i32(n: i32) -> vec2<u32> {
    let d = d_from_u32(u32(abs(n)));
    return select(d, d_neg(d), n < 0);
}

// `m` shifted right by `n`, its lowest bit or-ed with every bit shifted out.
fn lm_shr_jam(m: vec4<u32>, n: u32) -> vec4<u32> {
    if (n == 0u) {
        return m;
    }
    if (n >= 128u) {
        return vec4<u32>(select(1u, 0u, lm_is_zero128(m)), 0u, 0u, 0u);
    }
    let out = u128_shr(m, n);
    let lost = !all(u128_shl(out, n) == m);
    return vec4<u32>(out.x | select(0u, 1u, lost), out.yzw);
}

// `a.mul_add(b, c)`: a * b + c rounded once (zeros and normal numbers).
fn lm_d_fma(a: vec2<u32>, b: vec2<u32>, c: vec2<u32>) -> vec2<u32> {
    let sp = d_sign(a) ^ d_sign(b);
    if (d_is_zero(a) || d_is_zero(b)) {
        return d_add(vec2<u32>(0u, sp << 31u), c);
    }
    if (d_is_zero(c)) {
        return d_mul(a, b);
    }
    // Both terms with their leading one at bit 126; `*e` is that bit's weight.
    var p = u64_mul_full(d_mant(a), d_mant(b));
    let pl = u128_clz(p);
    p = u128_shr(u128_shl(p, pl), 1u);
    let pe = i32(d_exp(a)) + i32(d_exp(b)) - 2046 - 104 + 127 - i32(pl);
    let mc = d_mant(c);
    let cm = u128_shl(vec4<u32>(mc.x, mc.y, 0u, 0u), 74u);
    let ce = i32(d_exp(c)) - 1023;
    var hi = p;
    var he = pe;
    var hs = sp;
    var lo = cm;
    var le = ce;
    var ls = d_sign(c);
    if (ce > pe || (ce == pe && u128_lt(p, cm))) {
        hi = cm;
        he = ce;
        hs = d_sign(c);
        lo = p;
        le = pe;
        ls = sp;
    }
    lo = lm_shr_jam(lo, u32(he - le));
    var sum: vec4<u32>;
    if (hs == ls) {
        sum = u128_add(hi, lo);
    } else {
        sum = u128_sub(hi, lo);
    }
    if (lm_is_zero128(sum)) {
        return D_ZERO;
    }
    let lz = u128_clz(sum);
    let n = u128_shl(sum, lz);
    var m = vec2<u32>(n.z, n.w);
    if ((n.x | n.y) != 0u) {
        m.x |= 1u;
    }
    return d_round(hs, he + 1 - i32(lz), m);
}

// ---------------------------------------------------------------- sinf, cosf

// glibc's `__sincosf_table` (sysdeps/ieee754/flt-32/sincosf_data.c) as
// f64 bits, the entries the kernels read: c0 c1 s1 c2 s2 c3 s3 c4 of the
// table for quadrants with `n & 2` clear, then of the one with it set; the
// sine signs per quadrant, 2 / pi * 2^24 and pi / 2.
const LM_SC = array<vec2<u32>, 16>(
    vec2<u32>(0x00000000u, 0x3ff00000u), vec2<u32>(0xfd0c621cu, 0xbfdfffffu),
    vec2<u32>(0x5995a603u, 0xbfc55554u), vec2<u32>(0xe1068f19u, 0x3fa55553u),
    vec2<u32>(0x05230bc4u, 0x3f811076u), vec2<u32>(0xe89a359du, 0xbf56c087u),
    vec2<u32>(0x3774cf24u, 0xbf2994ebu), vec2<u32>(0x027bf8c3u, 0x3ef99343u),
    vec2<u32>(0x00000000u, 0xbff00000u), vec2<u32>(0xfd0c621cu, 0x3fdfffffu),
    vec2<u32>(0x5995a603u, 0xbfc55554u), vec2<u32>(0xe1068f19u, 0xbfa55553u),
    vec2<u32>(0x05230bc4u, 0x3f811076u), vec2<u32>(0xe89a359du, 0x3f56c087u),
    vec2<u32>(0x3774cf24u, 0xbf2994ebu), vec2<u32>(0x027bf8c3u, 0xbef99343u),
);
const LM_SC_C0 = 0u;
const LM_SC_C1 = 1u;
const LM_SC_S1 = 2u;
const LM_SC_C2 = 3u;
const LM_SC_S2 = 4u;
const LM_SC_C3 = 5u;
const LM_SC_S3 = 6u;
const LM_SC_C4 = 7u;
const LM_SIGN = array<vec2<u32>, 4>(
    vec2<u32>(0u, 0x3ff00000u), vec2<u32>(0u, 0xbff00000u),
    vec2<u32>(0u, 0xbff00000u), vec2<u32>(0u, 0x3ff00000u),
);
const LM_HPI_INV = vec2<u32>(0x6dc9c883u, 0x41645f30u);
const LM_HPI = vec2<u32>(0x54442d18u, 0x3ff921fbu);

// The polynomials as glibc evaluates them (`sinf_poly`), as steps
// `reg[w] = reg[x] * reg[y] + reg[z]` rounded once, so that one call site
// of `lm_d_fma` serves every product and fused step (the kernels inline
// every call; a product is the step with a zero addend, which `lm_d_fma`
// rounds as `d_mul`). Registers: 0 zero, 1 the reduced x, 2 its square,
// 3 the signed x, 4 the quadrant's sign, 5 -n, 6 pi / 2, 7 x, 8-15 the
// table's c0 c1 s1 c2 s2 c3 s3 c4, 16-21 the steps' results.
const LM_SC_REDUCE = vec4<u32>(5u, 6u, 7u, 1u);
const LM_SC_SQUARE = vec4<u32>(1u, 1u, 0u, 2u);
const LM_SC_SIGNED = vec4<u32>(1u, 4u, 0u, 3u);
// sin: t0 = x2 s3 + s2, x3 = x2 xs, x7 = x2 x3, s = x3 s1 + xs, t0 x7 + s.
const LM_SIN_STEPS = array<vec4<u32>, 6>(
    vec4<u32>(2u, 14u, 12u, 16u), vec4<u32>(2u, 3u, 0u, 17u), vec4<u32>(2u, 17u, 0u, 18u),
    vec4<u32>(17u, 10u, 3u, 19u), vec4<u32>(16u, 18u, 19u, 21u), vec4<u32>(0u, 0u, 0u, 0u),
);
// cos: x4 = x2 x2, t0 = x2 c4 + c3, x6 = x2 x4, c = x2 c1 + c0,
// c1 = x4 c2 + c, t0 x6 + c1.
const LM_COS_STEPS = array<vec4<u32>, 6>(
    vec4<u32>(2u, 2u, 0u, 16u), vec4<u32>(2u, 15u, 13u, 17u), vec4<u32>(2u, 16u, 0u, 18u),
    vec4<u32>(2u, 9u, 8u, 19u), vec4<u32>(16u, 11u, 19u, 20u), vec4<u32>(17u, 18u, 20u, 21u),
);

// `x.sin()` (`sine`) or `x.cos()` of the f32 `bits`, |x| < 2^7, as glibc
// computes it; NaN elsewhere (the kernels never pass such arguments).
fn lm_sincosf(bits: u32, sine: bool) -> u32 {
    let top = (bits >> 20u) & 0x7ffu;
    if (top > 0x42eu) {
        return 0x7fc00000u;
    }
    if (top <= 0x397u) {
        return select(0x3f800000u, bits, sine);
    }
    var reg: array<vec2<u32>, 22>;
    reg[0] = D_ZERO;
    reg[1] = lm_d_from_f32(bits);
    reg[4] = LM_SIGN[0];
    reg[7] = reg[1];
    var table = 0u;
    var use_sine = sine;
    var first = 1u;
    if (top > 0x3f3u) {
        let n = (lm_d_trunc(d_mul(reg[1], LM_HPI_INV)) + 0x800000) >> 24u;
        reg[4] = LM_SIGN[u32(n & 3)];
        reg[5] = d_neg(lm_d_from_i32(n));
        reg[6] = LM_HPI;
        table = select(0u, 8u, (n & 2) != 0);
        use_sine = ((n & 1) == 0) == sine;
        first = 0u;
    }
    for (var k = 0u; k < 8u; k++) {
        reg[8u + k] = LM_SC[table + k];
    }
    for (var k = first; k < 9u; k++) {
        var step: vec4<u32>;
        if (k == 0u) {
            step = LM_SC_REDUCE;
        } else if (k == 1u) {
            step = LM_SC_SQUARE;
        } else if (k == 2u) {
            step = LM_SC_SIGNED;
        } else if (use_sine) {
            step = LM_SIN_STEPS[k - 3u];
        } else {
            step = LM_COS_STEPS[k - 3u];
        }
        if (step.w != 0u) {
            reg[step.w] = lm_d_fma(reg[step.x], reg[step.y], reg[step.z]);
        }
    }
    return lm_d_to_f32(reg[21]);
}

fn lm_sinf(bits: u32) -> u32 {
    return lm_sincosf(bits, true);
}

fn lm_cosf(bits: u32) -> u32 {
    return lm_sincosf(bits, false);
}
