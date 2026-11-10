// `contour.runs`, the component gate (eidos_contour's run quad tracer before
// its trace): the runs painted into a byte mask, each run's links to the
// row above summed per component, the gate per component, and the kept
// components painted.
//
// - `paint_runs`: one invocation per mask word (four pixels): a pixel is set
//   when a run of its row covers it (binary search over the row's runs).
// - `clear_excess`, `links`: per component the sum over its runs (read off
//   the mask) of the number of runs in the row above that touch it
//   (8-connected) less one;
//   the component encloses `excess + 1` holes. Integer atomics: the sum does
//   not depend on the order.
// - `gate`: the CPU's gate per component (box sides, larger side, and with
//   `solid_max_side` its holes); the all-foreground image takes only the
//   width and height.
// - `paint_kept`: one invocation per mask word: the pixels of kept
//   components.
//
// Slots (binding = slot + 1): 0 runs (start | end << 16), 1 row offsets
// (height + 1), 2 unused, 3 mask words, 4 labels (per pixel, 0
// background), 5 component boxes (min x, min y, max x, max y, by label - 1),
// 6 excess (by label - 1), 7 keep (by label - 1).

struct Params {
    // width, height, mask words, runs
    size: vec4<u32>,
    // min width, min height, solid max side, min side
    gate: vec4<u32>,
    // components, all foreground (1), -, -
    misc: vec4<u32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> runs: array<u32>;
@group(0) @binding(2) var<storage, read> offsets: array<u32>;
@group(0) @binding(4) var<storage, read_write> mask: array<u32>;
@group(0) @binding(5) var<storage, read> labels: array<u32>;
@group(0) @binding(6) var<storage, read> boxes: array<vec4<u32>>;
@group(0) @binding(7) var<storage, read_write> excess: array<atomic<i32>>;
@group(0) @binding(8) var<storage, read_write> keep: array<u32>;

fn flat64(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

fn run_start(r: u32) -> u32 {
    return runs[r] & 0xffffu;
}

fn run_end(r: u32) -> u32 {
    return runs[r] >> 16u;
}

// Whether a run of row `y` covers column `x`: the last run starting at or
// before `x` ends after it.
fn covered(x: u32, y: u32) -> bool {
    var lo = offsets[y];
    var hi = offsets[y + 1u];
    // The first run starting after `x`.
    while (lo < hi) {
        let mid = lo + (hi - lo) / 2u;
        if (run_start(mid) <= x) {
            lo = mid + 1u;
        } else {
            hi = mid;
        }
    }
    return lo > offsets[y] && x < run_end(lo - 1u);
}

@compute @workgroup_size(64)
fn paint_runs(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let w = flat64(id, groups);
    if (w >= params.size.z) {
        return;
    }
    let n = params.size.x * params.size.y;
    var word = 0u;
    for (var k = 0u; k < 4u; k++) {
        let p = 4u * w + k;
        if (p < n && covered(p % params.size.x, p / params.size.x)) {
            word |= 0xffu << (8u * k);
        }
    }
    mask[w] = word;
}

@compute @workgroup_size(64)
fn clear_excess(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let c = flat64(id, groups);
    if (c >= params.misc.x) {
        return;
    }
    atomicStore(&excess[c], 0);
}

fn is_set(p: u32) -> bool {
    return ((mask[p / 4u] >> (8u * (p % 4u))) & 0xffu) != 0u;
}

// One invocation per pixel; a run's first pixel (set, its left neighbour
// clear) adds to its component the number of runs of the row above that
// touch it (8-connected: from the column left of its first pixel to the
// column right of its last) less one.
@compute @workgroup_size(64)
fn links(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = flat64(id, groups);
    let width = params.size.x;
    if (p >= width * params.size.y) {
        return;
    }
    let x = p % width;
    let y = p / width;
    if (!is_set(p) || (x > 0u && is_set(p - 1u))) {
        return;
    }
    var end = x;
    while (end + 1u < width && is_set(p + end + 1u - x)) {
        end += 1u;
    }
    var count = 0;
    if (y > 0u) {
        let above = p - width - x;
        let lo = select(0u, x - 1u, x > 0u);
        let hi = min(end + 1u, width - 1u);
        for (var a = lo; a <= hi; a++) {
            if (is_set(above + a) && (a == lo || !is_set(above + a - 1u))) {
                count += 1;
            }
        }
    }
    atomicAdd(&excess[labels[p] - 1u], count - 1);
}

@compute @workgroup_size(64)
fn gate(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let c = flat64(id, groups);
    if (c >= params.misc.x) {
        return;
    }
    let b = boxes[c];
    let box_width = b.z - b.x + 1u;
    let box_height = b.w - b.y + 1u;
    let wide = box_width >= params.gate.x;
    let tall = box_height >= params.gate.y;
    if (params.misc.y == 1u) {
        keep[c] = select(0u, 1u, wide && tall);
        return;
    }
    let side = max(box_width, box_height);
    let solid_too_large = params.gate.z > 0u && side >= params.gate.z;
    let has_hole = atomicLoad(&excess[c]) >= 0;
    let traced = side >= params.gate.w && wide && tall && !(solid_too_large && !has_hole);
    keep[c] = select(0u, 1u, traced);
}

@compute @workgroup_size(64)
fn paint_kept(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let w = flat64(id, groups);
    if (w >= params.size.z) {
        return;
    }
    let n = params.size.x * params.size.y;
    var word = 0u;
    for (var k = 0u; k < 4u; k++) {
        let p = 4u * w + k;
        if (p < n) {
            let label = labels[p];
            if (label != 0u && keep[label - 1u] == 1u) {
                word |= 0xffu << (8u * k);
            }
        }
    }
    mask[w] = word;
}
