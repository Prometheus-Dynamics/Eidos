// `depth.semidense` (eidos_depth::SemiDenseFilter): one inverse-depth seed
// per grid cell of the reference keyframe, refined by every frame along
// its epipolar curve (zero-mean NCC over a photometric pattern) and folded
// into a Gaussian plus uniform-outlier mixture. The seeds stay on the GPU.
//
// Slots (binding = slot + 1): 0 reference grey, 1 frame grey (bytes packed
// four to a word), 2 rays, 3 seeds (rho, var, a, b), 4 their (count, born),
// 5 carried candidates, 6 their (count, born, dest, 0), 7 dest keys,
// 8 dest winners, 9 cells (pick key, keep key, keep winner), 10 the
// active pixels in raster order, 11 counters (active, refined, matched, 0)
// then the block prefixes, 12-15 converged depth, confidence, views and
// relative deviation.

const NONE: u32 = 0xffffffffu;
const MAX_SAMPLES: u32 = 16u;
const INDEX_BITS: u32 = 0x7fffffu;
// Pixels an f32 candidate may fall outside the search bounds by.
const BOUND_SLACK: f32 = 1.0e-3;

struct Params {
    cam: Cam,
    // width, height, cells across, cells
    size: vec4<u32>,
    // cell size, samples, passes, pattern radius | patch << 8
    search: vec4<u32>,
    // reset after, frame, active count, cursor
    state: vec4<u32>,
    // budget, blocks, 0, 0
    work: vec4<u32>,
    // rho min, rho max, search sigmas, search px
    range: vec4<f32>,
    // min NCC, geometry px, photometry px, converged relative deviation
    noise: vec4<f32>,
    // min inlier, prior shape, reset inlier, carry inlier
    inlier: vec4<f32>,
    // gradient threshold, prior rho, prior variance, 0
    prior: vec4<f32>,
    // other-from-reference rows (the update's frame, or the carry's new
    // reference)
    motion: array<vec4<f32>, 3>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> reference: array<u32>;
@group(0) @binding(2) var<storage, read> frame: array<u32>;
@group(0) @binding(3) var<storage, read> rays: array<vec2<f32>>;
@group(0) @binding(4) var<storage, read_write> seeds: array<vec4<f32>>;
@group(0) @binding(5) var<storage, read_write> seed_meta: array<vec2<u32>>;
@group(0) @binding(6) var<storage, read_write> candidates: array<vec4<f32>>;
@group(0) @binding(7) var<storage, read_write> candidate_meta: array<vec4<u32>>;
@group(0) @binding(8) var<storage, read_write> keys: array<atomic<u32>>;
@group(0) @binding(9) var<storage, read_write> winners: array<atomic<u32>>;
@group(0) @binding(10) var<storage, read_write> cells: array<atomic<u32>>;
@group(0) @binding(11) var<storage, read_write> active_list: array<u32>;
@group(0) @binding(12) var<storage, read_write> counters: array<atomic<u32>>;
@group(0) @binding(13) var<storage, read_write> out_depth: array<f32>;
@group(0) @binding(14) var<storage, read_write> out_confidence: array<f32>;
@group(0) @binding(15) var<storage, read_write> out_views: array<u32>;
@group(0) @binding(16) var<storage, read_write> out_deviation: array<f32>;

fn pixel_index(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

fn pixels() -> u32 {
    return params.size.x * params.size.y;
}

fn reference_at(i: u32) -> f32 {
    return f32((reference[i >> 2u] >> ((i & 3u) * 8u)) & 0xffu);
}

fn frame_at(i: u32) -> f32 {
    return f32((frame[i >> 2u] >> ((i & 3u) * 8u)) & 0xffu);
}

fn cell_of(p: u32) -> u32 {
    let w = params.size.x;
    let cell = params.search.x;
    return ((p / w) / cell) * params.size.z + (p % w) / cell;
}

// ---------------------------------------------------------------- reference

@compute @workgroup_size(64)
fn clear_cells(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let c = pixel_index(id, groups);
    if (c >= params.size.w) {
        return;
    }
    atomicStore(&cells[3u * c], 0u);
    atomicStore(&cells[3u * c + 1u], NONE);
    atomicStore(&cells[3u * c + 2u], NONE);
}

// Each cell's highest-gradient pixel (the first in raster order of equal
// ones): the gradient above the pixel's complemented index, one maximum.
@compute @workgroup_size(64)
fn pick(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = pixel_index(id, groups);
    let w = params.size.x;
    let h = params.size.y;
    if (p >= w * h) {
        return;
    }
    let x = p % w;
    let y = p / w;
    if (x == 0u || y == 0u || x + 1u >= w || y + 1u >= h) {
        return;
    }
    let g = abs(reference_at(p + 1u) - reference_at(p - 1u)) + abs(reference_at(p + w) - reference_at(p - w));
    if (g > 0.0) {
        atomicMax(&cells[3u * cell_of(p)], (u32(g) << 23u) | (INDEX_BITS - p));
    }
}

@compute @workgroup_size(64)
fn carry_clear(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = pixel_index(id, groups);
    if (i >= pixels()) {
        return;
    }
    atomicStore(&keys[i], NONE);
    atomicStore(&winners[i], NONE);
}

// Each seed of the previous reference, moved into the new one: its bid of
// its variance at the pixel it lands on.
@compute @workgroup_size(64)
fn carry_scatter(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = pixel_index(id, groups);
    if (i >= pixels()) {
        return;
    }
    candidate_meta[i] = vec4<u32>(0u, 0u, NONE, 0u);
    let seed = seeds[i];
    let ray = rays[i];
    if (!(seed.x > 0.0) || seed.z / (seed.z + seed.w) < params.inlier.w || !ray_valid(ray)) {
        return;
    }
    let z = 1.0 / seed.x;
    let moved = apply_rows(params.motion[0], params.motion[1], params.motion[2], vec3<f32>(ray.x * z, ray.y * z, z));
    if (moved.z <= 1.0e-9) {
        return;
    }
    let pixel = project_cam(params.cam, moved);
    if (pixel.x <= -1.0e29) {
        return;
    }
    let u = round_away(pixel.x);
    let v = round_away(pixel.y);
    let w = params.size.x;
    if (!(u >= 0.0 && v >= 0.0 && u <= f32(w - 1u) && v <= f32(params.size.y - 1u))) {
        return;
    }
    let dest = u32(v) * w + u32(u);
    let scale = z / moved.z;
    let variance = seed.y * scale * scale;
    candidates[i] = vec4<f32>(1.0 / moved.z, variance, seed.z, seed.w);
    let m = seed_meta[i];
    candidate_meta[i] = vec4<u32>(m.x, m.y, dest, 0u);
    atomicMin(&keys[dest], bitcast<u32>(variance));
}

@compute @workgroup_size(64)
fn carry_bid(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = pixel_index(id, groups);
    if (i >= pixels()) {
        return;
    }
    let dest = candidate_meta[i].z;
    if (dest != NONE && bitcast<u32>(candidates[i].y) == atomicLoad(&keys[dest])) {
        atomicMin(&winners[dest], i);
    }
}

@compute @workgroup_size(64)
fn carry_gather(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let j = pixel_index(id, groups);
    if (j >= pixels()) {
        return;
    }
    let w = atomicLoad(&winners[j]);
    if (w == NONE) {
        seeds[j] = vec4<f32>(0.0);
        seed_meta[j] = vec2<u32>(0u);
    } else {
        seeds[j] = candidates[w];
        seed_meta[j] = candidate_meta[w].xy;
    }
}

@compute @workgroup_size(64)
fn clear_seeds(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = pixel_index(id, groups);
    if (i >= pixels()) {
        return;
    }
    seeds[i] = vec4<f32>(0.0);
    seed_meta[i] = vec2<u32>(0u);
}

// Each cell's carried seed of the lowest variance (the first in raster
// order of equal ones), by two minimums.
@compute @workgroup_size(64)
fn keep_bid(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = pixel_index(id, groups);
    if (p >= pixels() || !(seeds[p].x > 0.0)) {
        return;
    }
    atomicMin(&cells[3u * cell_of(p) + 1u], bitcast<u32>(seeds[p].y));
}

@compute @workgroup_size(64)
fn keep_win(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = pixel_index(id, groups);
    if (p >= pixels() || !(seeds[p].x > 0.0)) {
        return;
    }
    let c = 3u * cell_of(p);
    if (bitcast<u32>(seeds[p].y) == atomicLoad(&cells[c + 1u])) {
        atomicMin(&cells[c + 2u], p);
    }
}

// The reference's seeds: per cell the kept carried seed, else a new seed at
// the highest-gradient pixel if it passes the threshold.
@compute @workgroup_size(64)
fn build(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = pixel_index(id, groups);
    if (p >= pixels()) {
        return;
    }
    let c = 3u * cell_of(p);
    let kept = atomicLoad(&cells[c + 2u]);
    if (kept != NONE) {
        if (kept != p) {
            seeds[p] = vec4<f32>(0.0);
            seed_meta[p] = vec2<u32>(0u);
        }
        return;
    }
    let key = atomicLoad(&cells[c]);
    if (key != 0u && INDEX_BITS - (key & INDEX_BITS) == p && f32(key >> 23u) >= params.prior.x) {
        seeds[p] = vec4<f32>(params.prior.y, params.prior.z, params.inlier.y, params.inlier.y);
        seed_meta[p] = vec2<u32>(0u, params.state.y);
    } else {
        seeds[p] = vec4<f32>(0.0);
        seed_meta[p] = vec2<u32>(0u);
    }
}

// The active pixels in raster order: per block of 256 pixels its count, the
// blocks' prefixes (one lane), then each block's pixels at its prefix.
var<workgroup> block_count: atomic<u32>;
var<workgroup> scan: array<u32, 256>;

fn block_index(wg: vec3<u32>, groups: vec3<u32>) -> u32 {
    return wg.x + wg.y * groups.x;
}

@compute @workgroup_size(256)
fn count_blocks(@builtin(workgroup_id) wg: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>, @builtin(local_invocation_index) lane: u32) {
    let b = block_index(wg, groups);
    if (lane == 0u) {
        atomicStore(&block_count, 0u);
    }
    workgroupBarrier();
    let p = b * 256u + lane;
    if (p < pixels() && seeds[p].x > 0.0) {
        atomicAdd(&block_count, 1u);
    }
    workgroupBarrier();
    if (lane == 0u && b < params.work.y) {
        atomicStore(&counters[4u + b], atomicLoad(&block_count));
    }
}

@compute @workgroup_size(64)
fn scan_blocks(@builtin(local_invocation_index) lane: u32) {
    if (lane != 0u) {
        return;
    }
    var total = 0u;
    for (var b = 0u; b < params.work.y; b = b + 1u) {
        let n = atomicLoad(&counters[4u + b]);
        atomicStore(&counters[4u + b], total);
        total = total + n;
    }
    atomicStore(&counters[0], total);
    atomicStore(&counters[1], 0u);
    atomicStore(&counters[2], 0u);
}

@compute @workgroup_size(256)
fn emit_active(@builtin(workgroup_id) wg: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>, @builtin(local_invocation_index) lane: u32) {
    let b = block_index(wg, groups);
    let p = b * 256u + lane;
    var flag = 0u;
    if (p < pixels() && seeds[p].x > 0.0) {
        flag = 1u;
    }
    scan[lane] = flag;
    workgroupBarrier();
    for (var off = 1u; off < 256u; off = off * 2u) {
        var t = 0u;
        if (lane >= off) {
            t = scan[lane - off];
        }
        workgroupBarrier();
        scan[lane] = scan[lane] + t;
        workgroupBarrier();
    }
    if (flag == 1u && b < params.work.y) {
        active_list[atomicLoad(&counters[4u + b]) + scan[lane] - 1u] = p;
    }
}

// ---------------------------------------------------------------- update

@compute @workgroup_size(64)
fn begin_update(@builtin(local_invocation_index) lane: u32) {
    // (Every entry binds the parameters, used or not.)
    if (lane == 0u && params.work.x > 0u) {
        atomicStore(&counters[1], 0u);
        atomicStore(&counters[2], 0u);
    }
}

// Where the candidate at inverse depth `rho` projects in the frame, or
// INVALID.
fn project_at(direction: vec3<f32>, rho: f32) -> vec2<f32> {
    if (!(rho > 0.0) || rho > 3.0e38) {
        return vec2<f32>(INVALID);
    }
    let z = 1.0 / rho;
    let t = vec3<f32>(params.motion[0].w, params.motion[1].w, params.motion[2].w);
    return project_cam(params.cam, direction * z + t);
}

fn pattern_offset(k: u32) -> vec2<i32> {
    if ((params.search.w >> 8u) == 0u) {
        // The five-point cross.
        switch k {
            case 0u: { return vec2<i32>(0, 0); }
            case 1u: { return vec2<i32>(-1, 0); }
            case 2u: { return vec2<i32>(1, 0); }
            case 3u: { return vec2<i32>(0, -1); }
            default: { return vec2<i32>(0, 1); }
        }
    }
    // The 3 x 3 block, row by row.
    return vec2<i32>(i32(k % 3u) - 1, i32(k / 3u) - 1);
}

fn pattern_len() -> u32 {
    if ((params.search.w >> 8u) == 0u) {
        return 5u;
    }
    return 9u;
}

fn bilinear(x: f32, y: f32) -> f32 {
    let w = params.size.x;
    let fx0 = floor(x);
    let fy0 = floor(y);
    let fx = x - fx0;
    let fy = y - fy0;
    let x0 = u32(fx0);
    let y0 = u32(fy0);
    let x1 = min(x0 + 1u, w - 1u);
    let y1 = min(y0 + 1u, params.size.y - 1u);
    let a = frame_at(y0 * w + x0);
    let b = frame_at(y0 * w + x1);
    let c = frame_at(y1 * w + x0);
    let d = frame_at(y1 * w + x1);
    let top = a + (b - a) * fx;
    let bottom = c + (d - c) * fx;
    return top + (bottom - top) * fy;
}

// The zero-mean NCC of the reference pattern against the frame's around the
// candidate at `rho`, or -2 (none) outside the frame or on a flat patch.
fn score(direction: vec3<f32>, rho: f32, values: array<f32, 9>) -> f32 {
    let pixel = project_at(direction, rho);
    if (pixel.x <= -1.0e29) {
        return -2.0;
    }
    let r = f32(params.search.w & 255u);
    let w = f32(params.size.x);
    let h = f32(params.size.y);
    // The bounds with an f32 projection's slack: a candidate the CPU's f64
    // projection puts exactly on a bound (a row bound under a sideways
    // motion: the row is the seed's own) lands a rounding off it here.
    let e = BOUND_SLACK;
    if (!(pixel.x >= r + 1.0 - e && pixel.y >= r + 1.0 - e && pixel.x <= w - r - 2.0 + e && pixel.y <= h - r - 2.0 + e)) {
        return -2.0;
    }
    let n = pattern_len();
    var other: array<f32, 9>;
    var sum_a = 0.0;
    var sum_b = 0.0;
    for (var k = 0u; k < n; k = k + 1u) {
        let o = pattern_offset(k);
        other[k] = bilinear(pixel.x + f32(o.x) * r, pixel.y + f32(o.y) * r);
        sum_a = sum_a + values[k];
        sum_b = sum_b + other[k];
    }
    // The CPU's means divide by the reference array's length, 9, for
    // either pattern (its `zncc` takes `n` from the full reference array).
    let mean_a = sum_a / 9.0;
    let mean_b = sum_b / 9.0;
    var sab = 0.0;
    var saa = 0.0;
    var sbb = 0.0;
    for (var k = 0u; k < n; k = k + 1u) {
        let dx = values[k] - mean_a;
        let dy = other[k] - mean_b;
        sab = sab + dx * dy;
        saa = saa + dx * dx;
        sbb = sbb + dy * dy;
    }
    let den = sqrt(saa * sbb);
    if (!(den > 1.0e-6)) {
        return -2.0;
    }
    return sab / den;
}

fn peak_offset(l: f32, c: f32, r: f32) -> f32 {
    if (l < -1.5 || r < -1.5) {
        return 0.0;
    }
    let denom = l - 2.0 * c + r;
    if (!(denom < 0.0)) {
        return 0.0;
    }
    return clamp(0.5 * (l - r) / denom, -0.5, 0.5);
}

// The pixel step of the curve per unit inverse depth at `rho`, 0 where an
// end does not project.
fn curve_step(direction: vec3<f32>, rho: f32) -> f32 {
    let delta = 0.01 * rho;
    let near = project_at(direction, rho + delta);
    let far = project_at(direction, rho - delta);
    if (near.x <= -1.0e29 || far.x <= -1.0e29) {
        return 0.0;
    }
    let d = near - far;
    return sqrt(d.x * d.x + d.y * d.y) / (2.0 * delta);
}

// The measurement of the seed at `index` (inverse depth, variance), x < 0
// for none.
fn refine(index: u32) -> vec2<f32> {
    let none = vec2<f32>(-1.0, 0.0);
    let w = params.size.x;
    let h = params.size.y;
    let u = index % w;
    let v = index / w;
    let r = params.search.w & 255u;
    if (u < r + 1u || v < r + 1u || u + r + 1u >= w || v + r + 1u >= h) {
        return none;
    }
    let ray = rays[index];
    if (!ray_valid(ray)) {
        return none;
    }
    let direction = apply_rows(
        vec4<f32>(params.motion[0].xyz, 0.0),
        vec4<f32>(params.motion[1].xyz, 0.0),
        vec4<f32>(params.motion[2].xyz, 0.0),
        vec3<f32>(ray, 1.0),
    );
    var values: array<f32, 9>;
    for (var k = 0u; k < pattern_len(); k = k + 1u) {
        let o = pattern_offset(k);
        let x = u32(i32(u) + o.x * i32(r));
        let y = u32(i32(v) + o.y * i32(r));
        values[k] = reference_at(y * w + x);
    }
    let seed = seeds[index];
    let rho_min = params.range.x;
    let rho_max = params.range.y;
    let rho0 = seed.x;
    let sigma = sqrt(seed.y);
    let half = max(params.range.z * sigma, params.range.w / max(curve_step(direction, rho0), 1.0e-9));
    let samples = clamp(params.search.y, 3u, MAX_SAMPLES);
    let passes = max(params.search.z, 1u);
    var lo = max(rho0 - half, rho_min);
    var hi = min(rho0 + half, rho_max);
    var result = vec2<f32>(-1.0, -2.0);
    for (var pass_index = 0u; pass_index < passes; pass_index = pass_index + 1u) {
        let step = (hi - lo) / f32(samples - 1u);
        var scores: array<f32, 16>;
        var best = NONE;
        var top = -2.0;
        for (var k = 0u; k < samples; k = k + 1u) {
            let s = score(direction, lo + step * f32(k), values);
            scores[k] = s;
            if (s > -1.5 && (best == NONE || s > top)) {
                best = k;
                top = s;
            }
        }
        if (best == NONE) {
            return none;
        }
        let rho_best = lo + step * f32(best);
        if (pass_index + 1u == passes) {
            var offset = 0.0;
            if (best > 0u && best + 1u < samples) {
                offset = peak_offset(scores[best - 1u], scores[best], scores[best + 1u]);
            }
            result = vec2<f32>(clamp(lo + step * (f32(best) + offset), rho_min, rho_max), scores[best]);
        }
        lo = max(rho_best - step, rho_min);
        hi = min(rho_best + step, rho_max);
    }
    let rho = result.x;
    let ncc = result.y;
    if (ncc < params.noise.x) {
        return none;
    }
    let step = curve_step(direction, rho);
    if (!(step > 1.0e-9 && step <= 3.0e38)) {
        return none;
    }
    let photometric = params.noise.z * (1.0 - ncc);
    let geometric = params.noise.y;
    let deviation = sqrt(geometric * geometric + photometric * photometric) / step;
    return vec2<f32>(rho, deviation * deviation);
}

// Folds a measurement into the seed at `index` (the CPU's `fold`; the
// mixture's spread in its cancellation-free form).
fn fold(index: u32, measurement: vec2<f32>) {
    let rho_min = params.range.x;
    let rho_max = params.range.y;
    let span = rho_max - rho_min;
    let init_var = (0.5 * span) * (0.5 * span);
    var seed = seeds[index];
    var m = seed_meta[index];
    let pi = seed.z / (seed.z + seed.w);
    if (measurement.x < 0.0) {
        seed.w = seed.w + 1.0;
    } else if (m.x == 0u) {
        seed.x = measurement.x;
        seed.y = min(4.0 * measurement.y, init_var);
        seed.z = seed.z + 1.0;
    } else {
        let x = measurement.x;
        let tau2 = measurement.y;
        let mu = seed.x;
        let s2 = seed.y;
        let variance = s2 + tau2;
        let d = x - mu;
        let gauss = exp(-d * d / (2.0 * variance)) / sqrt(2.0 * 3.14159265358979 * variance);
        let n1 = pi * gauss;
        let n2 = (1.0 - pi) / span;
        let norm = n1 + n2;
        if (norm > 0.0 && norm <= 3.0e38) {
            let c1 = n1 / norm;
            let c2 = 1.0 - c1;
            let shift = d * s2 / variance;
            let s1 = s2 * tau2 / variance;
            seed.x = mu + c1 * shift;
            seed.y = clamp(c1 * s1 + c2 * s2 + c1 * c2 * shift * shift, 1.0e-12, init_var);
            seed.z = seed.z + c1;
            seed.w = seed.w + c2;
        } else {
            seed.w = seed.w + 1.0;
        }
    }
    m.x = min(m.x + 1u, 65535u);
    seed.x = clamp(seed.x, rho_min, rho_max);
    if (m.x >= params.state.x && seed.z / (seed.z + seed.w) < params.inlier.z) {
        seed = vec4<f32>(0.0);
        m = vec2<u32>(0u);
    }
    seeds[index] = seed;
    seed_meta[index] = m;
}

// The frame's refinements: entry `j` of the round robin, the `j`-th active
// pixel from the cursor.
@compute @workgroup_size(64)
fn update(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let j = pixel_index(id, groups);
    if (j >= params.work.x) {
        return;
    }
    let index = active_list[(params.state.w + j) % params.state.z];
    if (!(seeds[index].x > 0.0)) {
        return;
    }
    atomicAdd(&counters[1], 1u);
    let measurement = refine(index);
    if (measurement.x >= 0.0) {
        atomicAdd(&counters[2], 1u);
    }
    fold(index, measurement);
}

@compute @workgroup_size(64)
fn converged(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = pixel_index(id, groups);
    if (i >= pixels()) {
        return;
    }
    let seed = seeds[i];
    var depth = 0.0;
    var confidence = 0.0;
    var views = 0u;
    var deviation = 0.0;
    if (seed.x > 0.0) {
        let ratio = seed.z / (seed.z + seed.w);
        let rel = sqrt(seed.y) / seed.x;
        if (rel <= params.noise.w && ratio >= params.inlier.x) {
            depth = 1.0 / seed.x;
            confidence = ratio;
            views = min(seed_meta[i].x, 255u);
            deviation = rel;
        }
    }
    out_depth[i] = depth;
    out_confidence[i] = confidence;
    out_views[i] = views;
    out_deviation[i] = deviation;
}
