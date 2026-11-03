// The plane sweep of `eidos_depth::PlaneSweep` on the GPU: one level (the
// coarse pass or the fine sweep, its warp grid projected in f64 on the CPU)
// of `Warp` census costs, the semi-global
// aggregation over four paths, the pick of each pixel's best plane over the
// families, and the check that a neighbour sees the point. The values are
// the CPU sweep's, rule for rule; only the warp and the projection run in
// f32 rather than f64 (a few 1/256 pixel steps of the warp differ).
//
// The grey images are read through `grey_at` only, which the layout snippet
// prepended to this source defines (packed u32 buffers today), so a texture
// layout is a different snippet, not a rewrite.
//
// Portable to V3D and Mali: packed u32 data, no subgroups, no atomics, no
// 64-bit integers, at most 256 invocations and 16 KiB of workgroup memory
// (the cost kernel uses 4.3 KiB, the aggregation 4 KiB), at most 5 storage
// buffers per entry point. The tile bands are the CPU's (exactly its
// `plane_tiles`, in f64), uploaded.

struct Level {
    width: u32,
    height: u32,
    planes: u32,
    views: u32,
    min_views: u32,
    census_radius: u32,
    cost_radius: u32,
    bits: u32,
    p1: i32,
    p2: i32,
    row_words: u32,
    image_bytes: u32,
    grid_step: u32,
    plane_step: u32,
    gw: u32,
    gh: u32,
    controls: u32,
    tiles_x: u32,
    tiles_y: u32,
    // Planes either side of the coarse depth a tile searches; 0xffffffff:
    // every plane (no coarse pass).
    band: u32,
    coarse_w: u32,
    coarse_h: u32,
    // 0: least aggregated cost; 1: largest margin.
    combine: u32,
    // The box sum's largest value (the cost scale's divisor when above 255).
    cost_max: u32,
    far: f32,
    near: f32,
    min_margin: f32,
    path_count: u32,
    normal: vec4<f32>,
    // Tiles per row of the tile bands (padded for a texture copy); the cost
    // layout (0: planes of packed pixels, 1: the fragment passes' atlas of
    // a cell per group of four planes, a plane a byte); texels per row of
    // that atlas, and its cells per row.
    tiles_stride: u32,
    cost_grouped: u32,
    cost_row: u32,
    atlas_cols: u32,
}

struct Camera {
    // fx, fy, cx, cy
    k: vec4<f32>,
    // skew, lens (0 pinhole, 1 fisheye)
    k2: vec4<f32>,
    // k1, k2, k3, k4
    d0: vec4<f32>,
    // k5, k6, p1, p2
    d1: vec4<f32>,
    // Per neighbour view, neighbour-from-reference: three rows of
    // (rotation row, translation).
    poses: array<vec4<f32>, 48>,
}

const INVALID: f32 = -1.0e30;
const UNSEEN: f32 = 3.0e38;
const MAX_COST: i32 = 32767;
const TILE: u32 = 16u;
const MAX_LABELS: u32 = 512u;

@group(0) @binding(0) var<uniform> level: Level;
@group(0) @binding(1) var<uniform> camera: Camera;
// binding 2: the grey images (see the layout snippet).
@group(0) @binding(3) var<storage, read> rays: array<vec2<f32>>;
@group(0) @binding(4) var<storage, read_write> grids: array<vec2<f32>>;
@group(0) @binding(5) var<storage, read_write> tiles: array<vec2<f32>>;
@group(0) @binding(6) var<storage, read_write> refcen: array<vec2<u32>>;
@group(0) @binding(7) var<storage, read_write> cost: array<u32>;
@group(0) @binding(8) var<storage, read_write> sums: array<i32>;
@group(0) @binding(9) var<storage, read_write> cand: array<vec4<f32>>;
@group(0) @binding(10) var<storage, read_write> out: array<u32>;

// ------------------------------------------------------------ shared rules

fn ray_valid(r: vec2<f32>) -> bool {
    return r.x > -1.0e29;
}

fn inverse_depth(index: f32) -> f32 {
    return level.far + (level.near - level.far) * index / f32(level.planes - 1u);
}

// The neighbour-from-reference transform of view `v` applied to `p`.
fn to_view(v: u32, p: vec3<f32>) -> vec3<f32> {
    let r0 = camera.poses[3u * v];
    let r1 = camera.poses[3u * v + 1u];
    let r2 = camera.poses[3u * v + 2u];
    return vec3<f32>(
        r0.x * p.x + r0.y * p.y + r0.z * p.z + r0.w,
        r1.x * p.x + r1.y * p.y + r1.z * p.z + r1.w,
        r2.x * p.x + r2.y * p.y + r2.z * p.z + r2.w,
    );
}

// The pixel of a camera-frame point through the lens, or INVALID.
fn project(p: vec3<f32>) -> vec2<f32> {
    if (!(p.z > 1.0e-9)) {
        return vec2<f32>(INVALID);
    }
    let x = p.x / p.z;
    let y = p.y / p.z;
    var dx = x;
    var dy = y;
    if (camera.k2.y > 0.5) {
        let r = sqrt(x * x + y * y);
        if (r > 1.0e-12) {
            let theta = atan(r);
            let t2 = theta * theta;
            let t4 = t2 * t2;
            let t6 = t4 * t2;
            let t8 = t4 * t4;
            let theta_d = theta * (1.0 + camera.d0.x * t2 + camera.d0.y * t4 + camera.d0.z * t6 + camera.d0.w * t8);
            let s = theta_d / r;
            dx = x * s;
            dy = y * s;
        }
    } else {
        let r2 = x * x + y * y;
        let r4 = r2 * r2;
        let r6 = r4 * r2;
        let num = 1.0 + camera.d0.x * r2 + camera.d0.y * r4 + camera.d0.z * r6;
        let den = 1.0 + camera.d0.w * r2 + camera.d1.x * r4 + camera.d1.y * r6;
        var radial = num;
        if (abs(den) > 1.0e-12) {
            radial = num / den;
        }
        let xy2 = 2.0 * x * y;
        dx = x * radial + camera.d1.z * xy2 + camera.d1.w * (r2 + 2.0 * x * x);
        dy = y * radial + camera.d1.z * (r2 + 2.0 * y * y) + camera.d1.w * xy2;
    }
    let u = camera.k.x * dx + camera.k2.x * dy + camera.k.z;
    let v = camera.k.y * dy + camera.k.w;
    if (abs(u) > 1.0e20 || abs(v) > 1.0e20) {
        return vec2<f32>(INVALID);
    }
    return vec2<f32>(u, v);
}

fn clamp_x(x: i32) -> u32 {
    return u32(clamp(x, 0, i32(level.width) - 1));
}

fn clamp_y(y: i32) -> u32 {
    return u32(clamp(y, 0, i32(level.height) - 1));
}

// The bilinear sample of view image `image` at (x, y), in the CPU sweep's
// 8-bit fixed point (`sample_raw`).
fn sample(image: u32, px: f32, py: f32) -> u32 {
    let xi = u32(px * 256.0);
    let yi = u32(py * 256.0);
    var x0 = xi >> 8u;
    var fx = xi & 255u;
    var y0 = yi >> 8u;
    var fy = yi & 255u;
    if (x0 + 1u >= level.width) {
        x0 = level.width - 2u;
        fx = 256u;
    }
    if (y0 + 1u >= level.height) {
        y0 = level.height - 2u;
        fy = 256u;
    }
    let top = grey_at(image, x0, y0) * (256u - fx) + grey_at(image, x0 + 1u, y0) * fx;
    let bottom = grey_at(image, x0, y0 + 1u) * (256u - fx) + grey_at(image, x0 + 1u, y0 + 1u) * fx;
    return (top * (256u - fy) + bottom * fy + 32768u) >> 16u;
}

// The grid node index along an axis of `len` pixels: every `step`-th pixel
// and the last one.
fn node_at(i: u32, len: u32) -> u32 {
    return min(i * level.grid_step, len - 1u);
}

// The cell of pixel `p` on an axis with `count` nodes.
fn cell_of(p: u32, count: u32) -> u32 {
    return min(p / level.grid_step, count - 2u);
}

// The fragment passes' cost atlas: a cell per group of `cost_grouped`
// planes (four, or sixteen packed), a byte a plane; the word holding plane
// `d`'s byte and the three planes after it in its group of four.
fn cost_word(d: u32, x: u32, y: u32) -> u32 {
    let gp = level.cost_grouped;
    let g = d / gp;
    let ax = (g % level.atlas_cols) * level.width + x;
    let ay = (g / level.atlas_cols) * level.height + y;
    return cost[ay * level.cost_row + ax * (gp / 4u) + (d % gp) / 4u];
}

fn cost_at(d: u32, x: u32, y: u32) -> u32 {
    if (level.cost_grouped != 0u) {
        return (cost_word(d, x, y) >> ((d & 3u) * 8u)) & 255u;
    }
    let word = cost[(d * level.height + y) * level.row_words + (x >> 2u)];
    return (word >> ((x & 3u) * 8u)) & 255u;
}

fn band_of(t: u32) -> vec2<i32> {
    return vec2<i32>(tiles[t]);
}

fn tile_of(x: u32, y: u32) -> u32 {
    return (y / TILE) * level.tiles_stride + x / TILE;
}

// ------------------------------------------------------ the reference census

// The census of the reference image (image 0): bit `p` set where the `p`-th
// window neighbour (rows, then columns, the centre skipped) is darker than
// the centre; the border replicated.
@compute @workgroup_size(64)
fn census_ref(@builtin(global_invocation_id) gid: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = gid.x + gid.y * groups.x * 64u;
    if (i >= level.width * level.height) {
        return;
    }
    let x = i32(i % level.width);
    let y = i32(i / level.width);
    let c = grey_at(0u, u32(x), u32(y));
    let r = i32(level.census_radius);
    var lo = 0u;
    var hi = 0u;
    var bit = 0u;
    for (var dy = -r; dy <= r; dy++) {
        for (var dx = -r; dx <= r; dx++) {
            if (dx == 0 && dy == 0) {
                continue;
            }
            let n = grey_at(0u, clamp_x(x + dx), clamp_y(y + dy));
            if (n < c) {
                if (bit < 32u) {
                    lo |= 1u << bit;
                } else {
                    hi |= 1u << (bit - 32u);
                }
            }
            bit++;
        }
    }
    refcen[i] = vec2<u32>(lo, hi);
}

// --------------------------------------------------------------- the costs

// Warped view samples of the tile and its border (census and box radius):
// the sample in the low byte, bit 8 set where the view sees the pixel.
var<workgroup> warped_s: array<u32, 676>;
// Census distances of the tile and its box border.
var<workgroup> dist_s: array<u32, 400>;
var<workgroup> cost_s: array<u32, 256>;

// The warp of pixel (x, y) into view `v` at plane `d` (between the control
// planes `c` and `c + 1`, `t` of the way): the grids blended in the plane,
// then down the column, then along the row, as the CPU sweep does.
fn warp_at(v: u32, c: u32, t: f32, x: u32, y: u32) -> vec2<f32> {
    let i = cell_of(x, level.gw);
    let j = cell_of(y, level.gh);
    let cx0 = node_at(i, level.width);
    let cx1 = node_at(i + 1u, level.width);
    let cy0 = node_at(j, level.height);
    let cy1 = node_at(j + 1u, level.height);
    let ty = select(0.0, f32(y - cy0) / f32(cy1 - cy0), cy1 > cy0);
    let base = v * level.controls * level.gw * level.gh;
    let lower = base + c * level.gw * level.gh;
    let upper = base + min(c + 1u, level.controls - 1u) * level.gw * level.gh;
    let a00 = grids[lower + j * level.gw + i];
    let a10 = grids[lower + j * level.gw + i + 1u];
    let a01 = grids[lower + (j + 1u) * level.gw + i];
    let a11 = grids[lower + (j + 1u) * level.gw + i + 1u];
    let b00 = grids[upper + j * level.gw + i];
    let b10 = grids[upper + j * level.gw + i + 1u];
    let b01 = grids[upper + (j + 1u) * level.gw + i];
    let b11 = grids[upper + (j + 1u) * level.gw + i + 1u];
    let worst = min(min(min(a00.x, a10.x), min(a01.x, a11.x)), min(min(b00.x, b10.x), min(b01.x, b11.x)));
    if (worst < -1.0e29) {
        return vec2<f32>(INVALID);
    }
    let m00 = a00 + (b00 - a00) * t;
    let m10 = a10 + (b10 - a10) * t;
    let m01 = a01 + (b01 - a01) * t;
    let m11 = a11 + (b11 - a11) * t;
    let left = m00 + (m01 - m00) * ty;
    let right = m10 + (m11 - m10) * ty;
    let span = f32(max(cx1 - cx0, 1u));
    let step = (right - left) / span;
    return left + step * f32(x - cx0);
}

// The cost of every pixel of a tile at plane `wg.z`, when the plane is in
// the tile's band: per neighbour, the census distance of the warped view
// against the reference, box-summed and scaled to 0..255, averaged over the
// views that see the pixel (all of them: the GPU sweep keeps every view).
@compute @workgroup_size(16, 16)
fn costs(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) lid: u32,
         @builtin(local_invocation_id) local: vec3<u32>) {
    let d = wg.z;
    let band = band_of(wg.y * level.tiles_stride + wg.x);
    if (i32(d) < band.x || i32(d) > band.y) {
        return;
    }
    let step = level.plane_step;
    let c = select((d - 1u) / step, 0u, d == 0u);
    let lower_plane = c * step;
    let upper_plane = min(lower_plane + step, level.planes - 1u);
    let t = select(0.0, f32(d - lower_plane) / f32(upper_plane - lower_plane), upper_plane > lower_plane);
    let cr = i32(level.cost_radius);
    let rr = cr + i32(level.census_radius);
    let side = 16 + 2 * rr;
    let dside = 16 + 2 * cr;
    let x0 = i32(wg.x * TILE);
    let y0 = i32(wg.y * TILE);
    let px = x0 + i32(local.x);
    let py = y0 + i32(local.y);
    let inside = px < i32(level.width) && py < i32(level.height);
    let max_x = f32(level.width - 1u);
    let max_y = f32(level.height - 1u);
    var count = 0u;
    var total = 0u;
    let r = i32(level.census_radius);
    for (var v = 0u; v < level.views; v++) {
        // The warped samples of the tile and its census and box border, each
        // at its clamped pixel (the CPU's replicated border).
        for (var k = i32(lid); k < side * side; k += 256) {
            let x = clamp_x(x0 - rr + k % side);
            let y = clamp_y(y0 - rr + k / side);
            let at = warp_at(v, c, t, x, y);
            var value = 0u;
            if (at.x >= 0.0 && at.y >= 0.0 && at.x <= max_x && at.y <= max_y) {
                value = sample(v + 1u, at.x, at.y) | 256u;
            }
            warped_s[k] = value;
        }
        workgroupBarrier();
        // The census distances of the tile and its box border.
        for (var k = i32(lid); k < dside * dside; k += 256) {
            let qx = i32(clamp_x(x0 - cr + k % dside));
            let qy = i32(clamp_y(y0 - cr + k / dside));
            let sx = qx - (x0 - rr);
            let sy = qy - (y0 - rr);
            let centre = warped_s[sy * side + sx];
            var dist = level.bits;
            if ((centre & 256u) != 0u) {
                let cv = centre & 255u;
                var lo = 0u;
                var hi = 0u;
                var bit = 0u;
                for (var dy = -r; dy <= r; dy++) {
                    for (var dx = -r; dx <= r; dx++) {
                        if (dx == 0 && dy == 0) {
                            continue;
                        }
                        let n = warped_s[(sy + dy) * side + sx + dx] & 255u;
                        if (n < cv) {
                            if (bit < 32u) {
                                lo |= 1u << bit;
                            } else {
                                hi |= 1u << (bit - 32u);
                            }
                        }
                        bit++;
                    }
                }
                let rc = refcen[u32(qy) * level.width + u32(qx)];
                dist = countOneBits(lo ^ rc.x) + countOneBits(hi ^ rc.y);
            }
            dist_s[k] = dist;
        }
        workgroupBarrier();
        if (inside) {
            var sum = 0u;
            for (var by = 0; by <= 2 * cr; by++) {
                for (var bx = 0; bx <= 2 * cr; bx++) {
                    sum += dist_s[(i32(local.y) + by) * dside + i32(local.x) + bx];
                }
            }
            let own = warped_s[(i32(local.y) + rr) * side + i32(local.x) + rr];
            if ((own & 256u) != 0u) {
                count++;
                if (level.cost_max > 255u) {
                    total += (sum * 255u + level.cost_max / 2u) / level.cost_max;
                } else {
                    total += sum;
                }
            }
        }
        workgroupBarrier();
    }
    var value = 255u;
    if (inside && count >= max(level.min_views, 1u)) {
        let rounded = total + count / 2u;
        var mean = rounded;
        if (count == 2u) {
            mean = rounded >> 1u;
        } else if (count > 2u) {
            mean = rounded / count;
        }
        value = min(mean, 255u);
    }
    cost_s[lid] = value;
    workgroupBarrier();
    // Four pixels to a word: one writer per word.
    if (lid < 64u) {
        let row = lid / 4u;
        let w = lid % 4u;
        let y = u32(y0) + row;
        let word = u32(x0) / 4u + w;
        if (y < level.height && word < level.row_words) {
            let b = row * 16u + w * 4u;
            let packed = cost_s[b] | (cost_s[b + 1u] << 8u) | (cost_s[b + 2u] << 16u) | (cost_s[b + 3u] << 24u);
            cost[(d * level.height + y) * level.row_words + word] = packed;
        }
    }
}

// --------------------------------------------------------- the aggregation

// The path values of the previous and the current pixel, by absolute label.
var<workgroup> path_s: array<i32, 1024>;

// One path direction of the semi-global aggregation along line `line`:
// `horizontal` lines are rows, scanned left to right when `forward`; others
// are columns, scanned top to bottom when `forward`. `first` stores the
// path values into `sums`, the other directions add to them. The windows
// are the tiles' bands (labels outside a pixel's window are MAX_COST), and
// a path starts afresh at the line's start (zeros: C - P2) and after a
// pixel with no window (C).
fn aggregate(line: u32, lid: u32, horizontal: bool, forward: bool, first: bool) {
    let len = select(level.height, level.width, horizontal);
    let planes = level.planes;
    var prev_min = 0;
    var prev_has = false;
    for (var s = 0u; s < len; s++) {
        let along = select(len - 1u - s, s, forward);
        let x = select(line, along, horizontal);
        let y = select(along, line, horizontal);
        let band = band_of(tile_of(x, y));
        let cur = (s & 1u) * MAX_LABELS;
        let prv = MAX_LABELS - cur;
        let has = band.x <= band.y;
        let start = s == 0u;
        let delta = select(prev_min, 0, start) + level.p2;
        let p = y * level.width + x;
        for (var d = lid; d < planes; d += 64u) {
            var value = MAX_COST;
            let di = i32(d);
            if (has && di >= band.x && di <= band.y) {
                var same = MAX_COST;
                var lower = MAX_COST;
                var upper = MAX_COST;
                if (start) {
                    // The border: zero paths on this pixel's own window.
                    same = 0;
                    if (di - 1 >= band.x) {
                        lower = 0;
                    }
                    if (di + 1 <= band.y) {
                        upper = 0;
                    }
                } else if (prev_has) {
                    same = path_s[prv + d];
                    if (d > 0u) {
                        lower = path_s[prv + d - 1u];
                    }
                    if (d + 1u < planes) {
                        upper = path_s[prv + d + 1u];
                    }
                }
                let best = min(min(same, lower + level.p1), min(upper + level.p1, delta));
                value = i32(cost_at(d, x, y)) + best - delta;
                let at = p * planes + d;
                if (first) {
                    sums[at] = value;
                } else {
                    sums[at] = sums[at] + value;
                }
            }
            path_s[cur + d] = value;
        }
        workgroupBarrier();
        if (has) {
            var m = MAX_COST;
            for (var d = band.x; d <= band.y; d++) {
                m = min(m, path_s[cur + u32(d)]);
            }
            prev_min = m;
        } else {
            prev_min = 0;
        }
        prev_has = has;
    }
}

@compute @workgroup_size(64)
fn sgm_left(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) lid: u32) {
    aggregate(wg.x, lid, true, true, true);
}

@compute @workgroup_size(64)
fn sgm_right(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) lid: u32) {
    aggregate(wg.x, lid, true, false, false);
}

@compute @workgroup_size(64)
fn sgm_down(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) lid: u32) {
    aggregate(wg.x, lid, false, true, false);
}

@compute @workgroup_size(64)
fn sgm_up(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) lid: u32) {
    aggregate(wg.x, lid, false, false, false);
}

// ------------------------------------------- the aggregation, by lines

// The labels a line invocation keeps per pixel: the level's planes (the
// source is specialised to the sweep's plane count).
const LINE_LABELS: u32 = 512u;

// The parts of `sums` the paths are kept in until the pick (the source is
// specialised to the kernel's): 1 when each path adds to the one before,
// 2 or 4 when the paths run at once, each into its own part (`sgm_pair_*`,
// `sgm_quad`), the pick adding the parts. Integer sums: the same values.
const SUM_PARTS: u32 = 1u;

// The elements of one part of `sums`.
fn part_stride() -> u32 {
    return level.width * level.height * level.planes;
}

// The aggregated cost at flat index `i` (pixel * planes + label).
fn sum_at(i: u32) -> i32 {
    var s = sums[i];
    for (var k = 1u; k < SUM_PARTS; k++) {
        s = s + sums[i + k * part_stride()];
    }
    return s;
}

// The path values of the previous and the current pixel, relative to each
// one's window (`lo` its first label), in private memory: ping-pong halves.
var<private> line_path: array<i32, 2u * LINE_LABELS>;

// One path direction of the aggregation over one whole line in one
// invocation, the path values in private memory: the same values as
// `aggregate`, with no workgroup memory and no barrier (V3D's shared memory
// is general memory, and a barrier per pixel serialises the line).
// `part` is the part of `sums` the path goes to (0 unless the paths run at
// once).
fn aggregate_line(line: u32, horizontal: bool, forward: bool, first: bool, part: u32) {
    let base = part * part_stride();
    let len = select(level.height, level.width, horizontal);
    var prev_min = 0;
    var prev_has = false;
    var prev_lo = 0;
    var prev_hi = -1;
    for (var s = 0u; s < len; s++) {
        let along = select(len - 1u - s, s, forward);
        let x = select(line, along, horizontal);
        let y = select(along, line, horizontal);
        let band = band_of(tile_of(x, y));
        let cur = (s & 1u) * LINE_LABELS;
        let prv = LINE_LABELS - cur;
        let has = band.x <= band.y;
        if (!has) {
            prev_min = 0;
            prev_has = false;
            continue;
        }
        let start = s == 0u;
        let delta = select(prev_min, 0, start) + level.p2;
        let p = y * level.width + x;
        // The previous pixel's path values at d - 1, d and d + 1, slid along
        // the labels (one private read a label), and the costs a word of
        // four planes at a time.
        let reads = !start && prev_has;
        var lower = MAX_COST;
        var same = MAX_COST;
        if (reads && band.x - 1 >= prev_lo && band.x - 1 <= prev_hi) {
            lower = line_path[prv + u32(band.x - 1 - prev_lo)];
        }
        if (reads && band.x >= prev_lo && band.x <= prev_hi) {
            same = line_path[prv + u32(band.x - prev_lo)];
        }
        var word_of = 0xffffffffu;
        var word = 0u;
        var m = MAX_COST;
        for (var d = band.x; d <= band.y; d++) {
            var upper = MAX_COST;
            if (reads && d + 1 >= prev_lo && d + 1 <= prev_hi) {
                upper = line_path[prv + u32(d + 1 - prev_lo)];
            }
            var b = 0;
            if (start) {
                // The border: zero paths on this pixel's own window.
                let lo = select(MAX_COST, 0, d - 1 >= band.x);
                let up = select(MAX_COST, 0, d + 1 <= band.y);
                b = min(min(0, lo + level.p1), min(up + level.p1, delta));
            } else {
                b = min(min(same, lower + level.p1), min(upper + level.p1, delta));
            }
            let du = u32(d);
            var c: u32;
            if (level.cost_grouped != 0u) {
                if ((du >> 2u) != word_of) {
                    word_of = du >> 2u;
                    word = cost_word(du, x, y);
                }
                c = (word >> ((du & 3u) * 8u)) & 255u;
            } else {
                c = cost_at(du, x, y);
            }
            let value = i32(c) + b - delta;
            let at = base + p * level.planes + du;
            if (first) {
                sums[at] = value;
            } else {
                sums[at] = sums[at] + value;
            }
            line_path[cur + u32(d - band.x)] = value;
            m = min(m, value);
            lower = same;
            same = upper;
        }
        prev_min = m;
        prev_has = true;
        prev_lo = band.x;
        prev_hi = band.y;
    }
}

@compute @workgroup_size(16)
fn sgm_line_left(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x < level.height) {
        aggregate_line(gid.x, true, true, true, 0u);
    }
}

@compute @workgroup_size(16)
fn sgm_line_right(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x < level.height) {
        aggregate_line(gid.x, true, false, false, 0u);
    }
}

@compute @workgroup_size(16)
fn sgm_line_down(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x < level.width) {
        aggregate_line(gid.x, false, true, false, 0u);
    }
}

@compute @workgroup_size(16)
fn sgm_line_up(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x < level.width) {
        aggregate_line(gid.x, false, false, false, 0u);
    }
}

// The paths two at a time (`SgmKernel::LinePairs`, SUM_PARTS 2): left
// into part 0 and right into part 1 in one dispatch (2 x height lines), then
// down adding to part 0 and up to part 1 (2 x width). Twice the lines in
// flight a dispatch, for a GPU a line a direction leaves mostly idle.
@compute @workgroup_size(16)
fn sgm_pair_rows(@builtin(global_invocation_id) gid: vec3<u32>) {
    let h = level.height;
    if (gid.x < h) {
        aggregate_line(gid.x, true, true, true, 0u);
    } else if (gid.x < 2u * h) {
        aggregate_line(gid.x - h, true, false, true, 1u);
    }
}

@compute @workgroup_size(16)
fn sgm_pair_columns(@builtin(global_invocation_id) gid: vec3<u32>) {
    let w = level.width;
    if (gid.x < w) {
        aggregate_line(gid.x, false, true, false, 0u);
    } else if (gid.x < 2u * w) {
        aggregate_line(gid.x - w, false, false, false, 1u);
    }
}

// The four paths at once (`SgmKernel::LineQuads`, SUM_PARTS 4), each into
// its own part: one dispatch of 2 x (height + width) lines.
@compute @workgroup_size(16)
fn sgm_quad(@builtin(global_invocation_id) gid: vec3<u32>) {
    let h = level.height;
    let w = level.width;
    if (gid.x < h) {
        aggregate_line(gid.x, true, true, true, 0u);
    } else if (gid.x < 2u * h) {
        aggregate_line(gid.x - h, true, false, true, 1u);
    } else if (gid.x < 2u * h + w) {
        aggregate_line(gid.x - 2u * h, false, true, true, 2u);
    } else if (gid.x < 2u * (h + w)) {
        aggregate_line(gid.x - 2u * h - w, false, false, true, 3u);
    }
}

// A pass that does nothing: the profiler's marker between fragment passes,
// whose GPU time is the gap between the compute passes around them.
@compute @workgroup_size(1)
fn marker() {}

// ------------------------------------------------------------ the pick

@compute @workgroup_size(64)
fn cand_clear(@builtin(global_invocation_id) gid: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = gid.x + gid.y * groups.x * 64u;
    if (i < level.width * level.height) {
        cand[i] = vec4<f32>(UNSEEN, 0.0, 0.0, 0.0);
    }
}

// Each pixel's plane of least aggregated cost in its window, refined by a
// parabola (on the raw costs when they bracket it), kept when it beats the
// families before.
@compute @workgroup_size(64)
fn pick(@builtin(global_invocation_id) gid: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = gid.x + gid.y * groups.x * 64u;
    if (i >= level.width * level.height) {
        return;
    }
    let x = i % level.width;
    let y = i / level.width;
    let ray = rays[i];
    let dot = level.normal.x * ray.x + level.normal.y * ray.y + level.normal.z;
    if (!(dot > 0.0 && ray_valid(ray))) {
        return;
    }
    let band = band_of(tile_of(x, y));
    if (band.x > band.y || band.y - band.x + 1 < 3) {
        return;
    }
    let n = u32(band.y - band.x + 1);
    let lo = u32(band.x);
    let base = i * level.planes + lo;
    let offset = i32(level.path_count) * level.p2;
    var best = 0u;
    var best_cost = sum_at(base);
    for (var k = 1u; k < n; k++) {
        let c = sum_at(base + k);
        if (c < best_cost) {
            best = k;
            best_cost = c;
        }
    }
    let s1 = best_cost + offset;
    var s2 = 2147483647;
    for (var k = 0u; k < n; k++) {
        if (k + 1u < best || k > best + 1u) {
            s2 = min(s2, sum_at(base + k) + offset);
        }
    }
    if (s2 == 2147483647) {
        s2 = s1;
    }
    var margin = 0.0;
    if (s2 > 0) {
        margin = min(f32(max(s2 - s1, 0)) / f32(s2), 1.0);
    }
    var position = f32(best);
    if (best > 0u && best + 1u < n) {
        let a = f32(sum_at(base + best - 1u));
        let b = f32(best_cost);
        let c = f32(sum_at(base + best + 1u));
        let denom = a + c - 2.0 * b;
        if (denom > 0.0) {
            position += (a - c) / (2.0 * denom);
        }
    }
    let absolute = lo + best;
    // The margin test on the integers: `(s2 - s1) / s2 < min_margin` as the
    // CPU's correctly rounded f32 division decides it (a GPU division may be
    // a few ulps off, which flips the test where the margin is exactly the
    // threshold, e.g. 0.25 = 1/4).
    let below = s2 > 0 && f32(max(s2 - s1, 0)) < level.min_margin * f32(s2);
    let none = s2 <= 0 && level.min_margin > 0.0;
    if (absolute == 0u || absolute == level.planes - 1u || below || none) {
        return;
    }
    if (best > 0u && best + 1u < n) {
        let a = f32(cost_at(absolute - 1u, x, y));
        let b = f32(cost_at(absolute, x, y));
        let c = f32(cost_at(absolute + 1u, x, y));
        let denom = a + c - 2.0 * b;
        if (a >= b && c >= b && denom > 0.0) {
            position = f32(best) + (a - c) / (2.0 * denom);
        }
    }
    let rho = inverse_depth(f32(lo) + position) * dot;
    if (!(rho > 0.0 && rho < 1.0e30)) {
        return;
    }
    var score = f32(best_cost);
    if (level.combine == 1u) {
        score = -margin;
    }
    if (score < cand[i].x) {
        cand[i] = vec4<f32>(score, 1.0 / rho, margin, 0.0);
    }
}

// ------------------------------------------------------------ the output

// The depth of each pixel whose best plane at least `min_views` views see
// (in front of the camera, inside the image): depth, margin and view count,
// in three planes of `width * height` words; zero elsewhere. The CPU checks
// the views in f64; where a projection falls within `SEEN_EPS` of the
// image's border (or of the camera plane) the f32 one here cannot decide,
// so the depth is kept with bit 8 of the count set, and the CPU decides.
const SEEN_EPS: f32 = 0.01;

@compute @workgroup_size(64)
fn output(@builtin(global_invocation_id) gid: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = gid.x + gid.y * groups.x * 64u;
    let n = level.width * level.height;
    if (i >= n) {
        return;
    }
    let c = cand[i];
    var depth = 0.0;
    var margin = 0.0;
    var seen = 0u;
    if (c.x < UNSEEN) {
        let ray = rays[i];
        let z = c.y;
        let point = vec3<f32>(ray.x * z, ray.y * z, z);
        let max_x = f32(level.width - 1u);
        let max_y = f32(level.height - 1u);
        var uncertain = false;
        for (var v = 0u; v < level.views; v++) {
            let q = to_view(v, point);
            let at = project(q);
            if (at.x >= 0.0 && at.y >= 0.0 && at.x <= max_x && at.y <= max_y) {
                seen++;
            }
            let edge = min(min(abs(at.x), abs(at.x - max_x)), min(abs(at.y), abs(at.y - max_y)));
            if (abs(q.z) < SEEN_EPS || (at.x > -1.0e29 && edge < SEEN_EPS)) {
                uncertain = true;
            }
        }
        if (seen >= max(level.min_views, 1u) || uncertain) {
            depth = z;
            margin = c.z;
            seen |= select(0u, 256u, uncertain);
        } else {
            seen = 0u;
        }
    }
    out[i] = bitcast<u32>(depth);
    out[n + i] = bitcast<u32>(margin);
    out[2u * n + i] = seen;
}
