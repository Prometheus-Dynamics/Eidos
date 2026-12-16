use super::*;

const PAIRED_FORMATS: [FixtureFormat; 8] = [
    FixtureFormat::R8,
    FixtureFormat::Grey,
    FixtureFormat::Nv12,
    FixtureFormat::Yuyv,
    FixtureFormat::Rgb3,
    FixtureFormat::Bg24,
    FixtureFormat::Rgba,
    FixtureFormat::Bgra,
];

fn median5_source(format: FixtureFormat, width: usize, height: usize, seed: u32) -> FrameLease {
    FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .format(format)
    .stride_padding(5)
    .pattern(FixturePattern::DeterministicNoise {
        seed,
        low: 0,
        high: 255,
    })
    .build()
    .expect("median 5x5 source")
}

fn apply_median5(src: &FrameLease, width: usize, height: usize) -> (Vec<u8>, MedianBlur) {
    let mut dst = luma_dst(width as u32, height as u32, 11);
    let mut median = MedianBlur::new(BlurConfig {
        radius: 2,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Summary);
    median
        .apply(FrameToFrameArgs {
            src: src.into(),
            dst: &mut dst,
        })
        .expect("median 5x5");
    assert_luma_padding(dst.as_frame(), width, height, 0xA5);
    (visible_luma_bytes(dst.as_frame(), width, height), median)
}

/// The backend a feature build reports for a paired frame.
fn expected_median_5x5_backend(width: usize, height: usize) -> CvBackendKind {
    if height < 2 {
        return CvBackendKind::ScalarSpecialized;
    }
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    if let Some(plan) = eidos_frame::row_kernels::Median5x5RowPairPlan::detect(width) {
        use eidos_frame::row_kernels::Median5x5RowPairBackend;

        return match plan.backend() {
            Median5x5RowPairBackend::X86Sse2 => CvBackendKind::X86Sse2,
            Median5x5RowPairBackend::X86Avx2 => CvBackendKind::X86Avx2,
            Median5x5RowPairBackend::Neon => eidos_frame::NEON_BACKEND,
            Median5x5RowPairBackend::Rvv => CvBackendKind::Rvv,
            Median5x5RowPairBackend::PortableSimd => CvBackendKind::PortableSimd,
        };
    }
    let _ = width;
    CvBackendKind::ScalarSpecialized
}

#[test]
fn median_5x5_matches_oracle_across_pair_parity_and_vector_boundaries() {
    let widths = [2usize, 4, 15, 16, 17, 31, 32, 33, 48, 66];
    let heights = [1usize, 2, 3, 5, 6, 7, 8, 11];
    for (format_index, format) in PAIRED_FORMATS.into_iter().enumerate() {
        for &width in &widths {
            for &height in &heights {
                let odd_width = !width.is_multiple_of(2);
                let skip = match format {
                    FixtureFormat::Nv12 => odd_width || !height.is_multiple_of(2),
                    FixtureFormat::Yuyv => odd_width,
                    _ => false,
                };
                if skip {
                    continue;
                }
                let src = median5_source(
                    format,
                    width,
                    height,
                    0x3ED5_5A00 ^ (format_index as u32) << 16 ^ (width * 131 + height) as u32,
                );
                let source_before = src
                    .planes()
                    .iter()
                    .map(|plane| plane.data().to_vec())
                    .collect::<Vec<_>>();
                let luma = materialized_luma_bytes(&src);
                let (actual, median) = apply_median5(&src, width, height);

                assert_eq!(
                    actual,
                    median_blur_oracle(&luma, width, height, 2),
                    "{format:?} {width}x{height}"
                );
                assert_eq!(
                    src.planes()
                        .iter()
                        .map(|plane| plane.data().to_vec())
                        .collect::<Vec<_>>(),
                    source_before,
                    "{format:?} {width}x{height} modified its source"
                );
                assert_eq!(
                    median.metrics().selected_backend,
                    expected_median_5x5_backend(width, height),
                    "{format:?} {width}x{height} backend"
                );
            }
        }
    }
}

#[cfg(feature = "rayon")]
#[test]
fn median_5x5_rayon_pairs_match_oracle_for_every_source() {
    const WIDTH: usize = 258;
    const HEIGHT: usize = 520;
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("parallel pool");
    for (format_index, format) in PAIRED_FORMATS.into_iter().enumerate() {
        let src = median5_source(format, WIDTH, HEIGHT, 0x5A7E_0000 + format_index as u32);
        let luma = materialized_luma_bytes(&src);
        let (actual, median) = pool.install(|| apply_median5(&src, WIDTH, HEIGHT));

        assert_eq!(
            actual,
            median_blur_oracle(&luma, WIDTH, HEIGHT, 2),
            "{format:?} Rayon output"
        );
        let metrics = median.metrics();
        assert_eq!(
            metrics.selected_parallelism,
            CvParallelismKind::Rayon,
            "{format:?} executor"
        );
        assert_eq!(metrics.worker_threads, 2, "{format:?} workers");
        assert_eq!(
            metrics.selected_backend,
            expected_median_5x5_backend(WIDTH, HEIGHT),
            "{format:?} backend"
        );
    }
}

/// The paired route on RVV (eidos-frame's RVV Median 5x5 leaf): the oracle
/// cases above, whose backend assertion proves the leaf ran.
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
#[test]
fn rvv_median_5x5_pairs_match_oracle() {
    crate::accel::conform(
        "eidos.filter.blur_median_radius2",
        daedalus_accel::Backend::Rvv,
        median_5x5_matches_oracle_across_pair_parity_and_vector_boundaries,
    );
}
