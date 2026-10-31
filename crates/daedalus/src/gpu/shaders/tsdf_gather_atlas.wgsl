// Volume reads for the mesher, from one atlas page (rgba16uint, a block a
// 64x8 tile, 64 tiles to a row), as words (tsdf | weight << 16, grey |
// grey weight << 16) packed side by side for one readback: whole blocks
// (`blocks`, 1024 words each) or single voxels (`voxels`, two words each).
// The list segment: the entry count, the first output word, two unused
// words, then the entries (page slots, or `slot << 9 | voxel`).

@group(0) @binding(0) var<storage, read> list: array<u32>;
@group(0) @binding(1) var atlas: texture_2d<u32>;
@group(0) @binding(2) var<storage, read_write> out: array<u32>;

fn texel(slot: u32, local: u32) -> vec4<u32> {
    let origin = vec2<u32>((slot % 64u) * 64u, (slot / 64u) * 8u);
    let ix = local & 7u;
    let iy = (local >> 3u) & 7u;
    let iz = local >> 6u;
    return textureLoad(atlas, vec2<i32>(origin + vec2<u32>(8u * iz + ix, iy)), 0);
}

@compute @workgroup_size(256)
fn blocks(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) lid: u32,
          @builtin(num_workgroups) groups: vec3<u32>) {
    let i = wg.x + wg.y * groups.x;
    if (i >= list[0]) {
        return;
    }
    let slot = list[4u + i];
    let to = list[1] + i * 1024u;
    for (var local = lid; local < 512u; local += 256u) {
        let t = texel(slot, local);
        out[to + 2u * local] = t.x | (t.y << 16u);
        out[to + 2u * local + 1u] = t.z | (t.w << 16u);
    }
}

@compute @workgroup_size(256)
fn voxels(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) lid: u32,
          @builtin(num_workgroups) groups: vec3<u32>) {
    let i = (wg.x + wg.y * groups.x) * 256u + lid;
    if (i >= list[0]) {
        return;
    }
    let e = list[4u + i];
    let t = texel(e >> 9u, e & 511u);
    let to = list[1] + 2u * i;
    out[to] = t.x | (t.y << 16u);
    out[to + 1u] = t.z | (t.w << 16u);
}
