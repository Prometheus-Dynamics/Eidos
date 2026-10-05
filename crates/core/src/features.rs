#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum X86Feature {
    Sse2,
    Ssse3,
    Sse41,
    Avx2,
}

impl X86Feature {
    pub const fn backend_label(self) -> &'static str {
        match self {
            Self::Sse2 => "x86-sse2",
            Self::Ssse3 => "x86-ssse3",
            Self::Sse41 => "x86-sse4.1",
            Self::Avx2 => "x86-avx2",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct X86FeatureSet {
    pub sse2: bool,
    pub ssse3: bool,
    pub sse41: bool,
    pub avx2: bool,
}

impl X86FeatureSet {
    pub fn detect() -> Self {
        detected_x86_features()
    }

    pub const fn supports(self, feature: X86Feature) -> bool {
        match feature {
            X86Feature::Sse2 => self.sse2,
            X86Feature::Ssse3 => self.ssse3,
            X86Feature::Sse41 => self.sse41 && self.ssse3,
            X86Feature::Avx2 => self.avx2,
        }
    }

    pub fn backend_label(self, feature: X86Feature) -> &'static str {
        if self.supports(feature) {
            feature.backend_label()
        } else {
            "scalar"
        }
    }

    pub fn backend_label_with_fallback(
        self,
        primary: X86Feature,
        fallback: X86Feature,
    ) -> &'static str {
        let primary_label = self.backend_label(primary);
        if primary_label != "scalar" {
            primary_label
        } else {
            self.backend_label(fallback)
        }
    }

    pub fn strongest_label(self) -> &'static str {
        if self.supports(X86Feature::Avx2) {
            X86Feature::Avx2.backend_label()
        } else if self.supports(X86Feature::Sse41) {
            X86Feature::Sse41.backend_label()
        } else if self.supports(X86Feature::Ssse3) {
            X86Feature::Ssse3.backend_label()
        } else if self.supports(X86Feature::Sse2) {
            X86Feature::Sse2.backend_label()
        } else {
            "scalar"
        }
    }
}

/// The x86 features this CPU has: detected at run time with `std` (cached
/// by std), the target's compile-time features without it (build with
/// `-C target-feature=+avx2` or `-C target-cpu=...` to get the wider leaves).
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub fn detected_x86_features() -> X86FeatureSet {
    X86FeatureSet {
        sse2: crate::x86_feature_detected!("sse2"),
        ssse3: crate::x86_feature_detected!("ssse3"),
        sse41: crate::x86_feature_detected!("sse4.1"),
        avx2: crate::x86_feature_detected!("avx2"),
    }
}

/// `std::is_x86_feature_detected!` with `std` (run-time detection, cached);
/// without it, whether the target enables the feature at compile time
/// (`cfg!(target_feature = ...)`). Every x86 dispatch in Eidos asks this.
#[cfg(feature = "std")]
#[macro_export]
macro_rules! x86_feature_detected {
    ($feature:tt) => {
        $crate::__private::is_x86_feature_detected!($feature)
    };
}

/// `std::is_x86_feature_detected!` with `std` (run-time detection, cached);
/// without it, whether the target enables the feature at compile time
/// (`cfg!(target_feature = ...)`). Every x86 dispatch in Eidos asks this.
#[cfg(not(feature = "std"))]
#[macro_export]
macro_rules! x86_feature_detected {
    ($feature:tt) => {
        cfg!(target_feature = $feature)
    };
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
pub fn detected_x86_features() -> X86FeatureSet {
    X86FeatureSet::default()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NeonFeature {
    Neon,
}

impl NeonFeature {
    pub const fn backend_label(self) -> &'static str {
        match self {
            Self::Neon => "neon",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NeonFeatureSet {
    pub neon: bool,
}

impl NeonFeatureSet {
    pub fn detect() -> Self {
        detected_neon_features()
    }

    pub const fn supports(self, feature: NeonFeature) -> bool {
        match feature {
            NeonFeature::Neon => self.neon,
        }
    }

    pub fn backend_label(self, feature: NeonFeature) -> &'static str {
        if self.supports(feature) {
            feature.backend_label()
        } else {
            "scalar"
        }
    }

    pub fn strongest_label(self) -> &'static str {
        self.backend_label(NeonFeature::Neon)
    }
}

#[cfg(target_arch = "aarch64")]
pub fn detected_neon_features() -> NeonFeatureSet {
    NeonFeatureSet { neon: true }
}

#[cfg(not(target_arch = "aarch64"))]
pub fn detected_neon_features() -> NeonFeatureSet {
    NeonFeatureSet::default()
}
