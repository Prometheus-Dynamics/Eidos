// `depth.stereo_block_matching` (eidos_depth::StereoBm, OpenCV's
// `StereoBM`), after stereo_common.wgsl. All integer, so the disparities
// are the CPU's exactly.
//
// xsobel / norm_rows + norm_cols: the pre-filter of both images, one
// invocation per pixel (the CPU's running sums are boxes with clamped
// rows and columns). clear: every disparity filtered and every cost the
// largest. match: one 64-lane workgroup per row and 64 pixels of the
// valid range; per disparity (largest first) the block's column sums go to
// workgroup memory and each lane sums its block, keeping the least cost,
// its neighbours (for the sub-pixel step) and the four least costs (the
// least one more than one disparity away from the best is among them, for
// the uniqueness test). validate: the left-right check, one invocation per
// row. Then the speckle filter.
//
// Slots (binding = slot + 1) after the common ones: 3 left, 4 right (bytes
// packed four a word), 5 and 6 the pre-filtered left and right, 7 and 8
// the normalized pre-filter's row sums, 9 the costs, 10 and 11 the
// right view's disparity and cost per column (per row).

struct Params {
    // width, height, disparities, block size
    size: vec4<u32>,
    // filtered value, largest speckle, speckle range, 0
    speckle: vec4<i32>,
    // min disparity, pre-filter cap, texture threshold, uniqueness ratio
    bm: vec4<i32>,
    // valid x range, valid y range
    roi: vec4<u32>,
    // pre-filter size, scale g, scale s, disp12 max diff
    norm: vec4<i32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(4) var<storage, read> left: array<u32>;
@group(0) @binding(5) var<storage, read> right: array<u32>;
@group(0) @binding(6) var<storage, read_write> pre_left: array<u32>;
@group(0) @binding(7) var<storage, read_write> pre_right: array<u32>;
@group(0) @binding(8) var<storage, read_write> rows_left: array<u32>;
@group(0) @binding(9) var<storage, read_write> rows_right: array<u32>;
@group(0) @binding(10) var<storage, read_write> cost: array<u32>;
@group(0) @binding(11) var<storage, read_write> disp2: array<i32>;
@group(0) @binding(12) var<storage, read_write> disp2_cost: array<u32>;

const LARGEST: u32 = 0xffffffffu;

fn left_at(x: u32, y: u32) -> i32 {
    let i = y * params.size.x + x;
    return i32((left[i >> 2u] >> (8u * (i & 3u))) & 0xffu);
}

fn right_at(x: u32, y: u32) -> i32 {
    let i = y * params.size.x + x;
    return i32((right[i >> 2u] >> (8u * (i & 3u))) & 0xffu);
}

fn clip(v: i32) -> u32 {
    let cap = params.bm.y;
    return u32(clamp(v, -cap, cap) + cap);
}

// OpenCV's prefilterXSobel: rows in pairs (the row above the first is row
// 1, the row below the last of a pair at the bottom is the row above it),
// the first and last column and the last row of an odd height `cap`.
@compute @workgroup_size(64)
fn xsobel(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = pixel_of(id, groups);
    if (p >= pixel_count()) {
        return;
    }
    let w = params.size.x;
    let h = params.size.y;
    let x = p % w;
    let y = p / w;
    var l = u32(params.bm.y);
    var r = l;
    let even = (y & 1u) == 0u;
    if (x > 0u && x + 1u < w && !(even && y + 1u >= h)) {
        var up = y - 1u;
        if (y == 0u) {
            up = 1u;
        }
        var down = y + 1u;
        if (!even && y + 1u >= h) {
            down = y - 1u;
        }
        let gl = (left_at(x + 1u, up) - left_at(x - 1u, up))
            + 2 * (left_at(x + 1u, y) - left_at(x - 1u, y))
            + (left_at(x + 1u, down) - left_at(x - 1u, down));
        let gr = (right_at(x + 1u, up) - right_at(x - 1u, up))
            + 2 * (right_at(x + 1u, y) - right_at(x - 1u, y))
            + (right_at(x + 1u, down) - right_at(x - 1u, down));
        l = clip(gl);
        r = clip(gr);
    }
    pre_left[p] = l;
    pre_right[p] = r;
}

fn row_clamp(y: i32) -> u32 {
    return u32(clamp(y, 0, i32(params.size.y) - 1));
}

fn col_clamp(x: i32) -> u32 {
    return u32(clamp(x, 0, i32(params.size.x) - 1));
}

// The normalized pre-filter's column sums over `size` rows (clamped).
@compute @workgroup_size(64)
fn norm_rows(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = pixel_of(id, groups);
    if (p >= pixel_count()) {
        return;
    }
    let w = params.size.x;
    let x = p % w;
    let y = i32(p / w);
    let half = params.norm.x / 2;
    var l = 0u;
    var r = 0u;
    for (var s = y - half; s <= y + half; s = s + 1) {
        l = l + u32(left_at(x, row_clamp(s)));
        r = r + u32(right_at(x, row_clamp(s)));
    }
    rows_left[p] = l;
    rows_right[p] = r;
}

// OpenCV's prefilterNorm: the centre (weight 4) and its 4-neighbours
// against the `size` box, in fixed point.
@compute @workgroup_size(64)
fn norm_cols(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = pixel_of(id, groups);
    if (p >= pixel_count()) {
        return;
    }
    let w = params.size.x;
    let x = i32(p % w);
    let y = p / w;
    let half = params.norm.x / 2;
    var sl = 0;
    var sr = 0;
    for (var i = x - half; i <= x + half; i = i + 1) {
        sl = sl + i32(rows_left[y * w + col_clamp(i)]);
        sr = sr + i32(rows_right[y * w + col_clamp(i)]);
    }
    let xc = u32(x);
    let xl = col_clamp(x - 1);
    let xr = col_clamp(x + 1);
    let yu = row_clamp(i32(y) - 1);
    let yd = row_clamp(i32(y) + 1);
    let cl = left_at(xc, y) * 4 + left_at(xl, y) + left_at(xr, y) + left_at(xc, yu) + left_at(xc, yd);
    let cr = right_at(xc, y) * 4 + right_at(xl, y) + right_at(xr, y) + right_at(xc, yu) + right_at(xc, yd);
    pre_left[p] = clip((cl * params.norm.y - sl * params.norm.z) >> 10u);
    pre_right[p] = clip((cr * params.norm.y - sr * params.norm.z) >> 10u);
}

@compute @workgroup_size(64)
fn clear(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = pixel_of(id, groups);
    if (p >= pixel_count()) {
        return;
    }
    disp[p] = params.speckle.x;
    cost[p] = LARGEST;
}

// Column sums of the workgroup's block columns (64 pixels plus the block).
var<workgroup> columns: array<u32, 320>;

fn absdiff(a: u32, b: u32) -> u32 {
    return select(b - a, a - b, a > b);
}

@compute @workgroup_size(64)
fn block_match(
    @builtin(workgroup_id) wid: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
    @builtin(local_invocation_index) lid: u32,
) {
    let w = params.size.x;
    let ndisp = params.size.z;
    let side = params.size.w;
    let half = side / 2u;
    let x_min = params.roi.x;
    let x_max = params.roi.y;
    let tiles = (x_max - x_min + 63u) / 64u;
    let t = wid.x + wid.y * groups.x;
    let y = params.roi.z + t / tiles;
    if (y >= params.roi.w) {
        return;
    }
    let x0 = x_min + (t % tiles) * 64u;
    let x = x0 + lid;
    let live = x < x_max;
    let first = x0 - half;
    let ncols = min(64u + side - 1u, w - first);
    let cap = u32(params.bm.y);
    let min_d = u32(params.bm.x);

    // The texture: the left block's sum of |pre-filtered - cap|.
    for (var k = lid; k < ncols; k = k + 64u) {
        var s = 0u;
        for (var r = y - half; r <= y + half; r = r + 1u) {
            s = s + absdiff(pre_left[r * w + first + k], cap);
        }
        columns[k] = s;
    }
    workgroupBarrier();
    var texture_sum = 0u;
    if (live) {
        for (var k = 0u; k < side; k = k + 1u) {
            texture_sum = texture_sum + columns[lid + k];
        }
    }
    workgroupBarrier();

    var min_sad = LARGEST;
    var mind = 0u;
    var prev = 0u;
    var below = 0u;
    var above = 0u;
    // The four least costs and their internal indices.
    var low_v = vec4<u32>(LARGEST);
    var low_i = vec4<u32>(LARGEST);
    for (var i = 0u; i < ndisp; i = i + 1u) {
        let d = min_d + ndisp - 1u - i;
        for (var k = lid; k < ncols; k = k + 64u) {
            let c = first + k;
            var s = 0u;
            for (var r = y - half; r <= y + half; r = r + 1u) {
                s = s + absdiff(pre_left[r * w + c], pre_right[r * w + c - d]);
            }
            columns[k] = s;
        }
        workgroupBarrier();
        if (live) {
            var sad = 0u;
            for (var k = 0u; k < side; k = k + 1u) {
                sad = sad + columns[lid + k];
            }
            if (i > 0u && mind == i - 1u) {
                above = sad;
            }
            if (sad < min_sad) {
                min_sad = sad;
                mind = i;
                below = prev;
            }
            prev = sad;
            // Insertion into the four least.
            if (sad < low_v.w) {
                var v = sad;
                var j = i;
                for (var q = 0u; q < 4u; q = q + 1u) {
                    if (v < low_v[q]) {
                        let tv = low_v[q];
                        let tj = low_i[q];
                        low_v[q] = v;
                        low_i[q] = j;
                        v = tv;
                        j = tj;
                    }
                }
            }
        }
        workgroupBarrier();
    }
    if (!live) {
        return;
    }
    if (i32(texture_sum) < params.bm.z) {
        return;
    }
    if (params.bm.w > 0) {
        let thresh = min_sad + (min_sad * u32(params.bm.w) / 100u);
        for (var q = 0u; q < 4u; q = q + 1u) {
            let j = low_i[q];
            if (j != LARGEST && (j + 1u < mind || j > mind + 1u) && low_v[q] <= thresh) {
                return;
            }
        }
    }
    // The CPU's mirrors at the ends of the internal order.
    if (mind == 0u) {
        below = above;
    }
    if (mind == ndisp - 1u) {
        above = below;
    }
    let pp = i32(above);
    let n = i32(below);
    let dd = pp + n - 2 * i32(min_sad) + abs(pp - n);
    let v1 = i32(ndisp) - i32(mind) - 1 + params.bm.x;
    var frac = 0;
    if (dd != 0) {
        frac = (pp - n) * 256 / dd;
    }
    let at = y * w + x;
    disp[at] = (v1 * 256 + frac + 15) >> 4u;
    cost[at] = min_sad;
}

// OpenCV's validateDisparity, one invocation per row: the right view's
// disparity per column is the left pixel of least cost mapped there (the
// first in x on ties); a left disparity that disagrees with it at both
// roundings is rejected.
@compute @workgroup_size(64)
fn validate(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let y = pixel_of(id, groups);
    let w = params.size.x;
    if (y >= params.size.y) {
        return;
    }
    let invalid = params.speckle.x;
    let row = y * w;
    for (var x = 0u; x < w; x = x + 1u) {
        disp2[row + x] = invalid;
        disp2_cost[row + x] = LARGEST;
    }
    let min_x1 = u32(params.bm.x) + params.size.z;
    for (var x = min_x1; x < w; x = x + 1u) {
        let d = disp[row + x];
        if (d == invalid) {
            continue;
        }
        let x2 = i32(x) - ((d + 8) >> 4u);
        if (x2 >= 0 && x2 < i32(w) && disp2_cost[row + u32(x2)] > cost[row + x]) {
            disp2_cost[row + u32(x2)] = cost[row + x];
            disp2[row + u32(x2)] = d;
        }
    }
    let limit = params.norm.w * 16;
    for (var x = min_x1; x < w; x = x + 1u) {
        let d = disp[row + x];
        if (d == invalid) {
            continue;
        }
        let d0 = d >> 4u;
        let d1 = (d + 15) >> 4u;
        let x0 = i32(x) - d0;
        let x1 = i32(x) - d1;
        var bad0 = false;
        if (x0 >= 0 && x0 < i32(w)) {
            let other = disp2[row + u32(x0)];
            bad0 = other > invalid && abs(other - d) > limit;
        }
        var bad1 = false;
        if (x1 >= 0 && x1 < i32(w)) {
            let other = disp2[row + u32(x1)];
            bad1 = other > invalid && abs(other - d) > limit;
        }
        if (bad0 && bad1) {
            disp[row + x] = invalid;
        }
    }
}
