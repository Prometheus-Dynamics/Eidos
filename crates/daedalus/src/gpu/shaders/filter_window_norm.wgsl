// Local mean/stddev normalization on the GPU: the integral image and the
// integral of squares of the luma, built row by row and column by column
// (one writer per entry), then each pixel from its window clipped to the
// image, in the CPU's unfused f32 order. Each integral pass walks a row or a
// column serially; an invocation owns one.
//
// Slots: 2 the output bytes, 3 the integral ((w + 1) x (h + 1), wrapping
// u32), 4 the integral of squares (u64, its low words), 5 the integral's high
// words when a window can sum past u32, 6 the squares' high words. Split in
// words, each buffer holds 4 bytes an entry under the storage binding limit.
// `args` holds the radius, the goal mean, the goal stddev and the smallest
// stddev; `extra.x` is 1 for the u64 integral.

@group(0) @binding(3) var<storage, read_write> dst: array<u32>;
@group(0) @binding(4) var<storage, read_write> integral: array<u32>;
@group(0) @binding(5) var<storage, read_write> squares_lo: array<u32>;
@group(0) @binding(6) var<storage, read_write> integral_hi: array<u32>;
@group(0) @binding(7) var<storage, read_write> squares_hi: array<u32>;

fn squares_get(index: u32) -> vec2<u32> {
    return vec2<u32>(squares_lo[index], squares_hi[index]);
}

fn squares_set(index: u32, value: vec2<u32>) {
    squares_lo[index] = value.x;
    squares_hi[index] = value.y;
}

fn wide_integral() -> bool {
    return params.extra.x == 1u;
}

fn integral_get(index: u32) -> vec2<u32> {
    if (wide_integral()) {
        return vec2<u32>(integral[index], integral_hi[index]);
    }
    return vec2<u32>(integral[index], 0u);
}

fn integral_set(index: u32, value: vec2<u32>) {
    integral[index] = value.x;
    if (wide_integral()) {
        integral_hi[index] = value.y;
    }
}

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
            integral_set(x, vec2<u32>(0u, 0u));
            squares_set(x, vec2<u32>(0u, 0u));
        }
    }
    var row_sum = vec2<u32>(0u, 0u);
    var row_squares = vec2<u32>(0u, 0u);
    integral_set((y + 1u) * stride, vec2<u32>(0u, 0u));
    squares_set((y + 1u) * stride, vec2<u32>(0u, 0u));
    for (var x = 0u; x < w; x++) {
        let value = luma_at(0u, x, y, w);
        row_sum = u64_add(row_sum, u64_of(value));
        row_squares = u64_add(row_squares, u64_of(value * value));
        let index = (y + 1u) * stride + x + 1u;
        integral_set(index, row_sum);
        squares_set(index, row_squares);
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
        integral_set(index, u64_add(integral_get(index), integral_get(y * stride + x)));
        squares_set(index, u64_add(squares_get(index), squares_get(y * stride + x)));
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
    var sum = u64_sub(
        u64_sub(u64_add(integral_get(y1 * stride + x1), integral_get(y0 * stride + x0)), integral_get(y0 * stride + x1)),
        integral_get(y1 * stride + x0),
    );
    if (!wide_integral()) {
        // Wrapping u32: exact while the window's sum fits.
        sum = vec2<u32>(sum.x, 0u);
    }
    let sq = u64_sub(
        u64_sub(u64_add(squares_get(y1 * stride + x1), squares_get(y0 * stride + x0)), squares_get(y0 * stride + x1)),
        squares_get(y1 * stride + x0),
    );
    let mean = exact_div(u64_to_f32(sum), count);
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
