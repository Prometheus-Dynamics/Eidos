// The voxel update of `eidos_reconstruction::TsdfIntegrator` on the GPU: one
// workgroup per visited block, eight voxels per invocation, each voxel's
// signed distance, weight and grey folded in as the CPU's `update_blocks`
// does, rule for rule. The CPU walks the image and allocates the blocks;
// the volume stays here, two words a voxel (the CPU's codes: tsdf | weight
// << 16, grey | grey weight << 16).
//
// The voxel centres are the CPU's f64 centres rounded to f32: each block's
// camera-frame origin and the per-axis steps come as (hi, lo) f32 pairs and
// are summed exactly (two-sum, additions only) before the one rounding. The
// fisheye projection is the CPU's f32 one (`FisheyeF32`, its polynomial
// arctangent), op for op; the pinhole one, which the CPU runs in f64, and
// the range per depth run in f32. Rounding is half away from zero, as
// Rust's `round`.
//
// Portable: packed u32 buffers, no atomics, no subgroups, 64 invocations,
// 5 storage buffers.

//@ common
struct Params {
    width: u32,
    height: u32,
    blocks: u32,
    new_from: u32,
    // Bit 0: fisheye; 1: store grey; 2: the image has grey; 3: weights;
    // 4: free-space carving; 5: weight drop-off.
    flags: u32,
    levels: u32,
    tile_shift: u32,
    // Blocks per volume page (a page is a buffer or an atlas texture).
    page_blocks: u32,
    min_depth: f32,
    max_depth: f32,
    truncation: f32,
    voxel: f32,
    max_weight: f32,
    weight_scale: f32,
    silhouette_weight: f32,
    focal: f32,
    // fx, fy, cx, cy
    k: vec4<f32>,
    // skew, k1..k3 / pinhole k1, k2, k3
    k2: vec4<f32>,
    // fisheye k4 / pinhole k4, k5, k6, p1
    k3: vec4<f32>,
    // pinhole p2
    k4: vec4<f32>,
    // Per level: tiles across (x), the level's first tile (y).
    level: array<vec4<u32>, 16>,
    // Per axis a and k in 0..8: k * step_a, hi in xyz of [3 a + ... ] (see
    // `steps`); 48 entries: hi for axis 0 (8), lo for axis 0 (8), ...
    steps: array<vec4<f32>, 48>,
}

// A visited block: its index, then its camera-frame origin (the centre of
// its first voxel) as hi.xyz and lo.xyz.
struct Visit {
    block: u32,
    hx: f32,
    hy: f32,
    hz: f32,
    _pad: u32,
    lx: f32,
    ly: f32,
    lz: f32,
}

const TSDF_SCALE: f32 = 32767.0;
const UNOBSERVED: u32 = 32767u;
const GREY_SCALE: f32 = 65535.0 / 255.0;
const GREY_WEIGHT_SCALE: f32 = 256.0;
const TAN_PI_8: f32 = 0.41421356;
const TAN_3PI_8: f32 = 2.4142136;
const FRAC_PI_2: f32 = 1.5707964;
const FRAC_PI_4: f32 = 0.7853982;

fn flag(bit: u32) -> bool {
    return (params.flags & (1u << bit)) != 0u;
}

// Rust's `f32::round`: half away from zero.
fn round_away(x: f32) -> f32 {
    return sign(x) * floor(abs(x) + 0.5);
}

// The exact sum of two f32s as (sum, error).
fn two_sum(a: f32, b: f32) -> vec2<f32> {
    let s = a + b;
    let bb = s - a;
    let err = (a - (s - bb)) + (b - bb);
    return vec2<f32>(s, err);
}

fn atan_reduced(x: f32) -> f32 {
    let z = x * x;
    let poly = ((8.0537445e-2 * z - 1.3877686e-1) * z + 1.9977711e-1) * z - 3.333295e-1;
    return x + x * z * poly;
}

fn atan_f32(x: f32) -> f32 {
    if (x > TAN_3PI_8) {
        return FRAC_PI_2 - atan_reduced(1.0 / x);
    } else if (x > TAN_PI_8) {
        return FRAC_PI_4 + atan_reduced((x - 1.0) / (x + 1.0));
    }
    return atan_reduced(x);
}

// The pixel of camera point `p`, or a flag (z) of 0 when none.
fn project(p: vec3<f32>) -> vec3<f32> {
    if (!(p.z > 1.0e-9)) {
        return vec3<f32>(0.0);
    }
    let x = p.x / p.z;
    let y = p.y / p.z;
    var u = 0.0;
    var v = 0.0;
    if (flag(0u)) {
        let r = sqrt(x * x + y * y);
        var scale = 1.0;
        if (r > 1.0e-6 && r < 1.0e30) {
            let theta = atan_f32(r);
            let t2 = theta * theta;
            let t4 = t2 * t2;
            let t6 = t4 * t2;
            let t8 = t4 * t4;
            let theta_d = theta * (1.0 + params.k2.y * t2 + params.k2.z * t4 + params.k2.w * t6 + params.k3.x * t8);
            scale = theta_d / r;
        }
        let xs = x * scale;
        let ys = y * scale;
        u = params.k.x * xs + params.k2.x * ys + params.k.z;
        v = params.k.y * ys + params.k.w;
    } else {
        let r2 = x * x + y * y;
        let r4 = r2 * r2;
        let r6 = r4 * r2;
        let num = 1.0 + params.k2.y * r2 + params.k2.z * r4 + params.k2.w * r6;
        let den = 1.0 + params.k3.x * r2 + params.k3.y * r4 + params.k3.z * r6;
        var radial = num;
        if (abs(den) > 1.0e-12) {
            radial = num / den;
        }
        let xy2 = 2.0 * x * y;
        let dx = x * radial + params.k3.w * xy2 + params.k4.x * (r2 + 2.0 * x * x);
        let dy = y * radial + params.k3.w * (r2 + 2.0 * y * y) + params.k4.x * xy2;
        u = params.k.x * dx + params.k2.x * dy + params.k.z;
        v = params.k.y * dy + params.k.w;
    }
    if (!(abs(u) < 1.0e30 && abs(v) < 1.0e30)) {
        return vec3<f32>(0.0);
    }
    return vec3<f32>(u, v, 1.0);
}

fn depth_at(x: u32, y: u32) -> f32 {
    return image[y * params.width + x];
}

fn weight_at(x: u32, y: u32) -> f32 {
    if (!flag(3u)) {
        return 1.0;
    }
    return image[params.width * params.height + y * params.width + x];
}

fn grey_at(x: u32, y: u32) -> u32 {
    let i = y * params.width + x;
    return (greys[i >> 2u] >> ((i & 3u) * 8u)) & 255u;
}

fn in_range(d: f32) -> bool {
    return d >= params.min_depth && d <= params.max_depth;
}

// The depth at sub-pixel (u, v) interpolated between the four pixels around
// it when all four are in range and within `tolerance`; NaN-free: the flag
// (y) says whether it applies.
fn bilinear_depth(u: f32, v: f32, tolerance: f32) -> vec2<f32> {
    let x0 = floor(u);
    let y0 = floor(v);
    if (x0 < 0.0 || y0 < 0.0) {
        return vec2<f32>(0.0);
    }
    let x = u32(x0);
    let y = u32(y0);
    if (x + 1u >= params.width || y + 1u >= params.height) {
        return vec2<f32>(0.0);
    }
    let d0 = depth_at(x, y);
    let d1 = depth_at(x + 1u, y);
    let d2 = depth_at(x, y + 1u);
    let d3 = depth_at(x + 1u, y + 1u);
    if (!(in_range(d0) && in_range(d1) && in_range(d2) && in_range(d3))) {
        return vec2<f32>(0.0);
    }
    let lo = min(min(d0, d1), min(d2, d3));
    let hi = max(max(d0, d1), max(d2, d3));
    if (hi - lo > tolerance) {
        return vec2<f32>(0.0);
    }
    let fx = u - x0;
    let fy = v - y0;
    let top = d0 + (d1 - d0) * fx;
    let bottom = d2 + (d3 - d2) * fx;
    return vec2<f32>(top + (bottom - top) * fy, 1.0);
}

// The nearest and farthest depths within at least `radius` pixels of (x, y).
fn around(x: u32, y: u32, radius: f32) -> vec2<f32> {
    var level = 0u;
    var tile = f32(1u << params.tile_shift);
    while (tile < radius && level + 1u < params.levels) {
        level++;
        tile *= 2.0;
    }
    let shift = params.tile_shift + level;
    let l = params.level[level];
    return bounds[l.y + (y >> shift) * l.x + (x >> shift)];
}

fn step_hi(axis: u32, k: u32) -> vec3<f32> {
    return params.steps[axis * 16u + k].xyz;
}

fn step_lo(axis: u32, k: u32) -> vec3<f32> {
    return params.steps[axis * 16u + 8u + k].xyz;
}

// Voxel `local` of visited block `visit` updated from the image: `old` is its
// two words (unobserved for a block this integration allocated), the result
// its new ones (the same where the image does not touch it).
fn update_voxel(visit: Visit, local: u32, old: vec2<u32>) -> vec2<u32> {
    let truncation = params.truncation;
    let depth_tolerance = 0.5 * truncation;
    let grey_band = min(truncation, 2.0 * params.voxel);
    let dropoff_span = max(truncation - params.voxel, 1.0e-6);
    let inv_truncation = 1.0 / truncation;
    let ix = local & 7u;
    let iy = (local >> 3u) & 7u;
    let iz = local >> 6u;
    // The centre: origin + ix step_x + iy step_y + iz step_z, exactly, then
    // rounded once.
    var hi = vec3<f32>(visit.hx, visit.hy, visit.hz);
    var lo = vec3<f32>(visit.lx, visit.ly, visit.lz);
    let parts = array<vec3<f32>, 3>(step_hi(0u, ix), step_hi(1u, iy), step_hi(2u, iz));
    let parts_lo = array<vec3<f32>, 3>(step_lo(0u, ix), step_lo(1u, iy), step_lo(2u, iz));
    for (var a = 0u; a < 3u; a++) {
        let sx = two_sum(hi.x, parts[a].x);
        let sy = two_sum(hi.y, parts[a].y);
        let sz = two_sum(hi.z, parts[a].z);
        hi = vec3<f32>(sx.x, sy.x, sz.x);
        lo = lo + vec3<f32>(sx.y, sy.y, sz.y) + parts_lo[a];
    }
    let p = hi + lo;
    // `p[2] <= min_depth / 2` on the f64 centre: hi + lo decides it.
    if (hi.z + lo.z <= params.min_depth * 0.5) {
        return old;
    }
    let pixel = project(p);
    if (pixel.z == 0.0) {
        return old;
    }
    let fu = floor(pixel.x + 0.5);
    let fv = floor(pixel.y + 0.5);
    if (fu < 0.0 || fv < 0.0 || fu >= f32(params.width) || fv >= f32(params.height)) {
        return old;
    }
    let u = u32(fu);
    let v = u32(fv);
    var depth = depth_at(u, v);
    if (!in_range(depth)) {
        return old;
    }
    var weight = weight_at(u, v);
    if (!(weight > 0.0 && weight < 3.0e38)) {
        return old;
    }
    let z = p.z;
    if (depth + depth_tolerance - z < -truncation) {
        return old;
    }
    let interpolated = bilinear_depth(pixel.x, pixel.y, depth_tolerance);
    if (interpolated.y > 0.5) {
        depth = interpolated.x;
    }
    let range_per_depth = sqrt(p.x * p.x + p.y * p.y + p.z * p.z) / p.z;
    let sdf = (depth - z) * range_per_depth;
    if (sdf < -truncation) {
        return old;
    }
    let radius = params.focal * truncation / p.z;
    if (sdf > truncation) {
        let nearest = around(u, v, radius).x;
        if (nearest - z > truncation) {
            if (!flag(4u)) {
                return old;
            }
        } else {
            weight *= params.silhouette_weight;
            if (weight <= 0.0) {
                return old;
            }
        }
    } else if (sdf < 0.0) {
        let farthest = around(u, v, radius).y;
        if (farthest - z > truncation) {
            weight *= params.silhouette_weight;
            if (weight <= 0.0) {
                return old;
            }
        }
    }
    if (flag(5u) && sdf < -params.voxel) {
        weight *= (truncation + sdf) / dropoff_span;
        if (weight <= 0.0) {
            return old;
        }
    }
    let observed = min(sdf * inv_truncation, 1.0);
    var w0 = old.x;
    var w1 = old.y;
    let stored = f32(bitcast<i32>((w0 & 0xffffu) << 16u) >> 16u) / TSDF_SCALE;
    let old_weight = f32(w0 >> 16u) / params.weight_scale;
    let total = old_weight + weight;
    let tsdf = round_away(clamp((stored * old_weight + observed * weight) / total, -1.0, 1.0) * TSDF_SCALE);
    let capped = min(total, params.max_weight);
    var code = 0u;
    if (capped > 0.0) {
        code = u32(clamp(round_away(capped * params.weight_scale), 1.0, 65535.0));
    }
    w0 = (u32(i32(tsdf)) & 0xffffu) | (code << 16u);
    if (flag(1u) && flag(2u) && abs(sdf) <= grey_band) {
        let old_grey = f32(w1 >> 16u) / GREY_WEIGHT_SCALE;
        let grey_total = old_grey + weight;
        let average = (f32(w1 & 0xffffu) / GREY_SCALE * old_grey + f32(grey_at(u, v)) * weight) / grey_total;
        let g = u32(round_away(average * GREY_SCALE));
        let gw = u32(round_away(min(grey_total, params.max_weight) * GREY_WEIGHT_SCALE));
        w1 = (g & 0xffffu) | (gw << 16u);
    }
    return vec2<u32>(w0, w1);
}

//@ compute
// The compute form: one workgroup per visited block, eight voxels per
// invocation, the volume in storage buffer pages (two words a voxel); one
// dispatch a page, over its visits.
@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> visits: array<Visit>;
// depth (f32) per pixel, then the weight (f32) per pixel.
@group(0) @binding(2) var<storage, read> image: array<f32>;
@group(0) @binding(3) var<storage, read> greys: array<u32>;
@group(0) @binding(4) var<storage, read> bounds: array<vec2<f32>>;
@group(0) @binding(5) var<storage, read_write> volume: array<u32>;
// The page's visits: the first, and how many.
@group(0) @binding(6) var<uniform> page: vec4<u32>;

@compute @workgroup_size(64)
fn integrate(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) lid: u32,
             @builtin(num_workgroups) groups: vec3<u32>) {
    let vi = wg.x + wg.y * groups.x;
    if (vi >= page.y) {
        return;
    }
    let visit = visits[page.x + vi];
    let fresh = visit.block >= params.new_from;
    let base = (visit.block % params.page_blocks) * 512u;
    for (var j = 0u; j < 8u; j++) {
        let local = lid + 64u * j;
        let at = 2u * (base + local);
        var old = vec2<u32>(volume[at], volume[at + 1u]);
        if (fresh) {
            old = vec2<u32>(UNOBSERVED, 0u);
        }
        let next = update_voxel(visit, local, old);
        volume[at] = next.x;
        volume[at + 1u] = next.y;
    }
}

//@ fragment
// The fragment form: the volume in atlas texture pages (rgba16uint: tsdf,
// weight, grey, grey weight codes), a block a 64x8 tile (eight z slices of
// 8x8 side by side), 64 tiles to a row. Per page, one draw over its visits'
// tiles in the scratch atlas (visit i at tile i) reads the page and writes
// the updated voxels there, and a second copies them back.
@group(0) @binding(0) var atlas: texture_2d<u32>;
@group(0) @binding(1) var<storage, read> params: Params;
@group(0) @binding(2) var<storage, read> visits: array<Visit>;
@group(0) @binding(3) var<storage, read> image: array<f32>;
@group(0) @binding(4) var<storage, read> greys: array<u32>;
@group(0) @binding(5) var<storage, read> bounds: array<vec2<f32>>;

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<u32> {
    let a = vec2<u32>(pos.xy);
    let visit = visits[(a.y / 8u) * 64u + a.x / 64u];
    let within = vec2<u32>(a.x % 64u, a.y % 8u);
    let local = (within.x % 8u) + 8u * within.y + 64u * (within.x / 8u);
    var old: vec2<u32>;
    if (visit.block >= params.new_from) {
        old = vec2<u32>(UNOBSERVED, 0u);
    } else {
        let slot = visit.block % params.page_blocks;
        let at = vec2<u32>((slot % 64u) * 64u, (slot / 64u) * 8u) + within;
        let t = textureLoad(atlas, vec2<i32>(at), 0);
        old = vec2<u32>(t.x | (t.y << 16u), t.z | (t.w << 16u));
    }
    let next = update_voxel(visit, local, old);
    return vec4<u32>(next.x & 0xffffu, next.x >> 16u, next.y & 0xffffu, next.y >> 16u);
}

//@ copy
// The updated tiles back from the scratch atlas into a page: per page slot,
// its visit's scratch tile.
@group(0) @binding(0) var scratch: texture_2d<u32>;
@group(0) @binding(1) var<storage, read> slot_visit: array<u32>;

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<u32> {
    let a = vec2<u32>(pos.xy);
    let i = slot_visit[(a.y / 8u) * 64u + a.x / 64u];
    let at = vec2<u32>((i % 64u) * 64u + a.x % 64u, (i / 64u) * 8u + a.y % 8u);
    return textureLoad(scratch, vec2<i32>(at), 0);
}
