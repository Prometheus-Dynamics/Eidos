// `depth.fill_planes` (eidos_depth::PlaneFill::fill): depth for the
// textureless regions of a plane-sweep map from the plane their band
// depths lie on, accepted only where the neighbour views agree through it.
//
// Per pixel: the gradient energy, the textureless mask, and the connected
// regions (union-find with atomic links, each region's root its lowest
// pixel: the CPU's scan order finds a region at that pixel), with each
// region's size, bounding box and whether it has an unfilled pixel. Then one
// workgroup takes the regions in scan order, one at a time (a region's band
// may hold depth an earlier one filled, as on the CPU), 256 lanes on each:
// the band's points (in scan order; the CPU's are in flood order), RANSAC
// with the CPU's generator, the inliers' median offset by radix select, the
// fill and the photometric check per neighbour.
//
// Slots (binding = slot + 1): 0 images (reference then neighbours, a word
// offset of `size.w` apart), 1 rays, 2 the map (depth, confidence, views),
// 3 gradient, 4 labels, 5 region info (6 words a root: size, unfilled,
// min x, min y, max x, max y), 6 report (textureless, regions, planes,
// filled), 7 points (x, y, z bits, the offset's sortable key), 8 fill depth per pixel.

const MAX_VIEWS: u32 = 8u;
const NONE: u32 = 0xffffffffu;
const LANES: u32 = 256u;
const RANSAC_ROUNDS: u32 = 128u;

struct Params {
    cam: Cam,
    // width, height, views, words per image
    size: vec4<u32>,
    // band, min points, views required, min region
    counts: vec4<u32>,
    // max gradient, min confidence, tolerance, max photometric
    limits: vec4<f32>,
    // fill confidence, min depth, max depth, 0
    fill: vec4<f32>,
    // Per neighbour: view-from-reference rows.
    poses: array<vec4<f32>, 24>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> images: array<u32>;
@group(0) @binding(2) var<storage, read> rays: array<vec2<f32>>;
@group(0) @binding(3) var<storage, read_write> map: array<vec4<f32>>;
@group(0) @binding(4) var<storage, read_write> gradient: array<f32>;
@group(0) @binding(5) var<storage, read_write> labels: array<atomic<u32>>;
@group(0) @binding(6) var<storage, read_write> info: array<atomic<u32>>;
@group(0) @binding(7) var<storage, read_write> report: array<atomic<u32>>;
@group(0) @binding(8) var<storage, read_write> points: array<vec4<u32>>;
@group(0) @binding(9) var<storage, read_write> fill_depth: array<f32>;

fn pixel_index(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

fn grey(image: u32, i: u32) -> u32 {
    return (images[image * params.size.w + (i >> 2u)] >> ((i & 3u) * 8u)) & 0xffu;
}

@compute @workgroup_size(64)
fn clear_info(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = pixel_index(id, groups);
    if (p == 0u) {
        for (var k = 0u; k < 4u; k = k + 1u) {
            atomicStore(&report[k], 0u);
        }
    }
    if (p >= params.size.x * params.size.y) {
        return;
    }
    atomicStore(&info[6u * p], 0u);
    atomicStore(&info[6u * p + 1u], 0u);
    atomicStore(&info[6u * p + 2u], NONE);
    atomicStore(&info[6u * p + 3u], NONE);
    atomicStore(&info[6u * p + 4u], 0u);
    atomicStore(&info[6u * p + 5u], 0u);
    fill_depth[p] = 0.0;
}

// `(|dx| + |dy|) / 2` inside the one-pixel border, 0 on it.
@compute @workgroup_size(64)
fn gradients(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = pixel_index(id, groups);
    let w = params.size.x;
    let h = params.size.y;
    if (p >= w * h) {
        return;
    }
    let x = p % w;
    let y = p / w;
    var g = 0.0;
    if (x >= 1u && y >= 1u && x + 1u < w && y + 1u < h) {
        let dx = abs(i32(grey(0u, p + 1u)) - i32(grey(0u, p - 1u)));
        let dy = abs(i32(grey(0u, p + w)) - i32(grey(0u, p - w)));
        g = f32(dx + dy) * 0.5;
    }
    gradient[p] = g;
}

// The textureless pixels (the 5x5 mean, summed as the CPU sums it: each row
// left to right, the rows top to bottom), each its own region to start.
@compute @workgroup_size(64)
fn textureless(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = pixel_index(id, groups);
    let w = params.size.x;
    let h = params.size.y;
    if (p >= w * h) {
        return;
    }
    let x = p % w;
    let y = p / w;
    var label = NONE;
    if (x >= 2u && y >= 2u && x + 2u < w && y + 2u < h) {
        var sum = 0.0;
        for (var dy = 0u; dy < 5u; dy = dy + 1u) {
            let row = (y + dy - 2u) * w + x - 2u;
            var line = 0.0;
            for (var dx = 0u; dx < 5u; dx = dx + 1u) {
                line = line + gradient[row + dx];
            }
            sum = sum + line;
        }
        if (sum / 25.0 < params.limits.x) {
            label = p;
            atomicAdd(&report[0], 1u);
        }
    }
    atomicStore(&labels[p], label);
}

fn find(x: u32) -> u32 {
    var r = x;
    loop {
        let parent = atomicLoad(&labels[r]);
        if (parent == r) {
            break;
        }
        r = parent;
    }
    return r;
}

// Links the regions of `a0` and `b0`, the higher root under the lower.
fn unite(a0: u32, b0: u32) {
    var a = a0;
    var b = b0;
    loop {
        a = find(a);
        b = find(b);
        if (a == b) {
            return;
        }
        if (a < b) {
            let t = a;
            a = b;
            b = t;
        }
        let old = atomicMin(&labels[a], b);
        if (old == a) {
            return;
        }
        a = old;
    }
}

@compute @workgroup_size(64)
fn merge(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = pixel_index(id, groups);
    let w = params.size.x;
    if (p >= w * params.size.y || atomicLoad(&labels[p]) == NONE) {
        return;
    }
    if (p % w > 0u && atomicLoad(&labels[p - 1u]) != NONE) {
        unite(p, p - 1u);
    }
    if (p >= w && atomicLoad(&labels[p - w]) != NONE) {
        unite(p, p - w);
    }
}

@compute @workgroup_size(64)
fn compress(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = pixel_index(id, groups);
    if (p >= params.size.x * params.size.y || atomicLoad(&labels[p]) == NONE) {
        return;
    }
    atomicStore(&labels[p], find(p));
}

@compute @workgroup_size(64)
fn stats(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = pixel_index(id, groups);
    let w = params.size.x;
    if (p >= w * params.size.y) {
        return;
    }
    let root = atomicLoad(&labels[p]);
    if (root == NONE) {
        return;
    }
    let b = 6u * root;
    atomicAdd(&info[b], 1u);
    if (map[p].x == 0.0) {
        atomicOr(&info[b + 1u], 1u);
    }
    atomicMin(&info[b + 2u], p % w);
    atomicMin(&info[b + 3u], p / w);
    atomicMax(&info[b + 4u], p % w);
    atomicMax(&info[b + 5u], p / w);
}

// ---------------------------------------------------------------- regions

var<workgroup> flags: array<u32, 256>;
var<workgroup> scan: array<u32, 256>;
var<workgroup> shared_u: u32;
var<workgroup> shared_f: f32;
var<workgroup> acc: atomic<u32>;
var<workgroup> acc2: atomic<u32>;
var<workgroup> hist: array<atomic<u32>, 256>;
var<workgroup> best: vec4<f32>;
var<workgroup> best_n: u32;
var<workgroup> has_best: u32;
var<workgroup> pick: vec3<u32>;
var<workgroup> accepted: u32;

fn sync() {
    storageBarrier();
    workgroupBarrier();
}

// The same value on every lane (lane 0's).
fn uniform_u(v: u32, lane: u32) -> u32 {
    if (lane == 0u) {
        shared_u = v;
    }
    return workgroupUniformLoad(&shared_u);
}

// The exclusive prefix of `v` over the lanes, and the total in `shared_u`.
fn prefix(v: u32, lane: u32) -> u32 {
    scan[lane] = v;
    workgroupBarrier();
    for (var off = 1u; off < LANES; off = off * 2u) {
        var t = 0u;
        if (lane >= off) {
            t = scan[lane - off];
        }
        workgroupBarrier();
        scan[lane] = scan[lane] + t;
        workgroupBarrier();
    }
    if (lane == LANES - 1u) {
        shared_u = scan[lane];
    }
    return scan[lane] - v;
}

// The CPU's xorshift64 (`next_index`) on two words: the state's next value
// modulo `len`.
fn next_index(state: ptr<function, vec2<u32>>, len: u32) -> u32 {
    var hi = (*state).x;
    var lo = (*state).y;
    // s ^= s << 13
    hi = hi ^ ((hi << 13u) | (lo >> 19u));
    lo = lo ^ (lo << 13u);
    // s ^= s >> 7
    lo = lo ^ ((lo >> 7u) | (hi << 25u));
    hi = hi ^ (hi >> 7u);
    // s ^= s << 17
    hi = hi ^ ((hi << 17u) | (lo >> 15u));
    lo = lo ^ (lo << 17u);
    *state = vec2<u32>(hi, lo);
    // (hi * 2^32 + lo) % len, a bit at a time.
    var r = 0u;
    for (var bit = 63i; bit >= 0i; bit = bit - 1i) {
        var b = 0u;
        if (bit >= 32i) {
            b = (hi >> u32(bit - 32i)) & 1u;
        } else {
            b = (lo >> u32(bit)) & 1u;
        }
        r = (r << 1u) | b;
        if (r >= len) {
            r = r - len;
        }
    }
    return r;
}

fn near_region(qx: i32, qy: i32, root: u32) -> bool {
    let band = i32(params.counts.x);
    let w = i32(params.size.x);
    let h = i32(params.size.y);
    for (var dy = -band; dy <= band; dy = dy + 1) {
        let ny = qy + dy;
        if (ny < 0 || ny >= h) {
            continue;
        }
        for (var dx = -band; dx <= band; dx = dx + 1) {
            let nx = qx + dx;
            if (nx < 0 || nx >= w) {
                continue;
            }
            if (atomicLoad(&labels[u32(ny * w + nx)]) == root) {
                return true;
            }
        }
    }
    return false;
}

fn sortable(v: f32) -> u32 {
    let b = bitcast<u32>(v);
    if ((b & 0x80000000u) != 0u) {
        return ~b;
    }
    return b | 0x80000000u;
}

fn unsortable(k: u32) -> f32 {
    if ((k & 0x80000000u) != 0u) {
        return bitcast<f32>(k & 0x7fffffffu);
    }
    return bitcast<f32>(~k);
}

// No offset's key (a NaN's: a float that is not an offset).
const NOT_INLIER: u32 = 0u;

fn point_at(i: u32) -> vec3<f32> {
    return bitcast<vec3<f32>>(points[i].xyz);
}

// The 8-bit-weight bilinear sample of neighbour image `image` (the CPU's
// `sample_fixed`).
fn sample_fixed(image: u32, x: f32, y: f32) -> u32 {
    let w = params.size.x;
    let h = params.size.y;
    let xi = u32(x * 256.0);
    let yi = u32(y * 256.0);
    var x0 = xi >> 8u;
    var fx = xi & 255u;
    var y0 = yi >> 8u;
    var fy = yi & 255u;
    if (x0 + 1u >= w) {
        x0 = w - 2u;
        fx = 256u;
    }
    if (y0 + 1u >= h) {
        y0 = h - 2u;
        fy = 256u;
    }
    let at = y0 * w + x0;
    let top = grey(image, at) * (256u - fx) + grey(image, at + 1u) * fx;
    let bottom = grey(image, at + w) * (256u - fx) + grey(image, at + w + 1u) * fx;
    return (top * (256u - fy) + bottom * fy + (1u << 15u)) >> 16u;
}

// One region's fit and fill (the CPU's `fit_step`, all of it).
fn fit_region(root: u32, id: u32, lane: u32) {
    let w = params.size.x;
    let h = params.size.y;
    let b = 6u * root;
    let size = uniform_u(atomicLoad(&info[b]), lane);
    let unfilled = uniform_u(atomicLoad(&info[b + 1u]), lane);
    if (size < params.counts.w || unfilled == 0u) {
        return;
    }
    if (lane == 0u) {
        atomicAdd(&report[1], 1u);
    }
    let x0 = uniform_u(atomicLoad(&info[b + 2u]), lane);
    let y0 = uniform_u(atomicLoad(&info[b + 3u]), lane);
    let x1 = uniform_u(atomicLoad(&info[b + 4u]), lane);
    let y1 = uniform_u(atomicLoad(&info[b + 5u]), lane);
    let band = params.counts.x;
    let ex0 = select(0u, x0 - band, x0 >= band);
    let ey0 = select(0u, y0 - band, y0 >= band);
    let ex1 = min(x1 + band, w - 1u);
    let ey1 = min(y1 + band, h - 1u);

    // The band's confident depths, in scan order.
    let bw = ex1 - ex0 + 1u;
    let band_total = bw * (ey1 - ey0 + 1u);
    var count = 0u;
    for (var c = 0u; c < band_total; c = c + LANES) {
        let k = c + lane;
        var ok = 0u;
        var point = vec3<f32>(0.0);
        if (k < band_total) {
            let qx = ex0 + k % bw;
            let qy = ey0 + k / bw;
            let q = qy * w + qx;
            let m = map[q];
            let r = rays[q];
            if (atomicLoad(&labels[q]) != root && m.x > 0.0 && m.y >= params.limits.y && ray_valid(r)
                && near_region(i32(qx), i32(qy), root)) {
                ok = 1u;
                point = vec3<f32>(r.x * m.x, r.y * m.x, m.x);
            }
        }
        let at = prefix(ok, lane);
        let total = workgroupUniformLoad(&shared_u);
        if (ok == 1u) {
            points[count + at] = vec4<u32>(bitcast<vec3<u32>>(point), 0u);
        }
        count = count + total;
    }
    sync();
    if (count < params.counts.y) {
        return;
    }

    // RANSAC over three-point planes, the CPU's samples of its points.
    if (lane == 0u) {
        has_best = 0u;
        best_n = 0u;
    }
    let tolerance = params.limits.z;
    var state = vec2<u32>(0x9E3779B9u, 0x7F4A7C15u ^ id);
    for (var trial = 0u; trial < RANSAC_ROUNDS; trial = trial + 1u) {
        let ia = next_index(&state, count);
        let ib = next_index(&state, count);
        let ic = next_index(&state, count);
        if (ia == ib || ib == ic || ia == ic) {
            continue;
        }
        let pa = point_at(ia);
        let u = point_at(ib) - pa;
        let v = point_at(ic) - pa;
        var normal = cross(u, v);
        let norm = sqrt(dot(normal, normal));
        let valid = norm > 1.0e-12;
        normal = normal / norm;
        let d = dot(normal, pa);
        if (lane == 0u) {
            atomicStore(&acc, 0u);
        }
        workgroupBarrier();
        var mine = 0u;
        if (valid) {
            for (var i = lane; i < count; i = i + LANES) {
                let p = point_at(i);
                if (abs(dot(normal, p) - d) <= tolerance * p.z) {
                    mine = mine + 1u;
                }
            }
        }
        atomicAdd(&acc, mine);
        workgroupBarrier();
        if (lane == 0u && valid) {
            let n = atomicLoad(&acc);
            if (has_best == 0u || n > best_n) {
                has_best = 1u;
                best_n = n;
                best = vec4<f32>(normal, d);
            }
        }
        workgroupBarrier();
    }
    if (workgroupUniformLoad(&has_best) == 0u) {
        return;
    }

    // The median offset of the best model's inliers.
    var normal = best.xyz;
    let model = best.w;
    if (lane == 0u) {
        atomicStore(&acc, 0u);
    }
    workgroupBarrier();
    var mine = 0u;
    for (var i = lane; i < count; i = i + LANES) {
        let p = point_at(i);
        let offset = dot(normal, p);
        if (abs(offset - model) <= tolerance * p.z) {
            points[i].w = sortable(offset);
            mine = mine + 1u;
        } else {
            points[i].w = NOT_INLIER;
        }
    }
    atomicAdd(&acc, mine);
    sync();
    let inliers = uniform_u(atomicLoad(&acc), lane);
    if (inliers < params.counts.y || inliers * 10u < count * 6u) {
        return;
    }
    if (lane == 0u) {
        pick = vec3<u32>(0u, 0u, inliers / 2u);
    }
    workgroupBarrier();
    for (var digit = 0u; digit < 4u; digit = digit + 1u) {
        let shift = 24u - 8u * digit;
        atomicStore(&hist[lane], 0u);
        workgroupBarrier();
        let chosen = pick;
        for (var i = lane; i < count; i = i + LANES) {
            let key = points[i].w;
            if (key != NOT_INLIER) {
                if ((key & chosen.y) == chosen.x) {
                    atomicAdd(&hist[(key >> shift) & 255u], 1u);
                }
            }
        }
        workgroupBarrier();
        if (lane == 0u) {
            var k = chosen.z;
            var bin = 0u;
            loop {
                let n = atomicLoad(&hist[bin]);
                if (k < n || bin == 255u) {
                    break;
                }
                k = k - n;
                bin = bin + 1u;
            }
            pick = vec3<u32>(chosen.x | (bin << shift), chosen.y | (255u << shift), k);
        }
        workgroupBarrier();
    }
    var offset = unsortable(pick.x);
    if (offset < 0.0) {
        normal = -normal;
        offset = -offset;
    }
    if (lane == 0u) {
        shared_f = offset;
        best = vec4<f32>(normal, offset);
    }
    if (!(workgroupUniformLoad(&shared_f) > 0.0)) {
        return;
    }
    normal = best.xyz;

    // The region's unfilled pixels that the plane meets in front.
    let rw = x1 - x0 + 1u;
    let region_total = rw * (y1 - y0 + 1u);
    if (lane == 0u) {
        atomicStore(&acc, 0u);
    }
    workgroupBarrier();
    mine = 0u;
    for (var k = lane; k < region_total; k = k + LANES) {
        let p = (y0 + k / rw) * w + x0 + k % rw;
        if (atomicLoad(&labels[p]) != root) {
            continue;
        }
        var z = 0.0;
        let r = rays[p];
        if (map[p].x == 0.0 && ray_valid(r)) {
            let along = normal.x * r.x + normal.y * r.y + normal.z;
            if (along > 0.0) {
                let candidate = offset / along;
                if (candidate >= params.fill.y && candidate <= params.fill.z) {
                    z = candidate;
                    mine = mine + 1u;
                }
            }
        }
        fill_depth[p] = z;
    }
    atomicAdd(&acc, mine);
    sync();
    let fill = uniform_u(atomicLoad(&acc), lane);
    if (fill == 0u) {
        return;
    }

    // Each neighbour's grey where the plane sends the pixel.
    if (lane == 0u) {
        accepted = 0u;
    }
    let max_x = f32(w - 1u);
    let max_y = f32(h - 1u);
    for (var view = 0u; view < params.size.z; view = view + 1u) {
        if (lane == 0u) {
            atomicStore(&acc, 0u);
            atomicStore(&acc2, 0u);
        }
        workgroupBarrier();
        var inside = 0u;
        var sum = 0u;
        for (var k = lane; k < region_total; k = k + LANES) {
            let p = (y0 + k / rw) * w + x0 + k % rw;
            let z = fill_depth[p];
            if (atomicLoad(&labels[p]) != root || !(z > 0.0)) {
                continue;
            }
            let r = rays[p];
            let pb = 3u * view;
            let pixel = project_cam(params.cam, apply_rows(params.poses[pb], params.poses[pb + 1u], params.poses[pb + 2u], vec3<f32>(r.x * z, r.y * z, z)));
            if (pixel.x <= -1.0e29 || pixel.x < 0.0 || pixel.y < 0.0 || pixel.x > max_x || pixel.y > max_y) {
                continue;
            }
            let there = sample_fixed(view + 1u, pixel.x, pixel.y);
            let here = grey(0u, p);
            inside = inside + 1u;
            sum = sum + max(there, here) - min(there, here);
        }
        atomicAdd(&acc, inside);
        atomicAdd(&acc2, sum);
        workgroupBarrier();
        if (lane == 0u) {
            let n = atomicLoad(&acc);
            let s = atomicLoad(&acc2);
            if (n * 2u >= fill && n > 0u && f32(s) / f32(n) <= params.limits.w) {
                accepted = accepted + 1u;
            }
        }
        workgroupBarrier();
    }
    let views = workgroupUniformLoad(&accepted);
    if (views < params.counts.z) {
        return;
    }
    for (var k = lane; k < region_total; k = k + LANES) {
        let p = (y0 + k / rw) * w + x0 + k % rw;
        let z = fill_depth[p];
        if (atomicLoad(&labels[p]) == root && z > 0.0) {
            map[p] = vec4<f32>(z, params.fill.x, f32(min(views, 255u)), 0.0);
        }
    }
    if (lane == 0u) {
        atomicAdd(&report[2], 1u);
        atomicAdd(&report[3], fill);
    }
    sync();
}

@compute @workgroup_size(256)
fn regions(@builtin(local_invocation_index) lane: u32) {
    let pixels = params.size.x * params.size.y;
    var id = 0u;
    for (var base = 0u; base < pixels; base = base + LANES) {
        let p = base + lane;
        var root = 0u;
        if (p < pixels && atomicLoad(&labels[p]) == p) {
            root = 1u;
        }
        flags[lane] = root;
        workgroupBarrier();
        for (var j = 0u; j < LANES; j = j + 1u) {
            if (workgroupUniformLoad(&flags[j]) == 0u) {
                continue;
            }
            id = id + 1u;
            fit_region(base + j, id, lane);
        }
        workgroupBarrier();
    }
}
