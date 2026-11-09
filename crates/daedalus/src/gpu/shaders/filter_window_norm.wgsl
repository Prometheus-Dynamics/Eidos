// Local mean/stddev normalization on the GPU: the integral image and the
// integral of squares of the luma, built row by row and column by column
// (one writer per entry), then each pixel from its window clipped to the
// image, in the CPU's unfused f32 order. Each integral pass walks a row or a
// column serially; an invocation owns one.
//
// Slots: 2 the output bytes, 3 the integral (wrapping u32, (w + 1) x (h + 1)),
// 4 the integral of squares (u64).
// `args` holds the radius, the goal mean, the goal stddev and the smallest
// stddev.

@group(0) @binding(3) var<storage, read_write> dst: array<u32>;
@group(0) @binding(4) var<storage, read_write> integral: array<u32>;
@group(0) @binding(5) var<storage, read_write> squares: array<vec2<u32>>;

// Each row's prefix sums, and the zero top row and left column (the buffers
// keep their contents across calls).
@compute @workgroup_size(64)
fn integral_rows(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let y = flat(id, groups);
    let w = params.size.x;
    if (y >= params.size.y) {
        return;
    }
    let stride = w + 1u;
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
        let value = luma_at(0u, x, y, w);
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
    if (x > params.size.x) {
        return;
    }
    let stride = params.size.x + 1u;
    for (var y = 1u; y < params.size.y; y++) {
        let index = (y + 1u) * stride + x;
        integral[index] += integral[y * stride + x];
        squares[index] = u64_add(squares[index], squares[y * stride + x]);
    }
}

// `q.round().clamp(0.0, 255.0) as u8`, rounding half away from zero.
fn round_byte(q: f32) -> u32 {
    if (q <= 0.0) {
        return 0u;
    }
    if (q >= 255.0) {
        return 255u;
    }
    let whole = floor(q);
    return u32(whole) + select(0u, 1u, q - whole >= 0.5);
}

fn window_pixel(value: u32, x: u32, y: u32) -> u32 {
    let w = params.size.x;
    let h = params.size.y;
    let radius = params.args.x;
    let goal_mean = f32(params.args.y);
    let goal_stddev = f32(params.args.z);
    let min_stddev = f32(params.args.w);
    let x0 = x - min(x, radius);
    let y0 = y - min(y, radius);
    let x1 = min(x + radius + 1u, w);
    let y1 = min(y + radius + 1u, h);
    let stride = w + 1u;
    let count = u32_to_f32((x1 - x0) * (y1 - y0));
    let sum = integral[y1 * stride + x1] + integral[y0 * stride + x0]
        - integral[y0 * stride + x1] - integral[y1 * stride + x0];
    let sq = u64_sub(
        u64_sub(u64_add(squares[y1 * stride + x1], squares[y0 * stride + x0]), squares[y0 * stride + x1]),
        squares[y1 * stride + x0],
    );
    let mean = exact_div(u32_to_f32(sum), count);
    let variance = (exact_div(u64_to_f32(sq), count) - exact_mul(mean, mean)) + exact_zero;
    let stddev = max(exact_sqrt(max(variance, 0.0)), min_stddev);
    let normalized = exact_mul((f32(value) - mean) + exact_zero, exact_div(goal_stddev, stddev)) + goal_mean;
    return round_byte(normalized);
}

@compute @workgroup_size(64)
fn normalize_window(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = params.fargs.x;
    let word = flat(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    let w = params.size.x;
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            out |= window_pixel(byte_of(luma[word], k), i % w, i / w) << (k * 8u);
        }
    }
    dst[word] = out;
}
