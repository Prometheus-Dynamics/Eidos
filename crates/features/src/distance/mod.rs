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

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(feature = "simd")]
mod simd;
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86;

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
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        Route::X86 => x86::hamming_to_all(query, train, out),
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => (neon::hamming_to_all(query, train, out), CvBackendKind::Neon),
    };
    for (row, distance) in out.iter_mut().enumerate().skip(done) {
        *distance = hamming_scalar(query, &train[row * words..(row + 1) * words]);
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
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        Route::X86 => x86::l2_to_all(query, train, out),
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => (neon::l2_to_all(query, train, out), CvBackendKind::Neon),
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
