//! Descriptor distances on portable vectors (`wide`): a SWAR popcount over
//! 4-word groups and 8-lane `f32` L2 sums.

use super::combine8;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use wide::{f32x8, u64x4};

fn popcount(x: u64x4) -> u64x4 {
    let m1 = u64x4::splat(0x5555_5555_5555_5555);
    let m2 = u64x4::splat(0x3333_3333_3333_3333);
    let m4 = u64x4::splat(0x0f0f_0f0f_0f0f_0f0f);
    let x = x - ((x >> 1) & m1);
    let x = (x & m2) + ((x >> 2) & m2);
    let x = (x + (x >> 4)) & m4;
    let x = x + (x >> 8);
    let x = x + (x >> 16);
    let x = x + (x >> 32);
    x & u64x4::splat(0x7f)
}

/// Hamming distances of every row when rows are whole 4-word groups;
/// returns the rows it counted.
pub(crate) fn hamming_to_all(query: &[u64], train: &[u64], out: &mut [u32]) -> usize {
    let words = query.len();
    if !words.is_multiple_of(4) {
        return 0;
    }
    let group = |words: &[u64]| u64x4::new(words.try_into().expect("4 words"));
    for (row, distance) in out.iter_mut().enumerate() {
        let t = &train[row * words..(row + 1) * words];
        let mut counts = u64x4::ZERO;
        for (qc, tc) in query.chunks_exact(4).zip(t.chunks_exact(4)) {
            counts += popcount(group(qc) ^ group(tc));
        }
        *distance = counts.to_array().iter().sum::<u64>() as u32;
    }
    out.len()
}

/// L2 distances with lane `j` summing elements `i % 8 == j`.
pub(crate) fn l2_to_all(query: &[f32], train: &[f32], out: &mut [f32]) -> usize {
    let dims = query.len();
    let lanes = |v: &[f32], i: usize| {
        f32x8::new(core::array::from_fn(|j| {
            v.get(i + j).copied().unwrap_or(0.0)
        }))
    };
    for (row, distance) in out.iter_mut().enumerate() {
        let t = &train[row * dims..(row + 1) * dims];
        let mut s = f32x8::ZERO;
        let mut i = 0;
        while i < dims {
            let d = lanes(query, i) - lanes(t, i);
            s += d * d;
            i += 8;
        }
        *distance = combine8(s.to_array()).sqrt();
    }
    out.len()
}
