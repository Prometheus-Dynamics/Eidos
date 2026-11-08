// eidos-mask's mask filters (mask.filters) over whole images, each the CPU
// op's rule: the distance transforms (city block, chessboard, Euclidean
// rounded, signed around 128) and the watershed seeds, both skeletons
// (iterative morphology and Zhang-Suen), hole fill, border clear and the
// floods by tile propagation (propagate.wgsl), the majority and sparse
// prune windows, the gradient gate, the block-mean downscale and the
// sparse apply. A byte is on when nonzero.
//
// Images are tight rows of bytes, four to a u32 word. Slots (binding =
// slot + 1): 0 the mask, 1 a second image (the luma, or the selection),
// 2 the output, 3 and 4 per-pixel u32 planes (row distances, window
// counts), 5 the flags and counts, 6 and 7 the propagation or iteration
// states.

struct Params {
    // width, height, words of the image, op
    size: vec4<u32>,
    // op arguments
    args: vec4<u32>,
    // direction, flag base, connectivity (propagate.wgsl); flag slot
    extra: vec4<u32>,
    // more op arguments
    more: vec4<u32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> src: array<u32>;
@group(0) @binding(2) var<storage, read> src2: array<u32>;
@group(0) @binding(3) var<storage, read_write> dst: array<u32>;
@group(0) @binding(4) var<storage, read_write> plane3: array<u32>;
@group(0) @binding(5) var<storage, read_write> plane4: array<u32>;
@group(0) @binding(6) var<storage, read_write> level: array<u32>;
@group(0) @binding(7) var<storage, read_write> buf6: array<u32>;
@group(0) @binding(8) var<storage, read_write> buf7: array<u32>;

fn flat(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

fn byte_of(word: u32, k: u32) -> u32 {
    return (word >> (k * 8u)) & 255u;
}

fn src_byte(i: u32) -> u32 {
    return byte_of(src[i >> 2u], i & 3u);
}

fn src2_byte(i: u32) -> u32 {
    return byte_of(src2[i >> 2u], i & 3u);
}

fn dst_byte(i: u32) -> u32 {
    return byte_of(dst[i >> 2u], i & 3u);
}

fn mask(on: bool) -> u32 {
    return select(0u, 255u, on);
}

fn pixels() -> u32 {
    return params.size.x * params.size.y;
}

// ---------------------------------------------------------------- reductions

var<workgroup> sums: array<u32, 256>;

fn reduce_or(me: u32) {
    workgroupBarrier();
    for (var stride = 128u; stride > 0u; stride >>= 1u) {
        if (me < stride) {
            sums[me] |= sums[me + stride];
        }
        workgroupBarrier();
    }
}

fn reduce_sum(me: u32) {
    workgroupBarrier();
    for (var stride = 128u; stride > 0u; stride >>= 1u) {
        if (me < stride) {
            sums[me] += sums[me + stride];
        }
        workgroupBarrier();
    }
}

const COUNT_ZERO: u32 = 0u;
const COUNT_ON: u32 = 1u;
const COUNT_STRONG: u32 = 2u;

// Per workgroup of 256 pixels, a count (size.w: zero mask pixels, on
// selection pixels, strong states) at level[args.x + 1 + group].
@compute @workgroup_size(256)
fn count_pixels(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_id) lid: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let g = wid.x + wid.y * groups.x;
    // The groups past the image (a two-dimensional grid's padding).
    if (g * 256u >= pixels()) {
        return;
    }
    let i = g * 256u + lid.x;
    var v = 0u;
    if (i < pixels()) {
        switch (params.size.w) {
            case COUNT_ZERO: {
                v = select(0u, 1u, src_byte(i) == 0u);
            }
            case COUNT_ON: {
                v = select(0u, 1u, src2_byte(i) != 0u);
            }
            default: {
                v = select(0u, 1u, buf6[i] == STRONG);
            }
        }
    }
    sums[lid.x] = v;
    reduce_sum(lid.x);
    if (lid.x == 0u) {
        level[params.args.x + 1u + g] = sums[0];
    }
}

// The counts of `count_pixels` summed into level[args.x].
@compute @workgroup_size(256)
fn count_reduce(@builtin(local_invocation_id) lid: vec3<u32>) {
    var v = 0u;
    for (var g = lid.x; g < params.args.y; g += 256u) {
        v += level[params.args.x + 1u + g];
    }
    sums[lid.x] = v;
    reduce_sum(lid.x);
    if (lid.x == 0u) {
        level[params.args.x] = sums[0];
    }
}

// ---------------------------------------------------------------- distances

const METRIC_L1: u32 = 0u;
const METRIC_CHESSBOARD: u32 = 1u;
const METRIC_L2: u32 = 2u;
const METRIC_SIGNED: u32 = 3u;
const METRIC_WATERSHED: u32 = 4u;

// Per pixel, the distance along its row to the nearest zero of the mask
// (inverted when `invert`), capped at 255.
fn row_distance(i: u32, invert: bool) -> u32 {
    let w = params.size.x;
    let x = i % w;
    let base = i - x;
    var best = 255u;
    for (var d = 0u; d < 255u; d++) {
        var hit = false;
        if (x >= d) {
            hit = (src_byte(base + x - d) == 0u) != invert;
        }
        if (x + d < w) {
            hit = hit || ((src_byte(base + x + d) == 0u) != invert);
        }
        if (hit) {
            best = d;
            break;
        }
        if (x < d && x + d >= w) {
            break;
        }
    }
    return best;
}

@compute @workgroup_size(64)
fn row_distances(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat(id, groups);
    if (i >= pixels()) {
        return;
    }
    plane3[i] = row_distance(i, false);
    if (params.size.w == METRIC_SIGNED) {
        plane4[i] = row_distance(i, true);
    }
}

// The Euclidean distance's rounded output of a squared distance `d2`: 255
// from 255^2 on, else round(sqrt(d2)) (k when k^2 - k + 1 <= d2 <= k^2 + k).
fn l2_output(d2: u32) -> u32 {
    if (d2 >= 65025u) {
        return 255u;
    }
    var k = u32(sqrt(f32(d2)));
    // Fix the estimate to the exact integer rule.
    while (k * k + k < d2) {
        k += 1u;
    }
    while (k > 0u && k * k - k + 1u > d2) {
        k -= 1u;
    }
    return k;
}

// min over the column's rows of the row distances combined (L2: f^2 + d^2
// over f < 255, capped at 255^2; L1: f + d; chessboard: max(f, d)).
fn column_min(plane: u32, x: u32, y: u32, metric: u32) -> u32 {
    let w = params.size.x;
    let h = params.size.y;
    let lo = select(0u, y - 254u, y >= 254u);
    let hi = min(y + 255u, h);
    var best = select(255u, 65025u, metric == METRIC_L2);
    for (var row = lo; row < hi; row++) {
        var f: u32;
        if (plane == 0u) {
            f = plane3[row * w + x];
        } else {
            f = plane4[row * w + x];
        }
        let d = max(row, y) - min(row, y);
        switch (metric) {
            case METRIC_L1: {
                best = min(best, f + d);
            }
            case METRIC_CHESSBOARD: {
                best = min(best, max(f, d));
            }
            default: {
                if (f < 255u) {
                    best = min(best, f * f + d * d);
                }
            }
        }
    }
    return best;
}

// The watershed seed rule (args.x the squared cutoff, at most 255): rows
// whose squared row distance is under the cutoff are candidates; on (255)
// where the column has none or its least squared distance reaches the
// cutoff.
fn watershed_seed(x: u32, y: u32) -> u32 {
    let w = params.size.x;
    let h = params.size.y;
    let cutoff = params.args.x;
    var found = false;
    var best = 0xffffffffu;
    for (var row = 0u; row < h; row++) {
        let f = plane3[row * w + x];
        let cost = f * f;
        if (cost < cutoff) {
            let d = max(row, y) - min(row, y);
            best = min(best, cost + d * d);
            found = true;
        }
    }
    return mask(!found || best >= cutoff);
}

@compute @workgroup_size(64)
fn distance_columns(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    if (word >= params.size.z) {
        return;
    }
    let metric = params.size.w;
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < pixels()) {
            let x = i % params.size.x;
            let y = i / params.size.x;
            var v: u32;
            switch (metric) {
                case METRIC_L1, METRIC_CHESSBOARD: {
                    v = min(column_min(0u, x, y, metric), 255u);
                }
                case METRIC_L2: {
                    v = l2_output(column_min(0u, x, y, METRIC_L2));
                }
                case METRIC_SIGNED: {
                    if (src_byte(i) == 0u) {
                        v = 128u - min(l2_output(column_min(1u, x, y, METRIC_L2)), 128u);
                    } else {
                        v = 128u + min(l2_output(column_min(0u, x, y, METRIC_L2)), 127u);
                    }
                }
                default: {
                    // Watershed seeds: args.y = 1 for all on (a zero seed
                    // distance); 2 for a cutoff past 255: all off with
                    // background (zero count level[extra.w]), else all on.
                    if (params.args.y == 1u || (params.args.y == 2u && level[params.extra.w] == 0u)) {
                        v = 255u;
                    } else if (params.args.y == 2u) {
                        v = 0u;
                    } else {
                        v = watershed_seed(x, y);
                    }
                }
            }
            out |= v << (k * 8u);
        }
    }
    dst[word] = out;
}

// ---------------------------------------------------------------- skeletons

fn state_on(buffer: u32, x: i32, y: i32) -> bool {
    let w = i32(params.size.x);
    let h = i32(params.size.y);
    if (x < 0 || y < 0 || x >= w || y >= h) {
        return false;
    }
    let i = u32(y * w + x);
    if (buffer == 0u) {
        return buf6[i] != 0u;
    }
    return buf7[i] != 0u;
}

// The skeletons' states: 1 where the mask is on.
@compute @workgroup_size(64)
fn skeleton_init(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat(id, groups);
    if (i >= pixels()) {
        return;
    }
    buf6[i] = select(0u, 1u, src_byte(i) != 0u);
    plane3[i] = 0u;
}

// Iterative morphology, one step: next = the 3x3 erosion of E (buffer
// extra.x; outside off, the border rows and columns off), into the other
// buffer; per workgroup a flag where next keeps a pixel.
@compute @workgroup_size(256)
fn lantuejoul_erode(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_id) lid: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let g = wid.x + wid.y * groups.x;
    // The groups past the image (a two-dimensional grid's padding).
    if (g * 256u >= pixels()) {
        return;
    }
    let i = g * 256u + lid.x;
    let w = params.size.x;
    let h = params.size.y;
    let cur = params.extra.x;
    var on = false;
    if (i < pixels()) {
        let x = i % w;
        let y = i / w;
        if (x >= 1u && y >= 1u && x + 1u < w && y + 1u < h) {
            on = true;
            for (var dy = -1; dy <= 1; dy++) {
                for (var dx = -1; dx <= 1; dx++) {
                    if (!state_on(cur, i32(x) + dx, i32(y) + dy)) {
                        on = false;
                    }
                }
            }
        }
        if (cur == 0u) {
            buf7[i] = select(0u, 1u, on);
        } else {
            buf6[i] = select(0u, 1u, on);
        }
    }
    sums[lid.x] = select(0u, 1u, on);
    reduce_or(lid.x);
    if (lid.x == 0u) {
        level[params.extra.y + g] = sums[0];
    }
}

// Iterative morphology, the accumulation: skeleton |= E and not the 3x3
// dilation (clipped) of next.
@compute @workgroup_size(64)
fn lantuejoul_accumulate(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat(id, groups);
    if (i >= pixels()) {
        return;
    }
    let w = params.size.x;
    let x = i32(i % w);
    let y = i32(i / w);
    let cur = params.extra.x;
    let next = 1u - cur;
    if (!state_on(cur, x, y)) {
        return;
    }
    var dilated = false;
    for (var dy = -1; dy <= 1; dy++) {
        for (var dx = -1; dx <= 1; dx++) {
            dilated = dilated || state_on(next, x + dx, y + dy);
        }
    }
    if (!dilated) {
        plane3[i] = 1u;
    }
}

// Zhang-Suen, one sub-iteration (args.x 0 or 1) from buffer extra.x into
// the other, synchronous; per workgroup a flag where a pixel was deleted.
@compute @workgroup_size(256)
fn zhang_suen(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_id) lid: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let g = wid.x + wid.y * groups.x;
    // The groups past the image (a two-dimensional grid's padding).
    if (g * 256u >= pixels()) {
        return;
    }
    let i = g * 256u + lid.x;
    let w = params.size.x;
    let h = params.size.y;
    let cur = params.extra.x;
    var deleted = false;
    if (i < pixels()) {
        let x = i32(i % w);
        let y = i32(i / w);
        var keep = state_on(cur, x, y);
        if (keep && x >= 1 && y >= 1 && x + 1 < i32(w) && y + 1 < i32(h)) {
            // P2..P9: N, NE, E, SE, S, SW, W, NW.
            var p: array<u32, 8>;
            p[0] = select(0u, 1u, state_on(cur, x, y - 1));
            p[1] = select(0u, 1u, state_on(cur, x + 1, y - 1));
            p[2] = select(0u, 1u, state_on(cur, x + 1, y));
            p[3] = select(0u, 1u, state_on(cur, x + 1, y + 1));
            p[4] = select(0u, 1u, state_on(cur, x, y + 1));
            p[5] = select(0u, 1u, state_on(cur, x - 1, y + 1));
            p[6] = select(0u, 1u, state_on(cur, x - 1, y));
            p[7] = select(0u, 1u, state_on(cur, x - 1, y - 1));
            var sum = 0u;
            var transitions = 0u;
            for (var k = 0u; k < 8u; k++) {
                sum += p[k];
                if (p[k] == 0u && p[(k + 1u) % 8u] == 1u) {
                    transitions += 1u;
                }
            }
            var side: bool;
            if (params.args.x == 0u) {
                side = p[0] * p[2] * p[4] == 0u && p[2] * p[4] * p[6] == 0u;
            } else {
                side = p[0] * p[2] * p[6] == 0u && p[0] * p[4] * p[6] == 0u;
            }
            if (sum >= 2u && sum <= 6u && transitions == 1u && side) {
                keep = false;
                deleted = true;
            }
        }
        if (cur == 0u) {
            buf7[i] = select(0u, 1u, keep);
        } else {
            buf6[i] = select(0u, 1u, keep);
        }
    }
    sums[lid.x] = select(0u, 1u, deleted);
    reduce_or(lid.x);
    if (lid.x == 0u) {
        level[params.extra.y + g] = sums[0];
    }
}

const SKELETON_LANTUEJOUL: u32 = 0u;

// The skeleton's mask: iterative morphology's accumulation (plane3), the
// centred rectangle when the mask had no zero (level[extra.w] == 0) and
// pixels; or Zhang-Suen's state (buffer 6).
@compute @workgroup_size(64)
fn skeleton_emit(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    if (word >= params.size.z) {
        return;
    }
    let w = params.size.x;
    let h = params.size.y;
    let full = level[params.extra.w] == 0u;
    let inset = min((w - 1u) / 2u, (h - 1u) / 2u);
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < pixels()) {
            var on: bool;
            if (params.size.w == SKELETON_LANTUEJOUL) {
                if (full) {
                    let x = i % w;
                    let y = i / w;
                    on = x >= inset && y >= inset && x <= w - 1u - inset && y <= h - 1u - inset;
                } else {
                    on = plane3[i] != 0u;
                }
            } else {
                on = buf6[i] != 0u;
            }
            out |= mask(on) << (k * 8u);
        }
    }
    dst[word] = out;
}

// ---------------------------------------------------------------- floods

const FLOOD_HOLES: u32 = 0u;
const FLOOD_BORDER: u32 = 1u;
const FLOOD_SEEDED: u32 = 2u;
const FLOOD_MASK_OUTPUT: u32 = 3u;
const FLOOD_LUMA: u32 = 4u;

fn on_border(i: u32) -> bool {
    let x = i % params.size.x;
    let y = i / params.size.x;
    return x == 0u || y == 0u || x + 1u == params.size.x || y + 1u == params.size.y;
}

// Seeds (strong) and the pixels a flood may reach (weak), 4-connected:
// hole fill from the border's zeros through zeros; border clear from the
// border's on pixels through on pixels; the seeded floods from the seed
// (args.x) through pixels of its state (the in-place one none when the
// seed's state is already the fill's, args.z); the luma flood from the
// seed through luma within args.y of the seed's.
@compute @workgroup_size(64)
fn flood_classify(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat(id, groups);
    if (i >= pixels()) {
        return;
    }
    var member: bool;
    var seed: bool;
    switch (params.size.w) {
        case FLOOD_HOLES: {
            member = src_byte(i) == 0u;
            seed = member && on_border(i);
        }
        case FLOOD_BORDER: {
            member = src_byte(i) != 0u;
            seed = member && on_border(i);
        }
        case FLOOD_SEEDED, FLOOD_MASK_OUTPUT: {
            let target_on = src_byte(params.args.x) != 0u;
            member = (src_byte(i) != 0u) == target_on;
            seed = i == params.args.x;
            if (params.size.w == FLOOD_SEEDED && target_on == (params.args.z != 0u)) {
                member = false;
                seed = false;
            }
        }
        default: {
            let v = src2_byte(i);
            let s = src2_byte(params.args.x);
            member = max(v, s) - min(v, s) <= params.args.y;
            seed = i == params.args.x;
        }
    }
    buf6[i] = select(select(0u, WEAK, member), STRONG, seed);
}

const OUT_MASK: u32 = 0u;
const OUT_COPY: u32 = 1u;
const OUT_ZERO: u32 = 2u;

// The flood's output: hole fill sets the unreached zeros to 255; border
// clear zeroes the reached pixels; the in-place seeded flood writes args.z
// (0 or 255) on the region; the output floods write 255 (args.z OUT_MASK),
// the source (OUT_COPY: the mask, or the luma) or 0 (OUT_ZERO) on the
// region and 0 elsewhere.
@compute @workgroup_size(64)
fn flood_emit(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    if (word >= params.size.z) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < pixels()) {
            let reached = buf6[i] == STRONG;
            var v = src_byte(i);
            switch (params.size.w) {
                case FLOOD_HOLES: {
                    if (buf6[i] == WEAK) {
                        v = 255u;
                    }
                }
                case FLOOD_BORDER: {
                    if (reached) {
                        v = 0u;
                    }
                }
                case FLOOD_SEEDED: {
                    if (reached) {
                        v = params.args.z;
                    }
                }
                default: {
                    if (params.size.w == FLOOD_LUMA) {
                        v = src2_byte(i);
                    }
                    if (!reached || params.args.z == OUT_ZERO) {
                        v = 0u;
                    } else if (params.args.z == OUT_MASK) {
                        v = 255u;
                    }
                }
            }
            out |= v << (k * 8u);
        }
    }
    dst[word] = out;
}

// ---------------------------------------------------------------- windows

// Per pixel, the on pixels of the column y - r ..= y + r clipped.
@compute @workgroup_size(64)
fn count_columns(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat(id, groups);
    if (i >= pixels()) {
        return;
    }
    let w = params.size.x;
    let h = params.size.y;
    let x = i % w;
    let y = i / w;
    let r = params.args.x;
    let y0 = select(0u, y - r, y >= r);
    let y1 = min(y + r + 1u, h);
    var count = 0u;
    for (var row = y0; row < y1; row++) {
        count += select(0u, 1u, src_byte(row * w + x) != 0u);
    }
    plane3[i] = count;
}

const WINDOW_MAJORITY: u32 = 0u;

// Majority: 255 where the window's on count reaches args.y (0: half the
// clipped area plus one), else 0. Prune: an on pixel whose window holds at
// most max(args.y, 1) on pixels turns 0.
@compute @workgroup_size(64)
fn window_rule(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    if (word >= params.size.z) {
        return;
    }
    let w = params.size.x;
    let h = params.size.y;
    let r = params.args.x;
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < pixels()) {
            let x = i % w;
            let y = i / w;
            let x0 = select(0u, x - r, x >= r);
            let x1 = min(x + r + 1u, w);
            let y0 = select(0u, y - r, y >= r);
            let y1 = min(y + r + 1u, h);
            var sum = 0u;
            for (var col = x0; col < x1; col++) {
                sum += plane3[y * w + col];
            }
            var v = src_byte(i);
            if (params.size.w == WINDOW_MAJORITY) {
                var t = params.args.y;
                if (t == 0u) {
                    t = (x1 - x0) * (y1 - y0) / 2u + 1u;
                }
                v = mask(sum >= t);
            } else if (v != 0u && sum <= max(params.args.y, 1u)) {
                v = 0u;
            }
            out |= v << (k * 8u);
        }
    }
    dst[word] = out;
}

// The gradient gate, the CPU op's rule: the morphological gradient
// (rectangle radius args.x, outside off) of the luma thresholded at level
// 0, which is every pixel on, so the gradient is the band within args.x of
// the border; mask pixels where it is under args.y turn 0.
@compute @workgroup_size(64)
fn gradient_gate(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    if (word >= params.size.z) {
        return;
    }
    let w = i32(params.size.x);
    let h = i32(params.size.y);
    let r = i32(params.args.x);
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < pixels()) {
            let x = i32(i % params.size.x);
            let y = i32(i / params.size.x);
            var dilated = false;
            var eroded = true;
            for (var dy = -r; dy <= r; dy++) {
                for (var dx = -r; dx <= r; dx++) {
                    let xx = x + dx;
                    let yy = y + dy;
                    let on = xx >= 0 && yy >= 0 && xx < w && yy < h;
                    dilated = dilated || on;
                    eroded = eroded && on;
                }
            }
            let gradient = mask(dilated && !eroded);
            var v = src_byte(i);
            if (gradient < params.args.y) {
                v = 0u;
            }
            out |= v << (k * 8u);
        }
    }
    dst[word] = out;
}

// The block-mean downscale by args.x: per output pixel (output width
// args.y, height args.z) the floor mean of its block's pixels in the image.
@compute @workgroup_size(64)
fn downscale(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let ow = params.args.y;
    let oh = params.args.z;
    if (word * 4u >= ow * oh) {
        return;
    }
    let f = params.args.x;
    let w = params.size.x;
    let h = params.size.y;
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let o = word * 4u + k;
        if (o < ow * oh) {
            let bx = (o % ow) * f;
            let by = (o / ow) * f;
            var sum = 0u;
            var count = 0u;
            for (var y = by; y < min(by + f, h); y++) {
                for (var x = bx; x < min(bx + f, w); x++) {
                    sum += src_byte(y * w + x);
                    count += 1u;
                }
            }
            out |= (sum / max(count, 1u)) << (k * 8u);
        }
    }
    dst[word] = out;
}

// The sparse apply: args.x (0 or 255) where the selection (src2) is on,
// the mask elsewhere.
@compute @workgroup_size(64)
fn sparse_apply(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    if (word >= params.size.z) {
        return;
    }
    let a = src[word];
    let b = src2[word];
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        var v = byte_of(a, k);
        if (byte_of(b, k) != 0u) {
            v = params.args.x;
        }
        out |= v << (k * 8u);
    }
    dst[word] = out;
}
