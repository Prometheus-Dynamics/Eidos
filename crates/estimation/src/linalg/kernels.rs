//! Fixed-size block kernels for the sizes the factors produce (residuals of
//! 2, 3 or 6 rows; variables of 3 or 6), with a runtime-size fallback.
//! Each specialisation is the same arithmetic in the same order as the
//! fallback; the fixed bounds let the compiler unroll and keep blocks in
//! registers.

/// `out += w A^T B` over the first `R` rows of `a` and `b`, columns `DA`
/// and `DB`; `out` is row-major `DA x DB`, or its transpose `DB x DA`.
#[inline(always)]
fn atb<const R: usize, const DA: usize, const DB: usize>(
    w: f64,
    a: &[[f64; 6]; 6],
    b: &[[f64; 6]; 6],
    out: &mut [f64],
    transposed: bool,
) {
    let mut acc = [[0.0f64; DB]; DA];
    for r in 0..R {
        for x in 0..DA {
            let ax = w * a[r][x];
            for y in 0..DB {
                acc[x][y] += ax * b[r][y];
            }
        }
    }
    let out = &mut out[..DA * DB];
    if transposed {
        for x in 0..DA {
            for y in 0..DB {
                out[y * DA + x] += acc[x][y];
            }
        }
    } else {
        for x in 0..DA {
            for y in 0..DB {
                out[x * DB + y] += acc[x][y];
            }
        }
    }
}

fn atb_any(
    rows: usize,
    da: usize,
    db: usize,
    w: f64,
    a: &[[f64; 6]; 6],
    b: &[[f64; 6]; 6],
    out: &mut [f64],
    transposed: bool,
) {
    let mut acc = [[0.0f64; 6]; 6];
    for r in 0..rows {
        for x in 0..da {
            let ax = w * a[r][x];
            for y in 0..db {
                acc[x][y] += ax * b[r][y];
            }
        }
    }
    for x in 0..da {
        for y in 0..db {
            let at = if transposed { y * da + x } else { x * db + y };
            out[at] += acc[x][y];
        }
    }
}

/// `out += w J_a^T J_b` for Jacobian blocks of `rows` rows.
pub(crate) fn add_jtj(
    rows: usize,
    da: usize,
    db: usize,
    w: f64,
    a: &[[f64; 6]; 6],
    b: &[[f64; 6]; 6],
    out: &mut [f64],
    transposed: bool,
) {
    match (rows, da, db) {
        (2, 6, 6) => atb::<2, 6, 6>(w, a, b, out, transposed),
        (2, 3, 3) => atb::<2, 3, 3>(w, a, b, out, transposed),
        (2, 6, 3) => atb::<2, 6, 3>(w, a, b, out, transposed),
        (6, 6, 6) => atb::<6, 6, 6>(w, a, b, out, transposed),
        (3, 3, 3) => atb::<3, 3, 3>(w, a, b, out, transposed),
        _ => atb_any(rows, da, db, w, a, b, out, transposed),
    }
}

#[inline(always)]
fn atr<const R: usize, const D: usize>(w: f64, a: &[[f64; 6]; 6], r: &[f64; 6], out: &mut [f64]) {
    let out = &mut out[..D];
    let mut acc = [0.0f64; D];
    for row in 0..R {
        let wr = w * r[row];
        for x in 0..D {
            acc[x] += a[row][x] * wr;
        }
    }
    for x in 0..D {
        out[x] += acc[x];
    }
}

/// `out += w J^T r`.
pub(crate) fn add_jtr(
    rows: usize,
    d: usize,
    w: f64,
    a: &[[f64; 6]; 6],
    r: &[f64; 6],
    out: &mut [f64],
) {
    match (rows, d) {
        (2, 6) => atr::<2, 6>(w, a, r, out),
        (2, 3) => atr::<2, 3>(w, a, r, out),
        (6, 6) => atr::<6, 6>(w, a, r, out),
        (3, 3) => atr::<3, 3>(w, a, r, out),
        _ => {
            let mut acc = [0.0f64; 6];
            for row in 0..rows {
                let wr = w * r[row];
                for x in 0..d {
                    acc[x] += a[row][x] * wr;
                }
            }
            for x in 0..d {
                out[x] += acc[x];
            }
        }
    }
}

#[inline(always)]
fn abt<const D1: usize, const D2: usize, const DJ: usize>(
    values: &mut [f64],
    target: usize,
    a: usize,
    b: usize,
    lower: bool,
) {
    let mut am = [[0.0f64; DJ]; D1];
    let mut bm = [[0.0f64; DJ]; D2];
    for x in 0..D1 {
        am[x].copy_from_slice(&values[a + x * DJ..a + (x + 1) * DJ]);
    }
    for y in 0..D2 {
        bm[y].copy_from_slice(&values[b + y * DJ..b + (y + 1) * DJ]);
    }
    let t = &mut values[target..target + D1 * D2];
    for x in 0..D1 {
        let end = if lower { x + 1 } else { D2 };
        for y in 0..end {
            let mut s = 0.0;
            for k in 0..DJ {
                s += am[x][k] * bm[y][k];
            }
            t[x * D2 + y] -= s;
        }
    }
}

/// `T -= A B^T` inside `values`: `A` is `d1 x dj` at `a`, `B` is `d2 x dj`
/// at `b`, `T` is `d1 x d2` at `target` (its lower triangle only when
/// `lower`, for a diagonal block). The blocks must not overlap `T`.
pub(crate) fn sub_abt(
    values: &mut [f64],
    target: usize,
    a: usize,
    b: usize,
    (d1, d2, dj): (usize, usize, usize),
    lower: bool,
) {
    match (d1, d2, dj) {
        (6, 6, 6) => abt::<6, 6, 6>(values, target, a, b, lower),
        (6, 3, 6) => abt::<6, 3, 6>(values, target, a, b, lower),
        (3, 6, 6) => abt::<3, 6, 6>(values, target, a, b, lower),
        (3, 3, 6) => abt::<3, 3, 6>(values, target, a, b, lower),
        (6, 6, 3) => abt::<6, 6, 3>(values, target, a, b, lower),
        (6, 3, 3) => abt::<6, 3, 3>(values, target, a, b, lower),
        (3, 6, 3) => abt::<3, 6, 3>(values, target, a, b, lower),
        (3, 3, 3) => abt::<3, 3, 3>(values, target, a, b, lower),
        // Similarity (Sim(3)) pose graphs: 7-dimensional blocks.
        (7, 7, 7) => abt::<7, 7, 7>(values, target, a, b, lower),
        _ => {
            for x in 0..d1 {
                let end = if lower { x + 1 } else { d2 };
                for y in 0..end {
                    let mut s = 0.0;
                    for k in 0..dj {
                        s += values[a + x * dj + k] * values[b + y * dj + k];
                    }
                    values[target + x * d2 + y] -= s;
                }
            }
        }
    }
}
