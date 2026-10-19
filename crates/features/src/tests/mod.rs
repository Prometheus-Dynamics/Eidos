mod backends;
mod corners;
mod fast;
mod matching;
mod orb;
mod repeatability;
mod scene;

pub(crate) fn hex_f32(text: &str) -> f32 {
    f32::from_bits(u32::from_str_radix(text, 16).unwrap())
}

/// Distance in units in the last place between two finite floats.
pub(crate) fn ulps(a: f32, b: f32) -> u32 {
    let key = |v: f32| {
        let bits = v.to_bits() as i32;
        if bits < 0 { i32::MIN - bits } else { bits }
    };
    key(a).abs_diff(key(b))
}
