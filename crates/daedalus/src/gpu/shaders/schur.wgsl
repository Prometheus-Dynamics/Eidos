// `estimation.solver` (eidos_estimation's Schur elimination of the
// landmarks, `Solver::eliminate` over every landmark of a step) on the GPU,
// after wide.wgsl: every f64 operation of the CPU's in soft f64, in its order.
//
// - `invert`: one invocation per landmark, its damped `H_ll`'s Cholesky
//   factor and inverse (the CPU's `cholesky_lower` and
//   `inverse_from_cholesky`), or status 0 when it is not positive definite.
// - `products`: one invocation per edge, `Y = H_pl H_ll^-1`.
// - `rhs_chains`: one invocation per pose block and row, `rhs += sign Y g`
//   over the block's edges in the CPU's (landmark) order.
// - `value_chains`: one invocation per system value an edge pair touches,
//   `S -= sign Y_a H_b^T` over its pairs in the CPU's order (the host lists
//   them from the structure).
//
// Slots (binding = slot + 1): 0 landmarks (`H_ll` 9, `g_l` 3), 1 edge `H_pl`
// (18), 2 edge landmark, 3 inverses (9 per landmark), 4 landmark status, 5
// `Y` (18 per edge), 6 right-hand side, 7 the right-hand side's lists (block
// offsets, list starts, edges), 8 system values, 9 pairs (edge a, edge b),
// 10 the value lists (value index, first, count per touched value, then
// (pair, entry) words).

struct Params {
    // landmarks, edges, pose blocks, touched values
    size: vec4<u32>,
    // lambda, sign
    lambda_sign: vec4<u32>,
    // 1e-6, 1e32
    clamp: vec4<u32>,
    // 1e-14, 1.0
    misc: vec4<u32>,
    // where the touched values' contributions start in slot 10
    lists: vec4<u32>,
}

alias F = vec2<u32>;

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> lms: array<vec2<u32>>;
@group(0) @binding(2) var<storage, read> edge_h: array<vec2<u32>>;
@group(0) @binding(3) var<storage, read> edge_lm: array<u32>;
@group(0) @binding(4) var<storage, read_write> inv: array<vec2<u32>>;
@group(0) @binding(5) var<storage, read_write> status: array<u32>;
@group(0) @binding(6) var<storage, read_write> ys: array<vec2<u32>>;
@group(0) @binding(7) var<storage, read_write> rhs: array<vec2<u32>>;
@group(0) @binding(8) var<storage, read> rhs_lists: array<u32>;
@group(0) @binding(9) var<storage, read_write> vals: array<vec2<u32>>;
@group(0) @binding(10) var<storage, read> pairs: array<vec2<u32>>;
@group(0) @binding(11) var<storage, read> value_lists: array<u32>;

const LM_WORDS: u32 = 12u;

fn flat64(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

fn lambda() -> F {
    return params.lambda_sign.xy;
}

fn sign() -> F {
    return params.lambda_sign.zw;
}

fn one() -> F {
    return params.misc.zw;
}

// a <= b for non-NaN values.
fn le(a: F, b: F) -> bool {
    return !d_lt(b, a);
}

fn finite(a: F) -> bool {
    return d_exp(a) != 0x7ffu;
}

// `f64::clamp(x, lo, hi)` of a non-NaN `x`.
fn clamp_d(x: F, lo: F, hi: F) -> F {
    if (d_lt(x, lo)) {
        return lo;
    }
    if (d_gt(x, hi)) {
        return hi;
    }
    return x;
}

@compute @workgroup_size(64)
fn invert(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let l = flat64(id, groups);
    if (l >= params.size.x) {
        return;
    }
    let base = l * LM_WORDS;
    var a: array<array<F, 3>, 3>;
    for (var x = 0u; x < 3u; x++) {
        for (var y = 0u; y < 3u; y++) {
            a[x][y] = lms[base + x * 3u + y];
        }
        let damp = d_mul(lambda(), clamp_d(lms[base + x * 4u], params.clamp.xy, params.clamp.zw));
        a[x][x] = d_add(a[x][x], damp);
    }
    // `cholesky_lower`.
    var low: array<array<F, 3>, 3>;
    for (var j = 0u; j < 3u; j++) {
        for (var i = 0u; i < 3u; i++) {
            low[j][i] = D_ZERO;
        }
    }
    for (var j = 0u; j < 3u; j++) {
        var d = a[j][j];
        for (var k = 0u; k < j; k++) {
            d = d_sub(d, d_mul(low[j][k], low[j][k]));
        }
        if (!finite(d) || le(d, d_mul(params.misc.xy, d_abs(a[j][j]))) || le(d, D_ZERO)) {
            status[l] = 0u;
            return;
        }
        let root = d_sqrt(d);
        low[j][j] = root;
        for (var i = j + 1u; i < 3u; i++) {
            var v = a[i][j];
            for (var k = 0u; k < j; k++) {
                v = d_sub(v, d_mul(low[i][k], low[j][k]));
            }
            low[i][j] = d_div(v, root);
        }
    }
    // `inverse_from_cholesky`: a column at a time, forward then backward.
    for (var col = 0u; col < 3u; col++) {
        var x: array<F, 3>;
        for (var i = 0u; i < 3u; i++) {
            x[i] = D_ZERO;
        }
        x[col] = one();
        for (var i = 0u; i < 3u; i++) {
            var v = x[i];
            for (var k = 0u; k < i; k++) {
                v = d_sub(v, d_mul(low[i][k], x[k]));
            }
            x[i] = d_div(v, low[i][i]);
        }
        for (var step = 0u; step < 3u; step++) {
            let i = 2u - step;
            var v = x[i];
            for (var k = i + 1u; k < 3u; k++) {
                v = d_sub(v, d_mul(low[k][i], x[k]));
            }
            x[i] = d_div(v, low[i][i]);
        }
        for (var row = 0u; row < 3u; row++) {
            inv[l * 9u + row * 3u + col] = x[row];
        }
    }
    status[l] = 1u;
}

@compute @workgroup_size(64)
fn products(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let e = flat64(id, groups);
    if (e >= params.size.y) {
        return;
    }
    let l = edge_lm[e];
    for (var x = 0u; x < 6u; x++) {
        let h0 = edge_h[e * 18u + x * 3u];
        let h1 = edge_h[e * 18u + x * 3u + 1u];
        let h2 = edge_h[e * 18u + x * 3u + 2u];
        for (var c = 0u; c < 3u; c++) {
            ys[e * 18u + x * 3u + c] = d_add(
                d_add(d_mul(h0, inv[l * 9u + c]), d_mul(h1, inv[l * 9u + 3u + c])),
                d_mul(h2, inv[l * 9u + 6u + c]),
            );
        }
    }
}

// Slot 7: block offsets (blocks), list starts (blocks + 1), edges.
@compute @workgroup_size(64)
fn rhs_chains(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let t = flat64(id, groups);
    let blocks = params.size.z;
    if (t >= blocks * 6u) {
        return;
    }
    let b = t / 6u;
    let x = t % 6u;
    let at = rhs_lists[b] + x;
    let first = rhs_lists[blocks + b];
    let last = rhs_lists[blocks + b + 1u];
    var value = rhs[at];
    for (var k = first; k < last; k++) {
        let e = rhs_lists[2u * blocks + 1u + k];
        let l = edge_lm[e];
        let y = e * 18u + x * 3u;
        let g = l * LM_WORDS + 9u;
        let dot = d_add(
            d_add(d_mul(ys[y], lms[g]), d_mul(ys[y + 1u], lms[g + 1u])),
            d_mul(ys[y + 2u], lms[g + 2u]),
        );
        value = d_add(value, d_mul(sign(), dot));
    }
    rhs[at] = value;
}

// Slot 10: per touched value (value index, first contribution, count), then
// the contributions (pair, entry `x * 6 + c` of `Y_a H_b^T`) from
// `params.lists.x`.
@compute @workgroup_size(64)
fn value_chains(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let t = flat64(id, groups);
    if (t >= params.size.w) {
        return;
    }
    let at = value_lists[3u * t];
    let first = value_lists[3u * t + 1u];
    let count = value_lists[3u * t + 2u];
    var value = vals[at];
    for (var k = 0u; k < count; k++) {
        let word = 2u * (first + k);
        let pair = pairs[value_lists[params.lists.x + word]];
        let entry = value_lists[params.lists.x + word + 1u];
        let x = entry / 6u;
        let c = entry % 6u;
        let y = pair.x * 18u + x * 3u;
        let h = pair.y * 18u + c * 3u;
        let dot = d_add(
            d_add(d_mul(ys[y], edge_h[h]), d_mul(ys[y + 1u], edge_h[h + 1u])),
            d_mul(ys[y + 2u], edge_h[h + 2u]),
        );
        value = d_sub(value, d_mul(sign(), dot));
    }
    vals[at] = value;
}
