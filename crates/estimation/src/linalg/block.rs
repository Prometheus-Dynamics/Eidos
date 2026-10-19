//! Block-sparse symmetric positive definite systems and their Cholesky
//! factorization.
//!
//! The matrix is a grid of dense blocks, one block row and column per
//! variable (6 for a pose, 3 for a landmark). [`BlockCholesky::analyze`]
//! takes the block sizes and the off-diagonal blocks that may be non-zero,
//! orders the blocks ([`Ordering`]), and lays out the factor's blocks,
//! fill-in included, from the elimination tree. The numeric factorization
//! then runs in place on that layout as a right-looking block Cholesky,
//! every block a small dense matrix, so a solve that reuses the analysis
//! allocates nothing. With every block pair present it is a dense Cholesky
//! (the dense fallback).

use crate::linalg::kernels::sub_abt;
use crate::linalg::small::{backward_in_place, cholesky_in_place, forward_in_place};
use alloc::collections::{BTreeSet, BinaryHeap};
use core::cmp::Reverse;
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// The order the blocks are eliminated in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Ordering {
    /// The variables' own order.
    Natural,
    /// Greedy minimum degree on the block graph: each step eliminates the
    /// block with the fewest neighbours left, which keeps the fill-in of
    /// pose graphs and bundle adjustment problems small (AMD's aim,
    /// without its approximations).
    #[default]
    MinimumDegree,
}

/// Where one off-diagonal block `H_ij` lives in the factor's storage: the
/// stored block is `H_ij` itself, or its transpose `H_ji`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Slot {
    pub offset: usize,
    pub transposed: bool,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct BlockCholesky {
    /// Block sizes and scalar offsets, by variable (the right-hand side's
    /// layout).
    dims: Vec<usize>,
    offsets: Vec<usize>,
    /// Variable to elimination position, and back.
    perm: Vec<usize>,
    iperm: Vec<usize>,
    /// Block sizes and scalar offsets by position.
    pos_dims: Vec<usize>,
    pos_offsets: Vec<usize>,
    /// Column `j`'s rows below the diagonal (positions, ascending) are
    /// `rows[col_ptr[j]..col_ptr[j + 1]]`, their blocks at `entry_val`.
    col_ptr: Vec<usize>,
    rows: Vec<usize>,
    entry_val: Vec<usize>,
    diag_val: Vec<usize>,
    values: Vec<f64>,
    saved: Vec<f64>,
    diag_ref: Vec<f64>,
    work: Vec<f64>,
    scalar_dim: usize,
    /// Analysis scratch.
    adjacency: Vec<Vec<usize>>,
    children: Vec<Vec<usize>>,
    mark: Vec<usize>,
    column: Vec<usize>,
}

impl BlockCholesky {
    /// Lays out the factor of a matrix with blocks of `dims` whose
    /// off-diagonal blocks are those of `edges` (variable pairs, either
    /// order, repeats allowed), or every pair when `dense`.
    pub(crate) fn analyze(
        &mut self,
        dims: &[usize],
        edges: &[(usize, usize)],
        ordering: Ordering,
        dense: bool,
    ) {
        let n = dims.len();
        self.dims.clear();
        self.dims.extend_from_slice(dims);
        self.offsets.clear();
        let mut offset = 0;
        for &d in dims {
            self.offsets.push(offset);
            offset += d;
        }
        self.scalar_dim = offset;

        self.adjacency.resize_with(n, Vec::new);
        self.adjacency.truncate(n);
        for list in &mut self.adjacency {
            list.clear();
        }
        if dense {
            for (i, list) in self.adjacency.iter_mut().enumerate() {
                list.extend((0..n).filter(|&j| j != i));
            }
        } else {
            for &(a, b) in edges {
                if a != b {
                    self.adjacency[a].push(b);
                    self.adjacency[b].push(a);
                }
            }
            for list in &mut self.adjacency {
                list.sort_unstable();
                list.dedup();
            }
        }

        self.perm.clear();
        self.perm.resize(n, 0);
        match ordering {
            Ordering::Natural => {
                for (i, p) in self.perm.iter_mut().enumerate() {
                    *p = i;
                }
            }
            Ordering::MinimumDegree if dense => {
                for (i, p) in self.perm.iter_mut().enumerate() {
                    *p = i;
                }
            }
            Ordering::MinimumDegree => minimum_degree(&self.adjacency, &mut self.perm),
        }
        self.iperm.clear();
        self.iperm.resize(n, 0);
        for (i, &p) in self.perm.iter().enumerate() {
            self.iperm[p] = i;
        }
        self.pos_dims.clear();
        self.pos_offsets.clear();
        let mut offset = 0;
        for &v in &self.iperm {
            self.pos_dims.push(dims[v]);
            self.pos_offsets.push(offset);
            offset += dims[v];
        }

        // Symbolic factorization: column j's rows are its own neighbours
        // after it plus its elimination-tree children's rows after it.
        self.children.resize_with(n, Vec::new);
        self.children.truncate(n);
        for list in &mut self.children {
            list.clear();
        }
        self.mark.clear();
        self.mark.resize(n, usize::MAX);
        self.col_ptr.clear();
        self.rows.clear();
        self.col_ptr.push(0);
        for j in 0..n {
            self.column.clear();
            self.mark[j] = j;
            for &neighbour in &self.adjacency[self.iperm[j]] {
                let p = self.perm[neighbour];
                if p > j && self.mark[p] != j {
                    self.mark[p] = j;
                    self.column.push(p);
                }
            }
            for &child in &self.children[j] {
                for &r in &self.rows[self.col_ptr[child]..self.col_ptr[child + 1]] {
                    if self.mark[r] != j {
                        self.mark[r] = j;
                        self.column.push(r);
                    }
                }
            }
            self.column.sort_unstable();
            if let Some(&parent) = self.column.first() {
                self.children[parent].push(j);
            }
            self.rows.extend_from_slice(&self.column);
            self.col_ptr.push(self.rows.len());
        }

        self.diag_val.clear();
        self.entry_val.clear();
        let mut cursor = 0;
        for j in 0..n {
            let dj = self.pos_dims[j];
            self.diag_val.push(cursor);
            cursor += dj * dj;
            for e in self.col_ptr[j]..self.col_ptr[j + 1] {
                self.entry_val.push(cursor);
                cursor += self.pos_dims[self.rows[e]] * dj;
            }
        }
        self.values.clear();
        self.values.resize(cursor, 0.0);
        self.saved.clear();
        self.saved.resize(cursor, 0.0);
        self.diag_ref.clear();
        self.diag_ref.resize(self.scalar_dim, 0.0);
        self.work.clear();
        self.work.resize(self.scalar_dim, 0.0);
    }

    pub(crate) fn scalar_dim(&self) -> usize {
        self.scalar_dim
    }

    pub(crate) fn offset(&self, variable: usize) -> usize {
        self.offsets[variable]
    }

    /// Blocks stored in the factor (diagonal and below), fill-in included.
    pub(crate) fn stored_blocks(&self) -> usize {
        self.dims.len() + self.rows.len()
    }

    /// The diagonal block of `variable`, row-major `d x d`.
    pub(crate) fn diag_slot(&self, variable: usize) -> Slot {
        Slot {
            offset: self.diag_val[self.perm[variable]],
            transposed: false,
        }
    }

    /// The block `H_ij` of two different variables.
    pub(crate) fn slot(&self, i: usize, j: usize) -> Slot {
        let (pi, pj) = (self.perm[i], self.perm[j]);
        let (r, c, transposed) = if pi > pj {
            (pi, pj, false)
        } else {
            (pj, pi, true)
        };
        Slot {
            offset: self.find(r, c),
            transposed,
        }
    }

    /// Calls `f(i, j, slot)` for every stored block: each variable pair
    /// `i != j` of the pattern both ways (`slot(i, j)`), and `(i, i)` with
    /// the diagonal slot.
    pub(crate) fn for_each_slot(&self, mut f: impl FnMut(usize, usize, Slot)) {
        for c in 0..self.pos_dims.len() {
            let vc = self.iperm[c];
            f(
                vc,
                vc,
                Slot {
                    offset: self.diag_val[c],
                    transposed: false,
                },
            );
            for e in self.col_ptr[c]..self.col_ptr[c + 1] {
                let vr = self.iperm[self.rows[e]];
                let offset = self.entry_val[e];
                f(
                    vr,
                    vc,
                    Slot {
                        offset,
                        transposed: false,
                    },
                );
                f(
                    vc,
                    vr,
                    Slot {
                        offset,
                        transposed: true,
                    },
                );
            }
        }
    }

    fn find(&self, row: usize, col: usize) -> usize {
        let start = self.col_ptr[col];
        let rows = &self.rows[start..self.col_ptr[col + 1]];
        let e = rows
            .binary_search(&row)
            .expect("block outside the analysed pattern");
        self.entry_val[start + e]
    }

    pub(crate) fn values_mut(&mut self) -> &mut [f64] {
        &mut self.values
    }

    pub(crate) fn zero(&mut self) {
        self.values.fill(0.0);
    }

    /// Keeps the assembled matrix, for [`Self::restore`] before each
    /// damped factorization.
    pub(crate) fn save(&mut self) {
        self.saved.copy_from_slice(&self.values);
    }

    pub(crate) fn restore(&mut self) {
        self.values.copy_from_slice(&self.saved);
    }

    /// Diagonal entry `k` of `variable`'s block.
    pub(crate) fn diagonal(&self, variable: usize, k: usize) -> f64 {
        let d = self.dims[variable];
        self.values[self.diag_val[self.perm[variable]] + k * d + k]
    }

    pub(crate) fn add_diagonal(&mut self, variable: usize, k: usize, value: f64) {
        let d = self.dims[variable];
        let at = self.diag_val[self.perm[variable]] + k * d + k;
        self.values[at] += value;
    }

    /// Factors the matrix in place; `false` when it is not positive
    /// definite to working precision.
    pub(crate) fn factor(&mut self) -> bool {
        let n = self.pos_dims.len();
        for j in 0..n {
            let d = self.pos_dims[j];
            let base = self.diag_val[j];
            for k in 0..d {
                self.diag_ref[self.pos_offsets[j] + k] = self.values[base + k * d + k];
            }
        }
        for j in 0..n {
            let dj = self.pos_dims[j];
            let dv = self.diag_val[j];
            let reference = &self.diag_ref[self.pos_offsets[j]..self.pos_offsets[j] + dj];
            if !cholesky_in_place(&mut self.values[dv..dv + dj * dj], dj, reference) {
                return false;
            }
            let (start, end) = (self.col_ptr[j], self.col_ptr[j + 1]);
            // L_rj = A_rj L_jj^-T, row by row.
            for e in start..end {
                let dr = self.pos_dims[self.rows[e]];
                let block = self.entry_val[e];
                for x in 0..dr {
                    let row = block + x * dj;
                    for m in 0..dj {
                        let mut v = self.values[row + m];
                        for k in 0..m {
                            v -= self.values[row + k] * self.values[dv + m * dj + k];
                        }
                        self.values[row + m] = v / self.values[dv + m * dj + m];
                    }
                }
            }
            // A_ab -= L_aj L_bj^T for every pair of rows a >= b.
            for e2 in start..end {
                let r2 = self.rows[e2];
                let d2 = self.pos_dims[r2];
                let b2 = self.entry_val[e2];
                for e1 in e2..end {
                    let r1 = self.rows[e1];
                    let d1 = self.pos_dims[r1];
                    let b1 = self.entry_val[e1];
                    let (target, lower) = if r1 == r2 {
                        (self.diag_val[r2], true)
                    } else {
                        (self.find(r1, r2), false)
                    };
                    sub_abt(&mut self.values, target, b1, b2, (d1, d2, dj), lower);
                }
            }
        }
        true
    }

    /// Solves `A x = rhs` with the factor; both in the variables' layout.
    pub(crate) fn solve(&mut self, rhs: &[f64], out: &mut [f64]) {
        let n = self.pos_dims.len();
        for j in 0..n {
            let v = self.iperm[j];
            let (src, dst, d) = (self.offsets[v], self.pos_offsets[j], self.dims[v]);
            self.work[dst..dst + d].copy_from_slice(&rhs[src..src + d]);
        }
        for j in 0..n {
            let dj = self.pos_dims[j];
            let oj = self.pos_offsets[j];
            let dv = self.diag_val[j];
            forward_in_place(
                &self.values[dv..dv + dj * dj],
                dj,
                &mut self.work[oj..oj + dj],
            );
            for e in self.col_ptr[j]..self.col_ptr[j + 1] {
                let r = self.rows[e];
                let (dr, or) = (self.pos_dims[r], self.pos_offsets[r]);
                let block = self.entry_val[e];
                for x in 0..dr {
                    let mut s = 0.0;
                    for k in 0..dj {
                        s += self.values[block + x * dj + k] * self.work[oj + k];
                    }
                    self.work[or + x] -= s;
                }
            }
        }
        for j in (0..n).rev() {
            let dj = self.pos_dims[j];
            let oj = self.pos_offsets[j];
            for e in self.col_ptr[j]..self.col_ptr[j + 1] {
                let r = self.rows[e];
                let (dr, or) = (self.pos_dims[r], self.pos_offsets[r]);
                let block = self.entry_val[e];
                for k in 0..dj {
                    let mut s = 0.0;
                    for x in 0..dr {
                        s += self.values[block + x * dj + k] * self.work[or + x];
                    }
                    self.work[oj + k] -= s;
                }
            }
            let dv = self.diag_val[j];
            backward_in_place(
                &self.values[dv..dv + dj * dj],
                dj,
                &mut self.work[oj..oj + dj],
            );
        }
        for j in 0..n {
            let v = self.iperm[j];
            let (dst, src, d) = (self.offsets[v], self.pos_offsets[j], self.dims[v]);
            out[dst..dst + d].copy_from_slice(&self.work[src..src + d]);
        }
    }
}

/// Greedy minimum-degree elimination order of a graph (`perm[v]` is `v`'s
/// position); ties go to the lower index, so the order is deterministic.
fn minimum_degree(adjacency: &[Vec<usize>], perm: &mut [usize]) {
    let n = adjacency.len();
    let mut graph: Vec<BTreeSet<usize>> = adjacency
        .iter()
        .map(|list| list.iter().copied().collect())
        .collect();
    let mut eliminated = vec![false; n];
    let mut heap: BinaryHeap<Reverse<(usize, usize)>> = graph
        .iter()
        .enumerate()
        .map(|(v, set)| Reverse((set.len(), v)))
        .collect();
    let mut neighbours = Vec::new();
    let mut position = 0;
    while let Some(Reverse((degree, v))) = heap.pop() {
        if eliminated[v] || graph[v].len() != degree {
            continue;
        }
        eliminated[v] = true;
        perm[v] = position;
        position += 1;
        neighbours.clear();
        neighbours.extend(graph[v].iter().copied());
        graph[v].clear();
        for &u in &neighbours {
            graph[u].remove(&v);
            for &w in &neighbours {
                if w != u {
                    graph[u].insert(w);
                }
            }
            heap.push(Reverse((graph[u].len(), u)));
        }
    }
}
