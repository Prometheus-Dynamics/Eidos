// The ArUco corner refinement on the GPU: `CornerRefiner` (`apply_into`,
// `apply_quads_into`, `apply_corners_into`), one invocation per quad
// running the CPU's steps for it in order: the wide first pass
// with its ramp width, then the gradient-centroid polish (one or two
// passes, the acute-corner trim) or the lobe polish (up to three windowed
// passes that measure the noise floor, the outlier refit, the mid-level
// crossing of a truncated lobe, the final dense pass), and for decoded
// markers the clipping correction (the border's width from the lobe edge
// estimator, the sides grown by the shift), as a chain of stage entries
// (see "stages" below). Concatenated after exact.wgsl, exact_fma.wgsl,
// wide.wgsl, aruco_libm.wgsl and aruco_plane.wgsl.
//
// Slots (binding = slot + 1): 0 the luma plane (bytes, four to a word,
// tight rows), 1 the quads (8 corner words, f32 bits, then the input's
// `refined` flag), 2 out (OUT_WORDS per quad: 8 corner words, the refined
// flag, the status: STATUS_*), 3 the stages' state (ST_WORDS per quad).

struct Params {
    // width, height, quad count, marker cells of the clipping correction
    // (0 skips it)
    frame: vec4<u32>,
    // search rate, min radius, max radius, polish radius (f32)
    config: vec4<u32>,
    // min step (f32), max side samples, 0.0 (f32), unused
    config2: vec4<u32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> luma: array<u32>;
@group(0) @binding(2) var<storage, read> quads: array<u32>;
@group(0) @binding(3) var<storage, read_write> out: array<u32>;
@group(0) @binding(4) var<storage, read_write> state: array<u32>;

fn plane() -> vec2<u32> {
    return params.frame.xy;
}

const OUT_WORDS: u32 = 10u;
const STATUS_UNREFINED: u32 = 0u;
const STATUS_REFINED: u32 = 1u;
const STATUS_POLISH_FALLBACK: u32 = 2u;

fn flat64(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

fn refine_config() -> RefineConfig {
    return RefineConfig(bitcast<f32>(params.config.x), bitcast<f32>(params.config.y), bitcast<f32>(params.config.z), bitcast<f32>(params.config.w), bitcast<f32>(params.config2.x), params.config2.y);
}

fn side_length(c: array<vec2<f32>, 4>, k: u32) -> f32 {
    return distance(c[k], c[(k + 1u) % 4u]);
}

fn min_side_of(c: array<vec2<f32>, 4>) -> f32 {
    var m = 3.4028235e38f;
    for (var k = 0u; k < 4u; k++) {
        m = rs_min(m, side_length(c, k));
    }
    return m;
}

// ---------------------------------------------------------------- lobe

// `LobeEdge`, `ok` false for a miss.
struct LobeEdge {
    offset: f32,
    weight: f32,
    width: f32,
    noise_sum: f32,
    noise_count: u32,
    ok: bool,
}

// `lobe_edge` at `p` along `normal`; `has_noise` with the measured
// `noise`.
fn lobe_edge(p: vec2<f32>, normal: vec2<f32>, radius: f32, min_side: f32, min_step: f32, has_noise: bool, noise: f32) -> LobeEdge {
    var e: LobeEdge;
    e.ok = false;
    let cell = exact_div(min_side, 8.0f);
    let n = min(rs_usize(exact_mul(2.0f, radius)) + 1u, 64u);
    if (n < 3u) {
        return e;
    }
    sample_profile(p, normal, radius, n, 1.0f);
    let len = n - 2u;
    var best = 0u;
    var peak = gradient_at(0u);
    for (var g = 1u; g < len; g++) {
        let value = gradient_at(g);
        if (value > peak) {
            peak = value;
            best = g;
        }
    }
    if (rs_is_nan(peak) || peak < min_step) {
        return e;
    }
    var floor_level: f32;
    if (has_noise) {
        floor_level = rs_min(rs_max(exact_mul(0.025f, peak), exact_mul(2.0f, noise)), peak);
    } else {
        floor_level = exact_mul(0.05f, peak);
    }
    var lo = best;
    while (lo > 0u && gradient_at(lo - 1u) > floor_level) {
        lo -= 1u;
    }
    var hi = best;
    while (hi + 1u < len && gradient_at(hi + 1u) > floor_level) {
        hi += 1u;
    }
    var sum = 0.0f;
    var moment = 0.0f;
    let soft = exact_mul(0.5f, floor_level);
    for (var g = lo; g <= hi; g++) {
        let value = exact_keep(gradient_at(g) - soft);
        sum = exact_keep(sum + value);
        moment = exact_keep(moment + exact_mul(value, f32(g + 1u)));
    }
    var c = exact_div(moment, sum);
    var noise_sum = 0.0f;
    var noise_count = 0u;
    if (!has_noise) {
        for (var g = 0u; g < len; g++) {
            if (g + 1u < lo || g > hi + 1u) {
                noise_sum = exact_keep(noise_sum + rs_abs(gradient_at(g)));
                noise_count += 1u;
            }
        }
    }
    let width = f32(hi - lo + 1u);
    let truncated = lo == 0u || hi + 1u == len;
    if (truncated && width > exact_mul(0.6f, cell)) {
        let at = exact_keep(rs_neg(radius) + c);
        let reach = exact_mul(0.5f, cell);
        let out_at = exact_keep(at + reach);
        let in_at = exact_keep(at - reach);
        let light = plane_bilinear(exact_keep(p.x + exact_mul(normal.x, out_at)), exact_keep(p.y + exact_mul(normal.y, out_at)));
        let dark = plane_bilinear(exact_keep(p.x + exact_mul(normal.x, in_at)), exact_keep(p.y + exact_mul(normal.y, in_at)));
        let level = exact_mul(0.5f, exact_keep(light + dark));
        var found = false;
        var at_level = 0.0f;
        for (var j = 0u; j + 1u < n; j++) {
            let w0 = profile[j];
            let w1 = profile[j + 1u];
            if (w0 < level && w1 >= level) {
                let x = exact_keep(f32(j) + exact_div(exact_keep(level - w0), exact_keep(w1 - w0)));
                if (!found || rs_abs(exact_keep(at_level - c)) > rs_abs(exact_keep(x - c))) {
                    found = true;
                    at_level = x;
                }
            }
        }
        if (found) {
            c = at_level;
        }
    }
    e.offset = exact_keep(rs_neg(radius) + c);
    e.weight = peak;
    e.width = width;
    e.noise_sum = noise_sum;
    e.noise_count = noise_count;
    e.ok = true;
    return e;
}

// `lobe_pass`: the corners (`ok` false on failure), the mean lobe width
// and, when `has_noise` is false and a profile had samples outside its
// lobe, the measured noise.
struct LobePass {
    c: array<vec2<f32>, 4>,
    ok: bool,
    width: f32,
    has_noise: bool,
    noise: f32,
}

fn lobe_pass(corners: array<vec2<f32>, 4>, radius_in: f32, min_side: f32, blur: f32, config: RefineConfig, max_samples: u32, spacing: f32, has_noise: bool, noise: f32) -> LobePass {
    var out: LobePass;
    out.c = corners;
    out.ok = false;
    out.width = 0.0f;
    out.has_noise = false;
    out.noise = 0.0f;
    let cx = exact_mul(exact_keep(exact_keep(exact_keep(corners[0].x + corners[1].x) + corners[2].x) + corners[3].x), 0.25f);
    let cy = exact_mul(exact_keep(exact_keep(exact_keep(corners[0].y + corners[1].y) + corners[2].y) + corners[3].y), 0.25f);
    let radius = rs_min(radius_in, 15.75f);
    var lines: array<vec4<f32>, 4>;
    var width_sum = 0.0f;
    var width_n = 0u;
    var noise_sum = 0.0f;
    var noise_n = 0u;
    for (var side = 0u; side < 4u; side++) {
        let a = corners[side];
        let b = corners[(side + 1u) % 4u];
        let length = distance(a, b);
        if (rs_is_nan(length) || length < 8.0f) {
            return out;
        }
        let bx = exact_keep(b.x - a.x);
        let by = exact_keep(b.y - a.y);
        let dir = vec2<f32>(exact_div(bx, length), exact_div(by, length));
        var normal = vec2<f32>(rs_neg(dir.y), dir.x);
        let mid = vec2<f32>(exact_mul(exact_keep(a.x + b.x), 0.5f), exact_mul(exact_keep(a.y + b.y), 0.5f));
        let facing = exact_keep(exact_mul(exact_keep(mid.x - cx), normal.x) + exact_mul(exact_keep(mid.y - cy), normal.y));
        if (facing < 0.0f) {
            normal = vec2<f32>(rs_neg(normal.x), rs_neg(normal.y));
        }
        let margin = rs_clamp(exact_div(blur, length), 0.05f, 0.2f);
        let span = exact_keep(1.0f - exact_mul(2.0f, margin));
        let samples = clamp(rs_usize(exact_div(exact_mul(length, span), spacing)), 8u, min(max_samples, 64u));
        var count = 0u;
        for (var k = 0u; k < samples; k++) {
            let t = exact_keep(margin + exact_div(exact_mul(span, exact_keep(f32(k) + 0.5f)), f32(samples)));
            let p = vec2<f32>(exact_keep(exact_mul(bx, t) + a.x), exact_keep(exact_mul(by, t) + a.y));
            let e = lobe_edge(p, normal, radius, min_side, config.min_step, has_noise, noise);
            if (e.ok) {
                side_points[count] = vec2<f32>(exact_keep(exact_mul(normal.x, e.offset) + p.x), exact_keep(exact_mul(normal.y, e.offset) + p.y));
                side_weights[count] = e.weight;
                width_sum = exact_keep(width_sum + e.width);
                width_n += 1u;
                noise_sum = exact_keep(noise_sum + e.noise_sum);
                noise_n += e.noise_count;
                count += 1u;
            }
        }
        if (count < samples / 2u + 1u) {
            return out;
        }
        // The fit, then the refit without the outliers when it applies,
        // from one call site of `fit_line` (the kernels inline every call).
        let limit = exact_keep(1.0f + exact_mul(0.1f, radius));
        var fit_count = count;
        var line: vec4<f32>;
        for (var fit = 0u; fit < 2u; fit++) {
            line = fit_line(fit_count);
            if (fit == 1u) {
                break;
            }
            var kept = 0u;
            for (var i = 0u; i < count; i++) {
                let dx = exact_keep(side_points[i].x - line.x);
                let dy = exact_keep(side_points[i].y - line.y);
                let off = exact_keep(exact_mul(dx, rs_neg(line.w)) + exact_mul(dy, line.z));
                if (rs_abs(off) <= limit) {
                    side_points[kept] = side_points[i];
                    side_weights[kept] = side_weights[i];
                    kept += 1u;
                }
            }
            if (!(kept < count && kept >= 3u && 2u * kept >= count)) {
                break;
            }
            fit_count = kept;
        }
        lines[side] = line;
    }
    var refined: array<vec2<f32>, 4>;
    let reach = exact_keep(exact_mul(2.0f, radius) + 1.0f);
    for (var corner = 0u; corner < 4u; corner++) {
        let point = intersect(lines[(corner + 3u) % 4u], lines[corner]);
        if (point.z == 0.0f) {
            return out;
        }
        if (distance(point.xy, corners[corner]) > reach) {
            return out;
        }
        refined[corner] = point.xy;
    }
    out.c = refined;
    out.ok = true;
    if (width_n > 0u) {
        out.width = exact_div(width_sum, f32(width_n));
    }
    if (!has_noise && noise_n > 0u) {
        out.has_noise = true;
        out.noise = exact_div(noise_sum, f32(noise_n));
    }
    return out;
}

// ---------------------------------------------------------------- clipping

// `unit_square_to_quad`: row-major, h[8] = 1.
fn unit_square_to_quad(q: array<vec2<f32>, 4>) -> array<f32, 9> {
    let x0 = q[0].x;
    let y0 = q[0].y;
    let x1 = q[1].x;
    let y1 = q[1].y;
    let x2 = q[2].x;
    let y2 = q[2].y;
    let x3 = q[3].x;
    let y3 = q[3].y;
    let sx = exact_keep(exact_keep(exact_keep(x0 - x1) + x2) - x3);
    let sy = exact_keep(exact_keep(exact_keep(y0 - y1) + y2) - y3);
    let dx1 = exact_keep(x1 - x2);
    let dx2 = exact_keep(x3 - x2);
    let dy1 = exact_keep(y1 - y2);
    let dy2 = exact_keep(y3 - y2);
    let den = exact_keep(exact_mul(dx1, dy2) - exact_mul(dx2, dy1));
    var g = 0.0f;
    var h = 0.0f;
    if (rs_abs(den) > 1e-9f) {
        g = exact_div(exact_keep(exact_mul(sx, dy2) - exact_mul(dx2, sy)), den);
        h = exact_div(exact_keep(exact_mul(dx1, sy) - exact_mul(sx, dy1)), den);
    }
    return array<f32, 9>(
        exact_keep(exact_keep(x1 - x0) + exact_mul(g, x1)),
        exact_keep(exact_keep(x3 - x0) + exact_mul(h, x3)),
        x0,
        exact_keep(exact_keep(y1 - y0) + exact_mul(g, y1)),
        exact_keep(exact_keep(y3 - y0) + exact_mul(h, y3)),
        y0,
        g,
        h,
        1.0f,
    );
}

fn project(h: array<f32, 9>, u: f32, v: f32) -> vec2<f32> {
    let w = exact_keep(exact_keep(exact_mul(h[6], u) + exact_mul(h[7], v)) + h[8]);
    let x = exact_keep(exact_keep(exact_mul(h[0], u) + exact_mul(h[1], v)) + h[2]);
    let y = exact_keep(exact_keep(exact_mul(h[3], u) + exact_mul(h[4], v)) + h[5]);
    return vec2<f32>(exact_div(x, w), exact_div(y, w));
}

// `clip_correct`'s `unit`: `a` cells along side `side` from its start, `t`
// cells inward.
fn clip_unit(h: array<f32, 9>, n_cells: f32, side: u32, a_in: f32, t_in: f32) -> vec2<f32> {
    let a = exact_div(a_in, n_cells);
    let t = exact_div(t_in, n_cells);
    var uv: vec2<f32>;
    switch (side) {
        case 0u: {
            uv = vec2<f32>(a, t);
        }
        case 1u: {
            uv = vec2<f32>(exact_keep(1.0f - t), a);
        }
        case 2u: {
            uv = vec2<f32>(exact_keep(1.0f - a), exact_keep(1.0f - t));
        }
        default: {
            uv = vec2<f32>(t, exact_keep(1.0f - a));
        }
    }
    return project(h, uv.x, uv.y);
}

fn clip_sample(p: vec2<f32>) -> f32 {
    return plane_bilinear(p.x, p.y);
}

// `grow_quad`: every side of `q` moved outward by `d`.
fn grow_quad(q: array<vec2<f32>, 4>, d: f32) -> array<vec2<f32>, 4> {
    let cx = exact_mul(exact_keep(exact_keep(exact_keep(q[0].x + q[1].x) + q[2].x) + q[3].x), 0.25f);
    let cy = exact_mul(exact_keep(exact_keep(exact_keep(q[0].y + q[1].y) + q[2].y) + q[3].y), 0.25f);
    var lines: array<vec4<f32>, 4>;
    for (var k = 0u; k < 4u; k++) {
        let a = q[k];
        let b = q[(k + 1u) % 4u];
        let length = distance(a, b);
        let dir = vec2<f32>(exact_div(exact_keep(b.x - a.x), length), exact_div(exact_keep(b.y - a.y), length));
        var normal = vec2<f32>(dir.y, rs_neg(dir.x));
        let facing = exact_keep(exact_mul(exact_keep(a.x - cx), normal.x) + exact_mul(exact_keep(a.y - cy), normal.y));
        if (facing < 0.0f) {
            normal = vec2<f32>(rs_neg(normal.x), rs_neg(normal.y));
        }
        lines[k] = vec4<f32>(exact_keep(a.x + exact_mul(normal.x, d)), exact_keep(a.y + exact_mul(normal.y, d)), dir.x, dir.y);
    }
    var grown = q;
    for (var k = 0u; k < 4u; k++) {
        let p = intersect(lines[(k + 3u) % 4u], lines[k]);
        if (p.z != 0.0f) {
            grown[k] = p.xy;
        }
    }
    return grown;
}

// `clip_correct`: the corners grown by the clipping shift, `ok` false
// where the correction does not apply.
fn clip_correct(corners: array<vec2<f32>, 4>, cells: u32) -> Corners {
    var result: Corners;
    result.c = corners;
    result.ok = false;
    result.ramp = 0.0f;
    let side_len = min_side_of(corners);
    let n_cells = f32(cells);
    let h = unit_square_to_quad(corners);
    var light = 0.0f;
    var dark = 0.0f;
    for (var side = 0u; side < 4u; side++) {
        let a = exact_mul(0.5f, n_cells);
        light = exact_keep(light + clip_sample(clip_unit(h, n_cells, side, a, -0.5f)));
        dark = exact_keep(dark + clip_sample(clip_unit(h, n_cells, side, a, 0.5f)));
    }
    light = exact_mul(light, 0.25f);
    dark = exact_mul(dark, 0.25f);
    if (light < 250.0f && dark > 5.0f) {
        return result;
    }
    let mid = exact_mul(0.5f, exact_keep(light + dark));
    var side_sum = array<f32, 4>(0.0f, 0.0f, 0.0f, 0.0f);
    var side_n = array<u32, 4>(0u, 0u, 0u, 0u);
    let reads = 3u * select(0u, cells - 2u, cells > 2u);
    let shrink = exact_mul(2.0f, exact_keep(1.0f - exact_div(1.0f, n_cells)));
    for (var side = 0u; side < 4u; side++) {
        for (var k = 0u; k < reads; k++) {
            let c = 1u + k / 3u;
            if (clip_sample(clip_unit(h, n_cells, side, exact_keep(f32(c) + 0.5f), 1.5f)) < mid) {
                continue;
            }
            let a = exact_keep(f32(c) + exact_mul(0.25f, f32(1u + k % 3u)));
            let p0 = clip_unit(h, n_cells, side, a, 0.0f);
            let p1 = clip_unit(h, n_cells, side, a, 1.0f);
            let cell = distance(p0, p1);
            let inward = vec2<f32>(exact_div(exact_keep(p1.x - p0.x), cell), exact_div(exact_keep(p1.y - p0.y), cell));
            let outward = vec2<f32>(rs_neg(inward.x), rs_neg(inward.y));
            let radius = exact_mul(rs_round(exact_div(rs_clamp(exact_mul(0.4f, cell), 1.5f, 3.0f), 0.5f)), 0.5f);
            // The border's outer then inner edge, from one call site.
            var offsets = array<f32, 2>(0.0f, 0.0f);
            var both = true;
            for (var e = 0u; e < 2u; e++) {
                let edge = lobe_edge(select(p1, p0, e == 0u), select(inward, outward, e == 0u), radius, side_len, 4.0f, false, 0.0f);
                if (!edge.ok) {
                    both = false;
                    break;
                }
                offsets[e] = edge.offset;
            }
            if (!both) {
                continue;
            }
            let d = exact_div(rs_neg(exact_keep(offsets[0] + offsets[1])), shrink);
            side_sum[side] = exact_keep(side_sum[side] + d);
            side_n[side] += 1u;
        }
    }
    let total = side_n[0] + side_n[1] + side_n[2] + side_n[3];
    if (total < 4u) {
        return result;
    }
    let delta = exact_div(exact_keep(exact_keep(exact_keep(side_sum[0] + side_sum[1]) + side_sum[2]) + side_sum[3]), f32(total));
    let slack = exact_keep(0.1f + exact_mul(0.25f, rs_abs(delta)));
    for (var side = 0u; side < 4u; side++) {
        if (side_n[side] >= 4u && rs_abs(exact_keep(exact_div(side_sum[side], f32(side_n[side])) - delta)) > slack) {
            return result;
        }
    }
    if (rs_abs(delta) < 0.02f || rs_abs(delta) > 1.5f) {
        return result;
    }
    result.c = grow_quad(corners, delta);
    result.ok = true;
    return result;
}

// ---------------------------------------------------------------- stages
//
// The refinement runs as a chain of small entries over every quad, the
// host dispatching them in order: `stage_wide`, `stage_centroid` twice,
// `stage_lobe` four times (the lobe polish's passes, one a dispatch),
// `stage_clip` and `stage_output`. Each quad's state between them lives in
// `state` (ST_WORDS a quad); no entry carries the whole refinement (see
// docs/gpu.md, "Rules for the kernels").

// The stage a quad waits for (PH_*).
const PH_CENTROID_FIRST: u32 = 0u;
const PH_CENTROID_SECOND: u32 = 1u;
const PH_LOBE: u32 = 2u;
const PH_CLIP: u32 = 3u;
const PH_DONE: u32 = 4u;

// State words: the stage, the status (STATUS_*), the refined flag, the
// corners, the wide pass's corners, then the lobe polish's pass (0 first,
// 1 following, 2 dense), pass count, radius, noise flag and noise, its
// current corners and mean lobe width.
const ST_PHASE: u32 = 0u;
const ST_STATUS: u32 = 1u;
const ST_REFINED: u32 = 2u;
const ST_CORNERS: u32 = 3u;
const ST_FIRST: u32 = 11u;
const ST_LOBE_STAGE: u32 = 19u;
const ST_PASSES: u32 = 20u;
const ST_RADIUS: u32 = 21u;
const ST_HAS_NOISE: u32 = 22u;
const ST_NOISE: u32 = 23u;
const ST_CURRENT: u32 = 24u;
const ST_WIDTH: u32 = 32u;
const ST_WORDS: u32 = 33u;

fn st(q: u32, at: u32) -> u32 {
    return state[q * ST_WORDS + at];
}

fn st_set(q: u32, at: u32, v: u32) {
    state[q * ST_WORDS + at] = v;
}

fn st_f32(q: u32, at: u32) -> f32 {
    return bitcast<f32>(st(q, at));
}

fn st_set_f32(q: u32, at: u32, v: f32) {
    st_set(q, at, bitcast<u32>(v));
}

fn st_corners(q: u32, at: u32) -> array<vec2<f32>, 4> {
    let b = q * ST_WORDS + at;
    return array<vec2<f32>, 4>(
        vec2<f32>(bitcast<f32>(state[b]), bitcast<f32>(state[b + 1u])),
        vec2<f32>(bitcast<f32>(state[b + 2u]), bitcast<f32>(state[b + 3u])),
        vec2<f32>(bitcast<f32>(state[b + 4u]), bitcast<f32>(state[b + 5u])),
        vec2<f32>(bitcast<f32>(state[b + 6u]), bitcast<f32>(state[b + 7u])),
    );
}

fn st_set_corners(q: u32, at: u32, v: array<vec2<f32>, 4>) {
    let b = q * ST_WORDS + at;
    state[b] = bitcast<u32>(v[0].x);
    state[b + 1u] = bitcast<u32>(v[0].y);
    state[b + 2u] = bitcast<u32>(v[1].x);
    state[b + 3u] = bitcast<u32>(v[1].y);
    state[b + 4u] = bitcast<u32>(v[2].x);
    state[b + 5u] = bitcast<u32>(v[2].y);
    state[b + 6u] = bitcast<u32>(v[3].x);
    state[b + 7u] = bitcast<u32>(v[3].y);
}

// The quad index of this invocation when quad `q` waits for `phase`, or
// the quad count.
fn stage_quad(id: vec3<u32>, groups: vec3<u32>, phase: u32) -> u32 {
    exact_zero = bitcast<f32>(params.config2.z);
    let q = flat64(id, groups);
    if (q >= params.frame.z || st(q, ST_PHASE) != phase) {
        return params.frame.z;
    }
    return q;
}

// The wide first pass, and which polish follows: the gradient-centroid
// passes, the lobe polish (its state set up) or none.
@compute @workgroup_size(64)
fn stage_wide(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = bitcast<f32>(params.config2.z);
    let q = flat64(id, groups);
    if (q >= params.frame.z) {
        return;
    }
    let config = refine_config();
    var coarse: array<vec2<f32>, 4>;
    for (var k = 0u; k < 4u; k++) {
        coarse[k] = vec2<f32>(bitcast<f32>(quads[9u * q + 2u * k]), bitcast<f32>(quads[9u * q + 2u * k + 1u]));
    }
    for (var i = 0u; i < ST_WORDS; i++) {
        st_set(q, i, 0u);
    }
    st_set_corners(q, ST_CORNERS, coarse);
    st_set(q, ST_REFINED, quads[9u * q + 8u]);
    st_set(q, ST_STATUS, STATUS_UNREFINED);
    st_set(q, ST_PHASE, PH_CLIP);
    let r = refine_line_pass(coarse, PASS_WIDE, 0.25f, config);
    if (!r.ok) {
        return;
    }
    st_set(q, ST_STATUS, STATUS_REFINED);
    st_set(q, ST_REFINED, 1u);
    st_set_corners(q, ST_CORNERS, r.c);
    st_set_corners(q, ST_FIRST, r.c);
    if (!(config.polish_radius > 0.0f)) {
        return;
    }
    let min_side = min_side_of(r.c);
    if (min_side >= 80.0f || (min_side >= 40.0f && r.ramp > 3.2f)) {
        // `lobe_polish`'s start.
        let radius = exact_mul(rs_round(exact_div(rs_clamp(exact_mul(0.1f, min_side), 1.5f, rs_max(config.polish_radius, 1.5f)), 0.5f)), 0.5f);
        st_set_f32(q, ST_RADIUS, radius);
        st_set_corners(q, ST_CURRENT, r.c);
        st_set(q, ST_PASSES, 1u);
        st_set(q, ST_PHASE, PH_LOBE);
    } else {
        st_set(q, ST_PHASE, PH_CENTROID_FIRST);
    }
}

// A gradient-centroid polish pass: the first (kept unless it fails, then
// a second unless the perimeter reaches 128 px) or the second (kept when
// it succeeds).
@compute @workgroup_size(64)
fn stage_centroid(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = bitcast<f32>(params.config2.z);
    let q = flat64(id, groups);
    if (q >= params.frame.z) {
        return;
    }
    let phase = st(q, ST_PHASE);
    if (phase != PH_CENTROID_FIRST && phase != PH_CENTROID_SECOND) {
        return;
    }
    let config = refine_config();
    let r = refine_line_pass(st_corners(q, ST_CORNERS), PASS_CENTROID, config.polish_radius, config);
    if (phase == PH_CENTROID_SECOND) {
        if (r.ok) {
            st_set_corners(q, ST_CORNERS, r.c);
        }
        st_set(q, ST_PHASE, PH_CLIP);
        return;
    }
    if (!r.ok) {
        st_set(q, ST_STATUS, STATUS_POLISH_FALLBACK);
        st_set(q, ST_PHASE, PH_CLIP);
        return;
    }
    st_set_corners(q, ST_CORNERS, r.c);
    var perimeter = 0.0f;
    for (var k = 0u; k < 4u; k++) {
        perimeter = exact_keep(perimeter + distance(r.c[k], r.c[(k + 1u) % 4u]));
    }
    st_set(q, ST_PHASE, select(PH_CENTROID_SECOND, PH_CLIP, perimeter >= 128.0f));
}

// One pass of `lobe_polish`: up to three windowed passes of 8 profiles
// 1.5 px apart (the first measures the noise floor), then a dense pass of
// up to 64 a pixel apart, kept unless it fails; the first pass failing
// leaves the wide pass's corners (a polish fallback).
@compute @workgroup_size(64)
fn stage_lobe(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let q = stage_quad(id, groups, PH_LOBE);
    if (q >= params.frame.z) {
        return;
    }
    let config = refine_config();
    let min_side = min_side_of(st_corners(q, ST_FIRST));
    let cap = rs_max(exact_mul(0.05f, min_side), 1.5f);
    let stage = st(q, ST_LOBE_STAGE);
    let width = st_f32(q, ST_WIDTH);
    var radius = st_f32(q, ST_RADIUS);
    var has_noise = st(q, ST_HAS_NOISE) != 0u;
    var noise = st_f32(q, ST_NOISE);
    var blur = 0.0f;
    var max_samples = 8u;
    var spacing = 1.5f;
    var settled = false;
    if (stage == 1u) {
        blur = width;
        let next = rs_clamp(exact_mul(1.25f, width), 1.5f, cap);
        let rounded = exact_mul(rs_round(exact_div(next, 0.5f)), 0.5f);
        settled = rs_abs(exact_keep(rounded - radius)) < 0.26f;
        radius = rounded;
        st_set_f32(q, ST_RADIUS, radius);
    } else if (stage == 2u) {
        blur = width;
        max_samples = 64u;
        spacing = 1.0f;
    }
    let n = lobe_pass(st_corners(q, ST_CURRENT), radius, min_side, blur, config, max_samples, spacing, has_noise, noise);
    if (stage == 0u) {
        if (!n.ok) {
            st_set(q, ST_STATUS, STATUS_POLISH_FALLBACK);
            st_set(q, ST_PHASE, PH_CLIP);
            return;
        }
        st_set_corners(q, ST_CURRENT, n.c);
        st_set_f32(q, ST_WIDTH, n.width);
        st_set(q, ST_HAS_NOISE, select(0u, 1u, n.has_noise));
        st_set_f32(q, ST_NOISE, n.noise);
        st_set(q, ST_LOBE_STAGE, 1u);
    } else if (stage == 1u) {
        let passes = st(q, ST_PASSES) + 1u;
        st_set(q, ST_PASSES, passes);
        if (!n.ok) {
            st_set(q, ST_LOBE_STAGE, 2u);
            return;
        }
        if (!has_noise && n.has_noise) {
            st_set(q, ST_HAS_NOISE, 1u);
            st_set_f32(q, ST_NOISE, n.noise);
        }
        st_set_corners(q, ST_CURRENT, n.c);
        st_set_f32(q, ST_WIDTH, n.width);
        if (settled || passes == 3u) {
            st_set(q, ST_LOBE_STAGE, 2u);
        }
    } else {
        if (n.ok) {
            st_set_corners(q, ST_CORNERS, n.c);
        } else {
            st_set_corners(q, ST_CORNERS, st_corners(q, ST_CURRENT));
        }
        st_set(q, ST_PHASE, PH_CLIP);
    }
}

// The clipping correction of a refined quad (marker cells over 2).
@compute @workgroup_size(64)
fn stage_clip(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let q = stage_quad(id, groups, PH_CLIP);
    if (q >= params.frame.z) {
        return;
    }
    st_set(q, ST_PHASE, PH_DONE);
    let cells = params.frame.w;
    if (cells > 2u && st(q, ST_REFINED) != 0u) {
        let clipped = clip_correct(st_corners(q, ST_CORNERS), cells);
        if (clipped.ok) {
            st_set_corners(q, ST_CORNERS, clipped.c);
        }
    }
}

// Each quad's corners, refined flag and status.
@compute @workgroup_size(64)
fn stage_output(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let q = flat64(id, groups);
    if (q >= params.frame.z) {
        return;
    }
    for (var i = 0u; i < 8u; i++) {
        out[OUT_WORDS * q + i] = st(q, ST_CORNERS + i);
    }
    out[OUT_WORDS * q + 8u] = select(0u, 1u, st(q, ST_REFINED) != 0u);
    out[OUT_WORDS * q + 9u] = st(q, ST_STATUS);
}
