//! Brute-force descriptor matching with OpenCV `BFMatcher` semantics.
//!
//! - [`BruteForceMatcher::match_hamming`] / [`match_l2`]: the nearest train
//!   descriptor of every query (`match`), the first one on ties. With
//!   cross-checking (`crossCheck = true`) a pair is kept only when each is
//!   the other's nearest.
//! - [`knn_match_hamming`] / [`knn_match_l2`]: the `k` nearest, closest first,
//!   ties in train order (`knnMatch`).
//! - [`ratio_test`]: Lowe's test on 2-NN matches: the nearest is kept when
//!   its distance is below `ratio` times the second's.
//!
//! Hamming distances count differing bits (`NORM_HAMMING`); L2 is the
//! Euclidean distance (`NORM_L2`), summed in a fixed order (see
//! [`crate::distance`]), so it can differ from OpenCV's in the last bits.
//!
//! [`match_l2`]: BruteForceMatcher::match_l2
//! [`knn_match_hamming`]: BruteForceMatcher::knn_match_hamming
//! [`knn_match_l2`]: BruteForceMatcher::knn_match_l2

use alloc::vec::Vec;

use crate::distance::{hamming_to_all, l2_to_all};
use crate::route::Route;
use crate::{BinaryDescriptors, DMatch, EidosResult, FloatDescriptors};
use eidos_core::{
    CvBackendKind, CvDimensions, CvMetricsState, CvOperationId, CvPathDeclaration, CvPathKind,
    CvRun, EidosError, FourCc,
};

/// k-nearest-neighbour matches: up to `k` per query, grouped by query.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KnnMatches {
    pub matches: Vec<DMatch>,
    /// `starts[q]..starts[q + 1]` are query `q`'s matches.
    pub starts: Vec<u32>,
}

impl KnnMatches {
    /// Number of queries.
    pub fn len(&self) -> usize {
        self.starts.len().saturating_sub(1)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The matches of query `query`, nearest first.
    pub fn of(&self, query: usize) -> &[DMatch] {
        &self.matches[self.starts[query] as usize..self.starts[query + 1] as usize]
    }

    fn clear(&mut self) {
        self.matches.clear();
        self.starts.clear();
        self.starts.push(0);
    }
}

/// Lowe's ratio test over 2-NN matches into `out`: query `q`'s nearest
/// match is kept when `nearest.distance < ratio * second.distance`
/// (queries with fewer than two matches are dropped).
pub fn ratio_test(knn: &KnnMatches, ratio: f32, out: &mut Vec<DMatch>) {
    out.clear();
    for query in 0..knn.len() {
        if let [nearest, second, ..] = knn.of(query)
            && nearest.distance < ratio * second.distance
        {
            out.push(*nearest);
        }
    }
}

/// The brute-force matcher with its distance buffers.
#[derive(Debug)]
pub struct BruteForceMatcher {
    cross_check: bool,
    metrics: CvMetricsState,
    hamming: Vec<u32>,
    l2: Vec<f32>,
    /// Cross-check: the nearest query of every train descriptor.
    reverse: Vec<u32>,
    #[cfg(feature = "rayon")]
    par_top1: Vec<(u32, u32)>,
    #[cfg(feature = "rayon")]
    par_top2: Vec<[(u32, u32); 2]>,
}

pub(crate) const MATCH_PATHS: &[CvPathDeclaration] = &[CvPathDeclaration::new(
    CvOperationId::FeaturesMatch,
    CvPathKind::Native,
    FourCc::R8,
    FourCc::R8,
    1,
    0,
)];

eidos_core::impl_cv_instrumented_op!(
    BruteForceMatcher,
    CvOperationId::FeaturesMatch,
    paths = MATCH_PATHS
);

const NO_MATCH: u32 = u32::MAX;

impl BruteForceMatcher {
    /// A matcher; `cross_check` keeps only mutual nearest pairs in the
    /// single-match calls (OpenCV's `crossCheck`).
    pub fn new(cross_check: bool) -> Self {
        Self {
            cross_check,
            metrics: CvMetricsState::new(CvOperationId::FeaturesMatch),
            hamming: Vec::new(),
            l2: Vec::new(),
            reverse: Vec::new(),
            #[cfg(feature = "rayon")]
            par_top1: Vec::new(),
            #[cfg(feature = "rayon")]
            par_top2: Vec::new(),
        }
    }

    pub fn cross_check(&self) -> bool {
        self.cross_check
    }

    /// The nearest train descriptor of every query, in query order.
    pub fn match_hamming(
        &mut self,
        query: &BinaryDescriptors,
        train: &BinaryDescriptors,
        out: &mut Vec<DMatch>,
    ) -> EidosResult<()> {
        self.match_hamming_routed(query, train, out, Route::best())
    }

    pub(crate) fn match_hamming_routed(
        &mut self,
        query: &BinaryDescriptors,
        train: &BinaryDescriptors,
        out: &mut Vec<DMatch>,
        route: Route,
    ) -> EidosResult<()> {
        same_width(query.words_per_row(), train.words_per_row())?;
        let cross_check = self.cross_check;
        let (distances, reverse) = (&mut self.hamming, &mut self.reverse);
        #[cfg(feature = "rayon")]
        let par_top1 = &mut self.par_top1;
        self.metrics.measure(
            FourCc::R8,
            FourCc::R8,
            dims(query.len(), train.len()),
            || {
                out.clear();
                let mut backend = CvBackendKind::Scalar;
                if query.words_per_row() == 4
                    && !train.is_empty()
                    && !query.is_empty()
                    && let Some((first0, b)) =
                        crate::distance::top1_words4(route, query.row(0), train.words())
                {
                    backend = b;
                    #[cfg(feature = "rayon")]
                    if query.len() * train.len() >= 300_000 && rayon::current_num_threads() > 1 {
                        use rayon::prelude::*;
                        let q_words = query.words();
                        let t_words = train.words();
                        if cross_check {
                            reverse.clear();
                            reverse.resize(train.len(), NO_MATCH);
                            let chunk =
                                (train.len() / (rayon::current_num_threads() * 4)).clamp(16, 128);
                            reverse
                                .par_chunks_mut(chunk)
                                .enumerate()
                                .for_each(|(ci, slice)| {
                                    let base = ci * chunk;
                                    for (off, slot) in slice.iter_mut().enumerate() {
                                        let t = base + off;
                                        if let Some(((_, best_q), _)) =
                                            crate::distance::top1_words4(
                                                route,
                                                &t_words[t * 4..t * 4 + 4],
                                                q_words,
                                            )
                                        {
                                            *slot = best_q;
                                        }
                                    }
                                });
                        }
                        par_top1.clear();
                        par_top1.resize(query.len(), (u32::MAX, NO_MATCH));
                        par_top1[0] = first0;
                        let chunk =
                            (query.len() / (rayon::current_num_threads() * 4)).clamp(16, 128);
                        par_top1[1..]
                            .par_chunks_mut(chunk)
                            .enumerate()
                            .for_each(|(ci, slice)| {
                                let base = 1 + ci * chunk;
                                for (off, slot) in slice.iter_mut().enumerate() {
                                    let q = base + off;
                                    if let Some((res, _)) = crate::distance::top1_words4(
                                        route,
                                        &q_words[q * 4..q * 4 + 4],
                                        t_words,
                                    ) {
                                        *slot = res;
                                    }
                                }
                            });
                        for (q, &(d, t)) in par_top1.iter().enumerate() {
                            if t != NO_MATCH && (!cross_check || reverse[t as usize] == q as u32) {
                                out.push(DMatch {
                                    query_index: q as u32,
                                    train_index: t,
                                    distance: d as f32,
                                });
                            }
                        }
                        return Ok(((), run(backend, query.len(), train.len(), out.len())));
                    }
                    if cross_check {
                        reverse.clear();
                        reverse.resize(train.len(), NO_MATCH);
                        for t in 0..train.len() {
                            if let Some(((_, best_q), b2)) =
                                crate::distance::top1_words4(route, train.row(t), query.words())
                            {
                                backend = b2;
                                reverse[t] = best_q;
                            }
                        }
                    }
                    if first0.1 != NO_MATCH && (!cross_check || reverse[first0.1 as usize] == 0) {
                        out.push(DMatch {
                            query_index: 0,
                            train_index: first0.1,
                            distance: first0.0 as f32,
                        });
                    }
                    for q in 1..query.len() {
                        if let Some(((d, t), b2)) =
                            crate::distance::top1_words4(route, query.row(q), train.words())
                        {
                            backend = b2;
                            if t != NO_MATCH && (!cross_check || reverse[t as usize] == q as u32) {
                                out.push(DMatch {
                                    query_index: q as u32,
                                    train_index: t,
                                    distance: d as f32,
                                });
                            }
                        }
                    }
                    return Ok(((), run(backend, query.len(), train.len(), out.len())));
                }
                if cross_check {
                    nearest_queries(
                        train.len(),
                        query.len(),
                        reverse,
                        |t, d| {
                            backend = hamming_to_all(train.row(t), query.words(), d, route);
                        },
                        distances,
                    );
                }
                distances.resize(train.len(), 0);
                for q in 0..query.len() {
                    backend = hamming_to_all(query.row(q), train.words(), distances, route);
                    if let Some((t, d)) = first_min(distances)
                        && (!cross_check || reverse[t] == q as u32)
                    {
                        out.push(DMatch {
                            query_index: q as u32,
                            train_index: t as u32,
                            distance: d as f32,
                        });
                    }
                }
                Ok(((), run(backend, query.len(), train.len(), out.len())))
            },
        )
    }

    /// The `k` nearest train descriptors of every query.
    pub fn knn_match_hamming(
        &mut self,
        query: &BinaryDescriptors,
        train: &BinaryDescriptors,
        k: usize,
        out: &mut KnnMatches,
    ) -> EidosResult<()> {
        self.knn_match_hamming_routed(query, train, k, out, Route::best())
    }

    pub(crate) fn knn_match_hamming_routed(
        &mut self,
        query: &BinaryDescriptors,
        train: &BinaryDescriptors,
        k: usize,
        out: &mut KnnMatches,
        route: Route,
    ) -> EidosResult<()> {
        same_width(query.words_per_row(), train.words_per_row())?;
        let distances = &mut self.hamming;
        #[cfg(feature = "rayon")]
        let par_top2 = &mut self.par_top2;
        self.metrics.measure(
            FourCc::R8,
            FourCc::R8,
            dims(query.len(), train.len()),
            || {
                out.clear();
                distances.resize(train.len(), 0);
                let mut backend = CvBackendKind::Scalar;
                // Two-nearest of four-word rows on a vector route: one pass, no distance array.
                if k == 2 && query.words_per_row() == 4 {
                    #[cfg(feature = "rayon")]
                    if !query.is_empty()
                        && query.len() * train.len() >= 300_000
                        && rayon::current_num_threads() > 1
                        && let Some((top0, b0)) =
                            crate::distance::top2_words4(route, query.row(0), train.words())
                    {
                        use rayon::prelude::*;
                        backend = b0;
                        let q_words = query.words();
                        let t_words = train.words();
                        par_top2.clear();
                        par_top2.resize(query.len(), [(u32::MAX, u32::MAX); 2]);
                        par_top2[0] = top0;
                        let chunk =
                            (query.len() / (rayon::current_num_threads() * 4)).clamp(16, 128);
                        par_top2[1..]
                            .par_chunks_mut(chunk)
                            .enumerate()
                            .for_each(|(ci, slice)| {
                                let base = 1 + ci * chunk;
                                for (off, slot) in slice.iter_mut().enumerate() {
                                    let q = base + off;
                                    if let Some((top, _)) = crate::distance::top2_words4(
                                        route,
                                        &q_words[q * 4..q * 4 + 4],
                                        t_words,
                                    ) {
                                        *slot = top;
                                    }
                                }
                            });
                        for (q, &top) in par_top2.iter().enumerate() {
                            push_two_nearest(q, top, out);
                        }
                        return Ok((
                            (),
                            run(backend, query.len(), train.len(), out.matches.len()),
                        ));
                    }
                    for q in 0..query.len() {
                        match crate::distance::top2_words4(route, query.row(q), train.words()) {
                            Some((top, b)) => {
                                backend = b;
                                push_two_nearest(q, top, out);
                            }
                            None => {
                                backend =
                                    hamming_to_all(query.row(q), train.words(), distances, route);
                                two_nearest(q, distances, out);
                            }
                        }
                    }
                    return Ok((
                        (),
                        run(backend, query.len(), train.len(), out.matches.len()),
                    ));
                }
                for q in 0..query.len() {
                    backend = hamming_to_all(query.row(q), train.words(), distances, route);
                    if k == 2 {
                        two_nearest(q, distances, out);
                    } else {
                        k_nearest(q, distances, k, out);
                    }
                }
                Ok((
                    (),
                    run(backend, query.len(), train.len(), out.matches.len()),
                ))
            },
        )
    }

    /// The nearest train descriptor of every query by L2 distance.
    pub fn match_l2(
        &mut self,
        query: &FloatDescriptors,
        train: &FloatDescriptors,
        out: &mut Vec<DMatch>,
    ) -> EidosResult<()> {
        self.match_l2_routed(query, train, out, Route::best())
    }

    pub(crate) fn match_l2_routed(
        &mut self,
        query: &FloatDescriptors,
        train: &FloatDescriptors,
        out: &mut Vec<DMatch>,
        route: Route,
    ) -> EidosResult<()> {
        same_width(query.dims(), train.dims())?;
        let cross_check = self.cross_check;
        let (distances, reverse) = (&mut self.l2, &mut self.reverse);
        self.metrics.measure(
            FourCc::R8,
            FourCc::R8,
            dims(query.len(), train.len()),
            || {
                out.clear();
                let mut backend = CvBackendKind::Scalar;
                if cross_check {
                    nearest_queries(
                        train.len(),
                        query.len(),
                        reverse,
                        |t, d| {
                            backend = l2_to_all(train.row(t), query.values(), d, route);
                        },
                        distances,
                    );
                }
                distances.resize(train.len(), 0.0);
                for q in 0..query.len() {
                    backend = l2_to_all(query.row(q), train.values(), distances, route);
                    if let Some((t, d)) = first_min(distances)
                        && (!cross_check || reverse[t] == q as u32)
                    {
                        out.push(DMatch {
                            query_index: q as u32,
                            train_index: t as u32,
                            distance: d,
                        });
                    }
                }
                Ok(((), run(backend, query.len(), train.len(), out.len())))
            },
        )
    }

    /// The `k` nearest train descriptors of every query by L2 distance.
    pub fn knn_match_l2(
        &mut self,
        query: &FloatDescriptors,
        train: &FloatDescriptors,
        k: usize,
        out: &mut KnnMatches,
    ) -> EidosResult<()> {
        self.knn_match_l2_routed(query, train, k, out, Route::best())
    }

    pub(crate) fn knn_match_l2_routed(
        &mut self,
        query: &FloatDescriptors,
        train: &FloatDescriptors,
        k: usize,
        out: &mut KnnMatches,
        route: Route,
    ) -> EidosResult<()> {
        same_width(query.dims(), train.dims())?;
        let distances = &mut self.l2;
        self.metrics.measure(
            FourCc::R8,
            FourCc::R8,
            dims(query.len(), train.len()),
            || {
                out.clear();
                distances.resize(train.len(), 0.0);
                let mut backend = CvBackendKind::Scalar;
                for q in 0..query.len() {
                    backend = l2_to_all(query.row(q), train.values(), distances, route);
                    k_nearest(q, distances, k, out);
                }
                Ok((
                    (),
                    run(backend, query.len(), train.len(), out.matches.len()),
                ))
            },
        )
    }
}

fn same_width(query: usize, train: usize) -> EidosResult<()> {
    if query != train {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "query and train descriptors have different lengths",
        });
    }
    Ok(())
}

fn dims(queries: usize, train: usize) -> CvDimensions {
    CvDimensions {
        width: train as u32,
        height: queries as u32,
    }
}

fn run(backend: CvBackendKind, queries: usize, train: usize, matches: usize) -> CvRun {
    let mut run = CvRun::new(CvPathKind::Native, backend);
    run.input_pixels = (queries * train) as u64;
    run.output_pixels = matches as u64;
    run
}

/// For cross-checking: the nearest query of every train descriptor (first
/// on ties) into `reverse`, with `distances_of(t, out)` filling the
/// distances from train `t` to every query.
fn nearest_queries<T: Copy + Default + PartialOrd>(
    trains: usize,
    queries: usize,
    reverse: &mut Vec<u32>,
    mut distances_of: impl FnMut(usize, &mut [T]),
    distances: &mut Vec<T>,
) {
    reverse.clear();
    distances.clear();
    distances.resize(queries, T::default());
    for t in 0..trains {
        distances_of(t, distances);
        reverse.push(first_min(distances).map_or(NO_MATCH, |(q, _)| q as u32));
    }
}

/// The first index of the smallest value.
fn first_min<T: Copy + PartialOrd>(values: &[T]) -> Option<(usize, T)> {
    let mut best: Option<(usize, T)> = None;
    for (i, &v) in values.iter().enumerate() {
        match best {
            Some((_, b)) if v.partial_cmp(&b) != Some(core::cmp::Ordering::Less) => {}
            _ => best = Some((i, v)),
        }
    }
    best
}

/// [`k_nearest`] for `k = 2` over integer distances: the same matches (a
/// later equal distance never displaces an earlier one), kept in two
/// registers instead of the list.
fn two_nearest(q: usize, distances: &[u32], out: &mut KnnMatches) {
    const NONE: (u32, u32) = (u32::MAX, u32::MAX);
    let (mut first, mut second) = (NONE, NONE);
    for (t, &d) in distances.iter().enumerate() {
        if d < second.0 {
            if d < first.0 {
                second = first;
                first = (d, t as u32);
            } else {
                second = (d, t as u32);
            }
        }
    }
    push_two_nearest(q, [first, second], out);
}

fn push_two_nearest(q: usize, top: [(u32, u32); 2], out: &mut KnnMatches) {
    for (d, t) in top {
        if t != u32::MAX {
            out.matches.push(DMatch {
                query_index: q as u32,
                train_index: t,
                distance: d as f32,
            });
        }
    }
    out.starts.push(out.matches.len() as u32);
}

/// Appends query `q`'s `k` nearest (ties in index order) to `out`.
fn k_nearest<T: Copy + PartialOrd + Into<f64>>(
    q: usize,
    distances: &[T],
    k: usize,
    out: &mut KnnMatches,
) {
    let start = out.matches.len();
    if k == 0 {
        out.starts.push(start as u32);
        return;
    }
    for (t, &d) in distances.iter().enumerate() {
        let found = out.matches.len() - start;
        let distance = d.into() as f32;
        // With `k` kept, only a strictly nearer one gets in.
        if found == k
            && distance.partial_cmp(&out.matches[out.matches.len() - 1].distance)
                != Some(core::cmp::Ordering::Less)
        {
            continue;
        }
        // Insert after every kept match that is not farther.
        let mut at = out.matches.len();
        while at > start && out.matches[at - 1].distance > distance {
            at -= 1;
        }
        let entry = DMatch {
            query_index: q as u32,
            train_index: t as u32,
            distance,
        };
        if found == k {
            out.matches.pop();
        }
        out.matches.insert(at, entry);
    }
    out.starts.push(out.matches.len() as u32);
}

#[cfg(all(
    test,
    any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )
))]
mod vector_two_nearest_tests {
    use super::*;
    use crate::route::Route;

    /// The vector route this build has (its two-nearest kernel is under test).
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    fn vector_route() -> Route {
        Route::Neon
    }

    #[cfg(all(
        not(all(feature = "neon", target_arch = "aarch64")),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    fn vector_route() -> Route {
        Route::X86
    }

    /// The fused four-word x86 two-nearest agrees with the scalar path on
    /// random rows, including duplicated rows (ties resolve to the earlier row).
    #[test]
    fn fused_two_nearest_matches_scalar() {
        crate::accel::conform(
            "eidos.features.match",
            daedalus_accel::Backend::X86Sse2,
            || {
                let mut seed = 0x9e37_79b9_7f4a_7c15u64;
                let mut next = || {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    seed
                };
                let mut train = BinaryDescriptors::new(32);
                let mut rows = Vec::new();
                for _ in 0..300 {
                    let bytes: Vec<u8> = (0..4).flat_map(|_| next().to_le_bytes()).collect();
                    train.push_bytes(&bytes).unwrap();
                    rows.push(bytes);
                }
                // A duplicate of an early row, so the two nearest can tie.
                train.push_bytes(&rows[3]).unwrap();
                let mut query = BinaryDescriptors::new(32);
                for r in 0..40 {
                    let bytes = if r % 4 == 0 {
                        rows[r].clone()
                    } else {
                        (0..4).flat_map(|_| next().to_le_bytes()).collect()
                    };
                    query.push_bytes(&bytes).unwrap();
                }
                let mut m = BruteForceMatcher::new(false);
                let (mut fused, mut scalar) = (KnnMatches::default(), KnnMatches::default());
                m.knn_match_hamming_routed(&query, &train, 2, &mut fused, vector_route())
                    .unwrap();
                m.knn_match_hamming_routed(&query, &train, 2, &mut scalar, Route::Scalar)
                    .unwrap();
                assert_eq!(fused, scalar);
            },
        );
    }
}
