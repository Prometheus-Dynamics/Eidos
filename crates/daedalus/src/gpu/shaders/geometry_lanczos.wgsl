// Lanczos3 sampling for the geometry kernels (geometry.wgsl): the CPU's
// `lanczos3_weights` in soft f64 (wide.wgsl): sin(pi x) and the sin and cos
// of pi x / 3 by Taylor series accurate past the double's unit in the last
// place, the normalized weights cut to f32 last. A weight differs from a
// libm run only where the double rounds across an f32 boundary, at a rate
// far below one weight per frame, and then by one unit of an f32 weight.

const D_ONE: vec2<u32> = vec2<u32>(0x00000000u, 0x3ff00000u);
const D_TWO: vec2<u32> = vec2<u32>(0x00000000u, 0x40000000u);
const D_THREE: vec2<u32> = vec2<u32>(0x00000000u, 0x40080000u);
const D_PI: vec2<u32> = vec2<u32>(0x54442d18u, 0x400921fbu);
const D_PI2: vec2<u32> = vec2<u32>(0xc9be45deu, 0x4023bd3cu);
const D_PI_LOW: vec2<u32> = vec2<u32>(0x33145c07u, 0x3ca1a626u);
const D_ROOT3_2: vec2<u32> = vec2<u32>(0xe8584caau, 0x3febb67au);
const D_HALF: vec2<u32> = vec2<u32>(0x00000000u, 0x3fe00000u);
const D_1E9: vec2<u32> = vec2<u32>(0xe826d695u, 0x3e112e0bu);
const D_PI_OVER_2: vec2<u32> = vec2<u32>(0x54442d18u, 0x3ff921fbu);

// x * (1 + x^2 (-1/6 + x^2 (1/120 + ...))): enough terms for |x| <= pi / 2.
fn d_sin_taylor(x: vec2<u32>) -> vec2<u32> {
    let z = d_mul(x, x);
    var p = vec2<u32>(0xdd165fa9u, 0x3ab3f3ccu);
    p = d_add(d_mul(p, z), vec2<u32>(0x1316381au, 0xbb4761b4u));
    p = d_add(d_mul(p, z), vec2<u32>(0xf6dcf572u, 0x3bd71b8eu));
    p = d_add(d_mul(p, z), vec2<u32>(0x46814157u, 0xbc62f49bu));
    p = d_add(d_mul(p, z), vec2<u32>(0x7030ad4au, 0x3ce952c7u));
    p = d_add(d_mul(p, z), vec2<u32>(0xe733b81fu, 0xbd6ae7f3u));
    p = d_add(d_mul(p, z), vec2<u32>(0x13a86d09u, 0x3de61246u));
    p = d_add(d_mul(p, z), vec2<u32>(0x67f544e4u, 0xbe5ae645u));
    p = d_add(d_mul(p, z), vec2<u32>(0xa556c734u, 0x3ec71de3u));
    p = d_add(d_mul(p, z), vec2<u32>(0x1a01a01au, 0xbf2a01a0u));
    p = d_add(d_mul(p, z), vec2<u32>(0x11111111u, 0x3f811111u));
    p = d_add(d_mul(p, z), vec2<u32>(0x55555555u, 0xbfc55555u));
    p = d_add(d_mul(p, z), vec2<u32>(0x00000000u, 0x3ff00000u));
    return d_mul(x, p);
}

fn d_cos_taylor(x: vec2<u32>) -> vec2<u32> {
    let z = d_mul(x, x);
    var p = vec2<u32>(0x6db7f853u, 0xbb90ce39u);
    p = d_add(d_mul(p, z), vec2<u32>(0xa4020225u, 0x3c1e542bu));
    p = d_add(d_mul(p, z), vec2<u32>(0x63b97d97u, 0xbca68278u));
    p = d_add(d_mul(p, z), vec2<u32>(0xe733b81fu, 0x3d2ae7f3u));
    p = d_add(d_mul(p, z), vec2<u32>(0xa8c07c9du, 0xbda93974u));
    p = d_add(d_mul(p, z), vec2<u32>(0xeff8d898u, 0x3e21eed8u));
    p = d_add(d_mul(p, z), vec2<u32>(0xb7789f5cu, 0xbe927e4fu));
    p = d_add(d_mul(p, z), vec2<u32>(0x1a01a01au, 0x3efa01a0u));
    p = d_add(d_mul(p, z), vec2<u32>(0x16c16c17u, 0xbf56c16cu));
    p = d_add(d_mul(p, z), vec2<u32>(0x55555555u, 0x3fa55555u));
    p = d_add(d_mul(p, z), vec2<u32>(0x00000000u, 0xbfe00000u));
    p = d_add(d_mul(p, z), vec2<u32>(0x00000000u, 0x3ff00000u));
    return p;
}

// sin of an angle in [0, pi): the upper half through pi - angle, kept
// accurate by the part of pi below the double.
fn d_sin_upto_pi(a: vec2<u32>) -> vec2<u32> {
    if (d_lt(a, D_PI_OVER_2)) {
        return d_sin_taylor(a);
    }
    return d_sin_taylor(d_add(d_sub(D_PI, a), D_PI_LOW));
}

fn d_from_f32(x: f32) -> vec2<u32> {
    let bits = bitcast<u32>(x);
    let e = (bits >> 23u) & 255u;
    if (e == 0u) {
        return vec2<u32>(0u, (bits >> 31u) << 31u);
    }
    let hi = ((bits >> 31u) << 31u) | ((e - 127u + 1023u) << 20u) | ((bits & 0x7fffffu) >> 3u);
    return vec2<u32>(bits << 29u, hi);
}

// A soft f64 to f32, to nearest ties to even; below f32's normal range it
// flushes to zero (a weight that small cannot move a sum of bytes).
fn d_to_f32(a: vec2<u32>) -> f32 {
    let e = i32(d_exp(a));
    let sign = a.y >> 31u;
    if (e == 0) {
        return bitcast<f32>(sign << 31u);
    }
    let biased = e - 1023 + 127;
    if (biased <= 0) {
        return bitcast<f32>(sign << 31u);
    }
    if (biased >= 255) {
        return bitcast<f32>((sign << 31u) | 0x7f800000u);
    }
    let m = d_mant(a);
    // 53 bits to 24: keep the top 24, the rest rounds.
    let hi = (m.y << 3u) | (m.x >> 29u);
    let rest = m.x & 0x1fffffffu;
    var mant = hi;
    if (rest > 0x10000000u || (rest == 0x10000000u && (hi & 1u) == 1u)) {
        mant += 1u;
    }
    var be = u32(biased);
    if (mant == 0x1000000u) {
        mant = 0x800000u;
        be += 1u;
        if (be >= 255u) {
            return bitcast<f32>((sign << 31u) | 0x7f800000u);
        }
    }
    return bitcast<f32>((sign << 31u) | (be << 23u) | (mant & 0x7fffffu));
}

// cos and sin of pi k / 3 for k = 2, 1, 0, -1, -2, -3 (the taps' indices).
fn cos_k(i: u32) -> vec2<u32> {
    switch i {
        case 0u, 4u: {
            return d_neg(D_HALF);
        }
        case 1u, 3u: {
            return D_HALF;
        }
        case 2u: {
            return D_ONE;
        }
        default: {
            return d_neg(D_ONE);
        }
    }
}

fn sin_k(i: u32) -> vec2<u32> {
    switch i {
        case 0u, 1u: {
            return D_ROOT3_2;
        }
        case 3u, 4u: {
            return d_neg(D_ROOT3_2);
        }
        default: {
            return D_ZERO;
        }
    }
}

fn lanczos3_weights(x32: f32) -> array<f32, 6> {
    let x = d_from_f32(x32);
    let angle = d_mul(D_PI, x);
    let s1 = d_sin_upto_pi(angle);
    let third = d_div(angle, D_THREE);
    let s3 = d_sin_taylor(third);
    let c3 = d_cos_taylor(third);
    var weights: array<vec2<u32>, 6>;
    var sum = D_ZERO;
    for (var i = 0u; i < 6u; i++) {
        let t = d_sub(d_add(x, D_TWO), d_from_u32(i));
        var weight = D_ONE;
        if (!d_lt(d_abs(t), D_1E9)) {
            let sin_pi_t = select(d_neg(s1), s1, i % 2u == 0u);
            let sin_pi_t3 = d_add(d_mul(s3, cos_k(i)), d_mul(c3, sin_k(i)));
            let denominator = d_mul(d_mul(D_PI2, t), t);
            weight = d_div(d_mul(d_mul(D_THREE, sin_pi_t), sin_pi_t3), denominator);
        }
        weights[i] = weight;
        sum = d_add(sum, weight);
    }
    var out: array<f32, 6>;
    for (var i = 0u; i < 6u; i++) {
        out[i] = d_to_f32(d_div(weights[i], sum));
    }
    return out;
}

fn sample_lanczos(p: vec2<f32>, wx: array<f32, 6>, wy: array<f32, 6>, ch: u32) -> u32 {
    let x_first = sat_sub(to_i32(floor(p.x)), 2i);
    let y_first = sat_sub(to_i32(floor(p.y)), 2i);
    var sum = 0.0;
    for (var ky = 0u; ky < 6u; ky++) {
        var horizontal = 0.0;
        let y = y_first + i32(ky);
        for (var kx = 0u; kx < 6u; kx++) {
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

@compute @workgroup_size(64)
fn run_sample_lanczos(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = params.fargs.x;
    let word = flat(id, groups);
    if (word >= params.dst.z) {
        return;
    }
    let bpp = params.src.z;
    let total = params.dst.x * params.dst.y * bpp;
    var v = 0u;
    var refused = 0u;
    var last_pixel = 0xffffffffu;
    var finite = true;
    var point = vec2<f32>(0.0, 0.0);
    var wx: array<f32, 6>;
    var wy: array<f32, 6>;
    for (var k = 0u; k < 4u; k++) {
        let byte = word * 4u + k;
        if (byte < total) {
            let pixel = byte / bpp;
            let ch = byte % bpp;
            if (pixel != last_pixel) {
                last_pixel = pixel;
                let raw = points[pixel];
                finite = finite_bits(raw.x) && finite_bits(raw.y);
                if (finite) {
                    point = vec2<f32>(bitcast<f32>(raw.x), bitcast<f32>(raw.y));
                    wx = lanczos3_weights(point.x - floor(point.x));
                    wy = lanczos3_weights(point.y - floor(point.y));
                }
            }
            let value = select(non_finite_value(), sample_lanczos(point, wx, wy, ch), finite);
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
