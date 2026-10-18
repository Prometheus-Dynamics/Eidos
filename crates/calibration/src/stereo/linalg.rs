//! Small dense helpers for the two-view solvers: 3-vectors, 3x3 matrices,
//! a symmetric eigensolver and the 3x3 SVD built on it, and the seedable
//! generator RANSAC samples with.

use crate::types::mat3_mul;
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub(crate) type Mat3 = [[f64; 3]; 3];

pub(crate) const IDENTITY: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

pub(crate) fn transpose(m: Mat3) -> Mat3 {
    core::array::from_fn(|i| core::array::from_fn(|j| m[j][i]))
}

pub(crate) fn mat_vec(m: Mat3, v: [f64; 3]) -> [f64; 3] {
    core::array::from_fn(|i| m[i][0] * v[0] + m[i][1] * v[1] + m[i][2] * v[2])
}

pub(crate) fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(crate) fn norm(v: [f64; 3]) -> f64 {
    dot(v, v).sqrt()
}

pub(crate) fn scale(v: [f64; 3], s: f64) -> [f64; 3] {
    [v[0] * s, v[1] * s, v[2] * s]
}

/// `[t]x`: the matrix with `[t]x v = t x v`.
pub(crate) fn skew(t: [f64; 3]) -> Mat3 {
    [[0.0, -t[2], t[1]], [t[2], 0.0, -t[0]], [-t[1], t[0], 0.0]]
}

pub(crate) fn det(m: Mat3) -> f64 {
    dot(m[0], cross(m[1], m[2]))
}

pub(crate) fn column(m: Mat3, j: usize) -> [f64; 3] {
    [m[0][j], m[1][j], m[2][j]]
}

fn from_columns(c: [[f64; 3]; 3]) -> Mat3 {
    core::array::from_fn(|i| core::array::from_fn(|j| c[j][i]))
}

pub(crate) fn frobenius(m: Mat3) -> f64 {
    m.iter().flatten().map(|v| v * v).sum::<f64>().sqrt()
}

pub(crate) fn finite(m: &Mat3) -> bool {
    m.iter().flatten().all(|v| v.is_finite())
}

/// Eigenvalues (descending) and eigenvectors (the matching columns) of a
/// symmetric 3x3 matrix, by cyclic Jacobi rotations.
pub(crate) fn symmetric_eigen(mut a: Mat3) -> ([f64; 3], Mat3) {
    let mut v = IDENTITY;
    let scale2 = frobenius(a).powi(2);
    for _ in 0..64 {
        let off = a[0][1] * a[0][1] + a[0][2] * a[0][2] + a[1][2] * a[1][2];
        if off <= 1e-32 * scale2 || off < 1e-300 {
            break;
        }
        for p in 0..3 {
            for q in p + 1..3 {
                if a[p][q].abs() < 1e-300 {
                    continue;
                }
                let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                let t = if theta >= 0.0 { 1.0 } else { -1.0 }
                    / (theta.abs() + (theta * theta + 1.0).sqrt());
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for k in 0..3 {
                    let akp = a[k][p];
                    let akq = a[k][q];
                    a[k][p] = c * akp - s * akq;
                    a[k][q] = s * akp + c * akq;
                }
                for k in 0..3 {
                    let apk = a[p][k];
                    let aqk = a[q][k];
                    a[p][k] = c * apk - s * aqk;
                    a[q][k] = s * apk + c * aqk;
                }
                for row in v.iter_mut() {
                    let vkp = row[p];
                    let vkq = row[q];
                    row[p] = c * vkp - s * vkq;
                    row[q] = s * vkp + c * vkq;
                }
            }
        }
    }
    let mut order = [0usize, 1, 2];
    order.sort_by(|&i, &j| a[j][j].total_cmp(&a[i][i]));
    let values = order.map(|i| a[i][i]);
    let vectors = from_columns(order.map(|i| column(v, i)));
    (values, vectors)
}

/// A unit vector orthogonal to the unit vector `u`.
fn any_orthogonal(u: [f64; 3]) -> [f64; 3] {
    let axis = if u[0].abs() <= u[1].abs() && u[0].abs() <= u[2].abs() {
        [1.0, 0.0, 0.0]
    } else if u[1].abs() <= u[2].abs() {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let c = cross(u, axis);
    scale(c, 1.0 / norm(c))
}

/// `a = U diag(s) V^T` with `s` descending and non-negative and `U`, `V`
/// orthogonal (either may have determinant -1). `V` and `s` come from the
/// eigen decomposition of `a^T a`; a left vector whose singular value is
/// negligible is completed orthogonally, so rank-deficient input (a
/// fundamental or essential matrix) still gives an orthogonal `U`.
pub(crate) fn svd3(a: Mat3) -> (Mat3, [f64; 3], Mat3) {
    let (values, v) = symmetric_eigen(mat3_mul(transpose(a), a));
    let s = values.map(|l| l.max(0.0).sqrt());
    let tolerance = s[0] * 1e-10;
    let left = |j: usize| -> Option<[f64; 3]> {
        if s[j] <= tolerance || s[j] < 1e-300 {
            return None;
        }
        Some(scale(mat_vec(a, column(v, j)), 1.0 / s[j]))
    };
    let u0 = left(0).unwrap_or([1.0, 0.0, 0.0]);
    let u0 = scale(u0, 1.0 / norm(u0));
    let u1 = match left(1) {
        Some(raw) => {
            let r = [
                raw[0] - dot(raw, u0) * u0[0],
                raw[1] - dot(raw, u0) * u0[1],
                raw[2] - dot(raw, u0) * u0[2],
            ];
            let n = norm(r);
            if n > 1e-12 {
                scale(r, 1.0 / n)
            } else {
                any_orthogonal(u0)
            }
        }
        None => any_orthogonal(u0),
    };
    let mut u2 = cross(u0, u1);
    if let Some(raw) = left(2)
        && dot(raw, u2) < 0.0
    {
        u2 = scale(u2, -1.0);
    }
    (from_columns([u0, u1, u2]), s, v)
}

/// `U diag(s) V^T`.
pub(crate) fn compose_svd(u: Mat3, s: [f64; 3], v: Mat3) -> Mat3 {
    core::array::from_fn(|i| {
        core::array::from_fn(|j| (0..3).map(|k| u[i][k] * s[k] * v[j][k]).sum())
    })
}

/// xorshift64* with a SplitMix64-scrambled seed: the deterministic,
/// seedable generator behind every RANSAC loop here.
pub(crate) struct SampleRng(u64);

impl SampleRng {
    pub(crate) fn new(seed: u64) -> Self {
        let mut z = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        Self(if z == 0 { 0x2545_f491_4f6c_dd1d } else { z })
    }

    pub(crate) fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    /// A uniform index below `n` (`n > 0`).
    pub(crate) fn below(&mut self, n: usize) -> usize {
        ((u128::from(self.next_u64()) * n as u128) >> 64) as usize
    }

    /// `K` distinct indices below `n` (`n >= K`).
    pub(crate) fn distinct<const K: usize>(&mut self, n: usize) -> [usize; K] {
        let mut out = [0usize; K];
        let mut filled = 0;
        while filled < K {
            let candidate = self.below(n);
            if !out[..filled].contains(&candidate) {
                out[filled] = candidate;
                filled += 1;
            }
        }
        out
    }
}

/// OpenCV's `RANSACUpdateNumIters`: the iterations that find an all-inlier
/// sample of `sample_size` with probability `confidence` when a fraction
/// `outlier_ratio` of the points are outliers, capped at `max_iterations`.
pub(crate) fn ransac_iterations(
    confidence: f64,
    outlier_ratio: f64,
    sample_size: i32,
    max_iterations: usize,
) -> usize {
    let num = (1.0 - confidence).max(f64::MIN_POSITIVE);
    let denom = 1.0 - (1.0 - outlier_ratio).powi(sample_size);
    if denom < f64::MIN_POSITIVE {
        return 0;
    }
    let (num, denom) = (num.ln(), denom.ln());
    if denom >= 0.0 || -num >= max_iterations as f64 * -denom {
        max_iterations
    } else {
        (num / denom).round() as usize
    }
}
