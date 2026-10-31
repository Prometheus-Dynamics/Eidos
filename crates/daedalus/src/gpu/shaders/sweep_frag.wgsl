// The plane sweep's per-pixel stages as fragment passes (Daedalus's
// `FragmentPass`: textures in at bindings 0..n, then storage buffers, render
// targets out): the reference census, and for every group of four planes at
// once, in atlases of a cell per group, the warped views, their census
// distances and the box-summed cost.
// The fast path of tile-based GPUs (V3D, Mali); the same values as the
// compute kernels of `sweep.wgsl`, rule for rule.
//
// This file is cut into sections at the `//@ name` lines; each pass is the
// common section plus its own, with `@BINDINGS` replaced by its bindings.
// Values in rgba8unorm targets are bytes (`v / 255` written, `round(x *
// 255)` read back), exact.

//@ common
struct Level {
    width: u32,
    height: u32,
    planes: u32,
    views: u32,
    min_views: u32,
    census_radius: u32,
    cost_radius: u32,
    bits: u32,
    p1: i32,
    p2: i32,
    row_words: u32,
    image_bytes: u32,
    grid_step: u32,
    plane_step: u32,
    gw: u32,
    gh: u32,
    controls: u32,
    tiles_x: u32,
    tiles_y: u32,
    band: u32,
    coarse_w: u32,
    coarse_h: u32,
    combine: u32,
    cost_max: u32,
    far: f32,
    near: f32,
    min_margin: f32,
    path_count: u32,
    normal: vec4<f32>,
    tiles_stride: u32,
    cost_grouped: u32,
    cost_row: u32,
    // Groups of four planes per row of the plane atlases.
    atlas_cols: u32,
}

// The planes a fragment of an atlas pass computes: its cell's group's
// first plane, and the cell's origin in the atlas (set by `locate`).
var<private> first: u32;
var<private> origin: vec2<i32>;

const INVALID: f32 = -1.0e30;
const TILE: i32 = 16;

@BINDINGS

fn byte(v: f32) -> u32 {
    return u32(round(v * 255.0));
}

fn unbyte(v: u32) -> f32 {
    return f32(v) / 255.0;
}

// The plane atlases hold a cell of `width x height` per group of four
// planes, `atlas_cols` to a row: places the fragment at `pos` in its cell
// and returns its pixel there, or false past the last group.
fn locate(pos: vec4<f32>, p: ptr<function, vec2<i32>>) -> bool {
    let a = vec2<u32>(pos.xy);
    let cell = vec2<u32>(a.x / level.width, a.y / level.height);
    let g = cell.y * level.atlas_cols + cell.x;
    if (cell.x >= level.atlas_cols || g * 4u >= level.planes) {
        return false;
    }
    first = 4u * g;
    origin = vec2<i32>(cell * vec2<u32>(level.width, level.height));
    *p = vec2<i32>(a) - origin;
    return true;
}

fn clamp_px(p: vec2<i32>) -> vec2<i32> {
    return clamp(p, vec2<i32>(0), vec2<i32>(i32(level.width) - 1, i32(level.height) - 1));
}

fn inverse_depth(index: f32) -> f32 {
    return level.far + (level.near - level.far) * index / f32(level.planes - 1u);
}

fn node_at(i: u32, len: u32) -> u32 {
    return min(i * level.grid_step, len - 1u);
}

fn cell_of(p: u32, count: u32) -> u32 {
    return min(p / level.grid_step, count - 2u);
}

//@ bands
// For the four planes `first ..= first + 3`, whether each is searched near
// pixel `p`: in the band of a tile within `r` pixels of it (the tiles of the
// corners of the square around it), the tile bands read once.
fn active4(p: vec2<i32>, first: u32, r: i32) -> vec4<bool> {
    let lo = clamp_px(p - vec2<i32>(r)) / TILE;
    let hi = clamp_px(p + vec2<i32>(r)) / TILE;
    let planes = vec4<u32>(first) + vec4<u32>(0u, 1u, 2u, 3u);
    let d = vec4<f32>(planes);
    var out = vec4<bool>(false);
    for (var ty = lo.y; ty <= hi.y; ty++) {
        for (var tx = lo.x; tx <= hi.x; tx++) {
            let b = textureLoad(bands, vec2<i32>(tx, ty), 0).xy;
            out = out | ((d >= vec4<f32>(b.x)) & (d <= vec4<f32>(b.y)));
        }
    }
    return out & (planes < vec4<u32>(level.planes));
}

//@ census_ref
// The reference census: bits 0..31 in target 0, 32..47 in target 1, a byte
// a channel.
struct CensusOut {
    @location(0) lo: vec4<f32>,
    @location(1) hi: vec4<f32>,
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> CensusOut {
    let p = vec2<i32>(pos.xy);
    let c = byte(textureLoad(grey, p, 0).x);
    let r = i32(level.census_radius);
    var lo = 0u;
    var hi = 0u;
    var bit = 0u;
    for (var dy = -r; dy <= r; dy++) {
        for (var dx = -r; dx <= r; dx++) {
            if (dx == 0 && dy == 0) {
                continue;
            }
            let n = byte(textureLoad(grey, clamp_px(p + vec2<i32>(dx, dy)), 0).x);
            if (n < c) {
                if (bit < 32u) {
                    lo |= 1u << bit;
                } else {
                    hi |= 1u << (bit - 32u);
                }
            }
            bit++;
        }
    }
    var out: CensusOut;
    out.lo = unpack4x8unorm(lo);
    out.hi = unpack4x8unorm(hi);
    return out;
}

//@ warp
// The views warped to the reference at the four planes of each group (one
// atlas cell a group): target k holds plane first + k as (view 0's sample, seen, view 1's
// sample, seen). Pixels no searched pixel's census reads are left zero.
fn grid_at(i: u32, j: u32, c: u32, v: u32) -> vec2<f32> {
    let row = j + level.gh * (c + level.controls * v);
    return textureLoad(grids, vec2<i32>(i32(i), i32(row)), 0).xy;
}

fn sample(v: u32, px: f32, py: f32) -> u32 {
    let xi = u32(px * 256.0);
    let yi = u32(py * 256.0);
    var x0 = xi >> 8u;
    var fx = xi & 255u;
    var y0 = yi >> 8u;
    var fy = yi & 255u;
    if (x0 + 1u >= level.width) {
        x0 = level.width - 2u;
        fx = 256u;
    }
    if (y0 + 1u >= level.height) {
        y0 = level.height - 2u;
        fy = 256u;
    }
    let a = vec2<i32>(i32(x0), i32(y0));
    var g00: u32;
    var g10: u32;
    var g01: u32;
    var g11: u32;
    if (v == 0u) {
        g00 = byte(textureLoad(view0, a, 0).x);
        g10 = byte(textureLoad(view0, a + vec2<i32>(1, 0), 0).x);
        g01 = byte(textureLoad(view0, a + vec2<i32>(0, 1), 0).x);
        g11 = byte(textureLoad(view0, a + vec2<i32>(1, 1), 0).x);
    } else {
        g00 = byte(textureLoad(view1, a, 0).x);
        g10 = byte(textureLoad(view1, a + vec2<i32>(1, 0), 0).x);
        g01 = byte(textureLoad(view1, a + vec2<i32>(0, 1), 0).x);
        g11 = byte(textureLoad(view1, a + vec2<i32>(1, 1), 0).x);
    }
    let top = g00 * (256u - fx) + g10 * fx;
    let bottom = g01 * (256u - fx) + g11 * fx;
    return (top * (256u - fy) + bottom * fy + 32768u) >> 16u;
}

// The warp of pixel (x, y) into view v at plane d (as `warp_at` of the
// compute kernels).
fn warp_at(v: u32, d: u32, x: u32, y: u32) -> vec2<f32> {
    let step = level.plane_step;
    let c = select((d - 1u) / step, 0u, d == 0u);
    let lower_plane = c * step;
    let upper_plane = min(lower_plane + step, level.planes - 1u);
    let t = select(0.0, f32(d - lower_plane) / f32(upper_plane - lower_plane), upper_plane > lower_plane);
    let i = cell_of(x, level.gw);
    let j = cell_of(y, level.gh);
    let cx0 = node_at(i, level.width);
    let cx1 = node_at(i + 1u, level.width);
    let cy0 = node_at(j, level.height);
    let cy1 = node_at(j + 1u, level.height);
    let ty = select(0.0, f32(y - cy0) / f32(cy1 - cy0), cy1 > cy0);
    let cu = min(c + 1u, level.controls - 1u);
    let a00 = grid_at(i, j, c, v);
    let a10 = grid_at(i + 1u, j, c, v);
    let a01 = grid_at(i, j + 1u, c, v);
    let a11 = grid_at(i + 1u, j + 1u, c, v);
    let b00 = grid_at(i, j, cu, v);
    let b10 = grid_at(i + 1u, j, cu, v);
    let b01 = grid_at(i, j + 1u, cu, v);
    let b11 = grid_at(i + 1u, j + 1u, cu, v);
    let worst = min(min(min(a00.x, a10.x), min(a01.x, a11.x)), min(min(b00.x, b10.x), min(b01.x, b11.x)));
    if (worst < -1.0e29) {
        return vec2<f32>(INVALID);
    }
    let m00 = a00 + (b00 - a00) * t;
    let m10 = a10 + (b10 - a10) * t;
    let m01 = a01 + (b01 - a01) * t;
    let m11 = a11 + (b11 - a11) * t;
    let left = m00 + (m01 - m00) * ty;
    let right = m10 + (m11 - m10) * ty;
    let span = f32(max(cx1 - cx0, 1u));
    let stepv = (right - left) / span;
    return left + stepv * f32(x - cx0);
}

fn warp_texel(searched: bool, d: u32, p: vec2<i32>) -> vec4<f32> {
    var out = vec4<f32>(0.0);
    if (!searched) {
        return out;
    }
    let max_x = f32(level.width - 1u);
    let max_y = f32(level.height - 1u);
    for (var v = 0u; v < min(level.views, 2u); v++) {
        let at = warp_at(v, d, u32(p.x), u32(p.y));
        if (at.x >= 0.0 && at.y >= 0.0 && at.x <= max_x && at.y <= max_y) {
            let s = unbyte(sample(v, at.x, at.y));
            if (v == 0u) {
                out.x = s;
                out.y = 1.0;
            } else {
                out.z = s;
                out.w = 1.0;
            }
        }
    }
    return out;
}

// The group's four planes packed a plane a channel: view 0's samples, view
// 1's samples, and the seen bits (bit k: plane first + k; red view 0,
// green view 1).
struct Warped {
    @location(0) view0: vec4<f32>,
    @location(1) view1: vec4<f32>,
    @location(2) seen: vec4<f32>,
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> Warped {
    var p: vec2<i32>;
    var out: Warped;
    if (!locate(pos, &p)) {
        return out;
    }
    // Unrolled (no dynamic component index: V3D spills those).
    let searched = active4(p, first, i32(level.cost_radius + level.census_radius));
    let t0 = warp_texel(searched.x, first, p);
    let t1 = warp_texel(searched.y, first + 1u, p);
    let t2 = warp_texel(searched.z, first + 2u, p);
    let t3 = warp_texel(searched.w, first + 3u, p);
    out.view0 = vec4<f32>(t0.x, t1.x, t2.x, t3.x);
    out.view1 = vec4<f32>(t0.z, t1.z, t2.z, t3.z);
    let bit = vec4<u32>(1u, 2u, 4u, 8u);
    let seen0 = dot(select(vec4<u32>(0u), bit, vec4<f32>(t0.y, t1.y, t2.y, t3.y) > vec4<f32>(0.5)), vec4<u32>(1u));
    let seen1 = dot(select(vec4<u32>(0u), bit, vec4<f32>(t0.w, t1.w, t2.w, t3.w) > vec4<f32>(0.5)), vec4<u32>(1u));
    out.seen = vec4<f32>(unbyte(seen0), unbyte(seen1), 0.0, 0.0);
    return out;
}

//@ dist
// The census distance of each warped view against the reference at the
// four planes of the group, a plane a channel: view 0's distances in target
// 0, view 1's in target 1; `bits` where the plane is not searched near the
// pixel or the view does not see it. One census window serves all four
// planes (they share a texel).
fn warped(v: u32, p: vec2<i32>) -> vec4<u32> {
    let q = origin + clamp_px(p);
    if (v == 0u) {
        return vec4<u32>(round(textureLoad(warp0, q, 0) * 255.0));
    }
    return vec4<u32>(round(textureLoad(warp1, q, 0) * 255.0));
}

struct Dists {
    @location(0) view0: vec4<f32>,
    @location(1) view1: vec4<f32>,
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> Dists {
    var p: vec2<i32>;
    var out: Dists;
    out.view0 = vec4<f32>(unbyte(level.bits));
    out.view1 = out.view0;
    if (!locate(pos, &p)) {
        return out;
    }
    let searched = active4(p, first, i32(level.cost_radius));
    if (!any(searched)) {
        return out;
    }
    let seen = vec2<u32>(round(textureLoad(warp_seen, origin + p, 0).xy * 255.0));
    let lo_ref = pack4x8unorm(textureLoad(ref_lo, p, 0));
    let hi_ref = pack4x8unorm(textureLoad(ref_hi, p, 0));
    let r = i32(level.census_radius);
    let bits4 = vec4<u32>(1u, 2u, 4u, 8u);
    for (var v = 0u; v < min(level.views, 2u); v++) {
        let seen_v = select(seen.x, seen.y, v == 1u);
        let want = searched & ((vec4<u32>(seen_v) & bits4) != vec4<u32>(0u));
        if (!any(want)) {
            continue;
        }
        let cv = warped(v, p);
        var lo = vec4<u32>(0u);
        var hi = vec4<u32>(0u);
        var bit = 0u;
        for (var dy = -r; dy <= r; dy++) {
            for (var dx = -r; dx <= r; dx++) {
                if (dx == 0 && dy == 0) {
                    continue;
                }
                let n = warped(v, p + vec2<i32>(dx, dy));
                let darker = vec4<u32>(n < cv);
                if (bit < 32u) {
                    lo |= darker << vec4<u32>(bit);
                } else {
                    hi |= darker << vec4<u32>(bit - 32u);
                }
                bit++;
            }
        }
        let count = countOneBits(lo ^ vec4<u32>(lo_ref)) + countOneBits(hi ^ vec4<u32>(hi_ref));
        let dist = select(vec4<f32>(unbyte(level.bits)), vec4<f32>(count) / 255.0, want);
        if (v == 0u) {
            out.view0 = dist;
        } else {
            out.view1 = dist;
        }
    }
    return out;
}

//@ dists
// The census distances of the group's four planes (a plane a channel) of
// view `v` at pixel `p` of the cell, clamped at the border; the textures
// bound as `dist0` / `dist1` (the distances, or their row sums).
fn dists(v: u32, p: vec2<i32>) -> vec4<u32> {
    let q = origin + clamp_px(p);
    if (v == 0u) {
        return vec4<u32>(round(textureLoad(dist0, q, 0) * 255.0));
    }
    return vec4<u32>(round(textureLoad(dist1, q, 0) * 255.0));
}

//@ boxsum_full
// The box sum in one pass: (2r+1)^2 reads.
fn box_sum(v: u32, p: vec2<i32>, r: i32) -> vec4<u32> {
    var sum = vec4<u32>(0u);
    for (var by = -r; by <= r; by++) {
        for (var bx = -r; bx <= r; bx++) {
            sum += dists(v, p + vec2<i32>(bx, by));
        }
    }
    return sum;
}

//@ boxsum_cols
// The box sum from the row sums (`dist0` / `dist1` bound to the `rows`
// pass's output): 2r+1 reads. The clamp at the border is separable, so the
// sum is the full box's, exactly.
fn box_sum(v: u32, p: vec2<i32>, r: i32) -> vec4<u32> {
    var sum = vec4<u32>(0u);
    for (var by = -r; by <= r; by++) {
        sum += dists(v, p + vec2<i32>(0, by));
    }
    return sum;
}

//@ rows
// The census distances summed along each row over the box's width (clamped
// at the border), the first half of a separable box; a byte a plane (the
// sweep takes this pass only when the largest row sum fits a byte).
struct Rows {
    @location(0) view0: vec4<f32>,
    @location(1) view1: vec4<f32>,
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> Rows {
    var p: vec2<i32>;
    var out: Rows;
    if (!locate(pos, &p)) {
        return out;
    }
    let r = i32(level.cost_radius);
    var sum0 = vec4<u32>(0u);
    var sum1 = vec4<u32>(0u);
    for (var bx = -r; bx <= r; bx++) {
        let q = p + vec2<i32>(bx, 0);
        sum0 += dists(0u, q);
        if (level.views > 1u) {
            sum1 += dists(1u, q);
        }
    }
    out.view0 = vec4<f32>(sum0) / 255.0;
    out.view1 = vec4<f32>(sum1) / 255.0;
    return out;
}

//@ box
// The cost of the four planes of the group: the census distances summed
// over the box (clamped at the border), scaled to 0..255 and averaged over
// the views that see the pixel; 255 where fewer than `min_views` do, or
// the plane is not in the pixel's band. One plane a channel, as are the
// distances it reads.

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    var p: vec2<i32>;
    if (!locate(pos, &p)) {
        return vec4<f32>(1.0);
    }
    let searched = active4(p, first, 0);
    var out = vec4<f32>(1.0);
    if (!any(searched)) {
        return out;
    }
    let seen = vec2<u32>(round(textureLoad(warp_seen, origin + p, 0).xy * 255.0));
    let cr = i32(level.cost_radius);
    let views = min(level.views, 2u);
    let sum0 = box_sum(0u, p, cr);
    var sum1 = vec4<u32>(0u);
    if (views > 1u) {
        sum1 = box_sum(1u, p, cr);
    }
    // Per plane (a lane each): the views that see it, their scaled sums.
    let bits4 = vec4<u32>(1u, 2u, 4u, 8u);
    var count = vec4<u32>(0u);
    var total = vec4<u32>(0u);
    for (var v = 0u; v < views; v++) {
        let seen_v = select(seen.x, seen.y, v == 1u);
        let sees = (vec4<u32>(seen_v) & bits4) != vec4<u32>(0u);
        var sum = select(sum0, sum1, v == 1u);
        if (level.cost_max > 255u) {
            sum = (sum * 255u + vec4<u32>(level.cost_max / 2u)) / vec4<u32>(level.cost_max);
        }
        count += select(vec4<u32>(0u), vec4<u32>(1u), sees);
        total += select(vec4<u32>(0u), sum, sees);
    }
    let rounded = total + count / vec4<u32>(2u);
    let mean = select(
        select(rounded / max(count, vec4<u32>(1u)), rounded >> vec4<u32>(1u), count == vec4<u32>(2u)),
        rounded,
        count < vec4<u32>(2u),
    );
    let ok = searched & (count >= vec4<u32>(max(level.min_views, 1u)));
    return select(out, vec4<f32>(min(mean, vec4<u32>(255u))) / 255.0, ok);
}
