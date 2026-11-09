// Shared by the filter kernels (`filter_*.wgsl`): the uniform block, the luma
// decode of a frame's layout into tight packed bytes (`decode_luma`), and the
// CPU's border rule for a pixel read outside an image (`border_luma`).
//
// Slots (binding = slot + 1, binding 0 is the uniform): 0 the source bytes,
// 1 the decoded luma, tight, four pixels a word; an image other than the frame
// (a pyramid level, a blurred plane) lives at a word offset `base` of it.

struct Params {
    // width, height, words of `luma`, the op
    size: vec4<u32>,
    // bytes per pixel, then the red, green and blue offsets, or the luma
    // offset alone with green NONE
    source: vec4<u32>,
    // the border mode (BORDER_*), the constant value
    border: vec4<u32>,
    args: vec4<u32>,
    // direction, flag base, connectivity (propagate.wgsl)
    extra: vec4<u32>,
    // exact_zero (0.0), scale, offset, -
    fargs: vec4<f32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> src: array<u32>;
@group(0) @binding(2) var<storage, read_write> luma: array<u32>;

const NONE: u32 = 0xffffffffu;

const BORDER_CLAMP: u32 = 0u;
const BORDER_CONSTANT: u32 = 1u;
const BORDER_MIRROR: u32 = 2u;
const BORDER_REPEAT: u32 = 3u;
const BORDER_REFLECT101: u32 = 4u;
const BORDER_TRANSPARENT: u32 = 5u;

fn flat(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

fn pixels() -> u32 {
    return params.size.x * params.size.y;
}

fn byte_of(word: u32, k: u32) -> u32 {
    return (word >> (k * 8u)) & 255u;
}

fn src_byte(i: u32) -> u32 {
    return byte_of(src[i >> 2u], i & 3u);
}

// The luma of pixel `i` of the source frame: its luma byte, or the truncating
// Rec. 601 sum of a packed pixel.
fn source_luma(i: u32) -> u32 {
    let l = params.source;
    let base = i * l.x;
    if (l.z == NONE) {
        return src_byte(base + l.y);
    }
    return (77u * src_byte(base + l.y) + 150u * src_byte(base + l.z) + 29u * src_byte(base + l.w)) >> 8u;
}

// Decodes the frame's luma, tight, into `luma`.
@compute @workgroup_size(64)
fn decode_luma(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    var v = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            v |= source_luma(i) << (k * 8u);
        }
    }
    luma[word] = v;
}

fn rem_euclid(v: i32, period: i32) -> i32 {
    let m = v % period;
    return select(m, m + period, m < 0);
}

fn mirror_coord(v: i32, len: i32) -> i32 {
    if (len <= 1) {
        return 0;
    }
    let period = (len - 1) * 2;
    let w = rem_euclid(v, period);
    return select(period - w, w, w < len);
}

fn reflect101_coord(v: i32, len: i32) -> i32 {
    if (len <= 1) {
        return 0;
    }
    let period = len * 2;
    let w = rem_euclid(v, period);
    return select(period - w - 1, w, w < len);
}

// The coordinate a border mode maps `v` to on an axis of `len` pixels (the
// modes with a coordinate; Constant and Transparent have none).
fn border_coord(v: i32, len: i32) -> i32 {
    switch (params.border.x) {
        case BORDER_MIRROR: {
            return mirror_coord(v, len);
        }
        case BORDER_REPEAT: {
            return rem_euclid(v, len);
        }
        case BORDER_REFLECT101: {
            return reflect101_coord(v, len);
        }
        default: {
            return clamp(v, 0, len - 1);
        }
    }
}

fn luma_at(base: u32, x: u32, y: u32, w: u32) -> u32 {
    let i = y * w + x;
    return byte_of(luma[base + (i >> 2u)], i & 3u);
}

// `sample_luma` of the image at word offset `base`, `w` x `h`: the pixel, or
// the border's value for a coordinate outside it.
fn border_luma(base: u32, x: i32, y: i32, w: i32, h: i32) -> u32 {
    if (x >= 0 && y >= 0 && x < w && y < h) {
        return luma_at(base, u32(x), u32(y), u32(w));
    }
    switch (params.border.x) {
        case BORDER_CONSTANT: {
            return params.border.y;
        }
        case BORDER_TRANSPARENT: {
            return 0u;
        }
        default: {
            return luma_at(base, u32(border_coord(x, w)), u32(border_coord(y, h)), u32(w));
        }
    }
}
