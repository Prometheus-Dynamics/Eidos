// `depth.stereo_sgbm` (eidos_depth::StereoSgbm, OpenCV's `StereoSGBM`,
// MODE_SGBM and MODE_HH), after stereo_common.wgsl. All integer, so the
// disparities are the CPU's exactly.
//
// prefilter: per pixel of both images the clipped x-Sobel response and the
// raw value (both `ftzero` in the first and last column). hsum: per pixel
// of the matched columns and disparity the BT dissimilarity summed along
// the row over the block (columns clamped to the matched range); vsum: the
// block cost, the hsums over the block's rows (clamped). The CPU's running
// u16 sums are these sums (they stay below 2^16).
//
// path_*: one direction of the semi-global aggregation, one 64-lane
// workgroup per path line, the lanes over the disparities; the previous
// step's values in a storage ping-pong per line (wrapped to i16 as the
// CPU's rows keep them), the step minimum by a workgroup atomic, each value
// added to the i32 sums. A group of directions is one CPU pass's set
// (MODE_SGBM: left, up-left, up and up-right, then right; MODE_HH the
// four forward then the four backward), clamped to i16 after each group as
// the CPU does. decide: per pixel the least sum, the uniqueness test and
// the sub-pixel step; rows: per row the right view's best disparity per
// column (the CPU visits columns right to left) and the left-right check.
// Then the 3x3 median and the speckle filter.
//
// Slots (binding = slot + 1) after the common ones: 3 left, 4 right (bytes
// packed four a word), 5 the pre-filtered images (sobel | raw << 8, left
// then right), 6 the sums (and the hsums before them), 7 the block costs,
// 8 the path lines, 9 per matched pixel its best disparity (-1 where not
// unique) and least sum, 10 and 11 the right view's disparity and cost per
// column (per row), 12 the disparities before the median.

struct Params {
    // width, height, disparities, matched columns
    size: vec4<u32>,
    // invalid value, largest speckle, speckle range * 16, 0
    speckle: vec4<i32>,
    // min disparity, first matched column, half block, ftzero
    sg: vec4<i32>,
    // P1, P2, uniqueness ratio, paths * P2
    pen: vec4<i32>,
    // disp12 max diff, 0, 0, 0
    lr: vec4<i32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(4) var<storage, read> left: array<u32>;
@group(0) @binding(5) var<storage, read> right: array<u32>;
@group(0) @binding(6) var<storage, read_write> pre: array<u32>;
@group(0) @binding(7) var<storage, read_write> sums: array<i32>;
@group(0) @binding(8) var<storage, read_write> costs: array<i32>;
@group(0) @binding(9) var<storage, read_write> lines: array<i32>;
@group(0) @binding(10) var<storage, read_write> best: array<i32>;
@group(0) @binding(11) var<storage, read_write> disp2: array<i32>;
@group(0) @binding(12) var<storage, read_write> disp2_cost: array<i32>;
@group(0) @binding(13) var<storage, read_write> before: array<i32>;

const MAX_COST: i32 = 32767;

fn left_at(x: u32, y: u32) -> i32 {
    let i = y * params.size.x + x;
    return i32((left[i >> 2u] >> (8u * (i & 3u))) & 0xffu);
}

fn right_at(x: u32, y: u32) -> i32 {
    let i = y * params.size.x + x;
    return i32((right[i >> 2u] >> (8u * (i & 3u))) & 0xffu);
}

fn wrap16(v: i32) -> i32 {
    return (v << 16u) >> 16u;
}

fn element_of(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

fn volume_len() -> u32 {
    return params.size.y * params.size.w * params.size.z;
}

@compute @workgroup_size(64)
fn prefilter(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = pixel_of(id, groups);
    if (p >= pixel_count()) {
        return;
    }
    let w = params.size.x;
    let h = params.size.y;
    let x = p % w;
    let y = p / w;
    let ftzero = params.sg.w;
    var l = u32(ftzero) | (u32(ftzero) << 8u);
    var r = l;
    if (x > 0u && x + 1u < w) {
        let north = u32(max(i32(y) - 1, 0));
        let south = min(y + 1u, h - 1u);
        let gl = 2 * (left_at(x + 1u, y) - left_at(x - 1u, y))
            + (left_at(x + 1u, north) - left_at(x - 1u, north))
            + (left_at(x + 1u, south) - left_at(x - 1u, south));
        let gr = 2 * (right_at(x + 1u, y) - right_at(x - 1u, y))
            + (right_at(x + 1u, north) - right_at(x - 1u, north))
            + (right_at(x + 1u, south) - right_at(x - 1u, south));
        l = u32(clamp(gl, -ftzero, ftzero) + ftzero) | (u32(left_at(x, y)) << 8u);
        r = u32(clamp(gr, -ftzero, ftzero) + ftzero) | (u32(right_at(x, y)) << 8u);
    }
    pre[p] = l;
    pre[pixel_count() + p] = r;
}

// Channel `c` (0 sobel, 1 raw) of pre-filtered pixel `x` of row `y` of
// image `image` (0 left, 1 right).
fn channel(image: u32, x: u32, y: u32, c: u32) -> i32 {
    return i32((pre[image * pixel_count() + y * params.size.x + x] >> (8u * c)) & 0xffu);
}

// The value and its half-way neighbours' range (OpenCV's BT bounds).
fn bounds(image: u32, x: u32, y: u32, c: u32) -> vec3<i32> {
    let v = channel(image, x, y, c);
    var vl = v;
    var vr = v;
    if (x > 0u) {
        vl = (v + channel(image, x - 1u, y, c)) / 2;
    }
    if (x + 1u < params.size.x) {
        vr = (v + channel(image, x + 1u, y, c)) / 2;
    }
    return vec3<i32>(v, min(min(vl, vr), v), max(max(vl, vr), v));
}

// OpenCV's calcPixelCostBT of matched column `i` and disparity index `k`.
fn pixel_cost(y: u32, i: u32, k: u32) -> i32 {
    let x = u32(params.sg.y) + i;
    let xr = u32(i32(x) - params.sg.x - i32(k));
    var total = 0;
    for (var c = 0u; c < 2u; c = c + 1u) {
        let u = bounds(0u, x, y, c);
        let v = bounds(1u, xr, y, c);
        let c0 = max(max(u.x - v.z, v.y - u.x), 0);
        let c1 = max(max(v.x - u.z, u.y - v.x), 0);
        total = total + (min(c0, c1) >> (2u * c));
    }
    return total;
}

@compute @workgroup_size(64)
fn hsum(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let e = element_of(id, groups);
    if (e >= volume_len()) {
        return;
    }
    let labels = params.size.z;
    let width1 = i32(params.size.w);
    let k = e % labels;
    let i = i32((e / labels) % params.size.w);
    let y = e / (labels * params.size.w);
    let half = params.sg.z;
    var s = 0;
    for (var t = i - half; t <= i + half; t = t + 1) {
        s = s + pixel_cost(y, u32(clamp(t, 0, width1 - 1)), k);
    }
    sums[e] = s;
}

@compute @workgroup_size(64)
fn vsum(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let e = element_of(id, groups);
    if (e >= volume_len()) {
        return;
    }
    let row = params.size.z * params.size.w;
    let y = i32(e / row);
    let rest = e % row;
    let half = params.sg.z;
    var s = 0;
    for (var t = y - half; t <= y + half; t = t + 1) {
        s = s + sums[u32(clamp(t, 0, i32(params.size.y) - 1)) * row + rest];
    }
    costs[e] = s;
}

@compute @workgroup_size(64)
fn zero_sums(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let e = element_of(id, groups);
    if (e < volume_len()) {
        sums[e] = 0;
    }
}

@compute @workgroup_size(64)
fn clamp_sums(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let e = element_of(id, groups);
    if (e < volume_len()) {
        sums[e] = clamp(sums[e], -32768, 32767);
    }
}

// The step minima: read one slot, write the next, reset the third.
var<workgroup> minima: array<atomic<i32>, 3>;

// One direction (each pixel from the pixel `(dx, dy)` before it) along
// path line `line`.
fn path(dx: i32, dy: i32, line: u32, lid: u32) {
    let w = i32(params.size.w);
    let h = i32(params.size.y);
    let labels = params.size.z;
    var count = u32(w + h - 1);
    if (dy == 0) {
        count = u32(h);
    } else if (dx == 0) {
        count = u32(w);
    }
    if (line >= count) {
        return;
    }
    var x = 0;
    var y = 0;
    let edge_x = select(w - 1, 0, dx > 0);
    let edge_y = select(h - 1, 0, dy > 0);
    if (dy == 0) {
        x = edge_x;
        y = i32(line);
    } else if (dx == 0) {
        x = i32(line);
        y = edge_y;
    } else if (i32(line) < h) {
        x = edge_x;
        y = i32(line);
    } else {
        y = edge_y;
        x = i32(line) - h + select(0, 1, dx > 0);
    }
    let stride = labels + 2u;
    let base = line * 2u * stride;
    // Both buffers a border: zero paths between the sentinels.
    for (var d = lid; d < stride; d = d + 64u) {
        var v = 0;
        if (d == 0u || d == stride - 1u) {
            v = MAX_COST;
        }
        lines[base + d] = v;
        lines[base + stride + d] = v;
    }
    if (lid == 0u) {
        atomicStore(&minima[0], 0);
        atomicStore(&minima[1], MAX_COST);
        atomicStore(&minima[2], MAX_COST);
    }
    storageBarrier();
    workgroupBarrier();
    let p1 = params.pen.x;
    let p2 = params.pen.y;
    var s = 0u;
    loop {
        if (x < 0 || x >= w || y < 0 || y >= h) {
            break;
        }
        if (lid == 0u) {
            atomicStore(&minima[(s + 2u) % 3u], MAX_COST);
        }
        let delta = wrap16(atomicLoad(&minima[s % 3u])) + p2;
        let src = base + (s & 1u) * stride;
        let dst = base + (1u - (s & 1u)) * stride;
        let at = (u32(y) * params.size.w + u32(x)) * labels;
        var lowest = MAX_COST;
        for (var d = lid; d < labels; d = d + 64u) {
            let low = lines[src + d];
            let same = lines[src + d + 1u];
            let high = lines[src + d + 2u];
            let least = min(min(same, low + p1), min(high + p1, delta));
            let value = costs[at + d] + least - delta;
            lines[dst + d + 1u] = wrap16(value);
            sums[at + d] = sums[at + d] + value;
            lowest = min(lowest, value);
        }
        atomicMin(&minima[(s + 1u) % 3u], lowest);
        storageBarrier();
        workgroupBarrier();
        x = x + dx;
        y = y + dy;
        s = s + 1u;
    }
}

@compute @workgroup_size(64)
fn path_right(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_index) lid: u32) {
    path(1, 0, wid.x, lid);
}

@compute @workgroup_size(64)
fn path_left(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_index) lid: u32) {
    path(-1, 0, wid.x, lid);
}

@compute @workgroup_size(64)
fn path_down(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_index) lid: u32) {
    path(0, 1, wid.x, lid);
}

@compute @workgroup_size(64)
fn path_up(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_index) lid: u32) {
    path(0, -1, wid.x, lid);
}

@compute @workgroup_size(64)
fn path_down_right(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_index) lid: u32) {
    path(1, 1, wid.x, lid);
}

@compute @workgroup_size(64)
fn path_down_left(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_index) lid: u32) {
    path(-1, 1, wid.x, lid);
}

@compute @workgroup_size(64)
fn path_up_right(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_index) lid: u32) {
    path(1, -1, wid.x, lid);
}

@compute @workgroup_size(64)
fn path_up_left(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_index) lid: u32) {
    path(-1, -1, wid.x, lid);
}

@compute @workgroup_size(64)
fn clear_disp(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = pixel_of(id, groups);
    if (p < pixel_count()) {
        disp[p] = params.speckle.x;
    }
}

// Per matched pixel: the least sum (the first on ties), the uniqueness
// test on the paper's sums, the sub-pixel step.
@compute @workgroup_size(64)
fn decide(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let q = element_of(id, groups);
    let width1 = params.size.w;
    if (q >= params.size.y * width1) {
        return;
    }
    let labels = params.size.z;
    let at = q * labels;
    var min_s = MAX_COST;
    var b = 0u;
    for (var d = 0u; d < labels; d = d + 1u) {
        let v = sums[at + d];
        if (v < min_s) {
            min_s = v;
            b = d;
        }
    }
    best[2u * q + 1u] = min_s;
    let offset = params.pen.w;
    let plain = (min_s + offset) * 100;
    let keep = 100 - params.pen.z;
    for (var d = 0u; d < labels; d = d + 1u) {
        if ((sums[at + d] + offset) * keep < plain && (d + 1u < b || d > b + 1u)) {
            best[2u * q] = -1;
            return;
        }
    }
    best[2u * q] = i32(b);
    var value = i32(b) * 16;
    if (b > 0u && b + 1u < labels) {
        let a = sums[at + b - 1u];
        let m = sums[at + b];
        let c = sums[at + b + 1u];
        let denom2 = max(a + c - 2 * m, 1);
        value = value + ((a - c) * 16 + denom2) / (denom2 * 2);
    }
    let y = q / width1;
    let x = q % width1 + u32(params.sg.y);
    disp[y * params.size.x + x] = value + params.sg.x * 16;
}

// Per row: the right view's best disparity per column (columns right to
// left, the first of equal sums kept), then the left-right check.
@compute @workgroup_size(64)
fn rows(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let y = pixel_of(id, groups);
    let w = params.size.x;
    if (y >= params.size.y) {
        return;
    }
    let invalid = params.speckle.x;
    let width1 = params.size.w;
    let min_x1 = u32(params.sg.y);
    let min_d = params.sg.x;
    let row = y * w;
    for (var x = 0u; x < w; x = x + 1u) {
        disp2[row + x] = invalid;
        disp2_cost[row + x] = MAX_COST;
    }
    for (var j = 0u; j < width1; j = j + 1u) {
        let i = width1 - 1u - j;
        let q = y * width1 + i;
        let b = best[2u * q];
        if (b < 0) {
            continue;
        }
        let min_s = best[2u * q + 1u];
        let x2 = i32(i + min_x1) - b - min_d;
        if (x2 >= 0 && x2 < i32(w) && disp2_cost[row + u32(x2)] > min_s) {
            disp2_cost[row + u32(x2)] = min_s;
            disp2[row + u32(x2)] = b + min_d;
        }
    }
    let limit = params.lr.x;
    for (var x = min_x1; x < min_x1 + width1; x = x + 1u) {
        let d1 = disp[row + x];
        if (d1 == invalid) {
            continue;
        }
        let low = d1 >> 4u;
        let high = (d1 + 15) >> 4u;
        let xl = i32(x) - low;
        let xh = i32(x) - high;
        var bad_low = false;
        if (xl >= 0 && xl < i32(w)) {
            let other = disp2[row + u32(xl)];
            bad_low = other >= min_d && abs(other - low) > limit;
        }
        var bad_high = false;
        if (xh >= 0 && xh < i32(w)) {
            let other = disp2[row + u32(xh)];
            bad_high = other >= min_d && abs(other - high) > limit;
        }
        if (bad_low && bad_high) {
            disp[row + x] = invalid;
        }
    }
}

@compute @workgroup_size(64)
fn keep_before(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = pixel_of(id, groups);
    if (p < pixel_count()) {
        before[p] = disp[p];
    }
}

// OpenCV's medianBlur(3): the median of the 3x3 neighbourhood, edges
// replicated.
@compute @workgroup_size(64)
fn median(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = pixel_of(id, groups);
    if (p >= pixel_count()) {
        return;
    }
    let w = i32(params.size.x);
    let h = i32(params.size.y);
    let x = i32(p) % w;
    let y = i32(p) / w;
    var v: array<i32, 9>;
    for (var j = 0; j < 3; j = j + 1) {
        let ry = clamp(y + j - 1, 0, h - 1);
        for (var i = 0; i < 3; i = i + 1) {
            let cx = clamp(x + i - 1, 0, w - 1);
            v[j * 3 + i] = before[ry * w + cx];
        }
    }
    for (var i = 1; i < 9; i = i + 1) {
        let t = v[i];
        var j = i - 1;
        while (j >= 0 && v[j] > t) {
            v[j + 1] = v[j];
            j = j - 1;
        }
        v[j + 1] = t;
    }
    disp[p] = v[4];
}
