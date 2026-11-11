// `aruco.decode` on the GPU: `QuadDetectionDecoder`'s decode
// (`decode_quads_into`), one invocation per candidate quad running the
// CPU's steps for it in order: the winding, the sample mode's grid or
// payload read, the dictionary lookup (exact hit, one-bit table, correction
// index or linear scan, each with the CPU's tie and reject rules), the
// border candidates with their off-frame cells, the near-miss perspective
// re-read, the weak-decode corner retry (`refine_corners`), the
// cross-placement read and the validation gates. Concatenated after
// exact.wgsl, exact_fma.wgsl, wide.wgsl, aruco_libm.wgsl and
// aruco_plane.wgsl.
//
// Slots (binding = slot + 1): 0 the luma plane (bytes, four to a word,
// tight rows), 1 the quads (8 corner words, f32 or i32 bits, then the
// input's `refined` flag), 2 the codes (key low, key high, id, rotation |
// binary-search pick << 2; ascending keys, the CPU's lookup order), 3 out
// (OUT_WORDS per quad).

struct Params {
    // width, height, quad count, flags (FLAG_*)
    frame: vec4<u32>,
    // sample mode (MODE_*), threshold, border bits, marker size
    sampler: vec4<u32>,
    // decoder correction limit, dictionary correction limit, codes, the
    // correction index's exact limit (NO_INDEX without one)
    codes: vec4<u32>,
    // validation (or its default for border candidates): require convex,
    // min perimeter permille, min corner distance permille, min distance
    // to border
    valid: vec4<u32>,
    // error correction percent, max border error percent, min contrast,
    // exact 4x4 probe mode
    valid2: vec4<u32>,
    // weak refine: search rate, min radius, max radius, polish radius (f32)
    refine: vec4<u32>,
    // weak refine min step (f32), max side samples, 0.0 (f32), markers
    refine2: vec4<u32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> luma: array<u32>;
@group(0) @binding(2) var<storage, read> quads: array<u32>;
@group(0) @binding(3) var<storage, read> codes: array<vec4<u32>>;
@group(0) @binding(4) var<storage, read_write> out: array<u32>;
@group(0) @binding(5) var<storage, read_write> state: array<u32>;
@group(0) @binding(6) var<storage, read_write> grids: array<u32>;

fn plane() -> vec2<u32> {
    return params.frame.xy;
}

const FLAG_SUBPIXEL: u32 = 1u;
const FLAG_VALIDATE: u32 = 2u;
const FLAG_WEAK_REFINE: u32 = 4u;
const FLAG_DARK_BORDER: u32 = 8u;

const MODE_POINT: u32 = 0u;
const MODE_CROSS5: u32 = 1u;
const MODE_MEAN3X3: u32 = 2u;
const MODE_OTSU: u32 = 3u;
const MODE_BORDER_ADAPTIVE: u32 = 4u;
const MODE_BORDER_SWEEP3: u32 = 5u;
const MODE_MINMAX: u32 = 6u;
const MODE_SWEEP5: u32 = 7u;
const MODE_SWEEP7: u32 = 8u;
const MODE_BEST: u32 = 9u;
const MODE_BEST_PERSPECTIVE: u32 = 10u;

const NO_INDEX: u32 = 0xffffffffu;

// Out words per quad: decoded flag, id, Hamming distance, the reported
// quad's 4 corners (i32), the sampling corners (f32), the refined flag,
// then the report counters (COUNT_*).
const OUT_WORDS: u32 = 32u;
const OUT_COUNTERS: u32 = 20u;
const COUNT_OUT_OF_BOUNDS: u32 = 0u;
const COUNT_REJECTED: u32 = 1u;
const COUNT_CORRECTION: u32 = 2u;
const COUNT_EMPTY: u32 = 3u;
const COUNT_BORDER: u32 = 4u;
const COUNT_VALIDATION: u32 = 5u;
const COUNT_WEAK: u32 = 6u;
const COUNT_WEAK_IMPROVED: u32 = 7u;
const COUNT_DECODED: u32 = 8u;
const COUNTERS: u32 = 9u;

fn flat64(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

fn sample_mode() -> u32 {
    return params.sampler.x;
}

fn marker_size() -> u32 {
    return params.sampler.w;
}

fn border_bits() -> u32 {
    return params.sampler.z;
}

fn byte_count() -> u32 {
    return (marker_size() * marker_size() + 7u) / 8u;
}

fn has_flag(flag: u32) -> bool {
    return (params.frame.w & flag) != 0u;
}

// ---------------------------------------------------------------- u64 keys

fn popcount64(a: vec2<u32>) -> u32 {
    return countOneBits(a.x) + countOneBits(a.y);
}

fn bit64(bit: u32) -> vec2<u32> {
    if (bit < 32u) {
        return vec2<u32>(1u << bit, 0u);
    }
    return vec2<u32>(0u, 1u << (bit - 32u));
}

// `key_bit_for_index`: payload cell `index` in the codes' key layout.
fn key_bit(index: u32) -> vec2<u32> {
    let bc = byte_count();
    let byte_index = index / 8u;
    if (byte_index >= bc) {
        return vec2<u32>(0u, 0u);
    }
    return bit64((bc - 1u - byte_index) * 8u + 7u - (index & 7u));
}

fn key_lt(a: vec2<u32>, b: vec2<u32>) -> bool {
    return a.y < b.y || (a.y == b.y && a.x < b.x);
}

fn code_key(i: u32) -> vec2<u32> {
    return codes[i].xy;
}

// ---------------------------------------------------------------- lookup

// A decode: `status` DEC_*; for a hit `id`, `rotation`, `distance` and the
// code's `key`, for a correction reject `distance` is the best distance and
// `limit` the decoder's.
struct Dec {
    status: u32,
    id: u32,
    rotation: u32,
    distance: u32,
    limit: u32,
    key: vec2<u32>,
}

const DEC_OK: u32 = 0u;
const DEC_TOO_MANY: u32 = 1u;
const DEC_EMPTY: u32 = 2u;
const DEC_BORDER_NOT_DARK: u32 = 3u;

fn dec_ok(i: u32, distance: u32) -> Dec {
    let c = codes[i];
    return Dec(DEC_OK, c.z, c.w & 3u, distance, 0u, c.xy);
}

fn dec_reject(best: u32, limit: u32) -> Dec {
    return Dec(DEC_TOO_MANY, 0u, 0u, best, limit, vec2<u32>(0u, 0u));
}

fn dec_status(status: u32) -> Dec {
    return Dec(status, 0u, 0u, 0u, 0u, vec2<u32>(0u, 0u));
}

// The first code with `key` (the exact hash keeps the first inserted, in
// lookup order), or -1.
fn find_exact(key: vec2<u32>) -> i32 {
    var lo = 0u;
    var hi = params.codes.z;
    while (lo < hi) {
        let mid = (lo + hi) / 2u;
        if (key_lt(code_key(mid), key)) {
            lo = mid + 1u;
        } else {
            hi = mid;
        }
    }
    if (lo < params.codes.z && all(code_key(lo) == key)) {
        return i32(lo);
    }
    return -1i;
}

// The nearest code over every key, the first on a tie (a strict-`<` scan
// that stops at distance 0), within `limit` or a correction reject.
fn linear_nearest(key: vec2<u32>, limit: u32) -> Dec {
    var best = 255u;
    var at = 0u;
    for (var i = 0u; i < params.codes.z; i++) {
        let d = popcount64(key ^ code_key(i));
        if (d < best) {
            best = d;
            at = i;
            if (d == 0u) {
                return dec_ok(i, 0u);
            }
        }
    }
    if (best > limit) {
        return dec_reject(best, limit);
    }
    return dec_ok(at, best);
}

// `decode_packed_key_with_exact_hit`.
fn decode_with_hit(key: vec2<u32>, hit: i32) -> Dec {
    if (params.refine2.w == 0u) {
        return dec_status(DEC_EMPTY);
    }
    if (hit >= 0i) {
        return dec_ok(u32(hit), 0u);
    }
    let limit = params.codes.x;
    if (limit == 0u) {
        return dec_reject(1u, 0u);
    }
    return linear_nearest(key, limit);
}

// The one-bit table of a 4x4 code: the first bit (0 to 15) whose flip is a
// code, or -1.
fn hamming1_first(key: vec2<u32>) -> i32 {
    for (var bit = 0u; bit < 16u; bit++) {
        let hit = find_exact(key ^ vec2<u32>(1u << bit, 0u));
        if (hit >= 0i) {
            return hit;
        }
    }
    return -1i;
}

fn minimum_distance(key: vec2<u32>) -> u32 {
    var best = 0xffffffffu;
    for (var i = 0u; i < params.codes.z; i++) {
        best = min(best, popcount64(key ^ code_key(i)));
    }
    return best;
}

// `QuadDecoder::decode_packed_key`.
fn decode_key(key: vec2<u32>) -> Dec {
    let limit = params.codes.x;
    let index = params.codes.w;
    if (index != NO_INDEX && limit > 1u) {
        let hit = find_exact(key);
        if (hit >= 0i) {
            return dec_ok(u32(hit), 0u);
        }
        // The index measures the nearest code exactly up to its limit;
        // farther, only that it is beyond.
        let best = minimum_distance(key);
        if (best > index) {
            return dec_reject(index + 1u, limit);
        }
        if (best > limit) {
            return dec_reject(best, limit);
        }
        for (var i = 0u; i < params.codes.z; i++) {
            if (popcount64(key ^ code_key(i)) == best) {
                return dec_ok(i, best);
            }
        }
    }
    let hit = find_exact(key);
    if (hit < 0i && limit == 1u && marker_size() == 4u && byte_count() == 2u) {
        let near = hamming1_first(key);
        if (near >= 0i) {
            return dec_ok(u32(near), 1u);
        }
        return dec_reject(2u, 1u);
    }
    return decode_with_hit(key, hit);
}

// `QuadDecoder::decode_packed_bytes`: the binary search's pick of equal
// keys stands for the hit.
fn decode_bytes_key(key: vec2<u32>) -> Dec {
    if (params.refine2.w == 0u) {
        return dec_status(DEC_EMPTY);
    }
    let first = find_exact(key);
    var hit = -1i;
    if (first >= 0i) {
        hit = i32(codes[u32(first)].w >> 2u);
    }
    return decode_with_hit(key, hit);
}

fn exact_hit16(key: u32) -> Dec {
    let hit = find_exact(vec2<u32>(key, 0u));
    if (hit >= 0i) {
        return dec_ok(u32(hit), 0u);
    }
    return dec_status(DEC_TOO_MANY);
}

// ---------------------------------------------------------------- cell grids

// A grid of up to 9 x 9 cells, row-major, one byte value a word.
alias Grid = array<u32, 81>;

fn cell_u(g: u32, n: u32) -> f32 {
    return exact_div(f32(g) + 0.5f, f32(n));
}

fn quad_point(c: array<vec2<f32>, 4>, u: f32, v: f32) -> vec2<f32> {
    let top = vec2<f32>(lerp(c[0].x, c[1].x, u), lerp(c[0].y, c[1].y, u));
    let bottom = vec2<f32>(lerp(c[3].x, c[2].x, u), lerp(c[3].y, c[2].y, u));
    return vec2<f32>(lerp(top.x, bottom.x, v), lerp(top.y, bottom.y, v));
}

// `projective_weights`: the corner weights w1, w2, w3 (xyz), or none
// (w = 0).
fn projective_weights(c: array<vec2<f32>, 4>) -> vec4<f32> {
    let none = vec4<f32>(0.0f, 0.0f, 0.0f, 0.0f);
    let ax = exact_keep(c[1].x - c[2].x);
    let ay = exact_keep(c[1].y - c[2].y);
    let bx = exact_keep(c[3].x - c[2].x);
    let by = exact_keep(c[3].y - c[2].y);
    let cx = exact_keep(c[0].x - c[2].x);
    let cy = exact_keep(c[0].y - c[2].y);
    let det = exact_fma(ax, by, rs_neg(exact_mul(bx, ay)));
    if (rs_is_nan(det) || rs_abs(det) <= 1.0e-6f) {
        return none;
    }
    let w1 = exact_div(exact_fma(cx, by, rs_neg(exact_mul(bx, cy))), det);
    let w3 = exact_div(exact_fma(ax, cy, rs_neg(exact_mul(cx, ay))), det);
    let w2 = exact_keep(exact_keep(w1 + w3) - 1.0f);
    if (!(w1 > 0.0f && w2 > 0.0f && w3 > 0.0f)) {
        return none;
    }
    let sum = exact_keep(exact_keep(exact_keep(1.0f + w1) + w2) + w3);
    let px = exact_keep(exact_keep(exact_keep(c[0].x + exact_mul(w1, c[1].x)) + exact_mul(w2, c[2].x)) + exact_mul(w3, c[3].x));
    let py = exact_keep(exact_keep(exact_keep(c[0].y + exact_mul(w1, c[1].y)) + exact_mul(w2, c[2].y)) + exact_mul(w3, c[3].y));
    let mx = exact_mul(0.25f, exact_keep(exact_keep(exact_keep(c[0].x + c[1].x) + c[2].x) + c[3].x));
    let my = exact_mul(0.25f, exact_keep(exact_keep(exact_keep(c[0].y + c[1].y) + c[2].y) + c[3].y));
    let dx = exact_keep(exact_div(px, sum) - mx);
    let dy = exact_keep(exact_div(py, sum) - my);
    let d2 = exact_fma(dx, dx, exact_mul(dy, dy));
    let k = exact_div(d2, exact_fma(1.0f, 1.0f, d2));
    return vec4<f32>(exact_fma(k, exact_keep(w1 - 1.0f), 1.0f), exact_fma(k, exact_keep(w2 - 1.0f), 1.0f), exact_fma(k, exact_keep(w3 - 1.0f), 1.0f), 1.0f);
}

// Centre of cell (gx, gy) of the `n`-cell grid on `c`: bilinear, or with
// the corner weights `w` (w.w = 1) the perspective placement.
fn cell_centre(c: array<vec2<f32>, 4>, n: u32, w: vec4<f32>, gx: u32, gy: u32) -> vec2<f32> {
    let u = cell_u(gx, n);
    let v = cell_u(gy, n);
    if (w.w == 0.0f) {
        return quad_point(c, u, v);
    }
    let iu = exact_keep(1.0f - u);
    let iv = exact_keep(1.0f - v);
    let k00 = exact_mul(iu, iv);
    let k10 = exact_mul(exact_mul(u, iv), w.x);
    let k11 = exact_mul(exact_mul(u, v), w.y);
    let k01 = exact_mul(exact_mul(iu, v), w.z);
    let inv = exact_div(1.0f, exact_keep(exact_keep(exact_keep(k00 + k10) + k11) + k01));
    let x = exact_keep(exact_keep(exact_keep(exact_mul(k00, c[0].x) + exact_mul(k10, c[1].x)) + exact_mul(k11, c[2].x)) + exact_mul(k01, c[3].x));
    let y = exact_keep(exact_keep(exact_keep(exact_mul(k00, c[0].y) + exact_mul(k10, c[1].y)) + exact_mul(k11, c[2].y)) + exact_mul(k01, c[3].y));
    return vec2<f32>(exact_mul(x, inv), exact_mul(y, inv));
}

fn placement_weights(c: array<vec2<f32>, 4>, perspective: bool) -> vec4<f32> {
    if (perspective) {
        return projective_weights(c);
    }
    return vec4<f32>(0.0f, 0.0f, 0.0f, 0.0f);
}

// `sample_full_grid_mean3x3_at` (`points` false) or
// `sample_full_grid_point_at` (true) into `grid`.
fn sample_grid(c: array<vec2<f32>, 4>, n: u32, perspective: bool, points: bool, grid: ptr<function, Grid>) {
    let w = placement_weights(c, perspective);
    for (var gy = 0u; gy < n; gy++) {
        for (var gx = 0u; gx < n; gx++) {
            let p = cell_centre(c, n, w, gx, gy);
            if (points) {
                (*grid)[gy * n + gx] = point_cell(p.x, p.y);
            } else {
                (*grid)[gy * n + gx] = mean3x3(rs_i32(rs_round(p.x)), rs_i32(rs_round(p.y)));
            }
        }
    }
}

// `off_frame_cells`: the cells whose rounded centre is off the frame, as
// a bit mask (x) and their count (y).
struct OffCells {
    mask: array<u32, 3>,
    count: u32,
}

fn off_frame_cells(c: array<vec2<f32>, 4>, n: u32, perspective: bool) -> OffCells {
    var cells: OffCells;
    cells.count = 0u;
    cells.mask = array<u32, 3>(0u, 0u, 0u);
    let w = placement_weights(c, perspective);
    let fw = f32(plane().x);
    let fh = f32(plane().y);
    for (var gy = 0u; gy < n; gy++) {
        for (var gx = 0u; gx < n; gx++) {
            let p = cell_centre(c, n, w, gx, gy);
            let sx = rs_round(p.x);
            let sy = rs_round(p.y);
            if (!(sx >= 0.0f && sy >= 0.0f && sx < fw && sy < fh)) {
                let i = gy * n + gx;
                cells.mask[i / 32u] |= 1u << (i % 32u);
                cells.count += 1u;
            }
        }
    }
    return cells;
}

fn is_off(cells: OffCells, i: u32) -> bool {
    return (cells.mask[i / 32u] & (1u << (i % 32u))) != 0u;
}

fn off_frame_usable(off: u32, count: u32) -> bool {
    return off * 100u <= 25u * count;
}

// `cell_pitch`: the shortest side over the cell count.
fn cell_pitch(c: array<vec2<f32>, 4>, n: u32) -> f32 {
    var shortest = 3.40282347e38f;
    for (var k = 0u; k < 4u; k++) {
        shortest = rs_min(shortest, distance(c[k], c[(k + 1u) % 4u]));
    }
    return exact_div(shortest, f32(max(n, 1u)));
}

fn is_border_cell(gx: u32, gy: u32, n: u32, bb: u32) -> bool {
    let edge = select(0u, n - bb, n >= bb);
    return gx < bb || gy < bb || gx >= edge || gy >= edge;
}

// `otsu_dark_level` of `count` values: the largest dark level, or -1.
fn otsu_dark_level(values: ptr<function, Grid>, count: u32) -> i32 {
    var sorted: Grid;
    for (var i = 0u; i < count; i++) {
        let v = (*values)[i];
        var j = i;
        while (j > 0u && sorted[j - 1u] > v) {
            sorted[j] = sorted[j - 1u];
            j -= 1u;
        }
        sorted[j] = v;
    }
    var sum_all = 0u;
    for (var i = 0u; i < count; i++) {
        sum_all += sorted[i];
    }
    let total = f32(count);
    var sum_dark = 0u;
    var best = -1i;
    var best_between = 0.0f;
    for (var split = 1u; split < count; split++) {
        sum_dark += sorted[split - 1u];
        if (sorted[split] == sorted[split - 1u]) {
            continue;
        }
        let weight_dark = f32(split);
        let weight_bright = exact_keep(total - weight_dark);
        let mean_dark = exact_div(f32(sum_dark), weight_dark);
        let mean_bright = exact_div(f32(sum_all - sum_dark), weight_bright);
        let diff = exact_keep(mean_dark - mean_bright);
        let between = exact_mul(exact_mul(exact_mul(weight_dark, weight_bright), diff), diff);
        if (between > best_between) {
            best_between = between;
            best = i32(sorted[split - 1u]);
        }
    }
    return best;
}

// `payload_key_above`: the payload cells brighter than `dark`.
fn payload_key_above(grid: ptr<function, Grid>, n: u32, dark: i32) -> vec2<u32> {
    let ms = marker_size();
    let bb = border_bits();
    var key = vec2<u32>(0u, 0u);
    for (var y = 0u; y < ms; y++) {
        for (var x = 0u; x < ms; x++) {
            if (i32((*grid)[(y + bb) * n + bb + x]) > dark) {
                key |= key_bit(y * ms + x);
            }
        }
    }
    return key;
}

// The border ring's share above `dark`: (bright, cells).
fn border_bright(grid: ptr<function, Grid>, n: u32, dark: u32) -> vec2<u32> {
    var cells = 0u;
    var bright = 0u;
    for (var gy = 0u; gy < n; gy++) {
        for (var gx = 0u; gx < n; gx++) {
            if (is_border_cell(gx, gy, n, border_bits())) {
                cells += 1u;
                bright += select(0u, 1u, (*grid)[gy * n + gx] > dark);
            }
        }
    }
    return vec2<u32>(bright, cells);
}

// `otsu_level_decode_timed` with the grid's Otsu level `otsu` (-1 none).
fn otsu_level_decode(grid: ptr<function, Grid>, n: u32, otsu: i32, dark_border: bool) -> Dec {
    if (dark_border && otsu >= 0i) {
        let b = border_bright(grid, n, u32(otsu));
        let percent = select(0u, b.x * 100u / max(b.y, 1u), b.y != 0u);
        if (percent > 50u) {
            return dec_status(DEC_BORDER_NOT_DARK);
        }
    }
    var dark = i32(params.sampler.y) - 1i;
    if (otsu >= 0i) {
        dark = otsu;
    }
    return decode_key(payload_key_above(grid, n, dark));
}

fn otsu_grid_decode(grid: ptr<function, Grid>, n: u32, dark_border: bool) -> Dec {
    return otsu_level_decode(grid, n, otsu_dark_level(grid, n * n), dark_border);
}

// `border_mostly_dark`.
fn border_mostly_dark(otsu: i32, grid: ptr<function, Grid>, n: u32) -> bool {
    if (otsu < 0i) {
        return false;
    }
    let b = border_bright(grid, n, u32(otsu));
    return b.x * 100u <= 50u * b.y;
}

// ---------------------------------------------------------------- payload modes

// `BitGridSampler::sample_cell` at the rounded point of the mode.
fn sample_cell(sx: i32, sy: i32) -> u32 {
    let mode = sample_mode();
    if (mode == MODE_POINT) {
        return plane_clamped(sx, sy);
    }
    if (mode == MODE_CROSS5) {
        let sum = plane_clamped(sx, sy) + plane_clamped_near(sx, sy, -1i, 0i) + plane_clamped_near(sx, sy, 1i, 0i) + plane_clamped_near(sx, sy, 0i, -1i) + plane_clamped_near(sx, sy, 0i, 1i);
        return (sum + 2u) / 5u;
    }
    return mean3x3(sx, sy);
}

fn sample_cell_at(p: vec2<f32>) -> u32 {
    return sample_cell(rs_i32(rs_round(p.x)), rs_i32(rs_round(p.y)));
}

// The payload values (row-major) into `values`.
var<private> payload: array<u32, 49>;

// `PerspectiveQuadMap::from_quad`: a11 a12 a13 a21 a22 a23 a31 a32, `ok`
// false without a map.
struct QuadMap {
    a: array<f32, 8>,
    ok: bool,
}

fn quad_map(c: array<vec2<f32>, 4>) -> QuadMap {
    var m: QuadMap;
    m.ok = true;
    let p00 = c[0];
    let p10 = c[1];
    let p11 = c[2];
    let p01 = c[3];
    let dx3 = exact_keep(exact_keep(exact_keep(p00.x - p10.x) + p11.x) - p01.x);
    let dy3 = exact_keep(exact_keep(exact_keep(p00.y - p10.y) + p11.y) - p01.y);
    if (rs_abs(dx3) <= 1.1920929e-7f && rs_abs(dy3) <= 1.1920929e-7f) {
        m.a = array<f32, 8>(exact_keep(p10.x - p00.x), exact_keep(p01.x - p00.x), p00.x, exact_keep(p10.y - p00.y), exact_keep(p01.y - p00.y), p00.y, 0.0f, 0.0f);
        return m;
    }
    let dx1 = exact_keep(p10.x - p11.x);
    let dx2 = exact_keep(p01.x - p11.x);
    let dy1 = exact_keep(p10.y - p11.y);
    let dy2 = exact_keep(p01.y - p11.y);
    let denom = exact_fma(dx1, dy2, rs_neg(exact_mul(dx2, dy1)));
    if (rs_abs(denom) <= 1.0e-6f) {
        m.ok = false;
        return m;
    }
    let a31 = exact_div(exact_fma(dx3, dy2, rs_neg(exact_mul(dx2, dy3))), denom);
    let a32 = exact_div(exact_fma(dx1, dy3, rs_neg(exact_mul(dx3, dy1))), denom);
    m.a = array<f32, 8>(
        exact_keep(exact_keep(p10.x - p00.x) + exact_mul(a31, p10.x)),
        exact_keep(exact_keep(p01.x - p00.x) + exact_mul(a32, p01.x)),
        p00.x,
        exact_keep(exact_keep(p10.y - p00.y) + exact_mul(a31, p10.y)),
        exact_keep(exact_keep(p01.y - p00.y) + exact_mul(a32, p01.y)),
        p00.y,
        a31,
        a32,
    );
    return m;
}

fn quad_map_point(m: QuadMap, u: f32, v: f32) -> vec2<f32> {
    let denom = exact_fma(m.a[6], u, exact_fma(m.a[7], v, 1.0f));
    let inv = exact_div(1.0f, denom);
    let x = exact_fma(m.a[0], u, exact_fma(m.a[1], v, m.a[2]));
    let y = exact_fma(m.a[3], u, exact_fma(m.a[4], v, m.a[5]));
    return vec2<f32>(exact_mul(x, inv), exact_mul(y, inv));
}

// The payload values of the adaptive modes (a tight plane: the contiguous
// samplers), bilinear or, for MODE_BEST_PERSPECTIVE with a map, by the
// quad's projection; returns the count.
fn sample_payload(c: array<vec2<f32>, 4>, n: u32) -> u32 {
    let ms = marker_size();
    let bb = border_bits();
    var m: QuadMap;
    m.ok = false;
    if (sample_mode() == MODE_BEST_PERSPECTIVE) {
        m = quad_map(c);
    }
    var count = 0u;
    for (var y = 0u; y < ms; y++) {
        let v = cell_u(y + bb, n);
        for (var x = 0u; x < ms; x++) {
            let u = cell_u(x + bb, n);
            var p: vec2<f32>;
            if (m.ok) {
                p = quad_map_point(m, u, v);
            } else {
                p = quad_point(c, u, v);
            }
            payload[count] = mean3x3(rs_i32(rs_round(p.x)), rs_i32(rs_round(p.y)));
            count += 1u;
        }
    }
    return count;
}

// `sample_payload_and_border_threshold`: the payload values into `payload`
// and the border-mean / bright-quarter midpoint; (count, threshold).
fn sample_payload_border_threshold(c: array<vec2<f32>, 4>, n: u32) -> vec2<u32> {
    let bb = border_bits();
    var count = 0u;
    var border_sum = 0u;
    var border_count = 0u;
    for (var gy = 0u; gy < n; gy++) {
        let v = cell_u(gy, n);
        for (var gx = 0u; gx < n; gx++) {
            let value = sample_cell_at(quad_point(c, cell_u(gx, n), v));
            if (is_border_cell(gx, gy, n, bb)) {
                border_sum += value;
                border_count += 1u;
            } else {
                payload[count] = value;
                count += 1u;
            }
        }
    }
    var dark = params.sampler.y;
    if (border_count != 0u) {
        dark = border_sum / border_count;
    }
    var sorted: array<u32, 49>;
    for (var i = 0u; i < count; i++) {
        let v = payload[i];
        var j = i;
        while (j > 0u && sorted[j - 1u] > v) {
            sorted[j] = sorted[j - 1u];
            j -= 1u;
        }
        sorted[j] = v;
    }
    let start = count * 3u / 4u;
    var bright = params.sampler.y;
    if (start < count) {
        var sum = 0u;
        for (var i = start; i < count; i++) {
            sum += sorted[i];
        }
        bright = sum / (count - start);
    }
    return vec2<u32>(count, min((dark + bright) / 2u, 255u));
}

// The key of the payload values at or above `threshold`.
fn threshold_key(count: u32, threshold: u32) -> vec2<u32> {
    var key = vec2<u32>(0u, 0u);
    for (var i = 0u; i < count; i++) {
        if (payload[i] >= threshold) {
            key |= key_bit(i);
        }
    }
    return key;
}

// The running best of a threshold sweep: the success with the fewest
// corrections (the first on a tie), else the reject with the smallest
// best distance (or the last other reject).
struct Sweep {
    success: Dec,
    has_success: bool,
    reject: Dec,
}

fn sweep_start() -> Sweep {
    var s: Sweep;
    s.has_success = false;
    s.reject = dec_reject(255u, params.codes.x);
    return s;
}

// Folds `d` into `s`; true when `d` is exact (the sweep stops there).
fn sweep_take(s: ptr<function, Sweep>, d: Dec) -> bool {
    if (d.status == DEC_OK) {
        if (d.distance == 0u) {
            (*s).success = d;
            (*s).has_success = true;
            return true;
        }
        if (!(*s).has_success || d.distance < (*s).success.distance) {
            (*s).success = d;
            (*s).has_success = true;
        }
    } else if (d.status == DEC_TOO_MANY) {
        if ((*s).reject.status == DEC_TOO_MANY && d.distance < (*s).reject.distance) {
            (*s).reject = d;
        }
    } else {
        (*s).reject = d;
    }
    return false;
}

fn sweep_end(s: Sweep) -> Dec {
    if (s.has_success) {
        return s.success;
    }
    return s.reject;
}

// `fixed_threshold_decode` over `thresholds` (the first `k`).
fn fixed_threshold_decode(count: u32, thresholds: array<u32, 7>, k: u32) -> Dec {
    var s = sweep_start();
    for (var i = 0u; i < k; i++) {
        if (sweep_take(&s, decode_key(threshold_key(count, thresholds[i])))) {
            return s.success;
        }
    }
    return sweep_end(s);
}

// The distinct payload values ascending, into `distinct`; returns how
// many.
var<private> distinct: array<u32, 49>;

fn distinct_values(count: u32) -> u32 {
    var k = 0u;
    for (var i = 0u; i < count; i++) {
        let v = payload[i];
        var j = 0u;
        while (j < k && distinct[j] < v) {
            j += 1u;
        }
        if (j < k && distinct[j] == v) {
            continue;
        }
        var m = k;
        while (m > j) {
            distinct[m] = distinct[m - 1u];
            m -= 1u;
        }
        distinct[j] = v;
        k += 1u;
    }
    return k;
}

fn min_max_threshold(count: u32) -> u32 {
    var lo = 255u;
    var hi = 0u;
    for (var i = 0u; i < count; i++) {
        lo = min(lo, payload[i]);
        hi = max(hi, payload[i]);
    }
    return (lo + hi) / 2u;
}

// `best_threshold_decode_exact16` (no correction, 4x4).
fn best_exact16(count: u32) -> Dec {
    let probe = params.valid2.w;
    if (probe == 1u || probe == 3u || probe == 5u) {
        let d = exact_hit16(threshold_key(count, 128u).x);
        if (d.status == DEC_OK) {
            return d;
        }
    }
    if (probe == 2u || probe == 3u || probe == 5u) {
        let d = exact_hit16(threshold_key(count, min_max_threshold(count)).x);
        if (d.status == DEC_OK) {
            return d;
        }
    }
    if (probe == 4u || probe == 5u) {
        for (var i = 0u; i < count; i++) {
            let d = exact_hit16(threshold_key(count, payload[i]).x);
            if (d.status == DEC_OK) {
                return d;
            }
        }
    }
    let k = distinct_values(count);
    var last = -1i;
    for (var i = 0u; i + 1u < k; i++) {
        let t = (distinct[i] + distinct[i + 1u]) / 2u;
        if (last == i32(t)) {
            continue;
        }
        let d = exact_hit16(threshold_key(count, t).x);
        if (d.status == DEC_OK) {
            return d;
        }
        last = i32(t);
    }
    let d = exact_hit16(threshold_key(count, 128u).x);
    if (d.status == DEC_OK) {
        return d;
    }
    return dec_reject(1u, 0u);
}

// `best_threshold_decode_hamming1_exact16` (one-bit correction, 4x4).
fn best_hamming1_exact16(count: u32) -> Dec {
    let k = distinct_values(count);
    var last = -1i;
    var first = -1i;
    for (var i = 0u; i + 1u < k; i++) {
        let t = (distinct[i] + distinct[i + 1u]) / 2u;
        if (last == i32(t)) {
            continue;
        }
        let key = threshold_key(count, t);
        let d = exact_hit16(key.x);
        if (d.status == DEC_OK) {
            return d;
        }
        if (first < 0i) {
            first = hamming1_first(key);
        }
        last = i32(t);
    }
    let key = threshold_key(count, 128u);
    let d = exact_hit16(key.x);
    if (d.status == DEC_OK) {
        return d;
    }
    if (first < 0i) {
        first = hamming1_first(key);
    }
    if (first >= 0i) {
        return dec_ok(u32(first), 1u);
    }
    return dec_reject(2u, 1u);
}

// `best_threshold_decode`.
fn best_threshold_decode(count: u32) -> Dec {
    if (count == 0u) {
        return decode_bytes_key(vec2<u32>(0u, 0u));
    }
    if (marker_size() == 4u && count == 16u) {
        if (params.codes.x == 0u) {
            return best_exact16(count);
        }
        if (params.codes.x == 1u) {
            return best_hamming1_exact16(count);
        }
    }
    var s = sweep_start();
    let k = distinct_values(count);
    var last = -1i;
    for (var i = 0u; i + 1u < k; i++) {
        let t = (distinct[i] + distinct[i + 1u]) / 2u;
        if (last == i32(t)) {
            continue;
        }
        if (sweep_take(&s, decode_key(threshold_key(count, t)))) {
            return s.success;
        }
        last = i32(t);
    }
    if (sweep_take(&s, decode_key(threshold_key(count, 128u)))) {
        return s.success;
    }
    return sweep_end(s);
}

// The decode of the payload modes (every mode but MODE_OTSU) on the quad
// `quad` (integer corners as f32).
fn payload_decode(quad: array<vec2<f32>, 4>, n: u32) -> Dec {
    let mode = sample_mode();
    if (mode == MODE_BORDER_SWEEP3) {
        let r = sample_payload_border_threshold(quad, n);
        let t = r.y;
        return fixed_threshold_decode(r.x, array<u32, 7>(select(0u, t - 16u, t >= 16u), t, min(t + 16u, 255u), 0u, 0u, 0u, 0u), 3u);
    }
    if (mode == MODE_BORDER_ADAPTIVE) {
        let r = sample_payload_border_threshold(quad, n);
        return decode_bytes_key(threshold_key(r.x, r.y));
    }
    if (mode == MODE_POINT || mode == MODE_CROSS5 || mode == MODE_MEAN3X3) {
        let ms = marker_size();
        let bb = border_bits();
        var key = vec2<u32>(0u, 0u);
        for (var y = 0u; y < ms; y++) {
            let v = cell_u(y + bb, n);
            for (var x = 0u; x < ms; x++) {
                if (sample_cell_at(quad_point(quad, cell_u(x + bb, n), v)) >= params.sampler.y) {
                    key |= key_bit(y * ms + x);
                }
            }
        }
        return decode_bytes_key(key);
    }
    let count = sample_payload(quad, n);
    if (mode == MODE_MINMAX) {
        if (count == 0u) {
            return decode_bytes_key(vec2<u32>(0u, 0u));
        }
        return decode_key(threshold_key(count, min_max_threshold(count)));
    }
    if (mode == MODE_SWEEP5) {
        return fixed_threshold_decode(count, array<u32, 7>(96u, 112u, 128u, 144u, 160u, 0u, 0u), 5u);
    }
    if (mode == MODE_SWEEP7) {
        return fixed_threshold_decode(count, array<u32, 7>(80u, 96u, 112u, 128u, 144u, 160u, 176u), 7u);
    }
    return best_threshold_decode(count);
}

// ---------------------------------------------------------------- border candidates

fn allowed_bits() -> u32 {
    return params.codes.y * params.valid2.x / 100u;
}

// `is_border_quad` of the integer corners `q`.
fn is_border_quad(q: array<vec2<i32>, 4>) -> bool {
    let margin = i32(params.valid.w);
    let max_x = i32(plane().x) - 1i - margin;
    let max_y = i32(plane().y) - 1i - margin;
    var near_edge = false;
    for (var k = 0u; k < 4u; k++) {
        near_edge = near_edge || q[k].x < margin || q[k].y < margin || q[k].x > max_x || q[k].y > max_y;
    }
    return near_edge;
}

// `decode_masked_border` of `grid` with the off-frame cells `off`.
fn decode_masked_border(grid: ptr<function, Grid>, off: OffCells, n: u32, allowed: u32) -> Dec {
    let reject = dec_reject(255u, allowed);
    if (params.codes.z == 0u) {
        return dec_status(DEC_EMPTY);
    }
    let count = n * n;
    if (!off_frame_usable(off.count, count)) {
        return reject;
    }
    var known: Grid;
    var known_count = 0u;
    for (var i = 0u; i < count; i++) {
        if (!is_off(off, i)) {
            known[known_count] = (*grid)[i];
            known_count += 1u;
        }
    }
    let level_i = otsu_dark_level(&known, known_count);
    if (level_i < 0i) {
        return reject;
    }
    let level = u32(level_i);
    let bb = border_bits();
    var ring_cells = 0u;
    var ring_bright = 0u;
    var bright_sum = 0u;
    var bright_count = 0u;
    var dark_sum = 0u;
    var dark_count = 0u;
    for (var gy = 0u; gy < n; gy++) {
        for (var gx = 0u; gx < n; gx++) {
            let cell = gy * n + gx;
            if (is_off(off, cell)) {
                continue;
            }
            let value = (*grid)[cell];
            if (value > level) {
                bright_sum += value;
                bright_count += 1u;
            } else {
                dark_sum += value;
                dark_count += 1u;
            }
            if (is_border_cell(gx, gy, n, bb)) {
                ring_cells += 1u;
                ring_bright += select(0u, 1u, value > level);
            }
        }
    }
    if (ring_cells == 0u || ring_bright * 100u > params.valid2.y * ring_cells || bright_count == 0u || dark_count == 0u || bright_sum * dark_count < dark_sum * bright_count + params.valid2.z * bright_count * dark_count) {
        return reject;
    }
    let ms = marker_size();
    var bits_read = vec2<u32>(0u, 0u);
    var known_bits = vec2<u32>(0u, 0u);
    for (var gy = bb; gy < bb + ms; gy++) {
        for (var gx = bb; gx < bb + ms; gx++) {
            let cell = gy * n + gx;
            if (is_off(off, cell)) {
                continue;
            }
            let bit = key_bit((gy - bb) * ms + (gx - bb));
            known_bits |= bit;
            if ((*grid)[cell] > level) {
                bits_read |= bit;
            }
        }
    }
    if (popcount64(known_bits) * 100u < 75u * ms * ms) {
        return reject;
    }
    if (off.count == 0u) {
        let d = decode_key(bits_read);
        if (d.status == DEC_OK && d.distance <= allowed) {
            return d;
        }
        return reject;
    }
    // The unique nearest code over the known bits.
    var best = 0xffffffffu;
    for (var i = 0u; i < params.codes.z; i++) {
        best = min(best, popcount64((code_key(i) ^ bits_read) & known_bits));
    }
    if (best > allowed) {
        return reject;
    }
    var at = 0u;
    var hits = 0u;
    for (var i = params.codes.z; i > 0u; i--) {
        if (popcount64((code_key(i - 1u) ^ bits_read) & known_bits) == best) {
            hits += 1u;
            at = i - 1u;
        }
    }
    if (hits != 1u) {
        return reject;
    }
    return dec_ok(at, best);
}

// ---------------------------------------------------------------- validation

// `check_geometry` of the integer corners (|coordinate| < 2^14, so the
// products fit an i32); the perimeter in soft f64.
fn check_geometry(q: array<vec2<i32>, 4>) -> bool {
    if (params.valid.x != 0u) {
        var turn = 0i;
        for (var i = 0u; i < 4u; i++) {
            let a = q[i];
            let b = q[(i + 1u) % 4u];
            let c = q[(i + 2u) % 4u];
            let z = (b.x - a.x) * (c.y - b.y) - (b.y - a.y) * (c.x - b.x);
            if (z == 0i || (turn != 0i && sign(z) != turn)) {
                return false;
            }
            turn = sign(z);
        }
    }
    var perimeter = D_ZERO;
    var min_side = 0xffffffffu;
    for (var i = 0u; i < 4u; i++) {
        let a = q[i];
        let b = q[(i + 1u) % 4u];
        let dx = b.x - a.x;
        let dy = b.y - a.y;
        let side = u32(dx * dx) + u32(dy * dy);
        min_side = min(min_side, side);
        perimeter = d_add(perimeter, d_sqrt(d_from_u32(side)));
    }
    let longest = d_from_u32(max(plane().x, plane().y));
    if (d_lt(d_mul(perimeter, d_from_u32(1000u)), d_mul(d_from_u32(params.valid.y), longest))) {
        return false;
    }
    let min_distance = d_div(d_mul(perimeter, d_from_u32(params.valid.z)), d_from_u32(1000u));
    return !d_lt(d_from_u32(min_side), d_mul(min_distance, min_distance));
}

// `check_grid`: the photometric gates of a sampled grid against the code
// `expected`; the off-frame cells `off` (with `masked`) take no part.
fn check_grid(grid: ptr<function, Grid>, n: u32, expected: vec2<u32>, allowed: u32, off: OffCells, masked: bool) -> bool {
    let bb = border_bits();
    let ms = marker_size();
    var bright_sum = 0u;
    var bright_count = 0u;
    var dark_sum = 0u;
    var dark_count = 0u;
    for (var gy = 0u; gy < n; gy++) {
        for (var gx = 0u; gx < n; gx++) {
            if (masked && is_off(off, gy * n + gx)) {
                continue;
            }
            let value = (*grid)[gy * n + gx];
            if (expects_bright(gx, gy, n, bb, ms, expected)) {
                bright_sum += value;
                bright_count += 1u;
            } else {
                dark_sum += value;
                dark_count += 1u;
            }
        }
    }
    if (bright_count == 0u || dark_count == 0u) {
        return false;
    }
    let bright_scaled = bright_sum * dark_count;
    let dark_scaled = dark_sum * bright_count;
    if (bright_scaled < dark_scaled + params.valid2.z * bright_count * dark_count) {
        return false;
    }
    let midpoint2 = bright_scaled + dark_scaled;
    let scale2 = 2u * bright_count * dark_count;
    var border_cells = 0u;
    var border_errors = 0u;
    var payload_errors = 0u;
    for (var gy = 0u; gy < n; gy++) {
        for (var gx = 0u; gx < n; gx++) {
            if (masked && is_off(off, gy * n + gx)) {
                continue;
            }
            let reads_bright = (*grid)[gy * n + gx] * scale2 >= midpoint2;
            if (is_border_cell(gx, gy, n, bb)) {
                border_cells += 1u;
                border_errors += select(0u, 1u, reads_bright);
            } else if (reads_bright != expects_bright(gx, gy, n, bb, ms, expected)) {
                payload_errors += 1u;
            }
        }
    }
    if (border_errors * 100u > params.valid2.y * border_cells) {
        return false;
    }
    return payload_errors <= allowed;
}

fn expects_bright(gx: u32, gy: u32, n: u32, bb: u32, ms: u32, expected: vec2<u32>) -> bool {
    if (is_border_cell(gx, gy, n, bb)) {
        return false;
    }
    return any((expected & key_bit((gy - bb) * ms + (gx - bb))) != vec2<u32>(0u, 0u));
}

// `check_grid_of`.
fn check_grid_of(grid: ptr<function, Grid>, n: u32, expected: vec2<u32>, allowed: u32, border: bool, c: array<vec2<f32>, 4>, perspective: bool) -> bool {
    var off: OffCells;
    off.count = 0u;
    off.mask = array<u32, 3>(0u, 0u, 0u);
    if (border) {
        off = off_frame_cells(c, n, perspective);
        if (!off_frame_usable(off.count, n * n)) {
            return false;
        }
    }
    return check_grid(grid, n, expected, allowed, off, border);
}

// `validate_marker` of the decode `d` of the quad `q` sampled at `c`;
// `presampled` when `grid` holds that grid already.
fn validate_marker(d: Dec, q: array<vec2<i32>, 4>, c: array<vec2<f32>, 4>, perspective: bool, grid: ptr<function, Grid>, presampled: bool) -> bool {
    let border = is_border_quad(q);
    if (!check_geometry(q)) {
        return false;
    }
    let allowed = allowed_bits();
    if (d.distance > allowed) {
        return false;
    }
    let n = marker_size() + 2u * border_bits();
    if (!presampled) {
        sample_grid(c, n, perspective, false, grid);
    }
    if (check_grid_of(grid, n, d.key, allowed, border, c, perspective)) {
        return true;
    }
    if (cell_pitch(c, n) < 4.0f) {
        sample_grid(c, n, perspective, true, grid);
        return check_grid_of(grid, n, d.key, allowed, border, c, perspective);
    }
    return false;
}

// ---------------------------------------------------------------- the decode

fn refine_config() -> RefineConfig {
    return RefineConfig(bitcast<f32>(params.refine.x), bitcast<f32>(params.refine.y), bitcast<f32>(params.refine.z), bitcast<f32>(params.refine.w), bitcast<f32>(params.refine2.x), params.refine2.y);
}

fn signed_area2(c: array<vec2<f32>, 4>) -> f32 {
    var area = 0.0f;
    for (var i = 0u; i < 4u; i++) {
        let a = c[i];
        let b = c[(i + 1u) & 3u];
        area = exact_keep(area + exact_keep(exact_mul(a.x, b.y) - exact_mul(b.x, a.y)));
    }
    return area;
}

fn round_corner(p: vec2<f32>) -> vec2<i32> {
    return vec2<i32>(rs_i32(rs_round(p.x)), rs_i32(rs_round(p.y)));
}

fn round_corners(c: array<vec2<f32>, 4>) -> array<vec2<i32>, 4> {
    return array<vec2<i32>, 4>(round_corner(c[0]), round_corner(c[1]), round_corner(c[2]), round_corner(c[3]));
}

// Quad `index` of the input: its integer corners, its sampling corners and
// its `refined` flag, clockwise.
struct Input {
    q: array<vec2<i32>, 4>,
    c: array<vec2<f32>, 4>,
    refined: bool,
}

fn input_quad(index: u32) -> Input {
    var r: Input;
    let base = 9u * index;
    // Constant indices throughout: RADV (Mesa, RX 6800 XT) was seen to
    // store this struct's arrays through a loop index into each other.
    let w = array<u32, 8>(quads[base], quads[base + 1u], quads[base + 2u], quads[base + 3u], quads[base + 4u], quads[base + 5u], quads[base + 6u], quads[base + 7u]);
    if (has_flag(FLAG_SUBPIXEL)) {
        r.c = array<vec2<f32>, 4>(
            vec2<f32>(bitcast<f32>(w[0]), bitcast<f32>(w[1])),
            vec2<f32>(bitcast<f32>(w[2]), bitcast<f32>(w[3])),
            vec2<f32>(bitcast<f32>(w[4]), bitcast<f32>(w[5])),
            vec2<f32>(bitcast<f32>(w[6]), bitcast<f32>(w[7])),
        );
        r.q = round_corners(r.c);
    } else {
        r.q = array<vec2<i32>, 4>(
            vec2<i32>(bitcast<i32>(w[0]), bitcast<i32>(w[1])),
            vec2<i32>(bitcast<i32>(w[2]), bitcast<i32>(w[3])),
            vec2<i32>(bitcast<i32>(w[4]), bitcast<i32>(w[5])),
            vec2<i32>(bitcast<i32>(w[6]), bitcast<i32>(w[7])),
        );
        r.c = array<vec2<f32>, 4>(vec2<f32>(r.q[0]), vec2<f32>(r.q[1]), vec2<f32>(r.q[2]), vec2<f32>(r.q[3]));
    }
    r.refined = quads[base + 8u] != 0u;
    if (signed_area2(r.c) < 0.0f) {
        r.q = array<vec2<i32>, 4>(r.q[0], r.q[3], r.q[2], r.q[1]);
        r.c = array<vec2<f32>, 4>(r.c[0], r.c[3], r.c[2], r.c[1]);
    }
    return r;
}

var<private> counters: array<u32, 9>;

fn count(which: u32) {
    counters[which] += 1u;
}

fn count_reject(d: Dec) {
    count(COUNT_REJECTED);
    if (d.status == DEC_TOO_MANY) {
        count(COUNT_CORRECTION);
    } else if (d.status == DEC_EMPTY) {
        count(COUNT_EMPTY);
    } else if (d.status == DEC_BORDER_NOT_DARK) {
        count(COUNT_BORDER);
    }
}

// The cross-placement read's verdict.
const CROSS_KEEP: u32 = 0u;
const CROSS_REPLACE: u32 = 1u;
const CROSS_REJECT: u32 = 2u;

struct Cross {
    verdict: u32,
    dec: Dec,
}

// `cross_placement_read`; on CROSS_REPLACE the other placement's grid is in
// `grid`.
fn cross_placement_read(c: array<vec2<f32>, 4>, n: u32, perspective: bool, decoded: Dec, allowed: u32, grid: ptr<function, Grid>) -> Cross {
    var r: Cross;
    r.verdict = CROSS_KEEP;
    r.dec = decoded;
    let bits = decoded.distance;
    if (bits * 2u <= allowed || bits > min(allowed + 3u, 255u) || projective_weights(c).w == 0.0f) {
        return r;
    }
    let other = !perspective;
    var cells: Grid;
    sample_grid(c, n, other, other && cell_pitch(c, n) < 3.0f, &cells);
    let reading = otsu_grid_decode(&cells, n, true);
    if (reading.status != DEC_OK) {
        return r;
    }
    if (reading.id == decoded.id || reading.distance + 2u > decoded.distance) {
        return r;
    }
    if (reading.distance * 2u > allowed) {
        r.verdict = CROSS_REJECT;
        return r;
    }
    for (var i = 0u; i < n * n; i++) {
        (*grid)[i] = cells[i];
    }
    r.verdict = CROSS_REPLACE;
    r.dec = reading;
    return r;
}

fn write_out(q: u32, decoded: bool, d: Dec, quad: array<vec2<i32>, 4>, c: array<vec2<f32>, 4>, refined: bool) {
    let base = q * OUT_WORDS;
    out[base] = select(0u, 1u, decoded);
    out[base + 1u] = d.id;
    out[base + 2u] = d.distance;
    // Marker order: corner i of the marker is corner (i + 4 - rotation) % 4.
    let shift = (4u - (d.rotation & 3u)) & 3u;
    for (var i = 0u; i < 4u; i++) {
        let k = (shift + i) & 3u;
        out[base + 3u + 2u * i] = bitcast<u32>(quad[k].x);
        out[base + 4u + 2u * i] = bitcast<u32>(quad[k].y);
        out[base + 11u + 2u * i] = bitcast<u32>(c[k].x);
        out[base + 12u + 2u * i] = bitcast<u32>(c[k].y);
    }
    out[base + 19u] = select(0u, 1u, refined);
    for (var i = 0u; i < COUNTERS; i++) {
        out[base + OUT_COUNTERS + i] = counters[i];
    }
}

// ---------------------------------------------------------------- the stages
//
// The decode runs as a chain of small entries over every quad, the host
// dispatching them in order (`init`, then `begin`, `border`, `grid`,
// `refine`, `second`, `payload`, `cross` and `finish` once per placement,
// then `output`); each quad's state between them lives in `state`
// (ST_WORDS a quad) and its grid in `grids` (81 words a quad). One entry
// running all of it carried hundreds of live registers, spilled heavily
// on RADV (Mesa 26.2.4, RX 6800 XT) and was miscompiled there by its
// instruction scheduler; each stage here is small.

// The stage a quad waits for (PH_*).
const PH_START: u32 = 0u;
const PH_BORDER: u32 = 1u;
const PH_GRID: u32 = 2u;
const PH_PAYLOAD: u32 = 3u;
const PH_REFINE: u32 = 4u;
const PH_SECOND: u32 = 5u;
const PH_SAMPLED: u32 = 6u;
const PH_VALIDATE: u32 = 7u;
const PH_END: u32 = 8u;
const PH_WRITTEN: u32 = 9u;

// State flags (ST_FLAGS).
const SF_NEAR_MISS: u32 = 1u;
const SF_REFINED: u32 = 2u;
const SF_PRESAMPLED: u32 = 4u;
const SF_BORDER: u32 = 8u;
const SF_OFF_FRAME: u32 = 16u;
const SF_READ_PERSPECTIVE: u32 = 32u;

// State words: the stage, the placement (0 affine, 1 perspective), flags,
// the weak retry's state (0 not run, 1 failed, 2 in ST_WEAK), the
// placement's quad (i32) and sampling corners (f32), the retry's corners,
// the report counters and the placement's decode.
const ST_PHASE: u32 = 0u;
const ST_PLACEMENT: u32 = 1u;
const ST_FLAGS: u32 = 2u;
const ST_WEAK_STATE: u32 = 3u;
const ST_QUAD: u32 = 4u;
const ST_C: u32 = 12u;
const ST_WEAK: u32 = 20u;
const ST_COUNTERS: u32 = 28u;
const ST_DEC: u32 = 37u;
const ST_WORDS: u32 = 44u;
const GRID_WORDS: u32 = 81u;

fn st(q: u32, at: u32) -> u32 {
    return state[q * ST_WORDS + at];
}

fn st_set(q: u32, at: u32, v: u32) {
    state[q * ST_WORDS + at] = v;
}

fn st_flag(q: u32, flag: u32) -> bool {
    return (st(q, ST_FLAGS) & flag) != 0u;
}

fn st_set_flag(q: u32, flag: u32, on: bool) {
    let f = st(q, ST_FLAGS) & ~flag;
    st_set(q, ST_FLAGS, f | select(0u, flag, on));
}

fn st_quad(q: u32) -> array<vec2<i32>, 4> {
    let b = q * ST_WORDS + ST_QUAD;
    return array<vec2<i32>, 4>(
        vec2<i32>(bitcast<i32>(state[b]), bitcast<i32>(state[b + 1u])),
        vec2<i32>(bitcast<i32>(state[b + 2u]), bitcast<i32>(state[b + 3u])),
        vec2<i32>(bitcast<i32>(state[b + 4u]), bitcast<i32>(state[b + 5u])),
        vec2<i32>(bitcast<i32>(state[b + 6u]), bitcast<i32>(state[b + 7u])),
    );
}

fn st_set_quad(q: u32, v: array<vec2<i32>, 4>) {
    let b = q * ST_WORDS + ST_QUAD;
    state[b] = bitcast<u32>(v[0].x);
    state[b + 1u] = bitcast<u32>(v[0].y);
    state[b + 2u] = bitcast<u32>(v[1].x);
    state[b + 3u] = bitcast<u32>(v[1].y);
    state[b + 4u] = bitcast<u32>(v[2].x);
    state[b + 5u] = bitcast<u32>(v[2].y);
    state[b + 6u] = bitcast<u32>(v[3].x);
    state[b + 7u] = bitcast<u32>(v[3].y);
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

fn st_dec(q: u32) -> Dec {
    let b = q * ST_WORDS + ST_DEC;
    return Dec(state[b], state[b + 1u], state[b + 2u], state[b + 3u], state[b + 4u], vec2<u32>(state[b + 5u], state[b + 6u]));
}

fn st_set_dec(q: u32, d: Dec) {
    let b = q * ST_WORDS + ST_DEC;
    state[b] = d.status;
    state[b + 1u] = d.id;
    state[b + 2u] = d.rotation;
    state[b + 3u] = d.distance;
    state[b + 4u] = d.limit;
    state[b + 5u] = d.key.x;
    state[b + 6u] = d.key.y;
}

fn load_counters(q: u32) {
    for (var i = 0u; i < COUNTERS; i++) {
        counters[i] = st(q, ST_COUNTERS + i);
    }
}

fn store_counters(q: u32) {
    for (var i = 0u; i < COUNTERS; i++) {
        st_set(q, ST_COUNTERS + i, counters[i]);
    }
}

fn load_grid(q: u32, grid: ptr<function, Grid>) {
    for (var i = 0u; i < GRID_WORDS; i++) {
        (*grid)[i] = grids[q * GRID_WORDS + i];
    }
}

fn store_grid(q: u32, grid: ptr<function, Grid>) {
    for (var i = 0u; i < GRID_WORDS; i++) {
        grids[q * GRID_WORDS + i] = (*grid)[i];
    }
}

// The quad index of this invocation when quad `q` waits for `phase`, or
// the quad count.
fn stage_quad(id: vec3<u32>, groups: vec3<u32>, phase: u32) -> u32 {
    exact_zero = bitcast<f32>(params.refine2.z);
    let q = flat64(id, groups);
    if (q >= params.frame.z || st(q, ST_PHASE) != phase) {
        return params.frame.z;
    }
    return q;
}

// On to the next placement (the loop's `continue`).
fn next_placement(q: u32) {
    let placement = st(q, ST_PLACEMENT) + 1u;
    st_set(q, ST_PLACEMENT, placement);
    st_set(q, ST_PHASE, select(PH_END, PH_START, placement < 2u));
}

fn grid_size() -> u32 {
    return marker_size() + 2u * border_bits();
}

// Each quad's state: its frame test, the near-miss flag set, no retry run,
// the counters zero, the first placement next.
@compute @workgroup_size(64)
fn stage_init(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = bitcast<f32>(params.refine2.z);
    let q = flat64(id, groups);
    if (q >= params.frame.z) {
        return;
    }
    let input = input_quad(q);
    let lo = min(min(input.q[0], input.q[1]), min(input.q[2], input.q[3]));
    let hi = max(max(input.q[0], input.q[1]), max(input.q[2], input.q[3]));
    let off_frame = lo.x < 0i || lo.y < 0i || hi.x >= i32(plane().x) || hi.y >= i32(plane().y);
    for (var i = 0u; i < ST_WORDS; i++) {
        st_set(q, i, 0u);
    }
    st_set(q, ST_FLAGS, SF_NEAR_MISS | select(0u, SF_OFF_FRAME, off_frame));
    st_set(q, ST_PHASE, PH_START);
}

// A placement's start: the input quad again, the perspective placement's
// gate and counter reset, the out-of-bounds count and the read to run.
@compute @workgroup_size(64)
fn stage_begin(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let q = stage_quad(id, groups, PH_START);
    if (q >= params.frame.z) {
        return;
    }
    let perspective = st(q, ST_PLACEMENT) == 1u;
    let grid_mode = sample_mode() == MODE_OTSU;
    let input = input_quad(q);
    load_counters(q);
    if (perspective) {
        if (!grid_mode || !st_flag(q, SF_NEAR_MISS) || projective_weights(input.c).w == 0.0f) {
            st_set(q, ST_PHASE, PH_END);
            return;
        }
        for (var i = 0u; i < COUNTERS; i++) {
            counters[i] = 0u;
        }
    }
    if (st_flag(q, SF_OFF_FRAME)) {
        count(COUNT_OUT_OF_BOUNDS);
    }
    store_counters(q);
    st_set_quad(q, input.q);
    st_set_corners(q, ST_C, input.c);
    let border_candidate = grid_mode && is_border_quad(input.q);
    st_set_flag(q, SF_REFINED, input.refined);
    st_set_flag(q, SF_PRESAMPLED, false);
    st_set_flag(q, SF_BORDER, border_candidate);
    if (border_candidate) {
        st_set(q, ST_PHASE, PH_BORDER);
    } else if (grid_mode) {
        st_set(q, ST_PHASE, PH_GRID);
    } else {
        st_set(q, ST_PHASE, PH_PAYLOAD);
    }
}

// A border candidate's read: its off-frame cells and the masked decode.
@compute @workgroup_size(64)
fn stage_border(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let q = stage_quad(id, groups, PH_BORDER);
    if (q >= params.frame.z) {
        return;
    }
    let perspective = st(q, ST_PLACEMENT) == 1u;
    let n = grid_size();
    let c = st_corners(q, ST_C);
    let allowed = allowed_bits();
    var corner_off = false;
    let fw = f32(plane().x);
    let fh = f32(plane().y);
    for (var k = 0u; k < 4u; k++) {
        corner_off = corner_off || c[k].x < 0.0f || c[k].y < 0.0f || c[k].x >= fw || c[k].y >= fh;
    }
    var off: OffCells;
    off.count = 0u;
    off.mask = array<u32, 3>(0u, 0u, 0u);
    if (corner_off) {
        off = off_frame_cells(c, n, perspective);
    }
    var sampled: Dec;
    if (off_frame_usable(off.count, n * n)) {
        var grid: Grid;
        sample_grid(c, n, perspective, false, &grid);
        store_grid(q, &grid);
        st_set_flag(q, SF_PRESAMPLED, true);
        sampled = decode_masked_border(&grid, off, n, allowed);
    } else {
        sampled = dec_reject(255u, allowed);
    }
    st_set_dec(q, sampled);
    st_set(q, ST_PHASE, PH_SAMPLED);
}

// The Otsu grid read: the grid, its level's decode, the near-miss test
// (first placement) and whether the weak-decode retry runs.
@compute @workgroup_size(64)
fn stage_grid(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let q = stage_quad(id, groups, PH_GRID);
    if (q >= params.frame.z) {
        return;
    }
    let perspective = st(q, ST_PLACEMENT) == 1u;
    let n = grid_size();
    let c = st_corners(q, ST_C);
    let dark_border = has_flag(FLAG_DARK_BORDER);
    let retry_above = allowed_bits();
    var grid: Grid;
    sample_grid(c, n, perspective, perspective && cell_pitch(c, n) < 3.0f, &grid);
    store_grid(q, &grid);
    st_set_flag(q, SF_PRESAMPLED, true);
    let otsu = otsu_dark_level(&grid, n * n);
    let first = otsu_level_decode(&grid, n, otsu, dark_border);
    var dark = i32(params.sampler.y) - 1i;
    if (otsu >= 0i) {
        dark = otsu;
    }
    if (!perspective) {
        var near_miss = false;
        if (first.status == DEC_OK) {
            near_miss = true;
        } else if (first.status == DEC_TOO_MANY) {
            if (first.limit >= 2u) {
                near_miss = first.distance <= min(first.limit + 3u, 255u);
            } else {
                near_miss = minimum_distance(payload_key_above(&grid, n, dark)) <= first.limit + 3u;
            }
        }
        st_set_flag(q, SF_NEAR_MISS, near_miss);
    }
    var weak = false;
    if (first.status == DEC_OK) {
        weak = first.distance > retry_above;
    } else if (first.status == DEC_TOO_MANY) {
        if (first.limit >= 2u) {
            weak = first.distance <= min(first.limit + 1u, 255u);
        } else {
            weak = minimum_distance(payload_key_above(&grid, n, dark)) <= first.limit + 3u;
        }
    }
    st_set_dec(q, first);
    var phase = PH_SAMPLED;
    if (has_flag(FLAG_WEAK_REFINE) && weak && border_mostly_dark(otsu, &grid, n)) {
        load_counters(q);
        count(COUNT_WEAK);
        store_counters(q);
        let weak_state = st(q, ST_WEAK_STATE);
        if (weak_state == 0u) {
            phase = PH_REFINE;
        } else if (weak_state == 2u) {
            phase = PH_SECOND;
        }
    }
    st_set(q, ST_PHASE, phase);
}

// The weak-decode corner retry's refine, once a quad.
@compute @workgroup_size(64)
fn stage_refine(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let q = stage_quad(id, groups, PH_REFINE);
    if (q >= params.frame.z) {
        return;
    }
    let r = refine_corners(st_corners(q, ST_C), refine_config());
    st_set(q, ST_WEAK_STATE, select(1u, 2u, r.ok));
    st_set_corners(q, ST_WEAK, r.c);
    st_set(q, ST_PHASE, select(PH_SAMPLED, PH_SECOND, r.ok));
}

// The retry's reads at the refined corners, kept when they decode better.
@compute @workgroup_size(64)
fn stage_second(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let q = stage_quad(id, groups, PH_SECOND);
    if (q >= params.frame.z) {
        return;
    }
    let perspective = st(q, ST_PLACEMENT) == 1u;
    let n = grid_size();
    let dark_border = has_flag(FLAG_DARK_BORDER);
    let first = st_dec(q);
    let rc = st_corners(q, ST_WEAK);
    var retry: Grid;
    sample_grid(rc, n, perspective, false, &retry);
    var second = otsu_grid_decode(&retry, n, dark_border);
    if (second.status != DEC_OK && cell_pitch(rc, n) < 4.0f) {
        var points: Grid;
        sample_grid(rc, n, perspective, true, &points);
        let third = otsu_grid_decode(&points, n, dark_border);
        if (third.status == DEC_OK) {
            retry = points;
            second = third;
        }
    }
    var better = false;
    if (second.status == DEC_OK) {
        better = first.status != DEC_OK || second.distance < first.distance;
    }
    if (better) {
        load_counters(q);
        count(COUNT_WEAK_IMPROVED);
        store_counters(q);
        store_grid(q, &retry);
        st_set_corners(q, ST_C, rc);
        st_set_quad(q, round_corners(rc));
        st_set_flag(q, SF_REFINED, true);
        st_set_dec(q, second);
    }
    st_set(q, ST_PHASE, PH_SAMPLED);
}

// A payload mode's read (no grid).
@compute @workgroup_size(64)
fn stage_payload(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let q = stage_quad(id, groups, PH_PAYLOAD);
    if (q >= params.frame.z) {
        return;
    }
    let quad = st_quad(q);
    var qf: array<vec2<f32>, 4>;
    for (var k = 0u; k < 4u; k++) {
        qf[k] = vec2<f32>(f32(quad[k].x), f32(quad[k].y));
    }
    st_set_dec(q, payload_decode(qf, grid_size()));
    st_set(q, ST_PHASE, PH_SAMPLED);
}

// A read's reject count, or the cross-placement read of a grid decode.
@compute @workgroup_size(64)
fn stage_cross(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let q = stage_quad(id, groups, PH_SAMPLED);
    if (q >= params.frame.z) {
        return;
    }
    let perspective = st(q, ST_PLACEMENT) == 1u;
    let sampled = st_dec(q);
    load_counters(q);
    if (sampled.status != DEC_OK) {
        count_reject(sampled);
        store_counters(q);
        next_placement(q);
        return;
    }
    st_set_flag(q, SF_READ_PERSPECTIVE, perspective);
    if (sample_mode() == MODE_OTSU && !st_flag(q, SF_BORDER)) {
        var grid: Grid;
        load_grid(q, &grid);
        let read = cross_placement_read(st_corners(q, ST_C), grid_size(), perspective, sampled, allowed_bits(), &grid);
        if (read.verdict == CROSS_REJECT) {
            count(COUNT_REJECTED);
            count(COUNT_CORRECTION);
            store_counters(q);
            st_set(q, ST_PHASE, PH_END);
            return;
        }
        if (read.verdict == CROSS_REPLACE) {
            store_grid(q, &grid);
            st_set_dec(q, read.dec);
            st_set_flag(q, SF_READ_PERSPECTIVE, !perspective);
        }
    }
    st_set(q, ST_PHASE, PH_VALIDATE);
}

// The validation gates and the decode's output.
@compute @workgroup_size(64)
fn stage_finish(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let q = stage_quad(id, groups, PH_VALIDATE);
    if (q >= params.frame.z) {
        return;
    }
    let decoded = st_dec(q);
    let quad = st_quad(q);
    let c = st_corners(q, ST_C);
    load_counters(q);
    if (has_flag(FLAG_VALIDATE)) {
        var grid: Grid;
        load_grid(q, &grid);
        if (!validate_marker(decoded, quad, c, st_flag(q, SF_READ_PERSPECTIVE), &grid, st_flag(q, SF_PRESAMPLED))) {
            count(COUNT_REJECTED);
            count(COUNT_VALIDATION);
            store_counters(q);
            next_placement(q);
            return;
        }
    }
    count(COUNT_DECODED);
    store_counters(q);
    write_out(q, true, decoded, quad, c, st_flag(q, SF_REFINED));
    st_set(q, ST_PHASE, PH_WRITTEN);
}

// The output of a quad no placement decoded.
@compute @workgroup_size(64)
fn stage_output(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = bitcast<f32>(params.refine2.z);
    let q = flat64(id, groups);
    if (q >= params.frame.z || st(q, ST_PHASE) == PH_WRITTEN) {
        return;
    }
    let input = input_quad(q);
    load_counters(q);
    write_out(q, false, dec_status(DEC_EMPTY), input.q, input.c, false);
}

// The kernels' libm on triples (slot 1: x, y, s bits): x.atan2(y),
// x.hypot(y), s.sin(), s.cos() into slot 3, for the conformance probe
// against the CPU's libm (|s| under 2^7).
@compute @workgroup_size(64)
fn libm(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = bitcast<f32>(params.refine2.z);
    let i = flat64(id, groups);
    if (i >= params.frame.z) {
        return;
    }
    let x = quads[3u * i];
    let y = quads[3u * i + 1u];
    let s = quads[3u * i + 2u];
    out[4u * i] = lm_atan2f(x, y);
    out[4u * i + 1u] = lm_hypotf(x, y);
    out[4u * i + 2u] = lm_sinf(s);
    out[4u * i + 3u] = lm_cosf(s);
}

// The weak-decode corner retry alone on each quad (8 f32 corner words in
// slot 1): the refined corners and whether the retry held into slot 3, 9
// words a quad, for the conformance probe against the CPU's retry.
@compute @workgroup_size(64)
fn retry(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    exact_zero = bitcast<f32>(params.refine2.z);
    let i = flat64(id, groups);
    if (i >= params.frame.z) {
        return;
    }
    var c: array<vec2<f32>, 4>;
    for (var k = 0u; k < 4u; k++) {
        c[k] = vec2<f32>(bitcast<f32>(quads[8u * i + 2u * k]), bitcast<f32>(quads[8u * i + 2u * k + 1u]));
    }
    let r = refine_corners(c, refine_config());
    for (var k = 0u; k < 4u; k++) {
        out[9u * i + 2u * k] = bitcast<u32>(r.c[k].x);
        out[9u * i + 2u * k + 1u] = bitcast<u32>(r.c[k].y);
    }
    out[9u * i + 8u] = select(0u, 1u, r.ok);
}
