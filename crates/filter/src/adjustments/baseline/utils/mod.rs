#[allow(unused_imports)]
use eidos_core::prelude::*;
pub(crate) fn prepare_gaussian_integer_kernel(radius: usize, weights: &mut Vec<u32>) {
    if radius == 0 {
        weights.clear();
        weights.push(1);
        return;
    }
    let order = radius.saturating_mul(2);
    weights.clear();
    weights.reserve(order.saturating_add(1));
    let mut value = 1u32;
    weights.push(value);
    for k in 1..=order {
        let numerator = order.saturating_sub(k).saturating_add(1) as u32;
        value = value.saturating_mul(numerator) / k as u32;
        weights.push(value.max(1));
    }
}
