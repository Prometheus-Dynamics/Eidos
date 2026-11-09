use super::*;

#[test]
fn bayer_bilinear_support_reports_expected_backend_labels() {
    let rows = support_matrix_rows();
    // Wide enough for the vector kernel's 16-pixel interior chunks; narrower
    // rows run entirely in the scalar loop and report it.
    let size = BenchFrameSize {
        width: 64,
        height: 16,
    };
    // Both algorithms and output layouts run the vector-layer kernel.
    let expected = expected_vector_route(eidos_core::X86Feature::Avx2, "scalar-specialized");
    let cases = [(FourCc::RGB3, expected), (FourCc::RGBA, expected)];

    for (output_format, expected_backend) in cases {
        let rows = rows
            .iter()
            .filter(|row| {
                row.crate_name == "color"
                    && row.operation == "bayer_demosaic_bilinear_3x3_to_rgb"
                    && row.input_format == FourCc::RGGB
                    && row.output_format == output_format
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            rows.len(),
            1,
            "missing Bayer RGGB->{output_format:?} support row"
        );
        let reports = run_support_rows_benchmarks(&rows, size, 1).expect("support row");
        let report = reports.first().expect("support report");
        assert_eq!(
            crate::support::backend_label(report),
            expected_backend,
            "Bayer RGGB->{output_format:?} backend label should track the active row path"
        );
    }
}

#[test]
fn color_packed_support_reports_expected_backend_labels() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 16,
    };
    let expected_specialized_ssse3 =
        expected_backend_with_specialized_fallback(eidos_core::X86Feature::Ssse3);
    // YCbCr takes the vector kernel where channels split natively (AVX2,
    // NEON); otherwise the scalar rows, whose SSE4.1 kernel covers RGBA pairs.
    // On `wide` alone, x86-64 runs YCbCr on the lanes for every layout pair;
    // AArch64 does so only where red and blue swap, which these cells don't.
    let expected_ycbcr = if vector_backend() == eidos_core::CvBackendKind::PortableSimd
        && cfg!(target_arch = "x86_64")
    {
        "portable-simd"
    } else if expected_backend_with_specialized_fallback(eidos_core::X86Feature::Avx2)
        == "scalar-specialized"
    {
        expected_backend_with_specialized_fallback(eidos_core::X86Feature::Sse41)
    } else {
        expected_backend_with_specialized_fallback(eidos_core::X86Feature::Avx2)
    };
    // Three-channel luma runs the vector layer on AVX2/NEON and the SSSE3
    // row kernel on older x86.
    // Without native lanes the rounded frame row runs its portable `wide`
    // prefix where that is preferred (AArch64, where NEON is the baseline).
    // On `wide`, luma runs the lanes on x86-64 and the rounded frame row's
    // portable prefix where that is preferred (AArch64).
    #[cfg(feature = "simd")]
    let wide_luma = vector_backend() == eidos_core::CvBackendKind::PortableSimd
        && (cfg!(target_arch = "x86_64")
            || eidos_frame::row_kernels::simd::packed_luma_is_preferred());
    #[cfg(not(feature = "simd"))]
    let wide_luma = false;
    let expected_rgb_luma = if expected_backend(eidos_core::X86Feature::Avx2) == "x86-avx2" {
        "x86-avx2"
    } else if wide_luma {
        "portable-simd"
    } else {
        expected_specialized_ssse3
    };
    // HSV and unpremultiplication run vector lanes where
    // channels split natively (AVX2, NEON).
    let expected_fast_split = if eidos_frame::vector::fast_channel_split() {
        expected_dispatch_backend()
    } else {
        "scalar-specialized"
    };
    // Lab has its own lanes on AVX2 and NEON, for every layout pair; the
    // other backends keep the scalar tables.
    let expected_lab = match vector_backend() {
        eidos_core::CvBackendKind::X86Avx2 => "x86-avx2",
        eidos_core::CvBackendKind::Neon => "neon",
        _ => "scalar-specialized",
    };
    // The affine adjustment lanes run four-byte rows on every native
    // backend; `wide` and the portable arrays keep the scalar table there.
    let expected_adjust = match vector_backend() {
        eidos_core::CvBackendKind::PortableSimd | eidos_core::CvBackendKind::ScalarSpecialized => {
            "scalar-specialized"
        }
        _ => expected_dispatch_backend(),
    };
    // Reorders run as byte shuffles on AVX2; elsewhere the four-byte swap
    // keeps its SSSE3/NEON kernel.
    let expected_swap4 = if expected_dispatch_backend() == "x86-avx2" {
        "x86-avx2"
    } else {
        expected_specialized_ssse3
    };
    let cases = [
        (
            "convert_to_luma",
            FourCc::RGB3,
            FourCc::R8,
            expected_rgb_luma,
        ),
        ("channel_swap", FourCc::RGBA, FourCc::BGRA, expected_swap4),
        (
            "alpha_premultiply",
            FourCc::RGBA,
            FourCc::RGBA,
            expected_vector_route(eidos_core::X86Feature::Avx2, "scalar-specialized"),
        ),
        ("rgb_to_ycbcr", FourCc::RGBA, FourCc::RGBA, expected_ycbcr),
        ("ycbcr_to_rgb", FourCc::RGBA, FourCc::RGBA, expected_ycbcr),
        (
            "rgb_to_hsv",
            FourCc::RGB3,
            FourCc::BGRA,
            expected_fast_split,
        ),
        (
            "hsv_to_rgb",
            FourCc::RGBA,
            FourCc::RGB3,
            expected_fast_split,
        ),
        ("adjust_color", FourCc::RGBA, FourCc::RGBA, expected_adjust),
        (
            "alpha_unpremultiply",
            FourCc::RGBA,
            FourCc::RGBA,
            expected_fast_split,
        ),
        ("rgb_to_lab", FourCc::RGBA, FourCc::RGB3, expected_lab),
        ("lab_to_rgb", FourCc::RGB3, FourCc::RGBA, expected_lab),
    ];

    for (operation, input_format, output_format, expected_backend) in cases {
        let rows = rows
            .iter()
            .filter(|row| {
                row.crate_name == "color"
                    && row.operation == operation
                    && row.input_format == input_format
                    && row.output_format == output_format
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            rows.len(),
            1,
            "missing color/{operation} {input_format:?}->{output_format:?} support row"
        );
        let reports = run_support_rows_benchmarks(&rows, size, 1).expect("support row");
        let report = reports.first().expect("support report");
        assert_eq!(
            crate::support::backend_label(report),
            expected_backend,
            "color/{operation} {input_format:?}->{output_format:?} backend label should track support reporting"
        );
    }
}

#[test]
fn threshold_support_reports_expected_backend_labels() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 16,
    };
    #[cfg(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    ))]
    let expected_luma =
        expected_backend_with_fallback(eidos_core::X86Feature::Avx2, eidos_core::X86Feature::Sse2);
    #[cfg(all(
        feature = "simd",
        not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64")
        ))
    ))]
    // Fixed-threshold dispatch uses the generic portable-u8 preference for
    // native luma rows when no architecture-specific backend owns the route.
    let expected_luma = if eidos_frame::row_kernels::simd::is_preferred_u8_backend() {
        "portable-simd"
    } else {
        "scalar"
    };
    #[cfg(all(
        not(feature = "simd"),
        not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64")
        ))
    ))]
    let expected_luma = "scalar";
    #[cfg(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    ))]
    let expected_ssse3 = expected_backend(eidos_core::X86Feature::Ssse3);
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    let expected_ssse3 = "scalar-specialized";
    #[cfg(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    ))]
    let expected_yuyv = expected_luma;
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    let expected_yuyv = "scalar-specialized";
    // `wide` thresholds derived luma on the vector layer where it measured
    // faster: packed color on x86-64, YUYV on AArch64.
    let wide = vector_backend() == eidos_core::CvBackendKind::PortableSimd;
    let (expected_ssse3, expected_yuyv) = match (wide, cfg!(target_arch = "aarch64")) {
        (true, false) => ("portable-simd", expected_yuyv),
        (true, true) => (expected_ssse3, "portable-simd"),
        _ => (expected_ssse3, expected_yuyv),
    };
    let cases = [
        (FourCc::R8, FourCc::R8, expected_luma),
        (FourCc::RGB3, FourCc::R8, expected_ssse3),
        (FourCc::YUYV, FourCc::R8, expected_yuyv),
    ];

    for (input_format, output_format, expected_backend) in cases {
        let rows = rows
            .iter()
            .filter(|row| {
                row.crate_name == "mask"
                    && row.operation == "threshold"
                    && row.input_format == input_format
                    && row.output_format == output_format
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            rows.len(),
            1,
            "missing threshold {input_format:?}->{output_format:?} support row"
        );
        let reports = run_support_rows_benchmarks(&rows, size, 1).expect("support row");
        let report = reports.first().expect("support report");
        assert_eq!(
            crate::support::backend_label(report),
            expected_backend,
            "threshold {input_format:?}->{output_format:?} backend label should track the active row path"
        );
    }
}

#[test]
fn adaptive_threshold_support_reports_expected_backend_labels() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 16,
    };
    let x86 = cfg!(all(
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ));
    // Native luma keeps its hand-written AVX2/SSE2 rows on x86; the portable
    // build runs the vector layer.
    let expected_luma = if x86 {
        expected_backend_with_fallback(eidos_core::X86Feature::Avx2, eidos_core::X86Feature::Sse2)
    } else {
        expected_vector_route(eidos_core::X86Feature::Avx2, "scalar")
    };
    // Packed luma derivation keeps its AVX2/SSSE3 fallback on x86; the
    // portable build runs the vector layer.
    let expected_rgb = if x86 {
        expected_backend_with_fallback(eidos_core::X86Feature::Avx2, eidos_core::X86Feature::Ssse3)
    } else {
        expected_vector_route(eidos_core::X86Feature::Avx2, "scalar")
    };
    // Native radius-3 rows run the hand-written AVX2/SSE2 kernels on x86 and
    // the vector layer on wide; YUYV's stride-2 column sums are SSE2-only.
    let expected_native_mean = expected_vector_route(eidos_core::X86Feature::Avx2, "scalar");
    let expected_yuyv_mean = expected_vector_route(eidos_core::X86Feature::Sse2, "scalar");
    let cases = [
        (
            "threshold_adaptive_mean",
            FourCc::R8,
            FourCc::R8,
            expected_native_mean,
        ),
        (
            "threshold_adaptive_mean",
            FourCc::YUYV,
            FourCc::R8,
            expected_yuyv_mean,
        ),
        (
            "threshold_adaptive_mean",
            FourCc::RGB3,
            FourCc::R8,
            expected_rgb,
        ),
        (
            "threshold_adaptive_gaussian",
            FourCc::R8,
            FourCc::R8,
            expected_luma,
        ),
        (
            "threshold_adaptive_gaussian",
            FourCc::RGB3,
            FourCc::R8,
            expected_backend(eidos_core::X86Feature::Avx2),
        ),
    ];

    for (operation, input_format, output_format, expected_backend) in cases {
        let rows = rows
            .iter()
            .filter(|row| {
                row.crate_name == "mask"
                    && row.operation == operation
                    && row.input_format == input_format
                    && row.output_format == output_format
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            rows.len(),
            1,
            "missing {operation} {input_format:?}->{output_format:?} support row"
        );
        let reports = run_support_rows_benchmarks(&rows, size, 1).expect("support row");
        let report = reports.first().expect("support report");
        assert_eq!(
            crate::support::backend_label(report),
            expected_backend,
            "{operation} {input_format:?}->{output_format:?} backend label should track support reporting"
        );
    }
}

/// The backend `eidos_frame::vector::dispatch` selects in this build.
fn vector_backend() -> eidos_core::CvBackendKind {
    struct Probe;
    impl eidos_frame::vector::U8Kernel for Probe {
        type Output = ();
        fn run<V: eidos_frame::vector::U8x>(self) {}
    }
    eidos_frame::vector::dispatch(Probe).1
}

/// Support-report label of a backend `dispatch` can select.
fn vector_backend_label(backend: eidos_core::CvBackendKind) -> &'static str {
    match backend {
        eidos_core::CvBackendKind::X86Sse2 => "x86-sse2",
        eidos_core::CvBackendKind::X86Avx2 => "x86-avx2",
        eidos_core::CvBackendKind::Neon => "neon",
        eidos_core::CvBackendKind::PortableSimd => "portable-simd",
        _ => "scalar-specialized",
    }
}

#[test]
fn derived_luma_support_reports_expected_backend_labels() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 16,
    };
    let expected_scene_packed =
        expected_backend_with_specialized_fallback(eidos_core::X86Feature::Ssse3);
    let expected_specialized_sse2 =
        expected_backend_with_specialized_fallback(eidos_core::X86Feature::Sse2);
    let expected_specialized_ssse3 = expected_backend_with_specialized_feature_fallback(
        eidos_core::X86Feature::Ssse3,
        eidos_core::X86Feature::Sse2,
    );
    // Motion luma pairs run on the vector lanes, except where a faster
    // `eidos_frame` row is kept: packed pairs without native channel splits,
    // and native scene sums on x86/NEON (sum-of-absolute-differences rows).
    let vector = vector_backend();
    let vector_label = vector_backend_label(vector);
    let splits_packed = eidos_frame::vector::fast_channel_split();
    // `wide` also runs packed pairs on the lanes, on x86-64 only.
    let motion_packed = if splits_packed
        || (vector == eidos_core::CvBackendKind::PortableSimd && cfg!(target_arch = "x86_64"))
    {
        vector_label
    } else {
        expected_specialized_ssse3
    };
    let scene_native = if matches!(
        vector,
        eidos_core::CvBackendKind::PortableSimd | eidos_core::CvBackendKind::ScalarSpecialized
    ) {
        vector_label
    } else {
        expected_specialized_sse2
    };
    let scene_packed = if splits_packed || vector == eidos_core::CvBackendKind::PortableSimd {
        vector_label
    } else {
        expected_scene_packed
    };
    // AVX2 and `wide` run same-layout derived pairs on the vector layer
    // where it measured faster: YUYV everywhere, packed color on x86-64.
    let wide = vector == eidos_core::CvBackendKind::PortableSimd;
    let avx2 = vector == eidos_core::CvBackendKind::X86Avx2;
    let arithmetic_yuyv = if wide || avx2 {
        vector_backend_label(vector)
    } else {
        expected_specialized_sse2
    };
    let arithmetic_packed = if avx2 || (wide && !cfg!(target_arch = "aarch64")) {
        vector_backend_label(vector)
    } else {
        expected_specialized_ssse3
    };
    // Native pairs take the vector rows on AVX2 as well as `wide`.
    let arithmetic_native = if avx2 {
        vector_backend_label(vector)
    } else {
        expected_vector_route(eidos_core::X86Feature::Sse2, "scalar-specialized")
    };
    let cases = [
        (
            "mask",
            "apply_luma_arithmetic",
            FourCc::R8,
            arithmetic_native,
        ),
        (
            "mask",
            "apply_luma_arithmetic",
            FourCc::YUYV,
            arithmetic_yuyv,
        ),
        (
            "mask",
            "apply_luma_arithmetic",
            FourCc::RGB3,
            arithmetic_packed,
        ),
        ("motion", "absolute_difference", FourCc::R8, vector_label),
        ("motion", "absolute_difference", FourCc::RGB3, motion_packed),
        ("motion", "threshold_difference", FourCc::RGB3, vector_label),
        ("motion", "scene_change", FourCc::R8, scene_native),
        ("motion", "scene_change", FourCc::RGB3, scene_packed),
    ];

    for (crate_name, operation, input_format, expected_backend) in cases {
        let rows = rows
            .iter()
            .filter(|row| {
                row.crate_name == crate_name
                    && row.operation == operation
                    && row.input_format == input_format
                    && row.output_format == FourCc::R8
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            rows.len(),
            1,
            "missing {crate_name}/{operation} {input_format:?}->R8 support row"
        );
        let reports = run_support_rows_benchmarks(&rows, size, 1).expect("support row");
        let report = reports.first().expect("support report");
        assert_eq!(
            crate::support::backend_label(report),
            expected_backend,
            "{crate_name}/{operation} {input_format:?}->R8 backend label should track support reporting"
        );
    }
}

#[test]
fn mask_native_support_reports_expected_backend_labels() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 32,
        height: 16,
    };
    let expected_ssse3 = expected_backend(eidos_core::X86Feature::Ssse3);
    let vector = vector_backend();
    // The fused rect rows note the backend they ran on.
    let expected_morphology = vector_backend_label(vector);
    // Invert and combine take the vector rows with native x86/NEON lanes
    // and keep the scalar rows otherwise; sparse apply always runs them.
    let native_vector = if matches!(
        vector,
        eidos_core::CvBackendKind::PortableSimd | eidos_core::CvBackendKind::ScalarSpecialized
    ) {
        "scalar-specialized"
    } else {
        vector_backend_label(vector)
    };
    // On x86-64 `wide` also inverts and downscales on the vector layer.
    let wide_x86 =
        vector == eidos_core::CvBackendKind::PortableSimd && !cfg!(target_arch = "aarch64");
    let invert = if wide_x86 {
        "portable-simd"
    } else {
        native_vector
    };
    let downscale = if wide_x86 {
        "portable-simd"
    } else {
        expected_ssse3
    };
    let cases = [
        ("invert", FourCc::R8, FourCc::R8, invert),
        ("combine", FourCc::R8, FourCc::R8, native_vector),
        ("morphology", FourCc::R8, FourCc::R8, expected_morphology),
        (
            "apply_sparse",
            FourCc::R8,
            FourCc::R8,
            vector_backend_label(vector),
        ),
        ("downscale", FourCc::R8, FourCc::R8, downscale),
    ];

    for (operation, input_format, output_format, expected_backend) in cases {
        let rows = rows
            .iter()
            .filter(|row| {
                row.crate_name == "mask"
                    && row.operation == operation
                    && row.input_format == input_format
                    && row.output_format == output_format
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            rows.len(),
            1,
            "missing mask/{operation} {input_format:?}->{output_format:?} support row"
        );
        let reports = run_support_rows_benchmarks(&rows, size, 1).expect("support row");
        let report = reports.first().expect("support report");
        assert_eq!(
            crate::support::backend_label(report),
            expected_backend,
            "mask/{operation} {input_format:?}->{output_format:?} backend label should track support reporting"
        );
    }
}

#[test]
fn gaussian_family_support_reports_expected_backend_labels() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 16,
    };
    // x86 and NEON builds keep their hand-written Gaussian rows; a `wide`-only
    // build runs the difference of Gaussians on the vector layer.
    let expected_dog_backend = if cfg!(all(
        feature = "simd",
        not(feature = "x86"),
        not(all(feature = "neon", target_arch = "aarch64"))
    )) {
        "portable-simd"
    } else {
        expected_backend_with_specialized_feature_fallback(
            eidos_core::X86Feature::Avx2,
            eidos_core::X86Feature::Sse2,
        )
    };
    // The sharpen blend writes the output. Its vector rows fill whole
    // registers of the 14 interior columns only, none at this width, so
    // every build reports the scalar columns.
    let expected_blend_backend = "scalar-specialized";
    let cases = [
        ("blur_gaussian", expected_gaussian_backend()),
        ("difference_of_gaussians", expected_dog_backend),
        ("unsharp_mask", expected_blend_backend),
        ("high_boost_sharpen", expected_blend_backend),
    ];

    for (operation, expected_backend) in cases {
        let rows = rows
            .iter()
            .filter(|row| {
                row.crate_name == "filter"
                    && row.operation == operation
                    && row.input_format == FourCc::R8
                    && row.output_format == FourCc::R8
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            rows.len(),
            1,
            "missing filter/{operation} R8->R8 support row"
        );
        let reports = run_support_rows_benchmarks(&rows, size, 1).expect("support row");
        let report = reports.first().expect("support report");
        assert_eq!(
            crate::support::backend_label(report),
            expected_backend,
            "filter/{operation} R8->R8 backend label should track the active Gaussian row path"
        );
    }
}

#[test]
fn suzuki_abe_support_reports_expected_scan_backend_labels() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 16,
    };
    let expected_backend = expected_scan_backend();
    let cases = [
        "suzuki_abe_external_border_following",
        "suzuki_abe_ccomp_border_following",
    ];

    for operation in cases {
        let rows = rows
            .iter()
            .filter(|row| {
                row.crate_name == "contour"
                    && row.operation == operation
                    && row.input_format == FourCc::R8
                    && row.output_format == FourCc::R8
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            rows.len(),
            1,
            "missing contour/{operation} R8->R8 support row"
        );
        let reports = run_support_rows_benchmarks(&rows, size, 1).expect("support row");
        let report = reports.first().expect("support report");
        assert_eq!(
            crate::support::backend_label(report),
            expected_backend,
            "contour/{operation} R8->R8 backend label should track the active scan row path"
        );
    }
}

#[test]
fn geometry_support_reports_expected_backend_labels() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 32,
        height: 16,
    };
    // Half-pixel linear translations average on the vector layer in every
    // layout.
    let expected_half_pixel = expected_dispatch_backend();
    let cases = [
        (
            "warp_affine_identity_copy",
            FourCc::R8,
            FourCc::R8,
            "scalar-specialized",
        ),
        (
            "warp_affine_translation_nearest",
            FourCc::R8,
            FourCc::R8,
            "scalar-specialized",
        ),
        (
            "warp_affine_translation_nearest",
            FourCc::RGB3,
            FourCc::RGB3,
            "scalar-specialized",
        ),
        (
            "warp_affine_linear",
            FourCc::R8,
            FourCc::R8,
            expected_half_pixel,
        ),
        (
            "warp_affine_linear",
            FourCc::RGB3,
            FourCc::RGB3,
            expected_half_pixel,
        ),
        (
            "remap_linear",
            FourCc::RGBA,
            FourCc::RGBA,
            expected_half_pixel,
        ),
        (
            "remap_linear",
            FourCc::RGB3,
            FourCc::RGB3,
            expected_half_pixel,
        ),
        ("remap", FourCc::R8, FourCc::R8, "scalar-specialized"),
    ];

    for (operation, input_format, output_format, expected_backend) in cases {
        let rows = rows
            .iter()
            .filter(|row| {
                row.crate_name == "geometry"
                    && row.operation == operation
                    && row.input_format == input_format
                    && row.output_format == output_format
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            rows.len(),
            1,
            "missing geometry/{operation} {input_format:?}->{output_format:?} support row"
        );
        let reports = run_support_rows_benchmarks(&rows, size, 1).expect("support row");
        let report = reports.first().expect("support report");
        assert_eq!(
            crate::support::backend_label(report),
            expected_backend,
            "geometry/{operation} {input_format:?}->{output_format:?} backend label should track support reporting"
        );
    }
}

#[test]
fn draw_motion_filter_sampling_support_reports_expected_backend_labels() {
    let rows = support_matrix_rows();
    // Wide enough that every backend fills whole registers in each row's
    // interior, so labels reflect routes rather than tail handling.
    let size = BenchFrameSize {
        width: 128,
        height: 16,
    };
    let expected_specialized_ssse3 =
        expected_backend_with_specialized_fallback(eidos_core::X86Feature::Ssse3);
    // Four-byte source-over takes the SSSE3 or NEON row, else the portable
    // `simd` row.
    let expected_source_over =
        if expected_specialized_ssse3 == "scalar-specialized" && cfg!(feature = "simd") {
            "portable-simd"
        } else {
            expected_specialized_ssse3
        };
    // The 3x3 median rows run on every vector backend.
    let expected_median = expected_dispatch_backend();
    let expected_edge_native = expected_edge_native_backend();
    let expected_edge_packed = expected_edge_packed_backend();
    let cases = [
        // A draw call reports the backend that wrote the most pixels. At
        // 128x16 the primitive batch's scalar lines and outlines still outweigh
        // its filled rectangle, while the contour spans are vector fills; see
        // `draw_span_fills_report_vector_backend_when_they_dominate`.
        (
            "draw",
            "draw_primitives",
            FourCc::RGBA,
            FourCc::RGBA,
            // Stroke runs have NEON lanes; elsewhere the small row stays
            // on the specialized scalar spans.
            if vector_backend() == eidos_core::CvBackendKind::Neon {
                "neon"
            } else {
                "scalar-specialized"
            },
        ),
        (
            "draw",
            "draw_contours",
            FourCc::RGBA,
            FourCc::RGBA,
            expected_backend_with_specialized_fallback(eidos_core::X86Feature::Sse2),
        ),
        (
            "draw",
            "overlay_mask_replace",
            FourCc::RGBA,
            FourCc::RGBA,
            expected_specialized_ssse3,
        ),
        (
            "draw",
            "overlay_frame_source_over",
            FourCc::RGBA,
            FourCc::RGBA,
            expected_source_over,
        ),
        (
            "motion",
            "highlight_motion",
            FourCc::RGBA,
            FourCc::RGBA,
            // Four-byte replace blends run the lane kernel on AVX2.
            if vector_backend() == eidos_core::CvBackendKind::X86Avx2 {
                "x86-avx2"
            } else {
                expected_specialized_ssse3
            },
        ),
        (
            "motion",
            "running_variance_background",
            FourCc::R8,
            FourCc::R8,
            // Native rows run the lanes on every native backend, and on
            // `wide` on x86-64; the portable arrays keep the scalar rows.
            match vector_backend() {
                eidos_core::CvBackendKind::ScalarSpecialized => "scalar-specialized",
                eidos_core::CvBackendKind::PortableSimd if !cfg!(target_arch = "x86_64") => {
                    "scalar-specialized"
                }
                backend => vector_backend_label(backend),
            },
        ),
        (
            "filter",
            "blur_median",
            FourCc::R8,
            FourCc::R8,
            expected_median,
        ),
        (
            "filter",
            "filter_local",
            FourCc::R8,
            FourCc::R8,
            expected_median,
        ),
        (
            "filter",
            "non_max_suppression",
            FourCc::R8,
            FourCc::R8,
            expected_vector_route(eidos_core::X86Feature::Avx2, "scalar-specialized"),
        ),
        (
            "filter",
            "edge_luma",
            FourCc::R8,
            FourCc::R8,
            expected_edge_native,
        ),
        (
            "filter",
            "sobel_edges",
            FourCc::RGB3,
            FourCc::R8,
            expected_edge_packed,
        ),
        (
            "sampling",
            "sample_remap_linear",
            FourCc::R8,
            FourCc::R8,
            expected_dispatch_backend(),
        ),
    ];

    let mut mismatches = Vec::new();
    for (crate_name, operation, input_format, output_format, expected_backend) in cases {
        let rows = rows
            .iter()
            .filter(|row| {
                row.crate_name == crate_name
                    && row.operation == operation
                    && row.input_format == input_format
                    && row.output_format == output_format
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            rows.len(),
            1,
            "missing {crate_name}/{operation} {input_format:?}->{output_format:?} support row"
        );
        let reports = run_support_rows_benchmarks(&rows, size, 1).expect("support row");
        let report = reports.first().expect("support report");
        let actual = crate::support::backend_label(report);
        if actual != expected_backend {
            mismatches.push(format!(
                "{crate_name}/{operation} {input_format:?}->{output_format:?}: \
                 reported {actual}, expected {expected_backend}"
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "backend labels should track support reporting:\n{}",
        mismatches.join("\n")
    );
}

#[test]
fn draw_span_fills_report_vector_backend_when_they_dominate() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 320,
        height: 240,
    };
    let expected = expected_backend_with_specialized_fallback(eidos_core::X86Feature::Sse2);
    for operation in ["draw_primitives", "draw_contours"] {
        let rows = rows
            .iter()
            .filter(|row| {
                row.crate_name == "draw"
                    && row.operation == operation
                    && row.input_format == FourCc::RGBA
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(rows.len(), 1, "missing draw/{operation} RGBA support row");
        let reports = run_support_rows_benchmarks(&rows, size, 1).expect("support row");
        let report = reports.first().expect("support report");
        assert_eq!(
            crate::support::backend_label(report),
            expected,
            "draw/{operation} RGBA at 320x240 is dominated by span fills"
        );
    }
}

#[test]
fn aruco_detector_support_reports_expected_backend_labels() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 16,
    };
    let expected_scan = expected_scan_backend();
    let cases = [
        (
            "detectors",
            "aruco_mask_prep",
            FourCc::R8,
            FourCc::R8,
            expected_upstream_mask_backend(),
        ),
        (
            "detectors",
            "find_candidate_quads",
            FourCc::R8,
            FourCc::R8,
            expected_scan,
        ),
        (
            "detectors",
            "detect_aruco",
            FourCc::RGBA,
            FourCc::RGBA,
            expected_upstream_mask_contour_backend(),
        ),
        ("aruco", "sample_bit_grid", FourCc::R8, FourCc::R8, "scalar"),
        (
            "aruco",
            "detect_and_decode_quads",
            FourCc::R8,
            FourCc::R8,
            "scalar",
        ),
        ("aruco", "decode_quad", FourCc::R8, FourCc::R8, "scalar"),
    ];

    for (crate_name, operation, input_format, output_format, expected_backend) in cases {
        let rows = rows
            .iter()
            .filter(|row| {
                row.crate_name == crate_name
                    && row.operation == operation
                    && row.input_format == input_format
                    && row.output_format == output_format
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            rows.len(),
            1,
            "missing {crate_name}/{operation} {input_format:?}->{output_format:?} support row"
        );
        let reports = run_support_rows_benchmarks(&rows, size, 1).expect("support row");
        let report = reports.first().expect("support report");
        assert_eq!(
            crate::support::backend_label(report),
            expected_backend,
            "{crate_name}/{operation} {input_format:?}->{output_format:?} backend label should track support reporting"
        );
    }
}

#[test]
fn draw_support_matrix_rows_have_blend_specific_operation_ids() {
    let rows = support_matrix_rows();

    let operation_id = |operation: &str| {
        rows.iter()
            .find(|row| row.crate_name == "draw" && row.operation == operation)
            .map(|row| row.operation_id)
            .expect("draw operation row")
    };

    assert_eq!(
        operation_id("overlay_mask_replace"),
        eidos_core::CvOperationId::DrawMaskOverlayReplace
    );
    assert_eq!(
        operation_id("overlay_mask_source_over"),
        eidos_core::CvOperationId::DrawMaskOverlaySourceOver
    );
    assert_eq!(
        operation_id("overlay_mask_additive"),
        eidos_core::CvOperationId::DrawMaskOverlayAdditive
    );
    assert_eq!(
        operation_id("overlay_frame_replace"),
        eidos_core::CvOperationId::DrawFrameOverlayReplace
    );
    assert_eq!(
        operation_id("overlay_frame_source_over"),
        eidos_core::CvOperationId::DrawFrameOverlaySourceOver
    );
    assert_eq!(
        operation_id("overlay_frame_additive"),
        eidos_core::CvOperationId::DrawFrameOverlayAdditive
    );
    assert!(
        rows.iter()
            .filter(|row| row.crate_name == "draw")
            .all(|row| row.operation_id != eidos_core::CvOperationId::Unknown)
    );
}
