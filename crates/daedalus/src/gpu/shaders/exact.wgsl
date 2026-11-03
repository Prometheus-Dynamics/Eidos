// Exact f32: the CPU's unfused IEEE f32 arithmetic in a GPU kernel, so a
// float kernel can equal its CPU path bit for bit (`gpu::EXACT_WGSL`; see
// docs/gpu.md, "Exact f32 arithmetic").
//
// - `exact_mul(a, b)` is `a * b` rounded on its own. WGSL lets a driver
//   contract a multiply and a following add into one fused multiply-add
//   (radeon does), which skips the product's rounding. Here the product is
//   followed by an add of `exact_zero`, a private copy of a uniform that
//   holds 0.0: a driver can only fuse the product into that add, and a fused
//   multiply-add of a zero rounds the product once, as a multiply does.
//   (The only difference: a product of -0 comes out +0.)
// - `exact_div(a, b)` and `exact_sqrt(a)` are correctly rounded where the
//   driver's division and square root are within an ulp or two (WGSL allows
//   2.5 ulp for division): one correction from the residual, which `fma`
//   computes exactly when the driver's `fma` is fused. The first estimate
//   goes through `exact_zero` too, or a compiler may cancel `(a / b) * b`
//   against `a` (radeon did: without it, 16 % of quotients and square
//   roots stayed an ulp off).
//
// Every entry point that calls these sets `exact_zero` first, from a uniform
// field the host fills with 0.0 (a value the compiler cannot see).

var<private> exact_zero: f32;

fn exact_mul(a: f32, b: f32) -> f32 {
    return a * b + exact_zero;
}

fn exact_div(a: f32, b: f32) -> f32 {
    let q = a / b + exact_zero;
    let r = fma(-q, b, a);
    return fma(r, 1.0 / b, q);
}

fn exact_sqrt(a: f32) -> f32 {
    let s = sqrt(a) + exact_zero;
    if (s == 0.0) {
        return s;
    }
    return fma(fma(-s, s, a), 0.5 / s, s);
}
