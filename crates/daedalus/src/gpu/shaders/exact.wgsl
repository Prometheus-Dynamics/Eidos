// Exact f32: the CPU's unfused IEEE f32 arithmetic in a GPU kernel, so a
// float kernel can equal its CPU path bit for bit (`gpu::EXACT_WGSL`; see
// docs/gpu.md, "Exact f32 arithmetic").
//
// - `exact_keep(x)` is `x` through an integer OR with the bits of
//   `exact_zero`, a private copy of a uniform that holds 0.0. The compiler
//   cannot see through it, so `x` is rounded on its own: no later operation
//   is fused with it (WGSL lets a driver contract a multiply and an add into
//   one fused multiply-add) or reassociated across it. An add of
//   `exact_zero`, the earlier form, was not enough: radeon's compiler saw
//   through it inside larger kernels (remap, warp and colour kernels an
//   ulp off), and NVIDIA's rewrote the residual chains so that 12 % of
//   quotients and 20 % of square roots stayed an ulp off.
// - `exact_mul(a, b)` is `a * b` rounded on its own (a -0 product stays -0),
//   its operands kept too: NVIDIA's compiler otherwise distributes a
//   constant factor over an operand's sum (`60 * (q + 4)` as `60 q + 240`).
//   `exact_div` and `exact_sqrt` keep their operands likewise.
// - `exact_div(a, b)` and `exact_sqrt(a)` are correctly rounded where the
//   driver's division and square root are within an ulp or two (WGSL allows
//   2.5 ulp for division): one correction from the residual, which
//   `exact_product` computes exactly from rounded adds and multiplies, so
//   the result does not depend on the driver's `fma` being fused (WGSL's
//   need not be, and hardware without a fused multiply-add has none). The
//   estimates go through `exact_keep` too, or a compiler may cancel
//   `(a / b) * b` against `a`.
//
// The residual needs magnitudes of about 2^-70 to 2^110, so that the split
// neither overflows nor loses its low halves to the denormal range.
//
// Every entry point that calls these sets `exact_zero` first, from a uniform
// field the host fills with 0.0 (a value the compiler cannot see).

var<private> exact_zero: f32;

// `x`, through an integer OR with the bits of `exact_zero` (0): the
// compiler cannot see through it, so `x` is rounded on its own and no
// later operation is fused or reassociated with the ones before it.
fn exact_keep(x: f32) -> f32 {
    return bitcast<f32>(bitcast<u32>(x) | bitcast<u32>(exact_zero));
}

fn exact_mul(a: f32, b: f32) -> f32 {
    return exact_keep(exact_keep(a) * exact_keep(b));
}

// Veltkamp's split: (high, low) halves of 12 bits each, high + low == a.
fn exact_split(a: f32) -> vec2<f32> {
    let c = exact_mul(4097.0, a);
    let high = c - exact_keep(c - a);
    return vec2<f32>(high, a - high);
}

// Dekker's product: (p, e), p the rounded a * b and p + e == a * b exactly.
fn exact_product(a: f32, b: f32) -> vec2<f32> {
    let p = exact_mul(a, b);
    let x = exact_split(a);
    let y = exact_split(b);
    let e0 = exact_keep(exact_mul(x.x, y.x) - p);
    let e1 = exact_keep(e0 + exact_mul(x.x, y.y));
    let e2 = exact_keep(e1 + exact_mul(x.y, y.x));
    return vec2<f32>(p, e2 + exact_mul(x.y, y.y));
}

fn exact_div(a_in: f32, b_in: f32) -> f32 {
    let a = exact_keep(a_in);
    let b = exact_keep(b_in);
    let q = exact_keep(a / b);
    let p = exact_product(q, b);
    let r = exact_keep(exact_keep(a - p.x) - p.y);
    return exact_keep(exact_mul(r, exact_keep(1.0 / b)) + q);
}

fn exact_sqrt(a_in: f32) -> f32 {
    let a = exact_keep(a_in);
    let s = exact_keep(sqrt(a));
    if (s == 0.0) {
        return s;
    }
    let p = exact_product(s, s);
    let r = exact_keep(exact_keep(a - p.x) - p.y);
    return exact_keep(exact_mul(r, exact_keep(0.5 / s)) + s);
}
