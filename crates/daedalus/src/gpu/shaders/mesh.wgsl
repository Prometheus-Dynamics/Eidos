// `reconstruction.marching_cubes` (eidos_reconstruction::MeshExtractor):
// the CPU's block-by-block extraction, one workgroup per block, keeping
// each block's mesh between calls as the CPU does (only the blocks the
// shared `ExtractionSync` plan lists are rebuilt).
//
// link: each block's 27 neighbours from the block hash. classify (listed
// blocks): the block's padded neighbourhood (local -1..=9, unobserved
// voxels marked) into workgroup memory, the edges that carry a vertex (a
// sign change between two observed voxels on a cube with all corners
// observed; the block owns the edges of its lower voxels) as 1536 slot bits
// `axis * 512 + x + 8 y + 64 z`, the rank before each 32-bit word, and the
// block's vertex and triangle counts. build (listed blocks): the block's
// vertices in slot order and its triangles in cube order (z, y, x) into its
// place in the block caches, each triangle corner as the CPU caches it
// (owner offset bits << 11 | edge slot). scan: the blocks' bases. assemble
// (every block): the cached vertices to the block's base and the corners
// resolved to the vertex of their owner block, so the flat mesh is the
// CPU's, block after block.
//
// Slots (binding = slot + 1): 0 voxel words (two a voxel, block after
// block), 1 the block hash (x, y, z, block; block -1 empty), 2 per block 27
// neighbours and its coordinates (30 words), 3 the case table (per case its
// length and 36 edge bytes in 9 words, then per edge its lower corner |
// axis << 8), 4 per block 48 mask words then 48 ranks, 5 per block its
// vertex and triangle counts, 6 the totals then per block its vertex and
// triangle bases, 7 the listed blocks, 8 per block its vertex and triangle
// offsets in the caches, 9 the cached vertices (position and grey, then
// normal), 10 the cached triangle corners, 11 the vertices, 12 the
// triangles.

const PAD: u32 = 11u;
const PAD_AREA: u32 = 121u;
const PAD_VOXELS: u32 = 1331u;
const UNOBSERVED: f32 = 8.0;
const NO_BLOCK: u32 = 0xffffffffu;
const BLOCK_WORDS: u32 = 30u;
const MASK_WORDS: u32 = 96u;
const EDGE_TABLE: u32 = 2560u;
const BIG: f32 = 3.0e38;

struct Params {
    // blocks, the lowest observed weight code (at least 1), has grey, hash mask
    size: vec4<u32>,
    // voxel size, tsdf scale, grey scale, 0 (`exact_zero`)
    scale: vec4<f32>,
    // listed blocks, 0, 0, 0
    extra: vec4<u32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> words: array<u32>;
@group(0) @binding(2) var<storage, read> hash: array<vec4<i32>>;
@group(0) @binding(3) var<storage, read_write> blocks: array<u32>;
@group(0) @binding(4) var<storage, read> table: array<u32>;
@group(0) @binding(5) var<storage, read_write> masks: array<u32>;
@group(0) @binding(6) var<storage, read_write> counts: array<u32>;
@group(0) @binding(7) var<storage, read_write> bases: array<u32>;
@group(0) @binding(8) var<storage, read> list: array<u32>;
@group(0) @binding(9) var<storage, read> arena: array<u32>;
@group(0) @binding(10) var<storage, read_write> cache_vertices: array<vec4<f32>>;
@group(0) @binding(11) var<storage, read_write> cache_corners: array<u32>;
@group(0) @binding(12) var<storage, read_write> vertices: array<vec4<f32>>;
@group(0) @binding(13) var<storage, read_write> triangles: array<u32>;

var<workgroup> pad_tsdf: array<f32, 1331>;
var<workgroup> pad_grey: array<f32, 1331>;
var<workgroup> edge_bits: array<atomic<u32>, 48>;
var<workgroup> partial: array<vec2<u32>, 256>;

fn hash_slot(c: vec3<i32>) -> u32 {
    let h = (u32(c.x) * 73856093u) ^ (u32(c.y) * 19349663u) ^ (u32(c.z) * 83492791u);
    return h & params.size.w;
}

// The block at block coordinates `c`, or NO_BLOCK.
fn block_at(c: vec3<i32>) -> u32 {
    var slot = hash_slot(c);
    for (var probe = 0u; probe <= params.size.w; probe = probe + 1u) {
        let e = hash[slot];
        if (e.w < 0) {
            return NO_BLOCK;
        }
        if (all(e.xyz == c)) {
            return u32(e.w);
        }
        slot = (slot + 1u) & params.size.w;
    }
    return NO_BLOCK;
}

fn coords_of(b: u32) -> vec3<i32> {
    let at = b * BLOCK_WORDS + 27u;
    return vec3<i32>(bitcast<i32>(blocks[at]), bitcast<i32>(blocks[at + 1u]), bitcast<i32>(blocks[at + 2u]));
}

fn block_of(wid: vec3<u32>, groups: vec3<u32>) -> u32 {
    return wid.x + wid.y * groups.x;
}

// The listed block of workgroup `wid`, or NO_BLOCK past the list.
fn listed_of(wid: vec3<u32>, groups: vec3<u32>) -> u32 {
    let i = block_of(wid, groups);
    if (i >= params.extra.x) {
        return NO_BLOCK;
    }
    return list[i];
}

@compute @workgroup_size(64)
fn link(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = id.x + id.y * groups.x * 64u;
    if (i >= params.size.x * 27u) {
        return;
    }
    let b = i / 27u;
    let s = i % 27u;
    let offset = vec3<i32>(i32(s % 3u) - 1, i32((s / 3u) % 3u) - 1, i32(s / 9u) - 1);
    blocks[b * BLOCK_WORDS + s] = block_at(coords_of(b) + offset);
}

// A padded coordinate's neighbour offset (-1, 0 or 1) and its coordinate
// within that block.
fn split(p: u32) -> vec2<i32> {
    if (p == 0u) {
        return vec2<i32>(-1, 7);
    }
    if (p <= 8u) {
        return vec2<i32>(0, i32(p) - 1);
    }
    return vec2<i32>(1, i32(p) - 9);
}

// Fills the padded neighbourhood of block `b` (a barrier after).
fn load_pad(b: u32, lid: u32) {
    for (var i = lid; i < PAD_VOXELS; i = i + 256u) {
        let sx = split(i % PAD);
        let sy = split((i / PAD) % PAD);
        let sz = split(i / PAD_AREA);
        let slot = u32((sx.x + 1) + 3 * (sy.x + 1) + 9 * (sz.x + 1));
        let n = blocks[b * BLOCK_WORDS + slot];
        var v = UNOBSERVED;
        var g = 0.0;
        if (n != NO_BLOCK) {
            let at = n * 512u + u32(sx.y + 8 * sy.y + 64 * sz.y);
            let w0 = words[2u * at];
            if ((w0 >> 16u) >= params.size.y) {
                v = exact_div(f32(i32(w0 << 16u) >> 16u), params.scale.y);
            }
            if (params.size.z != 0u) {
                g = exact_div(f32(words[2u * at + 1u] & 0xffffu), params.scale.z);
            }
        }
        pad_tsdf[i] = v;
        pad_grey[i] = g;
    }
    workgroupBarrier();
}

fn seen(p: u32) -> bool {
    return pad_tsdf[p] < 4.0;
}

fn step_of(axis: u32) -> u32 {
    if (axis == 0u) {
        return 1u;
    }
    if (axis == 1u) {
        return PAD;
    }
    return PAD_AREA;
}

// The padded index of block-local voxel (x, y, z), each in 0..8.
fn pad_index(x: u32, y: u32, z: u32) -> u32 {
    return (x + 1u) + PAD * (y + 1u) + PAD_AREA * (z + 1u);
}

// Whether all eight corners of the cube at padded origin `o` are observed.
fn cube_seen(o: u32) -> bool {
    return seen(o) && seen(o + 1u) && seen(o + PAD) && seen(o + PAD + 1u)
        && seen(o + PAD_AREA) && seen(o + PAD_AREA + 1u)
        && seen(o + PAD_AREA + PAD) && seen(o + PAD_AREA + PAD + 1u);
}

// Whether the edge of slot `s` carries a vertex.
fn edge_used(s: u32) -> bool {
    let axis = s / 512u;
    let v = s % 512u;
    let p0 = pad_index(v & 7u, (v >> 3u) & 7u, v >> 6u);
    let p1 = p0 + step_of(axis);
    if (!(seen(p0) && seen(p1)) || ((pad_tsdf[p0] < 0.0) == (pad_tsdf[p1] < 0.0))) {
        return false;
    }
    let sb = step_of((axis + 1u) % 3u);
    let sc = step_of((axis + 2u) % 3u);
    return cube_seen(p0) || cube_seen(p0 - sb) || cube_seen(p0 - sc) || cube_seen(p0 - sb - sc);
}

// The case of the owned cube `c` (x + 8 y + 64 z), or 0 when a corner is
// unobserved.
fn cube_case(c: u32) -> u32 {
    let o = pad_index(c & 7u, (c >> 3u) & 7u, c >> 6u);
    if (!cube_seen(o)) {
        return 0u;
    }
    let offsets = array<u32, 8>(0u, 1u, PAD, PAD + 1u, PAD_AREA, PAD_AREA + 1u, PAD_AREA + PAD, PAD_AREA + PAD + 1u);
    var case_bits = 0u;
    for (var k = 0u; k < 8u; k = k + 1u) {
        if (pad_tsdf[o + offsets[k]] < 0.0) {
            case_bits = case_bits | (1u << k);
        }
    }
    return case_bits;
}

fn case_triangles(case_bits: u32) -> u32 {
    return table[case_bits * 10u] / 3u;
}

fn case_edge(case_bits: u32, j: u32) -> u32 {
    return (table[case_bits * 10u + 1u + j / 4u] >> (8u * (j % 4u))) & 0xffu;
}

// Inclusive prefix sums of `partial` over the workgroup (every invocation
// calls it, after writing its own entry).
fn scan_partial(lid: u32) {
    workgroupBarrier();
    for (var d = 1u; d < 256u; d = d << 1u) {
        var add = vec2<u32>(0u);
        if (lid >= d) {
            add = partial[lid - d];
        }
        workgroupBarrier();
        partial[lid] = partial[lid] + add;
        workgroupBarrier();
    }
}

@compute @workgroup_size(256)
fn classify(
    @builtin(workgroup_id) wid: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
    @builtin(local_invocation_index) lid: u32,
) {
    let b = listed_of(wid, groups);
    if (b == NO_BLOCK) {
        return;
    }
    if (lid < 48u) {
        atomicStore(&edge_bits[lid], 0u);
    }
    load_pad(b, lid);
    for (var k = 0u; k < 6u; k = k + 1u) {
        let s = k * 256u + lid;
        if (edge_used(s)) {
            atomicOr(&edge_bits[s >> 5u], 1u << (s & 31u));
        }
    }
    let tris = case_triangles(cube_case(2u * lid)) + case_triangles(cube_case(2u * lid + 1u));
    partial[lid] = vec2<u32>(tris, 0u);
    scan_partial(lid);
    if (lid == 0u) {
        var rank = 0u;
        for (var w = 0u; w < 48u; w = w + 1u) {
            let m = atomicLoad(&edge_bits[w]);
            masks[b * MASK_WORDS + w] = m;
            masks[b * MASK_WORDS + 48u + w] = rank;
            rank = rank + countOneBits(m);
        }
        counts[2u * b] = rank;
        counts[2u * b + 1u] = partial[255].x;
    }
}

@compute @workgroup_size(256)
fn scan(@builtin(local_invocation_index) lid: u32) {
    let n = params.size.x;
    let chunk = (n + 255u) / 256u;
    let start = min(lid * chunk, n);
    let end = min(start + chunk, n);
    var sum = vec2<u32>(0u);
    for (var i = start; i < end; i = i + 1u) {
        sum = sum + vec2<u32>(counts[2u * i], counts[2u * i + 1u]);
    }
    partial[lid] = sum;
    scan_partial(lid);
    var base = partial[lid] - sum;
    for (var i = start; i < end; i = i + 1u) {
        let n = vec2<u32>(counts[2u * i], counts[2u * i + 1u]);
        bases[2u + 2u * i] = base.x;
        bases[3u + 2u * i] = base.y;
        base = base + n;
    }
    if (lid == 255u) {
        bases[0] = partial[255].x;
        bases[1] = partial[255].y;
    }
}

// The TSDF's gradient at padded voxel `p` by central differences (one sided
// where a neighbour is unobserved).
fn gradient(p: u32) -> vec3<f32> {
    var centre = 0.0;
    if (seen(p)) {
        centre = pad_tsdf[p];
    }
    var g = vec3<f32>(0.0);
    for (var axis = 0u; axis < 3u; axis = axis + 1u) {
        let step = step_of(axis);
        let plus_seen = seen(p + step);
        let minus_seen = seen(p - step);
        let plus = pad_tsdf[p + step];
        let minus = pad_tsdf[p - step];
        if (plus_seen && minus_seen) {
            g[axis] = 0.5 * (plus - minus);
        } else if (plus_seen) {
            g[axis] = plus - centre;
        } else if (minus_seen) {
            g[axis] = centre - minus;
        }
    }
    return g;
}

// `v` rounded half away from zero (v >= 0), clamped to a byte.
fn grey_byte(v: f32) -> f32 {
    let f = floor(v);
    var r = f;
    if (v - f >= 0.5) {
        r = f + 1.0;
    }
    return clamp(r, 0.0, 255.0);
}

// The rank of the vertex on edge slot `s` among block `b`'s vertices.
fn vertex_rank(b: u32, s: u32) -> u32 {
    let word = s >> 5u;
    let below = masks[b * MASK_WORDS + word] & ((1u << (s & 31u)) - 1u);
    return masks[b * MASK_WORDS + 48u + word] + countOneBits(below);
}

@compute @workgroup_size(256)
fn build(
    @builtin(workgroup_id) wid: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
    @builtin(local_invocation_index) lid: u32,
) {
    exact_zero = params.scale.w;
    let b = listed_of(wid, groups);
    if (b == NO_BLOCK) {
        return;
    }
    load_pad(b, lid);
    let voxel = params.scale.x;
    let origin = coords_of(b) * 8;
    let vertex_at = arena[2u * b];
    for (var k = 0u; k < 6u; k = k + 1u) {
        let s = k * 256u + lid;
        let word = masks[b * MASK_WORDS + (s >> 5u)];
        if (((word >> (s & 31u)) & 1u) == 0u) {
            continue;
        }
        let axis = s / 512u;
        let v = s % 512u;
        let at = vec3<u32>(v & 7u, (v >> 3u) & 7u, v >> 6u);
        let p0 = pad_index(at.x, at.y, at.z);
        let p1 = p0 + step_of(axis);
        let v0 = pad_tsdf[p0];
        let v1 = pad_tsdf[p1];
        var t = 0.5;
        if (v0 != v1) {
            t = clamp(exact_div(v0, v0 - v1), 0.0, 1.0);
        }
        let lower = vec3<f32>(origin + vec3<i32>(at)) + vec3<f32>(0.5);
        var position = vec3<f32>(exact_mul(lower.x, voxel), exact_mul(lower.y, voxel), exact_mul(lower.z, voxel));
        position[axis] = position[axis] + exact_mul(t, voxel);
        let ga = gradient(p0);
        let gb = gradient(p1);
        let d = gb - ga;
        let g = vec3<f32>(ga.x + exact_mul(d.x, t), ga.y + exact_mul(d.y, t), ga.z + exact_mul(d.z, t));
        let norm = exact_sqrt(exact_mul(g.x, g.x) + exact_mul(g.y, g.y) + exact_mul(g.z, g.z));
        var normal = vec3<f32>(0.0);
        if (norm > 0.0 && norm < BIG) {
            normal = vec3<f32>(exact_div(g.x, norm), exact_div(g.y, norm), exact_div(g.z, norm));
        }
        var grey = 0.0;
        if (params.size.z != 0u) {
            let ia = pad_grey[p0];
            let ib = pad_grey[p1];
            grey = grey_byte(ia + exact_mul(ib - ia, t));
        }
        let id = vertex_at + vertex_rank(b, s);
        cache_vertices[2u * id] = vec4<f32>(position, grey);
        cache_vertices[2u * id + 1u] = vec4<f32>(normal, 0.0);
    }
    // The triangles, cube after cube (two cubes an invocation).
    let case0 = cube_case(2u * lid);
    let case1 = cube_case(2u * lid + 1u);
    let n0 = case_triangles(case0);
    let n1 = case_triangles(case1);
    partial[lid] = vec2<u32>(n0 + n1, 0u);
    scan_partial(lid);
    var tri = arena[2u * b + 1u] + partial[lid].x - n0 - n1;
    for (var side = 0u; side < 2u; side = side + 1u) {
        let c = 2u * lid + side;
        var case_bits = case0;
        var count = n0;
        if (side == 1u) {
            case_bits = case1;
            count = n1;
        }
        let at = vec3<u32>(c & 7u, (c >> 3u) & 7u, c >> 6u);
        for (var j = 0u; j < 3u * count; j = j + 1u) {
            let edge = case_edge(case_bits, j);
            let info = table[EDGE_TABLE + edge];
            let corner = info & 0xffu;
            let axis = info >> 8u;
            let cell = at + vec3<u32>(corner & 1u, (corner >> 1u) & 1u, corner >> 2u);
            let over = cell >> vec3<u32>(3u);
            let owned = cell & vec3<u32>(7u);
            let code = over.x | (over.y << 1u) | (over.z << 2u);
            let s = axis * 512u + owned.x + 8u * owned.y + 64u * owned.z;
            cache_corners[3u * tri + j] = (code << 11u) | s;
        }
        tri = tri + count;
    }
}

// The base of block `b` (vertices, triangles) and its counts.
fn block_span(b: u32) -> vec4<u32> {
    let base = vec2<u32>(bases[2u + 2u * b], bases[3u + 2u * b]);
    var next = vec2<u32>(bases[0], bases[1]);
    if (b + 1u < params.size.x) {
        next = vec2<u32>(bases[4u + 2u * b], bases[5u + 2u * b]);
    }
    return vec4<u32>(base, next - base);
}

@compute @workgroup_size(256)
fn assemble(
    @builtin(workgroup_id) wid: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
    @builtin(local_invocation_index) lid: u32,
) {
    let b = block_of(wid, groups);
    if (b >= params.size.x) {
        return;
    }
    let span = block_span(b);
    let source = vec2<u32>(arena[2u * b], arena[2u * b + 1u]);
    for (var i = lid; i < span.z; i = i + 256u) {
        vertices[2u * (span.x + i)] = cache_vertices[2u * (source.x + i)];
        vertices[2u * (span.x + i) + 1u] = cache_vertices[2u * (source.x + i) + 1u];
    }
    for (var j = lid; j < 3u * span.w; j = j + 256u) {
        let corner = cache_corners[3u * source.y + j];
        let code = corner >> 11u;
        let s = corner & 2047u;
        let slot = ((code & 1u) + 1u) + 3u * (((code >> 1u) & 1u) + 1u) + 9u * ((code >> 2u) + 1u);
        var owner = blocks[b * BLOCK_WORDS + slot];
        if (owner == NO_BLOCK) {
            owner = b;
        }
        triangles[3u * span.y + j] = bases[2u + 2u * owner] + vertex_rank(owner, s);
    }
}
