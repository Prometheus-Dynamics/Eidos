// The frame row kernels of eidos-frame (frame.row_kernels) over whole
// images: luma threshold and packed luma, row fill, the 2x2 colour
// downscale, packed luma differences and their masks, the 5x5 median and
// the 3x3 speckle rows (replicated borders), box-window sums with a rule,
// and per-row sums of absolute differences.
//
// Images are tight rows of bytes, four to a u32 word. A byte op writes one
// output word per invocation, so no two invocations share a word.
//
// Slots (binding = slot + 1): 0 the source, 1 the second source (the
// previous frame of a difference), 2 the output bytes, 3 and 4 the window
// column sums and sums of squares, 5 and 6 the window sums and sums of
// squares per pixel, 7 the row sums.

struct Params {
    // width, height, output bytes, op
    size: vec4<u32>,
    // first (or only) layout: bytes per pixel, red, green, blue offsets
    first: vec4<u32>,
    // second layout: bytes per pixel, red, green, blue offsets
    second: vec4<u32>,
    // op arguments: level or threshold, mode, rounded, radius
    args: vec4<u32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> src: array<u32>;
@group(0) @binding(2) var<storage, read> src2: array<u32>;
@group(0) @binding(3) var<storage, read_write> dst: array<u32>;
@group(0) @binding(4) var<storage, read_write> cols: array<u32>;
@group(0) @binding(5) var<storage, read_write> colsq: array<u32>;
@group(0) @binding(6) var<storage, read_write> sums: array<u32>;
@group(0) @binding(7) var<storage, read_write> squares: array<u32>;
@group(0) @binding(8) var<storage, read_write> row_sums: array<u32>;

const OP_THRESHOLD: u32 = 0u;
const OP_FILL: u32 = 1u;
const OP_PACKED_LUMA: u32 = 2u;
const OP_DOWNSCALE: u32 = 3u;
const OP_LUMA_DIFF: u32 = 4u;
const OP_DIFF_MASK: u32 = 5u;
const OP_MEDIAN5: u32 = 6u;
const OP_SPECKLE3: u32 = 7u;

fn flat(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

fn src_byte(i: u32) -> u32 {
    return (src[i >> 2u] >> ((i & 3u) * 8u)) & 255u;
}

fn src2_byte(i: u32) -> u32 {
    return (src2[i >> 2u] >> ((i & 3u) * 8u)) & 255u;
}

// Rec. 601 weights 77, 150, 29 (summing to 256) on a packed pixel.
fn luma_sum_first(pixel: u32) -> u32 {
    let base = pixel * params.first.x;
    return 77u * src_byte(base + params.first.y) + 150u * src_byte(base + params.first.z)
        + 29u * src_byte(base + params.first.w);
}

fn luma_sum_second(pixel: u32) -> u32 {
    let base = pixel * params.second.x;
    return 77u * src2_byte(base + params.second.y) + 150u * src2_byte(base + params.second.z)
        + 29u * src2_byte(base + params.second.w);
}

fn clamped(x: i32, y: i32) -> u32 {
    let w = i32(params.size.x);
    let h = i32(params.size.y);
    return src_byte(u32(clamp(y, 0, h - 1) * w + clamp(x, 0, w - 1)));
}

// The 5x5 median with replicated borders: the 13th smallest of 25.
fn median5(x: i32, y: i32) -> u32 {
    var v: array<u32, 25>;
    for (var dy = 0; dy < 5; dy++) {
        for (var dx = 0; dx < 5; dx++) {
            v[dy * 5 + dx] = clamped(x + dx - 2, y + dy - 2);
        }
    }
    for (var i = 0; i < 13; i++) {
        var low = i;
        for (var j = i + 1; j < 25; j++) {
            if (v[j] < v[low]) {
                low = j;
            }
        }
        let t = v[i];
        v[i] = v[low];
        v[low] = t;
    }
    return v[12];
}

// The 3x3 median with replicated borders: the 5th smallest of 9.
fn median3(x: i32, y: i32) -> u32 {
    var v: array<u32, 9>;
    for (var dy = 0; dy < 3; dy++) {
        for (var dx = 0; dx < 3; dx++) {
            v[dy * 3 + dx] = clamped(x + dx - 1, y + dy - 1);
        }
    }
    for (var i = 0; i < 5; i++) {
        var low = i;
        for (var j = i + 1; j < 9; j++) {
            if (v[j] < v[low]) {
                low = j;
            }
        }
        let t = v[i];
        v[i] = v[low];
        v[low] = t;
    }
    return v[4];
}

fn mask(on: bool) -> u32 {
    return select(0u, 255u, on);
}

// Output byte `i` of the op.
fn byte_at(i: u32) -> u32 {
    let w = params.size.x;
    switch params.size.w {
        case OP_THRESHOLD: {
            return mask(src_byte(i) >= params.args.x);
        }
        case OP_FILL: {
            // Row y is filled with source byte y.
            return src_byte(i / w);
        }
        case OP_PACKED_LUMA: {
            let rounding = select(0u, 128u, params.args.z != 0u);
            return (luma_sum_first(i) + rounding) >> 8u;
        }
        case OP_DOWNSCALE: {
            let half = w / 2u;
            let x = (i % half) * 2u;
            let y = (i / half) * 2u;
            let top = y * w + x;
            return (src_byte(top) + src_byte(top + 1u) + src_byte(top + w) + src_byte(top + w + 1u)) >> 2u;
        }
        case OP_LUMA_DIFF: {
            let previous = luma_sum_second(i) >> 8u;
            let current = luma_sum_first(i) >> 8u;
            return max(previous, current) - min(previous, current);
        }
        case OP_DIFF_MASK: {
            if (params.args.x == 255u) {
                return 0u;
            }
            let previous = i32(luma_sum_second(i) >> 8u);
            let current = i32(luma_sum_first(i) >> 8u);
            var change = abs(current - previous);
            if (params.args.y == 1u) {
                change = max(current - previous, 0);
            } else if (params.args.y == 2u) {
                change = max(previous - current, 0);
            }
            return mask(u32(change) >= params.args.x + 1u);
        }
        case OP_MEDIAN5: {
            return median5(i32(i % w), i32(i / w));
        }
        case OP_SPECKLE3: {
            let centre = src_byte(i);
            if (params.args.x == 0u) {
                return centre;
            }
            let median = median3(i32(i % w), i32(i / w));
            return select(centre, median, max(centre, median) - min(centre, median) >= params.args.x);
        }
        default: {
            return 0u;
        }
    }
}

fn emit(id: vec3<u32>, groups: vec3<u32>) {
    let word = flat(id, groups);
    let first = word * 4u;
    if (first >= params.size.z) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        if (first + k < params.size.z) {
            out |= byte_at(first + k) << (k * 8u);
        }
    }
    dst[word] = out;
}

// One entry per op; each reads the op from the uniform block (the host
// sets it to the entry's own op) through the shared byte writer.
@compute @workgroup_size(64)
fn luma_threshold(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    emit(id, groups);
}

@compute @workgroup_size(64)
fn fill_rows(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    emit(id, groups);
}

@compute @workgroup_size(64)
fn packed_luma(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    emit(id, groups);
}

@compute @workgroup_size(64)
fn downscale_2x2(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    emit(id, groups);
}

@compute @workgroup_size(64)
fn luma_difference(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    emit(id, groups);
}

@compute @workgroup_size(64)
fn difference_mask(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    emit(id, groups);
}

@compute @workgroup_size(64)
fn median_5x5(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    emit(id, groups);
}

@compute @workgroup_size(64)
fn speckle_3x3(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    emit(id, groups);
}

// Window column sums: per pixel, the luma and squared luma of rows
// y - radius ..= y + radius clipped to the image.
@compute @workgroup_size(64)
fn window_columns(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat(id, groups);
    let w = params.size.x;
    let h = params.size.y;
    if (i >= w * h) {
        return;
    }
    let x = i % w;
    let y = i / w;
    let r = params.args.w;
    let y0 = select(0u, y - r, y >= r);
    let y1 = min(y + r + 1u, h);
    var sum = 0u;
    var square = 0u;
    for (var row = y0; row < y1; row++) {
        let v = src_byte(row * w + x);
        sum += v;
        square += v * v;
    }
    cols[i] = sum;
    colsq[i] = square;
}

// Window sums: the column sums of x - radius ..= x + radius clipped to the
// row, and the rule (luma above the window mean: value * count > sum) for
// four pixels an invocation.
@compute @workgroup_size(64)
fn window_rows(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let w = params.size.x;
    let h = params.size.y;
    let first = word * 4u;
    if (first >= w * h) {
        return;
    }
    let r = params.args.w;
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = first + k;
        if (i < w * h) {
            let x = i % w;
            let y = i / w;
            let x0 = select(0u, x - r, x >= r);
            let x1 = min(x + r + 1u, w);
            let y0 = select(0u, y - r, y >= r);
            let y1 = min(y + r + 1u, h);
            var sum = 0u;
            var square = 0u;
            for (var col = x0; col < x1; col++) {
                sum += cols[y * w + col];
                square += colsq[y * w + col];
            }
            sums[i] = sum;
            squares[i] = square;
            let count = (x1 - x0) * (y1 - y0);
            out |= mask(src_byte(i) * count > sum) << (k * 8u);
        }
    }
    dst[word] = out;
}

var<workgroup> partial: array<u32, 64>;

// Per row, the sum of absolute differences of the two sources: a
// workgroup a row.
@compute @workgroup_size(64)
fn row_sad(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_id) lid: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let y = wid.x + wid.y * groups.x;
    let w = params.size.x;
    var sum = 0u;
    if (y < params.size.y) {
        for (var x = lid.x; x < w; x += 64u) {
            let a = src_byte(y * w + x);
            let b = src2_byte(y * w + x);
            sum += max(a, b) - min(a, b);
        }
    }
    partial[lid.x] = sum;
    workgroupBarrier();
    for (var stride = 32u; stride > 0u; stride >>= 1u) {
        if (lid.x < stride) {
            partial[lid.x] += partial[lid.x + stride];
        }
        workgroupBarrier();
    }
    if (lid.x == 0u && y < params.size.y) {
        row_sums[y] = partial[0];
    }
}
