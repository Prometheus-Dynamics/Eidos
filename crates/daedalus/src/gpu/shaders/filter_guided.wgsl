// filter.blur's fast guided filter on the GPU, in the CPU's f32 order: the
// integer integrals of the (possibly subsampled) luma, the coefficients a and
// b with its unfused products, the f32 integrals of each coefficient built
// row by row then column by column (one writer per entry, the CPU's own add
// order), their window means, and the output. Each integral pass walks a row
// or a column serially; an invocation owns one.
//
// Float values are stored as u32 bits. The only non-finite value the op
// makes is the NaN of a zero-variance window under epsilon 0 (`0.0 / 0.0`),
// which the CPU carries through its integrals; a kernel cannot rely on NaN
// in WGSL, so it travels here as the bit pattern NAN_BITS and every add of
// these values tests for it.
//
// `args` holds the low-resolution width and height, the subsampling and the
// low-resolution radius; `fargs` exact_zero and epsilon.

@group(0) @binding(3) var<storage, read_write> low: array<u32>;
@group(0) @binding(4) var<storage, read_write> integral: array<u32>;
@group(0) @binding(5) var<storage, read_write> squares: array<vec2<u32>>;
@group(0) @binding(6) var<storage, read_write> coeff: array<u32>;
@group(0) @binding(7) var<storage, read_write> float_integral: array<u32>;
@group(0) @binding(8) var<storage, read_write> dst: array<u32>;

const NAN_BITS: u32 = 0x7fc00000u;

fn low_w() -> u32 {
    return params.args.x;
}

fn low_h() -> u32 {
    return params.args.y;
}

fn low_stride() -> u32 {
    return params.args.x + 1u;
}

fn low_at(i: u32) -> u32 {
    return (low[i >> 2u] >> ((i & 3u) * 8u)) & 255u;
}

// `a + b` of two stored values, the NaN sticky.
fn add_bits(a: u32, b: u32) -> u32 {
    if (a == NAN_BITS || b == NAN_BITS) {
        return NAN_BITS;
    }
    return bitcast<u32>(bitcast<f32>(a) + bitcast<f32>(b));
}

fn sub_bits(a: u32, b: u32) -> u32 {
    if (a == NAN_BITS || b == NAN_BITS) {
        return NAN_BITS;
    }
    return bitcast<u32>(bitcast<f32>(a) - bitcast<f32>(b));
}

// The nearest-neighbour low-resolution luma; at subsampling 1 the luma.
@compute @workgroup_size(64)
fn downsample(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let n = low_w() * low_h();
    if (word * 4u >= n) {
        return;
    }
    let s = params.args.z;
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            let src_x = min((i % low_w()) * s, params.size.x - 1u);
            let src_y = min((i / low_w()) * s, params.size.y - 1u);
            out |= luma_at(0u, src_x, src_y, params.size.x) << (k * 8u);
        }
    }
    low[word] = out;
}

// Each row's prefix sums, and the zero top row and left column (the buffers
// keep their contents across calls).
@compute @workgroup_size(64)
fn integral_rows(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let y = flat(id, groups);
    if (y >= low_h()) {
        return;
    }
    let w = low_w();
    let stride = low_stride();
    if (y == 0u) {
        for (var x = 0u; x <= w; x++) {
            integral[x] = 0u;
            squares[x] = vec2<u32>(0u, 0u);
        }
    }
    var row_sum = 0u;
    var row_squares = vec2<u32>(0u, 0u);
    integral[(y + 1u) * stride] = 0u;
    squares[(y + 1u) * stride] = vec2<u32>(0u, 0u);
    for (var x = 0u; x < w; x++) {
        let value = low_at(y * w + x);
        row_sum += value;
        row_squares = u64_add(row_squares, u64_of(value * value));
        let index = (y + 1u) * stride + x + 1u;
        integral[index] = row_sum;
        squares[index] = row_squares;
    }
}

@compute @workgroup_size(64)
fn integral_columns(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let x = flat(id, groups) + 1u;
    if (x > low_w()) {
        return;
    }
    let stride = low_stride();
    for (var y = 1u; y < low_h(); y++) {
        let index = (y + 1u) * stride + x;
        integral[index] += integral[y * stride + x];
        squares[index] = u64_add(squares[index], squares[y * stride + x]);
    }
}

@compute @workgroup_size(64)
fn coefficients(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = params.fargs.x;
    let i = flat(id, groups);
    let w = low_w();
    let h = low_h();
    let n = w * h;
    if (i >= n) {
        return;
    }
    let x = i % w;
    let y = i / w;
    let radius = params.args.w;
    let x0 = x - min(x, radius);
    let y0 = y - min(y, radius);
    let x1 = min(x + radius + 1u, w);
    let y1 = min(y + radius + 1u, h);
    let stride = low_stride();
    let area = u32_to_f32((x1 - x0) * (y1 - y0));
    let sum = u32_to_f32(
        integral[y1 * stride + x1] + integral[y0 * stride + x0]
            - integral[y0 * stride + x1] - integral[y1 * stride + x0],
    );
    let sq = u64_to_f32(u64_sub(
        u64_sub(u64_add(squares[y1 * stride + x1], squares[y0 * stride + x0]), squares[y0 * stride + x1]),
        squares[y1 * stride + x0],
    ));
    let inv_area = exact_div(1.0, area);
    let mean = exact_mul(sum, inv_area);
    let corr = exact_mul(sq, inv_area);
    var variance = corr - exact_mul(mean, mean);
    if (variance < 0.0) {
        variance = 0.0;
    }
    let epsilon = params.fargs.y;
    var a_bits: u32;
    var b_bits: u32;
    if (variance == 0.0 && epsilon == 0.0) {
        a_bits = NAN_BITS;
        b_bits = NAN_BITS;
    } else if (variance == 0.0) {
        a_bits = 0u;
        b_bits = bitcast<u32>(mean);
    } else {
        let a = exact_div(variance, variance + epsilon);
        a_bits = bitcast<u32>(a);
        b_bits = bitcast<u32>(mean - exact_mul(a, mean));
    }
    coeff[i] = a_bits;
    coeff[n + i] = b_bits;
}

// The f32 integrals, built row by row (the CPU's `row_sum`) then column by
// column (`above + row_prefix`): one entry point per coefficient.
fn float_integral_rows(which: u32, y: u32) {
    let w = low_w();
    let h = low_h();
    if (y >= h) {
        return;
    }
    let stride = low_stride();
    let base = which * w * h;
    if (y == 0u) {
        for (var x = 0u; x <= w; x++) {
            float_integral[x] = 0u;
        }
    }
    float_integral[(y + 1u) * stride] = 0u;
    var row_sum = 0u;
    for (var x = 0u; x < w; x++) {
        row_sum = add_bits(row_sum, coeff[base + y * w + x]);
        float_integral[(y + 1u) * stride + x + 1u] = row_sum;
    }
}

fn float_integral_columns(x: u32) {
    if (x > low_w()) {
        return;
    }
    let stride = low_stride();
    for (var y = 0u; y < low_h(); y++) {
        let index = (y + 1u) * stride + x;
        float_integral[index] = add_bits(float_integral[y * stride + x], float_integral[index]);
    }
}

fn box_mean(which: u32, i: u32) {
    let w = low_w();
    let h = low_h();
    let n = w * h;
    if (i >= n) {
        return;
    }
    exact_zero = params.fargs.x;
    let x = i % w;
    let y = i / w;
    let radius = params.args.w;
    let x0 = x - min(x, radius);
    let y0 = y - min(y, radius);
    let x1 = min(x + radius + 1u, w);
    let y1 = min(y + radius + 1u, h);
    let stride = low_stride();
    let area = u32_to_f32((x1 - x0) * (y1 - y0));
    let sum_bits = sub_bits(
        sub_bits(
            add_bits(float_integral[y1 * stride + x1], float_integral[y0 * stride + x0]),
            float_integral[y0 * stride + x1],
        ),
        float_integral[y1 * stride + x0],
    );
    var out = NAN_BITS;
    if (sum_bits != NAN_BITS) {
        out = bitcast<u32>(exact_div(bitcast<f32>(sum_bits), area));
    }
    coeff[which * n + i] = out;
}

@compute @workgroup_size(64)
fn float_rows_a(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    float_integral_rows(0u, flat(id, groups));
}

@compute @workgroup_size(64)
fn float_rows_b(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    float_integral_rows(1u, flat(id, groups));
}

@compute @workgroup_size(64)
fn float_columns(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    float_integral_columns(flat(id, groups) + 1u);
}

@compute @workgroup_size(64)
fn box_mean_a(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    box_mean(0u, flat(id, groups));
}

@compute @workgroup_size(64)
fn box_mean_b(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    box_mean(1u, flat(id, groups));
}

fn guided_output_byte(x: u32, y: u32) -> u32 {
    let lw = low_w();
    let lh = low_h();
    let s = params.args.z;
    let low_x = min(x / s, lw - 1u);
    let low_y = min(y / s, lh - 1u);
    let low_i = low_y * lw + low_x;
    let a_bits = coeff[low_i];
    let b_bits = coeff[lw * lh + low_i];
    if (a_bits == NAN_BITS || b_bits == NAN_BITS) {
        return 0u;
    }
    let tap = luma_at(0u, x, y, params.size.x);
    let q = exact_mul(bitcast<f32>(a_bits), f32(tap)) + bitcast<f32>(b_bits);
    if (q <= 0.0) {
        return 0u;
    }
    if (q >= 255.0) {
        return 255u;
    }
    let whole = floor(q);
    return u32(whole) + select(0u, 1u, q - whole >= 0.5);
}

@compute @workgroup_size(64)
fn guided_output(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = params.fargs.x;
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            out |= guided_output_byte(i % params.size.x, i / params.size.x) << (k * 8u);
        }
    }
    dst[word] = out;
}
