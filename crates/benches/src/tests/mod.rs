use super::*;

mod heap_counter;
mod myra_matrix_coverage;
mod operation_inventory;
mod route_contract;
mod route_sidecar;
mod scenario_scratch;
mod support_backends;
mod support_reports;

/// The label of the backend `eidos_frame::vector::dispatch` selects in this
/// build on this CPU.
fn expected_dispatch_backend() -> &'static str {
    struct Probe;
    impl eidos_frame::vector::U8Kernel for Probe {
        type Output = ();
        fn run<V: eidos_frame::vector::U8x>(self) {}
    }
    match eidos_frame::vector::dispatch(Probe).1 {
        eidos_core::CvBackendKind::X86Sse2 => "x86-sse2",
        eidos_core::CvBackendKind::X86Avx2 => "x86-avx2",
        eidos_core::CvBackendKind::Neon => "neon",
        eidos_core::CvBackendKind::PortableSimd => "portable-simd",
        _ => "scalar-specialized",
    }
}

fn expected_backend(feature: eidos_core::X86Feature) -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        let _ = feature;
        return eidos_core::detected_neon_features().backend_label(eidos_core::NeonFeature::Neon);
    }

    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        eidos_core::detected_x86_features().backend_label(feature)
    }

    #[cfg(not(any(
        all(feature = "neon", target_arch = "aarch64"),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    )))]
    {
        let _ = feature;
        "scalar"
    }
}

fn expected_backend_with_fallback(
    primary: eidos_core::X86Feature,
    fallback: eidos_core::X86Feature,
) -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        let _ = (primary, fallback);
        return eidos_core::detected_neon_features().backend_label(eidos_core::NeonFeature::Neon);
    }

    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        eidos_core::detected_x86_features().backend_label_with_fallback(primary, fallback)
    }

    #[cfg(not(any(
        all(feature = "neon", target_arch = "aarch64"),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    )))]
    {
        let _ = (primary, fallback);
        "scalar"
    }
}

fn expected_backend_with_specialized_fallback(feature: eidos_core::X86Feature) -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        let _ = feature;
        if eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon) {
            return "neon";
        }
    }

    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if eidos_core::detected_x86_features().supports(feature) {
            return eidos_core::detected_x86_features().backend_label(feature);
        }
    }

    let _ = feature;
    "scalar-specialized"
}

fn expected_backend_with_specialized_feature_fallback(
    primary: eidos_core::X86Feature,
    fallback: eidos_core::X86Feature,
) -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        let _ = (primary, fallback);
        if eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon) {
            return "neon";
        }
    }

    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        let features = eidos_core::detected_x86_features();
        if features.supports(primary) {
            return features.backend_label(primary);
        }
        if features.supports(fallback) {
            return features.backend_label(fallback);
        }
    }

    let _ = (primary, fallback);
    "scalar-specialized"
}

fn expected_backend_with_portable_simd_fallback(feature: eidos_core::X86Feature) -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        let _ = feature;
        if eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon) {
            return "neon";
        }
    }

    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if eidos_core::detected_x86_features().supports(feature) {
            return eidos_core::detected_x86_features().backend_label(feature);
        }
    }

    #[cfg(feature = "simd")]
    if eidos_frame::row_kernels::simd::is_preferred_u8_backend() {
        return "portable-simd";
    }

    let _ = feature;
    "scalar-specialized"
}

/// A route that runs `feature` on x86, NEON on aarch64, the vector layer on
/// the portable `wide` backend, and otherwise the scalar rows reporting
/// `scalar_label`.
fn expected_vector_route(
    feature: eidos_core::X86Feature,
    scalar_label: &'static str,
) -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        let _ = (feature, scalar_label);
        return "neon";
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    if eidos_core::detected_x86_features().supports(feature) {
        return eidos_core::detected_x86_features().backend_label(feature);
    }
    #[cfg(feature = "simd")]
    if eidos_frame::row_kernels::simd::is_hardware_accelerated() {
        return "portable-simd";
    }
    #[allow(unreachable_code)]
    {
        let _ = feature;
        scalar_label
    }
}

fn expected_gaussian_backend() -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon) {
            return "neon";
        }
    }

    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        let features = eidos_core::detected_x86_features();
        if features.supports(eidos_core::X86Feature::Avx2) {
            return "x86-avx2";
        }
        if features.supports(eidos_core::X86Feature::Sse2) {
            return "x86-sse2";
        }
    }

    #[cfg(feature = "simd")]
    if eidos_frame::row_kernels::simd::is_preferred_u8_backend() {
        return "portable-simd";
    }

    "scalar-specialized"
}

fn expected_scan_backend() -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon) {
            return "neon-scan";
        }
    }

    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return "x86-sse2-scan";
        }
    }

    "scalar"
}

fn expected_edge_packed_backend() -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon) {
            return "neon";
        }
    }

    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        let features = eidos_core::detected_x86_features();
        if features.supports(eidos_core::X86Feature::Ssse3) {
            return "x86-ssse3";
        }
        if features.supports(eidos_core::X86Feature::Sse2) {
            return "x86-sse2";
        }
    }

    // Packed gradients take the vector layer on wide-only builds.
    #[cfg(feature = "simd")]
    if eidos_frame::row_kernels::simd::is_hardware_accelerated() {
        return "portable-simd";
    }

    "scalar-specialized"
}

/// Native-luma edges (the Laplacian) always run on the vector layer.
fn expected_edge_native_backend() -> &'static str {
    expected_vector_route(eidos_core::X86Feature::Avx2, "scalar-specialized")
}

fn expected_upstream_mask_backend() -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon) {
            return "upstream-mask+neon";
        }
    }

    "upstream-mask"
}

fn expected_upstream_mask_contour_backend() -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon) {
            return "upstream-mask+neon+neon-scan";
        }
    }

    "upstream-mask+contour"
}
