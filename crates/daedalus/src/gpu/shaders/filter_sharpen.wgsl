// Unsharp mask and high-boost sharpening on the GPU: the CPU's Gaussian
// (filter_blur.wgsl's `blur_horizontal` and `blur_vertical`) and its blend
// table over (original, blurred).
//
// Slots beyond filter_blur.wgsl's: 7 the output bytes, 8 the 65536-entry
// blend table (four entries a word, indexed by `original << 8 | blurred`).
//
// Past radius 6 the blur is filter_blur.wgsl's exact `gauss_horizontal` and
// `gauss_vertical`, as the CPU's sharpening takes the Gaussian's exact route.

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

