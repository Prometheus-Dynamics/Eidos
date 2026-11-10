// color.conversions on the GPU (see gpu/color.rs), the CPU op's own rules.
// A frame goes through three steps: a decode pass writes one pixel word per
// pixel (`pix`, RGBA in the low to high bytes; alpha 255 where the source has
// none), a map pass rewrites each word in place, and an encode pass packs the
// words into the destination layout, one writer per destination word. Luma
// and masks are the red byte of the pixel word, encoded at one byte a pixel.
//
// Every map keeps the CPU's arithmetic. Lookups of the tables the CPU derives
// from its config come from the host (the same f32 formulas, run on the
// host); per-pixel float maths uses exact.wgsl for unfused f32, products,
// quotients and square roots, and `exact_cbrt` for the cube root in Luv.
// The sRGB gamma of Luv's output is the CPU's own byte: the host finds, by
// bisection over the CPU's `srgb_encode`, the smallest f32 reaching each
// byte, and the shader bisects those 255 thresholds.
//
// Slots (binding = slot + 1): 0 src bytes, 1 pixel words, 2 dst bytes,
// 3 the HSV tables, 4 the forward Lab tables, 5 the inverse Lab tables,
// 6 the Luv tables, 7 op records and cell reductions, 8 a mask plane or
// sample weights.

struct Params {
    // width, height, pixels, dst bytes
    size: vec4<u32>,
    // bytes per pixel, red offset, blue offset, has alpha
    src: vec4<u32>,
    // bytes per pixel, red offset, blue offset, has alpha
    dst: vec4<u32>,
    args: vec4<u32>,
    more: vec4<u32>,
    // op floats in x, y, z; w holds 0.0 for exact_zero
    fargs: vec4<f32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> src: array<u32>;
@group(0) @binding(2) var<storage, read_write> pix: array<u32>;
@group(0) @binding(3) var<storage, read_write> dst: array<u32>;
@group(0) @binding(4) var<storage, read> hsv_table: array<u32>;
@group(0) @binding(5) var<storage, read> lab_forward: array<u32>;
@group(0) @binding(6) var<storage, read> lab_inverse: array<u32>;
@group(0) @binding(7) var<storage, read> luv_table: array<u32>;
@group(0) @binding(8) var<storage, read_write> cells: array<u32>;
@group(0) @binding(9) var<storage, read> mask_plane: array<u32>;

const K_UNIT: f32 = 3.921568859e-03;
const K_6_180: f32 = 3.333333507e-02;
const K_16_116: f32 = 1.379310340e-01;
const K_1_116: f32 = 8.620689623e-03;
const K_1_9033: f32 = 1.107051969e-03;
const K_100_255: f32 = 3.921568692e-01;
const F32_EPSILON: f32 = 1.192092896e-07;

// Cells of an image, for the folds (histograms, stats).
const CELL_SIDE: u32 = 64u;
const STATS_WORDS: u32 = 11u;
const WEIGHTED_WORDS: u32 = 16u;

fn flat(id: vec3<u32>, groups: vec3<u32>, size: u32) -> u32 {
    return id.x + id.y * groups.x * size;
}

fn pixels() -> u32 {
    return params.size.z;
}

fn width() -> u32 {
    return params.size.x;
}

fn height() -> u32 {
    return params.size.y;
}

fn byte_of(word: u32, k: u32) -> u32 {
    return (word >> (k * 8u)) & 255u;
}

fn src_byte(i: u32) -> u32 {
    return byte_of(src[i >> 2u], i & 3u);
}

fn mask_byte(i: u32) -> u32 {
    return byte_of(mask_plane[i >> 2u], i & 3u);
}

fn pack_word(r: u32, g: u32, b: u32, a: u32) -> u32 {
    return r | (g << 8u) | (b << 16u) | (a << 24u);
}

fn unpack_pixel(p: u32) -> vec4<u32> {
    return vec4<u32>(p & 255u, (p >> 8u) & 255u, (p >> 16u) & 255u, p >> 24u);
}

fn clamp_byte(v: i32) -> u32 {
    return u32(clamp(v, 0, 255));
}

// `value.round_ties_even().clamp(0.0, 255.0) as u8`.
fn even_byte(value: f32) -> u32 {
    return u32(clamp(round(value), 0.0, 255.0));
}

// Rust's `f32::round`: halves away from zero.
fn rust_round(x: f32) -> f32 {
    let t = trunc(x);
    if (abs(x - t) >= 0.5) {
        return t + select(1.0, -1.0, x < 0.0);
    }
    return t;
}

// --------------------------------------------------------------- decode

@compute @workgroup_size(64)
fn decode_packed(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    let at = i * params.src.x;
    let a = select(255u, src_byte(at + 3u), params.src.w == 1u);
    pix[i] = pack_word(src_byte(at + params.src.y), src_byte(at + 1u), src_byte(at + params.src.z), a);
}

// The color index (0 red, 1 green, 2 blue) of the mosaic at (x, y);
// `args.x` is the pattern (0 RGGB, 1 BGGR, 2 GBRG, 3 GRBG).
fn bayer_color(x: u32, y: u32) -> u32 {
    let p = params.args.x;
    let xb = x & 1u;
    let yb = y & 1u;
    let red = (p == 0u && xb == 0u && yb == 0u) || (p == 3u && xb == 1u && yb == 0u)
        || (p == 2u && xb == 0u && yb == 1u) || (p == 1u && xb == 1u && yb == 1u);
    if (red) {
        return 0u;
    }
    let blue = (p == 1u && xb == 0u && yb == 0u) || (p == 2u && xb == 1u && yb == 0u)
        || (p == 3u && xb == 0u && yb == 1u) || (p == 0u && xb == 1u && yb == 1u);
    if (blue) {
        return 2u;
    }
    return 1u;
}

fn bayer_at(x: u32, y: u32) -> u32 {
    return src_byte(y * width() + x);
}

// `args.y` is 1 for green smoothing at interior green sites.
@compute @workgroup_size(64)
fn demosaic(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    let w = width();
    let h = height();
    let x = i % w;
    let y = i / w;
    var sums = vec3<u32>(0u);
    var counts = vec3<u32>(0u);
    let y0 = max(y, 1u) - 1u;
    let y1 = min(y + 1u, h - 1u);
    let x0 = max(x, 1u) - 1u;
    let x1 = min(x + 1u, w - 1u);
    for (var yy = y0; yy <= y1; yy++) {
        for (var xx = x0; xx <= x1; xx++) {
            let c = bayer_color(xx, yy);
            sums[c] += bayer_at(xx, yy);
            counts[c] += 1u;
        }
    }
    let measured = bayer_at(x, y);
    let site = bayer_color(x, y);
    var out = vec3<u32>(measured);
    for (var c = 0u; c < 3u; c++) {
        if (c != site && counts[c] != 0u) {
            out[c] = (sums[c] + counts[c] / 2u) / counts[c];
        }
    }
    let interior = w >= 3u && y > 0u && y + 1u < h && x > 0u && x + 1u < w;
    if (params.args.y == 1u && site == 1u && interior) {
        let diagonal = bayer_at(x - 1u, y - 1u) + bayer_at(x + 1u, y - 1u)
            + bayer_at(x - 1u, y + 1u) + bayer_at(x + 1u, y + 1u);
        out.y = (measured + diagonal + 2u) / 5u;
    }
    pix[i] = pack_word(out.x, out.y, out.z, 255u);
}

// A YUV sample's byte offsets: (luma, u, v) of pixel `i`. `kind` is 0 NV12,
// 1 NV21, 2 YUYV, 3 UYVY.
fn yuv_offsets(i: u32, kind: u32) -> vec3<u32> {
    let w = width();
    let x = i % w;
    let y = i / w;
    if (kind <= 1u) {
        let pair = (x / 2u) * 2u;
        let base = w * height() + (y / 2u) * w + pair;
        if (kind == 0u) {
            return vec3<u32>(i, base, base + 1u);
        }
        return vec3<u32>(i, base + 1u, base);
    }
    let base = y * 2u * w + (x / 2u) * 4u;
    let odd = (x & 1u) * 2u;
    if (kind == 2u) {
        return vec3<u32>(base + odd, base + 1u, base + 3u);
    }
    return vec3<u32>(base + odd + 1u, base, base + 2u);
}

// `args`: kind, y offset, cy, cvr; `more`: cvg, cug, cub.
@compute @workgroup_size(64)
fn decode_yuv(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    let at = yuv_offsets(i, params.args.x);
    let y = max(i32(src_byte(at.x)) - i32(params.args.y), 0) * i32(params.args.z);
    let u = i32(src_byte(at.y)) - 128;
    let v = i32(src_byte(at.z)) - 128;
    let cvr = i32(params.args.w);
    let cvg = i32(params.more.x);
    let cug = i32(params.more.y);
    let cub = i32(params.more.z);
    let round_bias = 1 << 19u;
    let r = (y + cvr * v + round_bias) >> 20u;
    let g = (y + cvg * v + cug * u + round_bias) >> 20u;
    let b = (y + cub * u + round_bias) >> 20u;
    pix[i] = pack_word(clamp_byte(r), clamp_byte(g), clamp_byte(b), 255u);
}

// The BT.601 limited-range 8-bit conversion of the color mask's YUV routes
// (`yuv_to_rgb8`); `more.x` is the kind.
@compute @workgroup_size(64)
fn decode_yuv_mask(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    let at = yuv_offsets(i, params.more.x);
    let c = max(i32(src_byte(at.x)) - 16, 0);
    let d = i32(src_byte(at.y)) - 128;
    let e = i32(src_byte(at.z)) - 128;
    let r = (298 * c + 409 * e + 128) >> 8u;
    let g = (298 * c - 100 * d - 208 * e + 128) >> 8u;
    let b = (298 * c + 516 * d + 128) >> 8u;
    pix[i] = pack_word(clamp_byte(r), clamp_byte(g), clamp_byte(b), 255u);
}

// The luma bytes of a YUV frame, as the luma-range mask reads them.
@compute @workgroup_size(64)
fn decode_yuv_luma(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    pix[i] = src_byte(yuv_offsets(i, params.more.x).x);
}

// --------------------------------------------------------------- encode

@compute @workgroup_size(64)
fn encode_packed(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let i = flat(id, groups, 64u);
    let bytes = params.size.w;
    if (i * 4u >= bytes) {
        return;
    }
    let bpp = params.dst.x;
    var word = 0u;
    for (var k = 0u; k < 4u; k++) {
        let at = i * 4u + k;
        if (at >= bytes) {
            break;
        }
        let p = pix[at / bpp];
        let channel = at % bpp;
        var value: u32;
        if (bpp == 1u || channel == params.dst.y) {
            value = p & 255u;
        } else if (channel == 1u) {
            value = (p >> 8u) & 255u;
        } else if (channel == params.dst.z) {
            value = (p >> 16u) & 255u;
        } else {
            value = p >> 24u;
        }
        word |= value << (k * 8u);
    }
    dst[i] = word;
}

@compute @workgroup_size(64)
fn copy_plane(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let i = flat(id, groups, 64u);
    if (i * 4u >= params.size.w) {
        return;
    }
    dst[i] = src[i];
}

// ------------------------------------------------------------- integer maps

fn table_byte(i: u32) -> u32 {
    return byte_of(hsv_table[i >> 2u], i & 3u);
}

fn hue_ratio(diff: i32, delta: u32, sector: u32) -> u32 {
    return table_byte((sector * 511u + u32(diff + 255)) * 256u + delta);
}

@compute @workgroup_size(64)
fn rgb_to_hsv(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    let p = unpack_pixel(pix[i]);
    let r = i32(p.x);
    let g = i32(p.y);
    let b = i32(p.z);
    let v = max(p.x, max(p.y, p.z));
    let delta = v - min(p.x, min(p.y, p.z));
    var hue = 0u;
    if (delta != 0u) {
        if (v == p.x) {
            hue = hue_ratio(g - b, delta, 0u);
        } else if (v == p.y) {
            hue = hue_ratio(b - r, delta, 1u);
        } else {
            hue = hue_ratio(r - g, delta, 2u);
        }
    }
    var sat = 0u;
    if (v != 0u) {
        sat = table_byte(392448u + delta * 256u + v);
    }
    pix[i] = pack_word(hue, sat, v, p.w);
}

@compute @workgroup_size(64)
fn hsv_to_rgb(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    let p = unpack_pixel(pix[i]);
    let scaled = p.x * 6u;
    let unwrapped = scaled / 255u;
    let sector_offset = scaled - unwrapped * 255u;
    var x_factor = sector_offset;
    if ((unwrapped & 1u) == 1u) {
        x_factor = 255u - sector_offset;
    }
    var sector = unwrapped;
    if (unwrapped == 6u) {
        sector = 0u;
    }
    let value = p.z;
    let chroma = value * p.y;
    let m = value - (chroma + 127u) / 255u;
    let x = value - (chroma * (255u - x_factor) + 32512u) / 65025u;
    var out: vec3<u32>;
    switch sector {
        case 0u: { out = vec3<u32>(value, x, m); }
        case 1u: { out = vec3<u32>(x, value, m); }
        case 2u: { out = vec3<u32>(m, value, x); }
        case 3u: { out = vec3<u32>(m, x, value); }
        case 4u: { out = vec3<u32>(x, m, value); }
        default: { out = vec3<u32>(value, m, x); }
    }
    pix[i] = pack_word(out.x, out.y, out.z, p.w);
}

fn descale16(v: i32) -> u32 {
    return clamp_byte((v + 32768) >> 16u);
}

@compute @workgroup_size(64)
fn rgb_to_ycbcr(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    let p = unpack_pixel(pix[i]);
    let r = i32(p.x);
    let g = i32(p.y);
    let b = i32(p.z);
    let y = descale16(19595 * r + 38470 * g + 7471 * b);
    let cb = descale16(8388608 - 11059 * r - 21709 * g + 32768 * b);
    let cr = descale16(8388608 + 32768 * r - 27439 * g - 5329 * b);
    pix[i] = pack_word(y, cb, cr, p.w);
}

@compute @workgroup_size(64)
fn ycbcr_to_rgb(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    let p = unpack_pixel(pix[i]);
    let y = i32(p.x) << 16u;
    let cb = i32(p.y) - 128;
    let cr = i32(p.z) - 128;
    let r = descale16(y + 91881 * cr);
    let g = descale16(y - 22553 * cb - 46802 * cr);
    let b = descale16(y + 116130 * cb);
    pix[i] = pack_word(r, g, b, p.w);
}

fn descale12(v: i32) -> u32 {
    return clamp_byte((v + 2048) >> 12u);
}

@compute @workgroup_size(64)
fn rgb_to_xyz(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    let p = unpack_pixel(pix[i]);
    let r = i32(p.x);
    let g = i32(p.y);
    let b = i32(p.z);
    let x = descale12(1689 * r + 1465 * g + 739 * b);
    let y = descale12(871 * r + 2929 * g + 296 * b);
    let z = descale12(79 * r + 488 * g + 3892 * b);
    pix[i] = pack_word(x, y, z, p.w);
}

@compute @workgroup_size(64)
fn xyz_to_rgb(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    let p = unpack_pixel(pix[i]);
    let x = i32(p.x);
    let y = i32(p.y);
    let z = i32(p.z);
    let r = descale12(13273 * x - 6296 * y - 2042 * z);
    let g = descale12(-3970 * x + 7684 * y + 170 * z);
    let b = descale12(228 * x - 836 * y + 4331 * z);
    pix[i] = pack_word(r, g, b, p.w);
}

// -------------------------------------------------------------------- Lab

const LAB_L_BYTES: u32 = 10496u;
const LAB_A_BYTES: u32 = 12544u;
const LAB_B_BYTES: u32 = 28929u;
const LAB_XY_BIAS: vec3<i32> = vec3<i32>(-2451, -1381, -1493);
const LAB_Z_BIAS: vec3<i32> = vec3<i32>(-19612, -30, -769);
const LAB_INVERSE_Z: u32 = 131072u;
const LAB_INVERSE_SRGB: u32 = 262144u;

fn lab_byte(words: u32, i: u32) -> u32 {
    return byte_of(lab_forward[words + (i >> 2u)], i & 3u);
}

fn clamp_index(v: i32) -> u32 {
    return u32(clamp(v, 0, 8191));
}

fn lab_contribution(table: u32, v: u32) -> i32 {
    return i32(lab_forward[8192u + table * 256u + v]);
}

@compute @workgroup_size(64)
fn rgb_to_lab(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    let p = unpack_pixel(pix[i]);
    let x_index = clamp_index(lab_contribution(0u, p.x) + lab_contribution(1u, p.y) + lab_contribution(2u, p.z));
    let y_index = clamp_index(lab_contribution(3u, p.x) + lab_contribution(4u, p.y) + lab_contribution(5u, p.z));
    let z_index = clamp_index(lab_contribution(6u, p.x) + lab_contribution(7u, p.y) + lab_contribution(8u, p.z));
    let fx = i32(lab_forward[x_index]);
    let fy = i32(lab_forward[y_index]);
    let fz = i32(lab_forward[z_index]);
    let l = lab_byte(LAB_L_BYTES, y_index);
    let a = lab_byte(LAB_A_BYTES, u32(clamp(fx - fy + 32768, 0, 65536)));
    let b = lab_byte(LAB_B_BYTES, u32(clamp(fy - fz + 32768, 0, 65536)));
    pix[i] = pack_word(l, a, b, p.w);
}

fn lab_inverse_entry(base: u32, index: u32) -> vec3<i32> {
    let first = lab_inverse[base + index * 2u];
    let second = lab_inverse[base + index * 2u + 1u];
    return vec3<i32>(i32(first & 0xffffu), i32(first >> 16u), i32(second & 0xffffu));
}

fn srgb_unit_byte(index: u32) -> u32 {
    return byte_of(lab_inverse[LAB_INVERSE_SRGB + (index >> 2u)], index & 3u);
}

@compute @workgroup_size(64)
fn lab_to_rgb(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    let p = unpack_pixel(pix[i]);
    let xy = lab_inverse_entry(0u, p.x * 256u + p.y) + LAB_XY_BIAS;
    let z = lab_inverse_entry(LAB_INVERSE_Z, p.x * 256u + p.z) + LAB_Z_BIAS;
    let sum = xy + z;
    pix[i] = pack_word(
        srgb_unit_byte(clamp_index(sum.x)),
        srgb_unit_byte(clamp_index(sum.y)),
        srgb_unit_byte(clamp_index(sum.z)),
        p.w,
    );
}

// ------------------------------------------------------------ float helpers

// The correctly rounded cube root of a positive normal f32, which is what
// `f32::cbrt` gave on every f32 of Luv's range on the machine this was
// checked on; a libm that rounds its cube root differently can differ from
// it by a unit in the last place. The estimate is refined and then corrected
// with the exact integer comparison `(2c + 1)^3` against `m * 2^(49 + r)`.
fn exact_cbrt(y: f32) -> f32 {
    let bits = bitcast<u32>(y);
    let e = i32((bits >> 23u) & 255u) - 127;
    let m = (bits & 0x7fffffu) | 0x800000u;
    let r = u32(((e % 3) + 3) % 3);
    let q = (e - i32(r)) / 3;
    let target_value = u128_shl(vec4<u32>(m, 0u, 0u, 0u), 49u + r);
    // A float estimate of cbrt(y * 2^-3q) in [1, 2), refined by Newton's
    // iteration, then corrected to the bracket of the exact root.
    let v = exact_mul(y, pow2_f32(-3 * q));
    var t = pow(v, 0.33333334);
    t = t - (exact_mul(t, exact_mul(t, t)) - v) / exact_mul(3.0, exact_mul(t, t));
    var c = u32(clamp(floor(exact_mul(t, 8388608.0)), 8388608.0, 16777215.0));
    for (var step = 0u; step < 32u; step++) {
        if (cube_le_target(2u * c + 1u, target_value)) {
            c += 1u;
        } else if (!cube_le_target(2u * c - 1u, target_value)) {
            c -= 1u;
        } else {
            break;
        }
    }
    return exact_mul(f32(c), pow2_f32(q - 23));
}

// Whether v^3 <= t, for an odd v < 2^25 and t < 2^75.
fn cube_le_target(v: u32, t: vec4<u32>) -> bool {
    let square = mul_wide(v, v);
    let cube = u64_mul_full(square, vec2<u32>(v, 0u));
    return !u128_lt(t, cube);
}

// ----------------------------------------------------------------- HLS

fn rgb_to_hls_pixel(p: vec4<u32>) -> vec3<u32> {
    let r = exact_mul(f32(p.x), K_UNIT);
    let g = exact_mul(f32(p.y), K_UNIT);
    let b = exact_mul(f32(p.z), K_UNIT);
    let vmax = max(max(r, g), b);
    let vmin = min(min(r, g), b);
    var diff = vmax - vmin;
    let l = exact_mul(vmax + vmin, 0.5);
    var h = 0.0;
    var s = 0.0;
    if (diff > F32_EPSILON) {
        if (l < 0.5) {
            s = exact_div(diff, vmax + vmin);
        } else {
            // In order (NVIDIA's compiler reassociates a plain chain).
            s = exact_div(diff, exact_keep(2.0 - vmax) - vmin);
        }
        diff = exact_div(60.0, diff);
        if (vmax == r) {
            h = exact_mul(g - b, diff);
        } else if (vmax == g) {
            h = exact_mul(b - r, diff) + 120.0;
        } else {
            h = exact_mul(r - g, diff) + 240.0;
        }
        if (h < 0.0) {
            h += 360.0;
        }
    }
    return vec3<u32>(even_byte(exact_mul(h, 0.5)), even_byte(exact_mul(l, 255.0)), even_byte(exact_mul(s, 255.0)));
}

fn hls_to_rgb_pixel(p: vec4<u32>) -> vec3<u32> {
    let l = exact_mul(f32(p.y), K_UNIT);
    let s = exact_mul(f32(p.z), K_UNIT);
    var red = l;
    var green = l;
    var blue = l;
    if (s != 0.0) {
        var p2: f32;
        if (l <= 0.5) {
            p2 = exact_mul(l, 1.0 + s);
        } else {
            p2 = (l + s) - exact_mul(l, s);
        }
        let p1 = exact_mul(2.0, l) - p2;
        var h = exact_mul(f32(p.x), K_6_180);
        while (h >= 6.0) {
            h -= 6.0;
        }
        let sector = u32(floor(h));
        h -= f32(sector);
        let rising = p1 + exact_mul(p2 - p1, 1.0 - h);
        let falling = p1 + exact_mul(p2 - p1, h);
        let tab = array<f32, 4>(p2, p1, rising, falling);
        // b, g, r indices per sector.
        let sectors = array<vec3<u32>, 6>(
            vec3<u32>(1u, 3u, 0u),
            vec3<u32>(1u, 0u, 2u),
            vec3<u32>(3u, 0u, 1u),
            vec3<u32>(0u, 2u, 1u),
            vec3<u32>(0u, 1u, 3u),
            vec3<u32>(2u, 1u, 0u),
        );
        let which = sectors[sector];
        blue = tab[which.x];
        green = tab[which.y];
        red = tab[which.z];
    }
    return vec3<u32>(even_byte(exact_mul(red, 255.0)), even_byte(exact_mul(green, 255.0)), even_byte(exact_mul(blue, 255.0)));
}

@compute @workgroup_size(64)
fn rgb_to_hls(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    exact_zero = params.fargs.w;
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    let p = unpack_pixel(pix[i]);
    let out = rgb_to_hls_pixel(p);
    pix[i] = pack_word(out.x, out.y, out.z, p.w);
}

@compute @workgroup_size(64)
fn hls_to_rgb(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    exact_zero = params.fargs.w;
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    let p = unpack_pixel(pix[i]);
    let out = hls_to_rgb_pixel(p);
    pix[i] = pack_word(out.x, out.y, out.z, p.w);
}

// ----------------------------------------------------------------- Luv

fn luv_linear(v: u32) -> f32 {
    return bitcast<f32>(luv_table[v]);
}

// Row `row` of a 3x3 float matrix against `v`, unfused, left to right.
fn dot3(row: vec3<f32>, v: vec3<f32>) -> f32 {
    return (exact_mul(row.x, v.x) + exact_mul(row.y, v.y)) + exact_mul(row.z, v.z);
}

@compute @workgroup_size(64)
fn rgb_to_luv(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    exact_zero = params.fargs.w;
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    let p = unpack_pixel(pix[i]);
    let linear_rgb = vec3<f32>(luv_linear(p.x), luv_linear(p.y), luv_linear(p.z));
    let x = dot3(vec3<f32>(0.412453, 0.35758, 0.180423), linear_rgb);
    let y = dot3(vec3<f32>(0.212671, 0.71516, 0.072169), linear_rgb);
    let z = dot3(vec3<f32>(0.019334, 0.119193, 0.950227), linear_rgb);
    var fy: f32;
    if (y > 0.008856) {
        fy = exact_cbrt(y);
    } else {
        fy = exact_mul(7.787, y) + K_16_116;
    }
    let l = exact_mul(116.0, fy) - 16.0;
    let un = params.fargs.x;
    let vn = params.fargs.y;
    let sum = (x + exact_mul(15.0, y)) + exact_mul(3.0, z);
    let d = exact_div(52.0, max(sum, F32_EPSILON));
    let u = exact_mul(l, exact_mul(x, d) - exact_mul(13.0, un));
    let v = exact_mul(l, exact_mul(exact_mul(2.25, y), d) - exact_mul(13.0, vn));
    pix[i] = pack_word(
        even_byte(exact_mul(l, 2.55)),
        even_byte(exact_mul(u, 0.720339) + 96.52542),
        even_byte(exact_mul(v, 0.97328244) + 136.25954),
        p.w,
    );
}

// The byte the CPU's sRGB encoding gives a linear value in [0, 1]: the
// largest `k` whose host-derived threshold is at most `v`.
fn srgb_output_byte(v: f32) -> u32 {
    var lo = 0u;
    var hi = 255u;
    while (lo < hi) {
        let mid = (lo + hi + 1u) / 2u;
        if (v >= bitcast<f32>(luv_table[256u + mid])) {
            lo = mid;
        } else {
            hi = mid - 1u;
        }
    }
    return lo;
}

@compute @workgroup_size(64)
fn luv_to_rgb(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    exact_zero = params.fargs.w;
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    let p = unpack_pixel(pix[i]);
    let l = exact_mul(f32(p.x), K_100_255);
    let u = exact_mul(f32(p.y), 1.3882353) - 134.0;
    let v = exact_mul(f32(p.z), 1.027451) - 140.0;
    var y: f32;
    if (l >= 8.0) {
        let t = exact_mul(l + 16.0, K_1_116);
        y = exact_mul(exact_mul(t, t), t);
    } else {
        y = exact_mul(l, K_1_9033);
    }
    let un = params.fargs.x;
    let vn = params.fargs.y;
    let l13 = exact_mul(l, 13.0);
    let up = exact_mul(3.0, u + exact_mul(l13, un));
    let denominator = v + exact_mul(l13, vn);
    var vp: f32;
    if (denominator == 0.0) {
        vp = 0.25;
    } else {
        vp = clamp(exact_div(0.25, denominator), -0.25, 0.25);
    }
    let x = clamp(exact_mul(exact_mul(exact_mul(3.0, up), vp), y), 0.0, 2.0);
    let z = clamp(exact_mul(y, exact_mul(exact_mul(156.0, l) - up, vp) - 5.0), 0.0, 2.0);
    let xyz = vec3<f32>(x, y, z);
    let r = clamp(dot3(vec3<f32>(3.240479, -1.53715, -0.498535), xyz), 0.0, 1.0);
    let g = clamp(dot3(vec3<f32>(-0.969256, 1.875991, 0.041556), xyz), 0.0, 1.0);
    let b = clamp(dot3(vec3<f32>(0.055648, -0.204043, 1.057311), xyz), 0.0, 1.0);
    pix[i] = pack_word(srgb_output_byte(r), srgb_output_byte(g), srgb_output_byte(b), p.w);
}

// ------------------------------------------------------------ HSV float

// `f32::rem_euclid` by a positive constant `m`.
fn rem_euclid(x: f32, m: f32) -> f32 {
    let r = float_mod(x, m);
    if (r < 0.0) {
        return r + m;
    }
    return r;
}

// `x % m` for finite `x` and a positive integer `m`: the truncated remainder,
// exact for every finite `x` (the CPU's `f32 %`).
fn float_mod(x: f32, m: f32) -> f32 {
    let a = abs(x);
    if (a < m) {
        return x;
    }
    var r: f32;
    if (a < 16777216.0) {
        r = a - exact_mul(floor(a / m), m);
        while (r >= m) {
            r -= m;
        }
        while (r < 0.0) {
            r += m;
        }
    } else {
        // An integer above 2^24: its bits fit in `mantissa << shift`; the
        // remainder doubles `shift` times.
        let bits = bitcast<u32>(a);
        let exponent = i32((bits >> 23u) & 255u) - 127;
        let mantissa = (bits & 0x7fffffu) | 0x800000u;
        let modulus = u32(m);
        var rem = mantissa % modulus;
        for (var k = 0; k < exponent - 23; k++) {
            rem = (rem * 2u) % modulus;
        }
        r = f32(rem);
    }
    if (x < 0.0) {
        return -r;
    }
    return r;
}

// The CPU's `rgb_to_hsv` in f32: hue in degrees, saturation and value in
// 0..=1.
fn float_hsv(r8: u32, g8: u32, b8: u32) -> vec3<f32> {
    let r = exact_div(f32(r8), 255.0);
    let g = exact_div(f32(g8), 255.0);
    let b = exact_div(f32(b8), 255.0);
    let vmax = max(max(r, g), b);
    let vmin = min(min(r, g), b);
    let delta = vmax - vmin;
    var hue = 0.0;
    if (delta != 0.0) {
        if (vmax == r) {
            hue = exact_mul(60.0, rem_euclid(exact_div(g - b, delta), 6.0));
        } else if (vmax == g) {
            hue = exact_mul(60.0, exact_div(b - r, delta) + 2.0);
        } else {
            hue = exact_mul(60.0, exact_div(r - g, delta) + 4.0);
        }
    }
    var saturation = 0.0;
    if (vmax != 0.0) {
        saturation = exact_div(delta, vmax);
    }
    return vec3<f32>(hue, saturation, vmax);
}

fn float_hsl(r8: u32, g8: u32, b8: u32) -> vec3<f32> {
    let r = exact_div(f32(r8), 255.0);
    let g = exact_div(f32(g8), 255.0);
    let b = exact_div(f32(b8), 255.0);
    let vmax = max(max(r, g), b);
    let vmin = min(min(r, g), b);
    let delta = vmax - vmin;
    let lightness = exact_mul(vmax + vmin, 0.5);
    var hue = 0.0;
    if (delta != 0.0) {
        if (vmax == r) {
            hue = exact_mul(60.0, rem_euclid(exact_div(g - b, delta), 6.0));
        } else if (vmax == g) {
            hue = exact_mul(60.0, exact_div(b - r, delta) + 2.0);
        } else {
            hue = exact_mul(60.0, exact_div(r - g, delta) + 4.0);
        }
    }
    var saturation = 0.0;
    if (delta != 0.0) {
        saturation = exact_div(delta, 1.0 - abs(exact_mul(2.0, lightness) - 1.0));
    }
    return vec3<f32>(hue, saturation, lightness);
}

fn channel_byte(value: f32) -> u32 {
    return u32(clamp(rust_round(value), 0.0, 255.0));
}

// The CPU's `hsv_to_rgb` for a finite hue (degrees), `s`, `v`.
fn hsv_floats_to_rgb(h_in: f32, s_in: f32, v_in: f32) -> vec3<u32> {
    let h = rem_euclid(h_in, 360.0);
    let s = clamp(s_in, 0.0, 1.0);
    let v = clamp(v_in, 0.0, 1.0);
    let c = exact_mul(v, s);
    let x = exact_mul(c, 1.0 - abs(rem_euclid(exact_div(h, 60.0), 2.0) - 1.0));
    let m = v - c;
    var rgb: vec3<f32>;
    if (h < 60.0) {
        rgb = vec3<f32>(c, x, 0.0);
    } else if (h < 120.0) {
        rgb = vec3<f32>(x, c, 0.0);
    } else if (h < 180.0) {
        rgb = vec3<f32>(0.0, c, x);
    } else if (h < 240.0) {
        rgb = vec3<f32>(0.0, x, c);
    } else if (h < 300.0) {
        rgb = vec3<f32>(x, 0.0, c);
    } else {
        rgb = vec3<f32>(c, 0.0, x);
    }
    return vec3<u32>(
        channel_byte(exact_mul(rgb.x + m, 255.0)),
        channel_byte(exact_mul(rgb.y + m, 255.0)),
        channel_byte(exact_mul(rgb.z + m, 255.0)),
    );
}

// --------------------------------------------------------- adjust_color

fn lut_byte(v: u32) -> u32 {
    return byte_of(cells[v >> 2u], v & 3u);
}

@compute @workgroup_size(64)
fn adjust_lut(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    let p = unpack_pixel(pix[i]);
    pix[i] = pack_word(lut_byte(p.x), lut_byte(p.y), lut_byte(p.z), p.w);
}

// The HSV stage of `adjust_pixel`: `args` holds the hue kind (0 finite,
// 1 not finite) and saturation kind (0 finite, 1 NaN, 2 +inf, 3 -inf);
// `fargs.x` the hue in degrees and `fargs.y` the saturation gain. A hue kind
// of 1 makes the CPU's hue NaN (see the host).
@compute @workgroup_size(64)
fn adjust_hsv(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    exact_zero = params.fargs.w;
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    let p = unpack_pixel(pix[i]);
    let hsv = float_hsv(lut_byte(p.x), lut_byte(p.y), lut_byte(p.z));
    let hue_kind = params.args.x;
    let saturation_kind = params.args.y;
    // The saturation after the gain and clamp; NaN stays out of the float
    // paths, as its kind.
    var s = 0.0;
    var s_nan = false;
    switch saturation_kind {
        case 1u: {
            s_nan = true;
        }
        case 2u: {
            if (hsv.y == 0.0) {
                s_nan = true;
            } else {
                s = 1.0;
            }
        }
        case 3u: {
            if (hsv.y == 0.0) {
                s_nan = true;
            } else {
                s = 0.0;
            }
        }
        default: {
            s = clamp(exact_mul(hsv.y, params.fargs.y), 0.0, 1.0);
        }
    }
    var out: vec3<u32>;
    if (s_nan) {
        // NaN saturation: every channel of `hsv_to_rgb` is NaN and casts to 0.
        out = vec3<u32>(0u);
    } else if (hue_kind == 1u) {
        // A NaN hue selects the last sector with a NaN `x`, which casts to 0.
        let v = clamp(hsv.z, 0.0, 1.0);
        let c = exact_mul(v, s);
        let m = v - c;
        out = vec3<u32>(channel_byte(exact_mul(c + m, 255.0)), channel_byte(exact_mul(m, 255.0)), 0u);
    } else {
        let hue = rem_euclid(hsv.x + params.fargs.x, 360.0);
        out = hsv_floats_to_rgb(hue, s, hsv.z);
    }
    pix[i] = pack_word(out.x, out.y, out.z, p.w);
}

// --------------------------------------------------------------- alpha

@compute @workgroup_size(64)
fn alpha_premultiply(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    let p = unpack_pixel(pix[i]);
    let a = p.w;
    var out = vec3<u32>(0u);
    for (var c = 0u; c < 3u; c++) {
        let x = p[c] * a + 127u;
        out[c] = (x + 1u + (x >> 8u)) >> 8u;
    }
    pix[i] = pack_word(out.x, out.y, out.z, a);
}

@compute @workgroup_size(64)
fn alpha_unpremultiply(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    let p = unpack_pixel(pix[i]);
    let a = p.w;
    var out = p.xyz;
    if (a != 0u) {
        for (var c = 0u; c < 3u; c++) {
            out[c] = min((p[c] * 255u + a / 2u) / a, 255u);
        }
    }
    pix[i] = pack_word(out.x, out.y, out.z, a);
}

// ------------------------------------------------------------- luma and masks

// `args.x`: 0 Rec.601, 1 Rec.709, 2 average.
@compute @workgroup_size(64)
fn to_luma(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    exact_zero = params.fargs.w;
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    let p = unpack_pixel(pix[i]);
    var luma: u32;
    switch params.args.x {
        case 0u: {
            luma = (77u * p.x + 150u * p.y + 29u * p.z + 128u) >> 8u;
        }
        case 1u: {
            let sum = (exact_mul(0.2126, f32(p.x)) + exact_mul(0.7152, f32(p.y))) + exact_mul(0.0722, f32(p.z));
            luma = channel_byte(sum);
        }
        default: {
            luma = (p.x + p.y + p.z + 1u) / 3u;
        }
    }
    pix[i] = luma;
}

@compute @workgroup_size(64)
fn apply_mask(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    if (mask_byte(i) == 0u) {
        pix[i] = pix[i] & 0xff000000u;
    }
}

const RANGE_WORDS: u32 = 7u;

fn range_bound(record: u32, k: u32) -> f32 {
    return bitcast<f32>(cells[record + k]);
}

// `value >= bound` when the bound is not NaN (`flags` bit `k`): a NaN bound
// compares false, as on the CPU.
fn ge_bound(value: f32, record: u32, k: u32, flags: u32) -> bool {
    return ((flags >> k) & 1u) == 0u && value >= range_bound(record, k);
}

fn le_bound(value: f32, record: u32, k: u32, flags: u32) -> bool {
    return ((flags >> k) & 1u) == 0u && value <= range_bound(record, k);
}

// HsvRange / HslRange: record `record` holds the six bounds (h, s, third
// channel, min and max) and a flags word (bit 0..5 the NaN bounds, bit 6
// `min_h <= max_h`).
fn matches_range(hxx: vec3<f32>, record: u32) -> bool {
    let flags = cells[record + 6u];
    let min_h = ge_bound(hxx.x, record, 0u, flags);
    let max_h = le_bound(hxx.x, record, 1u, flags);
    var hue_ok: bool;
    if (((flags >> 6u) & 1u) == 1u) {
        hue_ok = min_h && max_h;
    } else {
        hue_ok = min_h || max_h;
    }
    return hue_ok && ge_bound(hxx.y, record, 2u, flags) && le_bound(hxx.y, record, 3u, flags)
        && ge_bound(hxx.z, record, 4u, flags) && le_bound(hxx.z, record, 5u, flags);
}

// `args`: kind, record count, min, max (byte ranges).
@compute @workgroup_size(64)
fn color_mask(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    exact_zero = params.fargs.w;
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    let p = unpack_pixel(pix[i]);
    let low = params.args.z;
    let high = params.args.w;
    var hit = false;
    switch params.args.x {
        case 0u: {
            for (var k = 0u; k < params.args.y && !hit; k++) {
                let mins = cells[k * 2u];
                let maxes = cells[k * 2u + 1u];
                hit = p.x >= (mins & 255u) && p.x <= (maxes & 255u)
                    && p.y >= ((mins >> 8u) & 255u) && p.y <= ((maxes >> 8u) & 255u)
                    && p.z >= ((mins >> 16u) & 255u) && p.z <= ((maxes >> 16u) & 255u);
            }
        }
        case 1u: {
            let hsv = float_hsv(p.x, p.y, p.z);
            for (var k = 0u; k < params.args.y && !hit; k++) {
                hit = matches_range(hsv, k * RANGE_WORDS);
            }
        }
        case 2u: {
            hit = matches_range(float_hsl(p.x, p.y, p.z), 0u);
        }
        case 3u: {
            let luma = (77u * p.x + 150u * p.y + 29u * p.z) >> 8u;
            hit = low <= luma && luma <= high;
        }
        case 4u: {
            hit = low <= p.w && p.w <= high;
        }
        default: {
            hit = low <= p.x && p.x <= high;
        }
    }
    pix[i] = select(0u, 255u, hit);
}

@compute @workgroup_size(64)
fn gate_mask(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let i = flat(id, groups, 64u);
    if (i >= pixels()) {
        return;
    }
    if (mask_byte(i) == 0u) {
        pix[i] = 0u;
    }
}

// `args.x` masks of `args.y` words each, padded to words.
@compute @workgroup_size(64)
fn merge_masks(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let i = flat(id, groups, 64u);
    if (i * 4u >= params.size.w) {
        return;
    }
    var merged = 0u;
    for (var k = 0u; k < params.args.x; k++) {
        merged |= mask_plane[k * params.args.y + i];
    }
    dst[i] = merged;
}

// ---------------------------------------------------------------- folds

fn cell_columns() -> u32 {
    return (width() + CELL_SIDE - 1u) / CELL_SIDE;
}

fn cell_rows() -> u32 {
    return (height() + CELL_SIDE - 1u) / CELL_SIDE;
}

// Pixels x0, y0, x1, y1 of cell `cell`.
fn cell_rect(cell: u32) -> vec4<u32> {
    let columns = cell_columns();
    let cx = cell % columns;
    let cy = cell / columns;
    let x0 = cx * CELL_SIDE;
    let y0 = cy * CELL_SIDE;
    return vec4<u32>(x0, y0, min(x0 + CELL_SIDE, width()), min(y0 + CELL_SIDE, height()));
}

var<private> hist4: array<u32, 1024>;
var<private> local_bins: array<u32, 256>;

@compute @workgroup_size(1)
fn cell_histogram(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let cell = flat(id, groups, 1u);
    if (cell >= cell_columns() * cell_rows()) {
        return;
    }
    for (var k = 0u; k < 1024u; k++) {
        hist4[k] = 0u;
    }
    let rect = cell_rect(cell);
    for (var y = rect.y; y < rect.w; y++) {
        for (var x = rect.x; x < rect.z; x++) {
            let p = pix[y * width() + x];
            for (var c = 0u; c < 4u; c++) {
                let v = (p >> (c * 8u)) & 255u;
                hist4[c * 256u + v] += 1u;
            }
        }
    }
    // Two 16-bit counts a word (a cell holds at most 4096 samples).
    for (var k = 0u; k < 512u; k++) {
        cells[cell * 512u + k] = hist4[k * 2u] | (hist4[k * 2u + 1u] << 16u);
    }
}

fn saturating_add(a: u32, b: u32) -> u32 {
    let s = a + b;
    if (s < a) {
        return 0xffffffffu;
    }
    return s;
}

// dst[i]: the merged count of bin `i` (channel * 256 + value).
@compute @workgroup_size(64)
fn histogram_merge(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let i = flat(id, groups, 64u);
    if (i >= 1024u) {
        return;
    }
    var sum = 0u;
    let total = cell_columns() * cell_rows();
    for (var cell = 0u; cell < total; cell++) {
        sum = saturating_add(sum, (cells[cell * 512u + i / 2u] >> ((i & 1u) * 16u)) & 0xffffu);
    }
    dst[i] = sum;
}

// `args.x` is the bins per channel. One invocation per (strip, first-channel
// bin) counts the strip's matching pixels by their second-channel bin.
fn joint_bin(v: u32, bins: u32) -> u32 {
    if (bins == 256u) {
        return v;
    }
    return v * bins / 256u;
}

@compute @workgroup_size(1)
fn joint_strips(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let index = flat(id, groups, 1u);
    let bins = params.args.x;
    let strips = cell_rows();
    if (index >= strips * bins) {
        return;
    }
    let strip = index / bins;
    let first = index % bins;
    for (var k = 0u; k < bins; k++) {
        local_bins[k] = 0u;
    }
    let y0 = strip * CELL_SIDE;
    let y1 = min(y0 + CELL_SIDE, height());
    for (var y = y0; y < y1; y++) {
        for (var x = 0u; x < width(); x++) {
            let p = pix[y * width() + x];
            if (joint_bin(p & 255u, bins) == first) {
                let second = joint_bin((p >> 8u) & 255u, bins);
                local_bins[second] += 1u;
            }
        }
    }
    let base = strip * bins * bins + first * bins;
    for (var k = 0u; k < bins; k++) {
        cells[base + k] = local_bins[k];
    }
}

@compute @workgroup_size(64)
fn joint_merge(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let i = flat(id, groups, 64u);
    let bins = params.args.x;
    if (i >= bins * bins) {
        return;
    }
    var sum = 0u;
    let strips = cell_rows();
    for (var strip = 0u; strip < strips; strip++) {
        sum = saturating_add(sum, cells[strip * bins * bins + i]);
    }
    dst[i] = sum;
}

// One record per cell: count, four channel sums, four channel squared sums,
// the channel minima and maxima as bytes of a word each. `args.x` = 1 skips
// pixels whose mask byte is 0.
@compute @workgroup_size(1)
fn stats_cells(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let cell = flat(id, groups, 1u);
    if (cell >= cell_columns() * cell_rows()) {
        return;
    }
    let masked = params.args.x == 1u;
    var count = 0u;
    var sum = array<u32, 4>(0u, 0u, 0u, 0u);
    var square = array<u32, 4>(0u, 0u, 0u, 0u);
    var low = array<u32, 4>(255u, 255u, 255u, 255u);
    var high = array<u32, 4>(0u, 0u, 0u, 0u);
    let rect = cell_rect(cell);
    for (var y = rect.y; y < rect.w; y++) {
        for (var x = rect.x; x < rect.z; x++) {
            let i = y * width() + x;
            if (masked && mask_byte(i) == 0u) {
                continue;
            }
            let p = pix[i];
            count += 1u;
            for (var c = 0u; c < 4u; c++) {
                let v = (p >> (c * 8u)) & 255u;
                sum[c] += v;
                square[c] += v * v;
                low[c] = min(low[c], v);
                high[c] = max(high[c], v);
            }
        }
    }
    let base = cell * STATS_WORDS;
    cells[base] = count;
    for (var c = 0u; c < 4u; c++) {
        cells[base + 1u + c] = sum[c];
        cells[base + 5u + c] = square[c];
    }
    cells[base + 9u] = low[0] | (low[1] << 8u) | (low[2] << 16u) | (low[3] << 24u);
    cells[base + 10u] = high[0] | (high[1] << 8u) | (high[2] << 16u) | (high[3] << 24u);
}

// One record per 64 samples of `pix` weighted by the `mask_plane` words:
// count, then for three channels the u64 sum and squared sum, then the
// minima and maxima bytes (see `WEIGHTED_WORDS` on the host).
@compute @workgroup_size(1)
fn stats_weighted(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let cell = flat(id, groups, 1u);
    let samples = pixels();
    if (cell * 64u >= samples) {
        return;
    }
    var count = vec2<u32>(0u, 0u);
    var sum = array<vec2<u32>, 3>(vec2<u32>(0u), vec2<u32>(0u), vec2<u32>(0u));
    var square = array<vec2<u32>, 3>(vec2<u32>(0u), vec2<u32>(0u), vec2<u32>(0u));
    var low = 0xffffffu;
    var high = 0u;
    let end = min(cell * 64u + 64u, samples);
    for (var i = cell * 64u; i < end; i++) {
        let weight = mask_plane[i];
        if (weight == 0u) {
            continue;
        }
        let p = pix[i];
        count = u64_add(count, vec2<u32>(weight, 0u));
        for (var c = 0u; c < 3u; c++) {
            let v = (p >> (c * 8u)) & 255u;
            sum[c] = u64_add(sum[c], mul_wide(v, weight));
            square[c] = u64_add(square[c], mul_wide(v * v, weight));
            let shift = c * 8u;
            if (v < ((low >> shift) & 255u)) {
                low = (low & ~(255u << shift)) | (v << shift);
            }
            if (v > ((high >> shift) & 255u)) {
                high = (high & ~(255u << shift)) | (v << shift);
            }
        }
    }
    let base = cell * WEIGHTED_WORDS;
    cells[base] = count.x;
    cells[base + 1u] = count.y;
    for (var c = 0u; c < 3u; c++) {
        cells[base + 2u + c * 2u] = sum[c].x;
        cells[base + 3u + c * 2u] = sum[c].y;
        cells[base + 8u + c * 2u] = square[c].x;
        cells[base + 9u + c * 2u] = square[c].y;
    }
    cells[base + 14u] = low;
    cells[base + 15u] = high;
}
