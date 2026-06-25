use super::*;

mod operation_inventory;
mod scenario_scratch;
mod support_backends;
mod support_reports;

fn expected_backend(feature: eidos_core::X86Feature) -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        let _ = feature;
        return eidos_core::detected_neon_features().backend_label(eidos_core::NeonFeature::Neon);
    }

    #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
    eidos_core::detected_x86_features().backend_label(feature)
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

    #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
    eidos_core::detected_x86_features().backend_label_with_fallback(primary, fallback)
}

fn expected_scan_backend() -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon) {
            return "neon-scan";
        }
    }

    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        "x86-sse2-scan"
    } else {
        "scalar"
    }
}

fn expected_edge_packed_backend() -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon) {
            return "neon";
        }
    }

    let features = eidos_core::detected_x86_features();
    if features.supports(eidos_core::X86Feature::Sse2)
        && features.supports(eidos_core::X86Feature::Ssse3)
    {
        "x86-sse2+ssse3"
    } else if features.supports(eidos_core::X86Feature::Sse2) {
        "x86-sse2"
    } else {
        "scalar"
    }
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
