// eidos-motion's pixel ops (motion.pixels) over whole images, each the CPU
// op's rule: the luma pair ops (absolute difference, the mode difference and
// its neighbour cleanup, the hysteresis difference), the running background
// models (f32 unfused, exact.wgsl), the scene-change statistics, the motion
// highlight, the heat map fade and trail, and the connected-region labels
// (per-tile min-label propagation to a fixed point).
//
// Images are tight rows of bytes, four to a u32 word; a byte kernel writes
// one output word per invocation. Slots (binding = slot + 1): 0 the first
// image (the previous luma, the frame, the heat map or the mask), 1 the
// second image (the current luma or the mask), 2 the output bytes, 3 a byte
// plane or the mean model, 4 the scene block statistics or the variance
// model, 5 the region tile flags, 6 and 7 the region label states.

struct Params {
    // width, height, output words, op
    size: vec4<u32>,
    // the first image's layout: bytes per pixel, then red, green, blue
    // offsets; green NONE means one luma byte at the red offset
    first: vec4<u32>,
    // the second image's layout
    second: vec4<u32>,
    // op arguments
    args: vec4<u32>,
    // the region of interest: x0, y0, x1, y1 (end exclusive)
    roi: vec4<u32>,
    // direction, flag base (the region label passes)
    extra: vec4<u32>,
    // alpha, variance alpha, absolute threshold, sigma threshold
    fargs: vec4<f32>,
    // exact zero, initial variance
    more: vec4<f32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> src: array<u32>;
@group(0) @binding(2) var<storage, read> src2: array<u32>;
@group(0) @binding(3) var<storage, read_write> dst: array<u32>;
@group(0) @binding(4) var<storage, read_write> plane3: array<u32>;
@group(0) @binding(5) var<storage, read_write> plane4: array<u32>;
@group(0) @binding(6) var<storage, read_write> level: array<u32>;
@group(0) @binding(7) var<storage, read_write> buf6: array<u32>;
@group(0) @binding(8) var<storage, read_write> buf7: array<u32>;

const NONE: u32 = 0xffffffffu;

fn flat(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

fn pixels() -> u32 {
    return params.size.x * params.size.y;
}

fn byte_of(word: u32, k: u32) -> u32 {
    return (word >> (k * 8u)) & 255u;
}

fn src_byte(i: u32) -> u32 {
    return byte_of(src[i >> 2u], i & 3u);
}

fn src2_byte(i: u32) -> u32 {
    return byte_of(src2[i >> 2u], i & 3u);
}

fn plane_byte(i: u32) -> u32 {
    return byte_of(plane3[i >> 2u], i & 3u);
}

fn mask(on: bool) -> u32 {
    return select(0u, 255u, on);
}

// The luma of pixel `i` of the first image: its luma byte, or the truncating
// Rec. 601 sum of a packed pixel.
fn first_luma(i: u32) -> u32 {
    let l = params.first;
    let base = i * l.x;
    if (l.z == NONE) {
        return src_byte(base + l.y);
    }
    return (77u * src_byte(base + l.y) + 150u * src_byte(base + l.z) + 29u * src_byte(base + l.w)) >> 8u;
}

fn second_luma(i: u32) -> u32 {
    let l = params.second;
    let base = i * l.x;
    if (l.z == NONE) {
        return src2_byte(base + l.y);
    }
    return (77u * src2_byte(base + l.y) + 150u * src2_byte(base + l.z) + 29u * src2_byte(base + l.w)) >> 8u;
}

fn abs_diff(a: u32, b: u32) -> u32 {
    return max(a, b) - min(a, b);
}

fn saturating_sub(a: u32, b: u32) -> u32 {
    return max(a, b) - b;
}

// ---------------------------------------------------------------- luma pairs

const OP_ABS: u32 = 0u;
const OP_EXCEEDS: u32 = 1u;
const OP_STATES: u32 = 2u;

const MODE_ABSOLUTE: u32 = 0u;
const MODE_BRIGHTER: u32 = 1u;

fn pair_byte(i: u32) -> u32 {
    let previous = first_luma(i);
    let current = second_luma(i);
    let delta = abs_diff(current, previous);
    switch (params.size.w) {
        case OP_ABS: {
            return delta;
        }
        case OP_EXCEEDS: {
            var d = delta;
            if (params.args.x == MODE_BRIGHTER) {
                d = saturating_sub(current, previous);
            } else if (params.args.x != MODE_ABSOLUTE) {
                d = saturating_sub(previous, current);
            }
            return mask(d > params.args.y);
        }
        default: {
            // The hysteresis states: 0 below low, 1 (weak), 2 (strong).
            return select(select(0u, 1u, delta >= params.args.x), 2u, delta >= params.args.y);
        }
    }
}

// The pair op over the region of interest (0 outside it), into the output or,
// when `args.w` is 1, the byte plane for a second pass.
@compute @workgroup_size(64)
fn pair_bytes(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    let w = params.size.x;
    let roi = params.roi;
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            let x = i % w;
            let y = i / w;
            if (x >= roi.x && x < roi.z && y >= roi.y && y < roi.w) {
                out |= pair_byte(i) << (k * 8u);
            }
        }
    }
    if (params.args.w == 1u) {
        plane3[word] = out;
    } else {
        dst[word] = out;
    }
}

// The difference cleanup: an on pixel stays on when at least `args.z` of its
// neighbours in the 3x3 window clipped to the image are on.
@compute @workgroup_size(64)
fn cleanup(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    let w = params.size.x;
    let h = params.size.y;
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n && plane_byte(i) != 0u) {
            let x = i % w;
            let y = i / w;
            var neighbours = 0u;
            for (var yy = max(y, 1u) - 1u; yy <= min(y + 1u, h - 1u); yy++) {
                for (var xx = max(x, 1u) - 1u; xx <= min(x + 1u, w - 1u); xx++) {
                    if ((xx != x || yy != y) && plane_byte(yy * w + xx) != 0u) {
                        neighbours += 1u;
                    }
                }
            }
            out |= mask(neighbours >= params.args.z) << (k * 8u);
        }
    }
    dst[word] = out;
}

// The hysteresis mask: 255 where the state is weak or strong and the 3x3
// window clipped to the image holds a strong state.
@compute @workgroup_size(64)
fn hysteresis(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    let w = params.size.x;
    let h = params.size.y;
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n && plane_byte(i) != 0u) {
            let x = i % w;
            let y = i / w;
            var strong = false;
            for (var yy = max(y, 1u) - 1u; yy <= min(y + 1u, h - 1u); yy++) {
                for (var xx = max(x, 1u) - 1u; xx <= min(x + 1u, w - 1u); xx++) {
                    strong = strong || plane_byte(yy * w + xx) == 2u;
                }
            }
            out |= mask(strong) << (k * 8u);
        }
    }
    dst[word] = out;
}

// ---------------------------------------------------------------- heat maps

// `args.x` saturating-subtracted from every heat byte.
@compute @workgroup_size(64)
fn fade(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    if (word * 4u >= pixels()) {
        return;
    }
    let v = src[word];
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        out |= saturating_sub(byte_of(v, k), params.args.x) << (k * 8u);
    }
    dst[word] = out;
}

// Each heat byte plus `args.x` (saturating) where the mask is on, else less
// `args.y` (saturating).
@compute @workgroup_size(64)
fn trail(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            let heat = src_byte(i);
            var value = saturating_sub(heat, params.args.y);
            if (src2_byte(i) != 0u) {
                value = min(heat + params.args.x, 255u);
            }
            out |= value << (k * 8u);
        }
    }
    dst[word] = out;
}

// ---------------------------------------------------------------- highlight

const BLEND_REPLACE: u32 = 0u;
const BLEND_AVERAGE: u32 = 1u;

// Output byte `b` of the highlighted frame: its colour channels blended with
// `args.xyz` (red, green, blue) under `args.w` where the mask byte of its
// pixel is on; alpha and pixels off the mask kept.
fn highlight_byte(b: u32) -> u32 {
    let bpp = params.first.x;
    let c = b % bpp;
    let value = src_byte(b);
    if (src2_byte(b / bpp) == 0u) {
        return value;
    }
    var colour: u32;
    if (c == params.first.y) {
        colour = params.args.x;
    } else if (c == params.first.z) {
        colour = params.args.y;
    } else if (c == params.first.w) {
        colour = params.args.z;
    } else {
        return value;
    }
    switch (params.args.w) {
        case BLEND_REPLACE: {
            return colour;
        }
        case BLEND_AVERAGE: {
            return (value + colour) >> 1u;
        }
        default: {
            return min(value + colour, 255u);
        }
    }
}

@compute @workgroup_size(64)
fn highlight(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    if (word >= params.size.z) {
        return;
    }
    let total = pixels() * params.first.x;
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let b = word * 4u + k;
        if (b < total) {
            out |= highlight_byte(b) << (k * 8u);
        }
    }
    dst[word] = out;
}

// ---------------------------------------------------------------- scene change

const BLOCK: u32 = 1024u;
const STAT_WORDS: u32 = 20u;

// Per block of 1024 pixels: changed (`args.x` < delta), high (delta at least
// 128), the delta sum, the largest delta and the 16-bin histogram of deltas.
@compute @workgroup_size(64)
fn scene_stats(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let block = flat(id, groups);
    let n = pixels();
    if (block * BLOCK >= n) {
        return;
    }
    var histogram: array<u32, 16>;
    var changed = 0u;
    var high = 0u;
    var sum = 0u;
    var largest = 0u;
    let end = min(n, (block + 1u) * BLOCK);
    for (var i = block * BLOCK; i < end; i++) {
        let delta = abs_diff(first_luma(i), second_luma(i));
        if (delta > params.args.x) {
            changed += 1u;
        }
        if (delta >= 128u) {
            high += 1u;
        }
        sum += delta;
        largest = max(largest, delta);
        histogram[delta / 16u] += 1u;
    }
    let at = block * STAT_WORDS;
    plane4[at] = changed;
    plane4[at + 1u] = high;
    plane4[at + 2u] = sum;
    plane4[at + 3u] = largest;
    for (var b = 0u; b < 16u; b++) {
        plane4[at + 4u + b] = histogram[b];
    }
}

// ---------------------------------------------------------------- background

const UPDATE_ALWAYS: u32 = 0u;
const UPDATE_FREEZE: u32 = 1u;

fn should_update(changed: bool) -> bool {
    switch (params.args.y) {
        case UPDATE_ALWAYS: {
            return true;
        }
        case UPDATE_FREEZE: {
            return false;
        }
        default: {
            return !changed;
        }
    }
}

// `args.z` 1: the conservative darker shadow rule.
fn is_shadow(current: f32, background: f32) -> bool {
    return params.args.z == 1u && current < background && current >= background * 0.5;
}

// A new model: the mean takes the luma (slot 3), the variance (slot 4) its
// initial value when `args.x` is 1.
@compute @workgroup_size(64)
fn seed_model(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat(id, groups);
    if (i >= pixels()) {
        return;
    }
    plane3[i] = bitcast<u32>(f32(first_luma(i)));
    if (params.args.x == 1u) {
        plane4[i] = bitcast<u32>(params.more.y);
    }
}

@compute @workgroup_size(64)
fn update_average(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = params.more.x;
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            let current = f32(first_luma(i));
            let background = bitcast<f32>(plane3[i]);
            let diff = current - background;
            let changed = abs(diff) > params.fargs.z && !is_shadow(current, background);
            if (should_update(changed)) {
                plane3[i] = bitcast<u32>(background + exact_mul(params.fargs.x, diff));
            }
            out |= mask(changed) << (k * 8u);
        }
    }
    dst[word] = out;
}

@compute @workgroup_size(64)
fn update_variance(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = params.more.x;
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            let current = f32(first_luma(i));
            let mean = bitcast<f32>(plane3[i]);
            let variance = bitcast<f32>(plane4[i]);
            let diff = current - mean;
            let gate = exact_mul(params.fargs.w, exact_sqrt(max(variance, 0.0)));
            let changed = abs(diff) > max(params.fargs.z, gate) && !is_shadow(current, mean);
            if (should_update(changed)) {
                let updated = mean + exact_mul(params.fargs.x, diff);
                let updated_diff = current - updated;
                let next = variance + exact_mul(params.fargs.y, exact_mul(updated_diff, updated_diff) - variance);
                plane3[i] = bitcast<u32>(updated);
                plane4[i] = bitcast<u32>(max(next, 0.0));
            }
            out |= mask(changed) << (k * 8u);
        }
    }
    dst[word] = out;
}

// ---------------------------------------------------------------- regions

// The labels: 0 off the mask, on it a pixel index + 1. The propagation
// lowers each to the smallest label of its 4-connected component, which is
// the first pixel of the component in raster order, the order the CPU's
// component table takes.

const SIDE: u32 = 16u;
const HALO: u32 = 18u;

fn load_label(i: u32) -> u32 {
    if (params.extra.x == 0u) {
        return buf6[i];
    }
    return buf7[i];
}

fn store_label(i: u32, v: u32) {
    if (params.extra.x == 0u) {
        buf7[i] = v;
    } else {
        buf6[i] = v;
    }
}

@compute @workgroup_size(64)
fn region_classify(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat(id, groups);
    if (i >= pixels()) {
        return;
    }
    buf6[i] = select(0u, i + 1u, src_byte(i) != 0u);
}

// Lowers grid cell `j` to the smallest nonzero label of it and its four
// neighbours; true when it changed.
fn relax(grid: ptr<function, array<u32, 324>>, j: u32) -> bool {
    let c = (*grid)[j];
    if (c == 0u) {
        return false;
    }
    var m = c;
    let a = (*grid)[j - 1u];
    let b = (*grid)[j + 1u];
    let d = (*grid)[j - HALO];
    let e = (*grid)[j + HALO];
    if (a != 0u) {
        m = min(m, a);
    }
    if (b != 0u) {
        m = min(m, b);
    }
    if (d != 0u) {
        m = min(m, d);
    }
    if (e != 0u) {
        m = min(m, e);
    }
    (*grid)[j] = m;
    return m != c;
}

// One pass over one 16x16 tile, an invocation per tile: read the tile and
// its halo (each label shortened through the label it points at), relax the
// tile to its own fixed point in raster sweeps, and write it to the other
// state buffer, setting the tile's flag when a label changed.
@compute @workgroup_size(1)
fn label_tile(@builtin(workgroup_id) wid: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let w = params.size.x;
    let h = params.size.y;
    let tiles_x = (w + SIDE - 1u) / SIDE;
    let tiles = tiles_x * ((h + SIDE - 1u) / SIDE);
    let t = wid.x + wid.y * groups.x;
    if (t >= tiles) {
        return;
    }
    let tx = (t % tiles_x) * SIDE;
    let ty = (t / tiles_x) * SIDE;
    var grid: array<u32, 324>;
    for (var j = 0u; j < HALO * HALO; j++) {
        let gx = i32(tx) + i32(j % HALO) - 1;
        let gy = i32(ty) + i32(j / HALO) - 1;
        var v = 0u;
        if (gx >= 0 && gy >= 0 && gx < i32(w) && gy < i32(h)) {
            v = load_label(u32(gy) * w + u32(gx));
            if (v != 0u) {
                v = min(v, load_label(v - 1u));
            }
        }
        grid[j] = v;
    }
    var moved = true;
    while (moved) {
        moved = false;
        for (var y = 1u; y <= SIDE; y++) {
            for (var x = 1u; x <= SIDE; x++) {
                moved = relax(&grid, y * HALO + x) || moved;
            }
        }
        for (var y = SIDE; y >= 1u; y--) {
            for (var x = SIDE; x >= 1u; x--) {
                moved = relax(&grid, y * HALO + x) || moved;
            }
        }
    }
    var changed = 0u;
    for (var y = 0u; y < SIDE; y++) {
        for (var x = 0u; x < SIDE; x++) {
            let gx = tx + x;
            let gy = ty + y;
            if (gx < w && gy < h) {
                let i = gy * w + gx;
                let out = grid[(y + 1u) * HALO + x + 1u];
                if (out != load_label(i)) {
                    changed = 1u;
                }
                store_label(i, out);
            }
        }
    }
    level[params.extra.y + t] = changed;
}
