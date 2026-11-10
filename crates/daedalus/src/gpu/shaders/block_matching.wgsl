// `motion.flow` dense block matching (eidos_motion::DenseBlockMatcher) on
// the GPU.
//
// `decode_prev` and `decode_current` decode each frame's luma (its luma
// byte, or the truncating Rec. 601 sum of a packed pixel) into tight bytes;
// `match_blocks` gives each grid point the displacement the CPU's search
// picks: every displacement in row-major order, its sum of absolute
// differences over the block (pixels outside the frame read as the nearest
// edge pixel), the smaller sum winning, a tie going to the strictly shorter
// city-block length. A sum is abandoned once it exceeds the best so far, as
// the CPU's is, which cannot change the pick.
//
// Slots (binding = slot + 1): 0 previous frame bytes, 1 current frame
// bytes, 2 previous luma, 3 current luma (four pixels a word), 4 the grid
// points' (dx, dy, cost).

struct Params {
    // width, height, grid width, grid height
    size: vec4<u32>,
    // previous frame: bytes per pixel, then the red, green and blue offsets,
    // or the luma offset alone with green NONE
    first: vec4<u32>,
    // current frame, the same
    second: vec4<u32>,
    // block radius, search radius, stride, -
    args: vec4<u32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> prev_src: array<u32>;
@group(0) @binding(2) var<storage, read> cur_src: array<u32>;
@group(0) @binding(3) var<storage, read_write> prev_luma: array<u32>;
@group(0) @binding(4) var<storage, read_write> cur_luma: array<u32>;
@group(0) @binding(5) var<storage, read_write> points: array<u32>;

const NONE: u32 = 0xffffffffu;

fn flat64(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

fn pixels() -> u32 {
    return params.size.x * params.size.y;
}

fn byte_of(word: u32, k: u32) -> u32 {
    return (word >> (k * 8u)) & 255u;
}

fn prev_byte(i: u32) -> u32 {
    return byte_of(prev_src[i >> 2u], i & 3u);
}

fn cur_byte(i: u32) -> u32 {
    return byte_of(cur_src[i >> 2u], i & 3u);
}

fn prev_pixel(i: u32) -> u32 {
    let l = params.first;
    let base = i * l.x;
    if (l.z == NONE) {
        return prev_byte(base + l.y);
    }
    return (77u * prev_byte(base + l.y) + 150u * prev_byte(base + l.z) + 29u * prev_byte(base + l.w)) >> 8u;
}

fn cur_pixel(i: u32) -> u32 {
    let l = params.second;
    let base = i * l.x;
    if (l.z == NONE) {
        return cur_byte(base + l.y);
    }
    return (77u * cur_byte(base + l.y) + 150u * cur_byte(base + l.z) + 29u * cur_byte(base + l.w)) >> 8u;
}

@compute @workgroup_size(64)
fn decode_prev(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat64(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    var v = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            v |= prev_pixel(i) << (k * 8u);
        }
    }
    prev_luma[word] = v;
}

@compute @workgroup_size(64)
fn decode_current(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let word = flat64(id, groups);
    let n = pixels();
    if (word * 4u >= n) {
        return;
    }
    var v = 0u;
    for (var k = 0u; k < 4u; k++) {
        let i = word * 4u + k;
        if (i < n) {
            v |= cur_pixel(i) << (k * 8u);
        }
    }
    cur_luma[word] = v;
}

// The luma at (x, y) clamped into the frame.
fn prev_at(x: i32, y: i32) -> i32 {
    let cx = u32(clamp(x, 0, i32(params.size.x) - 1));
    let cy = u32(clamp(y, 0, i32(params.size.y) - 1));
    let i = cy * params.size.x + cx;
    return i32(byte_of(prev_luma[i >> 2u], i & 3u));
}

fn cur_at(x: i32, y: i32) -> i32 {
    let cx = u32(clamp(x, 0, i32(params.size.x) - 1));
    let cy = u32(clamp(y, 0, i32(params.size.y) - 1));
    let i = cy * params.size.x + cx;
    return i32(byte_of(cur_luma[i >> 2u], i & 3u));
}

@compute @workgroup_size(64)
fn match_blocks(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let g = flat64(id, groups);
    let gw = params.size.z;
    if (g >= gw * params.size.w) {
        return;
    }
    let stride = params.args.z;
    let x = i32((g % gw) * stride);
    let y = i32((g / gw) * stride);
    let block = i32(params.args.x);
    let search = i32(params.args.y);
    var best_dx = 0;
    var best_dy = 0;
    var best = NONE;
    for (var dy = -search; dy <= search; dy++) {
        for (var dx = -search; dx <= search; dx++) {
            var sad = 0u;
            for (var by = -block; by <= block; by++) {
                for (var bx = -block; bx <= block; bx++) {
                    sad += u32(abs(prev_at(x + bx, y + by) - cur_at(x + bx + dx, y + by + dy)));
                }
                if (sad > best) {
                    break;
                }
            }
            let shorter = abs(dx) + abs(dy) < abs(best_dx) + abs(best_dy);
            if (sad < best || (sad == best && shorter)) {
                best_dx = dx;
                best_dy = dy;
                best = sad;
            }
        }
    }
    points[3u * g] = bitcast<u32>(best_dx);
    points[3u * g + 1u] = bitcast<u32>(best_dy);
    points[3u * g + 2u] = best;
}
