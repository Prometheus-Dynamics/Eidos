// The matchers' image steps (eidos_depth::downsample_half and
// remap_bilinear) on byte images packed four pixels to a word. One
// invocation per output word, so no two write one word.
//
// Slots (binding = slot + 1): 0 source bytes, 1 output bytes, 2 the remap's
// source points.

struct Params {
    // source width, source height, output width, output height
    size: vec4<u32>,
    // border value, 0 (`exact_zero`), 0, 0
    extra: vec4<u32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> src: array<u32>;
@group(0) @binding(2) var<storage, read_write> dst: array<u32>;
@group(0) @binding(3) var<storage, read> points: array<vec2<f32>>;

fn byte_at(i: u32) -> u32 {
    return (src[i >> 2u] >> ((i & 3u) * 8u)) & 0xffu;
}

fn word_index(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

// Each output pixel the rounded mean of its 2x2 source block.
@compute @workgroup_size(64)
fn halve(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let k = word_index(id, groups);
    let sw = params.size.x;
    let ow = params.size.z;
    let len = ow * params.size.w;
    if (4u * k >= len) {
        return;
    }
    var word = 0u;
    for (var b = 0u; b < 4u; b = b + 1u) {
        let o = 4u * k + b;
        if (o >= len) {
            break;
        }
        let x = o % ow;
        let y = o / ow;
        let top = 2u * y * sw + 2u * x;
        let sum = byte_at(top) + byte_at(top + 1u) + byte_at(top + sw) + byte_at(top + sw + 1u);
        word = word | (((sum + 2u) >> 2u) << (8u * b));
    }
    dst[k] = word;
}

fn sample_bilinear(x: f32, y: f32) -> u32 {
    let w = params.size.x;
    let h = params.size.y;
    let x0 = min(u32(x), w - 1u);
    let y0 = min(u32(y), h - 1u);
    let x1 = min(x0 + 1u, w - 1u);
    let y1 = min(y0 + 1u, h - 1u);
    let fx = x - f32(x0);
    let fy = y - f32(y0);
    let a = f32(byte_at(y0 * w + x0));
    let b = f32(byte_at(y0 * w + x1));
    let c = f32(byte_at(y1 * w + x0));
    let d = f32(byte_at(y1 * w + x1));
    let top = a + exact_mul(b - a, fx);
    let bottom = c + exact_mul(d - c, fx);
    return min(u32(top + exact_mul(bottom - top, fy) + 0.5), 255u);
}

// Each output pixel the bilinear sample of its source point, or the border
// value outside the source.
@compute @workgroup_size(64)
fn remap(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let k = word_index(id, groups);
    exact_zero = bitcast<f32>(params.extra.y);
    let len = params.size.z * params.size.w;
    if (4u * k >= len) {
        return;
    }
    let max_x = f32(params.size.x - 1u);
    let max_y = f32(params.size.y - 1u);
    var word = 0u;
    for (var b = 0u; b < 4u; b = b + 1u) {
        let o = 4u * k + b;
        if (o >= len) {
            break;
        }
        let p = points[o];
        var value = params.extra.x;
        if (p.x >= 0.0 && p.y >= 0.0 && p.x <= max_x && p.y <= max_y) {
            value = sample_bilinear(p.x, p.y);
        }
        word = word | (value << (8u * b));
    }
    dst[k] = word;
}
