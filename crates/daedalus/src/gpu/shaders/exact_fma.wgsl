// Exact f32 fused multiply-add: `exact_fma(a, b, c)` is `a.mul_add(b, c)` of
// the CPU, rounded once, on hardware whose `fma` need not be fused (WGSL's
// is not). After Boldo and Melquiond, "Emulation of FMA and correctly
// rounded sums: proved algorithms using rounding to odd" (2008): the exact
// product (exact.wgsl's Dekker product) and c are summed as an unevaluated
// pair, the lower half reduced to one float by rounding to odd, which keeps
// the sticky information the final rounded add needs. Needs the magnitudes
// of exact_product; the host and shaders keep to them. Every entry that
// calls this sets `exact_zero` first (exact.wgsl).

fn exact_two_sum(a: f32, b: f32) -> vec2<f32> {
    let s = (a + b) + exact_zero;
    let bb = (s - a) + exact_zero;
    let e = ((a - ((s - bb) + exact_zero)) + exact_zero) + ((b - bb) + exact_zero);
    return vec2<f32>(s, e);
}

fn exact_fma(a: f32, b: f32, c: f32) -> f32 {
    let u = exact_product(a, b);
    let t = exact_two_sum(c, u.y);
    let v = exact_two_sum(u.x, t.x);
    // Round to odd of t.y + v.y.
    let r = exact_two_sum(t.y, v.y);
    var z = r.x;
    if (r.y != 0.0 && (bitcast<u32>(z) & 1u) == 0u) {
        let bits = bitcast<u32>(z);
        let up = (r.y > 0.0) == (z > 0.0);
        z = bitcast<f32>(select(bits - 1u, bits + 1u, up));
    }
    return (v.x + z) + exact_zero;
}
