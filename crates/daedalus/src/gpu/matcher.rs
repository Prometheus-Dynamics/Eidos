//! `features.match` on the GPU (`shaders/match.wgsl`): [`GpuMatcher`]
//! matches binary descriptors by Hamming distance as eidos-features'
//! [`BruteForceMatcher`](eidos_features::BruteForceMatcher) does (OpenCV
//! `BFMatcher`): the nearest train row of every query (the first on ties,
//! with the optional cross-check), and the `k` nearest (up to
//! [`GPU_KNN_MAX`]) with ties in train order. An invocation a query (or a
//! train row for the cross-check). `tests/backend_conformance.rs` holds the
//! matches to the CPU's, exactly.

use eidos_features::{BinaryDescriptors, DMatch, KnnMatches};

use super::GpuDevice;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32};

const SOURCE: &str = include_str!("shaders/match.wgsl");

/// The largest `k` of [`GpuMatcher::knn_match_hamming`].
pub const GPU_KNN_MAX: usize = 16;

const QUERY: usize = 0;
const TRAIN: usize = 1;
const NEAREST: usize = 2;
const REVERSE: usize = 3;
const KNN: usize = 4;

const NONE: u32 = u32::MAX;

/// The matching kernels with their buffers.
pub struct GpuMatcher {
    kernel: ComputeKernel,
}

fn row_words(rows: &BinaryDescriptors) -> Vec<u8> {
    rows.words().iter().flat_map(|w| w.to_le_bytes()).collect()
}

impl GpuMatcher {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            kernel: ComputeKernel::new(
                gpu,
                "eidos.features.match",
                SOURCE,
                &[
                    ("match_nearest", &[QUERY, TRAIN, NEAREST]),
                    ("match_reverse", &[QUERY, TRAIN, REVERSE]),
                    ("match_knn", &[QUERY, TRAIN, KNN]),
                ],
                16,
                5,
            )?,
        })
    }

    fn upload(
        &mut self,
        gpu: &GpuDevice,
        query: &BinaryDescriptors,
        train: &BinaryDescriptors,
        k: usize,
    ) -> Result<Vec<u8>, String> {
        if query.words_per_row() != train.words_per_row() {
            return Err("match: query and train rows of different widths".into());
        }
        self.kernel.write(gpu, QUERY, &row_words(query))?;
        self.kernel.write(gpu, TRAIN, &row_words(train))?;
        Ok([
            query.len() as u32,
            train.len() as u32,
            (query.words_per_row() * 2) as u32,
            k as u32,
        ]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect())
    }

    /// The nearest train row of every query, in query order; with
    /// `cross_check` only mutual nearest pairs (as
    /// [`BruteForceMatcher::match_hamming`](eidos_features::BruteForceMatcher::match_hamming)).
    pub fn match_hamming(
        &mut self,
        gpu: &GpuDevice,
        query: &BinaryDescriptors,
        train: &BinaryDescriptors,
        cross_check: bool,
        out: &mut Vec<DMatch>,
    ) -> Result<(), String> {
        out.clear();
        let params = self.upload(gpu, query, train, 0)?;
        if query.is_empty() || train.is_empty() {
            return Ok(());
        }
        let (queries, trains) = (query.len(), train.len());
        self.kernel.reserve(gpu, NEAREST, (queries * 8) as u64)?;
        self.kernel.reserve(gpu, REVERSE, (trains * 4) as u64)?;
        let mut dispatches = vec![Dispatch {
            entry: 0,
            groups: queries.div_ceil(64) as u32,
        }];
        let mut reads = vec![(NEAREST, queries * 8)];
        if cross_check {
            dispatches.push(Dispatch {
                entry: 1,
                groups: trains.div_ceil(64) as u32,
            });
            reads.push((REVERSE, trains * 4));
        }
        let read = self.kernel.run(gpu, &params, &dispatches, &reads)?;
        let nearest: Vec<u32> = bytes_u32(&read[0]).collect();
        let reverse: Vec<u32> = read
            .get(1)
            .map_or_else(Vec::new, |r| bytes_u32(r).collect());
        for (q, pair) in nearest.as_chunks::<2>().0.iter().enumerate() {
            let [t, d] = *pair;
            if t == NONE || (cross_check && reverse[t as usize] != q as u32) {
                continue;
            }
            out.push(DMatch {
                query_index: q as u32,
                train_index: t,
                distance: d as f32,
            });
        }
        Ok(())
    }

    /// The `k` nearest train rows of every query, nearest first, ties in
    /// train order (as
    /// [`BruteForceMatcher::knn_match_hamming`](eidos_features::BruteForceMatcher::knn_match_hamming)).
    pub fn knn_match_hamming(
        &mut self,
        gpu: &GpuDevice,
        query: &BinaryDescriptors,
        train: &BinaryDescriptors,
        k: usize,
        out: &mut KnnMatches,
    ) -> Result<(), String> {
        if k > GPU_KNN_MAX {
            return Err(format!("match: k above {GPU_KNN_MAX}"));
        }
        out.matches.clear();
        out.starts.clear();
        out.starts.push(0);
        let params = self.upload(gpu, query, train, k)?;
        let queries = query.len();
        if k == 0 || queries == 0 || train.is_empty() {
            out.starts.resize(queries + 1, 0);
            return Ok(());
        }
        self.kernel.reserve(gpu, KNN, (queries * k * 8) as u64)?;
        let read = self.kernel.run(
            gpu,
            &params,
            &[Dispatch {
                entry: 2,
                groups: queries.div_ceil(64) as u32,
            }],
            &[(KNN, queries * k * 8)],
        )?;
        let kept: Vec<u32> = bytes_u32(&read[0]).collect();
        for (q, row) in kept.chunks_exact(2 * k).enumerate() {
            for pair in row.as_chunks::<2>().0 {
                let [t, d] = *pair;
                if t != NONE {
                    out.matches.push(DMatch {
                        query_index: q as u32,
                        train_index: t,
                        distance: d as f32,
                    });
                }
            }
            out.starts.push(out.matches.len() as u32);
        }
        Ok(())
    }
}
