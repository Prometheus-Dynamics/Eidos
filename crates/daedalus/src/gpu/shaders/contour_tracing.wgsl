// `contour.tracing` (eidos_contour::ContourFinder) on the GPU: every trace
// algorithm, its points in the CPU's order and its hierarchy keys.
//
// 1. `classify` and `propagate_tile` label the pixels: foreground components
//    (4- or 8-connected as the algorithm connects them; the raster scan's
//    8-connected boundary pixels instead) and 4-connected background regions,
//    each labelled by its raster-first pixel + 1 with its bounding box, and
//    every region touching the frame merged into label 0 (the outside), by
//    tile propagation to a fixed point.
// 2. `walk` runs once per component (or hole region) in parallel: the CPU's
//    own traversal restricted to that component, whose marks and labels
//    never reach another component (stack floods, Moore and Suzuki-Abe
//    border following, row scans). A contour is recorded at its start key:
//    the CPU emits contours in raster order of their start, so a scan of the
//    key plane ranks them, and a scan of their point counts places their
//    points. The walk runs twice: counting, then writing.
// 3. `scan_*` prefix-sums the (contour, point count) pairs over the key
//    plane; `compact` writes the contour records in rank order.
//
// Slots (binding = slot + 1): 0 mask bytes, 1 and 2 the label states (label,
// max y, min x, max x), 3 tile flags (then the all-foreground flag), 4 walk
// marks, 5 walk stack links, 6 key plane (contour, points, a, b), 7 its
// exclusive prefix, 8 block sums, 9 records (key, points, a, b), 10 points
// (pixel indices).

struct Params {
    // width, height, pixels, key-plane length
    size: vec4<u32>,
    // algorithm, foreground connectivity (4 or 8), flags, -
    args: vec4<u32>,
    // propagation direction, tile flag base, -, -
    prop: vec4<u32>,
    // block count of the scan, -, -, -
    scan: vec4<u32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> src: array<u32>;
@group(0) @binding(2) var<storage, read_write> sta: array<vec4<u32>>;
@group(0) @binding(3) var<storage, read_write> stb: array<vec4<u32>>;
@group(0) @binding(4) var<storage, read_write> level: array<u32>;
@group(0) @binding(5) var<storage, read_write> work: array<u32>;
@group(0) @binding(6) var<storage, read_write> links: array<vec2<u32>>;
@group(0) @binding(7) var<storage, read_write> keys: array<vec4<u32>>;
@group(0) @binding(8) var<storage, read_write> scanned: array<vec2<u32>>;
@group(0) @binding(9) var<storage, read_write> sums: array<vec2<u32>>;
@group(0) @binding(10) var<storage, read_write> records: array<vec4<u32>>;
@group(0) @binding(11) var<storage, read_write> points: array<u32>;

const NONE: u32 = 0xffffffffu;

const ALGO_COMPONENT: u32 = 0u;
const ALGO_SUZUKI_EXTERNAL: u32 = 1u;
const ALGO_SUZUKI_CCOMP: u32 = 2u;
const ALGO_RASTER: u32 = 3u;
const ALGO_LINK: u32 = 4u;

const FLAG_EXTERNAL_ONLY: u32 = 1u;
const FLAG_SIMPLE: u32 = 2u;
const FLAG_WRITE: u32 = 4u;

// Walk marks.
const MARK_SEEN: u32 = 1u;
const MARK_STACKED: u32 = 2u;
// Suzuki-Abe labels: 0 unvisited foreground, else the border number, with
// the high bit when the border saw background on the pixel's right.
const SUZUKI_RIGHT: u32 = 0x80000000u;

fn width() -> u32 {
    return params.size.x;
}

fn height() -> u32 {
    return params.size.y;
}

fn pixels() -> u32 {
    return params.size.z;
}

fn algo() -> u32 {
    return params.args.x;
}

fn has_flag(f: u32) -> bool {
    return (params.args.z & f) != 0u;
}

fn flat64(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

fn flat256(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 256u;
}

fn byte_at(p: u32) -> u32 {
    return (src[p >> 2u] >> ((p & 3u) * 8u)) & 0xffu;
}

// Foreground at (x, y); nothing outside the image is.
fn fg(x: i32, y: i32) -> bool {
    if (x < 0 || y < 0 || x >= i32(width()) || y >= i32(height())) {
        return false;
    }
    return byte_at(u32(y) * width() + u32(x)) != 0u;
}

// `is_boundary`: foreground on the frame or next to a 4-neighbour of
// background.
fn boundary(x: i32, y: i32) -> bool {
    if (!fg(x, y)) {
        return false;
    }
    return x == 0 || y == 0 || x + 1 == i32(width()) || y + 1 == i32(height())
        || !fg(x - 1, y) || !fg(x + 1, y) || !fg(x, y - 1) || !fg(x, y + 1);
}

// ---------------------------------------------------------------- labels

// 0 no label, 1 foreground (the raster scan: boundary pixel), 2 background.
fn class_at(x: i32, y: i32) -> u32 {
    if (x < 0 || y < 0 || x >= i32(width()) || y >= i32(height())) {
        return 0u;
    }
    if (algo() == ALGO_RASTER) {
        return select(0u, 1u, boundary(x, y));
    }
    return select(2u, 1u, fg(x, y));
}

fn connectivity(c: u32) -> u32 {
    if (c == 1u) {
        return params.args.y;
    }
    return 4u;
}

@compute @workgroup_size(64)
fn classify(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = flat64(id, groups);
    if (p >= pixels()) {
        return;
    }
    let x = p % width();
    let y = p / width();
    let c = class_at(i32(x), i32(y));
    var label = p + 1u;
    if (c == 0u) {
        label = NONE;
    } else if (c == 2u && (x == 0u || y == 0u || x + 1u == width() || y + 1u == height())) {
        label = 0u;
    }
    sta[p] = vec4<u32>(label, y, x, x);
}

const SIDE: u32 = 16u;
const HALO: u32 = 18u;

var<workgroup> tile_state: array<vec4<u32>, 324>;
var<workgroup> tile_class: array<u32, 324>;
var<workgroup> tile_flags: array<u32, 256>;
var<workgroup> tile_again: u32;

fn load_label(i: u32) -> vec4<u32> {
    if (params.prop.x == 0u) {
        return sta[i];
    }
    return stb[i];
}

fn store_label(i: u32, v: vec4<u32>) {
    if (params.prop.x == 0u) {
        stb[i] = v;
    } else {
        sta[i] = v;
    }
}

fn reduce_tile_flags(me: u32) {
    for (var stride = 128u; stride > 0u; stride >>= 1u) {
        if (me < stride) {
            tile_flags[me] |= tile_flags[me + stride];
        }
        workgroupBarrier();
    }
}

fn combine(a: vec4<u32>, b: vec4<u32>) -> vec4<u32> {
    return vec4<u32>(min(a.x, b.x), max(a.y, b.y), min(a.z, b.z), max(a.w, b.w));
}

// One pass over a 16x16 tile: each labelled pixel takes the least label and
// the widest box of its connected neighbours of its class, repeated inside
// the tile until nothing changes. Reads one state buffer, writes the other
// (`params.prop.x`), and flags its tile when a pixel changed.
@compute @workgroup_size(16, 16)
fn propagate_tile(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_id) lid: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let w = width();
    let h = height();
    let tiles_x = (w + SIDE - 1u) / SIDE;
    let tiles = tiles_x * ((h + SIDE - 1u) / SIDE);
    let t = wid.x + wid.y * groups.x;
    let me = lid.y * SIDE + lid.x;
    let tx = (t % tiles_x) * SIDE;
    let ty = (t / tiles_x) * SIDE;
    for (var j = me; j < HALO * HALO; j += 256u) {
        let gx = i32(tx) + i32(j % HALO) - 1;
        let gy = i32(ty) + i32(j / HALO) - 1;
        var v = vec4<u32>(NONE, 0u, 0u, 0u);
        var c = 0u;
        if (t < tiles) {
            c = class_at(gx, gy);
            if (c != 0u) {
                v = load_label(u32(gy) * w + u32(gx));
            }
        }
        tile_state[j] = v;
        tile_class[j] = c;
    }
    workgroupBarrier();
    let cell = (lid.y + 1u) * HALO + lid.x + 1u;
    let mine = tile_class[cell];
    let conn = connectivity(mine);
    let first = tile_state[cell];
    loop {
        var nextv = tile_state[cell];
        if (mine != 0u) {
            for (var dy = 0u; dy < 3u; dy++) {
                for (var dx = 0u; dx < 3u; dx++) {
                    let j = (lid.y + dy) * HALO + lid.x + dx;
                    let diagonal = dx != 1u && dy != 1u;
                    if (j != cell && (conn == 8u || !diagonal) && tile_class[j] == mine) {
                        nextv = combine(nextv, tile_state[j]);
                    }
                }
            }
        }
        tile_flags[me] = select(0u, 1u, any(nextv != tile_state[cell]));
        workgroupBarrier();
        tile_state[cell] = nextv;
        reduce_tile_flags(me);
        if (me == 0u) {
            tile_again = tile_flags[0];
        }
        if (workgroupUniformLoad(&tile_again) == 0u) {
            break;
        }
    }
    let gx = tx + lid.x;
    let gy = ty + lid.y;
    let inside = t < tiles && gx < w && gy < h;
    if (inside && mine != 0u) {
        store_label(gy * w + gx, tile_state[cell]);
    }
    tile_flags[me] = select(0u, 1u, inside && any(tile_state[cell] != first));
    workgroupBarrier();
    reduce_tile_flags(me);
    if (me == 0u && t < tiles) {
        level[params.prop.y + t] = tile_flags[0];
    }
}

// level[0] = 1 when every mask pixel is set (`mask_all_nonzero`).
@compute @workgroup_size(256)
fn all_foreground(@builtin(local_invocation_index) me: u32) {
    var zero = 0u;
    for (var p = me; p < pixels(); p += 256u) {
        if (byte_at(p) == 0u) {
            zero = 1u;
        }
    }
    tile_flags[me] = zero;
    workgroupBarrier();
    reduce_tile_flags(me);
    if (me == 0u) {
        level[0] = 1u - tile_flags[0];
    }
}

@compute @workgroup_size(64)
fn clear_work(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = flat64(id, groups);
    if (p < pixels()) {
        work[p] = 0u;
    }
}

@compute @workgroup_size(64)
fn clear_keys(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat64(id, groups);
    if (i < params.size.w) {
        keys[i] = vec4<u32>(0u);
    }
}

// ---------------------------------------------------------------- output

var<private> out_key: u32;
var<private> out_len: u32;
var<private> out_base: u32;
var<private> out_last: vec2<i32>;
var<private> out_before: vec2<i32>;

fn writing() -> bool {
    return has_flag(FLAG_WRITE);
}

fn begin(key: u32) {
    out_key = key;
    out_len = 0u;
    if (writing()) {
        out_base = scanned[key].y;
    }
}

fn put_index(p: u32) {
    if (writing()) {
        points[out_base + out_len] = p;
    }
    out_len += 1u;
}

fn put(x: i32, y: i32) {
    put_index(u32(y) * width() + u32(x));
    out_before = out_last;
    out_last = vec2<i32>(x, y);
}

// `push_chain_approx_simple_point`: a repeat is dropped, and a point going
// on in the direction of the last two replaces the last.
fn put_simple(x: i32, y: i32) {
    let q = vec2<i32>(x, y);
    if (out_len > 0u && all(out_last == q)) {
        return;
    }
    if (out_len >= 2u && all(sign(out_last - out_before) == sign(q - out_last))) {
        out_len -= 1u;
        put_index(u32(y) * width() + u32(x));
        out_last = q;
        return;
    }
    put(x, y);
}

fn put_traced(x: i32, y: i32) {
    if (has_flag(FLAG_SIMPLE)) {
        put_simple(x, y);
    } else {
        put(x, y);
    }
}

fn finish(a: u32, b: u32) {
    if (!writing()) {
        keys[out_key] = vec4<u32>(1u, out_len, a, b);
    }
}

// The key of a contour: the Suzuki-Abe tracers key by start pixel and kind
// (outer before hole at one pixel); the others put every hole after every
// outer contour.
fn key_of(kind: u32, p: u32) -> u32 {
    if (algo() == ALGO_SUZUKI_EXTERNAL || algo() == ALGO_SUZUKI_CCOMP) {
        return 2u * p + kind;
    }
    return kind * pixels() + p;
}

fn label_of(p: u32) -> u32 {
    return sta[p].x;
}

fn index_of(x: i32, y: i32) -> u32 {
    return u32(y) * width() + u32(x);
}

// ---------------------------------------------------------------- fills

fn seen(p: u32) -> bool {
    return (work[p] & MARK_SEEN) != 0u;
}

// `push_scanline_run_boundary_points`.
fn put_run_boundary(left: i32, right: i32, y: i32) {
    if (y == 0 || y + 1 == i32(height())) {
        for (var x = left; x <= right; x++) {
            put(x, y);
        }
        return;
    }
    if (boundary(left, y)) {
        put(left, y);
    }
    if (left == right) {
        return;
    }
    for (var x = left + 1; x < right; x++) {
        if (!fg(x, y - 1) || !fg(x, y + 1)) {
            put(x, y);
        }
    }
    if (boundary(right, y)) {
        put(right, y);
    }
}

// The scanline flood's stack. A run is pushed by any of its pixels and
// visited whole when popped, so a later push of a run waiting on the stack
// only moves it to the top (its older entry would pop as visited): the stack
// is a doubly linked list of run starts, `links[s] = (below, above)`.
var<private> stack_top: u32;

fn run_start(p: u32) -> u32 {
    var s = p;
    while (s % width() > 0u && byte_at(s - 1u) != 0u) {
        s -= 1u;
    }
    return s;
}

fn unlink_run(s: u32) {
    let l = links[s];
    if (l.y != NONE) {
        links[l.y].x = l.x;
    } else {
        stack_top = l.x;
    }
    if (l.x != NONE) {
        links[l.x].y = l.y;
    }
}

fn push_run(seed: u32) {
    let s = run_start(seed);
    if ((work[s] & MARK_STACKED) != 0u) {
        unlink_run(s);
    }
    links[s] = vec2<u32>(stack_top, NONE);
    if (stack_top != NONE) {
        links[stack_top].y = s;
    }
    stack_top = s;
    work[s] |= MARK_STACKED;
}

// `enqueue_scanline_neighbor_runs`: a push per unvisited run under [left,
// right] of row y, left to right.
fn push_runs_in_span(y: i32, left: i32, right: i32) {
    var x = left;
    while (x <= right) {
        let p = index_of(x, y);
        if (!fg(x, y) || seen(p)) {
            x += 1;
            continue;
        }
        push_run(p);
        x += 1;
        while (x <= right && fg(x, y) && !seen(index_of(x, y))) {
            x += 1;
        }
    }
}

// `trace_component_boundary_scanline`.
fn walk_scanline(root: u32) {
    begin(key_of(0u, root));
    stack_top = NONE;
    push_run(root);
    while (stack_top != NONE) {
        let s = stack_top;
        stack_top = links[s].x;
        if (stack_top != NONE) {
            links[stack_top].y = NONE;
        }
        work[s] &= ~MARK_STACKED;
        let y = i32(s / width());
        let left = i32(s % width());
        var right = left;
        while (right + 1 < i32(width()) && fg(right + 1, y)) {
            right += 1;
        }
        for (var x = left; x <= right; x++) {
            work[index_of(x, y)] |= MARK_SEEN;
        }
        put_run_boundary(left, right, y);
        if (y > 0) {
            push_runs_in_span(y - 1, left, right);
        }
        if (y + 1 < i32(height())) {
            push_runs_in_span(y + 1, left, right);
        }
    }
    finish(0u, 0u);
}

fn push_pixel(x: i32, y: i32) {
    let p = index_of(x, y);
    work[p] |= MARK_SEEN;
    links[p].x = stack_top;
    stack_top = p;
}

fn try_push_foreground(x: i32, y: i32) {
    if (x < 0 || y < 0 || x >= i32(width()) || y >= i32(height())) {
        return;
    }
    if (fg(x, y) && !seen(index_of(x, y))) {
        push_pixel(x, y);
    }
}

// `trace_component_boundary` (8-connected): a depth-first flood marking at
// push, the boundary pixels in pop order.
fn walk_flood8(root: u32) {
    begin(key_of(0u, root));
    stack_top = NONE;
    push_pixel(i32(root % width()), i32(root / width()));
    while (stack_top != NONE) {
        let p = stack_top;
        stack_top = links[p].x;
        let x = i32(p % width());
        let y = i32(p / width());
        if (boundary(x, y)) {
            put(x, y);
        }
        try_push_foreground(x - 1, y);
        try_push_foreground(x + 1, y);
        try_push_foreground(x, y - 1);
        try_push_foreground(x, y + 1);
        try_push_foreground(x - 1, y - 1);
        try_push_foreground(x + 1, y - 1);
        try_push_foreground(x - 1, y + 1);
        try_push_foreground(x + 1, y + 1);
    }
    finish(0u, 0u);
}

// `trace_boundary_component`: the raster scan's flood over 8-connected
// boundary pixels, the neighbours pushed in raster order.
fn walk_raster(root: u32) {
    begin(key_of(0u, root));
    stack_top = NONE;
    push_pixel(i32(root % width()), i32(root / width()));
    let w = i32(width());
    let h = i32(height());
    while (stack_top != NONE) {
        let p = stack_top;
        stack_top = links[p].x;
        let x = i32(p % width());
        let y = i32(p / width());
        put(x, y);
        for (var yy = max(y - 1, 0); yy <= min(y + 1, h - 1); yy++) {
            for (var xx = max(x - 1, 0); xx <= min(x + 1, w - 1); xx++) {
                if (xx == x && yy == y) {
                    continue;
                }
                if (!seen(index_of(xx, yy)) && boundary(xx, yy)) {
                    push_pixel(xx, yy);
                }
            }
        }
    }
    finish(0u, 0u);
}

// The run linker's outer contour: the component's boundary pixels in raster
// order.
fn walk_link(root: u32) {
    begin(key_of(0u, root));
    let box = sta[root];
    for (var y = i32(root / width()); y <= i32(box.y); y++) {
        for (var x = i32(box.z); x <= i32(box.w); x++) {
            if (label_of(index_of(x, y)) == root + 1u && boundary(x, y)) {
                put(x, y);
            }
        }
    }
    finish(0u, 0u);
}

// A hole: the foreground pixels next to background region `root` (4-, or
// for the 8-connected component tracer 8-neighbours), in raster order, and
// the least component root among them (the CPU's least label).
fn walk_hole(root: u32) {
    begin(key_of(1u, root));
    let box = sta[root];
    let me = root + 1u;
    let w = i32(width());
    let h = i32(height());
    let diagonal = algo() == ALGO_COMPONENT && params.args.y == 8u;
    var parent = NONE;
    for (var y = max(i32(root / width()) - 1, 0); y <= min(i32(box.y) + 1, h - 1); y++) {
        for (var x = max(i32(box.z) - 1, 0); x <= min(i32(box.w) + 1, w - 1); x++) {
            if (!fg(x, y)) {
                continue;
            }
            var near = false;
            for (var dy = -1; dy <= 1; dy++) {
                for (var dx = -1; dx <= 1; dx++) {
                    let nx = x + dx;
                    let ny = y + dy;
                    if ((dx == 0 && dy == 0) || (!diagonal && dx != 0 && dy != 0)) {
                        continue;
                    }
                    if (nx >= 0 && ny >= 0 && nx < w && ny < h && !fg(nx, ny)
                        && label_of(index_of(nx, ny)) == me) {
                        near = true;
                    }
                }
            }
            if (near) {
                put(x, y);
                parent = min(parent, label_of(index_of(x, y)) - 1u);
            }
        }
    }
    finish(parent, 0u);
}

@compute @workgroup_size(64)
fn walk_fill(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = flat64(id, groups);
    if (p >= pixels() || label_of(p) != p + 1u) {
        return;
    }
    let foreground = byte_at(p) != 0u;
    if (algo() == ALGO_RASTER) {
        walk_raster(p);
        return;
    }
    if (!foreground) {
        if (!has_flag(FLAG_EXTERNAL_ONLY)) {
            walk_hole(p);
        }
        return;
    }
    if (algo() == ALGO_LINK) {
        walk_link(p);
    } else if (params.args.y == 4u) {
        walk_scanline(p);
    } else {
        walk_flood8(p);
    }
}

// ---------------------------------------------------------------- borders

// Suzuki-Abe directions: 0 right, then clockwise on screen (y down).
fn suzuki_step(d: u32) -> vec2<i32> {
    switch (d & 7u) {
        case 0u: { return vec2<i32>(1, 0); }
        case 1u: { return vec2<i32>(1, 1); }
        case 2u: { return vec2<i32>(0, 1); }
        case 3u: { return vec2<i32>(-1, 1); }
        case 4u: { return vec2<i32>(-1, 0); }
        case 5u: { return vec2<i32>(-1, -1); }
        case 6u: { return vec2<i32>(0, -1); }
        default: { return vec2<i32>(1, -1); }
    }
}

// Moore directions of the external tracer: 0 left, then clockwise.
fn moore_step(d: u32) -> vec2<i32> {
    switch (d & 7u) {
        case 0u: { return vec2<i32>(-1, 0); }
        case 1u: { return vec2<i32>(-1, -1); }
        case 2u: { return vec2<i32>(0, -1); }
        case 3u: { return vec2<i32>(1, -1); }
        case 4u: { return vec2<i32>(1, 0); }
        case 5u: { return vec2<i32>(1, 1); }
        case 6u: { return vec2<i32>(0, 1); }
        default: { return vec2<i32>(-1, 1); }
    }
}

fn moore_index(d: vec2<i32>) -> u32 {
    for (var k = 0u; k < 8u; k++) {
        if (all(moore_step(k) == d)) {
            return k;
        }
    }
    return 0u;
}

// `trace_moore_external_border`: a pixel's first visit (of any trace) emits
// it; the trace stops back at its start about to repeat its second step.
fn trace_moore(start: vec2<i32>) {
    var current = start;
    var previous = start - vec2<i32>(1, 0);
    var second = vec2<i32>(-2, -2);
    var has_second = false;
    var steps = 0u;
    let max_steps = max(pixels() * 8u, 1u);
    loop {
        let ci = index_of(current.x, current.y);
        if ((work[ci] & MARK_SEEN) == 0u) {
            work[ci] |= MARK_SEEN;
            if (has_flag(FLAG_SIMPLE)) {
                put_simple(current.x, current.y);
            } else {
                put(current.x, current.y);
            }
        }
        let pd = moore_index(previous - current);
        var last_checked = previous;
        var found = false;
        var nextp = current;
        for (var k = 1u; k <= 8u; k++) {
            let c = current + moore_step(pd + k);
            if (fg(c.x, c.y)) {
                nextp = c;
                found = true;
                break;
            }
            last_checked = c;
        }
        if (!found) {
            break;
        }
        if (!has_second) {
            second = nextp;
            has_second = true;
        } else if (all(current == start) && all(nextp == second)) {
            break;
        }
        previous = last_checked;
        current = nextp;
        steps += 1u;
        if (steps > max_steps) {
            break;
        }
    }
}

fn walk_suzuki_external(root: u32) {
    let box = sta[root];
    for (var y = i32(root / width()); y <= i32(box.y); y++) {
        for (var x = i32(box.z); x <= i32(box.w); x++) {
            let p = index_of(x, y);
            if (label_of(p) != root + 1u || fg(x - 1, y) || (work[p] & MARK_SEEN) != 0u) {
                continue;
            }
            if (x == 0 || label_of(p - 1u) == 0u) {
                begin(key_of(0u, p));
                trace_moore(vec2<i32>(x, y));
                finish(0u, 0u);
            }
        }
    }
}


// `suzuki_right_zero_examined`.
fn right_zero_examined(previous_direction: u32, next_direction: u32) -> bool {
    let right_step = (15u - previous_direction) & 7u;
    let next_step = (next_direction + 15u - previous_direction) & 7u;
    return right_step < next_step;
}

// `trace_suzuki_abe_border_u8`: the border from `start`, entered from its
// neighbour in direction `start_direction`; marks pixels with `nbd` (and the
// right flag, by the examined rule or, external-only, any zero on the
// right) and emits its points unless `emit` is false (a mark-only trace).
fn trace_suzuki(start: vec2<i32>, start_direction: u32, nbd: u32, emit: bool) {
    let examined = !has_flag(FLAG_EXTERNAL_ONLY);
    let si = index_of(start.x, start.y);
    var first_direction = 8u;
    for (var k = 0u; k < 8u; k++) {
        let d = (start_direction + 16u - k) & 7u;
        let c = start + suzuki_step(d);
        if (fg(c.x, c.y)) {
            first_direction = d;
            break;
        }
    }
    if (first_direction == 8u) {
        work[si] = nbd | SUZUKI_RIGHT;
        if (emit) {
            put_traced(start.x, start.y);
        }
        return;
    }
    let first = start + suzuki_step(first_direction);
    var previous_direction = first_direction;
    var current = start;
    var steps = 0u;
    let max_steps = max(pixels() * 8u, 1u);
    loop {
        var next_direction = 8u;
        for (var k = 1u; k <= 8u; k++) {
            let d = (previous_direction + k) & 7u;
            let c = current + suzuki_step(d);
            if (fg(c.x, c.y)) {
                next_direction = d;
                break;
            }
        }
        if (next_direction == 8u) {
            break;
        }
        if (emit) {
            put_traced(current.x, current.y);
        }
        let ci = index_of(current.x, current.y);
        var right_seen = false;
        if (examined) {
            right_seen = right_zero_examined(previous_direction, next_direction);
        } else {
            right_seen = !fg(current.x + 1, current.y);
        }
        if (right_seen) {
            work[ci] = nbd | SUZUKI_RIGHT;
        } else if (work[ci] == 0u) {
            work[ci] = nbd;
        }
        let nextp = current + suzuki_step(next_direction);
        if (all(nextp == start) && all(current == first)) {
            break;
        }
        current = nextp;
        previous_direction = (next_direction + 4u) & 7u;
        steps += 1u;
        if (steps > max_steps) {
            break;
        }
    }
}

// The CPU's raster scan of `trace_suzuki_abe_ccomp_prepared_u8` restricted
// to one component: an outer border at a run start not yet visited, a hole
// border at a run end not marked as seeing its right. Outer contours carry
// the background region left of their start (their parent is that region's
// hole border) and holes the region right of theirs; both the component.
fn walk_suzuki_ccomp(root: u32) {
    let box = sta[root];
    let external_only = has_flag(FLAG_EXTERNAL_ONLY);
    var nbd = 1u;
    for (var y = i32(root / width()); y <= i32(box.y); y++) {
        for (var x = i32(box.z); x <= i32(box.w); x++) {
            let p = index_of(x, y);
            if (label_of(p) != root + 1u) {
                continue;
            }
            if (!fg(x - 1, y) && work[p] == 0u) {
                nbd += 1u;
                begin(key_of(0u, p));
                trace_suzuki(vec2<i32>(x, y), 4u, nbd, true);
                var region = 0u;
                if (x > 0) {
                    region = label_of(p - 1u);
                }
                finish(region, root);
            }
            // Foreground is 0 (unvisited, the CPU's 1) or a border number,
            // so its value is at least 1: only the right flag can stop it.
            if (!fg(x + 1, y) && (work[p] & SUZUKI_RIGHT) == 0u) {
                nbd += 1u;
                if (external_only) {
                    trace_suzuki(vec2<i32>(x, y), 0u, nbd, false);
                } else {
                    begin(key_of(1u, p));
                    trace_suzuki(vec2<i32>(x, y), 0u, nbd, true);
                    var region = 0u;
                    if (x + 1 < i32(width())) {
                        region = label_of(p + 1u);
                    }
                    finish(region, root);
                }
            }
        }
    }
}

// `push_frame_boundary_points`: the contour of an all-foreground mask.
fn walk_frame() {
    begin(key_of(0u, 0u));
    let w = i32(width());
    let h = i32(height());
    if (w == 1 && h == 1) {
        put(0, 0);
    } else if (h == 1) {
        for (var x = 0; x < w; x++) {
            put(x, 0);
        }
    } else if (w == 1) {
        for (var y = 0; y < h; y++) {
            put(0, y);
        }
    } else {
        for (var x = 0; x < w; x++) {
            put(x, 0);
        }
        for (var y = 1; y < h; y++) {
            put(w - 1, y);
        }
        for (var x = w - 2; x >= 0; x--) {
            put(x, h - 1);
        }
        for (var y = h - 2; y >= 1; y--) {
            put(0, y);
        }
    }
    finish(0u, 0u);
}

@compute @workgroup_size(64)
fn walk_border(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = flat64(id, groups);
    if (p >= pixels()) {
        return;
    }
    if (level[0] == 1u) {
        if (p == 0u) {
            walk_frame();
        }
        return;
    }
    if (label_of(p) != p + 1u || byte_at(p) == 0u) {
        return;
    }
    if (algo() == ALGO_SUZUKI_EXTERNAL) {
        walk_suzuki_external(p);
    } else {
        walk_suzuki_ccomp(p);
    }
}

// ---------------------------------------------------------------- scan

var<workgroup> scan_tmp: array<vec2<u32>, 256>;
var<workgroup> scan_carry: vec2<u32>;

// The inclusive prefix of `v` over the workgroup's lanes.
fn lane_prefix(v: vec2<u32>, lane: u32) -> vec2<u32> {
    scan_tmp[lane] = v;
    workgroupBarrier();
    for (var offset = 1u; offset < 256u; offset <<= 1u) {
        var add = vec2<u32>(0u);
        if (lane >= offset) {
            add = scan_tmp[lane - offset];
        }
        workgroupBarrier();
        scan_tmp[lane] += add;
        workgroupBarrier();
    }
    return scan_tmp[lane];
}

// Per block of 256 keys: the exclusive prefix of (contour, points) inside
// the block, and the block's total.
@compute @workgroup_size(256)
fn scan_blocks(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_index) lane: u32, @builtin(num_workgroups) groups: vec3<u32>) {
    let block = wid.x + wid.y * groups.x;
    let i = block * 256u + lane;
    var v = vec2<u32>(0u);
    if (i < params.size.w) {
        v = keys[i].xy;
    }
    let inclusive = lane_prefix(v, lane);
    if (i < params.size.w) {
        scanned[i] = inclusive - v;
    }
    if (lane == 255u && block < params.scan.x) {
        sums[block] = inclusive;
    }
}

// The block totals' exclusive prefix, and the grand total after them.
@compute @workgroup_size(256)
fn scan_sums(@builtin(local_invocation_index) lane: u32) {
    let blocks = params.scan.x;
    if (lane == 0u) {
        scan_carry = vec2<u32>(0u);
    }
    workgroupBarrier();
    for (var base = 0u; base < blocks; base += 256u) {
        let i = base + lane;
        var v = vec2<u32>(0u);
        if (i < blocks) {
            v = sums[i];
        }
        let inclusive = lane_prefix(v, lane);
        let carry = workgroupUniformLoad(&scan_carry);
        if (i < blocks) {
            sums[i] = carry + inclusive - v;
        }
        workgroupBarrier();
        if (lane == 255u) {
            scan_carry = carry + inclusive;
        }
        workgroupBarrier();
    }
    if (lane == 0u) {
        sums[blocks] = scan_carry;
    }
}

@compute @workgroup_size(256)
fn scan_add(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat256(id, groups);
    if (i < params.size.w) {
        scanned[i] += sums[i / 256u];
    }
}

// The contour records in rank order: (key, points, a, b).
@compute @workgroup_size(64)
fn compact(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = flat64(id, groups);
    if (i >= params.size.w) {
        return;
    }
    let k = keys[i];
    if (k.x == 1u) {
        records[scanned[i].x] = vec4<u32>(i, k.y, k.z, k.w);
    }
}
