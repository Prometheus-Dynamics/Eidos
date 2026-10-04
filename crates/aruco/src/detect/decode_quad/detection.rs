use super::grid::{
    GridSource, MAX_GRID_CELLS, key_bit_for_index, otsu_dark_level, payload_key_above,
    sample_full_grid_mean3x3, verify_decoded_grid,
};
use super::*;

impl QuadDetectionDecoder {
    /// Decoder with the default per-quad adaptive policy,
    /// [`QuadDecodePolicy::default`]: 3x3-mean cells thresholded per quad
    /// with Otsu over the whole grid, then [`DecodeVerificationConfig`].
    ///
    /// This default changed: it used to sample one pixel per cell against a
    /// global threshold of 128. Use [`Self::new_with_policy`] with
    /// [`QuadDecodePolicy::POINT_128`] to keep that behaviour.
    pub fn new(dictionary: &'static ArucoDictionary, max_correction_bits: u8) -> Self {
        Self::new_with_policy(dictionary, max_correction_bits, QuadDecodePolicy::default())
    }

    /// Decoder for `dictionary` with one border cell and `policy`.
    pub fn new_with_policy(
        dictionary: &'static ArucoDictionary,
        max_correction_bits: u8,
        policy: QuadDecodePolicy,
    ) -> Self {
        Self::new_with_config(
            dictionary,
            QuadDetectionDecoderConfig {
                max_correction_bits,
                sampler: BitGridSamplerConfig {
                    marker_size: dictionary.marker_size,
                    threshold: policy.threshold,
                    border_bits: 1,
                    sample_mode: policy.sample_mode,
                },
            },
        )
        .with_verification(policy.verification)
    }

    /// Decoder with an explicit sampler configuration and no verification;
    /// add it with [`Self::with_verification`].
    pub fn new_with_config(
        dictionary: &'static ArucoDictionary,
        config: QuadDetectionDecoderConfig,
    ) -> Self {
        debug_assert_eq!(
            config.sampler.marker_size, dictionary.marker_size,
            "sampler marker size must match dictionary marker size"
        );
        Self {
            decoder: QuadDecoder::new(dictionary).max_correction_bits(config.max_correction_bits),
            sampler: BitGridSampler::new(config.sampler),
            verification: None,
            detections: ArucoDetections::default(),
            last_report: DecodeQuadsReport::default(),
        }
    }

    /// Checks every decode against its sampled grid (see
    /// [`DecodeVerificationConfig`]); `None` turns the check off. With
    /// verification on, decode always runs on the calling thread.
    pub fn with_verification(mut self, verification: Option<DecodeVerificationConfig>) -> Self {
        self.verification = verification;
        self
    }

    pub fn verification(&self) -> Option<DecodeVerificationConfig> {
        self.verification
    }

    pub fn apply(&mut self, args: DecodeQuadsArgs<'_>) -> EidosResult<&ArucoDetections> {
        self.last_report = decode_quads_into(
            &self.decoder,
            &mut self.sampler,
            self.verification,
            args,
            &mut self.detections,
        )?;
        Ok(&self.detections)
    }

    pub fn apply_into(
        &mut self,
        args: DecodeQuadsArgs<'_>,
        detections: &mut ArucoDetections,
    ) -> EidosResult<()> {
        self.last_report = decode_quads_into(
            &self.decoder,
            &mut self.sampler,
            self.verification,
            args,
            detections,
        )?;
        Ok(())
    }

    pub fn last_report(&self) -> DecodeQuadsReport {
        self.last_report
    }
}

fn decode_quads_into(
    decoder: &QuadDecoder,
    sampler: &mut BitGridSampler,
    verification: Option<DecodeVerificationConfig>,
    args: DecodeQuadsArgs<'_>,
    detections: &mut ArucoDetections,
) -> EidosResult<DecodeQuadsReport> {
    detections.items.clear();
    if detections.items.capacity() < args.quads.items.len() {
        detections.items.reserve(args.quads.items.len());
    }
    let mut report = DecodeQuadsReport {
        input_count: args.quads.items.len(),
        ..DecodeQuadsReport::default()
    };
    let descriptor = args.frame.descriptor();
    let width = descriptor.width as i32;
    let height = descriptor.height as i32;
    let adaptive_sample_mode = matches!(
        sampler.config.sample_mode,
        BitGridSampleMode::Mean3x3BestHamming
            | BitGridSampleMode::Mean3x3BestHammingPerspective
            | BitGridSampleMode::Mean3x3BorderSweep3
            | BitGridSampleMode::Mean3x3MinMax
            | BitGridSampleMode::Mean3x3ThresholdSweep5
            | BitGridSampleMode::Mean3x3ThresholdSweep7
    );
    let grid_sample_mode = sampler.config.sample_mode == BitGridSampleMode::Mean3x3Otsu;
    let adaptive_rows = if adaptive_sample_mode {
        Some(luma_source(args.frame, LumaPolicy::PreferNative)?.rows()?)
    } else {
        None
    };
    let grid_source = if grid_sample_mode || verification.is_some() {
        Some(GridSource::from_frame(args.frame)?)
    } else {
        None
    };
    let marker_size = sampler.config.marker_size as usize;
    let border_bits = sampler.config.border_bits as usize;
    let sample_size = marker_size + border_bits * 2;
    #[cfg(feature = "rayon")]
    let parallel_min_quads = crate::runtime_env::decode_parallel_adaptive_min_quads();
    #[cfg(feature = "rayon")]
    {
        if adaptive_sample_mode
            && verification.is_none()
            && parallel_adaptive_contiguous_supported(sampler.config.sample_mode)
            && args.quads.items.len() >= parallel_min_quads
            && let Some(rows) = adaptive_rows.as_ref()
            && let Some(data) = rows.contiguous_data()
        {
            let data_width = rows.width();
            let data_height = rows.len();
            if data_width > 0
                && data_height > 0
                && data.len() >= data_width.saturating_mul(data_height)
            {
                return decode_quads_into_parallel_adaptive_contiguous(
                    decoder,
                    sampler.config,
                    args.quads,
                    detections,
                    report,
                    width,
                    height,
                    data,
                    data_width,
                    data_height,
                );
            }
        }
    }
    let mut grid = [0u8; MAX_GRID_CELLS];
    for quad in &args.quads.items {
        if quad
            .corners
            .iter()
            .any(|point| point.x < 0 || point.y < 0 || point.x >= width || point.y >= height)
        {
            report.sampler_out_of_bounds_count =
                report.sampler_out_of_bounds_count.saturating_add(1);
        }
        let mut grid_count = 0usize;
        let sampled = if let (true, Some(source)) = (grid_sample_mode, grid_source) {
            grid_count = sample_full_grid_mean3x3(source, quad, sample_size, &mut grid)?;
            otsu_grid_decode(
                decoder,
                &grid[..grid_count],
                sample_size,
                border_bits,
                marker_size,
                sampler.config.threshold,
            )
        } else if adaptive_sample_mode {
            let mut values = [0u8; 49];
            let rows = adaptive_rows.expect("adaptive rows are initialized");
            if sampler.config.sample_mode == BitGridSampleMode::Mean3x3BorderSweep3 {
                let (count, threshold) = sampler
                    .sample_payload_values_with_border_threshold_from_rows(
                        rows,
                        quad,
                        &mut values,
                    )?;
                let thresholds = [
                    threshold.saturating_sub(16),
                    threshold,
                    threshold.saturating_add(16),
                ];
                fixed_threshold_decode(decoder, &values[..count], &thresholds)
            } else {
                let count = sampler.sample_payload_values_from_rows(rows, quad, &mut values)?;
                match sampler.config.sample_mode {
                    BitGridSampleMode::Mean3x3MinMax => {
                        min_max_threshold_decode(decoder, &values[..count])
                    }
                    BitGridSampleMode::Mean3x3ThresholdSweep5 => {
                        fixed_threshold_decode(decoder, &values[..count], &[96, 112, 128, 144, 160])
                    }
                    BitGridSampleMode::Mean3x3ThresholdSweep7 => fixed_threshold_decode(
                        decoder,
                        &values[..count],
                        &[80, 96, 112, 128, 144, 160, 176],
                    ),
                    BitGridSampleMode::Mean3x3BestHamming => {
                        best_threshold_decode(decoder, &values[..count])
                    }
                    BitGridSampleMode::Mean3x3BestHammingPerspective => {
                        best_threshold_decode(decoder, &values[..count])
                    }
                    _ => unreachable!("sample mode checked above"),
                }
            }
        } else {
            let packed = sampler.sample_packed_bytes(BitGridSamplerArgs {
                frame: args.frame,
                quad,
            })?;
            decoder.decode_packed_bytes(packed)
        };
        let decoded = match sampled {
            Ok(decoded) => decoded,
            Err(rejection) => {
                report.rejected_count = report.rejected_count.saturating_add(1);
                match rejection {
                    DecodeReject::TooManyCorrections { .. } => {
                        report.correction_reject_count =
                            report.correction_reject_count.saturating_add(1);
                    }
                    DecodeReject::EmptyDictionary => {
                        report.empty_dictionary_reject_count =
                            report.empty_dictionary_reject_count.saturating_add(1);
                    }
                    DecodeReject::WrongSize { .. } => {
                        report.wrong_size_reject_count =
                            report.wrong_size_reject_count.saturating_add(1);
                    }
                }
                continue;
            }
        };
        if let (Some(config), Some(source)) = (verification, grid_source) {
            if grid_count == 0 {
                grid_count = sample_full_grid_mean3x3(source, quad, sample_size, &mut grid)?;
            }
            let verified = decoder
                .expected_key(decoded.id, decoded.rotation)
                .is_some_and(|expected_key| {
                    verify_decoded_grid(
                        &grid[..grid_count],
                        sample_size,
                        border_bits,
                        marker_size,
                        expected_key,
                        decoder.max_correction_bits,
                        config,
                    )
                });
            if !verified {
                report.rejected_count = report.rejected_count.saturating_add(1);
                report.verification_reject_count =
                    report.verification_reject_count.saturating_add(1);
                continue;
            }
        }
        detections.items.push(ArucoDetection2d {
            id: decoded.id,
            rotation: decoded.rotation,
            hamming_distance: decoded.hamming_distance,
            quad: *quad,
        });
        report.decoded_count = report.decoded_count.saturating_add(1);
    }
    report.output_capacity = detections.items.capacity();
    report.output_capacity_bytes =
        detections.items.capacity() * std::mem::size_of::<ArucoDetection2d>();
    report.packed_marker_scratch_bytes = std::mem::size_of::<[u8; 7]>();
    Ok(report)
}

/// Per-quad Otsu decode of a full sampled grid. When every cell has the same
/// value there is no split and the fixed `threshold` decides.
fn otsu_grid_decode(
    decoder: &QuadDecoder,
    grid: &[u8],
    sample_size: usize,
    border_bits: usize,
    marker_size: usize,
    threshold: u8,
) -> Result<DecodedMarker, DecodeReject> {
    let dark_level = match otsu_dark_level(grid) {
        Some(level) => i16::from(level),
        None => i16::from(threshold) - 1,
    };
    decoder.decode_packed_key(payload_key_above(
        grid,
        sample_size,
        border_bits,
        marker_size,
        dark_level,
    ))
}

#[cfg(feature = "rayon")]
fn parallel_adaptive_contiguous_supported(mode: BitGridSampleMode) -> bool {
    matches!(
        mode,
        BitGridSampleMode::Mean3x3BestHamming
            | BitGridSampleMode::Mean3x3BestHammingPerspective
            | BitGridSampleMode::Mean3x3MinMax
            | BitGridSampleMode::Mean3x3ThresholdSweep5
            | BitGridSampleMode::Mean3x3ThresholdSweep7
    )
}

#[cfg(feature = "rayon")]
#[allow(clippy::too_many_arguments)]
fn decode_quads_into_parallel_adaptive_contiguous(
    decoder: &QuadDecoder,
    sampler_config: BitGridSamplerConfig,
    quads: &ArucoQuads,
    detections: &mut ArucoDetections,
    mut report: DecodeQuadsReport,
    frame_width: i32,
    frame_height: i32,
    data: &[u8],
    data_width: usize,
    data_height: usize,
) -> EidosResult<DecodeQuadsReport> {
    let outcomes = quads
        .items
        .par_iter()
        .copied()
        .map(|quad| {
            let out_of_bounds = quad.corners.iter().any(|point| {
                point.x < 0 || point.y < 0 || point.x >= frame_width || point.y >= frame_height
            });
            decode_adaptive_contiguous_quad(
                decoder,
                sampler_config,
                data,
                data_width,
                data_height,
                &quad,
            )
            .map(|sampled| ParallelDecodeOutcome {
                quad,
                out_of_bounds,
                sampled,
            })
        })
        .collect::<Vec<_>>();

    for outcome in outcomes {
        let outcome = outcome?;
        if outcome.out_of_bounds {
            report.sampler_out_of_bounds_count =
                report.sampler_out_of_bounds_count.saturating_add(1);
        }
        let decoded = match outcome.sampled {
            Ok(decoded) => decoded,
            Err(rejection) => {
                report.rejected_count = report.rejected_count.saturating_add(1);
                match rejection {
                    DecodeReject::TooManyCorrections { .. } => {
                        report.correction_reject_count =
                            report.correction_reject_count.saturating_add(1);
                    }
                    DecodeReject::EmptyDictionary => {
                        report.empty_dictionary_reject_count =
                            report.empty_dictionary_reject_count.saturating_add(1);
                    }
                    DecodeReject::WrongSize { .. } => {
                        report.wrong_size_reject_count =
                            report.wrong_size_reject_count.saturating_add(1);
                    }
                }
                continue;
            }
        };
        detections.items.push(ArucoDetection2d {
            id: decoded.id,
            rotation: decoded.rotation,
            hamming_distance: decoded.hamming_distance,
            quad: outcome.quad,
        });
        report.decoded_count = report.decoded_count.saturating_add(1);
    }

    report.output_capacity = detections.items.capacity();
    report.output_capacity_bytes =
        detections.items.capacity() * std::mem::size_of::<ArucoDetection2d>();
    report.packed_marker_scratch_bytes = std::mem::size_of::<[u8; 7]>();
    Ok(report)
}

#[cfg(feature = "rayon")]
fn decode_adaptive_contiguous_quad(
    decoder: &QuadDecoder,
    sampler_config: BitGridSamplerConfig,
    data: &[u8],
    width: usize,
    height: usize,
    quad: &ArucoQuad,
) -> EidosResult<Result<DecodedMarker, DecodeReject>> {
    let sampler = BitGridSampler::new(sampler_config);
    let mut values = [0u8; 49];
    let count = if sampler_config.sample_mode == BitGridSampleMode::Mean3x3BestHammingPerspective {
        sampler.sample_payload_values_mean3x3_perspective_contiguous(
            data,
            width,
            height,
            quad,
            &mut values,
        )?
    } else {
        sampler.sample_payload_values_mean3x3_contiguous(data, width, height, quad, &mut values)?
    };
    let sampled = match sampler_config.sample_mode {
        BitGridSampleMode::Mean3x3MinMax => min_max_threshold_decode(decoder, &values[..count]),
        BitGridSampleMode::Mean3x3ThresholdSweep5 => {
            fixed_threshold_decode(decoder, &values[..count], &[96, 112, 128, 144, 160])
        }
        BitGridSampleMode::Mean3x3ThresholdSweep7 => fixed_threshold_decode(
            decoder,
            &values[..count],
            &[80, 96, 112, 128, 144, 160, 176],
        ),
        BitGridSampleMode::Mean3x3BestHamming
        | BitGridSampleMode::Mean3x3BestHammingPerspective => {
            best_threshold_decode(decoder, &values[..count])
        }
        _ => unreachable!("parallel adaptive contiguous mode checked above"),
    };
    Ok(sampled)
}

fn min_max_threshold_decode(
    decoder: &QuadDecoder,
    values: &[u8],
) -> Result<DecodedMarker, DecodeReject> {
    if values.is_empty() {
        return decoder.decode_packed_bytes([0u8; 7]);
    }
    let mut min_value = u8::MAX;
    let mut max_value = u8::MIN;
    for value in values {
        min_value = min_value.min(*value);
        max_value = max_value.max(*value);
    }
    let threshold = ((u16::from(min_value) + u16::from(max_value)) / 2) as u8;
    decode_with_threshold(decoder, values, threshold)
}

fn fixed_threshold_decode(
    decoder: &QuadDecoder,
    values: &[u8],
    thresholds: &[u8],
) -> Result<DecodedMarker, DecodeReject> {
    let mut best_success = None::<DecodedMarker>;
    let mut best_reject = DecodeReject::TooManyCorrections {
        best_distance: u8::MAX,
        max: decoder.max_correction_bits,
    };
    for threshold in thresholds {
        match decode_with_threshold(decoder, values, *threshold) {
            Ok(decoded) => {
                if decoded.hamming_distance == 0 {
                    return Ok(decoded);
                }
                if best_success
                    .map(|best| decoded.hamming_distance < best.hamming_distance)
                    .unwrap_or(true)
                {
                    best_success = Some(decoded);
                }
            }
            Err(DecodeReject::TooManyCorrections { best_distance, max }) => {
                let replace = match best_reject {
                    DecodeReject::TooManyCorrections {
                        best_distance: current,
                        ..
                    } => best_distance < current,
                    _ => false,
                };
                if replace {
                    best_reject = DecodeReject::TooManyCorrections { best_distance, max };
                }
            }
            Err(rejection) => best_reject = rejection,
        }
    }
    best_success.ok_or(best_reject)
}

fn best_threshold_decode(
    decoder: &QuadDecoder,
    values: &[u8],
) -> Result<DecodedMarker, DecodeReject> {
    if values.is_empty() {
        return decoder.decode_packed_bytes([0u8; 7]);
    }
    if decoder.dictionary.marker_size == 4 && values.len() == 16 {
        if decoder.max_correction_bits == 0 {
            return best_threshold_decode_exact16(decoder, values);
        }
        if decoder.max_correction_bits == 1 {
            return best_threshold_decode_hamming1_exact16(decoder, values);
        }
    }
    let byte_count = packed_marker_bytes(decoder.dictionary.marker_size);
    let mut sorted = [(0u8, 0usize); 49];
    for (index, value) in values.iter().copied().enumerate() {
        sorted[index] = (value, index);
    }
    sort_threshold_values(&mut sorted[..values.len()]);
    let mut key = 0u64;
    for index in 0..values.len() {
        key |= key_bit_for_index(index, byte_count);
    }
    let mut best_success = None::<DecodedMarker>;
    let mut best_reject = DecodeReject::TooManyCorrections {
        best_distance: u8::MAX,
        max: decoder.max_correction_bits,
    };
    let mut unique_start = 0usize;
    let mut off_start = 0usize;
    let mut last_threshold = None::<u8>;
    while unique_start < values.len() {
        let previous = sorted[unique_start].0;
        let mut next_start = unique_start + 1;
        while next_start < values.len() && sorted[next_start].0 == previous {
            next_start += 1;
        }
        if next_start >= values.len() {
            break;
        }
        let current = sorted[next_start].0;
        let threshold = ((u16::from(previous) + u16::from(current)) / 2) as u8;
        unique_start = next_start;
        if last_threshold == Some(threshold) {
            continue;
        }
        while off_start < values.len() && sorted[off_start].0 < threshold {
            key &= !key_bit_for_index(sorted[off_start].1, byte_count);
            off_start += 1;
        }
        match decoder.decode_packed_key(key) {
            Ok(decoded) => {
                if decoded.hamming_distance == 0 {
                    return Ok(decoded);
                }
                if best_success
                    .map(|best| decoded.hamming_distance < best.hamming_distance)
                    .unwrap_or(true)
                {
                    best_success = Some(decoded);
                }
            }
            Err(DecodeReject::TooManyCorrections { best_distance, max }) => {
                let replace = match best_reject {
                    DecodeReject::TooManyCorrections {
                        best_distance: current,
                        ..
                    } => best_distance < current,
                    _ => false,
                };
                if replace {
                    best_reject = DecodeReject::TooManyCorrections { best_distance, max };
                }
            }
            Err(rejection) => best_reject = rejection,
        }
        last_threshold = Some(threshold);
    }
    match decode_with_threshold(decoder, values, 128) {
        Ok(decoded) => {
            if decoded.hamming_distance == 0 {
                return Ok(decoded);
            }
            if best_success
                .map(|best| decoded.hamming_distance < best.hamming_distance)
                .unwrap_or(true)
            {
                best_success = Some(decoded);
            }
        }
        Err(DecodeReject::TooManyCorrections { best_distance, max }) => {
            let replace = match best_reject {
                DecodeReject::TooManyCorrections {
                    best_distance: current,
                    ..
                } => best_distance < current,
                _ => false,
            };
            if replace {
                best_reject = DecodeReject::TooManyCorrections { best_distance, max };
            }
        }
        Err(rejection) => best_reject = rejection,
    }
    best_success.ok_or(best_reject)
}

fn best_threshold_decode_exact16(
    decoder: &QuadDecoder,
    values: &[u8],
) -> Result<DecodedMarker, DecodeReject> {
    let fast_probe_mode = exact16_fast_probe_mode();
    match fast_probe_mode {
        Exact16FastProbeMode::Fixed128 | Exact16FastProbeMode::Fixed128ThenMinMax => {
            if let Some(decoded) = exact16_lookup_fixed_threshold(decoder, values, 128) {
                return Ok(decoded);
            }
            if matches!(fast_probe_mode, Exact16FastProbeMode::Fixed128ThenMinMax)
                && let Some(decoded) = exact16_lookup_minmax_threshold(decoder, values)
            {
                return Ok(decoded);
            }
        }
        Exact16FastProbeMode::MinMax => {
            if let Some(decoded) = exact16_lookup_minmax_threshold(decoder, values) {
                return Ok(decoded);
            }
        }
        Exact16FastProbeMode::ValueSweep => {
            if let Some(decoded) = exact16_lookup_value_sweep(decoder, values) {
                return Ok(decoded);
            }
        }
        Exact16FastProbeMode::Fixed128ThenMinMaxThenValueSweep => {
            if let Some(decoded) = exact16_lookup_fixed_threshold(decoder, values, 128) {
                return Ok(decoded);
            }
            if let Some(decoded) = exact16_lookup_minmax_threshold(decoder, values) {
                return Ok(decoded);
            }
            if let Some(decoded) = exact16_lookup_value_sweep(decoder, values) {
                return Ok(decoded);
            }
        }
        Exact16FastProbeMode::Off => {}
    }

    let mut sorted = [(0u8, 0usize); 16];
    for (index, value) in values.iter().copied().enumerate() {
        sorted[index] = (value, index);
    }
    let mut i = 1usize;
    while i < sorted.len() {
        let current = sorted[i];
        let mut j = i;
        while j > 0 && sorted[j - 1].0 > current.0 {
            sorted[j] = sorted[j - 1];
            j -= 1;
        }
        sorted[j] = current;
        i += 1;
    }

    let mut key = u16::MAX;
    let mut unique_start = 0usize;
    let mut off_start = 0usize;
    let mut last_threshold = None::<u8>;
    while unique_start < sorted.len() {
        let previous = sorted[unique_start].0;
        let mut next_start = unique_start + 1;
        while next_start < sorted.len() && sorted[next_start].0 == previous {
            next_start += 1;
        }
        if next_start >= sorted.len() {
            break;
        }
        let current = sorted[next_start].0;
        let threshold = ((u16::from(previous) + u16::from(current)) / 2) as u8;
        unique_start = next_start;
        if last_threshold == Some(threshold) {
            continue;
        }
        while off_start < sorted.len() && sorted[off_start].0 < threshold {
            key &= !(1u16 << (15 - sorted[off_start].1));
            off_start += 1;
        }
        if let Some(entry) = decoder.exact_hash.lookup(u64::from(key)) {
            return Ok(DecodedMarker {
                id: entry.id,
                rotation: entry.rotation,
                hamming_distance: 0,
            });
        }
        last_threshold = Some(threshold);
    }

    let mut key128 = 0u16;
    for (index, value) in values.iter().copied().enumerate() {
        if value >= 128 {
            key128 |= 1u16 << (15 - index);
        }
    }
    if let Some(entry) = decoder.exact_hash.lookup(u64::from(key128)) {
        return Ok(DecodedMarker {
            id: entry.id,
            rotation: entry.rotation,
            hamming_distance: 0,
        });
    }

    Err(DecodeReject::TooManyCorrections {
        best_distance: 1,
        max: 0,
    })
}

fn best_threshold_decode_hamming1_exact16(
    decoder: &QuadDecoder,
    values: &[u8],
) -> Result<DecodedMarker, DecodeReject> {
    let mut sorted = [(0u8, 0usize); 16];
    for (index, value) in values.iter().copied().enumerate() {
        sorted[index] = (value, index);
    }
    let mut i = 1usize;
    while i < sorted.len() {
        let current = sorted[i];
        let mut j = i;
        while j > 0 && sorted[j - 1].0 > current.0 {
            sorted[j] = sorted[j - 1];
            j -= 1;
        }
        sorted[j] = current;
        i += 1;
    }

    let mut key = u16::MAX;
    let mut unique_start = 0usize;
    let mut off_start = 0usize;
    let mut last_threshold = None::<u8>;
    let mut first_hamming = None::<DecodedMarker>;
    while unique_start < sorted.len() {
        let previous = sorted[unique_start].0;
        let mut next_start = unique_start + 1;
        while next_start < sorted.len() && sorted[next_start].0 == previous {
            next_start += 1;
        }
        if next_start >= sorted.len() {
            break;
        }
        let current = sorted[next_start].0;
        let threshold = ((u16::from(previous) + u16::from(current)) / 2) as u8;
        unique_start = next_start;
        if last_threshold == Some(threshold) {
            continue;
        }
        while off_start < sorted.len() && sorted[off_start].0 < threshold {
            key &= !(1u16 << (15 - sorted[off_start].1));
            off_start += 1;
        }
        if let Some(decoded) = exact16_lookup_key(decoder, key) {
            return Ok(decoded);
        }
        if first_hamming.is_none()
            && let Some(decoded) = decoder.hamming1_first_lookup.lookup(u64::from(key))
        {
            first_hamming = Some(decoded);
        }
        last_threshold = Some(threshold);
    }

    let mut key128 = 0u16;
    for (index, value) in values.iter().copied().enumerate() {
        if value >= 128 {
            key128 |= 1u16 << (15 - index);
        }
    }
    if let Some(decoded) = exact16_lookup_key(decoder, key128) {
        return Ok(decoded);
    }
    if first_hamming.is_none()
        && let Some(decoded) = decoder.hamming1_first_lookup.lookup(u64::from(key128))
    {
        first_hamming = Some(decoded);
    }

    first_hamming.ok_or(DecodeReject::TooManyCorrections {
        best_distance: 2,
        max: 1,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Exact16FastProbeMode {
    Off,
    Fixed128,
    MinMax,
    Fixed128ThenMinMax,
    ValueSweep,
    Fixed128ThenMinMaxThenValueSweep,
}

fn exact16_fast_probe_mode() -> Exact16FastProbeMode {
    static MODE: std::sync::OnceLock<Exact16FastProbeMode> = std::sync::OnceLock::new();
    *MODE.get_or_init(|| {
        let value = crate::runtime_env::exact16_fast_probe_mode_name();
        match value.as_str() {
            "128" | "fixed128" | "fixed-128" => Exact16FastProbeMode::Fixed128,
            "minmax" | "min-max" => Exact16FastProbeMode::MinMax,
            "both" | "128-minmax" | "fixed128-minmax" => Exact16FastProbeMode::Fixed128ThenMinMax,
            "values" | "value-sweep" | "value_sweep" => Exact16FastProbeMode::ValueSweep,
            "both-values" | "both_values" | "128-minmax-values" => {
                Exact16FastProbeMode::Fixed128ThenMinMaxThenValueSweep
            }
            "off" | "none" | "0" | "false" => Exact16FastProbeMode::Off,
            _ => Exact16FastProbeMode::Fixed128ThenMinMax,
        }
    })
}

#[inline(always)]
fn exact16_lookup_fixed_threshold(
    decoder: &QuadDecoder,
    values: &[u8],
    threshold: u8,
) -> Option<DecodedMarker> {
    let mut key = 0u16;
    for (index, value) in values.iter().copied().enumerate() {
        if value >= threshold {
            key |= 1u16 << (15 - index);
        }
    }
    exact16_lookup_key(decoder, key)
}

#[inline(always)]
fn exact16_lookup_minmax_threshold(decoder: &QuadDecoder, values: &[u8]) -> Option<DecodedMarker> {
    let mut min_value = u8::MAX;
    let mut max_value = u8::MIN;
    for value in values.iter().copied() {
        min_value = min_value.min(value);
        max_value = max_value.max(value);
    }
    let threshold = ((u16::from(min_value) + u16::from(max_value)) / 2) as u8;
    exact16_lookup_fixed_threshold(decoder, values, threshold)
}

#[inline(always)]
fn exact16_lookup_value_sweep(decoder: &QuadDecoder, values: &[u8]) -> Option<DecodedMarker> {
    for threshold in values.iter().copied() {
        if let Some(decoded) = exact16_lookup_fixed_threshold(decoder, values, threshold) {
            return Some(decoded);
        }
    }
    None
}

#[inline(always)]
fn exact16_lookup_key(decoder: &QuadDecoder, key: u16) -> Option<DecodedMarker> {
    decoder
        .exact_hash
        .lookup(u64::from(key))
        .map(|entry| DecodedMarker {
            id: entry.id,
            rotation: entry.rotation,
            hamming_distance: 0,
        })
}

#[inline(always)]
fn sort_threshold_values(values: &mut [(u8, usize)]) {
    if values.len() <= 16 {
        let mut i = 1usize;
        while i < values.len() {
            let current = values[i];
            let mut j = i;
            while j > 0 && values[j - 1].0 > current.0 {
                values[j] = values[j - 1];
                j -= 1;
            }
            values[j] = current;
            i += 1;
        }
    } else {
        values.sort_unstable_by_key(|(value, _)| *value);
    }
}

fn decode_with_threshold(
    decoder: &QuadDecoder,
    values: &[u8],
    threshold: u8,
) -> Result<DecodedMarker, DecodeReject> {
    let byte_count = packed_marker_bytes(decoder.dictionary.marker_size);
    decoder.decode_packed_key(threshold_key_from_values(values, threshold, byte_count))
}

fn threshold_key_from_values(values: &[u8], threshold: u8, byte_count: usize) -> u64 {
    let mut key = 0u64;
    for (index, value) in values.iter().enumerate() {
        if *value >= threshold {
            key |= key_bit_for_index(index, byte_count);
        }
    }
    key
}
