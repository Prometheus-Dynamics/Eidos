// Volume reads for the mesher, from one atlas page (rgba16uint, a block a
// 64x8 tile, 64 tiles to a row), as words (tsdf | weight << 16, grey |
// grey weight << 16) packed side by side for one readback: whole blocks
// (`blocks`, 1024 words each) or blocks' seam voxels (`seams`, two words
// each). The list segment: the entry count, the first output word, two
// unused words, then the entries (a page slot; or a page slot, a seam reach
// and the first output word).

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

// Along an axis, the local coordinates of a block at offset `o` (0, 1, 2
// for -1, 0, 1) from the block that reads it: one layer below, two above.
fn layer(o: u32) -> u32 {
    if (o == 0u) {
        return 0x80u;
    }
    if (o == 1u) {
        return 0xFFu;
    }
    return 0x03u;
}

// Row `r` (`y + 8 z`) of the voxels a seam reach reads: bit `x` set where
// voxel `x + 8 r` is read (`MeshReads::seam_rows`).
fn seam_row(reach: u32, r: u32) -> u32 {
    var row = 0u;
    var bits = reach;
    let y = r & 7u;
    let z = r >> 3u;
    loop {
        if (bits == 0u) {
            break;
        }
        let slot = firstTrailingBit(bits);
        bits &= bits - 1u;
        if (((layer((slot / 3u) % 3u) >> y) & 1u) == 1u && ((layer(slot / 9u) >> z) & 1u) == 1u) {
            row |= layer(slot % 3u);
        }
    }
    return row;
}

// The seam voxels of a block (entry: page slot, reach, first output word),
// ascending, two words each: an invocation a row, its voxels after the
// rows before it.
@compute @workgroup_size(64)
fn seams(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) lid: u32,
         @builtin(num_workgroups) groups: vec3<u32>) {
    let i = wg.x + wg.y * groups.x;
    if (i >= list[0]) {
        return;
    }
    let slot = list[4u + 3u * i];
    let reach = list[5u + 3u * i];
    let base = list[6u + 3u * i];
    var k = 0u;
    for (var q = 0u; q < lid; q++) {
        k += countOneBits(seam_row(reach, q));
    }
    var row = seam_row(reach, lid);
    loop {
        if (row == 0u) {
            break;
        }
        let x = firstTrailingBit(row);
        row &= row - 1u;
        let v = x + 8u * lid;
        let to = base + 2u * k;
        let t = texel(slot, v);
        out[to] = t.x | (t.y << 16u);
        out[to + 1u] = t.z | (t.w << 16u);
        k++;
    }
}
