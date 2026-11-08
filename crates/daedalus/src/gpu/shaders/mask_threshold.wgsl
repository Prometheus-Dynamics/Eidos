// eidos-mask's thresholds (mask.threshold) over whole grey images: the
// fixed level, the clipped-window rules (adaptive mean, Bradley-Roth,
// Sauvola, Niblack and their integral forms, the mean-Sauvola cascade), the
// binomial (Gaussian) window in exact multi-word integers, the global levels
// (Otsu, triangle) from a histogram, and hysteresis by tile propagation.
// Every rule is the CPU's, operation for operation: integers exactly, f32
// unfused (exact.wgsl), u64 and f64 in software (wide.wgsl).
//
// Images are tight rows of bytes, four to a u32 word; a byte kernel writes
// one output word per invocation. Slots (binding = slot + 1): 0 the source,
// 1 the output, 2 and 3 the window column sums and sums of squares (two
// words a pixel), 4 the histograms, 5 the level and the hysteresis flags,
// 6 the Gaussian column sums or the hysteresis state, 7 the binomial
// weights or the second hysteresis state (propagate.wgsl).

struct Params {
    // width, height, words of the image, rule
    size: vec4<u32>,
    // radius, offset or level (i32 bits), keep milli or margin, polarity
    args: vec4<u32>,
    // k, exact zero, unused, unused
    fargs: vec4<f32>,
    // weight limbs, column limbs, row limbs; hysteresis: direction, flag
    // base, connectivity (propagate.wgsl)
    extra: vec4<u32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> src: array<u32>;
@group(0) @binding(2) var<storage, read_write> dst: array<u32>;
@group(0) @binding(3) var<storage, read_write> cols: array<u32>;
@group(0) @binding(4) var<storage, read_write> colsq: array<u32>;
@group(0) @binding(5) var<storage, read_write> hist: array<u32>;
@group(0) @binding(6) var<storage, read_write> level: array<u32>;
@group(0) @binding(7) var<storage, read_write> buf6: array<u32>;
@group(0) @binding(8) var<storage, read_write> buf7: array<u32>;

const RULE_MEAN: u32 = 0u;
const RULE_BRADLEY: u32 = 1u;
const RULE_SAUVOLA: u32 = 2u;
const RULE_NIBLACK: u32 = 3u;
const RULE_CASCADE: u32 = 4u;

const LEVEL_OTSU: u32 = 0u;
const LEVEL_TRIANGLE: u32 = 1u;

fn flat(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

fn src_byte(i: u32) -> u32 {
    return (src[i >> 2u] >> ((i & 3u) * 8u)) & 255u;
}

fn mask(on: bool) -> u32 {
    return select(0u, 255u, on);
}

// ---------------------------------------------------------------- fixed

@compute @workgroup_size(64)
fn fixed_threshold(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    if (word >= params.size.z) {
        return;
    }
    let v = src[word];
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        out |= mask(((v >> (k * 8u)) & 255u) >= params.args.y) << (k * 8u);
    }
    dst[word] = out;
}

// ---------------------------------------------------------------- windows

// Per pixel, the sum and the sum of squares (u64) of the column y - r ..=
// y + r clipped to the image.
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
    let r = params.args.x;
    let y0 = select(0u, y - r, y >= r);
    let y1 = min(y + r + 1u, h);
    var sum = 0u;
    var square = vec2<u32>(0u, 0u);
    for (var row = y0; row < y1; row++) {
        let v = src_byte(row * w + x);
        sum += v;
        square = u64_add(square, vec2<u32>(v * v, 0u));
    }
    cols[i] = sum;
    colsq[2u * i] = square.x;
    colsq[2u * i + 1u] = square.y;
}

// Sauvola (`sauvola`) or Niblack: the f32 rule of
// `local_stats_threshold_value_const`, unfused.
fn local_stats(value: u32, sum: u32, squares: vec2<u32>, count: u32, k: f32, sauvola: bool) -> bool {
    let n = f32(max(count, 1u));
    let mean = exact_div(u32_to_f32(sum), n);
    let variance = max(exact_div(u64_to_f32(squares), n) - exact_mul(mean, mean), 0.0);
    let stddev = exact_sqrt(variance);
    var threshold: f32;
    if (sauvola) {
        threshold = exact_mul(mean, 1.0 + exact_mul(k, stddev * 0.0078125 - 1.0));
    } else {
        threshold = mean + exact_mul(k, stddev);
    }
    return f32(value) >= threshold;
}

fn rule(value: u32, sum: u32, squares: vec2<u32>, count: u32) -> u32 {
    switch (params.size.w) {
        case RULE_MEAN: {
            // On when sum + count / 2 < (value + offset + 1) * count; a
            // negative value + offset is off.
            let adjusted = i32(value) + bitcast<i32>(params.args.y);
            var on = false;
            if (adjusted >= 0) {
                on = sum + count / 2u < (u32(adjusted) + 1u) * count;
            }
            let out = mask(on);
            return select(out, 255u - out, params.args.w == 1u);
        }
        case RULE_BRADLEY: {
            // Off when value * count * 1000 <= sum * keep_milli (u64).
            let lhs = mul_wide(value * count, 1000u);
            let rhs = mul_wide(sum, params.args.z);
            return mask(!u64_le(lhs, rhs));
        }
        case RULE_SAUVOLA: {
            return mask(local_stats(value, sum, squares, count, params.fargs.x, true));
        }
        case RULE_NIBLACK: {
            return mask(local_stats(value, sum, squares, count, params.fargs.x, false));
        }
        default: {
            // The mean-Sauvola cascade: the mean decides outside the margin.
            let n = max(count, 1u);
            let adjusted = i32(value) + bitcast<i32>(params.args.y);
            if (adjusted < 0) {
                return 0u;
            }
            let scaled = u32(adjusted) * n;
            let margin = params.args.z * n;
            let delta = max(scaled, sum) - min(scaled, sum);
            if (delta > margin) {
                return mask(scaled >= sum);
            }
            return mask(local_stats(value, sum, squares, n, params.fargs.x, true));
        }
    }
}

// The window x - r ..= x + r of the column sums, clipped to the row, and
// the rule, for four pixels an invocation.
@compute @workgroup_size(64)
fn window_rule(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = params.fargs.y;
    let word = flat(id, groups);
    let w = params.size.x;
    let h = params.size.y;
    let first = word * 4u;
    if (first >= w * h) {
        return;
    }
    let r = params.args.x;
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
            var square = vec2<u32>(0u, 0u);
            for (var col = x0; col < x1; col++) {
                let j = y * w + col;
                sum += cols[j];
                square = u64_add(square, vec2<u32>(colsq[2u * j], colsq[2u * j + 1u]));
            }
            out |= rule(src_byte(i), sum, square, (x1 - x0) * (y1 - y0)) << (k * 8u);
        }
    }
    dst[word] = out;
}

// ---------------------------------------------------------------- Gaussian

// Multi-word unsigned integers, limb 0 lowest; arithmetic modulo 2^320.
const LIMBS: u32 = 10u;

// acc += a (first `la` limbs) * b.
fn mp_mac_word(acc: ptr<function, array<u32, 10>>, a: array<u32, 10>, la: u32, b: u32) {
    var carry = 0u;
    for (var i = 0u; i < LIMBS; i++) {
        var p = vec2<u32>(0u, 0u);
        if (i < la) {
            p = mul_wide(a[i], b);
        }
        let s = u64_add(u64_add(p, vec2<u32>((*acc)[i], 0u)), vec2<u32>(carry, 0u));
        (*acc)[i] = s.x;
        carry = s.y;
    }
}

// acc += a (first `la` limbs) * b (first `lb` limbs).
fn mp_mac(acc: ptr<function, array<u32, 10>>, a: array<u32, 10>, la: u32, b: array<u32, 10>, lb: u32) {
    for (var j = 0u; j < lb; j++) {
        var carry = 0u;
        for (var i = 0u; i + j < LIMBS; i++) {
            var p = vec2<u32>(0u, 0u);
            if (i < la) {
                p = mul_wide(a[i], b[j]);
            }
            let s = u64_add(u64_add(p, vec2<u32>((*acc)[i + j], 0u)), vec2<u32>(carry, 0u));
            (*acc)[i + j] = s.x;
            carry = s.y;
        }
    }
}

fn mp_add(a: array<u32, 10>, b: array<u32, 10>) -> array<u32, 10> {
    var out: array<u32, 10>;
    var carry = 0u;
    for (var i = 0u; i < LIMBS; i++) {
        let s = u64_add(u64_add(vec2<u32>(a[i], 0u), vec2<u32>(b[i], 0u)), vec2<u32>(carry, 0u));
        out[i] = s.x;
        carry = s.y;
    }
    return out;
}

fn mp_half(a: array<u32, 10>) -> array<u32, 10> {
    var out: array<u32, 10>;
    for (var i = 0u; i < LIMBS; i++) {
        var high = 0u;
        if (i + 1u < LIMBS) {
            high = a[i + 1u] << 31u;
        }
        out[i] = (a[i] >> 1u) | high;
    }
    return out;
}

fn mp_lt(a: array<u32, 10>, b: array<u32, 10>) -> bool {
    for (var i = i32(LIMBS) - 1; i >= 0; i--) {
        if (a[i] != b[i]) {
            return a[i] < b[i];
        }
    }
    return false;
}

fn weight(k: u32) -> array<u32, 10> {
    var out: array<u32, 10>;
    for (var i = 0u; i < 4u; i++) {
        out[i] = buf7[4u * k + i];
    }
    return out;
}

// Per pixel, the binomial-weighted column y - r ..= y + r (clipped), in
// `params.extra.y` limbs.
@compute @workgroup_size(64)
fn gauss_columns(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat(id, groups);
    let w = params.size.x;
    let h = params.size.y;
    if (i >= w * h) {
        return;
    }
    let x = i % w;
    let y = i / w;
    let r = params.args.x;
    let y0 = select(0u, y - r, y >= r);
    let y1 = min(y + r + 1u, h);
    var acc: array<u32, 10>;
    for (var row = y0; row < y1; row++) {
        mp_mac_word(&acc, weight(row + r - y), params.extra.x, src_byte(row * w + x));
    }
    let cl = params.extra.y;
    for (var l = 0u; l < cl; l++) {
        buf6[i * cl + l] = acc[l];
    }
}

// The binomial window: on when sum + count / 2 < (value + offset + 1) *
// count, count the product of the clipped row and column weight sums.
@compute @workgroup_size(64)
fn gauss_rows(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let w = params.size.x;
    let h = params.size.y;
    let first = word * 4u;
    if (first >= w * h) {
        return;
    }
    let r = params.args.x;
    let wl = params.extra.x;
    let cl = params.extra.y;
    let rl = params.extra.z;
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
            var vertical: array<u32, 10>;
            for (var row = y0; row < y1; row++) {
                vertical = mp_add(vertical, weight(row + r - y));
            }
            var horizontal: array<u32, 10>;
            var sum: array<u32, 10>;
            for (var col = x0; col < x1; col++) {
                let wk = weight(col + r - x);
                horizontal = mp_add(horizontal, wk);
                var column: array<u32, 10>;
                for (var l = 0u; l < cl; l++) {
                    column[l] = buf6[(y * w + col) * cl + l];
                }
                mp_mac(&sum, wk, wl, column, cl);
            }
            var count: array<u32, 10>;
            mp_mac(&count, vertical, rl, horizontal, rl);
            let numerator = mp_add(sum, mp_half(count));
            let adjusted = i32(src_byte(i)) + bitcast<i32>(params.args.y);
            var on = false;
            if (adjusted >= 0) {
                var limit: array<u32, 10>;
                mp_mac_word(&limit, count, LIMBS, u32(adjusted) + 1u);
                on = mp_lt(numerator, limit);
            }
            out |= mask(on) << (k * 8u);
        }
    }
    dst[word] = out;
}

// ---------------------------------------------------------------- global levels

const TILE_WORDS: u32 = 1024u;
const CHUNK_TILES: u32 = 4u;

var<workgroup> tile: array<u32, 1024>;

// Bytes of `v` equal to `bin`.
fn count_bytes(v: u32, bin: u32) -> u32 {
    let t = v ^ (bin * 0x01010101u);
    let y = ~(((t & 0x7f7f7f7fu) + 0x7f7f7f7fu) | t | 0x7f7f7f7fu);
    return countOneBits(y);
}

// Per workgroup, the histogram of its CHUNK_TILES * TILE_WORDS words: an
// invocation per bin, counting it over tiles of the image in workgroup
// memory.
@compute @workgroup_size(256)
fn histogram_tiles(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_id) lid: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let chunk = wid.x + wid.y * groups.x;
    let bin = lid.x;
    let words = params.size.z;
    var count = 0u;
    for (var t = 0u; t < CHUNK_TILES; t++) {
        let base = (chunk * CHUNK_TILES + t) * TILE_WORDS;
        for (var j = lid.x; j < TILE_WORDS; j += 256u) {
            var v = 0u;
            if (base + j < words) {
                v = src[base + j];
            }
            tile[j] = v;
        }
        workgroupBarrier();
        var n = 0u;
        if (base < words) {
            n = min(TILE_WORDS, words - base);
        }
        for (var j = 0u; j < n; j++) {
            count += count_bytes(tile[j], bin);
        }
        workgroupBarrier();
    }
    hist[chunk * 256u + bin] = count;
}

var<workgroup> bins: array<u32, 256>;

fn otsu(total: vec2<u32>) -> u32 {
    if (u64_is_zero(total)) {
        return 0u;
    }
    var sum_total = vec2<u32>(0u, 0u);
    for (var v = 0u; v < 256u; v++) {
        sum_total = u64_add(sum_total, mul_wide(v, bins[v]));
    }
    var wb = vec2<u32>(0u, 0u);
    var sb = vec2<u32>(0u, 0u);
    var best_level = 0u;
    var best = D_ZERO;
    for (var v = 0u; v < 256u; v++) {
        wb = u64_add(wb, vec2<u32>(bins[v], 0u));
        if (u64_is_zero(wb)) {
            continue;
        }
        let wf = u64_sub(total, wb);
        if (u64_is_zero(wf)) {
            break;
        }
        sb = u64_add(sb, mul_wide(v, bins[v]));
        let mb = d_div(d_from_u64(sb), d_from_u64(wb));
        let mf = d_div(d_from_u64(u64_sub(sum_total, sb)), d_from_u64(wf));
        let delta = d_sub(mb, mf);
        let between = d_mul(d_mul(d_mul(d_from_u64(wb), d_from_u64(wf)), delta), delta);
        if (d_gt(between, best)) {
            best = between;
            best_level = v;
        }
    }
    return min(best_level + 1u, 255u);
}

fn triangle() -> u32 {
    var lo = 256u;
    var hi = 0u;
    for (var v = 0u; v < 256u; v++) {
        if (bins[v] != 0u) {
            lo = min(lo, v);
            hi = v;
        }
    }
    if (lo == 256u) {
        return 0u;
    }
    if (lo == hi) {
        return lo;
    }
    // The last of the largest bins, as Rust's max_by_key.
    var peak = lo;
    for (var v = lo; v <= hi; v++) {
        if (bins[v] >= bins[peak]) {
            peak = v;
        }
    }
    var left = lo;
    var right = hi;
    if (peak - lo < hi - peak) {
        left = hi;
        right = lo;
    }
    let x0 = d_from_u32(left);
    let y0 = d_from_u32(bins[left]);
    let x1 = d_from_u32(right);
    let y1 = d_from_u32(bins[right]);
    let dx = d_sub(x1, x0);
    let dy = d_sub(y1, y0);
    var denom = d_sqrt(d_add(d_mul(dx, dx), d_mul(dy, dy)));
    // f64::EPSILON
    let epsilon = vec2<u32>(0u, 0x3cb00000u);
    if (d_lt(denom, epsilon)) {
        denom = epsilon;
    }
    let c = d_sub(d_mul(x1, y0), d_mul(y1, x0));
    var best = peak;
    // -1.0
    var best_distance = vec2<u32>(0u, 0xbff00000u);
    for (var x = min(left, right); x <= max(left, right); x++) {
        let y = d_from_u32(bins[x]);
        let t = d_sub(d_add(d_sub(d_mul(dy, d_from_u32(x)), d_mul(dx, y)), d_mul(x1, y0)), d_mul(y1, x0));
        let distance = d_div(d_abs(t), denom);
        if (d_gt(distance, best_distance)) {
            best_distance = distance;
            best = x;
        }
    }
    return best;
}

// The partial histograms summed (bin 0 less the padding bytes of the last
// word), then the level (one invocation).
@compute @workgroup_size(256)
fn histogram_level(@builtin(local_invocation_id) lid: vec3<u32>) {
    let chunks = params.extra.x;
    var count = 0u;
    for (var c = 0u; c < chunks; c++) {
        count += hist[c * 256u + lid.x];
    }
    if (lid.x == 0u) {
        count -= params.size.z * 4u - params.size.x * params.size.y;
    }
    bins[lid.x] = count;
    hist[chunks * 256u + lid.x] = count;
    workgroupBarrier();
    if (lid.x == 0u) {
        var total = vec2<u32>(0u, 0u);
        for (var v = 0u; v < 256u; v++) {
            total = u64_add(total, vec2<u32>(bins[v], 0u));
        }
        if (params.size.w == LEVEL_OTSU) {
            level[0] = otsu(total);
        } else {
            level[0] = triangle();
        }
    }
}

@compute @workgroup_size(64)
fn level_threshold(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    if (word >= params.size.z) {
        return;
    }
    let v = src[word];
    let l = level[0];
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        out |= mask(((v >> (k * 8u)) & 255u) >= l) << (k * 8u);
    }
    dst[word] = out;
}

// ---------------------------------------------------------------- hysteresis

// Per pixel: strong at or above the high level, weak at or above the low.
@compute @workgroup_size(64)
fn hyst_classify(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat(id, groups);
    if (i >= params.size.x * params.size.y) {
        return;
    }
    let v = src_byte(i);
    buf6[i] = select(select(0u, WEAK, v >= params.args.y), STRONG, v >= params.args.z);
}

// The mask: 255 where the state (of the buffer `params.extra.x` names) is
// strong.
@compute @workgroup_size(64)
fn hyst_emit(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat(id, groups);
    let n = params.size.x * params.size.y;
    if (word * 4u >= n) {
        return;
    }
    var out = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            var s = buf6[i];
            if (params.extra.x == 1u) {
                s = buf7[i];
            }
            out |= mask(s == STRONG) << (k * 8u);
        }
    }
    dst[word] = out;
}
