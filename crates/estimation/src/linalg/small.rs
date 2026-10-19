//! Small dense matrices: fixed-size Cholesky for information matrices, and
//! in-place Cholesky on row-major slices for the diagonal blocks of the
//! sparse factorization.

#[allow(unused_imports)]
use eidos_core::prelude::*;

/// The lower Cholesky factor `L` (`A = L L^T`) of a symmetric positive
/// definite matrix, reading its lower triangle; `None` when `A` is not
/// positive definite to working precision.
pub(crate) fn cholesky_lower<const N: usize>(a: [[f64; N]; N]) -> Option<[[f64; N]; N]> {
    let mut l = [[0.0; N]; N];
    for j in 0..N {
        let mut d = a[j][j];
        for k in 0..j {
            d -= l[j][k] * l[j][k];
        }
        if !d.is_finite() || d <= 1e-14 * a[j][j].abs() || d <= 0.0 {
            return None;
        }
        let d = d.sqrt();
        l[j][j] = d;
        for i in j + 1..N {
            let mut v = a[i][j];
            for k in 0..j {
                v -= l[i][k] * l[j][k];
            }
            l[i][j] = v / d;
        }
    }
    Some(l)
}

/// `A^-1` from `A`'s lower Cholesky factor.
pub(crate) fn inverse_from_cholesky<const N: usize>(l: &[[f64; N]; N]) -> [[f64; N]; N] {
    let mut out = [[0.0; N]; N];
    for col in 0..N {
        let mut x = [0.0; N];
        x[col] = 1.0;
        forward_fixed(l, &mut x);
        backward_fixed(l, &mut x);
        for row in 0..N {
            out[row][col] = x[row];
        }
    }
    out
}

/// The square-root information `W = L^T` of an information matrix
/// `A = L L^T`, so that `|W r|^2 = r^T A r`; `None` when `A` is not
/// positive definite.
pub(crate) fn sqrt_information<const N: usize>(a: [[f64; N]; N]) -> Option<[[f64; N]; N]> {
    let l = cholesky_lower(a)?;
    let mut w = [[0.0; N]; N];
    for i in 0..N {
        for j in 0..N {
            w[i][j] = l[j][i];
        }
    }
    Some(w)
}

fn forward_fixed<const N: usize>(l: &[[f64; N]; N], x: &mut [f64; N]) {
    for i in 0..N {
        let mut v = x[i];
        for k in 0..i {
            v -= l[i][k] * x[k];
        }
        x[i] = v / l[i][i];
    }
}

fn backward_fixed<const N: usize>(l: &[[f64; N]; N], x: &mut [f64; N]) {
    for i in (0..N).rev() {
        let mut v = x[i];
        for k in i + 1..N {
            v -= l[k][i] * x[k];
        }
        x[i] = v / l[i][i];
    }
}

/// In-place lower Cholesky of the row-major `n x n` matrix `a` (the upper
/// triangle is left as it was). A pivot that is not positive, or falls to
/// `1e-13` of its `reference` diagonal value (the matrix's own diagonal
/// before elimination), fails: the matrix is singular to working precision.
pub(crate) fn cholesky_in_place(a: &mut [f64], n: usize, reference: &[f64]) -> bool {
    for j in 0..n {
        let mut d = a[j * n + j];
        for k in 0..j {
            d -= a[j * n + k] * a[j * n + k];
        }
        if !d.is_finite() || d <= 0.0 || d <= 1e-13 * reference[j].abs() {
            return false;
        }
        let d = d.sqrt();
        a[j * n + j] = d;
        for i in j + 1..n {
            let mut v = a[i * n + j];
            for k in 0..j {
                v -= a[i * n + k] * a[j * n + k];
            }
            a[i * n + j] = v / d;
        }
    }
    true
}

/// Solves `L x = b` in place for the lower factor of [`cholesky_in_place`].
pub(crate) fn forward_in_place(l: &[f64], n: usize, x: &mut [f64]) {
    for i in 0..n {
        let mut v = x[i];
        for k in 0..i {
            v -= l[i * n + k] * x[k];
        }
        x[i] = v / l[i * n + i];
    }
}

/// Solves `L^T x = b` in place.
pub(crate) fn backward_in_place(l: &[f64], n: usize, x: &mut [f64]) {
    for i in (0..n).rev() {
        let mut v = x[i];
        for k in i + 1..n {
            v -= l[k * n + i] * x[k];
        }
        x[i] = v / l[i * n + i];
    }
}
