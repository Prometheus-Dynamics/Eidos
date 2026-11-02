// `depth.temporal_filter` (eidos_depth::DepthFilter): one Gaussian seed with
// a Beta inlier ratio per pixel, carried from keyframe to keyframe and
// refined by each new depth map. The seeds stay on the GPU between calls.
//
// Slots (binding = slot + 1): 0 rays, 1 measurement depth, 2 seeds
// (mu, s2, a, b), 3 counts, 4 carried candidates, 5 their (count, target
// pixel), 6 target keys (the lowest variance's bits), 7 target winners (the
// lowest source pixel of that variance), 8-10 converged depth, confidence,
// views.

struct Params {
    cam: Cam,
    // width, height, reset_after, 0
    size: vec4<u32>,
    // next-from-previous rows
    pose: array<vec4<f32>, 3>,
    // uniform outlier density, prior shape, reset inlier, inverse step (1
    // without one)
    model: vec4<f32>,
    // measurement scale, init scale, converged relative deviation, min inlier
    scales: vec4<f32>,
}

const NONE: u32 = 0xffffffffu;

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> rays: array<vec2<f32>>;
@group(0) @binding(2) var<storage, read> measurement: array<f32>;
@group(0) @binding(3) var<storage, read_write> seeds: array<vec4<f32>>;
@group(0) @binding(4) var<storage, read_write> counts: array<u32>;
@group(0) @binding(5) var<storage, read_write> candidates: array<vec4<f32>>;
@group(0) @binding(6) var<storage, read_write> bids: array<vec2<u32>>;
@group(0) @binding(7) var<storage, read_write> keys: array<atomic<u32>>;
@group(0) @binding(8) var<storage, read_write> winners: array<atomic<u32>>;
@group(0) @binding(9) var<storage, read_write> out_depth: array<f32>;
@group(0) @binding(10) var<storage, read_write> out_confidence: array<f32>;
@group(0) @binding(11) var<storage, read_write> out_views: array<u32>;

fn pixel_index(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

fn pixels() -> u32 {
    return params.size.x * params.size.y;
}

@compute @workgroup_size(64)
fn clear_seeds(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = pixel_index(id, groups);
    if (i >= pixels()) {
        return;
    }
    seeds[i] = vec4<f32>(0.0);
    counts[i] = 0u;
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

// Per source seed: its point in the next keyframe, the pixel it lands on,
// and a bid of its variance there.
@compute @workgroup_size(64)
fn carry_scatter(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = pixel_index(id, groups);
    if (i >= pixels()) {
        return;
    }
    bids[i] = vec2<u32>(0u, NONE);
    let seed = seeds[i];
    let ray = rays[i];
    if (!(seed.x > 0.0) || !ray_valid(ray)) {
        return;
    }
    let mu = seed.x;
    let moved = apply_rows(params.pose[0], params.pose[1], params.pose[2], vec3<f32>(ray.x * mu, ray.y * mu, mu));
    if (!(moved.z > 0.0)) {
        return;
    }
    let pixel = project_cam(params.cam, moved);
    if (pixel.x <= -1.0e29) {
        return;
    }
    let u = round_away(pixel.x);
    let v = round_away(pixel.y);
    let width = params.size.x;
    if (!(u >= 0.0 && v >= 0.0 && u <= f32(width - 1u) && v <= f32(params.size.y - 1u))) {
        return;
    }
    let j = u32(v) * width + u32(u);
    let scale = moved.z / mu;
    let s2 = seed.y * scale * scale;
    candidates[i] = vec4<f32>(moved.z, s2, seed.z, seed.w);
    bids[i] = vec2<u32>(counts[i], j);
    // A positive float's bits order as the float does.
    atomicMin(&keys[j], bitcast<u32>(s2));
}

// Of the bids at the lowest variance, the lowest source pixel wins (the
// CPU's scan keeps the first seed of equal variance).
@compute @workgroup_size(64)
fn carry_pick(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = pixel_index(id, groups);
    if (i >= pixels()) {
        return;
    }
    let j = bids[i].y;
    if (j == NONE) {
        return;
    }
    if (bitcast<u32>(candidates[i].y) == atomicLoad(&keys[j])) {
        atomicMin(&winners[j], i);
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
        counts[j] = 0u;
    } else {
        seeds[j] = candidates[w];
        counts[j] = bids[w].x;
    }
}

// Folds in the keyframe's own depth. The mixture's moments are taken in the
// cancellation-free form (the CPU's f64 form loses the spread to f32
// rounding): with c1 + c2 = 1, mean = mu + c1 (mu1 - mu) and spread =
// c1 s1 + c2 s2 + c1 c2 (mu1 - mu)^2.
@compute @workgroup_size(64)
fn update(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = pixel_index(id, groups);
    if (i >= pixels()) {
        return;
    }
    let x = measurement[i];
    if (!(x > 0.0)) {
        return;
    }
    let base = params.model.w * x;
    let meas_rel = base * params.scales.x;
    let init_rel = base * params.scales.y;
    let tau2 = meas_rel * meas_rel;
    let prior = params.model.y;
    let fresh = vec4<f32>(x, init_rel * init_rel, prior, prior);
    var seed = seeds[i];
    if (!(seed.x > 0.0)) {
        seeds[i] = fresh;
        counts[i] = 1u;
        return;
    }
    let mu = seed.x;
    let s2 = seed.y;
    let pi = seed.z / (seed.z + seed.w);
    let variance = s2 + tau2;
    let d = x - mu;
    let gauss = exp(-d * d / (2.0 * variance)) / sqrt(2.0 * 3.14159265358979 * variance);
    let n1 = pi * gauss;
    let n2 = (1.0 - pi) * params.model.x;
    let norm = n1 + n2;
    if (!(norm > 0.0 && norm <= 3.0e38)) {
        return;
    }
    let c1 = n1 / norm;
    let c2 = n2 / norm;
    let shift = d * s2 / variance;
    let s1 = s2 * tau2 / variance;
    let spread = c1 * s1 + c2 * s2 + c1 * c2 * shift * shift;
    seed = vec4<f32>(mu + c1 * shift, max(spread, 1.0e-12), seed.z + c1, seed.w + (1.0 - c1));
    let n = min(counts[i] + 1u, 255u);
    if (n >= params.size.z && seed.z / (seed.z + seed.w) < params.model.z) {
        seeds[i] = fresh;
        counts[i] = 1u;
        return;
    }
    seeds[i] = seed;
    counts[i] = n;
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
    if (seed.x > 0.0) {
        let ratio = seed.z / (seed.z + seed.w);
        if (sqrt(seed.y) / seed.x <= params.scales.z && ratio >= params.scales.w) {
            depth = seed.x;
            confidence = ratio;
            views = counts[i];
        }
    }
    out_depth[i] = depth;
    out_confidence[i] = confidence;
    out_views[i] = views;
}
