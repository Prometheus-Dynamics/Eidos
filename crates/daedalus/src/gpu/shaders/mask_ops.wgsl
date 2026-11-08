// eidos-mask's mask ops (mask.ops) over whole images: combine, fill and
// copy (with a region), grayscale arithmetic, morphology (any structuring
// element by its offsets, the rectangle separably; the compositions open,
// close, gradient, top-hat and black-hat), hit-or-miss, and morphological
// reconstruction by tile propagation (propagate.wgsl). Each rule is the CPU
// op's: a byte is on when nonzero, and an output on is 255.
//
// Images are tight rows of bytes, four to a u32 word; a byte kernel writes
// one output word per invocation. Slots (binding = slot + 1): 0 the first
// source, 1 the second, 2 the output, 3 a stage between passes, 4 the
// structuring offsets (dx, dy, expected), 5 the flags, 6 and 7 the
// reconstruction states or the rectangle's row step (6).

struct Params {
    // width, height, words of the image, op
    size: vec4<u32>,
    // op arguments: value or threshold, offsets, input, output
    args: vec4<u32>,
    // region: x, y, width, height
    roi: vec4<u32>,
    // direction, flag base, connectivity (propagate.wgsl); radius
    extra: vec4<u32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> src: array<u32>;
@group(0) @binding(2) var<storage, read> src2: array<u32>;
@group(0) @binding(3) var<storage, read_write> dst: array<u32>;
@group(0) @binding(4) var<storage, read_write> stage: array<u32>;
@group(0) @binding(5) var<storage, read> offsets: array<vec4<i32>>;
@group(0) @binding(6) var<storage, read_write> level: array<u32>;
@group(0) @binding(7) var<storage, read_write> buf6: array<u32>;
@group(0) @binding(8) var<storage, read_write> buf7: array<u32>;

const COMBINE_AND: u32 = 0u;
const COMBINE_OR: u32 = 1u;
const COMBINE_XOR: u32 = 2u;
const COMBINE_SUBTRACT: u32 = 3u;

const ARITH_ABS_DIFF: u32 = 0u;
const ARITH_ADD: u32 = 1u;
const ARITH_SUB: u32 = 2u;
const ARITH_MIN: u32 = 3u;

// Morphology buffers, by number.
const BUF_SRC: u32 = 0u;
const BUF_STAGE: u32 = 1u;
const BUF_DST: u32 = 2u;
const BUF_ROWS: u32 = 3u;

// Morphology passes.
const PASS_OFFSETS_ERODE: u32 = 0u;
const PASS_OFFSETS_DILATE: u32 = 1u;
const PASS_ROWS_ERODE: u32 = 2u;
const PASS_ROWS_DILATE: u32 = 3u;
const PASS_COLUMNS_ERODE: u32 = 4u;
const PASS_COLUMNS_DILATE: u32 = 5u;
// output = first and not second, of the buffers args.z and args.y.
const PASS_SUBTRACT: u32 = 6u;

fn flat(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

fn byte_of(word: u32, k: u32) -> u32 {
    return (word >> (k * 8u)) & 255u;
}

fn mask(on: bool) -> u32 {
    return select(0u, 255u, on);
}

// ---------------------------------------------------------------- pixelwise

@compute @workgroup_size(64)
fn combine(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    if (word >= params.size.z) {
        return;
    }
    let a = src[word];
    let b = src2[word];
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let l = byte_of(a, k) != 0u;
        let r = byte_of(b, k) != 0u;
        var on = l;
        switch (params.size.w) {
            case COMBINE_AND: {
                on = l && r;
            }
            case COMBINE_OR: {
                on = l || r;
            }
            case COMBINE_XOR: {
                on = l != r;
            }
            case COMBINE_SUBTRACT: {
                on = l && !r;
            }
            default: {
                on = l;
            }
        }
        out |= mask(on) << (k * 8u);
    }
    dst[word] = out;
}

// `op(lhs, rhs)` per byte, thresholded to 0/255 when args.x <= 255.
@compute @workgroup_size(64)
fn arithmetic(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    if (word >= params.size.z) {
        return;
    }
    let a = src[word];
    let b = src2[word];
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let l = byte_of(a, k);
        let r = byte_of(b, k);
        var v: u32;
        switch (params.size.w) {
            case ARITH_ABS_DIFF: {
                v = max(l, r) - min(l, r);
            }
            case ARITH_ADD: {
                v = min(l + r, 255u);
            }
            case ARITH_SUB: {
                v = select(0u, l - r, l > r);
            }
            case ARITH_MIN: {
                v = min(l, r);
            }
            default: {
                v = max(l, r);
            }
        }
        if (params.args.x <= 255u) {
            v = mask(v >= params.args.x);
        }
        out |= v << (k * 8u);
    }
    dst[word] = out;
}

fn in_roi(i: u32) -> bool {
    let x = i % params.size.x;
    let y = i / params.size.x;
    return x >= params.roi.x && y >= params.roi.y && x - params.roi.x < params.roi.z
        && y - params.roi.y < params.roi.w;
}

// The mask (src) with its region filled with args.x.
@compute @workgroup_size(64)
fn fill_region(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    if (word >= params.size.z) {
        return;
    }
    let a = src[word];
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        var v = byte_of(a, k);
        if (in_roi(word * 4u + k)) {
            v = params.args.x;
        }
        out |= v << (k * 8u);
    }
    dst[word] = out;
}

// The destination (src2) with its region copied from the source (src).
@compute @workgroup_size(64)
fn copy_region(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    if (word >= params.size.z) {
        return;
    }
    let a = src[word];
    let b = src2[word];
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        var v = byte_of(b, k);
        if (in_roi(word * 4u + k)) {
            v = byte_of(a, k);
        }
        out |= v << (k * 8u);
    }
    dst[word] = out;
}

// ---------------------------------------------------------------- morphology

fn read_byte(buffer: u32, i: u32) -> u32 {
    var w: u32;
    switch (buffer) {
        case BUF_SRC: {
            w = src[i >> 2u];
        }
        case BUF_STAGE: {
            w = stage[i >> 2u];
        }
        case BUF_DST: {
            w = dst[i >> 2u];
        }
        default: {
            w = buf6[i >> 2u];
        }
    }
    return byte_of(w, i & 3u);
}

fn write_word(buffer: u32, word: u32, v: u32) {
    switch (buffer) {
        case BUF_STAGE: {
            stage[word] = v;
        }
        case BUF_DST: {
            dst[word] = v;
        }
        default: {
            buf6[word] = v;
        }
    }
}

// Whether pixel (x, y) of `buffer` is on; off outside the image.
fn on_at(buffer: u32, x: i32, y: i32) -> bool {
    let w = i32(params.size.x);
    let h = i32(params.size.y);
    if (x < 0 || y < 0 || x >= w || y >= h) {
        return false;
    }
    return read_byte(buffer, u32(y * w + x)) != 0u;
}

fn morph_value(step: u32, input: u32, x: u32, y: u32) -> bool {
    let w = params.size.x;
    let h = params.size.y;
    let r = params.extra.w;
    switch (step) {
        case PASS_OFFSETS_ERODE, PASS_OFFSETS_DILATE: {
            let dilate = step == PASS_OFFSETS_DILATE;
            for (var k = 0u; k < params.args.y; k++) {
                let o = offsets[k];
                let xx = i32(x) + o.x;
                let yy = i32(y) + o.y;
                let inside = xx >= 0 && yy >= 0 && xx < i32(w) && yy < i32(h);
                if (dilate) {
                    if (inside && on_at(input, xx, yy)) {
                        return true;
                    }
                } else if (!inside || !on_at(input, xx, yy)) {
                    return false;
                }
            }
            return !dilate;
        }
        case PASS_ROWS_ERODE, PASS_COLUMNS_ERODE: {
            // Off when the window leaves the image or holds an off pixel.
            let rows = step == PASS_ROWS_ERODE;
            let c = select(y, x, rows);
            let n = select(h, w, rows);
            if (c < r || c + r >= n) {
                return false;
            }
            for (var d = c - r; d <= c + r; d++) {
                let on = select(on_at(input, i32(x), i32(d)), on_at(input, i32(d), i32(y)), rows);
                if (!on) {
                    return false;
                }
            }
            return true;
        }
        case PASS_ROWS_DILATE, PASS_COLUMNS_DILATE: {
            let rows = step == PASS_ROWS_DILATE;
            let c = select(y, x, rows);
            let n = select(h, w, rows);
            let lo = select(0u, c - r, c >= r);
            let hi = min(c + r, n - 1u);
            for (var d = lo; d <= hi; d++) {
                let on = select(on_at(input, i32(x), i32(d)), on_at(input, i32(d), i32(y)), rows);
                if (on) {
                    return true;
                }
            }
            return false;
        }
        default: {
            // PASS_SUBTRACT: input (args.z) on and args.y's buffer off.
            return on_at(input, i32(x), i32(y)) && !on_at(params.args.y, i32(x), i32(y));
        }
    }
}

// The window's minimum (the erosion, 0 when the window leaves the image) or
// maximum (the dilation, clipped) along the row or column of (x, y), the
// byte rule of the CPU's rectangles past its fused rows.
fn grey_value(step: u32, input: u32, x: u32, y: u32) -> u32 {
    let w = params.size.x;
    let h = params.size.y;
    let r = params.extra.w;
    let rows = step == PASS_ROWS_ERODE || step == PASS_ROWS_DILATE;
    let dilate = step == PASS_ROWS_DILATE || step == PASS_COLUMNS_DILATE;
    let c = select(y, x, rows);
    let n = select(h, w, rows);
    if (!dilate && (c < r || c + r >= n)) {
        return 0u;
    }
    let lo = select(0u, c - r, c >= r);
    let hi = min(c + r, n - 1u);
    var best = select(255u, 0u, dilate);
    for (var d = lo; d <= hi; d++) {
        let i = select(d * w + x, y * w + d, rows);
        let v = read_byte(input, i);
        best = select(min(best, v), max(best, v), dilate);
    }
    return best;
}

// One morphology step (size.w) from buffer args.z into buffer args.w;
// args.x asks the rectangle steps for the byte rule.
@compute @workgroup_size(64)
fn morphology(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    if (word >= params.size.z) {
        return;
    }
    let n = params.size.x * params.size.y;
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            let x = i % params.size.x;
            let y = i / params.size.x;
            let step = params.size.w;
            var v: u32;
            if (params.args.x != 0u && step >= PASS_ROWS_ERODE && step <= PASS_COLUMNS_DILATE) {
                v = grey_value(step, params.args.z, x, y);
            } else {
                v = mask(morph_value(step, params.args.z, x, y));
            }
            out |= v << (k * 8u);
        }
    }
    write_word(params.args.w, word, out);
}

// Hit-or-miss: on where every offset's expectation (1 on, 2 off) holds;
// pixels outside the image are off.
@compute @workgroup_size(64)
fn hit_or_miss(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    if (word >= params.size.z) {
        return;
    }
    let n = params.size.x * params.size.y;
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            let x = i32(i % params.size.x);
            let y = i32(i / params.size.x);
            var hit = true;
            for (var j = 0u; j < params.args.y; j++) {
                let o = offsets[j];
                let on = on_at(BUF_SRC, x + o.x, y + o.y);
                if ((o.z == 1 && !on) || (o.z == 2 && on)) {
                    hit = false;
                    break;
                }
            }
            out |= mask(hit) << (k * 8u);
        }
    }
    dst[word] = out;
}

// ---------------------------------------------------------------- reconstruction

// Per pixel: in where marker (src) and mask (src2) are both on, may join
// where the mask is.
@compute @workgroup_size(64)
fn recon_classify(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = id.x + id.y * groups.x * 64u;
    if (i >= params.size.x * params.size.y) {
        return;
    }
    let marker = byte_of(src[i >> 2u], i & 3u) != 0u;
    let m = byte_of(src2[i >> 2u], i & 3u) != 0u;
    buf6[i] = select(select(0u, WEAK, m), STRONG, m && marker);
}

var<workgroup> same: array<u32, 256>;

// Whether marker and mask are byte for byte equal: per workgroup of 256
// words a flag (1 where any differs), then one workgroup's or of them
// at level[params.args.x].
@compute @workgroup_size(256)
fn recon_differs(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_id) lid: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let g = wid.x + wid.y * groups.x;
    let word = g * 256u + lid.x;
    var differs = 0u;
    if (word < params.size.z) {
        differs = select(0u, 1u, src[word] != src2[word]);
    }
    same[lid.x] = differs;
    workgroupBarrier();
    for (var stride = 128u; stride > 0u; stride >>= 1u) {
        if (lid.x < stride) {
            same[lid.x] |= same[lid.x + stride];
        }
        workgroupBarrier();
    }
    if (lid.x == 0u) {
        level[params.args.x + 1u + g] = same[0];
    }
}

@compute @workgroup_size(256)
fn recon_differs_reduce(@builtin(local_invocation_id) lid: vec3<u32>) {
    let count = params.args.y;
    var differs = 0u;
    for (var g = lid.x; g < count; g += 256u) {
        differs |= level[params.args.x + 1u + g];
    }
    same[lid.x] = differs;
    workgroupBarrier();
    for (var stride = 128u; stride > 0u; stride >>= 1u) {
        if (lid.x < stride) {
            same[lid.x] |= same[lid.x + stride];
        }
        workgroupBarrier();
    }
    if (lid.x == 0u) {
        level[params.args.x] = same[0];
    }
}

// The reconstruction: the marker itself when it equals the mask, else 255
// where the state (buffer 6) is in.
@compute @workgroup_size(64)
fn recon_emit(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    if (word >= params.size.z) {
        return;
    }
    if (level[params.args.x] == 0u) {
        dst[word] = src[word];
        return;
    }
    let n = params.size.x * params.size.y;
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            out |= mask(buf6[i] == STRONG) << (k * 8u);
        }
    }
    dst[word] = out;
}
