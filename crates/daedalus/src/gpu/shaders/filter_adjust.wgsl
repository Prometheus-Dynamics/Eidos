// filter.adjustments on the GPU: the global folds and tile maps of the tight
// luma (luma_source.wgsl). Every op here is, per tile, one map of 256 byte
// values: a fold over the tile's pixels gives the tile's table, and the last
// pass maps each pixel through its tile's table. A global op is one tile of
// the whole image.
//
// The fold runs in one of two forms. A tile of at most 4096 pixels is one
// invocation (`tile_direct`). A larger tile is split into cells of at most
// 64 x 64 pixels; `cell_histogram`, `cell_sums` or `cell_minmax` reduces each
// cell, and `tile_merged` adds its cells and builds the table, so no
// invocation walks more than a cell of pixels or a tile of cells. Tables are
// built in the CPU's arithmetic: its exact f32 and f64 operations, its
// integer rounding, its clip limit.
//
// Slots: 2 the output bytes, 3 the cell reductions, 4 the tables (64 words a
// tile, four entries a word). Minimum/maximum also leaves `min | max << 8` in
// word 64 of the tables.
// `args` holds the tile size and the tile counts; `extra` the cells per tile
// on each axis and the mode. These ops read no border, so `border` holds the
// mode's arguments.

@group(0) @binding(3) var<storage, read_write> dst: array<u32>;
@group(0) @binding(4) var<storage, read_write> cells: array<u32>;
@group(0) @binding(5) var<storage, read_write> tables: array<u32>;

const MODE_EQUALIZE: u32 = 0u;
const MODE_CLAHE: u32 = 1u;
const MODE_CLAHE_64: u32 = 2u;
const MODE_PERCENTILE: u32 = 3u;
const MODE_GAIN: u32 = 4u;
const MODE_STDDEV_F32: u32 = 5u;
const MODE_STDDEV_Q16: u32 = 6u;
const MODE_MINMAX: u32 = 7u;

const CELL_SIDE: u32 = 64u;
const HIST_CELL_WORDS: u32 = 128u;
const SUMS_CELL_WORDS: u32 = 2u;

var<private> hist: array<u32, 256>;
var<private> tbl: array<u32, 256>;

fn tile_w() -> u32 {
    return params.args.x;
}

fn tile_h() -> u32 {
    return params.args.y;
}

fn tiles_x() -> u32 {
    return params.args.z;
}

fn tiles_y() -> u32 {
    return params.args.w;
}

fn sub_x() -> u32 {
    return params.extra.x;
}

fn sub_y() -> u32 {
    return params.extra.y;
}

fn mode() -> u32 {
    return params.extra.z;
}

fn tile_count() -> u32 {
    return tiles_x() * tiles_y();
}

fn cell_columns() -> u32 {
    return tiles_x() * sub_x();
}

fn cell_rows() -> u32 {
    return tiles_y() * sub_y();
}

// The pixel rectangle (x0, y0, x1, y1) of cell `cell`, clipped to its tile
// and the image; empty past the image.
fn cell_rect(cell: u32) -> vec4<u32> {
    let cx = cell % cell_columns();
    let cy = cell / cell_columns();
    let tx = cx / sub_x();
    let ty = cy / sub_y();
    let x0 = tx * tile_w() + (cx % sub_x()) * CELL_SIDE;
    let y0 = ty * tile_h() + (cy % sub_y()) * CELL_SIDE;
    let x1 = min(min(x0 + CELL_SIDE, tx * tile_w() + tile_w()), params.size.x);
    let y1 = min(min(y0 + CELL_SIDE, ty * tile_h() + tile_h()), params.size.y);
    return vec4<u32>(x0, y0, x1, y1);
}

fn tile_rect(tile: u32) -> vec4<u32> {
    let tx = tile % tiles_x();
    let ty = tile / tiles_x();
    let x0 = tx * tile_w();
    let y0 = ty * tile_h();
    return vec4<u32>(x0, y0, min(x0 + tile_w(), params.size.x), min(y0 + tile_h(), params.size.y));
}

@compute @workgroup_size(64)
fn cell_histogram(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let cell = flat(id, groups);
    if (cell >= cell_columns() * cell_rows()) {
        return;
    }
    let rect = cell_rect(cell);
    for (var y = rect.y; y < rect.w; y++) {
        for (var x = rect.x; x < rect.z; x++) {
            let value = luma_at(0u, x, y, params.size.x);
            hist[value] += 1u;
        }
    }
    let base = cell * HIST_CELL_WORDS;
    for (var b = 0u; b < HIST_CELL_WORDS; b++) {
        cells[base + b] = hist[b * 2u] | (hist[b * 2u + 1u] << 16u);
    }
}

@compute @workgroup_size(64)
fn cell_sums(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let cell = flat(id, groups);
    if (cell >= cell_columns() * cell_rows()) {
        return;
    }
    let rect = cell_rect(cell);
    var sum = 0u;
    var squares = 0u;
    for (var y = rect.y; y < rect.w; y++) {
        for (var x = rect.x; x < rect.z; x++) {
            let value = luma_at(0u, x, y, params.size.x);
            sum += value;
            squares += value * value;
        }
    }
    cells[cell * SUMS_CELL_WORDS] = sum;
    cells[cell * SUMS_CELL_WORDS + 1u] = squares;
}

@compute @workgroup_size(64)
fn cell_minmax(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let cell = flat(id, groups);
    if (cell >= cell_columns() * cell_rows()) {
        return;
    }
    let rect = cell_rect(cell);
    var lo = 255u;
    var hi = 0u;
    for (var y = rect.y; y < rect.w; y++) {
        for (var x = rect.x; x < rect.z; x++) {
            let value = luma_at(0u, x, y, params.size.x);
            lo = min(lo, value);
            hi = max(hi, value);
        }
    }
    cells[cell] = lo | (hi << 8u);
}

fn gather_direct(tile: u32) {
    let rect = tile_rect(tile);
    let total = (rect.z - rect.x) * (rect.w - rect.y);
    let m = mode();
    if (m == MODE_MINMAX) {
        var lo = 255u;
        var hi = 0u;
        for (var y = rect.y; y < rect.w; y++) {
            for (var x = rect.x; x < rect.z; x++) {
                let value = luma_at(0u, x, y, params.size.x);
                lo = min(lo, value);
                hi = max(hi, value);
            }
        }
        minmax_table(lo, hi);
    } else if (m >= MODE_GAIN) {
        var sum = 0u;
        var squares = 0u;
        for (var y = rect.y; y < rect.w; y++) {
            for (var x = rect.x; x < rect.z; x++) {
                let value = luma_at(0u, x, y, params.size.x);
                sum += value;
                squares += value * value;
            }
        }
        sums_table(u64_of(sum), u64_of(squares), total);
    } else {
        for (var y = rect.y; y < rect.w; y++) {
            for (var x = rect.x; x < rect.z; x++) {
                let value = luma_at(0u, x, y, params.size.x);
                hist[value] += 1u;
            }
        }
        hist_table(total);
    }
}

// One invocation per tile of at most 4096 pixels.
@compute @workgroup_size(64)
fn tile_direct(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = params.fargs.x;
    let tile = flat(id, groups);
    if (tile >= tile_count()) {
        return;
    }
    gather_direct(tile);
    write_table(tile);
}

// Adds a tile's cells and builds its table.
@compute @workgroup_size(64)
fn tile_merged(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = params.fargs.x;
    let tile = flat(id, groups);
    if (tile >= tile_count()) {
        return;
    }
    let rect = tile_rect(tile);
    let total = (rect.z - rect.x) * (rect.w - rect.y);
    let tx = tile % tiles_x();
    let ty = tile / tiles_x();
    let m = mode();
    var lo = 255u;
    var hi = 0u;
    var sum = vec2<u32>(0u, 0u);
    var squares = vec2<u32>(0u, 0u);
    for (var sy = 0u; sy < sub_y(); sy++) {
        for (var sx = 0u; sx < sub_x(); sx++) {
            let cell = (ty * sub_y() + sy) * cell_columns() + tx * sub_x() + sx;
            if (m == MODE_MINMAX) {
                let w = cells[cell];
                lo = min(lo, w & 255u);
                hi = max(hi, w >> 8u);
            } else if (m >= MODE_GAIN) {
                sum = u64_add(sum, u64_of(cells[cell * SUMS_CELL_WORDS]));
                squares = u64_add(squares, u64_of(cells[cell * SUMS_CELL_WORDS + 1u]));
            } else {
                for (var b = 0u; b < HIST_CELL_WORDS; b++) {
                    let w = cells[cell * HIST_CELL_WORDS + b];
                    hist[b * 2u] += w & 0xffffu;
                    hist[b * 2u + 1u] += w >> 16u;
                }
            }
        }
    }
    if (m == MODE_MINMAX) {
        minmax_table(lo, hi);
    } else if (m >= MODE_GAIN) {
        sums_table(sum, squares, total);
    } else {
        hist_table(total);
    }
    write_table(tile);
}

// Maps each pixel through its tile's table.
@compute @workgroup_size(64)
fn apply_table(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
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
            let tile = (i / w) / tile_h() * tiles_x() + (i % w) / tile_w();
            let value = byte_of(luma[word], k);
            let at = tile * 64u + (value >> 2u);
            out |= byte_of(tables[at], value & 3u) << (k * 8u);
        }
    }
    dst[word] = out;
}

fn write_table(tile: u32) {
    let base = tile * 64u;
    for (var word = 0u; word < 64u; word++) {
        let a = word * 4u;
        tables[base + word] = tbl[a] | (tbl[a + 1u] << 8u) | (tbl[a + 2u] << 16u) | (tbl[a + 3u] << 24u);
    }
}

fn identity_table() {
    for (var v = 0u; v < 256u; v++) {
        tbl[v] = v;
    }
}

// `q.round().clamp(0.0, 255.0) as u8`, rounding half away from zero (WGSL's
// `round` is half-to-even).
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

// `n / d` for a u64 `n` whose quotient fits a u32.
fn u64_div32(n: vec2<u32>, d: u32) -> u32 {
    if (n.y == 0u) {
        return n.x / d;
    }
    var q = 0u;
    var r = vec2<u32>(0u, 0u);
    for (var i = 64u; i > 0u; i--) {
        let bit = i - 1u;
        r = u64_shl(r, 1u);
        r.x |= u64_shr(n, bit).x & 1u;
        q <<= 1u;
        if (!u64_lt(r, u64_of(d))) {
            r = u64_sub(r, u64_of(d));
            q |= 1u;
        }
    }
    return q;
}

// `((delta * 255 + denominator / 2) / denominator).min(255)`.
fn equalized_value(delta: u32, denominator: u32) -> u32 {
    let numerator = u64_add(mul_wide(delta, 255u), u64_of(denominator / 2u));
    return min(u64_div32(numerator, denominator), 255u);
}

fn equalize_table(total: u32) {
    var cdf_min = 0u;
    for (var v = 0u; v < 256u; v++) {
        if (hist[v] != 0u) {
            cdf_min = hist[v];
            break;
        }
    }
    if (cdf_min == total) {
        identity_table();
        return;
    }
    let denominator = u32_to_f32(total - cdf_min);
    var cdf = 0u;
    for (var v = 0u; v < 256u; v++) {
        cdf += hist[v];
        let delta = cdf - min(cdf, cdf_min);
        tbl[v] = round_byte(exact_mul(exact_div(u32_to_f32(delta), denominator), 255.0));
    }
}

// CLAHE's clip, redistribution and equalization over `bins` bins (256, or 64
// of `value >> 2`).
fn clahe_table(total: u32, bins: u32) {
    let clip = params.border.x;
    var counts: array<u32, 256>;
    var bin_values: array<u32, 256>;
    let shift = select(0u, 2u, bins == 64u);
    for (var v = 0u; v < 256u; v++) {
        counts[v >> shift] += hist[v];
    }
    var excess = 0u;
    for (var b = 0u; b < bins; b++) {
        if (clip != 0u && counts[b] > clip) {
            excess += counts[b] - clip;
        }
    }
    let add_each = excess / bins;
    let remainder = excess % bins;
    // The redistributed CDF at the darkest occupied bin, so that bin maps to
    // 0 with or without clipping.
    var cdf_min = 0u;
    for (var b = 0u; b < bins; b++) {
        let clipped = select(min(counts[b], clip), counts[b], clip == 0u);
        cdf_min += clipped + add_each + select(0u, 1u, b < remainder);
        if (counts[b] != 0u) {
            break;
        }
    }
    if (cdf_min == total) {
        identity_table();
        return;
    }
    let denominator = total - cdf_min;
    var cdf = 0u;
    for (var b = 0u; b < bins; b++) {
        let clipped = select(min(counts[b], clip), counts[b], clip == 0u);
        cdf += clipped + add_each + select(0u, 1u, b < remainder);
        if (counts[b] != 0u) {
            bin_values[b] = equalized_value(cdf - cdf_min, denominator);
        }
    }
    for (var v = 0u; v < 256u; v++) {
        tbl[v] = bin_values[v >> shift];
    }
}

fn percentile_value(total: u32, milli: u32) -> u32 {
    let rank = u64_div32(mul_wide(total - min(total, 1u), milli), 1000u);
    var cdf = 0u;
    for (var v = 0u; v < 256u; v++) {
        cdf += hist[v];
        if (cdf > rank) {
            return v;
        }
    }
    return 255u;
}

// `(((value - low) * 255 + range / 2) / range).clamp(0, 255)`, the division
// truncating toward zero; the identity when low meets high.
fn stretch_table(lo: u32, hi: u32) {
    if (lo >= hi) {
        identity_table();
        return;
    }
    let range = i32(hi - lo);
    for (var v = 0; v < 256; v++) {
        let scaled = ((v - i32(lo)) * 255 + range / 2) / range;
        tbl[u32(v)] = u32(clamp(scaled, 0, 255));
    }
}

fn hist_table(total: u32) {
    switch (mode()) {
        case MODE_EQUALIZE: {
            equalize_table(total);
        }
        case MODE_CLAHE: {
            clahe_table(total, 256u);
        }
        case MODE_CLAHE_64: {
            clahe_table(total, 64u);
        }
        default: {
            let low = percentile_value(total, params.border.x);
            let high = percentile_value(total, params.border.y);
            stretch_table(low, high);
        }
    }
}

fn minmax_table(lo: u32, hi: u32) {
    tables[64] = lo | (hi << 8u);
    if (lo == hi || (lo == 0u && hi == 255u)) {
        identity_table();
        return;
    }
    stretch_table(lo, hi);
}

fn gain_table(sum: vec2<u32>, total: u32) {
    let goal = params.border.x;
    let min_mean = params.border.y;
    let max_gain = params.border.z;
    let mean = max(u64_div32(u64_add(sum, u64_of(total / 2u)), total), min_mean);
    let gain = min(min(goal * 1000u / mean, max_gain), 65535u);
    for (var v = 0u; v < 256u; v++) {
        tbl[v] = min((v * gain + 500u) / 1000u, 255u);
    }
}

fn stddev_f32_table(sum: vec2<u32>, squares: vec2<u32>, total: u32) {
    let goal = f32(params.border.x);
    let goal_stddev = f32(params.border.y);
    let min_stddev = f32(params.border.z);
    let count = u32_to_f32(total);
    let mean = exact_div(u64_to_f32(sum), count);
    let variance = (exact_div(u64_to_f32(squares), count) - exact_mul(mean, mean)) + exact_zero;
    let stddev = exact_sqrt(max(variance, 0.0));
    let scale = exact_div(goal_stddev, max(stddev, min_stddev));
    for (var v = 0u; v < 256u; v++) {
        let normalized = exact_mul(((f32(v) - mean) + exact_zero), scale) + goal;
        tbl[v] = round_byte(normalized);
    }
}

// `a.round() as i64`, half away from zero, two's complement, for a finite
// value within the i64 range.
fn d_round_i64(a: vec2<u32>) -> vec2<u32> {
    if (d_is_zero(a)) {
        return vec2<u32>(0u, 0u);
    }
    let e = i32(d_exp(a)) - 1023;
    if (e < -1) {
        return vec2<u32>(0u, 0u);
    }
    let m = d_mant(a);
    var magnitude: vec2<u32>;
    if (e >= 52) {
        magnitude = u64_shl(m, u32(e - 52));
    } else {
        let s = u32(52 - e);
        magnitude = u64_shr(m, s);
        if ((u64_shr(m, s - 1u).x & 1u) == 1u) {
            magnitude = u64_add(magnitude, vec2<u32>(1u, 0u));
        }
    }
    if (d_sign(a) == 1u) {
        return u64_sub(vec2<u32>(0u, 0u), magnitude);
    }
    return magnitude;
}

const D_TWO_16: vec2<u32> = vec2<u32>(0u, 0x40f00000u);

// The CPU's f64 fixed-point affine of a tile and its pixel map.
fn stddev_q16_table(sum: vec2<u32>, squares: vec2<u32>, total: u32) {
    let goal = d_from_u32(params.border.x);
    let goal_stddev = d_from_u32(params.border.y);
    let min_stddev = d_from_u32(params.border.z);
    let count = d_from_u32(total);
    let mean = d_div(d_from_u64(sum), count);
    var variance = d_sub(d_div(d_from_u64(squares), count), d_mul(mean, mean));
    if (d_lt(variance, D_ZERO)) {
        variance = D_ZERO;
    }
    var stddev = d_sqrt(variance);
    if (d_lt(stddev, min_stddev)) {
        stddev = min_stddev;
    }
    let scale = d_round_i64(d_mul(d_div(goal_stddev, stddev), D_TWO_16)).x;
    let offset = d_round_i64(d_sub(d_mul(goal, D_TWO_16), d_mul(mean, d_from_u32(scale))));
    for (var v = 0u; v < 256u; v++) {
        let value = u64_add(u64_add(mul_wide(v, scale), offset), u64_of(32768u));
        if ((value.y >> 31u) == 1u) {
            tbl[v] = 0u;
        } else if ((value.y >> 16u) != 0u) {
            tbl[v] = 255u;
        } else {
            tbl[v] = min((value.x >> 16u) | (value.y << 16u), 255u);
        }
    }
}

fn sums_table(sum: vec2<u32>, squares: vec2<u32>, total: u32) {
    switch (mode()) {
        case MODE_GAIN: {
            gain_table(sum, total);
        }
        case MODE_STDDEV_F32: {
            stddev_f32_table(sum, squares, total);
        }
        default: {
            stddev_q16_table(sum, squares, total);
        }
    }
}
