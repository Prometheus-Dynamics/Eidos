//! The block-sparse Cholesky against a dense elimination.

use super::Rng;
use crate::linalg::Ordering;
use crate::linalg::block::BlockCholesky;
use crate::linalg::small::{cholesky_lower, inverse_from_cholesky, sqrt_information};

/// A random block-sparse SPD matrix: `sum J^T J` over random 2-block
/// "factors" plus a small ridge, in dense row-major form.
fn random_problem(
    rng: &mut Rng,
    dims: &[usize],
    edges: &[(usize, usize)],
) -> (Vec<f64>, usize, Vec<usize>) {
    let mut offsets = Vec::new();
    let mut n = 0;
    for &d in dims {
        offsets.push(n);
        n += d;
    }
    let mut a = vec![0.0; n * n];
    let mut add_factor = |rng: &mut Rng, vars: &[usize]| {
        let rows = 6;
        let cols: Vec<(usize, usize)> = vars
            .iter()
            .flat_map(|&v| (0..dims[v]).map(move |k| (v, k)))
            .collect();
        let j: Vec<f64> = (0..rows * cols.len()).map(|_| rng.normal()).collect();
        for (x, &(vx, kx)) in cols.iter().enumerate() {
            for (y, &(vy, ky)) in cols.iter().enumerate() {
                let mut s = 0.0;
                for r in 0..rows {
                    s += j[r * cols.len() + x] * j[r * cols.len() + y];
                }
                a[(offsets[vx] + kx) * n + offsets[vy] + ky] += s;
            }
        }
    };
    for &(i, k) in edges {
        add_factor(rng, &[i, k]);
    }
    for v in 0..dims.len() {
        add_factor(rng, &[v]);
    }
    (a, n, offsets)
}

fn dense_solve(a: &[f64], n: usize, b: &[f64]) -> Vec<f64> {
    let mut m = a.to_vec();
    let mut x = b.to_vec();
    for p in 0..n {
        let pivot = (p..n)
            .max_by(|&i, &j| m[i * n + p].abs().total_cmp(&m[j * n + p].abs()))
            .unwrap();
        for c in 0..n {
            m.swap(p * n + c, pivot * n + c);
        }
        x.swap(p, pivot);
        for r in p + 1..n {
            let f = m[r * n + p] / m[p * n + p];
            for c in p..n {
                m[r * n + c] -= f * m[p * n + c];
            }
            x[r] -= f * x[p];
        }
    }
    for r in (0..n).rev() {
        let mut s = x[r];
        for c in r + 1..n {
            s -= m[r * n + c] * x[c];
        }
        x[r] = s / m[r * n + r];
    }
    x
}

fn load(system: &mut BlockCholesky, a: &[f64], n: usize, dims: &[usize], edges: &[(usize, usize)]) {
    let offsets: Vec<usize> = (0..dims.len()).map(|v| system.offset(v)).collect();
    system.zero();
    let mut pairs: Vec<(usize, usize)> = edges.to_vec();
    pairs.sort_unstable();
    pairs.dedup();
    for v in 0..dims.len() {
        let slot = system.diag_slot(v);
        let d = dims[v];
        for x in 0..d {
            for y in 0..d {
                let value = a[(offsets[v] + x) * n + offsets[v] + y];
                system.values_mut()[slot.offset + x * d + y] = value;
            }
        }
    }
    for &(i, j) in &pairs {
        let slot = system.slot(i, j);
        let (di, dj) = (dims[i], dims[j]);
        for x in 0..di {
            for y in 0..dj {
                let value = a[(offsets[i] + x) * n + offsets[j] + y];
                let at = if slot.transposed {
                    y * di + x
                } else {
                    x * dj + y
                };
                system.values_mut()[slot.offset + at] = value;
            }
        }
    }
}

#[test]
fn block_cholesky_matches_dense_solve_in_every_ordering() {
    let mut rng = Rng::new(7);
    // A chain of poses with loop closures and landmarks hanging off them.
    let mut dims = vec![6; 30];
    dims.extend(core::iter::repeat_n(3, 40));
    let mut edges = Vec::new();
    for i in 0..29 {
        edges.push((i, i + 1));
    }
    edges.extend([(0, 29), (5, 20), (12, 27), (20, 5)]);
    for l in 0..40 {
        for k in 0..3 {
            edges.push((30 + l, (l * 7 + k * 5) % 30));
        }
    }
    let (a, n, _) = random_problem(&mut rng, &dims, &edges);
    let b: Vec<f64> = (0..n).map(|_| rng.normal()).collect();
    let expected = dense_solve(&a, n, &b);
    let mut system = BlockCholesky::default();
    for (ordering, dense) in [
        (Ordering::Natural, false),
        (Ordering::MinimumDegree, false),
        (Ordering::Natural, true),
    ] {
        system.analyze(&dims, &edges, ordering, dense);
        load(&mut system, &a, n, &dims, &edges);
        assert!(system.factor());
        let mut x = vec![0.0; n];
        system.solve(&b, &mut x);
        let scale = expected.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        for (got, want) in x.iter().zip(&expected) {
            assert!(
                (got - want).abs() < 1e-9 * scale,
                "{ordering:?} dense={dense}: {got} vs {want}"
            );
        }
    }
    // Minimum degree keeps fill-in below the natural order's on this
    // pattern (landmarks after poses fill every pose pair they touch).
    system.analyze(&dims, &edges, Ordering::Natural, false);
    let natural = system.stored_blocks();
    system.analyze(&dims, &edges, Ordering::MinimumDegree, false);
    assert!(system.stored_blocks() <= natural);
}

#[test]
fn block_cholesky_rejects_singular_and_indefinite_matrices() {
    let dims = [3, 3];
    let edges = [(0, 1)];
    let mut system = BlockCholesky::default();
    system.analyze(&dims, &edges, Ordering::MinimumDegree, false);
    // Rank 3 of 6: the second block repeats the first.
    let mut a = vec![0.0; 36];
    for i in 0..3 {
        for (r, c) in [(i, i), (i, i + 3), (i + 3, i), (i + 3, i + 3)] {
            a[r * 6 + c] = 2.0;
        }
    }
    load(&mut system, &a, 6, &dims, &edges);
    assert!(!system.factor());
    // Indefinite.
    let mut b = vec![0.0; 36];
    for i in 0..6 {
        b[i * 6 + i] = if i == 4 { -1.0 } else { 1.0 };
    }
    load(&mut system, &b, 6, &dims, &edges);
    assert!(!system.factor());
}

#[test]
fn small_cholesky_inverse_and_square_root() {
    let a = [[4.0, 1.0, 0.5], [1.0, 3.0, 0.2], [0.5, 0.2, 2.0]];
    let l = cholesky_lower(a).unwrap();
    let inv = inverse_from_cholesky(&l);
    for i in 0..3 {
        for j in 0..3 {
            let mut s = 0.0;
            for k in 0..3 {
                s += a[i][k] * inv[k][j];
            }
            assert!((s - if i == j { 1.0 } else { 0.0 }).abs() < 1e-14);
        }
    }
    let w = sqrt_information(a).unwrap();
    for i in 0..3 {
        for j in 0..3 {
            let mut s = 0.0;
            for k in 0..3 {
                s += w[k][i] * w[k][j];
            }
            assert!((s - a[i][j]).abs() < 1e-14);
        }
    }
    assert!(cholesky_lower([[1.0, 2.0], [2.0, 1.0]]).is_none());
}
