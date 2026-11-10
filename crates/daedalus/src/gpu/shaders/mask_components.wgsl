// `mask.components` (eidos_mask::ConnectedComponents) and the area cleanups
// built on it (RemoveSmallNoise, RemoveSmallHoles) on the GPU.
//
// 1. `classify` gives every pixel of the class its own index as label and
//    every other pixel NONE: the foreground (nonzero bytes), or for the hole
//    fill the background inside the foreground's bounding box
//    (`bounds_blocks`, `bounds_total`).
// 2. `propagate_tile` (each pixel the least label of its 4- or 8-connected
//    class neighbours, inside a 16x16 tile until nothing changes) and `jump`
//    (each label replaced by its label's label) repeat to a fixed point:
//    every component labelled by its raster-first pixel.
// 3. `scan_*` prefix-sums (run start, component root) over the pixels: the
//    run index of every run start in raster order, and the rank of every
//    root in raster order, which is the CPU's component order.
// 4. `emit_runs` writes each run (rank, y, first x, last x); `sort_*`
//    sorts the runs by (rank, run index) (bitonic, no atomics), `reduce_*`
//    sums each rank's segment by doubling, and `write_comps` writes each
//    component (label, area, min x, min y, max x, max y) from its segment
//    head: one writer per word.
// 5. Outputs: `label_image` (the final labels), `compact` (the components
//    a filter keeps, relabelled in order, after a scan of the keep flags),
//    `fill` (the cleanups' mask words).
//
// Slots (binding = slot + 1): 0 mask words, 1 and 2 labels (A, B; B holds
// the label image at the end), 3 tile flags, 4 the exclusive prefix (vec2),
// 5 block sums (vec2, then the total), 6 runs (vec4), 7 sort keys (vec2),
// 8 and 9 segment sums (vec4), 10 components (6 words each), 11 bounds
// (vec4 per block, then the total), 12 kept components (6 words each),
// 13 output mask words.

struct Params {
    // width, height, pixels, mode
    size: vec4<u32>,
    // connectivity (4 or 8), max area, runs, components
    args: vec4<u32>,
    // tile flag base, -, pixel blocks, -
    prop: vec4<u32>,
    // scan block count, scan length, scan source, -
    scan: vec4<u32>,
    // bitonic k, bitonic j (or the reduce distance), sorted length, reduce direction
    sort: vec4<u32>,
    // filter: min area, max area, min width, max width
    f0: vec4<u32>,
    // filter: min height, max height, min extent %, max extent %
    f1: vec4<u32>,
    // filter: min aspect x100, max aspect x100, present bits, -
    f2: vec4<u32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> src: array<u32>;
@group(0) @binding(2) var<storage, read_write> la: array<u32>;
@group(0) @binding(3) var<storage, read_write> lb: array<u32>;
@group(0) @binding(4) var<storage, read_write> level: array<u32>;
@group(0) @binding(5) var<storage, read_write> scanned: array<vec2<u32>>;
@group(0) @binding(6) var<storage, read_write> sums: array<vec2<u32>>;
@group(0) @binding(7) var<storage, read_write> runs: array<vec4<u32>>;
@group(0) @binding(8) var<storage, read_write> keys: array<vec2<u32>>;
@group(0) @binding(9) var<storage, read_write> va: array<vec4<u32>>;
@group(0) @binding(10) var<storage, read_write> vb: array<vec4<u32>>;
@group(0) @binding(11) var<storage, read_write> comps: array<u32>;
@group(0) @binding(12) var<storage, read_write> bounds: array<vec4<u32>>;
@group(0) @binding(13) var<storage, read_write> kept: array<u32>;
@group(0) @binding(14) var<storage, read_write> dst: array<u32>;

const NONE: u32 = 0xffffffffu;

const MODE_FOREGROUND: u32 = 0u;
const MODE_HOLES: u32 = 1u;
const MODE_NOISE: u32 = 2u;

const SOURCE_PIXELS: u32 = 0u;
const SOURCE_FILTER: u32 = 1u;

const COMP_WORDS: u32 = 6u;

fn width() -> u32 {
    return params.size.x;
}

fn height() -> u32 {
    return params.size.y;
}

fn pixels() -> u32 {
    return params.size.z;
}

fn mode() -> u32 {
    return params.size.w;
}

fn flat64(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

fn flat256(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 256u;
}

fn byte_at(p: u32) -> u32 {
    return (src[p >> 2u] >> ((p & 3u) * 8u)) & 0xffu;
}

// ---------------------------------------------------------------- bounds

var<workgroup> box_tmp: array<vec4<u32>, 256>;

fn box_combine(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    return vec4<u32>(min(a.x, b.x), min(a.y, b.y), max(a.z, b.z), max(a.w, b.w));
}

fn box_reduce(v: vec4<u32>, lane: u32) -> vec4<u32> {
    box_tmp[lane] = v;
    workgroupBarrier();
    for (var stride = 128u; stride > 0u; stride >>= 1u) {
        if (lane < stride) {
            box_tmp[lane] = box_combine(box_tmp[lane], box_tmp[lane + stride]);
        }
        workgroupBarrier();
    }
    return box_tmp[0];
}

const EMPTY_BOX: vec4<u32> = vec4<u32>(NONE, NONE, 0u, 0u);

// Per block of 256 pixels: the box (min x, min y, max x, max y) of its
// nonzero bytes.
@compute @workgroup_size(256)
fn bounds_blocks(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_index) lane: u32, @builtin(num_workgroups) groups: vec3<u32>) {
    let block = wid.x + wid.y * groups.x;
    let p = block * 256u + lane;
    var v = EMPTY_BOX;
    if (p < pixels() && byte_at(p) != 0u) {
        let x = p % width();
        let y = p / width();
        v = vec4<u32>(x, y, x, y);
    }
    let total = box_reduce(v, lane);
    if (lane == 0u && block < params.prop.z) {
        bounds[block] = total;
    }
}

// The box of every block, after them.
@compute @workgroup_size(256)
fn bounds_total(@builtin(local_invocation_index) lane: u32) {
    let blocks = params.prop.z;
    var v = EMPTY_BOX;
    for (var i = lane; i < blocks; i += 256u) {
        v = box_combine(v, bounds[i]);
    }
    let total = box_reduce(v, lane);
    if (lane == 0u) {
        bounds[blocks] = total;
    }
}

fn window() -> vec4<u32> {
    return bounds[params.prop.z];
}

// ---------------------------------------------------------------- labels

fn in_class(p: u32) -> bool {
    let on = byte_at(p) != 0u;
    if (mode() != MODE_HOLES) {
        return on;
    }
    let b = window();
    let x = p % width();
    let y = p / width();
    return !on && x >= b.x && y >= b.y && x <= b.z && y <= b.w;
}

@compute @workgroup_size(64)
fn classify(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = flat64(id, groups);
    if (p >= pixels()) {
        return;
    }
    la[p] = select(NONE, p, in_class(p));
}

const SIDE: u32 = 16u;
const HALO: u32 = 18u;

var<workgroup> tile_label: array<u32, 324>;
var<workgroup> tile_flags: array<u32, 256>;
var<workgroup> tile_again: u32;

fn reduce_tile_flags(me: u32) {
    for (var stride = 128u; stride > 0u; stride >>= 1u) {
        if (me < stride) {
            tile_flags[me] |= tile_flags[me + stride];
        }
        workgroupBarrier();
    }
}

// One pass over a 16x16 tile, labels A to B: each labelled pixel takes the
// least label of its labelled neighbours (NONE, the largest, marks the
// pixels outside the class), repeated inside the tile until nothing
// changes; the tile's flag says whether a pixel changed.
@compute @workgroup_size(16, 16)
fn propagate_tile(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_id) lid: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let w = width();
    let h = height();
    let tiles_x = (w + SIDE - 1u) / SIDE;
    let tiles = tiles_x * ((h + SIDE - 1u) / SIDE);
    let t = wid.x + wid.y * groups.x;
    let me = lid.y * SIDE + lid.x;
    let tx = (t % tiles_x) * SIDE;
    let ty = (t / tiles_x) * SIDE;
    for (var j = me; j < HALO * HALO; j += 256u) {
        let gx = i32(tx) + i32(j % HALO) - 1;
        let gy = i32(ty) + i32(j / HALO) - 1;
        var v = NONE;
        if (t < tiles && gx >= 0 && gy >= 0 && gx < i32(w) && gy < i32(h)) {
            v = la[u32(gy) * w + u32(gx)];
        }
        tile_label[j] = v;
    }
    workgroupBarrier();
    let cell = (lid.y + 1u) * HALO + lid.x + 1u;
    let first = tile_label[cell];
    let eight = params.args.x == 8u;
    loop {
        var next = tile_label[cell];
        if (next != NONE) {
            for (var dy = 0u; dy < 3u; dy++) {
                for (var dx = 0u; dx < 3u; dx++) {
                    let diagonal = dx != 1u && dy != 1u;
                    if (eight || !diagonal) {
                        next = min(next, tile_label[(lid.y + dy) * HALO + lid.x + dx]);
                    }
                }
            }
        }
        tile_flags[me] = select(0u, 1u, next != tile_label[cell]);
        workgroupBarrier();
        tile_label[cell] = next;
        reduce_tile_flags(me);
        if (me == 0u) {
            tile_again = tile_flags[0];
        }
        if (workgroupUniformLoad(&tile_again) == 0u) {
            break;
        }
    }
    let gx = tx + lid.x;
    let gy = ty + lid.y;
    let inside = t < tiles && gx < w && gy < h;
    if (inside) {
        lb[gy * w + gx] = tile_label[cell];
    }
    tile_flags[me] = select(0u, 1u, inside && tile_label[cell] != first);
    workgroupBarrier();
    reduce_tile_flags(me);
    if (me == 0u && t < tiles) {
        level[params.prop.x + t] = tile_flags[0];
    }
}

// Labels B to A: each label replaced by its label's label (a pixel of the
// same component, with a label no larger).
@compute @workgroup_size(64)
fn jump(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = flat64(id, groups);
    if (p >= pixels()) {
        return;
    }
    let l = lb[p];
    la[p] = select(lb[l], NONE, l == NONE);
}

// ---------------------------------------------------------------- scans

fn run_start(p: u32) -> bool {
    let l = la[p];
    return l != NONE && (p % width() == 0u || la[p - 1u] == NONE);
}

// `component_stats_match_filter`: every bound the filter has, in u64 where
// the CPU widens.
fn present(bit: u32) -> bool {
    return (params.f2.z & (1u << bit)) != 0u;
}

fn sat_add(a: u32, b: u32) -> u32 {
    let s = a + b;
    return select(s, NONE, s < a);
}

fn sat_mul(a: u32, b: u32) -> u32 {
    let p = mul_wide(a, b);
    return select(p.x, NONE, p.y != 0u);
}

fn in_range(v: u32, min_bit: u32, lo: u32, max_bit: u32, hi: u32) -> bool {
    return !(present(min_bit) && v < lo) && !(present(max_bit) && v > hi);
}

fn keeps(c: u32) -> bool {
    let base = c * COMP_WORDS;
    let area = comps[base + 1u];
    let w = sat_add(comps[base + 4u] - min(comps[base + 4u], comps[base + 2u]), 1u);
    let h = sat_add(comps[base + 5u] - min(comps[base + 5u], comps[base + 3u]), 1u);
    if (!in_range(area, 0u, params.f0.x, 1u, params.f0.y)
        || !in_range(w, 2u, params.f0.z, 3u, params.f0.w)
        || !in_range(h, 4u, params.f1.x, 5u, params.f1.y)) {
        return false;
    }
    if (present(6u) || present(7u)) {
        let bbox = max(sat_mul(w, h), 1u);
        let scaled = mul_wide(area, 100u);
        if (present(6u) && u64_lt(scaled, mul_wide(params.f1.z, bbox))) {
            return false;
        }
        if (present(7u) && !u64_lt(scaled, mul_wide(sat_add(params.f1.w, 1u), bbox))) {
            return false;
        }
    }
    if (present(8u) || present(9u)) {
        let min_side = max(min(w, h), 1u);
        let scaled = mul_wide(max(w, h), 100u);
        if (present(8u) && u64_lt(scaled, mul_wide(params.f2.x, min_side))) {
            return false;
        }
        if (present(9u) && !u64_lt(scaled, mul_wide(sat_add(params.f2.y, 1u), min_side))) {
            return false;
        }
    }
    return true;
}

fn scan_value(i: u32) -> vec2<u32> {
    if (params.scan.z == SOURCE_PIXELS) {
        return vec2<u32>(select(0u, 1u, run_start(i)), select(0u, 1u, la[i] == i));
    }
    return vec2<u32>(select(0u, 1u, keeps(i)), 0u);
}

var<workgroup> scan_tmp: array<vec2<u32>, 256>;
var<workgroup> scan_carry: vec2<u32>;

// The inclusive prefix of `v` over the workgroup's lanes.
fn lane_prefix(v: vec2<u32>, lane: u32) -> vec2<u32> {
    scan_tmp[lane] = v;
    workgroupBarrier();
    for (var offset = 1u; offset < 256u; offset <<= 1u) {
        var add = vec2<u32>(0u);
        if (lane >= offset) {
            add = scan_tmp[lane - offset];
        }
        workgroupBarrier();
        scan_tmp[lane] += add;
        workgroupBarrier();
    }
    return scan_tmp[lane];
}

// Per block of 256 values: their exclusive prefix inside the block, and the
// block's total.
@compute @workgroup_size(256)
fn scan_blocks(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_index) lane: u32, @builtin(num_workgroups) groups: vec3<u32>) {
    let block = wid.x + wid.y * groups.x;
    let i = block * 256u + lane;
    var v = vec2<u32>(0u);
    if (i < params.scan.y) {
        v = scan_value(i);
    }
    let inclusive = lane_prefix(v, lane);
    if (i < params.scan.y) {
        scanned[i] = inclusive - v;
    }
    if (lane == 255u && block < params.scan.x) {
        sums[block] = inclusive;
    }
}

// The block totals' exclusive prefix, and the grand total after them.
@compute @workgroup_size(256)
fn scan_sums(@builtin(local_invocation_index) lane: u32) {
    let blocks = params.scan.x;
    if (lane == 0u) {
        scan_carry = vec2<u32>(0u);
    }
    workgroupBarrier();
    for (var base = 0u; base < blocks; base += 256u) {
        let i = base + lane;
        var v = vec2<u32>(0u);
        if (i < blocks) {
            v = sums[i];
        }
        let inclusive = lane_prefix(v, lane);
        let carry = workgroupUniformLoad(&scan_carry);
        if (i < blocks) {
            sums[i] = carry + inclusive - v;
        }
        workgroupBarrier();
        if (lane == 255u) {
            scan_carry = carry + inclusive;
        }
        workgroupBarrier();
    }
    if (lane == 0u) {
        sums[blocks] = scan_carry;
    }
}

@compute @workgroup_size(256)
fn scan_add(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat256(id, groups);
    if (i < params.scan.y) {
        scanned[i] += sums[i / 256u];
    }
}

// ---------------------------------------------------------------- runs

// Each run (component rank, y, first x, last x) at its index.
@compute @workgroup_size(64)
fn emit_runs(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = flat64(id, groups);
    if (p >= pixels() || !run_start(p)) {
        return;
    }
    let x = p % width();
    var end = x;
    let row = p - x;
    while (end + 1u < width() && la[row + end + 1u] != NONE) {
        end += 1u;
    }
    runs[scanned[p].x] = vec4<u32>(scanned[la[p]].y, p / width(), x, end);
}

// The sort keys (rank, run index), padded with NONE to a power of two.
@compute @workgroup_size(64)
fn sort_init(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat64(id, groups);
    if (i >= params.sort.z) {
        return;
    }
    var k = vec2<u32>(NONE, NONE);
    if (i < params.args.z) {
        k = vec2<u32>(runs[i].x, i);
    }
    keys[i] = k;
}

fn key_less(a: vec2<u32>, b: vec2<u32>) -> bool {
    return a.x < b.x || (a.x == b.x && a.y < b.y);
}

// One bitonic compare-exchange step (k, j): the invocation of the lower
// index of each pair writes both.
@compute @workgroup_size(64)
fn sort_step(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat64(id, groups);
    let l = i ^ params.sort.y;
    if (i >= params.sort.z || l <= i) {
        return;
    }
    let a = keys[i];
    let b = keys[l];
    let ascending = (i & params.sort.x) == 0u;
    if (key_less(b, a) == ascending) {
        keys[i] = b;
        keys[l] = a;
    }
}

// Each sorted run's (area, first x, last x, y).
@compute @workgroup_size(64)
fn reduce_init(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat64(id, groups);
    if (i >= params.args.z) {
        return;
    }
    let r = runs[keys[i].y];
    va[i] = vec4<u32>(r.w - r.z + 1u, r.z, r.w, r.y);
}

fn seg_combine(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    return vec4<u32>(a.x + b.x, min(a.y, b.y), max(a.z, b.z), max(a.w, b.w));
}

fn seg_load(i: u32) -> vec4<u32> {
    if (params.sort.w == 0u) {
        return va[i];
    }
    return vb[i];
}

// One doubling step (distance `sort.y`): each run takes in the sum `sort.y`
// further on in its segment; A to B, or B to A (`sort.w`).
@compute @workgroup_size(64)
fn reduce_step(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat64(id, groups);
    if (i >= params.args.z) {
        return;
    }
    let d = params.sort.y;
    var v = seg_load(i);
    if (i + d < params.args.z && keys[i + d].x == keys[i].x) {
        v = seg_combine(v, seg_load(i + d));
    }
    if (params.sort.w == 0u) {
        vb[i] = v;
    } else {
        va[i] = v;
    }
}

// Each component from its segment's head (the sums in A, or in B when
// `sort.w` is 1): label, area, min x, min y (the head run's), max x, max y.
@compute @workgroup_size(64)
fn write_comps(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat64(id, groups);
    if (i >= params.args.z) {
        return;
    }
    let rank = keys[i].x;
    if (i > 0u && keys[i - 1u].x == rank) {
        return;
    }
    let v = seg_load(i);
    let base = rank * COMP_WORDS;
    comps[base] = rank + 1u;
    comps[base + 1u] = v.x;
    comps[base + 2u] = v.y;
    comps[base + 3u] = runs[keys[i].y].y;
    comps[base + 4u] = v.z;
    comps[base + 5u] = v.w;
}

// ---------------------------------------------------------------- outputs

// The label image in B: each pixel's component label, 0 off the class.
@compute @workgroup_size(64)
fn label_image(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = flat64(id, groups);
    if (p >= pixels()) {
        return;
    }
    let l = la[p];
    lb[p] = select(scanned[l].y + 1u, 0u, l == NONE);
}

// The components the filter keeps, in order, labelled from 1.
@compute @workgroup_size(64)
fn compact(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let c = flat64(id, groups);
    if (c >= params.args.w || !keeps(c)) {
        return;
    }
    let to = scanned[c].x * COMP_WORDS;
    let at = c * COMP_WORDS;
    kept[to] = scanned[c].x + 1u;
    for (var k = 1u; k < COMP_WORDS; k++) {
        kept[to + k] = comps[at + k];
    }
}

// The cleanups, a word of 4 pixels per invocation: the noise removal clears
// the foreground components of at most `max area` pixels; the hole fill sets
// to 255 the background components of at most `max area` pixels that touch
// no side of the window.
@compute @workgroup_size(64)
fn fill(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat64(id, groups);
    let first = word * 4u;
    if (first >= pixels()) {
        return;
    }
    let b = window();
    var out = src[word];
    for (var k = 0u; k < 4u; k++) {
        let p = first + k;
        if (p >= pixels()) {
            break;
        }
        let l = la[p];
        if (l == NONE) {
            continue;
        }
        let base = scanned[l].y * COMP_WORDS;
        if (comps[base + 1u] > params.args.y) {
            continue;
        }
        let shift = k * 8u;
        if (mode() == MODE_NOISE) {
            out &= ~(0xffu << shift);
        } else if (comps[base + 2u] != b.x && comps[base + 3u] != b.y
            && comps[base + 4u] != b.z && comps[base + 5u] != b.w) {
            out |= 0xffu << shift;
        }
    }
    dst[word] = out;
}
