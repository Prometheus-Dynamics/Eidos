//! The corner-response row kernels on portable vectors (`wide`): 8-lane
//! `f32` derivatives, 4-lane `f64` column sums, in the scalar order.

#[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
use super::{CornerMeasure, respond_lanes};
use wide::f32x8;
#[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
use wide::f64x4;

/// Derivative products of the interior columns `1..end` in blocks of 8;
/// returns `end`.
pub(crate) fn cov_row(rows: [&[u8]; 3], scale: f32, outputs: [&mut [f32]; 3]) -> usize {
    let width = rows[1].len();
    let [cxx, cxy, cyy] = outputs;
    let (s1, s2) = (f32x8::splat(scale), f32x8::splat(scale * 2.0));
    let f = |row: &[u8], x: usize| f32x8::new(core::array::from_fn(|i| f32::from(row[x + i])));
    let diff = |row: &[u8], x: usize| {
        core::array::from_fn::<i32, 8, _>(|i| i32::from(row[x + 1 + i]) - i32::from(row[x - 1 + i]))
    };
    let mut x = 1;
    while x + 8 < width {
        let (d0, d1, d2) = (diff(rows[0], x), diff(rows[1], x), diff(rows[2], x));
        let outer = f32x8::new(core::array::from_fn(|i| (d0[i] + d2[i]) as f32));
        let centre = f32x8::new(core::array::from_fn(|i| d1[i] as f32));
        let dx = outer * s1 + centre * s2;
        let scaled = |row: &[u8]| (f(row, x - 1) * s1 + f(row, x) * s2) + f(row, x + 1) * s1;
        let dy = scaled(rows[2]) - scaled(rows[0]);
        cxx[x..x + 8].copy_from_slice(&(dx * dx).to_array());
        cxy[x..x + 8].copy_from_slice(&(dx * dy).to_array());
        cyy[x..x + 8].copy_from_slice(&(dy * dy).to_array());
        x += 8;
    }
    x
}

/// Column sums and responses for the first whole blocks of 4 columns.
/// Under the cfg of its one caller, `super::column_response`.
#[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
pub(crate) fn column_response(
    sums: [&mut [f64]; 3],
    added: [&[f64]; 3],
    removed: [&[f64]; 3],
    measure: CornerMeasure,
    dst: &mut [f32],
) -> usize {
    let load = |v: &[f64], x: usize| f64x4::new(v[x..x + 4].try_into().expect("4 lanes"));
    let [sxx, sxy, syy] = sums;
    let mut x = 0;
    while x + 4 <= dst.len() {
        let a = load(sxx, x) + load(added[0], x);
        let b = load(sxy, x) + load(added[1], x);
        let c = load(syy, x) + load(added[2], x);
        let narrow = |v: f64x4| v.to_array().map(|e| e as f32);
        dst[x..x + 4].copy_from_slice(&respond_lanes(narrow(a), narrow(b), narrow(c), measure));
        sxx[x..x + 4].copy_from_slice(&(a - load(removed[0], x)).to_array());
        sxy[x..x + 4].copy_from_slice(&(b - load(removed[1], x)).to_array());
        syy[x..x + 4].copy_from_slice(&(c - load(removed[2], x)).to_array());
        x += 4;
    }
    x
}
