//! Distances from one descriptor to a set: Hamming over packed 64-bit
//! words (popcount), and L2 over `f32` rows.
//!
//! The Hamming kernels are integer counts, identical on every backend. The
//! L2 sum has a fixed order on every backend: element `i` goes to partial
//! sum `i % 8`, and the eight partials combine as
//! `((s0 + s4) + (s2 + s6)) + ((s1 + s5) + (s3 + s7))`, so an 8-lane (or
//! two 4-lane) vector accumulation is the scalar loop exactly.

use crate::route::{self, Route};
use eidos_core::CvBackendKind;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
mod armv7;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
#[cfg(feature = "simd")]
mod simd;
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86;

/// The two nearest four-word rows of `train` to `query` on the route's vector
/// backend, with the backend that counted; `None` where the route has none
/// (the caller then counts every distance).
pub(crate) fn top2_words4(
    route: Route,
    query: &[u64],
    train: &[u64],
) -> Option<([(u32, u32); 2], CvBackendKind)> {
    match route {
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        Route::X86 => x86::top2_words4(query, train),
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => Some((neon::top2_words4(query, train), CvBackendKind::Neon)),
        // Zbb's scalar `cpop` (eidos labels have no Zbb tier).
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        Route::Rvv => rvv::top2_words4(query, train).map(|t| (t, CvBackendKind::Rvv)),
        #[allow(unreachable_patterns)]
        _ => {
            let _ = (query, train);
            None
        }
    }
}

/// The single nearest four-word row of `train` to `query`, returning
/// `((distance, row), backend)`, or `None` when the route has no fused kernel
/// (falls back to `hamming_to_all` + `first_min`).
pub(crate) fn top1_words4(
    route: Route,
    query: &[u64],
    train: &[u64],
) -> Option<((u32, u32), CvBackendKind)> {
    match route {
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        Route::X86 => x86::top1_words4(query, train),
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => Some((neon::top1_words4(query, train), CvBackendKind::Neon)),
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        Route::Rvv => rvv::top2_words4(query, train).map(|t| (t[0], CvBackendKind::Rvv)),
        Route::Scalar => {
            let q: [u64; 4] = query.try_into().ok()?;
            let mut best = (u32::MAX, u32::MAX);
            for (row, t) in train.chunks_exact(4).enumerate() {
                let d = popcount4([q[0] ^ t[0], q[1] ^ t[1], q[2] ^ t[2], q[3] ^ t[3]]);
                if d < best.0 {
                    best = (d, row as u32);
                }
            }
            Some((best, CvBackendKind::Scalar))
        }
        #[allow(unreachable_patterns)]
        _ => {
            let _ = (query, train);
            None
        }
    }
}

/// Hamming distances from `query` (`words` 64-bit words) to every row of
/// `train` into `out` (one per row). Returns the backend that counted.
pub(crate) fn hamming_to_all(
    query: &[u64],
    train: &[u64],
    out: &mut [u32],
    route: Route,
) -> CvBackendKind {
    let words = query.len();
    let (done, backend) = match route {
        Route::Scalar => (0, CvBackendKind::Scalar),
        #[cfg(feature = "simd")]
        Route::Simd => (
            simd::hamming_to_all(query, train, out),
            route::portable_simd_backend(),
        ),
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        Route::Rvv => (rvv::hamming_to_all(query, train, out), CvBackendKind::Rvv),
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        Route::X86 => x86::hamming_to_all(query, train, out),
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => (neon::hamming_to_all(query, train, out), CvBackendKind::Neon),
        #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
        Route::Armv7 => (
            armv7::hamming_to_all(query, train, out),
            CvBackendKind::NeonArmv7,
        ),
    };
    if words == 4 {
        let q: [u64; 4] = query.try_into().expect("4 words");
        for (row, distance) in out.iter_mut().enumerate().skip(done) {
            let t = &train[row * 4..row * 4 + 4];
            *distance = popcount4([q[0] ^ t[0], q[1] ^ t[1], q[2] ^ t[2], q[3] ^ t[3]]);
        }
    } else {
        for (row, distance) in out.iter_mut().enumerate().skip(done) {
            *distance = hamming_scalar(query, &train[row * words..(row + 1) * words]);
        }
    }
    if done > 0 {
        route::note(backend, done);
    }
    route::note(CvBackendKind::Scalar, out.len() - done);
    if done * 2 > out.len() {
        backend
    } else {
        CvBackendKind::Scalar
    }
}

/// The set bits of four words (one ORB descriptor's difference). Where the
/// target has a popcount instruction (AArch64's `cnt`, x86's `popcnt`) that
/// is `count_ones` per word; elsewhere the four are counted together: each
/// word's bit pairs and nibbles as in a SWAR popcount, the four words'
/// nibble counts summed before the bytes (no field overflows), and the
/// bytes summed in 16-bit lanes (the total can be 256).
#[inline(always)]
pub(crate) fn popcount4(x: [u64; 4]) -> u32 {
    if cfg!(any(target_arch = "aarch64", target_feature = "popcnt")) {
        return x[0].count_ones() + x[1].count_ones() + x[2].count_ones() + x[3].count_ones();
    }
    const M1: u64 = 0x5555_5555_5555_5555;
    const M2: u64 = 0x3333_3333_3333_3333;
    const M4: u64 = 0x0f0f_0f0f_0f0f_0f0f;
    const M8: u64 = 0x00ff_00ff_00ff_00ff;
    let nibbles = x.map(|w| {
        let w = w - ((w >> 1) & M1);
        (w & M2) + ((w >> 2) & M2)
    });
    // Nibbles of at most 4 each: two words' sums stay under 16.
    let (a, b) = (nibbles[0] + nibbles[1], nibbles[2] + nibbles[3]);
    let bytes = ((a & M4) + ((a >> 4) & M4)) + ((b & M4) + ((b >> 4) & M4));
    let halves = (bytes & M8) + ((bytes >> 8) & M8);
    (halves.wrapping_mul(0x0001_0001_0001_0001) >> 48) as u32
}

#[inline]
pub(crate) fn hamming_scalar(a: &[u64], b: &[u64]) -> u32 {
    a.iter().zip(b).map(|(x, y)| (x ^ y).count_ones()).sum()
}

/// L2 distances (`sqrt` of the summed squares) from `query` to every
/// `dims`-value row of `train` into `out`.
pub(crate) fn l2_to_all(
    query: &[f32],
    train: &[f32],
    out: &mut [f32],
    route: Route,
) -> CvBackendKind {
    let dims = query.len();
    let (done, backend) = match route {
        Route::Scalar => (0, CvBackendKind::Scalar),
        #[cfg(feature = "simd")]
        Route::Simd => (
            simd::l2_to_all(query, train, out),
            route::portable_simd_backend(),
        ),
        // L2 on rvv: the portable kernel (its partial order is the scalar
        // one; an RVV form is a later port).
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        Route::Rvv => (
            simd::l2_to_all(query, train, out),
            route::portable_simd_backend(),
        ),
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        Route::X86 => x86::l2_to_all(query, train, out),
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => (neon::l2_to_all(query, train, out), CvBackendKind::Neon),
        // L2 keeps the route this build had before the ARMv7 one: ARMv7
        // NEON's f32 lanes flush denormals to zero, where the scalar sum
        // keeps them.
        #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
        Route::Armv7 => return l2_to_all(query, train, out, Route::armv7_fallback()),
    };
    for (row, distance) in out.iter_mut().enumerate().skip(done) {
        *distance = l2_squared_scalar(query, &train[row * dims..(row + 1) * dims]).sqrt();
    }
    if done > 0 {
        route::note(backend, done);
    }
    route::note(CvBackendKind::Scalar, out.len() - done);
    if done * 2 > out.len() {
        backend
    } else {
        CvBackendKind::Scalar
    }
}

/// The summed squared differences in the fixed 8-partial order.
pub(crate) fn l2_squared_scalar(a: &[f32], b: &[f32]) -> f32 {
    let mut s = [0.0f32; 8];
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        let d = x - y;
        s[i % 8] += d * d;
    }
    combine8(s)
}

#[inline]
pub(crate) fn combine8(s: [f32; 8]) -> f32 {
    ((s[0] + s[4]) + (s[2] + s[6])) + ((s[1] + s[5]) + (s[3] + s[7]))
}
