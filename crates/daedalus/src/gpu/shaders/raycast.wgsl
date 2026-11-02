// `reconstruction.tsdf_raycast` (eidos_reconstruction::Raycaster::render):
// one invocation per pixel marches its ray through the volume's blocks
// (Amanatides and Woo over the block grid, unallocated blocks skipped),
// stepping by the stored distance, and stops at the first change from
// positive to negative (a linear root and one secant refinement); the
// normal is the trilinear interpolant's gradient there. The CPU's march in
// f32.
//
// Slots (binding = slot + 1): 0 rays (x, y, range per depth, 0; range 0
// where invalid), 1 voxel words (two a voxel, block after block), 2 the
// block hash (x, y, z, block; block -1 empty), 3-5 depth, normal, grey.

const BIG: f32 = 3.0e38;
const MAX_STEPS: u32 = 1000000u;

struct Params {
    // reference-from-camera rows
    pose: array<vec4<f32>, 3>,
    // lo corner, voxel size
    lo: vec4<f32>,
    // hi corner, block size
    hi: vec4<f32>,
    // truncation, min step, min weight, weight scale
    march: vec4<f32>,
    // min depth, max depth, grey scale, coordinate limit
    range: vec4<f32>,
    // pixels, hash mask, has grey, 0
    size: vec4<u32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> rays: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> words: array<u32>;
@group(0) @binding(3) var<storage, read> table: array<vec4<i32>>;
@group(0) @binding(4) var<storage, read_write> out_depth: array<f32>;
@group(0) @binding(5) var<storage, read_write> out_normal: array<vec4<f32>>;
@group(0) @binding(6) var<storage, read_write> out_grey: array<f32>;

fn hash_slot(c: vec3<i32>) -> u32 {
    let h = (u32(c.x) * 73856093u) ^ (u32(c.y) * 19349663u) ^ (u32(c.z) * 83492791u);
    return h & params.size.y;
}

// The block at block coordinates `c`, or -1.
fn block_index(c: vec3<i32>) -> i32 {
    var slot = hash_slot(c);
    for (var probe = 0u; probe <= params.size.y; probe = probe + 1u) {
        let e = table[slot];
        if (e.w < 0) {
            return -1;
        }
        if (all(e.xyz == c)) {
            return e.w;
        }
        slot = (slot + 1u) & params.size.y;
    }
    return -1;
}

// The flat voxel index of global voxel `c`, or -1.
fn voxel_index(c: vec3<i32>) -> i32 {
    let b = block_index(c >> vec3<u32>(3u));
    if (b < 0) {
        return -1;
    }
    let local = (c.x & 7) | ((c.y & 7) << 3u) | ((c.z & 7) << 6u);
    return b * 512 + local;
}

// The stored signed distance of voxel `i`, or BIG when under the weight.
fn observed(i: i32) -> f32 {
    if (i < 0) {
        return BIG;
    }
    let w0 = words[2u * u32(i)];
    let weight = f32(w0 >> 16u) / params.march.w;
    if (weight <= 0.0 || weight < params.march.z) {
        return BIG;
    }
    // The low half as a signed 16-bit code.
    let code = i32(w0 << 16u) >> 16u;
    return f32(code) / 32767.0;
}

fn grey_of(i: i32) -> f32 {
    return f32(words[2u * u32(i) + 1u] & 0xffffu) / params.range.z;
}

struct Corners {
    ok: bool,
    base: vec3<i32>,
    frac: vec3<f32>,
}

fn corners(p: vec3<f32>) -> Corners {
    var out: Corners;
    out.ok = false;
    let g = p / params.lo.w - vec3<f32>(0.5);
    let limit = params.range.w;
    if (!(all(g >= vec3<f32>(-limit)) && all(g < vec3<f32>(limit - 1.0)))) {
        return out;
    }
    let f = floor(g);
    out.base = vec3<i32>(f);
    out.frac = g - f;
    out.ok = true;
    return out;
}

fn corner(c: Corners, k: u32) -> vec3<i32> {
    return c.base + vec3<i32>(i32(k & 1u), i32((k >> 1u) & 1u), i32(k >> 2u));
}

// The trilinear value at `p`, or BIG where a corner is unobserved.
fn value_at(p: vec3<f32>) -> f32 {
    let c = corners(p);
    if (!c.ok) {
        return BIG;
    }
    var v: array<f32, 8>;
    for (var k = 0u; k < 8u; k = k + 1u) {
        let t = observed(voxel_index(corner(c, k)));
        if (t >= BIG) {
            return BIG;
        }
        v[k] = t;
    }
    let f = c.frac;
    let y0 = lerp(lerp(v[0], v[1], f.x), lerp(v[2], v[3], f.x), f.y);
    let y1 = lerp(lerp(v[4], v[5], f.x), lerp(v[6], v[7], f.x), f.y);
    return lerp(y0, y1, f.z);
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    return a + (b - a) * t;
}

fn at(origin: vec3<f32>, direction: vec3<f32>, s: f32) -> vec3<f32> {
    return origin + direction * s;
}

// The first positive-to-negative crossing in `[start, end]`, or -1.
fn march(origin: vec3<f32>, direction: vec3<f32>, start: f32, end: f32) -> f32 {
    let block = params.hi.w;
    let truncation = params.march.x;
    let min_step = params.march.y;
    let first = at(origin, direction, start);
    if (!all(abs(first / block) < vec3<f32>(1.0e9))) {
        return -1.0;
    }
    var cell = vec3<i32>(floor(first / block));
    var stride = vec3<i32>(0);
    var next = vec3<f32>(BIG);
    var delta = vec3<f32>(BIG);
    for (var axis = 0u; axis < 3u; axis = axis + 1u) {
        let d = direction[axis];
        if (d > 1.0e-12) {
            stride[axis] = 1;
            delta[axis] = block / d;
            next[axis] = start + ((f32(cell[axis]) + 1.0) * block - first[axis]) / d;
        } else if (d < -1.0e-12) {
            stride[axis] = -1;
            delta[axis] = -block / d;
            next[axis] = start + (f32(cell[axis]) * block - first[axis]) / d;
        }
    }
    var s = start;
    var has_previous = false;
    var s_prev = 0.0;
    var f_prev = 0.0;
    var budget = MAX_STEPS;
    loop {
        let exit = min(min(next.x, next.y), min(next.z, end));
        if (block_index(cell) >= 0) {
            while (s < exit) {
                budget = budget - 1u;
                if (budget == 0u) {
                    return -1.0;
                }
                let value = value_at(at(origin, direction, s));
                if (value >= BIG) {
                    has_previous = false;
                    s = s + 2.0 * min_step;
                    continue;
                }
                if (value < 0.0) {
                    if (!has_previous) {
                        return -1.0;
                    }
                    var root = s_prev + (s - s_prev) * f_prev / (f_prev - value);
                    let mid = value_at(at(origin, direction, root));
                    if (mid < BIG) {
                        if (mid > 0.0) {
                            root = root + (s - root) * mid / (mid - value);
                        } else if (mid < 0.0) {
                            root = s_prev + (root - s_prev) * f_prev / (f_prev - mid);
                        }
                    }
                    return root;
                }
                has_previous = true;
                s_prev = s;
                f_prev = value;
                s = s + clamp(value * truncation * 0.8, min_step, block);
            }
        } else {
            has_previous = false;
            s = max(s, exit);
        }
        if (exit >= end) {
            return -1.0;
        }
        loop {
            if (!(min(min(next.x, next.y), next.z) <= s)) {
                break;
            }
            budget = budget - 1u;
            if (budget == 0u) {
                return -1.0;
            }
            var axis = 2u;
            if (next.x <= next.y && next.x <= next.z) {
                axis = 0u;
            } else if (next.y <= next.z) {
                axis = 1u;
            }
            cell[axis] = cell[axis] + stride[axis];
            next[axis] = next[axis] + delta[axis];
            if (next[axis] - delta[axis] >= end) {
                return -1.0;
            }
        }
    }
    return -1.0;
}

@compute @workgroup_size(64)
fn raycast(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let pixel = id.x + id.y * groups.x * 64u;
    if (pixel >= params.size.x) {
        return;
    }
    out_depth[pixel] = 0.0;
    out_normal[pixel] = vec4<f32>(0.0);
    out_grey[pixel] = 0.0;
    let ray = rays[pixel];
    let per_depth = ray.z;
    if (!(per_depth > 0.0)) {
        return;
    }
    let local = vec3<f32>(ray.x / per_depth, ray.y / per_depth, 1.0 / per_depth);
    let r0 = params.pose[0];
    let r1 = params.pose[1];
    let r2 = params.pose[2];
    let direction = vec3<f32>(dot(r0.xyz, local), dot(r1.xyz, local), dot(r2.xyz, local));
    let origin = vec3<f32>(r0.w, r1.w, r2.w);
    var s = params.range.x * per_depth;
    var end = params.range.y * per_depth;
    for (var axis = 0u; axis < 3u; axis = axis + 1u) {
        let d = direction[axis];
        if (abs(d) < 1.0e-12) {
            if (origin[axis] < params.lo[axis] || origin[axis] > params.hi[axis]) {
                end = -BIG;
            }
            continue;
        }
        let t0 = (params.lo[axis] - origin[axis]) / d;
        let t1 = (params.hi[axis] - origin[axis]) / d;
        s = max(s, min(t0, t1));
        end = min(end, max(t0, t1));
    }
    if (!(s < end)) {
        return;
    }
    let root = march(origin, direction, s, end);
    if (root < 0.0) {
        return;
    }
    // The sample at the root: all eight corners observed, the value's
    // gradient and the grey.
    let p = at(origin, direction, root);
    let c = corners(p);
    if (!c.ok) {
        return;
    }
    var v: array<f32, 8>;
    var g: array<f32, 8>;
    for (var k = 0u; k < 8u; k = k + 1u) {
        let i = voxel_index(corner(c, k));
        let t = observed(i);
        if (t >= BIG) {
            return;
        }
        v[k] = t;
        g[k] = 0.0;
        if (params.size.z != 0u) {
            g[k] = grey_of(i);
        }
    }
    let f = c.frac;
    let x00 = lerp(v[0], v[1], f.x);
    let x10 = lerp(v[2], v[3], f.x);
    let x01 = lerp(v[4], v[5], f.x);
    let x11 = lerp(v[6], v[7], f.x);
    let y0 = lerp(x00, x10, f.y);
    let y1 = lerp(x01, x11, f.y);
    let dx = lerp(lerp(v[1] - v[0], v[3] - v[2], f.y), lerp(v[5] - v[4], v[7] - v[6], f.y), f.z);
    let dy = lerp(x10 - x00, x11 - x01, f.z);
    let dz = y1 - y0;
    let grey = lerp(
        lerp(lerp(g[0], g[1], f.x), lerp(g[2], g[3], f.x), f.y),
        lerp(lerp(g[4], g[5], f.x), lerp(g[6], g[7], f.x), f.y),
        f.z,
    );
    // The gradient rotated into the camera frame (the pose's transpose).
    let n = vec3<f32>(
        r0.x * dx + r1.x * dy + r2.x * dz,
        r0.y * dx + r1.y * dy + r2.y * dz,
        r0.z * dx + r1.z * dy + r2.z * dz,
    );
    let norm = sqrt(dot(n, n));
    var normal = vec3<f32>(0.0);
    if (norm > 0.0 && norm < BIG) {
        normal = n / norm;
    }
    out_depth[pixel] = root / per_depth;
    out_normal[pixel] = vec4<f32>(normal, 0.0);
    out_grey[pixel] = grey;
}
