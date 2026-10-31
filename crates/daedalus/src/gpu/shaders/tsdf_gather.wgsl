// Volume reads for the mesher, from one storage buffer page, packed side by
// side for one readback: whole blocks (`blocks`, 1024 words each) or single
// voxels (`voxels`, two words each). The list segment: the entry count, the
// first output word, two unused words, then the entries (page slots, or
// `slot << 9 | voxel`).

@group(0) @binding(0) var<storage, read> list: array<u32>;
@group(0) @binding(1) var<storage, read> volume: array<u32>;
@group(0) @binding(2) var<storage, read_write> out: array<u32>;

@compute @workgroup_size(256)
fn blocks(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) lid: u32,
          @builtin(num_workgroups) groups: vec3<u32>) {
    let i = wg.x + wg.y * groups.x;
    if (i >= list[0]) {
        return;
    }
    let src = list[4u + i] * 1024u;
    let to = list[1] + i * 1024u;
    for (var k = lid; k < 1024u; k += 256u) {
        out[to + k] = volume[src + k];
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
    let src = 2u * ((e >> 9u) * 512u + (e & 511u));
    let to = list[1] + 2u * i;
    out[to] = volume[src];
    out[to + 1u] = volume[src + 1u];
}
