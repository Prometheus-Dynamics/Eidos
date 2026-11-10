// `features.detect` (eidos_features::GoodFeatures, corner_min_eigen_val,
// corner_harris) on the GPU, after exact.wgsl and wide.wgsl.
//
// 1. The response map, a band of rows at a time: `row_sums` gives each row
//    sum of the band's sequence slots (OpenCV's `RowSum<float, double>`, as
//    wide as the CPU's, `2 * radius + 1`:
//    one running f64 chain along the row of the derivative products, in
//    the CPU's order, in soft f64), and `columns` runs each column's chain
//    down the band (OpenCV's `ColumnSum`: add the newest row sum, respond,
//    subtract the oldest), carrying the column sums to the next band. The
//    products are recomputed where read (exact f32), so no product image is
//    kept.
// 2. `max_blocks` and `max_total` give the map's largest value and the
//    quality threshold `(f64(max) * quality) as f32`.
// 3. `scan_*` prefix-sums the 3x3 peak flags of a window of a value grid;
//    `emit_peaks` writes each peak (order-preserving response bits, image
//    index) at its rank: row-major order.
// 4. `sort_*` sorts the peaks strongest first, the later pixel first on
//    ties (bitonic, descending keys), as the CPU's sort does.
// 5. The minimum distance as a fixed point: the candidates are bucketed by
//    the CPU's grid cell (`cell_init`, a sort by (cell, rank), then each
//    cell's range), and each round decides every undecided candidate from
//    the stronger candidates near it (`select_round`): taken when every one
//    is rejected, rejected when one is taken. The CPU's greedy walk takes
//    exactly the candidates this fixed point takes; `pending_*` counts the
//    undecided ones, and `emit_kept` compacts the taken ones in rank order.
// 6. `ring_values`: the region search's bounded responses (the block-3
//    minimum eigenvalue: the f32 reach bound, then the exact f64 box sum of
//    the nine products where it passes, -inf where it does not).
//
// Slots (binding = slot + 1): 0 image bytes, 1 band row sums (3 soft f64
// a pixel), 2 column sums (3 soft f64 a column), 3 values (f32), 4 misc
// words (0 max, 1 threshold, 2 pending, 16.. block partials), 5 exclusive
// prefix, 6 block sums, 7 peak keys, 8 cell keys, 9 cell ranges (start,
// end), 10 states (two halves), 11 taken keys.

struct Params {
    // image width, image height, block size, radius
    size: vec4<u32>,
    // measure (0 min eigenvalue, 1 Harris), Harris k bits, derivative scale bits, exact zero bits
    resp: vec4<u32>,
    // band first row, band rows, band slots, pass-all reach (1)
    band: vec4<u32>,
    // grid width, grid height, grid values, output image width
    view: vec4<u32>,
    // peak window in the grid: x0, y0, x1, y1 (ends exclusive)
    win: vec4<u32>,
    // grid origin in the image: x, y; partial blocks; -
    origin: vec4<u32>,
    // scan block count, scan length, scan source, -
    scan: vec4<u32>,
    // bitonic k, bitonic j, padded length, candidates
    sort: vec4<u32>,
    // cell side, cell grid width, cell grid height, round parity
    sel: vec4<u32>,
    // min distance squared (soft f64 lo, hi), quality level (soft f64 lo, hi)
    dist: vec4<u32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> src: array<u32>;
@group(0) @binding(2) var<storage, read_write> rs: array<vec2<u32>>;
@group(0) @binding(3) var<storage, read_write> cols: array<vec2<u32>>;
@group(0) @binding(4) var<storage, read_write> vals: array<f32>;
@group(0) @binding(5) var<storage, read_write> misc: array<u32>;
@group(0) @binding(6) var<storage, read_write> scanned: array<u32>;
@group(0) @binding(7) var<storage, read_write> sums: array<u32>;
@group(0) @binding(8) var<storage, read_write> keys: array<vec2<u32>>;
@group(0) @binding(9) var<storage, read_write> ckeys: array<vec2<u32>>;
@group(0) @binding(10) var<storage, read_write> cells: array<u32>;
@group(0) @binding(11) var<storage, read_write> states: array<u32>;
@group(0) @binding(12) var<storage, read_write> taken: array<vec2<u32>>;

const NONE: u32 = 0xffffffffu;
const UNDECIDED: u32 = 0u;
const KEPT: u32 = 1u;
const REJECTED: u32 = 2u;

const SOURCE_PEAKS: u32 = 0u;
const SOURCE_KEPT: u32 = 1u;

const MISC_MAX: u32 = 0u;
const MISC_THRESHOLD: u32 = 1u;
const MISC_PENDING: u32 = 2u;
const MISC_PARTIALS: u32 = 16u;

// The reach bound's margins (eidos_features' REACH_TRACE, REACH_ABSOLUTE).
const REACH_TRACE: f32 = 1.52587890625e-5;
const REACH_ABSOLUTE: f32 = 9.313225746154785e-10;

const F32_LOWEST: f32 = -3.40282346638528859812e+38;

fn width() -> u32 {
    return params.size.x;
}

fn height() -> u32 {
    return params.size.y;
}

fn block() -> u32 {
    return params.size.z;
}

fn radius() -> u32 {
    return params.size.w;
}

fn flat64(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

fn flat256(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 256u;
}

// OpenCV's BORDER_REFLECT_101 index.
fn reflect(index: i32, n: u32) -> u32 {
    let len = i32(n);
    if (len == 1) {
        return 0u;
    }
    var p = index;
    loop {
        if (p >= 0 && p < len) {
            break;
        }
        if (p < 0) {
            p = -p;
        } else {
            p = 2 * len - p - 2;
        }
    }
    return u32(p);
}

fn pix(x: u32, y: u32) -> i32 {
    let p = y * width() + x;
    return i32((src[p >> 2u] >> ((p & 3u) * 8u)) & 255u);
}

// The row's scaled sum `(I(l) s + I(x) 2s) + I(r) s`.
fn scaled(l: u32, x: u32, r: u32, row: u32, s1: f32, s2: f32) -> f32 {
    return exact_keep(exact_keep(exact_mul(f32(pix(l, row)), s1) + exact_mul(f32(pix(x, row)), s2)) + exact_mul(f32(pix(r, row)), s1));
}

// The derivative products (dx dx, dx dy, dy dy) at (x, y), as the CPU's
// `cov_row_scalar`.
fn products(x: u32, y: u32) -> vec3<f32> {
    let w = width();
    let h = height();
    let ya = reflect(i32(y) - 1, h);
    let yb = reflect(i32(y) + 1, h);
    let l = reflect(i32(x) - 1, w);
    let r = reflect(i32(x) + 1, w);
    let s1 = bitcast<f32>(params.resp.z);
    let s2 = exact_mul(s1, 2.0);
    let da = pix(r, ya) - pix(l, ya);
    let db = pix(r, yb) - pix(l, yb);
    let dc = pix(r, y) - pix(l, y);
    let dx = exact_keep(exact_mul(f32(da + db), s1) + exact_mul(f32(dc), s2));
    let dy = exact_keep(scaled(l, x, r, yb, s1, s2) - scaled(l, x, r, ya, s1, s2));
    return vec3<f32>(exact_mul(dx, dx), exact_mul(dx, dy), exact_mul(dy, dy));
}

// A normal f32 (or zero) as a soft f64, exactly.
fn gf_from_f32(x: f32) -> vec2<u32> {
    let bits = bitcast<u32>(x);
    let e = (bits >> 23u) & 255u;
    if (e == 0u) {
        return vec2<u32>(0u, (bits >> 31u) << 31u);
    }
    let hi = ((bits >> 31u) << 31u) | ((e - 127u + 1023u) << 20u) | ((bits & 0x7fffffu) >> 3u);
    return vec2<u32>(bits << 29u, hi);
}

// `value as f32` of a soft f64: to nearest, ties to even, subnormals
// included.
fn gf_to_f32(a: vec2<u32>) -> f32 {
    let sign = a.y & 0x80000000u;
    let biased = d_exp(a);
    if (biased == 0u) {
        return bitcast<f32>(sign);
    }
    let e = i32(biased) - 1023i;
    if (e > 127i) {
        return bitcast<f32>(sign | 0x7f800000u);
    }
    var shift = 29u;
    if (e < -126i) {
        shift += u32(-126i - e);
    }
    if (shift > 60u) {
        return bitcast<f32>(sign);
    }
    let mant = d_mant(a);
    var kept = u64_shr(mant, shift).x;
    if ((u64_shr(mant, shift - 1u).x & 1u) == 1u && (u64_low_bits(mant, shift - 1u) || (kept & 1u) == 1u)) {
        kept += 1u;
    }
    if (e < -126i) {
        return bitcast<f32>(sign | kept);
    }
    return bitcast<f32>(sign | ((u32(e + 127i) << 23u) + (kept - 0x800000u)));
}

// The CPU's `respond`.
fn respond(a: f32, b: f32, c: f32) -> f32 {
    if (params.resp.x == 1u) {
        let k = bitcast<f32>(params.resp.y);
        let ac = exact_keep(a + c);
        return exact_keep(exact_keep(exact_mul(a, c) - exact_mul(b, b)) - exact_mul(exact_mul(k, ac), ac));
    }
    let ha = exact_mul(a, 0.5);
    let hc = exact_mul(c, 0.5);
    let t = exact_keep(ha - hc);
    return exact_keep(exact_keep(ha + hc) - exact_sqrt(exact_keep(exact_mul(t, t) + exact_mul(b, b))));
}

// ---------------------------------------------------------------- response map

// The image row of sequence index `i` (the CPU's ring: the first
// `block - 1` indices prime the column sums from the rows above, the rest
// are row `i - block + 1 + radius`; the same row for an odd block).
fn seq_row(i: u32) -> u32 {
    let bs = i32(block());
    let r = i32(radius());
    if (i32(i) < bs - 1) {
        return reflect(i32(i) - r, height());
    }
    return reflect(i32(i) - bs + 1 + r, height());
}

// Each band slot's three row sums, one running chain along the row.
@compute @workgroup_size(64)
fn row_sums(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = bitcast<f32>(params.resp.w);
    let slot = flat64(id, groups);
    if (slot >= params.band.z) {
        return;
    }
    let row = seq_row(params.band.x + slot);
    let w = width();
    let r = i32(radius());
    // The CPU's row window is `2 * radius + 1` wide for every block size
    // (one wider than the block for an even block; the column window is
    // the block).
    let bs = 2u * radius() + 1u;
    var s0 = D_ZERO;
    var s1 = D_ZERO;
    var s2 = D_ZERO;
    for (var k = 0u; k < bs; k++) {
        let p = products(reflect(i32(k) - r, w), row);
        s0 = d_add(s0, gf_from_f32(p.x));
        s1 = d_add(s1, gf_from_f32(p.y));
        s2 = d_add(s2, gf_from_f32(p.z));
    }
    let base = slot * w * 3u;
    rs[base] = s0;
    rs[base + 1u] = s1;
    rs[base + 2u] = s2;
    for (var x = 1u; x < w; x++) {
        let enter = products(reflect(i32(x - 1u + bs) - r, w), row);
        let leave = products(reflect(i32(x - 1u) - r, w), row);
        s0 = d_add(s0, d_sub(gf_from_f32(enter.x), gf_from_f32(leave.x)));
        s1 = d_add(s1, d_sub(gf_from_f32(enter.y), gf_from_f32(leave.y)));
        s2 = d_add(s2, d_sub(gf_from_f32(enter.z), gf_from_f32(leave.z)));
        let at = base + x * 3u;
        rs[at] = s0;
        rs[at + 1u] = s1;
        rs[at + 2u] = s2;
    }
}

// Each column's sums down the band: the response of every band row.
@compute @workgroup_size(64)
fn columns(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = bitcast<f32>(params.resp.w);
    let x = flat64(id, groups);
    let w = width();
    if (x >= w) {
        return;
    }
    let y0 = params.band.x;
    let y1 = y0 + params.band.y;
    let bs = block();
    var s0 = D_ZERO;
    var s1 = D_ZERO;
    var s2 = D_ZERO;
    if (y0 == 0u) {
        for (var i = 0u; i + 1u < bs; i++) {
            let at = (i * w + x) * 3u;
            s0 = d_add(s0, rs[at]);
            s1 = d_add(s1, rs[at + 1u]);
            s2 = d_add(s2, rs[at + 2u]);
        }
    } else {
        s0 = cols[x * 3u];
        s1 = cols[x * 3u + 1u];
        s2 = cols[x * 3u + 2u];
    }
    for (var y = y0; y < y1; y++) {
        let add = ((y + bs - 1u - y0) * w + x) * 3u;
        let remove = ((y - y0) * w + x) * 3u;
        let a = d_add(s0, rs[add]);
        let b = d_add(s1, rs[add + 1u]);
        let c = d_add(s2, rs[add + 2u]);
        vals[y * w + x] = respond(gf_to_f32(a), gf_to_f32(b), gf_to_f32(c));
        s0 = d_sub(a, rs[remove]);
        s1 = d_sub(b, rs[remove + 1u]);
        s2 = d_sub(c, rs[remove + 2u]);
    }
    cols[x * 3u] = s0;
    cols[x * 3u + 1u] = s1;
    cols[x * 3u + 2u] = s2;
}

// ---------------------------------------------------------------- threshold

var<workgroup> red_max: array<f32, 256>;
var<workgroup> red_sum: array<u32, 256>;

fn lane_max(v: f32, lane: u32) -> f32 {
    red_max[lane] = v;
    workgroupBarrier();
    for (var half = 128u; half > 0u; half >>= 1u) {
        if (lane < half) {
            red_max[lane] = max(red_max[lane], red_max[lane + half]);
        }
        workgroupBarrier();
    }
    return red_max[0];
}

// Each block of 256 values' largest.
@compute @workgroup_size(256)
fn max_blocks(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_index) lane: u32, @builtin(num_workgroups) groups: vec3<u32>) {
    let blk = wid.x + wid.y * groups.x;
    let i = blk * 256u + lane;
    var v = F32_LOWEST;
    if (i < params.view.z) {
        v = vals[i];
    }
    let m = lane_max(v, lane);
    if (lane == 0u && blk < params.origin.z) {
        misc[MISC_PARTIALS + blk] = bitcast<u32>(m);
    }
}

// The map's largest value and the quality threshold.
@compute @workgroup_size(256)
fn max_total(@builtin(local_invocation_index) lane: u32) {
    var v = F32_LOWEST;
    for (var i = lane; i < params.origin.z; i += 256u) {
        v = max(v, bitcast<f32>(misc[MISC_PARTIALS + i]));
    }
    let m = lane_max(v, lane);
    if (lane == 0u) {
        misc[MISC_MAX] = bitcast<u32>(m);
        let q = params.dist.zw;
        var t: u32;
        if (d_exp(q) == 0x7ffu) {
            // An infinite quality: +inf over a positive maximum, -inf under
            // a negative one, and 0 * inf (NaN) passes nothing, as +inf.
            if (m < 0.0) {
                t = 0xff800000u;
            } else {
                t = 0x7f800000u;
            }
        } else {
            t = bitcast<u32>(gf_to_f32(d_mul(gf_from_f32(m), q)));
        }
        misc[MISC_THRESHOLD] = t;
    }
}

// ---------------------------------------------------------------- peaks

// Whether grid value `i` is a peak: inside the window, above the threshold
// and no smaller than any of its 8 neighbours.
fn peak(i: u32) -> bool {
    let vw = params.view.x;
    let vx = i % vw;
    let vy = i / vw;
    if (vx < params.win.x || vx >= params.win.z || vy < params.win.y || vy >= params.win.w) {
        return false;
    }
    let v = vals[i];
    if (!(v > bitcast<f32>(misc[MISC_THRESHOLD]))) {
        return false;
    }
    for (var dy = 0u; dy < 3u; dy++) {
        let row = (vy + dy - 1u) * vw;
        for (var dx = 0u; dx < 3u; dx++) {
            if (vals[row + vx + dx - 1u] > v) {
                return false;
            }
        }
    }
    return true;
}

fn scan_value(i: u32) -> u32 {
    if (params.scan.z == SOURCE_PEAKS) {
        return select(0u, 1u, peak(i));
    }
    return select(0u, 1u, states[i] == KEPT);
}

var<workgroup> scan_tmp: array<u32, 256>;
var<workgroup> scan_carry: u32;

// The inclusive prefix of `v` over the workgroup's lanes.
fn lane_prefix(v: u32, lane: u32) -> u32 {
    scan_tmp[lane] = v;
    workgroupBarrier();
    for (var offset = 1u; offset < 256u; offset <<= 1u) {
        var add = 0u;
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
    let blk = wid.x + wid.y * groups.x;
    let i = blk * 256u + lane;
    var v = 0u;
    if (i < params.scan.y) {
        v = scan_value(i);
    }
    let inclusive = lane_prefix(v, lane);
    if (i < params.scan.y) {
        scanned[i] = inclusive - v;
    }
    if (lane == 255u && blk < params.scan.x) {
        sums[blk] = inclusive;
    }
}

// The block totals' exclusive prefix, and the grand total after them.
@compute @workgroup_size(256)
fn scan_sums(@builtin(local_invocation_index) lane: u32) {
    let blocks = params.scan.x;
    if (lane == 0u) {
        scan_carry = 0u;
    }
    workgroupBarrier();
    for (var base = 0u; base < blocks; base += 256u) {
        let i = base + lane;
        var v = 0u;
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

// `value`'s bits mapped so that unsigned order is `f32::total_cmp` order
// (the CPU's sort key).
fn ordered(value: f32) -> u32 {
    let bits = bitcast<u32>(value);
    if ((bits >> 31u) == 1u) {
        return ~bits;
    }
    return bits | 0x80000000u;
}

// Each peak (ordered response, image index) at its rank.
@compute @workgroup_size(64)
fn emit_peaks(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat64(id, groups);
    if (i >= params.view.z || !peak(i)) {
        return;
    }
    let vw = params.view.x;
    let x = params.origin.x + i % vw;
    let y = params.origin.y + i / vw;
    keys[scanned[i]] = vec2<u32>(ordered(vals[i]), y * params.view.w + x);
}

// ---------------------------------------------------------------- sorts

fn key_less(a: vec2<u32>, b: vec2<u32>) -> bool {
    return a.x < b.x || (a.x == b.x && a.y < b.y);
}

// The peak keys padded to a power of two with the least key.
@compute @workgroup_size(64)
fn sort_pad(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat64(id, groups);
    if (i < params.sort.w || i >= params.sort.z) {
        return;
    }
    keys[i] = vec2<u32>(0u, 0u);
}

// One bitonic compare-exchange step (k, j) sorting the peak keys
// descending: the invocation of the lower index of each pair writes both.
@compute @workgroup_size(64)
fn sort_desc(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat64(id, groups);
    let l = i ^ params.sort.y;
    if (i >= params.sort.z || l <= i) {
        return;
    }
    let a = keys[i];
    let b = keys[l];
    let first = (i & params.sort.x) == 0u;
    if (key_less(a, b) == first) {
        keys[i] = b;
        keys[l] = a;
    }
}

// Each candidate's (cell, rank), padded with NONE.
@compute @workgroup_size(64)
fn cell_init(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let q = flat64(id, groups);
    if (q >= params.sort.z) {
        return;
    }
    var k = vec2<u32>(NONE, NONE);
    if (q < params.sort.w) {
        let index = keys[q].y;
        let cs = params.sel.x;
        let x = index % params.view.w;
        let y = index / params.view.w;
        k = vec2<u32>((y / cs) * params.sel.y + x / cs, q);
    }
    ckeys[q] = k;
}

// One bitonic step sorting the cell keys ascending.
@compute @workgroup_size(64)
fn sort_cells(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat64(id, groups);
    let l = i ^ params.sort.y;
    if (i >= params.sort.z || l <= i) {
        return;
    }
    let a = ckeys[i];
    let b = ckeys[l];
    let first = (i & params.sort.x) == 0u;
    if (key_less(b, a) == first) {
        ckeys[i] = b;
        ckeys[l] = a;
    }
}

@compute @workgroup_size(64)
fn cells_clear(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let c = flat64(id, groups);
    if (c >= params.sel.y * params.sel.z) {
        return;
    }
    cells[2u * c] = NONE;
    cells[2u * c + 1u] = NONE;
}

// Each occupied cell's range of sorted cell keys (start at its first key,
// end after its last): one writer per word.
@compute @workgroup_size(64)
fn cell_ranges(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let q = flat64(id, groups);
    let n = params.sort.w;
    if (q >= n) {
        return;
    }
    let c = ckeys[q].x;
    if (q == 0u || ckeys[q - 1u].x != c) {
        cells[2u * c] = q;
    }
    if (q + 1u == n || ckeys[q + 1u].x != c) {
        cells[2u * c + 1u] = q + 1u;
    }
}

@compute @workgroup_size(64)
fn states_clear(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = flat64(id, groups);
    if (p >= 2u * params.sort.w) {
        return;
    }
    states[p] = UNDECIDED;
}

// Whether the candidates at image indices `a` and `b` are closer than the
// minimum distance (the CPU's f32 squared distance, compared in f64).
fn near(a: u32, b: u32) -> bool {
    let w = params.view.w;
    let dx = u32_to_f32(a % w) - u32_to_f32(b % w);
    let dy = u32_to_f32(a / w) - u32_to_f32(b / w);
    let d2 = exact_mul(dx, dx) + exact_mul(dy, dy);
    return d_lt(gf_from_f32(d2), params.dist.xy);
}

// One round: each undecided candidate is rejected when a taken stronger one
// is near, taken when every stronger one near is rejected. Reads half
// `parity` of the states, writes the other.
@compute @workgroup_size(64)
fn select_round(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = bitcast<f32>(params.resp.w);
    let p = flat64(id, groups);
    let n = params.sort.w;
    if (p >= n) {
        return;
    }
    let rd = params.sel.w * n;
    let wr = (1u - params.sel.w) * n;
    let st = states[rd + p];
    if (st != UNDECIDED) {
        states[wr + p] = st;
        return;
    }
    let me = keys[p].y;
    let cs = params.sel.x;
    let gw = params.sel.y;
    let gh = params.sel.z;
    let cx = (me % params.view.w) / cs;
    let cy = (me / params.view.w) / cs;
    var verdict = KEPT;
    let ny0 = select(cy - 1u, 0u, cy == 0u);
    let nx0 = select(cx - 1u, 0u, cx == 0u);
    let ny1 = min(cy + 1u, gh - 1u);
    let nx1 = min(cx + 1u, gw - 1u);
    for (var ny = ny0; ny <= ny1 && verdict != REJECTED; ny++) {
        for (var nx = nx0; nx <= nx1 && verdict != REJECTED; nx++) {
            let c = ny * gw + nx;
            let start = cells[2u * c];
            if (start == NONE) {
                continue;
            }
            let end = cells[2u * c + 1u];
            for (var q = start; q < end; q++) {
                let j = ckeys[q].y;
                if (j >= p) {
                    break;
                }
                let sj = states[rd + j];
                if (sj == REJECTED) {
                    continue;
                }
                if (near(me, keys[j].y)) {
                    if (sj == KEPT) {
                        verdict = REJECTED;
                        break;
                    }
                    verdict = UNDECIDED;
                }
            }
        }
    }
    states[wr + p] = verdict;
}

fn lane_sum(v: u32, lane: u32) -> u32 {
    red_sum[lane] = v;
    workgroupBarrier();
    for (var half = 128u; half > 0u; half >>= 1u) {
        if (lane < half) {
            red_sum[lane] += red_sum[lane + half];
        }
        workgroupBarrier();
    }
    return red_sum[0];
}

// Each block of 256 candidates' undecided count (states' first half).
@compute @workgroup_size(256)
fn pending_blocks(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_index) lane: u32, @builtin(num_workgroups) groups: vec3<u32>) {
    let blk = wid.x + wid.y * groups.x;
    let p = blk * 256u + lane;
    var v = 0u;
    if (p < params.sort.w) {
        v = select(0u, 1u, states[p] == UNDECIDED);
    }
    let total = lane_sum(v, lane);
    if (lane == 0u && blk < params.origin.z) {
        misc[MISC_PARTIALS + blk] = total;
    }
}

@compute @workgroup_size(256)
fn pending_total(@builtin(local_invocation_index) lane: u32) {
    var v = 0u;
    for (var i = lane; i < params.origin.z; i += 256u) {
        v += misc[MISC_PARTIALS + i];
    }
    let total = lane_sum(v, lane);
    if (lane == 0u) {
        misc[MISC_PENDING] = total;
    }
}

// Each taken candidate's key at its rank among the taken.
@compute @workgroup_size(64)
fn emit_kept(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = flat64(id, groups);
    if (p >= params.sort.w || states[p] != KEPT) {
        return;
    }
    taken[scanned[p]] = keys[p];
}

// ---------------------------------------------------------------- region

// The minimum eigenvalue at (x, y) from the f64 sum of its nine products
// (rows outer, columns inner, from 0.0), as the CPU's bounded search.
fn exact_response(x: u32, y: u32) -> f32 {
    var s0 = D_ZERO;
    var s1 = D_ZERO;
    var s2 = D_ZERO;
    for (var dy = -1; dy <= 1; dy++) {
        let yy = reflect(i32(y) + dy, height());
        for (var dx = -1; dx <= 1; dx++) {
            let p = products(reflect(i32(x) + dx, width()), yy);
            s0 = d_add(s0, gf_from_f32(p.x));
            s1 = d_add(s1, gf_from_f32(p.y));
            s2 = d_add(s2, gf_from_f32(p.z));
        }
    }
    return respond(gf_to_f32(s0), gf_to_f32(s1), gf_to_f32(s2));
}

// Column (x) of the three rows around y: the vertical f32 sums.
fn column3(x: u32, y: u32) -> vec3<f32> {
    return keep3(keep3(products(x, y - 1u) + products(x, y)) + products(x, y + 1u));
}

// `exact_keep` of each lane.
fn keep3(v: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(exact_keep(v.x), exact_keep(v.y), exact_keep(v.z));
}

// The CPU's `reach_pass`.
fn reach_pass(a: f32, b: f32, c: f32, level: f32) -> bool {
    let t = exact_keep(exact_keep(level) - exact_mul(exact_keep(a + c), REACH_TRACE));
    let p = exact_keep(a - t);
    let q = exact_keep(c - t);
    return p > 0.0 && q > 0.0 && exact_mul(exact_mul(p, q), 1.0 + REACH_TRACE) >= exact_mul(b, b);
}

// Each ring pixel's value: exact on the image border rows and columns and
// where the reach bound passes, -inf elsewhere.
@compute @workgroup_size(64)
fn ring_values(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = bitcast<f32>(params.resp.w);
    let i = flat64(id, groups);
    if (i >= params.view.z) {
        return;
    }
    let x = params.origin.x + i % params.view.x;
    let y = params.origin.y + i / params.view.x;
    let w = width();
    let h = height();
    var exact = y == 0u || y + 1u == h || x == 0u || x + 1u == w || params.band.w == 1u;
    if (!exact) {
        let left = column3(x - 1u, y);
        let mid = column3(x, y);
        let right = column3(x + 1u, y);
        let s = keep3(keep3(left + mid) + right);
        let level = exact_keep(bitcast<f32>(misc[MISC_THRESHOLD]) - REACH_ABSOLUTE);
        exact = reach_pass(s.x, s.y, s.z, level);
    }
    if (exact) {
        vals[i] = exact_response(x, y);
    } else {
        vals[i] = bitcast<f32>(0xff800000u);
    }
}
