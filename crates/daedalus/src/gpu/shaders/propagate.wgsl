// Propagation to a fixed point by tiles (`propagate_tile`), shared by the
// kernels whose CPU form floods from seeds through a queue: hysteresis and
// morphological reconstruction. A pixel's state is 0 (out), WEAK (may join)
// or STRONG (in). The including module declares `params` with `size.xy`
// the image size and `extra` = (direction, flag base, connectivity, -), and
// the read_write u32 buffers `buf6` and `buf7` (the two states) and `level`
// (the per-tile change flags).

const WEAK: u32 = 1u;
const STRONG: u32 = 2u;

const SIDE: u32 = 16u;
const HALO: u32 = 18u;

var<workgroup> state: array<u32, 324>;
var<workgroup> flags: array<u32, 256>;
var<workgroup> again: u32;

fn load_state(i: u32) -> u32 {
    if (params.extra.x == 0u) {
        return buf6[i];
    }
    return buf7[i];
}

fn store_state(i: u32, v: u32) {
    if (params.extra.x == 0u) {
        buf7[i] = v;
    } else {
        buf6[i] = v;
    }
}

// `flags[0]` the or of every invocation's `flags` entry.
fn reduce_flags(me: u32) {
    for (var stride = 128u; stride > 0u; stride >>= 1u) {
        if (me < stride) {
            flags[me] |= flags[me + stride];
        }
        workgroupBarrier();
    }
}

// One propagation pass over a 16x16 tile: weak pixels next to strong ones
// (8-connected, or 4-connected when `params.extra.z` is 4) turn strong, repeated inside the tile until nothing
// changes; the tile's halo is read once. The pass reads one state buffer and
// writes the other (`params.extra.x`), and sets its tile's flag when a
// pixel changed.
@compute @workgroup_size(16, 16)
fn propagate_tile(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_id) lid: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let w = params.size.x;
    let h = params.size.y;
    let tiles_x = (w + SIDE - 1u) / SIDE;
    let tiles = tiles_x * ((h + SIDE - 1u) / SIDE);
    let t = wid.x + wid.y * groups.x;
    let me = lid.y * SIDE + lid.x;
    let tx = (t % tiles_x) * SIDE;
    let ty = (t / tiles_x) * SIDE;
    for (var j = me; j < HALO * HALO; j += 256u) {
        let gx = i32(tx) + i32(j % HALO) - 1;
        let gy = i32(ty) + i32(j / HALO) - 1;
        var v = 0u;
        if (t < tiles && gx >= 0 && gy >= 0 && gx < i32(w) && gy < i32(h)) {
            v = load_state(u32(gy) * w + u32(gx));
        }
        state[j] = v;
    }
    workgroupBarrier();
    let c = (lid.y + 1u) * HALO + lid.x + 1u;
    let first = state[c];
    loop {
        var next = state[c];
        if (next == WEAK) {
            for (var dy = 0u; dy < 3u; dy++) {
                for (var dx = 0u; dx < 3u; dx++) {
                    let diagonal = dx != 1u && dy != 1u;
                    if ((params.extra.z == 8u || !diagonal)
                        && state[(lid.y + dy) * HALO + lid.x + dx] == STRONG) {
                        next = STRONG;
                    }
                }
            }
        }
        flags[me] = select(0u, 1u, next != state[c]);
        workgroupBarrier();
        state[c] = next;
        reduce_flags(me);
        if (me == 0u) {
            again = flags[0];
        }
        if (workgroupUniformLoad(&again) == 0u) {
            break;
        }
    }
    let gx = tx + lid.x;
    let gy = ty + lid.y;
    let inside = t < tiles && gx < w && gy < h;
    if (inside) {
        store_state(gy * w + gx, state[c]);
    }
    flags[me] = select(0u, 1u, inside && state[c] != first);
    workgroupBarrier();
    reduce_flags(me);
    if (me == 0u && t < tiles) {
        level[params.extra.y + t] = flags[0];
    }
}

