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
//   2.5 ulp for division): one correction from the residual, which
//   `exact_product` computes exactly from rounded adds and multiplies, so
//   the result does not depend on the driver's `fma` being fused (WGSL's
//   need not be, and hardware without a fused multiply-add has none). The
//   estimates go through `exact_zero` too, or a compiler may cancel
//   `(a / b) * b` against `a` (radeon did: without it, 16 % of quotients
//   and square roots stayed an ulp off).
//
// The residual needs magnitudes of about 2^-70 to 2^110, so that the split
// neither overflows nor loses its low halves to the denormal range.
//
// Every entry point that calls these sets `exact_zero` first, from a uniform
// field the host fills with 0.0 (a value the compiler cannot see).

var<private> exact_zero: f32;

fn exact_mul(a: f32, b: f32) -> f32 {
    return a * b + exact_zero;
}

// Veltkamp's split: (high, low) halves of 12 bits each, high + low == a.
fn exact_split(a: f32) -> vec2<f32> {
    let c = exact_mul(4097.0, a);
    let high = c - ((c - a) + exact_zero);
    return vec2<f32>(high, a - high);
}

// Dekker's product: (p, e), p the rounded a * b and p + e == a * b exactly.
fn exact_product(a: f32, b: f32) -> vec2<f32> {
    let p = exact_mul(a, b);
    let x = exact_split(a);
    let y = exact_split(b);
    let e0 = (exact_mul(x.x, y.x) - p) + exact_zero;
    let e1 = (e0 + exact_mul(x.x, y.y)) + exact_zero;
    let e2 = (e1 + exact_mul(x.y, y.x)) + exact_zero;
    return vec2<f32>(p, e2 + exact_mul(x.y, y.y));
}

fn exact_div(a: f32, b: f32) -> f32 {
    let q = a / b + exact_zero;
    let p = exact_product(q, b);
    let r = ((a - p.x) + exact_zero) - p.y;
    return exact_mul(r, 1.0 / b) + q;
}

fn exact_sqrt(a: f32) -> f32 {
    let s = sqrt(a) + exact_zero;
    if (s == 0.0) {
        return s;
    }
    let p = exact_product(s, s);
    let r = ((a - p.x) + exact_zero) - p.y;
    return exact_mul(r, 0.5 / s) + s;
}
