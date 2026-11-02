// The GPU bitset (bitset.wgsl, prepended) exercised: cleared, set from
// points and row ranges, scanned per row, and its rows exported in
// eidos_scratch's byte layout (rows of (width + 7) / 8 bytes).
//
// Slots (binding = slot + 1): 0 the words, 1 the points (x, y), 2 the
// ranges (y, start, end, 0), 3 the scans (any, all, first a row), 4 the
// exported bytes (packed four a word).

struct Params {
    // width, height, words per row, bytes per row
    size: vec4<u32>,
    // points, ranges, 0, 0
    counts: vec4<u32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read_write> bits: array<atomic<u32>>;
@group(0) @binding(2) var<storage, read> points: array<vec2<u32>>;
@group(0) @binding(3) var<storage, read> ranges: array<vec4<u32>>;
@group(0) @binding(4) var<storage, read_write> scans: array<u32>;
@group(0) @binding(5) var<storage, read_write> exported: array<u32>;

fn bitset_shape() -> vec3<u32> {
    return params.size.xyz;
}

fn index_of(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

@compute @workgroup_size(64)
fn bitset_clear(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = index_of(id, groups);
    if (i < params.size.y * params.size.z) {
        atomicStore(&bits[i], 0u);
    }
}

@compute @workgroup_size(64)
fn bitset_mark(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = index_of(id, groups);
    if (i < params.counts.x) {
        bitset_set(points[i].x, points[i].y);
    }
}

@compute @workgroup_size(64)
fn bitset_ranges(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = index_of(id, groups);
    if (i < params.counts.y) {
        let r = ranges[i];
        bitset_set_range(r.x, r.y, r.z);
    }
}

@compute @workgroup_size(64)
fn bitset_scan(@builtin(workgroup_id) wid: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>, @builtin(local_invocation_index) lid: u32) {
    let y = wid.x + wid.y * groups.x;
    if (y >= params.size.y) {
        return;
    }
    let s = bitset_row_scan(y, lid, 64u);
    if (lid == 0u) {
        scans[3u * y] = s.x;
        scans[3u * y + 1u] = s.y;
        scans[3u * y + 2u] = s.z;
    }
}

@compute @workgroup_size(64)
fn bitset_export(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = index_of(id, groups);
    let row_bytes = params.size.w;
    let total = row_bytes * params.size.y;
    if (i * 4u >= total) {
        return;
    }
    var word = 0u;
    for (var k = 0u; k < 4u; k = k + 1u) {
        let g = i * 4u + k;
        if (g < total) {
            let y = g / row_bytes;
            let b = g % row_bytes;
            let v = (atomicLoad(&bits[y * params.size.z + b / 4u]) >> (8u * (b % 4u))) & 0xffu;
            word = word | (v << (8u * k));
        }
    }
    exported[i] = word;
}
