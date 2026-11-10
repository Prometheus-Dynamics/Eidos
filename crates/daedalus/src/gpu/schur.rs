//! `estimation.solver` on the GPU (`shaders/schur.wgsl`): one step's Schur
//! elimination of the landmarks ([`eidos_estimation::Solver`]'s `eliminate`
//! over every landmark, as [`eidos_estimation::Solver::schur_conformance`]
//! runs it), every f64 operation in soft f64 in the CPU's order.
//!
//! Each landmark's damped 3x3 block is factored and inverted by one
//! invocation (the CPU's Cholesky, pivot test and triangular solves), each
//! edge's `Y = H_pl H_ll^-1` by one invocation, and every right-hand side
//! row and every system value the elimination touches is one serial chain
//! over its terms in the CPU's landmark order. The host lists those terms
//! from the structure alone (which edges meet each pose block, which edge
//! pairs meet each value); no value is computed on the host.
//!
//! Refused where the CPU runs: non-finite or subnormal inputs, and 2^26
//! edge pairs or terms or more. Every intermediate must stay a normal f64
//! or zero (soft f64 flushes subnormals and does not carry NaN).
//! `tests/backend_conformance.rs` holds the op to the CPU, bit for bit;
//! written, untested on board.

use eidos_estimation::{SchurOutput, SchurParts};

use super::GpuDevice;
use super::filter_common::groups;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32};

const SOURCE: &str = concat!(
    include_str!("shaders/wide.wgsl"),
    include_str!("shaders/schur.wgsl")
);

const LANDMARKS: usize = 0;
const EDGE_H: usize = 1;
const EDGE_LM: usize = 2;
const INV: usize = 3;
const STATUS: usize = 4;
const YS: usize = 5;
const RHS: usize = 6;
const RHS_LISTS: usize = 7;
const VALUES: usize = 8;
const PAIRS: usize = 9;
const VALUE_LISTS: usize = 10;
const SLOTS: usize = 11;

const INVERT: usize = 0;
const PRODUCTS: usize = 1;
const RHS_CHAINS: usize = 2;
const VALUE_CHAINS: usize = 3;

const PARAMS_LEN: u64 = 80;
/// The most edge pairs, or value terms, a step may hold.
pub const GPU_SCHUR_MAX_TERMS: usize = 1 << 26;

/// The Schur elimination with its buffers, kept across calls.
pub struct GpuSchur {
    kernel: ComputeKernel,
}

fn push_f64s(out: &mut Vec<u8>, values: &[f64]) -> Result<(), String> {
    for &v in values {
        if !(v.is_finite() && (v == 0.0 || v.is_normal())) {
            return Err("schur: a non-finite or subnormal input".into());
        }
        out.extend(v.to_bits().to_le_bytes());
    }
    Ok(())
}

fn f64s(bytes: &[u8]) -> Vec<f64> {
    bytes
        .as_chunks::<8>()
        .0
        .iter()
        .map(|b| f64::from_bits(u64::from_le_bytes(*b)))
        .collect()
}

fn u32s(values: impl IntoIterator<Item = usize>) -> Vec<u8> {
    values
        .into_iter()
        .flat_map(|v| (v as u32).to_le_bytes())
        .collect()
}

fn bits(v: f64) -> [u32; 2] {
    let b = v.to_bits();
    [b as u32, (b >> 32) as u32]
}

impl GpuSchur {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.estimation.schur",
                SOURCE,
                &[
                    ("invert", &[LANDMARKS, INV, STATUS]),
                    ("products", &[EDGE_H, EDGE_LM, INV, YS]),
                    ("rhs_chains", &[LANDMARKS, EDGE_LM, YS, RHS, RHS_LISTS]),
                    ("value_chains", &[EDGE_H, YS, VALUES, PAIRS, VALUE_LISTS]),
                ],
                PARAMS_LEN,
                SLOTS,
            )?,
        })
    }

    /// Eliminates every landmark of `parts` in order, as the CPU's step
    /// does: the system values and right-hand side after, and each
    /// landmark's damped `H_ll^-1`; `None` when a damped landmark block is
    /// not positive definite.
    pub fn eliminate(
        &mut self,
        gpu: &GpuDevice,
        parts: &SchurParts,
    ) -> Result<Option<SchurOutput>, String> {
        let landmarks = parts.landmark_h.len();
        if parts.landmark_g.len() != landmarks || parts.edge_ptr.len() != landmarks + 1 {
            return Err("schur: a landmark without its gradient or edges".into());
        }
        let edges = parts.edge_ptr[landmarks];
        let blocks = parts.block_offset.len();
        if parts.edge_pose.len() < edges
            || parts.edge_h.len() < edges
            || parts.edge_ptr.windows(2).any(|w| w[0] > w[1])
            || parts.edge_pose[..edges].iter().any(|&b| b >= blocks)
            || parts.block_offset.iter().any(|&o| o + 6 > parts.rhs.len())
        {
            return Err("schur: edges outside the system".into());
        }
        if landmarks == 0 {
            return Ok(Some(SchurOutput {
                values: parts.values.clone(),
                rhs: parts.rhs.clone(),
                landmark_inverse: Vec::new(),
            }));
        }
        // The structure: each edge's landmark, each block's edges, the
        // edge pairs and the terms of each touched value, in the CPU's order.
        let mut edge_lm = vec![0usize; edges];
        let mut pairs = Vec::new();
        for l in 0..landmarks {
            let (start, end) = (parts.edge_ptr[l], parts.edge_ptr[l + 1]);
            for e in start..end {
                edge_lm[e] = l;
                for eb in e..end {
                    pairs.push((e, eb));
                }
            }
        }
        if pairs.len() != parts.pair_slots.len() {
            return Err("schur: a target block per edge pair".into());
        }
        if pairs.len() >= GPU_SCHUR_MAX_TERMS / 36 {
            return Err("schur: 2^26 terms or more".into());
        }
        let mut block_edges = vec![Vec::new(); blocks];
        for e in 0..edges {
            block_edges[parts.edge_pose[e]].push(e);
        }
        let mut rhs_lists = u32s(parts.block_offset.iter().copied());
        let mut at = 0;
        rhs_lists.extend(u32s(core::iter::once(0).chain(block_edges.iter().map(
            |b| {
                at += b.len();
                at
            },
        ))));
        rhs_lists.extend(u32s(block_edges.into_iter().flatten()));
        let mut terms: Vec<Vec<(usize, usize)>> = vec![Vec::new(); parts.values.len()];
        for (p, (&(ea, eb), &(offset, transposed))) in
            pairs.iter().zip(&parts.pair_slots).enumerate()
        {
            for x in 0..6 {
                for c in 0..6 {
                    let at = if ea == eb {
                        if c > x {
                            continue;
                        }
                        offset + x * 6 + c
                    } else if transposed {
                        offset + c * 6 + x
                    } else {
                        offset + x * 6 + c
                    };
                    let Some(list) = terms.get_mut(at) else {
                        return Err("schur: a target block outside the values".into());
                    };
                    list.push((p, x * 6 + c));
                }
            }
        }
        let touched: Vec<usize> = (0..terms.len()).filter(|&v| !terms[v].is_empty()).collect();
        let mut header = Vec::with_capacity(touched.len() * 3);
        let mut words = Vec::new();
        for &v in &touched {
            header.extend([v, words.len() / 2, terms[v].len()]);
            for &(p, entry) in &terms[v] {
                words.extend([p, entry]);
            }
        }
        let list_start = header.len();
        let mut value_lists = u32s(header);
        value_lists.extend(u32s(words));

        let mut lms = Vec::with_capacity(landmarks * 96);
        for (h, g) in parts.landmark_h.iter().zip(&parts.landmark_g) {
            push_f64s(&mut lms, h)?;
            push_f64s(&mut lms, g)?;
        }
        let mut edge_h = Vec::with_capacity(edges * 144);
        for h in &parts.edge_h[..edges] {
            push_f64s(&mut edge_h, h)?;
        }
        let mut values = Vec::with_capacity(parts.values.len() * 8);
        push_f64s(&mut values, &parts.values)?;
        let mut rhs = Vec::with_capacity(parts.rhs.len() * 8);
        push_f64s(&mut rhs, &parts.rhs)?;
        let mut lambda = Vec::new();
        push_f64s(&mut lambda, &[parts.lambda])?;
        let pair_words = u32s(pairs.iter().flat_map(|&(a, b)| [a, b]));

        self.kernel.write(gpu, LANDMARKS, &lms)?;
        self.kernel.write(gpu, EDGE_H, &edge_h)?;
        self.kernel.write(gpu, EDGE_LM, &u32s(edge_lm))?;
        self.kernel.write(gpu, VALUES, &values)?;
        self.kernel.write(gpu, RHS, &rhs)?;
        self.kernel.write(gpu, RHS_LISTS, &rhs_lists)?;
        self.kernel.write(gpu, PAIRS, &pair_words)?;
        self.kernel.write(gpu, VALUE_LISTS, &value_lists)?;
        self.kernel.reserve(gpu, INV, (landmarks * 72) as u64)?;
        self.kernel.reserve(gpu, STATUS, (landmarks * 4) as u64)?;
        self.kernel.reserve(gpu, YS, (edges.max(1) * 144) as u64)?;
        let [l0, l1] = bits(parts.lambda);
        let [s0, s1] = bits(1.0);
        let [lo0, lo1] = bits(1e-6);
        let [hi0, hi1] = bits(1e32);
        let [e0, e1] = bits(1e-14);
        let params: Vec<u8> = [
            landmarks as u32,
            edges as u32,
            blocks as u32,
            touched.len() as u32,
            l0,
            l1,
            s0,
            s1,
            lo0,
            lo1,
            hi0,
            hi1,
            e0,
            e1,
            s0,
            s1,
            list_start as u32,
            0,
            0,
            0,
        ]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
        let read = self.kernel.run(
            gpu,
            &params,
            &[
                Dispatch {
                    entry: INVERT,
                    groups: groups(landmarks, 64),
                },
                Dispatch {
                    entry: PRODUCTS,
                    groups: groups(edges, 64),
                },
                Dispatch {
                    entry: RHS_CHAINS,
                    groups: groups(blocks * 6, 64),
                },
                Dispatch {
                    entry: VALUE_CHAINS,
                    groups: groups(touched.len(), 64),
                },
            ],
            &[
                (STATUS, landmarks * 4),
                (INV, landmarks * 72),
                (RHS, parts.rhs.len() * 8),
                (VALUES, parts.values.len() * 8),
            ],
        )?;
        if bytes_u32(&read[0]).any(|s| s == 0) {
            return Ok(None);
        }
        let inverse = f64s(&read[1]);
        Ok(Some(SchurOutput {
            values: f64s(&read[3]),
            rhs: f64s(&read[2]),
            landmark_inverse: inverse.as_chunks::<9>().0.to_vec(),
        }))
    }
}
