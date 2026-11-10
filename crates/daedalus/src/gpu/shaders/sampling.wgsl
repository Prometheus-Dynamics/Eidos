// sampling.grid on the GPU (`gpu/sampling.rs`): the grid-centre, cell, homography-grid,
// dense-remap and patch samplers of eidos-sampling over the tight luma (luma_source.wgsl).
// Coordinates and cell origins are built on the host the way the CPU builds them, or (the
// homography) stepped here in i128 numerators with the CPU's f64 quotients in soft f64.
//
// Slots (binding = slot + 1): 2 the output bytes, 3 a refusal flag per output word (the CPU's
// error; the host returns `Err`), 4 the coordinate table: f32 bits of each column's and row's
// centre (grid), bits of each point (remap), i32 origins of each column and row (cells), or
// the three i128 x steps, then three i128 numerators per row (homography).
//
// `size.w` the op; `border.z` nonzero where the cell tap offsets saturate instead of wrapping;
// `args` output width, height, words and the sampler; `extra` the patch origin as i32 bits, or
// the cell width, height, mode and threshold / offset.

@group(0) @binding(3) var<storage, read_write> dst: array<u32>;
@group(0) @binding(4) var<storage, read_write> flags: array<u32>;
@group(0) @binding(5) var<storage, read> coords: array<u32>;

const REFUSE: u32 = 0xffffffffu;
const BORDER_SKIP: u32 = 6u;

const OP_GRID: u32 = 0u;
const OP_REMAP: u32 = 1u;
const OP_HOMOGRAPHY: u32 = 2u;
const OP_CELL: u32 = 3u;
const OP_PATCH: u32 = 4u;

const SAMPLER_NEAREST: u32 = 0u;
const SAMPLER_LINEAR: u32 = 1u;

const CELL_MEAN: u32 = 0u;
const CELL_MAJORITY: u32 = 1u;
const CELL_MIN: u32 = 2u;
const CELL_MAX: u32 = 3u;
const CELL_ADAPTIVE: u32 = 4u;

const I32_MAX: i32 = 2147483647i;
const I32_MIN: i32 = -2147483647i - 1i;

// `a.saturating_add(b)`.
fn sat_add(a: i32, b: i32) -> i32 {
    if (b > 0 && a > I32_MAX - b) {
        return I32_MAX;
    }
    if (b < 0 && a < I32_MIN - b) {
        return I32_MIN;
    }
    return a + b;
}

// `sample_luma`: the pixel, the border's value, or REFUSE under Skip.
fn tap(x: i32, y: i32) -> u32 {
    let w = i32(params.size.x);
    let h = i32(params.size.y);
    let inside = x >= 0 && y >= 0 && x < w && y < h;
    if (!inside && params.border.x == BORDER_SKIP) {
        return REFUSE;
    }
    return border_luma(0u, x, y, w, h);
}

fn finite_bits(bits: u32) -> bool {
    return (bits & 0x7f800000u) != 0x7f800000u;
}

// `value.round() as i32` of an f32 given by its bits: ties away from zero, saturating, NaN 0.
// In integers, so a zero, a subnormal and the halves do not depend on the driver.
fn nearest_coord(bits: u32) -> i32 {
    let neg = (bits >> 31u) != 0u;
    let biased = (bits >> 23u) & 255u;
    let fraction = bits & 0x7fffffu;
    if (biased == 255u && fraction != 0u) {
        return 0i;
    }
    let e = i32(biased) - 127i;
    if (e >= 31i) {
        return select(I32_MAX, I32_MIN, neg);
    }
    if (e < -1i) {
        return 0i;
    }
    let m = fraction | 0x800000u;
    var mag: u32;
    if (e >= 23i) {
        mag = m << u32(e - 23i);
    } else {
        let s = u32(23i - e);
        mag = (m >> s) + ((m >> (s - 1u)) & 1u);
    }
    return select(i32(mag), -i32(mag), neg);
}

// `x.floor()` as a float, from the bits for `|x| < 1` (a driver may flush a subnormal).
fn floor_value(bits: u32, x: f32) -> f32 {
    if (((bits >> 23u) & 255u) >= 127u) {
        return floor(x);
    }
    if ((bits >> 31u) != 0u && (bits & 0x7fffffffu) != 0u) {
        return -1.0;
    }
    return 0.0;
}

// `as i32` of a finite float: truncation, saturating.
fn to_i32(v: f32) -> i32 {
    if (v >= 2147483648.0) {
        return I32_MAX;
    }
    if (v <= -2147483648.0) {
        return I32_MIN;
    }
    return i32(v);
}

// `f32::round` of a finite value, ties away from zero.
fn round_away(x: f32) -> f32 {
    let t = trunc(x);
    let d = abs(x - t);
    return select(t, t + select(-1.0, 1.0, x >= 0.0), d >= 0.5);
}

// `sample_luma_bilinear`: an error where a coordinate is not finite or a tap refuses, the CPU's
// fused mul_adds otherwise.
fn bilinear(xb: u32, yb: u32) -> u32 {
    if (!finite_bits(xb) || !finite_bits(yb)) {
        return REFUSE;
    }
    let x = bitcast<f32>(xb);
    let y = bitcast<f32>(yb);
    let x0f = floor_value(xb, x);
    let y0f = floor_value(yb, y);
    let fx = x - x0f;
    let fy = y - y0f;
    let x0 = to_i32(x0f);
    let y0 = to_i32(y0f);
    let x1 = sat_add(x0, 1i);
    let y1 = sat_add(y0, 1i);
    let p00 = tap(x0, y0);
    let p10 = tap(x1, y0);
    let p01 = tap(x0, y1);
    let p11 = tap(x1, y1);
    if (p00 == REFUSE || p10 == REFUSE || p01 == REFUSE || p11 == REFUSE) {
        return REFUSE;
    }
    let top = exact_fma(f32(p00), 1.0 - fx, exact_mul(f32(p10), fx));
    let bottom = exact_fma(f32(p01), 1.0 - fx, exact_mul(f32(p11), fx));
    let v = exact_fma(top, 1.0 - fy, exact_mul(bottom, fy));
    return u32(clamp(round_away(v), 0.0, 255.0));
}

// The sample at a point: the rounded tap, or the bilinear one.
fn sample_at(xb: u32, yb: u32) -> u32 {
    if (params.args.w == SAMPLER_NEAREST) {
        return tap(nearest_coord(xb), nearest_coord(yb));
    }
    return bilinear(xb, yb);
}

fn grid_pixel(i: u32) -> u32 {
    let cols = params.args.x;
    return sample_at(coords[i % cols], coords[cols + i / cols]);
}

fn remap_pixel(i: u32) -> u32 {
    let xb = coords[2u * i];
    let yb = coords[2u * i + 1u];
    if (params.args.w == SAMPLER_NEAREST && (!finite_bits(xb) || !finite_bits(yb))) {
        return REFUSE;
    }
    return sample_at(xb, yb);
}

// ------------------------------------------------------------ homography

fn coord_i128(base: u32) -> vec4<u32> {
    return vec4<u32>(coords[base], coords[base + 1u], coords[base + 2u], coords[base + 3u]);
}

// `a * b` modulo 2^128.
fn u128_mul_u32(a: vec4<u32>, b: u32) -> vec4<u32> {
    var out = vec4<u32>(0u);
    var carry = 0u;
    for (var i = 0u; i < 4u; i++) {
        let p = mul_wide(a[i], b);
        let s = p.x + carry;
        out[i] = s;
        carry = p.y + select(0u, 1u, s < p.x);
    }
    return out;
}

fn i128_neg(a: vec4<u32>) -> vec4<u32> {
    return u128_add(~a, vec4<u32>(1u, 0u, 0u, 0u));
}

// `value as f64` of an i128: to nearest, ties to even.
fn i128_to_d(a: vec4<u32>) -> vec2<u32> {
    let neg = (a.w >> 31u) != 0u;
    let m = select(a, i128_neg(a), neg);
    if ((m.x | m.y | m.z | m.w) == 0u) {
        return D_ZERO;
    }
    let lz = u128_clz(m);
    let n = u128_shl(m, lz);
    var top = vec2<u32>(n.z, n.w);
    if ((n.x | n.y) != 0u) {
        top.x |= 1u;
    }
    return d_round(select(0u, 1u, neg), 127i - i32(lz), top);
}

// The bits of `value as f32` of a soft f64: to nearest, ties to even, subnormals included.
fn d_to_f32_bits(a: vec2<u32>) -> u32 {
    let sign = a.y & 0x80000000u;
    let biased = d_exp(a);
    if (biased == 0u) {
        return sign;
    }
    let e = i32(biased) - 1023i;
    if (e > 127i) {
        return sign | 0x7f800000u;
    }
    var shift = 29u;
    if (e < -126i) {
        shift += u32(-126i - e);
    }
    if (shift > 60u) {
        return sign;
    }
    let mant = d_mant(a);
    var kept = u64_shr(mant, shift).x;
    if ((u64_shr(mant, shift - 1u).x & 1u) == 1u && (u64_low_bits(mant, shift - 1u) || (kept & 1u) == 1u)) {
        kept += 1u;
    }
    if (e < -126i) {
        return sign | kept;
    }
    return sign | ((u32(e + 127i) << 23u) + (kept - 0x800000u));
}

// The quotient of two i128 numerators as the bits of the CPU's f32: `(n as f64 / d as f64) as f32`.
fn quotient_bits(n: vec4<u32>, den: vec2<u32>) -> u32 {
    return d_to_f32_bits(d_div(i128_to_d(n), den));
}

fn homography_pixel(i: u32) -> u32 {
    let cols = params.args.x;
    let x = i % cols;
    let row = 12u + 12u * (i / cols);
    let den = u128_add(coord_i128(row + 8u), u128_mul_u32(coord_i128(8u), x));
    if ((den.x | den.y | den.z | den.w) == 0u) {
        return REFUSE;
    }
    let nx = u128_add(coord_i128(row), u128_mul_u32(coord_i128(0u), x));
    let ny = u128_add(coord_i128(row + 4u), u128_mul_u32(coord_i128(4u), x));
    let d = i128_to_d(den);
    return sample_at(quotient_bits(nx, d), quotient_bits(ny, d));
}

// ------------------------------------------------------------ cells and patches

fn cell_tap(ox: i32, oy: i32, xx: i32, yy: i32) -> u32 {
    if (params.border.z != 0u) {
        return tap(sat_add(ox, xx), sat_add(oy, yy));
    }
    return tap(ox + xx, oy + yy);
}

fn cell_pixel(i: u32) -> u32 {
    let cols = params.args.x;
    let ox = bitcast<i32>(coords[i % cols]);
    let oy = bitcast<i32>(coords[cols + i / cols]);
    let cw = params.extra.x;
    let ch = params.extra.y;
    let mode = params.extra.z;
    let len = cw * ch;
    let center_index = len / 2u;
    var sum = 0u;
    var majority = 0u;
    var low = 255u;
    var high = 0u;
    var center = 0u;
    var index = 0u;
    for (var yy = 0u; yy < ch; yy++) {
        for (var xx = 0u; xx < cw; xx++) {
            let value = cell_tap(ox, oy, i32(xx), i32(yy));
            if (value == REFUSE) {
                return REFUSE;
            }
            sum += value;
            if (value >= params.extra.w) {
                majority += 1u;
            }
            low = min(low, value);
            high = max(high, value);
            if (index == center_index) {
                center = value;
            }
            index += 1u;
        }
    }
    let mean = min((sum + len / 2u) / max(len, 1u), 255u);
    switch mode {
        case CELL_MAJORITY: {
            return select(0u, 255u, majority * 2u >= len);
        }
        case CELL_MIN: {
            return low;
        }
        case CELL_MAX: {
            return high;
        }
        case CELL_ADAPTIVE: {
            let bar = clamp(i32(mean) - bitcast<i32>(params.extra.w), -32768i, 32767i);
            return select(0u, 255u, i32(center) >= bar);
        }
        default: {
            return mean;
        }
    }
}

fn patch_pixel(i: u32) -> u32 {
    let w = params.args.x;
    return tap(
        sat_add(bitcast<i32>(params.extra.x), i32(i % w)),
        sat_add(bitcast<i32>(params.extra.y), i32(i / w))
    );
}

fn output_pixel(i: u32) -> u32 {
    switch params.size.w {
        case OP_GRID: {
            return grid_pixel(i);
        }
        case OP_REMAP: {
            return remap_pixel(i);
        }
        case OP_HOMOGRAPHY: {
            return homography_pixel(i);
        }
        case OP_CELL: {
            return cell_pixel(i);
        }
        default: {
            return patch_pixel(i);
        }
    }
}

@compute @workgroup_size(64)
fn run_sampling(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = params.fargs.x;
    let word = flat(id, groups);
    if (word >= params.args.z) {
        return;
    }
    let total = params.args.x * params.args.y;
    var v = 0u;
    var refused = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < total) {
            let value = output_pixel(i);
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
