// filter.pyramid on the GPU: the level builder of `ImagePyramid`. Every level
// lives in the `luma` buffer at its own word offset; `args` holds the source
// level's word offset, the output level's word offset and the source level's
// width and height.

// The 2x2 reduction at (x, y) of the output level from the source level,
// reading outside it through the border.
fn reduced(x: u32, y: u32) -> u32 {
    let sx = i32(x * 2u);
    let sy = i32(y * 2u);
    let w = i32(params.args.z);
    let h = i32(params.args.w);
    let base = params.args.x;
    let sum = border_luma(base, sx, sy, w, h) + border_luma(base, sx + 1, sy, w, h)
        + border_luma(base, sx, sy + 1, w, h) + border_luma(base, sx + 1, sy + 1, w, h);
    return min((sum + 2u) / 4u, 255u);
}

@compute @workgroup_size(64)
fn reduce_level(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            out |= reduced(i % params.size.x, i / params.size.x) << (k * 8u);
        }
    }
    luma[params.args.y + word] = out;
}
