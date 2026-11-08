// The wide-integer and soft-f64 operations of wide.wgsl over pairs of
// inputs, so tests/backend_conformance.rs can hold them to the CPU's u64
// and f64 arithmetic: per pair (a, b) of f64 bits, a + b, a - b, a * b,
// a / b, sqrt(|a|), a < b, the u64 a as f64 and as f32, and the u32 low
// word of a as f32.

struct Params {
    pairs: u32,
    _pad0: u32,
    _pad1: u32,
    _pad2: u32,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> lhs: array<vec2<u32>>;
@group(0) @binding(2) var<storage, read> rhs: array<vec2<u32>>;
@group(0) @binding(3) var<storage, read_write> out: array<vec2<u32>>;

const WIDE_CHECK_OPS: u32 = 9u;

@compute @workgroup_size(64)
fn wide_check(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if (i >= params.pairs) {
        return;
    }
    let a = lhs[i];
    let b = rhs[i];
    let o = i * WIDE_CHECK_OPS;
    out[o] = d_add(a, b);
    out[o + 1u] = d_sub(a, b);
    out[o + 2u] = d_mul(a, b);
    out[o + 3u] = d_div(a, b);
    out[o + 4u] = d_sqrt(d_abs(a));
    out[o + 5u] = vec2<u32>(select(0u, 1u, d_lt(a, b)), 0u);
    out[o + 6u] = d_from_u64(a);
    out[o + 7u] = vec2<u32>(bitcast<u32>(u64_to_f32(a)), 0u);
    out[o + 8u] = vec2<u32>(bitcast<u32>(u32_to_f32(a.x)), 0u);
}
