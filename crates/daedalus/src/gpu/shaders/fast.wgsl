// FAST corners (eidos-features `FastDetector`, OpenCV `FAST` semantics):
// a score pass per pixel, then the kept corners compacted in row-major
// order (per-row counts, their exclusive scan, per-row emission).
//
// Slots (binding = slot + 1): 0 the image (bytes, four a word), 1 the
// score map (per pixel 256 + score for a corner, 0 otherwise), 2 the
// per-row counts, 3 the row offsets (height + 1: the total last), 4 the
// corners (x | y << 16, score).

struct Params {
    // width, height, threshold, circle points (8, 12 or 16)
    size: vec4<u32>,
    // non-maximum suppression, 0, 0, 0
    flags: vec4<u32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> image: array<u32>;
@group(0) @binding(2) var<storage, read_write> scores: array<u32>;
@group(0) @binding(3) var<storage, read_write> row_counts: array<u32>;
@group(0) @binding(4) var<storage, read_write> row_offsets: array<u32>;
@group(0) @binding(5) var<storage, read_write> corners: array<u32>;

const OFFSETS_16 = array<vec2<i32>, 16>(
    vec2(0, 3), vec2(1, 3), vec2(2, 2), vec2(3, 1), vec2(3, 0), vec2(3, -1), vec2(2, -2), vec2(1, -3),
    vec2(0, -3), vec2(-1, -3), vec2(-2, -2), vec2(-3, -1), vec2(-3, 0), vec2(-3, 1), vec2(-2, 2), vec2(-1, 3),
);
const OFFSETS_12 = array<vec2<i32>, 12>(
    vec2(0, 2), vec2(1, 2), vec2(2, 1), vec2(2, 0), vec2(2, -1), vec2(1, -2),
    vec2(0, -2), vec2(-1, -2), vec2(-2, -1), vec2(-2, 0), vec2(-2, 1), vec2(-1, 2),
);
const OFFSETS_8 = array<vec2<i32>, 8>(
    vec2(0, 1), vec2(1, 1), vec2(1, 0), vec2(1, -1), vec2(0, -1), vec2(-1, -1), vec2(-1, 0), vec2(-1, 1),
);
// OpenCV's quick rejection pairs: offset-table entries 8 apart.
const PAIRS = array<vec2<u32>, 8>(
    vec2(0u, 8u), vec2(2u, 10u), vec2(4u, 12u), vec2(6u, 14u),
    vec2(1u, 9u), vec2(3u, 11u), vec2(5u, 13u), vec2(7u, 15u),
);

fn pixel(x: i32, y: i32) -> i32 {
    let i = u32(y) * params.size.x + u32(x);
    return i32((image[i >> 2u] >> ((i & 3u) * 8u)) & 255u);
}

// Circle point `k` (wrapped on the pattern) around (x, y).
fn circle(k: u32, x: i32, y: i32) -> i32 {
    let p = params.size.w;
    var o: vec2<i32>;
    if (p == 16u) {
        o = OFFSETS_16[k % 16u];
    } else if (p == 12u) {
        o = OFFSETS_12[k % 12u];
    } else {
        o = OFFSETS_8[k % 8u];
    }
    return pixel(x + o.x, y + o.y);
}

fn class_of(c: i32, lo: i32, hi: i32) -> u32 {
    return select(0u, 1u, c < lo) | select(0u, 2u, c > hi);
}

fn is_corner(x: i32, y: i32) -> bool {
    let p = params.size.w;
    let arc = p / 2u;
    let n = p + arc + 1u;
    let t = i32(params.size.z);
    let v = pixel(x, y);
    let lo = v - t;
    let hi = v + t;
    var d = 3u;
    for (var j = 0u; j < 8u; j++) {
        let pair = PAIRS[j];
        d &= class_of(circle(pair.x, x, y), lo, hi) | class_of(circle(pair.y, x, y), lo, hi);
    }
    for (var side = 0u; side < 2u; side++) {
        if ((d & (1u << side)) == 0u) {
            continue;
        }
        var count = 0u;
        for (var k = 0u; k < n; k++) {
            let c = circle(k, x, y);
            if ((side == 0u && c < lo) || (side == 1u && c > hi)) {
                count++;
                if (count > arc) {
                    return true;
                }
            } else {
                count = 0u;
            }
        }
    }
    return false;
}

// The largest threshold for which the point is still a corner, minus one.
fn corner_score(x: i32, y: i32) -> u32 {
    let p = params.size.w;
    let arc = p / 2u + 1u;
    let v = pixel(x, y);
    var d: array<i32, 24>;
    for (var k = 0u; k < 24u; k++) {
        d[k] = v - circle(k, x, y);
    }
    var darker = i32(params.size.z);
    var brighter = 32767;
    for (var k = 0u; k < p; k++) {
        var low = d[k];
        var high = d[k];
        for (var j = 1u; j < arc; j++) {
            low = min(low, d[k + j]);
            high = max(high, d[k + j]);
        }
        darker = max(darker, low);
        brighter = min(brighter, high);
    }
    return u32(max(darker, -brighter) - 1) & 255u;
}

@compute @workgroup_size(64)
fn fast_score(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = id.x + id.y * groups.x * 64u;
    let w = params.size.x;
    let h = params.size.y;
    if (i >= w * h) {
        return;
    }
    let x = i % w;
    let y = i / w;
    var value = 0u;
    if (x >= 3u && x + 3u < w && y >= 3u && y + 3u < h && is_corner(i32(x), i32(y))) {
        value = 256u | corner_score(i32(x), i32(y));
    }
    scores[i] = value;
}

// Whether the corner at (x, y) is kept: a corner, and with suppression
// its score above all 8 neighbours' (0 for non-corners).
fn kept(x: u32, y: u32) -> bool {
    let w = params.size.x;
    let s = scores[y * w + x];
    if (s == 0u) {
        return false;
    }
    if (params.flags.x == 0u) {
        return true;
    }
    let score = s & 255u;
    for (var dy = 0u; dy < 3u; dy++) {
        for (var dx = 0u; dx < 3u; dx++) {
            if ((dx != 1u || dy != 1u) && score <= (scores[(y + dy - 1u) * w + x + dx - 1u] & 255u)) {
                return false;
            }
        }
    }
    return true;
}

var<workgroup> scan: array<u32, 64>;
var<workgroup> found: atomic<u32>;

// Inclusive workgroup scan of `value`; the total is scan[63] until the
// next call.
fn scan64(lid: u32, value: u32) -> u32 {
    workgroupBarrier();
    scan[lid] = value;
    workgroupBarrier();
    for (var s = 1u; s < 64u; s <<= 1u) {
        var add = 0u;
        if (lid >= s) {
            add = scan[lid - s];
        }
        workgroupBarrier();
        scan[lid] += add;
        workgroupBarrier();
    }
    return scan[lid];
}

// Corners kept per row: a workgroup a row.
@compute @workgroup_size(64)
fn fast_count(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_id) lid: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let y = wid.x + wid.y * groups.x;
    let w = params.size.x;
    let h = params.size.y;
    if (lid.x == 0u) {
        atomicStore(&found, 0u);
    }
    workgroupBarrier();
    if (y >= 3u && y + 3u < h) {
        for (var x = 3u + lid.x; x + 3u < w; x += 64u) {
            if (kept(x, y)) {
                atomicAdd(&found, 1u);
            }
        }
    }
    workgroupBarrier();
    if (lid.x == 0u && y < h) {
        row_counts[y] = atomicLoad(&found);
    }
}

// Exclusive scan of the row counts: one workgroup.
@compute @workgroup_size(64)
fn fast_offsets(@builtin(local_invocation_id) lid: vec3<u32>) {
    let h = params.size.y;
    var carry = 0u;
    for (var base = 0u; base < h; base += 64u) {
        let y = base + lid.x;
        var count = 0u;
        if (y < h) {
            count = row_counts[y];
        }
        let inclusive = scan64(lid.x, count);
        if (y < h) {
            row_offsets[y] = carry + inclusive - count;
        }
        carry += scan[63];
    }
    if (lid.x == 0u) {
        row_offsets[h] = carry;
    }
}

// The kept corners of a row at its offset, in column order.
@compute @workgroup_size(64)
fn fast_emit(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_id) lid: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let y = wid.x + wid.y * groups.x;
    let w = params.size.x;
    let h = params.size.y;
    let active_row = y >= 3u && y + 3u < h;
    var next = 0u;
    if (y < h) {
        next = row_offsets[y];
    }
    let columns = select(0u, w, active_row);
    for (var base = 3u; base + 3u < columns; base += 64u) {
        let x = base + lid.x;
        let keep = x + 3u < w && kept(x, y);
        let inclusive = scan64(lid.x, select(0u, 1u, keep));
        if (keep) {
            let at = next + inclusive - 1u;
            corners[at * 2u] = x | (y << 16u);
            corners[at * 2u + 1u] = scores[y * w + x] & 255u;
        }
        next += scan[63];
    }
}
