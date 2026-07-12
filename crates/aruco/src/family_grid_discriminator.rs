use crate::{ArucoDictionary, ArucoDictionaryKind, ArucoQuad, hamming_bytes, marker_bit};
use eidos_geometry::{PerspectiveTransform, PointF};

const MIN_MARKER_SIZE: u8 = 4;
const MAX_MARKER_SIZE: u8 = 7;
const MAX_TOTAL_GRID: usize = MAX_MARKER_SIZE as usize + 2;
const MAX_GRID_CELLS: usize = MAX_TOTAL_GRID * MAX_TOTAL_GRID;
const MAX_WITNESS_HAMMING: u8 = 5;
const MAX_WITNESS_WITHIN_CELL_ERROR: f32 = 0.26;
const CELL_SAMPLE_OFFSETS: [(f32, f32); 5] = [
    (0.0, 0.0),
    (-0.22, -0.22),
    (0.22, -0.22),
    (-0.22, 0.22),
    (0.22, 0.22),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FamilyGridDiscriminatorConfig {
    pub min_contrast: f32,
    pub max_normalized_error: f32,
    pub min_fit_advantage: f32,
}

impl Default for FamilyGridDiscriminatorConfig {
    fn default() -> Self {
        Self {
            min_contrast: 12.0,
            max_normalized_error: 0.32,
            min_fit_advantage: 0.035,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct FamilyGridDiscriminatorArgs<'a> {
    pub data: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub quad: ArucoQuad,
    pub configured_id: u32,
    pub configured_rotation: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FamilyGridPhotometricFit {
    pub contrast: f32,
    pub normalized_error: f32,
    pub within_cell_error: f32,
    pub sample_count: u16,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FamilyGridMatch {
    pub dictionary: ArucoDictionaryKind,
    pub marker_size: u8,
    pub id: u32,
    pub rotation: u8,
    pub fit: FamilyGridPhotometricFit,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FamilyGridLargerLatticeWitness {
    pub dictionary: ArucoDictionaryKind,
    pub marker_size: u8,
    pub id: u32,
    pub rotation: u8,
    pub hamming: u8,
    pub threshold: u8,
    pub fit: FamilyGridPhotometricFit,
    pub configured_error_advantage: f32,
    pub configured_within_cell_advantage: f32,
    pub ambiguous: bool,
    pub initial_thresholds_pass: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FamilyGridDiscrimination {
    ConfiguredBest {
        configured: FamilyGridMatch,
    },
    AlternativeSizeBetter {
        configured: Option<FamilyGridMatch>,
        alternative: FamilyGridMatch,
    },
    AmbiguousOrInsufficientEvidence {
        configured: Option<FamilyGridMatch>,
        alternative: Option<FamilyGridMatch>,
    },
    SameGridAmbiguity {
        configured: Option<FamilyGridMatch>,
        competing: FamilyGridMatch,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FamilyGridDiscriminatorError {
    UnsupportedMarkerSize(u8),
    InvalidConfig,
    InvalidImage,
}

#[derive(Clone, Copy)]
struct Family {
    dictionary: &'static ArucoDictionary,
}

pub struct FamilyGridDiscriminator {
    configured: &'static ArucoDictionary,
    alternatives: Vec<Family>,
    config: FamilyGridDiscriminatorConfig,
}

impl FamilyGridDiscriminator {
    pub fn new(
        configured: &'static ArucoDictionary,
        alternatives: &[&'static ArucoDictionary],
    ) -> Result<Self, FamilyGridDiscriminatorError> {
        Self::with_config(
            configured,
            alternatives,
            FamilyGridDiscriminatorConfig::default(),
        )
    }

    pub fn with_config(
        configured: &'static ArucoDictionary,
        alternatives: &[&'static ArucoDictionary],
        config: FamilyGridDiscriminatorConfig,
    ) -> Result<Self, FamilyGridDiscriminatorError> {
        validate_marker_size(configured.marker_size)?;
        for dictionary in alternatives {
            validate_marker_size(dictionary.marker_size)?;
        }
        if !config.min_contrast.is_finite()
            || config.min_contrast < 0.0
            || !config.max_normalized_error.is_finite()
            || config.max_normalized_error < 0.0
            || !config.min_fit_advantage.is_finite()
            || config.min_fit_advantage < 0.0
        {
            return Err(FamilyGridDiscriminatorError::InvalidConfig);
        }

        let mut families = Vec::with_capacity(alternatives.len());
        for dictionary in alternatives {
            if dictionary.kind != configured.kind
                && !families
                    .iter()
                    .any(|family: &Family| family.dictionary.kind == dictionary.kind)
            {
                families.push(Family { dictionary });
            }
        }
        Ok(Self {
            configured,
            alternatives: families,
            config,
        })
    }

    pub fn discriminate(
        &self,
        args: FamilyGridDiscriminatorArgs<'_>,
    ) -> Result<FamilyGridDiscrimination, FamilyGridDiscriminatorError> {
        let required = args
            .width
            .checked_mul(args.height)
            .ok_or(FamilyGridDiscriminatorError::InvalidImage)?;
        if args.width == 0 || args.height == 0 || args.data.len() < required {
            return Err(FamilyGridDiscriminatorError::InvalidImage);
        }
        let Some(map) = perspective_map(args.quad) else {
            return Ok(FamilyGridDiscrimination::AmbiguousOrInsufficientEvidence {
                configured: None,
                alternative: None,
            });
        };

        let configured_bytes = marker_bytes(
            self.configured,
            args.configured_id,
            args.configured_rotation,
        );
        let configured = configured_bytes.map(|bytes| FamilyGridMatch {
            dictionary: self.configured.kind,
            marker_size: self.configured.marker_size,
            id: args.configured_id,
            rotation: args.configured_rotation,
            fit: photometric_fit(
                args.data,
                args.width,
                args.height,
                map,
                self.configured.marker_size,
                bytes,
            ),
        });

        let mut sampled_grids = [SampledGrid::default(); 4];
        let mut best_alternative = None;
        let mut same_grid_competitor = None;
        for family in &self.alternatives {
            let size = family.dictionary.marker_size;
            if size == self.configured.marker_size
                && let Some(bytes) = configured_bytes
                && let Some((id, rotation, competing_bytes)) =
                    find_codeword(family.dictionary, bytes)
            {
                same_grid_competitor = better_match(
                    same_grid_competitor,
                    FamilyGridMatch {
                        dictionary: family.dictionary.kind,
                        marker_size: size,
                        id,
                        rotation,
                        fit: photometric_fit(
                            args.data,
                            args.width,
                            args.height,
                            map,
                            size,
                            competing_bytes,
                        ),
                    },
                );
            }
            let grid_index = usize::from(size - MIN_MARKER_SIZE);
            if !sampled_grids[grid_index].sampled {
                sampled_grids[grid_index] =
                    sample_grid(args.data, args.width, args.height, map, size);
            }
            let sampled = sampled_grids[grid_index];
            let Some(candidate) = exact_decode_best_threshold_match(
                family.dictionary,
                sampled,
                args.data,
                args.width,
                args.height,
                map,
            ) else {
                continue;
            };
            if size == self.configured.marker_size {
                same_grid_competitor = better_match(same_grid_competitor, candidate);
            } else {
                best_alternative = better_match(best_alternative, candidate);
            }
        }

        if let (Some(configured), Some(competing)) = (configured, same_grid_competitor)
            && fit_is_accepted(competing.fit, self.config)
            && !alternative_decisively_better(best_alternative, configured, self.config)
        {
            return Ok(FamilyGridDiscrimination::SameGridAmbiguity {
                configured: Some(configured),
                competing,
            });
        }

        decide(configured, best_alternative, self.config)
    }

    pub fn configured_fit(
        &self,
        args: FamilyGridDiscriminatorArgs<'_>,
    ) -> Result<Option<FamilyGridPhotometricFit>, FamilyGridDiscriminatorError> {
        let required = args
            .width
            .checked_mul(args.height)
            .ok_or(FamilyGridDiscriminatorError::InvalidImage)?;
        if args.width == 0 || args.height == 0 || args.data.len() < required {
            return Err(FamilyGridDiscriminatorError::InvalidImage);
        }
        let Some(map) = perspective_map(args.quad) else {
            return Ok(None);
        };
        Ok(marker_bytes(
            self.configured,
            args.configured_id,
            args.configured_rotation,
        )
        .map(|bytes| {
            photometric_fit(
                args.data,
                args.width,
                args.height,
                map,
                self.configured.marker_size,
                bytes,
            )
        }))
    }

    pub fn larger_lattice_witness(
        &self,
        args: FamilyGridDiscriminatorArgs<'_>,
    ) -> Result<Option<FamilyGridLargerLatticeWitness>, FamilyGridDiscriminatorError> {
        validate_args(args)?;
        let Some(map) = perspective_map(args.quad) else {
            return Ok(None);
        };
        let Some(configured_bytes) = marker_bytes(
            self.configured,
            args.configured_id,
            args.configured_rotation,
        ) else {
            return Ok(None);
        };
        let configured_fit = photometric_fit(
            args.data,
            args.width,
            args.height,
            map,
            self.configured.marker_size,
            configured_bytes,
        );

        let mut candidates = Vec::new();
        let mut sampled_grids = [SampledGrid::default(); 4];
        for family in &self.alternatives {
            let size = family.dictionary.marker_size;
            if size <= self.configured.marker_size {
                continue;
            }
            let grid_index = usize::from(size - MIN_MARKER_SIZE);
            if !sampled_grids[grid_index].sampled {
                sampled_grids[grid_index] =
                    sample_grid(args.data, args.width, args.height, map, size);
            }
            collect_larger_lattice_candidates(
                family.dictionary,
                sampled_grids[grid_index],
                &mut candidates,
            );
        }

        let mut fitted = candidates
            .into_iter()
            .map(|candidate| FittedLatticeCandidate {
                candidate,
                fit: photometric_fit(
                    args.data,
                    args.width,
                    args.height,
                    map,
                    candidate.marker_size,
                    candidate.bytes,
                ),
            })
            .collect::<Vec<_>>();
        fitted.sort_by(compare_fitted_candidates);
        let Some(fallback) = fitted.first().copied() else {
            return Ok(None);
        };
        let selected = fitted.iter().copied().find(|candidate| {
            let ambiguous = fitted.iter().copied().any(|competitor| {
                competitor.candidate.marker_size == candidate.candidate.marker_size
                    && competitor.candidate.bytes != candidate.candidate.bytes
                    && witness_candidates_are_ambiguous(*candidate, competitor)
            });
            !ambiguous
                && witness_candidate_passes(
                    *candidate,
                    self.configured.marker_size,
                    configured_fit,
                    self.config,
                )
        });
        let best = selected.unwrap_or(fallback);
        let ambiguous = fitted.iter().copied().any(|competitor| {
            competitor.candidate.marker_size == best.candidate.marker_size
                && competitor.candidate.bytes != best.candidate.bytes
                && witness_candidates_are_ambiguous(best, competitor)
        });
        let configured_error_advantage =
            configured_fit.normalized_error - best.fit.normalized_error;
        let configured_within_cell_advantage =
            configured_fit.within_cell_error - best.fit.within_cell_error;
        let initial_thresholds_pass = selected.is_some();
        Ok(Some(FamilyGridLargerLatticeWitness {
            dictionary: best.candidate.dictionary,
            marker_size: best.candidate.marker_size,
            id: best.candidate.id,
            rotation: best.candidate.rotation,
            hamming: best.candidate.hamming,
            threshold: best.candidate.threshold,
            fit: best.fit,
            configured_error_advantage,
            configured_within_cell_advantage,
            ambiguous,
            initial_thresholds_pass,
        }))
    }
}

fn validate_args(
    args: FamilyGridDiscriminatorArgs<'_>,
) -> Result<(), FamilyGridDiscriminatorError> {
    let required = args
        .width
        .checked_mul(args.height)
        .ok_or(FamilyGridDiscriminatorError::InvalidImage)?;
    if args.width == 0 || args.height == 0 || args.data.len() < required {
        Err(FamilyGridDiscriminatorError::InvalidImage)
    } else {
        Ok(())
    }
}

fn decide(
    configured: Option<FamilyGridMatch>,
    alternative: Option<FamilyGridMatch>,
    config: FamilyGridDiscriminatorConfig,
) -> Result<FamilyGridDiscrimination, FamilyGridDiscriminatorError> {
    let configured_ok = configured.is_some_and(|candidate| fit_is_accepted(candidate.fit, config));
    let alternative_ok =
        alternative.is_some_and(|candidate| fit_is_accepted(candidate.fit, config));
    Ok(match (configured_ok, alternative_ok) {
        (true, true) => {
            let configured = configured.expect("accepted configured match exists");
            let alternative = alternative.expect("accepted alternative match exists");
            let advantage = configured.fit.normalized_error - alternative.fit.normalized_error;
            if advantage >= config.min_fit_advantage {
                FamilyGridDiscrimination::AlternativeSizeBetter {
                    configured: Some(configured),
                    alternative,
                }
            } else if advantage <= -config.min_fit_advantage {
                FamilyGridDiscrimination::ConfiguredBest { configured }
            } else {
                FamilyGridDiscrimination::AmbiguousOrInsufficientEvidence {
                    configured: Some(configured),
                    alternative: Some(alternative),
                }
            }
        }
        (true, false) => FamilyGridDiscrimination::ConfiguredBest {
            configured: configured.expect("accepted configured match exists"),
        },
        (false, true) => FamilyGridDiscrimination::AlternativeSizeBetter {
            configured,
            alternative: alternative.expect("accepted alternative match exists"),
        },
        (false, false) => FamilyGridDiscrimination::AmbiguousOrInsufficientEvidence {
            configured,
            alternative,
        },
    })
}

fn alternative_decisively_better(
    alternative: Option<FamilyGridMatch>,
    configured: FamilyGridMatch,
    config: FamilyGridDiscriminatorConfig,
) -> bool {
    alternative.is_some_and(|alternative| {
        fit_is_accepted(alternative.fit, config)
            && configured.fit.normalized_error - alternative.fit.normalized_error
                >= config.min_fit_advantage
    })
}

fn better_match(
    current: Option<FamilyGridMatch>,
    candidate: FamilyGridMatch,
) -> Option<FamilyGridMatch> {
    match current {
        Some(current) if current.fit.normalized_error <= candidate.fit.normalized_error => {
            Some(current)
        }
        _ => Some(candidate),
    }
}

fn fit_is_accepted(fit: FamilyGridPhotometricFit, config: FamilyGridDiscriminatorConfig) -> bool {
    fit.contrast >= config.min_contrast && fit.normalized_error <= config.max_normalized_error
}

#[derive(Clone, Copy)]
struct SampledGrid {
    packed: [u8; 7],
    payload_values: [u8; 49],
    payload_count: u8,
    sampled: bool,
}

impl Default for SampledGrid {
    fn default() -> Self {
        Self {
            packed: [0; 7],
            payload_values: [0; 49],
            payload_count: 0,
            sampled: false,
        }
    }
}

#[derive(Clone, Copy)]
struct LatticeCandidate {
    dictionary: ArucoDictionaryKind,
    marker_size: u8,
    id: u32,
    rotation: u8,
    hamming: u8,
    threshold: u8,
    bytes: [u8; 7],
}

#[derive(Clone, Copy)]
struct FittedLatticeCandidate {
    candidate: LatticeCandidate,
    fit: FamilyGridPhotometricFit,
}

fn collect_larger_lattice_candidates(
    dictionary: &'static ArucoDictionary,
    sampled: SampledGrid,
    candidates: &mut Vec<LatticeCandidate>,
) {
    let mut thresholds = Vec::with_capacity(50);
    thresholds.push((
        otsu_threshold(&sampled.payload_values[..usize::from(sampled.payload_count)]),
        sampled.packed,
    ));
    threshold_sweep(sampled, |threshold, packed| {
        if !thresholds.iter().any(|item| item.1 == packed) {
            thresholds.push((threshold, packed));
        }
    });

    let byte_count = (usize::from(dictionary.marker_size).pow(2)).div_ceil(8);
    for (threshold, packed) in thresholds {
        for rotation in 0..4usize {
            let mut nearest_hamming = u8::MAX;
            let mut nearest = Vec::new();
            for marker in dictionary.marker_iter() {
                let bytes = marker.rotations[rotation];
                let hamming = hamming_bytes(packed, bytes, byte_count);
                if hamming > MAX_WITNESS_HAMMING {
                    continue;
                }
                match hamming.cmp(&nearest_hamming) {
                    std::cmp::Ordering::Less => {
                        nearest_hamming = hamming;
                        nearest.clear();
                        nearest.push((marker.id, bytes));
                    }
                    std::cmp::Ordering::Equal => nearest.push((marker.id, bytes)),
                    std::cmp::Ordering::Greater => {}
                }
            }
            for (id, bytes) in nearest {
                insert_physical_candidate(
                    candidates,
                    LatticeCandidate {
                        dictionary: dictionary.kind,
                        marker_size: dictionary.marker_size,
                        id,
                        rotation: rotation as u8,
                        hamming: nearest_hamming,
                        threshold,
                        bytes,
                    },
                );
            }
        }
    }
}

fn threshold_sweep(sampled: SampledGrid, mut visit: impl FnMut(u8, [u8; 7])) {
    let count = usize::from(sampled.payload_count);
    let mut sorted = [(0u8, 0u8); 49];
    for (index, value) in sampled.payload_values[..count].iter().copied().enumerate() {
        sorted[index] = (value, index as u8);
    }
    sorted[..count].sort_unstable_by_key(|item| item.0);
    let mut packed = [0xffu8; 7];
    let used_bits = count % 8;
    if used_bits != 0 {
        packed[count / 8] = 0xff << (8 - used_bits);
    }
    for byte in packed.iter_mut().skip(count.div_ceil(8)) {
        *byte = 0;
    }
    let mut start = 0usize;
    while start < count {
        let threshold = sorted[start].0;
        let mut end = start + 1;
        while end < count && sorted[end].0 == threshold {
            end += 1;
        }
        for &(_, index) in &sorted[start..end] {
            let index = usize::from(index);
            packed[index / 8] &= !(1 << (7 - index % 8));
        }
        start = end;
        if start < count {
            visit(threshold, packed);
        }
    }
}

fn insert_physical_candidate(candidates: &mut Vec<LatticeCandidate>, candidate: LatticeCandidate) {
    if let Some(existing) = candidates.iter_mut().find(|existing| {
        existing.marker_size == candidate.marker_size && existing.bytes == candidate.bytes
    }) {
        if candidate.hamming < existing.hamming {
            *existing = candidate;
        }
    } else {
        candidates.push(candidate);
    }
}

fn compare_fitted_candidates(
    lhs: &FittedLatticeCandidate,
    rhs: &FittedLatticeCandidate,
) -> std::cmp::Ordering {
    lhs.fit
        .normalized_error
        .total_cmp(&rhs.fit.normalized_error)
        .then_with(|| {
            lhs.fit
                .within_cell_error
                .total_cmp(&rhs.fit.within_cell_error)
        })
        .then_with(|| lhs.candidate.hamming.cmp(&rhs.candidate.hamming))
        .then_with(|| rhs.fit.contrast.total_cmp(&lhs.fit.contrast))
}

fn witness_candidates_are_ambiguous(
    best: FittedLatticeCandidate,
    runner_up: FittedLatticeCandidate,
) -> bool {
    (runner_up.fit.normalized_error - best.fit.normalized_error).abs() < 0.035
        && (runner_up.fit.within_cell_error - best.fit.within_cell_error).abs() < 0.035
}

fn witness_candidate_passes(
    candidate: FittedLatticeCandidate,
    configured_marker_size: u8,
    configured_fit: FamilyGridPhotometricFit,
    config: FamilyGridDiscriminatorConfig,
) -> bool {
    let size_delta = candidate
        .candidate
        .marker_size
        .saturating_sub(configured_marker_size);
    let max_hamming = if size_delta == 1 { 1 } else { 2 };
    candidate.fit.contrast >= config.min_contrast
        && candidate.fit.normalized_error <= config.max_normalized_error
        && candidate.fit.within_cell_error <= MAX_WITNESS_WITHIN_CELL_ERROR
        && configured_fit.normalized_error - candidate.fit.normalized_error
            >= config.min_fit_advantage
        && configured_fit.within_cell_error - candidate.fit.within_cell_error
            >= config.min_fit_advantage
        && candidate.candidate.hamming <= max_hamming
}

fn sample_grid(
    data: &[u8],
    width: usize,
    height: usize,
    map: PerspectiveTransform,
    marker_size: u8,
) -> SampledGrid {
    let total_grid = usize::from(marker_size) + 2;
    let mut values = [0u8; MAX_GRID_CELLS];
    let mut count = 0usize;
    for gy in 0..total_grid {
        for gx in 0..total_grid {
            values[count] = sample_luma_bilinear(
                data,
                width,
                height,
                map.apply(PointF {
                    x: (gx as f32 + 0.5) / total_grid as f32,
                    y: (gy as f32 + 0.5) / total_grid as f32,
                }),
            );
            count += 1;
        }
    }
    let threshold = otsu_threshold(&values[..count]);
    let mut packed = [0u8; 7];
    let mut payload_values = [0u8; 49];
    let mut payload_count = 0usize;
    for y in 0..usize::from(marker_size) {
        for x in 0..usize::from(marker_size) {
            let index = y * usize::from(marker_size) + x;
            let grid_index = (y + 1) * total_grid + x + 1;
            payload_values[payload_count] = values[grid_index];
            payload_count += 1;
            if values[grid_index] > threshold {
                packed[index / 8] |= 1 << (7 - index % 8);
            }
        }
    }
    SampledGrid {
        packed,
        payload_values,
        payload_count: payload_count as u8,
        sampled: true,
    }
}

fn photometric_fit(
    data: &[u8],
    width: usize,
    height: usize,
    map: PerspectiveTransform,
    marker_size: u8,
    bytes: [u8; 7],
) -> FamilyGridPhotometricFit {
    let total_grid = usize::from(marker_size) + 2;
    let mut sample_values = [0u8; MAX_GRID_CELLS * CELL_SAMPLE_OFFSETS.len()];
    let mut sample_white = [false; MAX_GRID_CELLS * CELL_SAMPLE_OFFSETS.len()];
    let mut sample_count = 0usize;
    let mut dark_sum = 0.0f32;
    let mut dark_count = 0u16;
    let mut white_sum = 0.0f32;
    let mut white_count = 0u16;
    for gy in 0..total_grid {
        for gx in 0..total_grid {
            let white = expected_white(marker_size, bytes, gx, gy);
            for (offset_x, offset_y) in CELL_SAMPLE_OFFSETS {
                let value = f32::from(sample_luma_bilinear(
                    data,
                    width,
                    height,
                    map.apply(PointF {
                        x: (gx as f32 + 0.5 + offset_x) / total_grid as f32,
                        y: (gy as f32 + 0.5 + offset_y) / total_grid as f32,
                    }),
                ));
                sample_values[sample_count] = value as u8;
                sample_white[sample_count] = white;
                sample_count += 1;
                if white {
                    white_sum += value;
                    white_count += 1;
                } else {
                    dark_sum += value;
                    dark_count += 1;
                }
            }
        }
    }
    if dark_count == 0 || white_count == 0 {
        return FamilyGridPhotometricFit::default();
    }
    let dark = dark_sum / f32::from(dark_count);
    let white = white_sum / f32::from(white_count);
    let contrast = white - dark;
    if contrast <= 0.0 {
        return FamilyGridPhotometricFit {
            contrast,
            normalized_error: f32::INFINITY,
            within_cell_error: f32::INFINITY,
            sample_count: dark_count + white_count,
        };
    }

    let mut absolute_error = 0.0f32;
    for index in 0..sample_count {
        let expected = if sample_white[index] { white } else { dark };
        absolute_error += (f32::from(sample_values[index]) - expected).abs();
    }
    let mut within_cell_error = 0.0f32;
    let mut within_cell_samples = 0usize;
    for cell in sample_values[..sample_count].chunks_exact(CELL_SAMPLE_OFFSETS.len()) {
        let center = f32::from(cell[0]);
        for value in &cell[1..] {
            within_cell_error += (f32::from(*value) - center).abs();
            within_cell_samples += 1;
        }
    }
    FamilyGridPhotometricFit {
        contrast,
        normalized_error: absolute_error / (sample_count as f32 * contrast),
        within_cell_error: within_cell_error / (within_cell_samples.max(1) as f32 * contrast),
        sample_count: sample_count as u16,
    }
}

fn expected_white(marker_size: u8, bytes: [u8; 7], gx: usize, gy: usize) -> bool {
    let total_grid = usize::from(marker_size) + 2;
    if gx == 0 || gy == 0 || gx + 1 == total_grid || gy + 1 == total_grid {
        false
    } else {
        marker_bit(bytes, (gy - 1) * usize::from(marker_size) + (gx - 1))
    }
}

fn exact_decode_best_threshold_match(
    dictionary: &'static ArucoDictionary,
    sampled: SampledGrid,
    data: &[u8],
    width: usize,
    height: usize,
    map: PerspectiveTransform,
) -> Option<FamilyGridMatch> {
    let mut best =
        find_codeword(dictionary, sampled.packed).map(|(id, rotation, bytes)| FamilyGridMatch {
            dictionary: dictionary.kind,
            marker_size: dictionary.marker_size,
            id,
            rotation,
            fit: photometric_fit(data, width, height, map, dictionary.marker_size, bytes),
        });
    let count = usize::from(sampled.payload_count);
    let mut sorted = [(0u8, 0u8); 49];
    for (index, value) in sampled.payload_values[..count].iter().copied().enumerate() {
        sorted[index] = (value, index as u8);
    }
    sorted[..count].sort_unstable_by_key(|item| item.0);
    let mut packed = [0xffu8; 7];
    let used_bits = count % 8;
    if used_bits != 0 {
        packed[count / 8] = 0xff << (8 - used_bits);
    }
    for byte in packed.iter_mut().skip(count.div_ceil(8)) {
        *byte = 0;
    }
    let mut start = 0usize;
    while start < count {
        let value = sorted[start].0;
        let mut end = start + 1;
        while end < count && sorted[end].0 == value {
            end += 1;
        }
        for &(_, index) in &sorted[start..end] {
            let index = usize::from(index);
            packed[index / 8] &= !(1 << (7 - index % 8));
        }
        start = end;
        if start < count
            && let Some((id, rotation, bytes)) = find_codeword(dictionary, packed)
        {
            best = better_match(
                best,
                FamilyGridMatch {
                    dictionary: dictionary.kind,
                    marker_size: dictionary.marker_size,
                    id,
                    rotation,
                    fit: photometric_fit(data, width, height, map, dictionary.marker_size, bytes),
                },
            );
        }
    }
    best
}

fn find_codeword(
    dictionary: &'static ArucoDictionary,
    packed: [u8; 7],
) -> Option<(u32, u8, [u8; 7])> {
    let byte_count = (usize::from(dictionary.marker_size).pow(2)).div_ceil(8);
    for marker in dictionary.marker_iter() {
        for (rotation, bytes) in marker.rotations.iter().enumerate() {
            if packed[..byte_count] == bytes[..byte_count] {
                return Some((marker.id, rotation as u8, *bytes));
            }
        }
    }
    None
}

fn marker_bytes(dictionary: &'static ArucoDictionary, id: u32, rotation: u8) -> Option<[u8; 7]> {
    dictionary
        .marker_iter()
        .find(|marker| marker.id == id)
        .and_then(|marker| marker.rotations.get(usize::from(rotation)))
        .copied()
}

fn perspective_map(quad: ArucoQuad) -> Option<PerspectiveTransform> {
    let p00 = quad.corners[0];
    let p10 = quad.corners[1];
    let p11 = quad.corners[2];
    let p01 = quad.corners[3];
    let (p00x, p00y) = (p00.x as f32, p00.y as f32);
    let (p10x, p10y) = (p10.x as f32, p10.y as f32);
    let (p11x, p11y) = (p11.x as f32, p11.y as f32);
    let (p01x, p01y) = (p01.x as f32, p01.y as f32);
    let dx3 = p00x - p10x + p11x - p01x;
    let dy3 = p00y - p10y + p11y - p01y;
    let (a31, a32) = if dx3.abs() <= f32::EPSILON && dy3.abs() <= f32::EPSILON {
        (0.0, 0.0)
    } else {
        let dx1 = p10x - p11x;
        let dx2 = p01x - p11x;
        let dy1 = p10y - p11y;
        let dy2 = p01y - p11y;
        let denominator = dx1.mul_add(dy2, -dx2 * dy1);
        if denominator.abs() <= 1.0e-6 {
            return None;
        }
        (
            dx3.mul_add(dy2, -dx2 * dy3) / denominator,
            dx1.mul_add(dy3, -dx3 * dy1) / denominator,
        )
    };
    Some(PerspectiveTransform::new([
        [p10x - p00x + a31 * p10x, p01x - p00x + a32 * p01x, p00x],
        [p10y - p00y + a31 * p10y, p01y - p00y + a32 * p01y, p00y],
        [a31, a32, 1.0],
    ]))
}

fn sample_luma_bilinear(data: &[u8], width: usize, height: usize, point: Option<PointF>) -> u8 {
    let Some(point) = point else {
        return 0;
    };
    let x = point.x.clamp(0.0, width.saturating_sub(1) as f32);
    let y = point.y.clamp(0.0, height.saturating_sub(1) as f32);
    let x0 = x.floor() as usize;
    let y0 = y.floor() as usize;
    let x1 = (x0 + 1).min(width - 1);
    let y1 = (y0 + 1).min(height - 1);
    let fx = x - x0 as f32;
    let fy = y - y0 as f32;
    let top =
        f32::from(data[y0 * width + x0]).mul_add(1.0 - fx, f32::from(data[y0 * width + x1]) * fx);
    let bottom =
        f32::from(data[y1 * width + x0]).mul_add(1.0 - fx, f32::from(data[y1 * width + x1]) * fx);
    top.mul_add(1.0 - fy, bottom * fy).round() as u8
}

fn otsu_threshold(values: &[u8]) -> u8 {
    let mut histogram = [0u16; 256];
    let mut total_sum = 0u32;
    for value in values {
        histogram[usize::from(*value)] += 1;
        total_sum += u32::from(*value);
    }
    let mut background_count = 0u32;
    let mut background_sum = 0u32;
    let mut best_variance = -1.0f32;
    let mut best = 127u8;
    for (level, count) in histogram.into_iter().enumerate() {
        background_count += u32::from(count);
        if background_count == 0 {
            continue;
        }
        let foreground_count = values.len() as u32 - background_count;
        if foreground_count == 0 {
            break;
        }
        background_sum += level as u32 * u32::from(count);
        let background_mean = background_sum as f32 / background_count as f32;
        let foreground_mean = (total_sum - background_sum) as f32 / foreground_count as f32;
        let variance = background_count as f32
            * foreground_count as f32
            * (background_mean - foreground_mean).powi(2);
        if variance > best_variance {
            best_variance = variance;
            best = level as u8;
        }
    }
    best
}

fn validate_marker_size(marker_size: u8) -> Result<(), FamilyGridDiscriminatorError> {
    if (MIN_MARKER_SIZE..=MAX_MARKER_SIZE).contains(&marker_size) {
        Ok(())
    } else {
        Err(FamilyGridDiscriminatorError::UnsupportedMarkerSize(
            marker_size,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ArucoMarker, dictionary};
    use eidos_geometry::PointI;

    const WIDTH: usize = 180;
    const HEIGHT: usize = 150;

    #[test]
    fn configured_family_wins_under_perspective_blur() {
        let configured = dictionary(ArucoDictionaryKind::Aruco5x5_50);
        let alternatives = [
            dictionary(ArucoDictionaryKind::Aruco4x4_50),
            dictionary(ArucoDictionaryKind::Aruco6x6_50),
            dictionary(ArucoDictionaryKind::Aruco7x7_50),
        ];
        let discriminator = FamilyGridDiscriminator::new(configured, &alternatives).unwrap();
        let quad = perspective_quad();
        let mut image = render_marker(configured, 7, 1, quad, 24, 220);
        box_blur(&mut image, WIDTH, HEIGHT);

        let result = discriminator
            .discriminate(args(&image, quad, 7, 1))
            .unwrap();
        assert!(matches!(
            result,
            FamilyGridDiscrimination::ConfiguredBest { configured }
                if configured.fit.contrast > 100.0
        ));
    }

    #[test]
    fn exact_alternative_size_wins_for_synthetic_perspective_marker() {
        let configured = dictionary(ArucoDictionaryKind::Aruco4x4_50);
        let alternative = dictionary(ArucoDictionaryKind::Aruco6x6_50);
        let discriminator = FamilyGridDiscriminator::new(configured, &[alternative]).unwrap();
        let quad = perspective_quad();
        let image = render_marker(alternative, 11, 2, quad, 18, 205);

        let result = discriminator
            .discriminate(args(&image, quad, 3, 0))
            .unwrap();
        assert!(matches!(
            result,
            FamilyGridDiscrimination::AlternativeSizeBetter { alternative, .. }
                if alternative.marker_size == 6 && alternative.id == 11
        ));
    }

    #[test]
    fn larger_lattice_witness_survives_two_payload_bit_errors() {
        let configured = dictionary(ArucoDictionaryKind::Aruco4x4_50);
        let alternative = dictionary(ArucoDictionaryKind::Aruco6x6_50);
        let discriminator = FamilyGridDiscriminator::new(configured, &[alternative]).unwrap();
        let quad = perspective_quad();
        let mut image = render_marker(alternative, 11, 2, quad, 18, 205);
        flip_payload_cell(&mut image, alternative, 11, 2, quad, 0, 18, 205);
        flip_payload_cell(&mut image, alternative, 11, 2, quad, 17, 18, 205);

        let witness = discriminator
            .larger_lattice_witness(args(&image, quad, 3, 0))
            .unwrap()
            .unwrap();
        assert_eq!(witness.marker_size, 6);
        assert_eq!(witness.id, 11);
        assert_eq!(witness.rotation, 2);
        assert_eq!(witness.hamming, 2);
        assert!(witness.initial_thresholds_pass);
        assert!(!witness.ambiguous);
    }

    #[test]
    fn correct_configured_lattice_has_no_passing_larger_witness() {
        let configured = dictionary(ArucoDictionaryKind::Aruco5x5_50);
        let alternatives = [
            dictionary(ArucoDictionaryKind::Aruco6x6_50),
            dictionary(ArucoDictionaryKind::Aruco7x7_50),
        ];
        let discriminator = FamilyGridDiscriminator::new(configured, &alternatives).unwrap();
        let quad = perspective_quad();
        let image = render_marker(configured, 7, 1, quad, 18, 205);

        let witness = discriminator
            .larger_lattice_witness(args(&image, quad, 7, 1))
            .unwrap();
        assert!(witness.is_none_or(|witness| !witness.initial_thresholds_pass));
    }

    #[test]
    fn low_contrast_is_insufficient_evidence() {
        let configured = dictionary(ArucoDictionaryKind::Aruco7x7_50);
        let discriminator = FamilyGridDiscriminator::new(configured, &[]).unwrap();
        let quad = perspective_quad();
        let image = render_marker(configured, 4, 0, quad, 119, 126);

        assert!(matches!(
            discriminator
                .discriminate(args(&image, quad, 4, 0))
                .unwrap(),
            FamilyGridDiscrimination::AmbiguousOrInsufficientEvidence { .. }
        ));
    }

    #[test]
    fn overlapping_rendered_codeword_is_same_grid_ambiguity() {
        static SHARED: &[ArucoMarker] = &[ArucoMarker {
            id: 0,
            rotations: [[0b1010_0101, 0b0110_1001, 0, 0, 0, 0, 0]; 4],
        }];
        static CHUNKS: &[&[ArucoMarker]] = &[SHARED];
        static CONFIGURED: ArucoDictionary = ArucoDictionary {
            kind: ArucoDictionaryKind::Aruco4x4_50,
            marker_size: 4,
            marker_count: 1,
            max_correction_bits: 0,
            marker_chunks: CHUNKS,
        };
        static COMPETING: ArucoDictionary = ArucoDictionary {
            kind: ArucoDictionaryKind::AprilTag16h5,
            marker_size: 4,
            marker_count: 1,
            max_correction_bits: 0,
            marker_chunks: CHUNKS,
        };
        let discriminator = FamilyGridDiscriminator::new(&CONFIGURED, &[&COMPETING]).unwrap();
        let quad = perspective_quad();
        let mut image = render_marker(&CONFIGURED, 0, 0, quad, 20, 230);
        corrupt_payload_center(&mut image, quad, 4, 0, 20);

        assert!(matches!(
            discriminator
                .discriminate(args(&image, quad, 0, 0))
                .unwrap(),
            FamilyGridDiscrimination::SameGridAmbiguity { .. }
        ));
    }

    fn args<'a>(
        data: &'a [u8],
        quad: ArucoQuad,
        configured_id: u32,
        configured_rotation: u8,
    ) -> FamilyGridDiscriminatorArgs<'a> {
        FamilyGridDiscriminatorArgs {
            data,
            width: WIDTH,
            height: HEIGHT,
            quad,
            configured_id,
            configured_rotation,
        }
    }

    fn perspective_quad() -> ArucoQuad {
        ArucoQuad {
            corners: [
                PointI { x: 31, y: 19 },
                PointI { x: 153, y: 31 },
                PointI { x: 137, y: 132 },
                PointI { x: 19, y: 112 },
            ],
        }
    }

    fn render_marker(
        dictionary: &'static ArucoDictionary,
        id: u32,
        rotation: u8,
        quad: ArucoQuad,
        dark: u8,
        white: u8,
    ) -> Vec<u8> {
        let bytes = marker_bytes(dictionary, id, rotation).unwrap();
        let inverse = perspective_map(quad).unwrap().inverse().unwrap();
        let total_grid = usize::from(dictionary.marker_size) + 2;
        let mut image = vec![240u8; WIDTH * HEIGHT];
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let Some(uv) = inverse.apply(PointF {
                    x: x as f32,
                    y: y as f32,
                }) else {
                    continue;
                };
                if !(0.0..1.0).contains(&uv.x) || !(0.0..1.0).contains(&uv.y) {
                    continue;
                }
                let gx = (uv.x * total_grid as f32).floor() as usize;
                let gy = (uv.y * total_grid as f32).floor() as usize;
                image[y * WIDTH + x] = if expected_white(dictionary.marker_size, bytes, gx, gy) {
                    white
                } else {
                    dark
                };
            }
        }
        image
    }

    fn box_blur(image: &mut [u8], width: usize, height: usize) {
        let source = image.to_vec();
        for y in 0..height {
            for x in 0..width {
                let mut sum = 0u16;
                let mut count = 0u16;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let sx = (x as i32 + dx).clamp(0, width as i32 - 1) as usize;
                        let sy = (y as i32 + dy).clamp(0, height as i32 - 1) as usize;
                        sum += u16::from(source[sy * width + sx]);
                        count += 1;
                    }
                }
                image[y * width + x] = (sum / count) as u8;
            }
        }
    }

    fn corrupt_payload_center(
        image: &mut [u8],
        quad: ArucoQuad,
        marker_size: usize,
        payload_index: usize,
        value: u8,
    ) {
        let total_grid = marker_size + 2;
        let x = payload_index % marker_size + 1;
        let y = payload_index / marker_size + 1;
        let point = perspective_map(quad)
            .unwrap()
            .apply(PointF {
                x: (x as f32 + 0.5) / total_grid as f32,
                y: (y as f32 + 0.5) / total_grid as f32,
            })
            .unwrap();
        let center_x = point.x.round() as i32;
        let center_y = point.y.round() as i32;
        for dy in -2..=2 {
            for dx in -2..=2 {
                let px = (center_x + dx).clamp(0, WIDTH as i32 - 1) as usize;
                let py = (center_y + dy).clamp(0, HEIGHT as i32 - 1) as usize;
                image[py * WIDTH + px] = value;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn flip_payload_cell(
        image: &mut [u8],
        dictionary: &'static ArucoDictionary,
        id: u32,
        rotation: u8,
        quad: ArucoQuad,
        payload_index: usize,
        dark: u8,
        white: u8,
    ) {
        let bytes = marker_bytes(dictionary, id, rotation).unwrap();
        let inverse = perspective_map(quad).unwrap().inverse().unwrap();
        let marker_size = usize::from(dictionary.marker_size);
        let total_grid = marker_size + 2;
        let target_x = payload_index % marker_size + 1;
        let target_y = payload_index / marker_size + 1;
        let value = if marker_bit(bytes, payload_index) {
            dark
        } else {
            white
        };
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let Some(uv) = inverse.apply(PointF {
                    x: x as f32,
                    y: y as f32,
                }) else {
                    continue;
                };
                let gx = (uv.x * total_grid as f32).floor() as usize;
                let gy = (uv.y * total_grid as f32).floor() as usize;
                if gx == target_x && gy == target_y {
                    image[y * WIDTH + x] = value;
                }
            }
        }
    }
}
