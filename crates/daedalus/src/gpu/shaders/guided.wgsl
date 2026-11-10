// `mapping.guided` (eidos_mapping's guided template build and alignment:
// `guided_template` and `guided_align`) on the GPU, after exact.wgsl: one
// invocation per job, every f32 operation of the CPU's unfused and in its
// order (exact_keep between the steps of a chain, exact_mul, exact_div and
// exact_sqrt).
//
// - `template_jobs`: the reference warped onto the template grid (the
//   bilinear taps of `RefLevel::at`, `None` off the grid), its gradients,
//   zero mean, Hessian and the texture test.
// - `align_jobs`: the warp test, the coarse template and its
//   inverse-compositional steps on level 1, the fine ones on level 0, and
//   the correlation at the end, as `align` runs them.
//
// Slots (binding = slot + 1): 0 jobs (template: 100 words of reference
// bytes, x, y, 4 inverse; align: two references of 102 words, x, y, 4
// warp), 1 level 0 bytes, 2 level 1 bytes, 3 results (template: status,
// 64 values, 64 gx, 64 gy, 4 hinv, norm; align: status, x, y, zncc, stale).

struct Params {
    // jobs, level 0 width, height, -
    size: vec4<u32>,
    // level 1 width, height, -, exact zero bits
    level1: vec4<u32>,
    // the f32 constants: 1e-3, 1e-6, 0.8, 1.25
    k0: vec4<u32>,
    // 0.25, 256 (the texture floor), -, -
    k1: vec4<u32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> jobs: array<u32>;
@group(0) @binding(2) var<storage, read> lvl0: array<u32>;
@group(0) @binding(3) var<storage, read> lvl1: array<u32>;
@group(0) @binding(4) var<storage, read_write> results: array<u32>;

const SIDE: u32 = 8u;
const TSIDE: u32 = 10u;
const REF_SIDE: u32 = 20u;
const REF_WORDS: u32 = 102u;
const TEMPLATE_JOB: u32 = 106u;
const ALIGN_JOB: u32 = 210u;
const TEMPLATE_OUT: u32 = 198u;
const ALIGN_OUT: u32 = 5u;

var<private> tpl_value: array<f32, 64>;
var<private> tpl_gx: array<f32, 64>;
var<private> tpl_gy: array<f32, 64>;
var<private> tpl_hinv: array<f32, 4>;
var<private> tpl_norm: f32;
var<private> samples: array<f32, 100>;
var<private> win: array<f32, 64>;

fn flat64(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

fn kf(i: u32) -> f32 {
    return bitcast<f32>(i);
}

fn finite32(x: f32) -> bool {
    return (bitcast<u32>(x) & 0x7f800000u) != 0x7f800000u;
}

fn ref_byte(base: u32, i: u32) -> f32 {
    return f32((jobs[base + (i >> 2u)] >> ((i & 3u) * 8u)) & 0xffu);
}

// `RefLevel::at` of the reference whose words start at `base`; `ok` false
// off the grid.
var<private> at_ok: bool;

fn ref_at(base: u32, x: f32, y: f32) -> f32 {
    let top = f32(REF_SIDE - 1u);
    if (!(x >= 0.0 && y >= 0.0 && x < top && y < top)) {
        at_ok = false;
        return 0.0;
    }
    let x0 = u32(x);
    let y0 = u32(y);
    let fx = exact_keep(x - f32(x0));
    let fy = exact_keep(y - f32(y0));
    let i = y0 * REF_SIDE + x0;
    let a = ref_byte(base, i);
    let b = ref_byte(base, i + 1u);
    let c = ref_byte(base, i + REF_SIDE);
    let d = ref_byte(base, i + REF_SIDE + 1u);
    let upper = exact_keep(a + exact_mul(exact_keep(b - a), fx));
    let lower = exact_keep(c + exact_mul(exact_keep(d - c), fx));
    return exact_keep(exact_mul(upper, exact_keep(1.0 - fy)) + exact_mul(lower, fy));
}

// `Template::build`: the template of the reference at `base` (its x, y
// after the 100 words) warped by `inv` into the private template; false
// where `build` gives `None`.
fn build(base: u32, inv: vec4<f32>) -> bool {
    let lx = kf(jobs[base + 100u]);
    let ly = kf(jobs[base + 101u]);
    at_ok = true;
    for (var j = 0u; j < TSIDE; j++) {
        let dy = f32(j) - 4.5;
        for (var i = 0u; i < TSIDE; i++) {
            let dx = f32(i) - 4.5;
            let sx = exact_keep(exact_keep(lx + exact_mul(inv.x, dx)) + exact_mul(inv.y, dy));
            let sy = exact_keep(exact_keep(ly + exact_mul(inv.z, dx)) + exact_mul(inv.w, dy));
            samples[j * TSIDE + i] = ref_at(base, sx, sy);
            if (!at_ok) {
                return false;
            }
        }
    }
    var sum = 0.0;
    var hxx = 0.0;
    var hxy = 0.0;
    var hyy = 0.0;
    for (var j = 0u; j < SIDE; j++) {
        for (var i = 0u; i < SIDE; i++) {
            let k = (j + 1u) * TSIDE + i + 1u;
            let o = j * SIDE + i;
            let x = exact_mul(0.5, exact_keep(samples[k + 1u] - samples[k - 1u]));
            let y = exact_mul(0.5, exact_keep(samples[k + TSIDE] - samples[k - TSIDE]));
            tpl_value[o] = samples[k];
            sum = exact_keep(sum + samples[k]);
            tpl_gx[o] = x;
            tpl_gy[o] = y;
            hxx = exact_keep(hxx + exact_mul(x, x));
            hxy = exact_keep(hxy + exact_mul(x, y));
            hyy = exact_keep(hyy + exact_mul(y, y));
        }
    }
    let mean = exact_div(sum, 64.0);
    var norm = 0.0;
    for (var o = 0u; o < 64u; o++) {
        let v = exact_keep(tpl_value[o] - mean);
        tpl_value[o] = v;
        norm = exact_keep(norm + exact_mul(v, v));
    }
    let det = exact_keep(exact_mul(hxx, hyy) - exact_mul(hxy, hxy));
    let trace = exact_keep(hxx + hyy);
    let diff = exact_keep(hxx - hyy);
    let under = exact_keep(exact_mul(diff, diff) + exact_mul(exact_mul(4.0, hxy), hxy));
    let min_eig = exact_mul(0.5, exact_keep(trace - exact_sqrt(under)));
    if (!(det > 0.0) || min_eig < kf(params.k1.y)) {
        return false;
    }
    tpl_hinv = array<f32, 4>(
        exact_div(hyy, det),
        exact_div(-hxy, det),
        exact_div(-hxy, det),
        exact_div(hxx, det),
    );
    tpl_norm = norm;
    return true;
}

fn level_byte(level: u32, i: u32) -> f32 {
    if (level == 0u) {
        return f32((lvl0[i >> 2u] >> ((i & 3u) * 8u)) & 0xffu);
    }
    return f32((lvl1[i >> 2u] >> ((i & 3u) * 8u)) & 0xffu);
}

// `window`: the zero-mean bilinear 8x8 window of a level centred at (x, y)
// into `win`; false when a tap leaves the image.
fn window(level: u32, x: f32, y: f32) -> bool {
    var w = params.size.y;
    var h = params.size.z;
    if (level == 1u) {
        w = params.level1.x;
        h = params.level1.y;
    }
    let left = exact_keep(x - 3.5);
    let top = exact_keep(y - 3.5);
    if (!(left >= 0.0 && top >= 0.0) || exact_keep(left + 8.0) >= f32(w) || exact_keep(top + 8.0) >= f32(h)) {
        return false;
    }
    let x0 = u32(left);
    let y0 = u32(top);
    let fx = exact_keep(left - f32(x0));
    let fy = exact_keep(top - f32(y0));
    let gx = exact_keep(1.0 - fx);
    let gy = exact_keep(1.0 - fy);
    let w00 = exact_mul(gx, gy);
    let w01 = exact_mul(fx, gy);
    let w10 = exact_mul(gx, fy);
    let w11 = exact_mul(fx, fy);
    var sums: array<f32, 8>;
    for (var i = 0u; i < SIDE; i++) {
        sums[i] = 0.0;
    }
    for (var j = 0u; j < SIDE; j++) {
        let r0 = (y0 + j) * w + x0;
        let r1 = r0 + w;
        for (var i = 0u; i < SIDE; i++) {
            let a = exact_keep(exact_mul(w00, level_byte(level, r0 + i)) + exact_mul(w01, level_byte(level, r0 + i + 1u)));
            let b = exact_keep(a + exact_mul(w10, level_byte(level, r1 + i)));
            let v = exact_keep(b + exact_mul(w11, level_byte(level, r1 + i + 1u)));
            win[j * SIDE + i] = v;
            sums[i] = exact_keep(sums[i] + v);
        }
    }
    // `iter().sum()`: from -0.0, in lane order.
    var total = -0.0;
    for (var i = 0u; i < SIDE; i++) {
        total = exact_keep(total + sums[i]);
    }
    let mean = exact_div(total, 64.0);
    for (var o = 0u; o < 64u; o++) {
        win[o] = exact_keep(win[o] - mean);
    }
    return true;
}

// `align_level`: at most `iters` steps from (x, y); `ok` false for `None`.
var<private> align_ok: bool;

fn align_level(level: u32, start: vec2<f32>, iters: u32) -> vec2<f32> {
    var x = start.x;
    var y = start.y;
    align_ok = true;
    for (var it = 0u; it < iters; it++) {
        if (!window(level, x, y)) {
            align_ok = false;
            return vec2<f32>(x, y);
        }
        var bx: array<f32, 8>;
        var by: array<f32, 8>;
        for (var i = 0u; i < SIDE; i++) {
            bx[i] = 0.0;
            by[i] = 0.0;
        }
        for (var k = 0u; k < 64u; k++) {
            let e = exact_keep(win[k] - tpl_value[k]);
            bx[k % SIDE] = exact_keep(bx[k % SIDE] + exact_mul(tpl_gx[k], e));
            by[k % SIDE] = exact_keep(by[k % SIDE] + exact_mul(tpl_gy[k], e));
        }
        var sx = -0.0;
        var sy = -0.0;
        for (var i = 0u; i < SIDE; i++) {
            sx = exact_keep(sx + bx[i]);
            sy = exact_keep(sy + by[i]);
        }
        let dx = exact_keep(exact_mul(tpl_hinv[0], sx) + exact_mul(tpl_hinv[1], sy));
        let dy = exact_keep(exact_mul(tpl_hinv[2], sx) + exact_mul(tpl_hinv[3], sy));
        if (!(finite32(dx) && finite32(dy))) {
            align_ok = false;
            return vec2<f32>(x, y);
        }
        x = exact_keep(x - clamp_step(dx));
        y = exact_keep(y - clamp_step(dy));
        if (exact_keep(exact_mul(dx, dx) + exact_mul(dy, dy)) < kf(params.k0.x)) {
            break;
        }
    }
    return vec2<f32>(x, y);
}

// `f32::clamp(d, -2.0, 2.0)` of a finite `d`.
fn clamp_step(d: f32) -> f32 {
    if (d < -2.0) {
        return -2.0;
    }
    if (d > 2.0) {
        return 2.0;
    }
    return d;
}

@compute @workgroup_size(64)
fn template_jobs(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = bitcast<f32>(params.level1.w);
    let n = flat64(id, groups);
    if (n >= params.size.x) {
        return;
    }
    let base = n * TEMPLATE_JOB;
    let inv = vec4<f32>(kf(jobs[base + 102u]), kf(jobs[base + 103u]), kf(jobs[base + 104u]), kf(jobs[base + 105u]));
    let out = n * TEMPLATE_OUT;
    if (!build(base, inv)) {
        results[out] = 0u;
        return;
    }
    results[out] = 1u;
    for (var o = 0u; o < 64u; o++) {
        results[out + 1u + o] = bitcast<u32>(tpl_value[o]);
        results[out + 65u + o] = bitcast<u32>(tpl_gx[o]);
        results[out + 129u + o] = bitcast<u32>(tpl_gy[o]);
    }
    for (var o = 0u; o < 4u; o++) {
        results[out + 193u + o] = bitcast<u32>(tpl_hinv[o]);
    }
    results[out + 197u] = bitcast<u32>(tpl_norm);
}

@compute @workgroup_size(64)
fn align_jobs(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = bitcast<f32>(params.level1.w);
    let n = flat64(id, groups);
    if (n >= params.size.x) {
        return;
    }
    let base = n * ALIGN_JOB;
    let out = n * ALIGN_OUT;
    results[out] = 0u;
    results[out + 4u] = 0u;
    let seed = vec2<f32>(kf(jobs[base + 204u]), kf(jobs[base + 205u]));
    let a = kf(jobs[base + 206u]);
    let b = kf(jobs[base + 207u]);
    let c = kf(jobs[base + 208u]);
    let d = kf(jobs[base + 209u]);
    let det = exact_keep(exact_mul(a, d) - exact_mul(b, c));
    if (!(det > kf(params.k0.x))) {
        return;
    }
    let scale = exact_sqrt(det);
    let ad = exact_keep(a - d);
    let bc = exact_keep(b + c);
    let shear = exact_div(
        exact_sqrt(exact_keep(exact_mul(ad, ad) + exact_mul(bc, bc))),
        exact_mul(2.0, scale),
    );
    let stale = scale < kf(params.k0.z) || scale > kf(params.k0.w) || shear > kf(params.k1.x);
    results[out + 4u] = select(0u, 1u, stale);
    let inv = vec4<f32>(exact_div(d, det), exact_div(-b, det), exact_div(-c, det), exact_div(a, det));
    if (!build(base + REF_WORDS, inv)) {
        return;
    }
    let start1 = vec2<f32>(exact_mul(exact_keep(seed.x - 0.5), 0.5), exact_mul(exact_keep(seed.y - 0.5), 0.5));
    let p1 = align_level(1u, start1, 3u);
    if (!align_ok) {
        return;
    }
    if (!build(base, inv)) {
        return;
    }
    let start0 = vec2<f32>(exact_keep(exact_mul(2.0, p1.x) + 0.5), exact_keep(exact_mul(2.0, p1.y) + 0.5));
    let p0 = align_level(0u, start0, 6u);
    if (!align_ok) {
        return;
    }
    if (!window(0u, p0.x, p0.y)) {
        return;
    }
    var num = 0.0;
    var nw = 0.0;
    for (var k = 0u; k < 64u; k++) {
        num = exact_keep(num + exact_mul(win[k], tpl_value[k]));
        nw = exact_keep(nw + exact_mul(win[k], win[k]));
    }
    var zncc = 0.0;
    if (nw > kf(params.k0.y) && tpl_norm > kf(params.k0.y)) {
        zncc = exact_div(num, exact_sqrt(exact_mul(nw, tpl_norm)));
    }
    results[out] = 1u;
    results[out + 1u] = bitcast<u32>(p0.x);
    results[out + 2u] = bitcast<u32>(p0.y);
    results[out + 3u] = bitcast<u32>(zncc);
}
