// Unsharp mask and high-boost sharpening on the GPU: the CPU's Gaussian
// (filter_blur.wgsl's `blur_horizontal` and `blur_vertical`) and its blend
// table over (original, blurred).
//
// Slots beyond filter_blur.wgsl's: 7 the output bytes, 8 the 65536-entry
// blend table (four entries a word, indexed by `original << 8 | blurred`).
//
// When a sum can pass u32 (255 * area past u32, radius 7 and up), the wide
// passes replace `blur_horizontal` and `blur_vertical`: the horizontal sums
// are u64 (two words a pixel), the vertical sum u128, divided exactly. The
// weights buffer then holds, after the taps, the constant border row's sum
// (u64), the area (u128) and half of it (u128).

@group(0) @binding(8) var<storage, read_write> sharpened: array<u32>;
@group(0) @binding(9) var<storage, read> blend: array<u32>;

@compute @workgroup_size(64)
fn sharpen_blend(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        if (word * 4u + k < n) {
            let index = (byte_of(luma[word], k) << 8u) | byte_of(dst[word], k);
            out |= byte_of(blend[index >> 2u], index & 3u) << (k * 8u);
        }
    }
    sharpened[word] = out;
}

fn wide_tail() -> u32 {
    return 2u * params.args.x + 1u;
}

fn weights_u64(at: u32) -> vec2<u32> {
    return vec2<u32>(weights[at], weights[at + 1u]);
}

fn weights_u128(at: u32) -> vec4<u32> {
    return vec4<u32>(weights[at], weights[at + 1u], weights[at + 2u], weights[at + 3u]);
}

@compute @workgroup_size(64)
fn sharpen_horizontal_wide(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat(id, groups);
    if (i >= pixels()) {
        return;
    }
    let w = i32(params.size.x);
    let h = i32(params.size.y);
    let x = i32(i) % w;
    let y = i32(i) / w;
    let r = i32(params.args.x);
    var sum = vec2<u32>(0u, 0u);
    for (var dx = -r; dx <= r; dx++) {
        let value = border_luma(0u, x + dx, y, w, h);
        sum = u64_add(sum, mul_wide(value, weights[u32(dx + r)]));
    }
    sums[2u * i] = sum.x;
    sums[2u * i + 1u] = sum.y;
}

// `(sum + area / 2) / area`, at most 255: the quotient's nine bits by
// restoring division (the sum is at most 255 * area).
fn wide_quotient(sum: vec4<u32>) -> u32 {
    let area = weights_u128(wide_tail() + 2u);
    var rest = u128_add(sum, weights_u128(wide_tail() + 6u));
    var q = 0u;
    for (var bit = 8; bit >= 0; bit--) {
        let step = u128_shl(area, u32(bit));
        if (!u128_lt(rest, step)) {
            rest = u128_sub(rest, step);
            q |= 1u << u32(bit);
        }
    }
    return min(q, 255u);
}

fn sharpen_vertical_wide_pixel(x: u32, y: i32) -> u32 {
    let w = params.size.x;
    let h = i32(params.size.y);
    let r = i32(params.args.x);
    let fills = params.border.x == BORDER_CONSTANT || params.border.x == BORDER_TRANSPARENT;
    var sum = vec4<u32>(0u);
    for (var dy = -r; dy <= r; dy++) {
        let yy = y + dy;
        var row_sum: vec2<u32>;
        if ((yy < 0 || yy >= h) && fills) {
            row_sum = weights_u64(wide_tail());
        } else {
            let at = u32(border_coord(yy, h)) * w + x;
            row_sum = vec2<u32>(sums[2u * at], sums[2u * at + 1u]);
        }
        sum = u128_add(sum, u64_mul_full(row_sum, u64_of(weights[u32(dy + r)])));
    }
    return wide_quotient(sum);
}

@compute @workgroup_size(64)
fn sharpen_vertical_wide(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            out |= sharpen_vertical_wide_pixel(i % params.size.x, i32(i / params.size.x)) << (k * 8u);
        }
    }
    dst[word] = out;
}
