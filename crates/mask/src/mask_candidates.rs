#[allow(unused_imports)]
use eidos_core::prelude::*;

#[cfg(feature = "rayon")]
use rayon::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RawMaskCandidateBackend {
    Scalar,
    #[cfg(feature = "simd")]
    Simd,
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    Neon,
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    X86,
    #[cfg(feature = "rayon")]
    Rayon,
}

impl RawMaskCandidateBackend {
    pub fn name(self) -> &'static str {
        match self {
            Self::Scalar => "scalar",
            #[cfg(feature = "simd")]
            Self::Simd => "simd",
            #[cfg(all(
                feature = "neon",
                any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
            ))]
            Self::Neon => "neon",
            #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
            Self::X86 => "x86",
            #[cfg(feature = "rayon")]
            Self::Rayon => "rayon",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RawMaskCandidateImplementation {
    Native,
    ScalarFallback,
}

impl RawMaskCandidateImplementation {
    pub fn name(self) -> &'static str {
        match self {
            Self::Native => "native",
            Self::ScalarFallback => "scalar_fallback",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RawMaskCandidateKind {
    BradleyRollingMask {
        window: usize,
        threshold_pct: u32,
    },
    BradleyRollingRuns {
        window: usize,
        threshold_pct: u32,
    },
    BradleyRollingRunsFast {
        window: usize,
        threshold_pct: u32,
    },
    SparseThresholdMask {
        threshold: u8,
    },
    SparseThresholdRuns {
        threshold: u8,
    },
    SparseThresholdChunkRuns {
        threshold: u8,
        chunk_width: usize,
    },
    SparseLocalContrastMask {
        contrast: u8,
        radius: usize,
    },
    SparseLocalContrastChunkRuns {
        contrast: u8,
        radius: usize,
        chunk_width: usize,
    },
    LocalStatsSauvolaMask {
        window: usize,
        k_milli: i32,
        r: u32,
    },
    LocalStatsSauvolaRuns {
        window: usize,
        k_milli: i32,
        r: u32,
    },
    LocalStatsNiblackMask {
        window: usize,
        k_milli: i32,
    },
    LocalStatsNiblackRuns {
        window: usize,
        k_milli: i32,
    },
    MorphContrastMask {
        mode: MorphContrastMode,
        window: usize,
        range_threshold: u8,
        contrast_threshold: u8,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MorphContrastMode {
    DarkBlackHat,
    BrightTopHat,
    LocalRange,
}

impl RawMaskCandidateKind {
    pub fn name(self) -> String {
        match self {
            Self::BradleyRollingMask {
                window,
                threshold_pct,
            } => format!("bradley_rolling_mask_w{window}_t{threshold_pct}"),
            Self::BradleyRollingRuns {
                window,
                threshold_pct,
            } => format!("bradley_rolling_runs_w{window}_t{threshold_pct}"),
            Self::BradleyRollingRunsFast {
                window,
                threshold_pct,
            } => format!("bradley_rolling_runs_fast_w{window}_t{threshold_pct}"),
            Self::SparseThresholdMask { threshold } => {
                format!("sparse_threshold_mask_t{threshold}")
            }
            Self::SparseThresholdRuns { threshold } => {
                format!("sparse_threshold_runs_t{threshold}")
            }
            Self::SparseThresholdChunkRuns {
                threshold,
                chunk_width,
            } => format!("sparse_threshold_chunk_runs_t{threshold}_c{chunk_width}"),
            Self::SparseLocalContrastMask { contrast, radius } => {
                format!("sparse_local_contrast_mask_c{contrast}_r{radius}")
            }
            Self::SparseLocalContrastChunkRuns {
                contrast,
                radius,
                chunk_width,
            } => format!("sparse_local_contrast_chunk_runs_c{contrast}_r{radius}_c{chunk_width}"),
            Self::LocalStatsSauvolaMask { window, k_milli, r } => {
                format!("local_stats_sauvola_mask_w{window}_k{k_milli}_r{r}")
            }
            Self::LocalStatsSauvolaRuns { window, k_milli, r } => {
                format!("local_stats_sauvola_runs_w{window}_k{k_milli}_r{r}")
            }
            Self::LocalStatsNiblackMask { window, k_milli } => {
                format!("local_stats_niblack_mask_w{window}_k{k_milli}")
            }
            Self::LocalStatsNiblackRuns { window, k_milli } => {
                format!("local_stats_niblack_runs_w{window}_k{k_milli}")
            }
            Self::MorphContrastMask {
                mode,
                window,
                range_threshold,
                contrast_threshold,
            } => format!(
                "morph_{}_mask_w{window}_r{range_threshold}_c{contrast_threshold}",
                mode.name()
            ),
        }
    }

    pub fn emits_mask(self) -> bool {
        matches!(
            self,
            Self::BradleyRollingMask { .. }
                | Self::SparseThresholdMask { .. }
                | Self::SparseLocalContrastMask { .. }
                | Self::LocalStatsSauvolaMask { .. }
                | Self::LocalStatsNiblackMask { .. }
                | Self::MorphContrastMask { .. }
        )
    }

    pub fn emits_runs(self) -> bool {
        !self.emits_mask()
    }
}

pub fn raw_mask_candidate_implementation(
    kind: RawMaskCandidateKind,
    backend: RawMaskCandidateBackend,
) -> RawMaskCandidateImplementation {
    #[cfg(not(any(
        feature = "simd",
        feature = "rayon",
        all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    )))]
    let _ = kind;

    match backend {
        RawMaskCandidateBackend::Scalar => RawMaskCandidateImplementation::Native,
        #[cfg(feature = "simd")]
        RawMaskCandidateBackend::Simd => match kind {
            RawMaskCandidateKind::BradleyRollingMask { .. }
            | RawMaskCandidateKind::BradleyRollingRuns { .. }
            | RawMaskCandidateKind::BradleyRollingRunsFast { .. }
            | RawMaskCandidateKind::SparseThresholdMask { .. }
            | RawMaskCandidateKind::SparseThresholdRuns { .. }
            | RawMaskCandidateKind::SparseThresholdChunkRuns { .. }
            | RawMaskCandidateKind::SparseLocalContrastMask { .. }
            | RawMaskCandidateKind::SparseLocalContrastChunkRuns { .. }
            | RawMaskCandidateKind::LocalStatsSauvolaMask { .. }
            | RawMaskCandidateKind::LocalStatsSauvolaRuns { .. }
            | RawMaskCandidateKind::LocalStatsNiblackMask { .. }
            | RawMaskCandidateKind::LocalStatsNiblackRuns { .. }
            | RawMaskCandidateKind::MorphContrastMask { .. } => {
                RawMaskCandidateImplementation::Native
            }
        },
        #[cfg(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ))]
        RawMaskCandidateBackend::Neon => match kind {
            RawMaskCandidateKind::BradleyRollingMask { .. }
            | RawMaskCandidateKind::BradleyRollingRuns { .. }
            | RawMaskCandidateKind::BradleyRollingRunsFast { .. }
            | RawMaskCandidateKind::SparseThresholdMask { .. }
            | RawMaskCandidateKind::SparseThresholdRuns { .. }
            | RawMaskCandidateKind::SparseThresholdChunkRuns { .. }
            | RawMaskCandidateKind::SparseLocalContrastMask { .. }
            | RawMaskCandidateKind::SparseLocalContrastChunkRuns { .. }
            | RawMaskCandidateKind::LocalStatsSauvolaMask { .. }
            | RawMaskCandidateKind::LocalStatsSauvolaRuns { .. }
            | RawMaskCandidateKind::LocalStatsNiblackMask { .. }
            | RawMaskCandidateKind::LocalStatsNiblackRuns { .. }
            | RawMaskCandidateKind::MorphContrastMask { .. } => {
                RawMaskCandidateImplementation::Native
            }
        },
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        RawMaskCandidateBackend::X86 => match kind {
            RawMaskCandidateKind::BradleyRollingMask { .. }
            | RawMaskCandidateKind::BradleyRollingRuns { .. }
            | RawMaskCandidateKind::BradleyRollingRunsFast { .. }
            | RawMaskCandidateKind::SparseThresholdMask { .. }
            | RawMaskCandidateKind::SparseThresholdRuns { .. }
            | RawMaskCandidateKind::SparseThresholdChunkRuns { .. }
            | RawMaskCandidateKind::SparseLocalContrastMask { .. }
            | RawMaskCandidateKind::SparseLocalContrastChunkRuns { .. }
            | RawMaskCandidateKind::LocalStatsSauvolaMask { .. }
            | RawMaskCandidateKind::LocalStatsSauvolaRuns { .. }
            | RawMaskCandidateKind::LocalStatsNiblackMask { .. }
            | RawMaskCandidateKind::LocalStatsNiblackRuns { .. }
            | RawMaskCandidateKind::MorphContrastMask { .. } => {
                RawMaskCandidateImplementation::Native
            }
        },
        #[cfg(feature = "rayon")]
        RawMaskCandidateBackend::Rayon => match kind {
            RawMaskCandidateKind::BradleyRollingMask { .. }
            | RawMaskCandidateKind::BradleyRollingRuns { .. }
            | RawMaskCandidateKind::BradleyRollingRunsFast { .. }
            | RawMaskCandidateKind::SparseThresholdMask { .. }
            | RawMaskCandidateKind::SparseThresholdRuns { .. }
            | RawMaskCandidateKind::SparseThresholdChunkRuns { .. }
            | RawMaskCandidateKind::SparseLocalContrastMask { .. }
            | RawMaskCandidateKind::SparseLocalContrastChunkRuns { .. }
            | RawMaskCandidateKind::LocalStatsSauvolaMask { .. }
            | RawMaskCandidateKind::LocalStatsSauvolaRuns { .. }
            | RawMaskCandidateKind::LocalStatsNiblackMask { .. }
            | RawMaskCandidateKind::LocalStatsNiblackRuns { .. }
            | RawMaskCandidateKind::MorphContrastMask { .. } => {
                RawMaskCandidateImplementation::Native
            }
        },
    }
}

impl MorphContrastMode {
    pub fn name(self) -> &'static str {
        match self {
            Self::DarkBlackHat => "dark",
            Self::BrightTopHat => "bright",
            Self::LocalRange => "range",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RawMaskCandidateRun {
    pub y: u32,
    pub start_x: u32,
    pub end_x: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RawMaskCandidateStats {
    pub active_pixels: u64,
    pub row_runs: u64,
    pub checksum: u64,
}

#[derive(Clone, Debug, Default)]
pub struct RawMaskCandidateScratch {
    vertical_u16: Vec<u16>,
    vertical_u32: Vec<u32>,
    vertical_sumsq: Vec<u64>,
    runs: Vec<RawMaskCandidateRun>,
    #[cfg_attr(not(feature = "rayon"), allow(dead_code))]
    sum_integral: Vec<u32>,
    #[cfg_attr(not(feature = "rayon"), allow(dead_code))]
    sumsq_integral: Vec<u64>,
    row_min: Vec<u8>,
    row_max: Vec<u8>,
    #[cfg_attr(
        not(any(
            feature = "simd",
            feature = "rayon",
            all(
                feature = "neon",
                any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
            ),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
        )),
        allow(dead_code)
    )]
    local_min: Vec<u8>,
    #[cfg_attr(
        not(any(
            feature = "simd",
            feature = "rayon",
            all(
                feature = "neon",
                any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
            ),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
        )),
        allow(dead_code)
    )]
    local_max: Vec<u8>,
    row_active_prev: Vec<u8>,
    deque_min: Vec<usize>,
    deque_max: Vec<usize>,
}

impl RawMaskCandidateScratch {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn runs(&self) -> &[RawMaskCandidateRun] {
        &self.runs
    }

    pub fn clear_runs(&mut self) {
        self.runs.clear();
    }
}

pub fn run_raw_mask_candidate(
    luma: &[u8],
    width: usize,
    height: usize,
    kind: RawMaskCandidateKind,
    backend: RawMaskCandidateBackend,
    scratch: &mut RawMaskCandidateScratch,
    mask: Option<&mut [u8]>,
) -> RawMaskCandidateStats {
    match backend {
        RawMaskCandidateBackend::Scalar => {
            run_raw_mask_candidate_scalar(luma, width, height, kind, scratch, mask)
        }
        #[cfg(feature = "simd")]
        RawMaskCandidateBackend::Simd => {
            run_raw_mask_candidate_simd(luma, width, height, kind, scratch, mask)
        }
        #[cfg(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ))]
        // On 32-bit ARM without NEON the scalar candidate (same output).
        RawMaskCandidateBackend::Neon if !eidos_frame::neon_ready() => {
            run_raw_mask_candidate_scalar(luma, width, height, kind, scratch, mask)
        }
        #[cfg(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ))]
        RawMaskCandidateBackend::Neon => {
            run_raw_mask_candidate_neon(luma, width, height, kind, scratch, mask)
        }
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        RawMaskCandidateBackend::X86 => {
            run_raw_mask_candidate_x86(luma, width, height, kind, scratch, mask)
        }
        #[cfg(feature = "rayon")]
        RawMaskCandidateBackend::Rayon => {
            run_raw_mask_candidate_rayon(luma, width, height, kind, scratch, mask)
        }
    }
}

fn run_raw_mask_candidate_scalar(
    luma: &[u8],
    width: usize,
    height: usize,
    kind: RawMaskCandidateKind,
    scratch: &mut RawMaskCandidateScratch,
    mask: Option<&mut [u8]>,
) -> RawMaskCandidateStats {
    validate_raw_shape(luma, width, height, mask.as_deref());
    match kind {
        RawMaskCandidateKind::BradleyRollingMask {
            window,
            threshold_pct,
        } => bradley_rolling_mask(
            luma,
            width,
            height,
            window,
            threshold_pct,
            scratch,
            mask.expect("BradleyRollingMask requires a destination mask"),
        ),
        RawMaskCandidateKind::BradleyRollingRuns {
            window,
            threshold_pct,
        } => bradley_rolling_runs(luma, width, height, window, threshold_pct, scratch),
        RawMaskCandidateKind::BradleyRollingRunsFast {
            window,
            threshold_pct,
        } => bradley_rolling_runs_fast(luma, width, height, window, threshold_pct, scratch),
        RawMaskCandidateKind::SparseThresholdMask { threshold } => {
            sparse_threshold_mask(luma, width, height, threshold, mask.expect("mask required"))
        }
        RawMaskCandidateKind::SparseThresholdRuns { threshold } => {
            sparse_threshold_runs(luma, width, height, threshold, scratch)
        }
        RawMaskCandidateKind::SparseThresholdChunkRuns {
            threshold,
            chunk_width,
        } => sparse_threshold_chunk_runs(luma, width, height, threshold, chunk_width, scratch),
        RawMaskCandidateKind::SparseLocalContrastMask { contrast, radius } => {
            sparse_local_contrast_mask(
                luma,
                width,
                height,
                contrast,
                radius,
                scratch,
                mask.expect("mask required"),
            )
        }
        RawMaskCandidateKind::SparseLocalContrastChunkRuns {
            contrast,
            radius,
            chunk_width,
        } => sparse_local_contrast_chunk_runs(
            luma,
            width,
            height,
            contrast,
            radius,
            chunk_width,
            scratch,
        ),
        RawMaskCandidateKind::LocalStatsSauvolaMask { window, k_milli, r } => local_stats_mask(
            luma,
            width,
            height,
            LocalStatsMode::Sauvola { r },
            window,
            k_milli,
            scratch,
            mask.expect("mask required"),
        ),
        RawMaskCandidateKind::LocalStatsSauvolaRuns { window, k_milli, r } => local_stats_runs(
            luma,
            width,
            height,
            LocalStatsMode::Sauvola { r },
            window,
            k_milli,
            scratch,
        ),
        RawMaskCandidateKind::LocalStatsNiblackMask { window, k_milli } => local_stats_mask(
            luma,
            width,
            height,
            LocalStatsMode::Niblack,
            window,
            k_milli,
            scratch,
            mask.expect("mask required"),
        ),
        RawMaskCandidateKind::LocalStatsNiblackRuns { window, k_milli } => local_stats_runs(
            luma,
            width,
            height,
            LocalStatsMode::Niblack,
            window,
            k_milli,
            scratch,
        ),
        RawMaskCandidateKind::MorphContrastMask {
            mode,
            window,
            range_threshold,
            contrast_threshold,
        } => morph_contrast_mask(
            luma,
            width,
            height,
            mode,
            window,
            range_threshold,
            contrast_threshold,
            scratch,
            mask.expect("mask required"),
        ),
    }
}

#[cfg(feature = "simd")]
fn run_raw_mask_candidate_simd(
    luma: &[u8],
    width: usize,
    height: usize,
    kind: RawMaskCandidateKind,
    scratch: &mut RawMaskCandidateScratch,
    mask: Option<&mut [u8]>,
) -> RawMaskCandidateStats {
    validate_raw_shape(luma, width, height, mask.as_deref());
    match kind {
        RawMaskCandidateKind::BradleyRollingMask {
            window,
            threshold_pct,
        } => bradley_rolling_mask(
            luma,
            width,
            height,
            window,
            threshold_pct,
            scratch,
            mask.expect("BradleyRollingMask requires a destination mask"),
        ),
        RawMaskCandidateKind::BradleyRollingRuns {
            window,
            threshold_pct,
        } => bradley_rolling_runs(luma, width, height, window, threshold_pct, scratch),
        RawMaskCandidateKind::BradleyRollingRunsFast {
            window,
            threshold_pct,
        } => bradley_rolling_runs_fast(luma, width, height, window, threshold_pct, scratch),
        RawMaskCandidateKind::SparseThresholdMask { threshold } => sparse_threshold_mask_chunked(
            luma,
            width,
            height,
            threshold,
            mask.expect("mask required"),
        ),
        RawMaskCandidateKind::SparseThresholdRuns { threshold } => {
            sparse_threshold_chunk_runs(luma, width, height, threshold, 32, scratch)
        }
        RawMaskCandidateKind::SparseThresholdChunkRuns {
            threshold,
            chunk_width,
        } => sparse_threshold_chunk_runs(luma, width, height, threshold, chunk_width, scratch),
        RawMaskCandidateKind::SparseLocalContrastMask { contrast, radius } => {
            sparse_local_contrast_mask(
                luma,
                width,
                height,
                contrast,
                radius,
                scratch,
                mask.expect("mask required"),
            )
        }
        RawMaskCandidateKind::SparseLocalContrastChunkRuns {
            contrast,
            radius,
            chunk_width,
        } => sparse_local_contrast_chunk_runs(
            luma,
            width,
            height,
            contrast,
            radius,
            chunk_width,
            scratch,
        ),
        RawMaskCandidateKind::LocalStatsSauvolaMask { window, k_milli, r } => local_stats_mask(
            luma,
            width,
            height,
            LocalStatsMode::Sauvola { r },
            window,
            k_milli,
            scratch,
            mask.expect("mask required"),
        ),
        RawMaskCandidateKind::LocalStatsSauvolaRuns { window, k_milli, r } => local_stats_runs(
            luma,
            width,
            height,
            LocalStatsMode::Sauvola { r },
            window,
            k_milli,
            scratch,
        ),
        RawMaskCandidateKind::LocalStatsNiblackMask { window, k_milli } => local_stats_mask(
            luma,
            width,
            height,
            LocalStatsMode::Niblack,
            window,
            k_milli,
            scratch,
            mask.expect("mask required"),
        ),
        RawMaskCandidateKind::LocalStatsNiblackRuns { window, k_milli } => local_stats_runs(
            luma,
            width,
            height,
            LocalStatsMode::Niblack,
            window,
            k_milli,
            scratch,
        ),
        RawMaskCandidateKind::MorphContrastMask {
            mode,
            window,
            range_threshold,
            contrast_threshold,
        } => morph_contrast_mask_materialized(
            luma,
            width,
            height,
            mode,
            window,
            range_threshold,
            contrast_threshold,
            scratch,
            mask.expect("mask required"),
        ),
    }
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
fn run_raw_mask_candidate_neon(
    luma: &[u8],
    width: usize,
    height: usize,
    kind: RawMaskCandidateKind,
    scratch: &mut RawMaskCandidateScratch,
    mask: Option<&mut [u8]>,
) -> RawMaskCandidateStats {
    validate_raw_shape(luma, width, height, mask.as_deref());
    match kind {
        RawMaskCandidateKind::BradleyRollingMask {
            window,
            threshold_pct,
        } => bradley_rolling_mask(
            luma,
            width,
            height,
            window,
            threshold_pct,
            scratch,
            mask.expect("BradleyRollingMask requires a destination mask"),
        ),
        RawMaskCandidateKind::BradleyRollingRuns {
            window,
            threshold_pct,
        } => bradley_rolling_runs(luma, width, height, window, threshold_pct, scratch),
        RawMaskCandidateKind::BradleyRollingRunsFast {
            window,
            threshold_pct,
        } => bradley_rolling_runs_fast(luma, width, height, window, threshold_pct, scratch),
        RawMaskCandidateKind::SparseThresholdMask { threshold } => {
            sparse_threshold_mask_neon(luma, width, height, threshold, mask.expect("mask required"))
        }
        RawMaskCandidateKind::SparseThresholdRuns { threshold } => {
            sparse_threshold_runs_neon(luma, width, height, threshold, scratch)
        }
        RawMaskCandidateKind::SparseThresholdChunkRuns { threshold, .. } => {
            sparse_threshold_runs_neon(luma, width, height, threshold, scratch)
        }
        RawMaskCandidateKind::SparseLocalContrastMask { contrast, radius } => {
            sparse_local_contrast_mask_neon(
                luma,
                width,
                height,
                contrast,
                radius,
                scratch,
                mask.expect("mask required"),
            )
        }
        RawMaskCandidateKind::SparseLocalContrastChunkRuns {
            contrast,
            radius,
            chunk_width: _,
        } => sparse_local_contrast_runs_neon(luma, width, height, contrast, radius, scratch),
        RawMaskCandidateKind::LocalStatsSauvolaMask { window, k_milli, r } => local_stats_mask(
            luma,
            width,
            height,
            LocalStatsMode::Sauvola { r },
            window,
            k_milli,
            scratch,
            mask.expect("mask required"),
        ),
        RawMaskCandidateKind::LocalStatsSauvolaRuns { window, k_milli, r } => local_stats_runs(
            luma,
            width,
            height,
            LocalStatsMode::Sauvola { r },
            window,
            k_milli,
            scratch,
        ),
        RawMaskCandidateKind::LocalStatsNiblackMask { window, k_milli } => local_stats_mask(
            luma,
            width,
            height,
            LocalStatsMode::Niblack,
            window,
            k_milli,
            scratch,
            mask.expect("mask required"),
        ),
        RawMaskCandidateKind::LocalStatsNiblackRuns { window, k_milli } => local_stats_runs(
            luma,
            width,
            height,
            LocalStatsMode::Niblack,
            window,
            k_milli,
            scratch,
        ),
        RawMaskCandidateKind::MorphContrastMask {
            mode,
            window,
            range_threshold,
            contrast_threshold,
        } => morph_contrast_mask_neon(
            luma,
            width,
            height,
            mode,
            window,
            range_threshold,
            contrast_threshold,
            scratch,
            mask.expect("mask required"),
        ),
    }
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
fn run_raw_mask_candidate_x86(
    luma: &[u8],
    width: usize,
    height: usize,
    kind: RawMaskCandidateKind,
    scratch: &mut RawMaskCandidateScratch,
    mask: Option<&mut [u8]>,
) -> RawMaskCandidateStats {
    validate_raw_shape(luma, width, height, mask.as_deref());
    match kind {
        RawMaskCandidateKind::BradleyRollingMask {
            window,
            threshold_pct,
        } => bradley_rolling_mask(
            luma,
            width,
            height,
            window,
            threshold_pct,
            scratch,
            mask.expect("BradleyRollingMask requires a destination mask"),
        ),
        RawMaskCandidateKind::BradleyRollingRuns {
            window,
            threshold_pct,
        } => bradley_rolling_runs(luma, width, height, window, threshold_pct, scratch),
        RawMaskCandidateKind::BradleyRollingRunsFast {
            window,
            threshold_pct,
        } => bradley_rolling_runs_fast(luma, width, height, window, threshold_pct, scratch),
        RawMaskCandidateKind::SparseThresholdMask { threshold } => {
            sparse_threshold_mask_x86(luma, width, height, threshold, mask.expect("mask required"))
        }
        RawMaskCandidateKind::SparseThresholdRuns { threshold } => {
            sparse_threshold_runs_x86(luma, width, height, threshold, scratch)
        }
        RawMaskCandidateKind::SparseThresholdChunkRuns { threshold, .. } => {
            sparse_threshold_runs_x86(luma, width, height, threshold, scratch)
        }
        RawMaskCandidateKind::SparseLocalContrastMask { contrast, radius } => {
            sparse_local_contrast_mask_x86(
                luma,
                width,
                height,
                contrast,
                radius,
                scratch,
                mask.expect("mask required"),
            )
        }
        RawMaskCandidateKind::SparseLocalContrastChunkRuns {
            contrast,
            radius,
            chunk_width: _,
        } => sparse_local_contrast_runs_x86(luma, width, height, contrast, radius, scratch),
        RawMaskCandidateKind::LocalStatsSauvolaMask { window, k_milli, r } => local_stats_mask(
            luma,
            width,
            height,
            LocalStatsMode::Sauvola { r },
            window,
            k_milli,
            scratch,
            mask.expect("mask required"),
        ),
        RawMaskCandidateKind::LocalStatsSauvolaRuns { window, k_milli, r } => local_stats_runs(
            luma,
            width,
            height,
            LocalStatsMode::Sauvola { r },
            window,
            k_milli,
            scratch,
        ),
        RawMaskCandidateKind::LocalStatsNiblackMask { window, k_milli } => local_stats_mask(
            luma,
            width,
            height,
            LocalStatsMode::Niblack,
            window,
            k_milli,
            scratch,
            mask.expect("mask required"),
        ),
        RawMaskCandidateKind::LocalStatsNiblackRuns { window, k_milli } => local_stats_runs(
            luma,
            width,
            height,
            LocalStatsMode::Niblack,
            window,
            k_milli,
            scratch,
        ),
        RawMaskCandidateKind::MorphContrastMask {
            mode,
            window,
            range_threshold,
            contrast_threshold,
        } => morph_contrast_mask_x86(
            luma,
            width,
            height,
            mode,
            window,
            range_threshold,
            contrast_threshold,
            scratch,
            mask.expect("mask required"),
        ),
    }
}

#[cfg(feature = "rayon")]
fn run_raw_mask_candidate_rayon(
    luma: &[u8],
    width: usize,
    height: usize,
    kind: RawMaskCandidateKind,
    scratch: &mut RawMaskCandidateScratch,
    mask: Option<&mut [u8]>,
) -> RawMaskCandidateStats {
    validate_raw_shape(luma, width, height, mask.as_deref());
    match kind {
        RawMaskCandidateKind::BradleyRollingMask {
            window,
            threshold_pct,
        } => bradley_integral_mask_rayon(
            luma,
            width,
            height,
            window,
            threshold_pct,
            scratch,
            mask.expect("mask required"),
        ),
        RawMaskCandidateKind::BradleyRollingRuns {
            window,
            threshold_pct,
        }
        | RawMaskCandidateKind::BradleyRollingRunsFast {
            window,
            threshold_pct,
        } => bradley_integral_runs_rayon(luma, width, height, window, threshold_pct, scratch),
        RawMaskCandidateKind::SparseThresholdMask { threshold } => sparse_threshold_mask_rayon(
            luma,
            width,
            height,
            threshold,
            mask.expect("mask required"),
        ),
        RawMaskCandidateKind::SparseThresholdRuns { threshold }
        | RawMaskCandidateKind::SparseThresholdChunkRuns { threshold, .. } => {
            sparse_threshold_runs_rayon(luma, width, height, threshold, scratch)
        }
        RawMaskCandidateKind::SparseLocalContrastMask { contrast, radius } => {
            sparse_local_contrast_mask_rayon(
                luma,
                width,
                height,
                contrast,
                radius,
                scratch,
                mask.expect("mask required"),
            )
        }
        RawMaskCandidateKind::SparseLocalContrastChunkRuns {
            contrast,
            radius,
            chunk_width,
        } => sparse_local_contrast_chunk_runs_rayon(
            luma,
            width,
            height,
            contrast,
            radius,
            chunk_width,
            scratch,
        ),
        RawMaskCandidateKind::LocalStatsSauvolaMask { window, k_milli, r } => {
            local_stats_mask_rayon(
                luma,
                width,
                height,
                LocalStatsMode::Sauvola { r },
                window,
                k_milli,
                scratch,
                mask.expect("mask required"),
            )
        }
        RawMaskCandidateKind::LocalStatsNiblackMask { window, k_milli } => local_stats_mask_rayon(
            luma,
            width,
            height,
            LocalStatsMode::Niblack,
            window,
            k_milli,
            scratch,
            mask.expect("mask required"),
        ),
        RawMaskCandidateKind::LocalStatsSauvolaRuns { window, k_milli, r } => local_stats_runs(
            luma,
            width,
            height,
            LocalStatsMode::Sauvola { r },
            window,
            k_milli,
            scratch,
        ),
        RawMaskCandidateKind::LocalStatsNiblackRuns { window, k_milli } => local_stats_runs(
            luma,
            width,
            height,
            LocalStatsMode::Niblack,
            window,
            k_milli,
            scratch,
        ),
        RawMaskCandidateKind::MorphContrastMask {
            mode,
            window,
            range_threshold,
            contrast_threshold,
        } => morph_contrast_mask_rayon(
            luma,
            width,
            height,
            mode,
            window,
            range_threshold,
            contrast_threshold,
            scratch,
            mask.expect("mask required"),
        ),
    }
}

fn validate_raw_shape(luma: &[u8], width: usize, height: usize, mask: Option<&[u8]>) {
    let pixels = width
        .checked_mul(height)
        .expect("raw mask candidate dimensions overflow");
    assert_eq!(
        luma.len(),
        pixels,
        "luma length does not match width*height"
    );
    if let Some(mask) = mask {
        assert_eq!(
            mask.len(),
            pixels,
            "mask length does not match width*height"
        );
    }
}

fn bradley_rolling_mask(
    luma: &[u8],
    width: usize,
    height: usize,
    window: usize,
    threshold_pct: u32,
    scratch: &mut RawMaskCandidateScratch,
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    if rolling_window_fits_u16(height, window) {
        scratch.vertical_u16.resize(width, 0);
        bradley_rolling_mask_u16(
            luma,
            width,
            height,
            window,
            threshold_pct,
            &mut scratch.vertical_u16[..width],
            mask,
        )
    } else {
        scratch.vertical_u32.resize(width, 0);
        bradley_rolling_mask_u32(
            luma,
            width,
            height,
            window,
            threshold_pct,
            &mut scratch.vertical_u32[..width],
            mask,
        )
    }
}

fn bradley_rolling_mask_u16(
    luma: &[u8],
    width: usize,
    height: usize,
    window: usize,
    threshold_pct: u32,
    vertical: &mut [u16],
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    vertical.fill(0);
    let radius = window / 2;
    let keep_pct = 100u64.saturating_sub(threshold_pct as u64);
    let mut y0_prev = 0usize;
    let mut y1_prev = 0usize;
    let mut out = RawMaskCandidateStats::default();
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(height);
        while y1_prev < y1 && y0_prev < y0 {
            let add_row = y1_prev * width;
            let sub_row = y0_prev * width;
            add_sub_luma_row_u16(
                &luma[add_row..add_row + width],
                &luma[sub_row..sub_row + width],
                vertical,
            );
            y1_prev += 1;
            y0_prev += 1;
        }
        while y1_prev < y1 {
            let row = y1_prev * width;
            add_luma_row_u16(&luma[row..row + width], vertical);
            y1_prev += 1;
        }
        while y0_prev < y0 {
            let row = y0_prev * width;
            subtract_luma_row_u16(&luma[row..row + width], vertical);
            y0_prev += 1;
        }

        let row = &luma[y * width..y * width + width];
        let dst = &mut mask[y * width..y * width + width];
        emit_bradley_row_mask(row, dst, vertical, y, y1 - y0, radius, keep_pct, &mut out);
    }
    finish_stats(out)
}

fn bradley_rolling_mask_u32(
    luma: &[u8],
    width: usize,
    height: usize,
    window: usize,
    threshold_pct: u32,
    vertical: &mut [u32],
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    vertical.fill(0);
    let radius = window / 2;
    let keep_pct = 100u64.saturating_sub(threshold_pct as u64);
    let mut y0_prev = 0usize;
    let mut y1_prev = 0usize;
    let mut out = RawMaskCandidateStats::default();
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(height);
        while y1_prev < y1 && y0_prev < y0 {
            let add_row = y1_prev * width;
            let sub_row = y0_prev * width;
            add_sub_luma_row_u32(
                &luma[add_row..add_row + width],
                &luma[sub_row..sub_row + width],
                vertical,
            );
            y1_prev += 1;
            y0_prev += 1;
        }
        while y1_prev < y1 {
            let row = y1_prev * width;
            add_luma_row_u32(&luma[row..row + width], vertical);
            y1_prev += 1;
        }
        while y0_prev < y0 {
            let row = y0_prev * width;
            subtract_luma_row_u32(&luma[row..row + width], vertical);
            y0_prev += 1;
        }

        let row = &luma[y * width..y * width + width];
        let dst = &mut mask[y * width..y * width + width];
        emit_bradley_row_mask(row, dst, vertical, y, y1 - y0, radius, keep_pct, &mut out);
    }
    finish_stats(out)
}

#[cfg(feature = "rayon")]
fn bradley_integral_mask_rayon(
    luma: &[u8],
    width: usize,
    height: usize,
    window: usize,
    threshold_pct: u32,
    scratch: &mut RawMaskCandidateScratch,
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    build_sum_integral(luma, width, height, scratch);
    let radius = window / 2;
    let keep_pct = 100u64.saturating_sub(threshold_pct as u64);
    let stride = width + 1;
    let integral = &scratch.sum_integral;
    let out = mask
        .par_chunks_mut(width)
        .zip(luma.par_chunks(width))
        .enumerate()
        .map(|(y, (dst, row))| {
            let y0 = y.saturating_sub(radius);
            let y1 = (y + radius + 1).min(height);
            let mut out = RawMaskCandidateStats::default();
            let mut in_run = false;
            for x in 0..width {
                let x0 = x.saturating_sub(radius);
                let x1 = (x + radius + 1).min(width);
                let window_sum = rect_sum_u32(integral, stride, x0, x1, y0, y1);
                let count = ((x1 - x0) * (y1 - y0)) as u64;
                let active = u64::from(row[x]) * count * 100 <= u64::from(window_sum) * keep_pct;
                dst[x] = if active { 255 } else { 0 };
                record_pixel(&mut out, x, y, active, &mut in_run);
            }
            out
        })
        .reduce(RawMaskCandidateStats::default, merge_stats);
    finish_stats(out)
}

#[cfg(feature = "rayon")]
fn bradley_integral_runs_rayon(
    luma: &[u8],
    width: usize,
    height: usize,
    window: usize,
    threshold_pct: u32,
    scratch: &mut RawMaskCandidateScratch,
) -> RawMaskCandidateStats {
    build_sum_integral(luma, width, height, scratch);
    let radius = window / 2;
    let keep_pct = 100u64.saturating_sub(threshold_pct as u64);
    let stride = width + 1;
    let integral = &scratch.sum_integral;
    let rows = luma
        .par_chunks(width)
        .enumerate()
        .map(|(y, row)| {
            let y0 = y.saturating_sub(radius);
            let y1 = (y + radius + 1).min(height);
            let mut runs = Vec::new();
            let mut out = RawMaskCandidateStats::default();
            let mut run_start = None::<usize>;
            for (x, value) in row.iter().copied().enumerate() {
                let x0 = x.saturating_sub(radius);
                let x1 = (x + radius + 1).min(width);
                let window_sum = rect_sum_u32(integral, stride, x0, x1, y0, y1);
                let count = ((x1 - x0) * (y1 - y0)) as u64;
                let active = u64::from(value) * count * 100 <= u64::from(window_sum) * keep_pct;
                record_run_pixel(&mut out, &mut run_start, x, y, active, &mut runs);
            }
            flush_run(&mut run_start, y, width, &mut runs);
            (out, runs)
        })
        .collect::<Vec<_>>();

    scratch.runs.clear();
    let mut out = RawMaskCandidateStats::default();
    for (row_stats, row_runs) in rows {
        out = merge_stats(out, row_stats);
        scratch.runs.extend(row_runs);
    }
    finish_stats(out)
}

fn bradley_rolling_runs(
    luma: &[u8],
    width: usize,
    height: usize,
    window: usize,
    threshold_pct: u32,
    scratch: &mut RawMaskCandidateScratch,
) -> RawMaskCandidateStats {
    let mut runs = core::mem::take(&mut scratch.runs);
    runs.clear();
    let radius = window / 2;
    let keep_pct = 100u64.saturating_sub(threshold_pct as u64);
    let vertical = prepare_vertical(width, height, window, scratch);
    let mut y0_prev = 0usize;
    let mut y1_prev = 0usize;
    let mut out = RawMaskCandidateStats::default();
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(height);
        update_vertical(luma, width, y0, y1, &mut y0_prev, &mut y1_prev, vertical);
        let row = y * width;
        let mut window_sum = 0u32;
        let mut x0_prev = 0usize;
        let mut x1_prev = 0usize;
        let mut run_start = None::<usize>;
        for x in 0..width {
            let x0 = x.saturating_sub(radius);
            let x1 = (x + radius + 1).min(width);
            while x1_prev < x1 {
                window_sum += u32::from(vertical[x1_prev]);
                x1_prev += 1;
            }
            while x0_prev < x0 {
                window_sum -= u32::from(vertical[x0_prev]);
                x0_prev += 1;
            }
            let count = ((x1 - x0) * (y1 - y0)) as u64;
            let active = (luma[row + x] as u64) * count * 100 <= (window_sum as u64) * keep_pct;
            record_run_pixel(&mut out, &mut run_start, x, y, active, &mut runs);
        }
        flush_run(&mut run_start, y, width, &mut runs);
    }
    scratch.runs = runs;
    finish_stats(out)
}

fn bradley_rolling_runs_fast(
    luma: &[u8],
    width: usize,
    height: usize,
    window: usize,
    threshold_pct: u32,
    scratch: &mut RawMaskCandidateScratch,
) -> RawMaskCandidateStats {
    let mut runs = core::mem::take(&mut scratch.runs);
    runs.clear();
    let out = if rolling_window_fits_u16(height, window) {
        scratch.vertical_u16.resize(width, 0);
        bradley_rolling_runs_fast_u16(
            luma,
            width,
            height,
            window,
            threshold_pct,
            &mut scratch.vertical_u16[..width],
            &mut runs,
        )
    } else {
        scratch.vertical_u32.resize(width, 0);
        bradley_rolling_runs_fast_u32(
            luma,
            width,
            height,
            window,
            threshold_pct,
            &mut scratch.vertical_u32[..width],
            &mut runs,
        )
    };
    scratch.runs = runs;
    finish_stats(out)
}

fn rolling_window_fits_u16(height: usize, window: usize) -> bool {
    let radius = window / 2;
    let max_vertical_count = radius.saturating_mul(2).saturating_add(1).min(height);
    max_vertical_count <= (u16::MAX as usize / u8::MAX as usize)
}

fn bradley_rolling_runs_fast_u16(
    luma: &[u8],
    width: usize,
    height: usize,
    window: usize,
    threshold_pct: u32,
    vertical: &mut [u16],
    runs: &mut Vec<RawMaskCandidateRun>,
) -> RawMaskCandidateStats {
    vertical.fill(0);
    let radius = window / 2;
    let keep_pct = 100u64.saturating_sub(threshold_pct as u64);
    let mut y0_prev = 0usize;
    let mut y1_prev = 0usize;
    let mut out = RawMaskCandidateStats::default();
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(height);
        while y1_prev < y1 && y0_prev < y0 {
            let add_row = y1_prev * width;
            let sub_row = y0_prev * width;
            add_sub_luma_row_u16(
                &luma[add_row..add_row + width],
                &luma[sub_row..sub_row + width],
                vertical,
            );
            y1_prev += 1;
            y0_prev += 1;
        }
        while y1_prev < y1 {
            let row = y1_prev * width;
            add_luma_row_u16(&luma[row..row + width], vertical);
            y1_prev += 1;
        }
        while y0_prev < y0 {
            let row = y0_prev * width;
            subtract_luma_row_u16(&luma[row..row + width], vertical);
            y0_prev += 1;
        }

        let row = &luma[y * width..y * width + width];
        emit_bradley_row_runs(row, vertical, y, y1 - y0, radius, keep_pct, runs, &mut out);
    }
    out
}

fn bradley_rolling_runs_fast_u32(
    luma: &[u8],
    width: usize,
    height: usize,
    window: usize,
    threshold_pct: u32,
    vertical: &mut [u32],
    runs: &mut Vec<RawMaskCandidateRun>,
) -> RawMaskCandidateStats {
    vertical.fill(0);
    let radius = window / 2;
    let keep_pct = 100u64.saturating_sub(threshold_pct as u64);
    let mut y0_prev = 0usize;
    let mut y1_prev = 0usize;
    let mut out = RawMaskCandidateStats::default();
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(height);
        while y1_prev < y1 && y0_prev < y0 {
            let add_row = y1_prev * width;
            let sub_row = y0_prev * width;
            add_sub_luma_row_u32(
                &luma[add_row..add_row + width],
                &luma[sub_row..sub_row + width],
                vertical,
            );
            y1_prev += 1;
            y0_prev += 1;
        }
        while y1_prev < y1 {
            let row = y1_prev * width;
            add_luma_row_u32(&luma[row..row + width], vertical);
            y1_prev += 1;
        }
        while y0_prev < y0 {
            let row = y0_prev * width;
            subtract_luma_row_u32(&luma[row..row + width], vertical);
            y0_prev += 1;
        }

        let row = &luma[y * width..y * width + width];
        emit_bradley_row_runs(row, vertical, y, y1 - y0, radius, keep_pct, runs, &mut out);
    }
    out
}

fn emit_bradley_row_runs<T>(
    row: &[u8],
    vertical: &[T],
    y: usize,
    vertical_count: usize,
    radius: usize,
    keep_pct: u64,
    runs: &mut Vec<RawMaskCandidateRun>,
    out: &mut RawMaskCandidateStats,
) where
    T: Copy + Into<u64>,
{
    let width = row.len();
    let mut x0_prev = 0usize;
    let mut x1_prev = 0usize;
    let mut window_sum = 0u64;
    let mut run_start = None::<usize>;
    for (x, value) in row.iter().copied().enumerate() {
        let x0 = x.saturating_sub(radius);
        let x1 = (x + radius + 1).min(width);
        while x1_prev < x1 {
            window_sum += vertical[x1_prev].into();
            x1_prev += 1;
        }
        while x0_prev < x0 {
            window_sum -= vertical[x0_prev].into();
            x0_prev += 1;
        }
        let count = ((x1 - x0) * vertical_count) as u64;
        let active = u64::from(value) * count * 100 <= window_sum * keep_pct;
        if active {
            out.active_pixels += 1;
            if run_start.is_none() {
                out.row_runs += 1;
                run_start = Some(x);
            }
        } else {
            flush_run(&mut run_start, y, x, runs);
        }
    }
    flush_run(&mut run_start, y, width, runs);
}

fn emit_bradley_row_mask<T>(
    row: &[u8],
    dst: &mut [u8],
    vertical: &[T],
    y: usize,
    vertical_count: usize,
    radius: usize,
    keep_pct: u64,
    out: &mut RawMaskCandidateStats,
) where
    T: Copy + Into<u64>,
{
    let width = row.len();
    let mut x0_prev = 0usize;
    let mut x1_prev = 0usize;
    let mut window_sum = 0u64;
    let mut in_run = false;
    for (x, value) in row.iter().copied().enumerate() {
        let x0 = x.saturating_sub(radius);
        let x1 = (x + radius + 1).min(width);
        while x1_prev < x1 {
            window_sum += vertical[x1_prev].into();
            x1_prev += 1;
        }
        while x0_prev < x0 {
            window_sum -= vertical[x0_prev].into();
            x0_prev += 1;
        }
        let count = ((x1 - x0) * vertical_count) as u64;
        let active = u64::from(value) * count * 100 <= window_sum * keep_pct;
        dst[x] = if active { 255 } else { 0 };
        record_pixel(out, x, y, active, &mut in_run);
    }
}

fn prepare_vertical(
    width: usize,
    height: usize,
    window: usize,
    scratch: &mut RawMaskCandidateScratch,
) -> &mut [u16] {
    let max_sum = 255usize.saturating_mul(window.min(height));
    if max_sum <= u16::MAX as usize {
        scratch.vertical_u16.resize(width, 0);
        scratch.vertical_u16.fill(0);
        &mut scratch.vertical_u16
    } else {
        scratch.vertical_u32.resize(width, 0);
        scratch.vertical_u32.fill(0);
        scratch.vertical_u16.resize(width, 0);
        scratch.vertical_u16.fill(0);
        &mut scratch.vertical_u16
    }
}

fn update_vertical(
    luma: &[u8],
    width: usize,
    y0: usize,
    y1: usize,
    y0_prev: &mut usize,
    y1_prev: &mut usize,
    vertical: &mut [u16],
) {
    while *y1_prev < y1 {
        let row = *y1_prev * width;
        for x in 0..width {
            vertical[x] = vertical[x].saturating_add(luma[row + x] as u16);
        }
        *y1_prev += 1;
    }
    while *y0_prev < y0 {
        let row = *y0_prev * width;
        for x in 0..width {
            vertical[x] = vertical[x].saturating_sub(luma[row + x] as u16);
        }
        *y0_prev += 1;
    }
}

fn add_luma_row_u16(row: &[u8], vertical: &mut [u16]) {
    for (sum, value) in vertical.iter_mut().zip(row.iter().copied()) {
        *sum += u16::from(value);
    }
}

fn subtract_luma_row_u16(row: &[u8], vertical: &mut [u16]) {
    for (sum, value) in vertical.iter_mut().zip(row.iter().copied()) {
        *sum -= u16::from(value);
    }
}

fn add_sub_luma_row_u16(add: &[u8], sub: &[u8], vertical: &mut [u16]) {
    for ((sum, add), sub) in vertical
        .iter_mut()
        .zip(add.iter().copied())
        .zip(sub.iter().copied())
    {
        *sum += u16::from(add);
        *sum -= u16::from(sub);
    }
}

fn add_luma_row_u32(row: &[u8], vertical: &mut [u32]) {
    for (sum, value) in vertical.iter_mut().zip(row.iter().copied()) {
        *sum += u32::from(value);
    }
}

fn subtract_luma_row_u32(row: &[u8], vertical: &mut [u32]) {
    for (sum, value) in vertical.iter_mut().zip(row.iter().copied()) {
        *sum -= u32::from(value);
    }
}

fn add_sub_luma_row_u32(add: &[u8], sub: &[u8], vertical: &mut [u32]) {
    for ((sum, add), sub) in vertical
        .iter_mut()
        .zip(add.iter().copied())
        .zip(sub.iter().copied())
    {
        *sum += u32::from(add);
        *sum -= u32::from(sub);
    }
}

fn sparse_threshold_mask(
    luma: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    let mut out = RawMaskCandidateStats::default();
    for y in 0..height {
        let row_start = y * width;
        let row = &luma[row_start..row_start + width];
        let dst = &mut mask[row_start..row_start + width];
        let mut in_run = false;
        for x in 0..width {
            let active = row[x] <= threshold;
            dst[x] = if active { 255 } else { 0 };
            record_pixel(&mut out, x, y, active, &mut in_run);
        }
    }
    finish_stats(out)
}

#[cfg(feature = "simd")]
fn sparse_threshold_mask_chunked(
    luma: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    let mut out = RawMaskCandidateStats::default();
    for y in 0..height {
        let row_start = y * width;
        let row = &luma[row_start..row_start + width];
        let dst = &mut mask[row_start..row_start + width];
        let mut in_run = false;
        let chunks = row.chunks_exact(16);
        let remainder = chunks.remainder();
        let mut x = 0usize;
        for chunk in chunks {
            let mut any = false;
            for i in 0..16 {
                let active = chunk[i] <= threshold;
                dst[x + i] = if active { 255 } else { 0 };
                any |= active;
            }
            if any {
                for i in 0..16 {
                    record_pixel(&mut out, x + i, y, dst[x + i] != 0, &mut in_run);
                }
            } else {
                in_run = false;
            }
            x += 16;
        }
        for (i, value) in remainder.iter().enumerate() {
            let active = *value <= threshold;
            dst[x + i] = if active { 255 } else { 0 };
            record_pixel(&mut out, x + i, y, active, &mut in_run);
        }
    }
    finish_stats(out)
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(unsafe_code)]
fn sparse_threshold_mask_neon(
    luma: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    unsafe { sparse_threshold_mask_neon_inner(luma, width, height, threshold, mask) }
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(unsafe_code)]
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
#[cfg_attr(target_arch = "arm", allow(unsafe_op_in_unsafe_fn))]
unsafe fn sparse_threshold_mask_neon_inner(
    luma: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    #[cfg(target_arch = "aarch64")]
    use core::arch::aarch64::*;
    #[cfg(target_arch = "arm")]
    use eidos_frame::armv7::neon::*;

    let threshold_v = vdupq_n_u8(threshold);
    let mut out = RawMaskCandidateStats::default();
    for y in 0..height {
        let row_start = y * width;
        let row = &luma[row_start..row_start + width];
        let dst = &mut mask[row_start..row_start + width];
        let mut x = 0usize;
        let mut prev_active = vdupq_n_u8(0);
        let mut prev_last_active = false;
        while x + 16 <= width {
            let values = unsafe { vld1q_u8(row.as_ptr().add(x)) };
            let active = vcleq_u8(values, threshold_v);
            unsafe { vst1q_u8(dst.as_mut_ptr().add(x), active) };
            out.active_pixels += (vaddlvq_u8(active) as u64) / 255;

            let lane_prev = vextq_u8::<15>(prev_active, active);
            let run_starts = vandq_u8(active, vmvnq_u8(lane_prev));
            out.row_runs += (vaddlvq_u8(run_starts) as u64) / 255;

            prev_active = active;
            prev_last_active = vgetq_lane_u8::<15>(active) != 0;
            x += 16;
        }
        let mut in_run = prev_last_active;
        while x < width {
            let active = row[x] <= threshold;
            dst[x] = if active { 255 } else { 0 };
            record_pixel(&mut out, x, y, active, &mut in_run);
            x += 1;
        }
    }
    finish_stats(out)
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(unsafe_code)]
fn sparse_threshold_runs_neon(
    luma: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    scratch: &mut RawMaskCandidateScratch,
) -> RawMaskCandidateStats {
    unsafe { sparse_threshold_runs_neon_inner(luma, width, height, threshold, scratch) }
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(unsafe_code)]
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
#[cfg_attr(target_arch = "arm", allow(unsafe_op_in_unsafe_fn))]
unsafe fn sparse_threshold_runs_neon_inner(
    luma: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    scratch: &mut RawMaskCandidateScratch,
) -> RawMaskCandidateStats {
    #[cfg(target_arch = "aarch64")]
    use core::arch::aarch64::*;
    #[cfg(target_arch = "arm")]
    use eidos_frame::armv7::neon::*;

    scratch.runs.clear();
    let threshold_v = vdupq_n_u8(threshold);
    let mut out = RawMaskCandidateStats::default();
    let mut lanes = [0u8; 16];
    for y in 0..height {
        let row_start = y * width;
        let row = &luma[row_start..row_start + width];
        let mut x = 0usize;
        let mut run_start = None::<usize>;
        while x + 16 <= width {
            let values = unsafe { vld1q_u8(row.as_ptr().add(x)) };
            let active = vcleq_u8(values, threshold_v);
            out.active_pixels += (vaddlvq_u8(active) as u64) / 255;
            unsafe { vst1q_u8(lanes.as_mut_ptr(), active) };
            let mut bits = 0u32;
            for (idx, value) in lanes.iter().enumerate() {
                bits |= u32::from(*value != 0) << idx;
            }
            out.row_runs += count_run_starts(bits, run_start.is_some());
            append_runs_from_bits(bits, 16, x, y, &mut run_start, &mut scratch.runs);
            x += 16;
        }
        while x < width {
            let active = row[x] <= threshold;
            record_run_pixel(&mut out, &mut run_start, x, y, active, &mut scratch.runs);
            x += 1;
        }
        flush_run(&mut run_start, y, width, &mut scratch.runs);
    }
    finish_stats(out)
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
#[allow(unsafe_code)]
fn sparse_threshold_mask_x86(
    luma: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    if eidos_core::x86_feature_detected!("sse2") {
        unsafe { sparse_threshold_mask_sse2(luma, width, height, threshold, mask) }
    } else {
        sparse_threshold_mask(luma, width, height, threshold, mask)
    }
}

#[cfg(all(feature = "x86", target_arch = "x86"))]
use core::arch::x86::{
    __m128i, _mm_and_si128, _mm_cmpeq_epi8, _mm_loadu_si128, _mm_max_epu8, _mm_min_epu8,
    _mm_movemask_epi8, _mm_set1_epi8, _mm_storeu_si128, _mm_subs_epu8,
};
#[cfg(all(feature = "x86", target_arch = "x86_64"))]
use core::arch::x86_64::{
    __m128i, _mm_and_si128, _mm_cmpeq_epi8, _mm_loadu_si128, _mm_max_epu8, _mm_min_epu8,
    _mm_movemask_epi8, _mm_set1_epi8, _mm_storeu_si128, _mm_subs_epu8,
};

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
#[allow(unsafe_code)]
#[target_feature(enable = "sse2")]
unsafe fn sparse_threshold_mask_sse2(
    luma: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    let threshold_v = _mm_set1_epi8(threshold as i8);
    let mut out = RawMaskCandidateStats::default();
    for y in 0..height {
        let row_start = y * width;
        let row = &luma[row_start..row_start + width];
        let dst = &mut mask[row_start..row_start + width];
        let mut x = 0usize;
        let mut prev_last = 0u32;
        while x + 16 <= width {
            let values = unsafe { _mm_loadu_si128(row.as_ptr().add(x) as *const __m128i) };
            let maxed = _mm_max_epu8(values, threshold_v);
            let active = _mm_cmpeq_epi8(maxed, threshold_v);
            unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, active) };
            let bits = (_mm_movemask_epi8(active) as u32) & 0xffff;
            out.active_pixels += bits.count_ones() as u64;
            let prev_bits = ((bits << 1) & 0xffff) | prev_last;
            out.row_runs += (bits & !prev_bits).count_ones() as u64;
            prev_last = (bits >> 15) & 1;
            x += 16;
        }
        let mut in_run = prev_last != 0;
        while x < width {
            let active = row[x] <= threshold;
            dst[x] = if active { 255 } else { 0 };
            record_pixel(&mut out, x, y, active, &mut in_run);
            x += 1;
        }
    }
    finish_stats(out)
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
#[allow(unsafe_code)]
fn sparse_threshold_runs_x86(
    luma: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    scratch: &mut RawMaskCandidateScratch,
) -> RawMaskCandidateStats {
    if eidos_core::x86_feature_detected!("sse2") {
        unsafe { sparse_threshold_runs_sse2(luma, width, height, threshold, scratch) }
    } else {
        sparse_threshold_runs(luma, width, height, threshold, scratch)
    }
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
#[allow(unsafe_code)]
#[target_feature(enable = "sse2")]
unsafe fn sparse_threshold_runs_sse2(
    luma: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    scratch: &mut RawMaskCandidateScratch,
) -> RawMaskCandidateStats {
    scratch.runs.clear();
    let threshold_v = _mm_set1_epi8(threshold as i8);
    let mut out = RawMaskCandidateStats::default();
    for y in 0..height {
        let row_start = y * width;
        let row = &luma[row_start..row_start + width];
        let mut x = 0usize;
        let mut run_start = None::<usize>;
        while x + 16 <= width {
            let values = unsafe { _mm_loadu_si128(row.as_ptr().add(x) as *const __m128i) };
            let maxed = _mm_max_epu8(values, threshold_v);
            let active = _mm_cmpeq_epi8(maxed, threshold_v);
            let bits = (_mm_movemask_epi8(active) as u32) & 0xffff;
            out.active_pixels += bits.count_ones() as u64;
            out.row_runs += count_run_starts(bits, run_start.is_some());
            append_runs_from_bits(bits, 16, x, y, &mut run_start, &mut scratch.runs);
            x += 16;
        }
        while x < width {
            let active = row[x] <= threshold;
            record_run_pixel(&mut out, &mut run_start, x, y, active, &mut scratch.runs);
            x += 1;
        }
        flush_run(&mut run_start, y, width, &mut scratch.runs);
    }
    finish_stats(out)
}

#[cfg(any(
    all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ),
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
))]
fn count_run_starts(bits: u32, has_open_run: bool) -> u64 {
    count_run_starts_lanes(bits, 16, has_open_run)
}

fn count_run_starts_lanes(bits: u32, lanes: usize, has_open_run: bool) -> u64 {
    let lane_mask = bit_mask(lanes);
    let bits = bits & lane_mask;
    let prev = ((bits << 1) & lane_mask) | u32::from(has_open_run);
    (bits & !prev).count_ones() as u64
}

fn append_runs_from_bits(
    bits: u32,
    lanes: usize,
    base_x: usize,
    y: usize,
    run_start: &mut Option<usize>,
    runs: &mut Vec<RawMaskCandidateRun>,
) {
    let lane_mask = bit_mask(lanes);
    let bits = bits & lane_mask;
    if bits == 0 {
        flush_run(run_start, y, base_x, runs);
        return;
    }

    let mut lane = 0usize;
    if run_start.is_some() {
        if (bits & 1) == 0 {
            flush_run(run_start, y, base_x, runs);
        } else {
            let inactive = !bits & lane_mask;
            if inactive == 0 {
                return;
            }
            let end = inactive.trailing_zeros() as usize;
            flush_run(run_start, y, base_x + end, runs);
            lane = end + 1;
        }
    }

    let mut remaining = bits & (!0u32 << lane);
    while remaining != 0 {
        let start = remaining.trailing_zeros() as usize;
        if start >= lanes {
            break;
        }
        let max_len = lanes - start;
        let inactive = !(bits >> start) & bit_mask(max_len);
        let run_len = if inactive == 0 {
            max_len
        } else {
            inactive.trailing_zeros() as usize
        };
        let end = start + run_len;
        *run_start = Some(base_x + start);
        if end == lanes {
            return;
        }
        flush_run(run_start, y, base_x + end, runs);
        remaining &= !bit_mask(end);
    }
}

fn bit_mask(bits: usize) -> u32 {
    if bits >= u32::BITS as usize {
        u32::MAX
    } else {
        (1u32 << bits) - 1
    }
}

#[cfg(feature = "rayon")]
fn sparse_threshold_mask_rayon(
    luma: &[u8],
    width: usize,
    _height: usize,
    threshold: u8,
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    let mut out = mask
        .par_chunks_mut(width)
        .zip(luma.par_chunks(width))
        .enumerate()
        .map(|(y, (dst, row))| {
            let mut out = RawMaskCandidateStats::default();
            let mut in_run = false;
            for x in 0..row.len() {
                let active = row[x] <= threshold;
                dst[x] = if active { 255 } else { 0 };
                record_pixel(&mut out, x, y, active, &mut in_run);
            }
            out
        })
        .reduce(RawMaskCandidateStats::default, merge_stats);
    out.checksum = stats_checksum(out.active_pixels, out.row_runs);
    out
}

fn sparse_threshold_runs(
    luma: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    scratch: &mut RawMaskCandidateScratch,
) -> RawMaskCandidateStats {
    scratch.runs.clear();
    let mut out = RawMaskCandidateStats::default();
    for y in 0..height {
        let row_start = y * width;
        let row = &luma[row_start..row_start + width];
        let mut run_start = None::<usize>;
        for (x, value) in row.iter().enumerate() {
            record_run_pixel(
                &mut out,
                &mut run_start,
                x,
                y,
                *value <= threshold,
                &mut scratch.runs,
            );
        }
        flush_run(&mut run_start, y, width, &mut scratch.runs);
    }
    finish_stats(out)
}

#[cfg(feature = "rayon")]
fn sparse_threshold_runs_rayon(
    luma: &[u8],
    width: usize,
    _height: usize,
    threshold: u8,
    scratch: &mut RawMaskCandidateScratch,
) -> RawMaskCandidateStats {
    let rows = luma
        .par_chunks(width)
        .enumerate()
        .map(|(y, row)| {
            let mut runs = Vec::new();
            let mut out = RawMaskCandidateStats::default();
            let mut run_start = None::<usize>;
            for (x, value) in row.iter().copied().enumerate() {
                record_run_pixel(
                    &mut out,
                    &mut run_start,
                    x,
                    y,
                    value <= threshold,
                    &mut runs,
                );
            }
            flush_run(&mut run_start, y, width, &mut runs);
            (out, runs)
        })
        .collect::<Vec<_>>();

    scratch.runs.clear();
    let mut out = RawMaskCandidateStats::default();
    for (row_stats, row_runs) in rows {
        out = merge_stats(out, row_stats);
        scratch.runs.extend(row_runs);
    }
    finish_stats(out)
}

fn sparse_threshold_chunk_runs(
    luma: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    chunk_width: usize,
    scratch: &mut RawMaskCandidateScratch,
) -> RawMaskCandidateStats {
    scratch.runs.clear();
    let chunk_width = chunk_width.max(1);
    let mut out = RawMaskCandidateStats::default();
    for y in 0..height {
        let row_start = y * width;
        let row = &luma[row_start..row_start + width];
        let mut run_start = None::<usize>;
        let mut x = 0usize;
        while x < width {
            let end = (x + chunk_width).min(width);
            let lanes = end - x;
            if lanes <= u32::BITS as usize {
                let bits = threshold_bits_u32(&row[x..end], threshold);
                out.active_pixels += bits.count_ones() as u64;
                out.row_runs += count_run_starts_lanes(bits, lanes, run_start.is_some());
                append_runs_from_bits(bits, lanes, x, y, &mut run_start, &mut scratch.runs);
                x = end;
                continue;
            }
            match classify_threshold_chunk(&row[x..end], threshold) {
                ThresholdChunkState::Empty => {
                    flush_run(&mut run_start, y, x, &mut scratch.runs);
                    x = end;
                }
                ThresholdChunkState::Full => {
                    if run_start.is_none() {
                        out.row_runs += 1;
                        run_start = Some(x);
                    }
                    out.active_pixels += (end - x) as u64;
                    x = end;
                }
                ThresholdChunkState::Mixed => {
                    while x < end {
                        record_run_pixel(
                            &mut out,
                            &mut run_start,
                            x,
                            y,
                            row[x] <= threshold,
                            &mut scratch.runs,
                        );
                        x += 1;
                    }
                }
            }
        }
        flush_run(&mut run_start, y, width, &mut scratch.runs);
    }
    finish_stats(out)
}

fn threshold_bits_u32(bytes: &[u8], threshold: u8) -> u32 {
    debug_assert!(bytes.len() <= u32::BITS as usize);
    let mut bits = 0u32;
    for (idx, value) in bytes.iter().enumerate() {
        bits |= u32::from(*value <= threshold) << idx;
    }
    bits
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ThresholdChunkState {
    Empty,
    Full,
    Mixed,
}

fn classify_threshold_chunk(bytes: &[u8], threshold: u8) -> ThresholdChunkState {
    let mut has_active = false;
    let mut has_inactive = false;
    for value in bytes {
        if *value <= threshold {
            has_active = true;
        } else {
            has_inactive = true;
        }
        if has_active && has_inactive {
            return ThresholdChunkState::Mixed;
        }
    }
    if has_active {
        ThresholdChunkState::Full
    } else {
        ThresholdChunkState::Empty
    }
}

fn sparse_local_contrast_mask(
    luma: &[u8],
    width: usize,
    height: usize,
    contrast: u8,
    radius: usize,
    scratch: &mut RawMaskCandidateScratch,
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    prepare_local_contrast_rows(luma, width, height, radius, scratch);
    let mut out = RawMaskCandidateStats::default();
    for y in 0..height {
        let row_start = y * width;
        let mut in_run = false;
        for x in 0..width {
            let active = local_contrast_active_from_rows(
                &scratch.row_min,
                &scratch.row_max,
                width,
                height,
                x,
                y,
                radius,
                contrast,
            );
            mask[row_start + x] = if active { 255 } else { 0 };
            record_pixel(&mut out, x, y, active, &mut in_run);
        }
    }
    finish_stats(out)
}

fn sparse_local_contrast_chunk_runs(
    luma: &[u8],
    width: usize,
    height: usize,
    contrast: u8,
    radius: usize,
    chunk_width: usize,
    scratch: &mut RawMaskCandidateScratch,
) -> RawMaskCandidateStats {
    prepare_local_contrast_rows(luma, width, height, radius, scratch);
    scratch.runs.clear();
    let chunk_width = chunk_width.max(1);
    let mut out = RawMaskCandidateStats::default();
    for y in 0..height {
        let mut run_start = None::<usize>;
        let mut x = 0usize;
        while x < width {
            let end = (x + chunk_width).min(width);
            if !local_contrast_chunk_may_be_active(
                &scratch.row_min,
                &scratch.row_max,
                width,
                height,
                y,
                x,
                end,
                radius,
                contrast,
            ) {
                flush_run(&mut run_start, y, x, &mut scratch.runs);
                x = end;
                continue;
            }
            while x < end {
                let active = local_contrast_active_from_rows(
                    &scratch.row_min,
                    &scratch.row_max,
                    width,
                    height,
                    x,
                    y,
                    radius,
                    contrast,
                );
                record_run_pixel(&mut out, &mut run_start, x, y, active, &mut scratch.runs);
                x += 1;
            }
        }
        flush_run(&mut run_start, y, width, &mut scratch.runs);
    }
    finish_stats(out)
}

#[cfg(feature = "rayon")]
fn sparse_local_contrast_mask_rayon(
    luma: &[u8],
    width: usize,
    height: usize,
    contrast: u8,
    radius: usize,
    scratch: &mut RawMaskCandidateScratch,
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    prepare_local_contrast_rows_rayon(luma, width, height, radius, scratch);
    let row_min = &scratch.row_min;
    let row_max = &scratch.row_max;
    let out = mask
        .par_chunks_mut(width)
        .enumerate()
        .map(|(y, dst)| {
            let mut out = RawMaskCandidateStats::default();
            let mut in_run = false;
            for x in 0..width {
                let active = local_contrast_active_from_rows(
                    row_min, row_max, width, height, x, y, radius, contrast,
                );
                dst[x] = if active { 255 } else { 0 };
                record_pixel(&mut out, x, y, active, &mut in_run);
            }
            out
        })
        .reduce(RawMaskCandidateStats::default, merge_stats);
    finish_stats(out)
}

#[cfg(feature = "rayon")]
fn sparse_local_contrast_chunk_runs_rayon(
    luma: &[u8],
    width: usize,
    height: usize,
    contrast: u8,
    radius: usize,
    chunk_width: usize,
    scratch: &mut RawMaskCandidateScratch,
) -> RawMaskCandidateStats {
    prepare_local_contrast_rows_rayon(luma, width, height, radius, scratch);
    let row_min = &scratch.row_min;
    let row_max = &scratch.row_max;
    let chunk_width = chunk_width.max(1);
    let rows = (0..height)
        .into_par_iter()
        .map(|y| {
            let mut out = RawMaskCandidateStats::default();
            let mut runs = Vec::new();
            let mut run_start = None::<usize>;
            let mut x = 0usize;
            while x < width {
                let end = (x + chunk_width).min(width);
                if !local_contrast_chunk_may_be_active(
                    row_min, row_max, width, height, y, x, end, radius, contrast,
                ) {
                    flush_run(&mut run_start, y, x, &mut runs);
                    x = end;
                    continue;
                }
                while x < end {
                    let active = local_contrast_active_from_rows(
                        row_min, row_max, width, height, x, y, radius, contrast,
                    );
                    record_run_pixel(&mut out, &mut run_start, x, y, active, &mut runs);
                    x += 1;
                }
            }
            flush_run(&mut run_start, y, width, &mut runs);
            (out, runs)
        })
        .collect::<Vec<_>>();

    scratch.runs.clear();
    let mut out = RawMaskCandidateStats::default();
    for (row_stats, row_runs) in rows {
        out = merge_stats(out, row_stats);
        scratch.runs.extend(row_runs);
    }
    finish_stats(out)
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(unsafe_code)]
fn sparse_local_contrast_mask_neon(
    luma: &[u8],
    width: usize,
    height: usize,
    contrast: u8,
    radius: usize,
    scratch: &mut RawMaskCandidateScratch,
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    prepare_local_contrast_rows(luma, width, height, radius, scratch);
    unsafe {
        sparse_local_contrast_mask_neon_inner(
            &scratch.row_min,
            &scratch.row_max,
            width,
            height,
            contrast,
            radius,
            mask,
        )
    }
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(unsafe_code)]
fn sparse_local_contrast_runs_neon(
    luma: &[u8],
    width: usize,
    height: usize,
    contrast: u8,
    radius: usize,
    scratch: &mut RawMaskCandidateScratch,
) -> RawMaskCandidateStats {
    prepare_local_contrast_rows(luma, width, height, radius, scratch);
    scratch.runs.clear();
    unsafe {
        sparse_local_contrast_runs_neon_inner(
            &scratch.row_min,
            &scratch.row_max,
            width,
            height,
            contrast,
            radius,
            &mut scratch.runs,
        )
    }
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(unsafe_code)]
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
#[cfg_attr(target_arch = "arm", allow(unsafe_op_in_unsafe_fn))]
unsafe fn sparse_local_contrast_mask_neon_inner(
    row_min: &[u8],
    row_max: &[u8],
    width: usize,
    height: usize,
    contrast: u8,
    radius: usize,
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    #[cfg(target_arch = "aarch64")]
    use core::arch::aarch64::*;
    #[cfg(target_arch = "arm")]
    use eidos_frame::armv7::neon::*;

    let contrast_v = vdupq_n_u8(contrast);
    let mut out = RawMaskCandidateStats::default();
    let mut lanes = [0u8; 16];
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(height);
        let row = y * width;
        let dst = &mut mask[row..row + width];
        let mut x = 0usize;
        let mut prev_last = 0u32;
        while x + 16 <= width {
            let mut min_v = vdupq_n_u8(u8::MAX);
            let mut max_v = vdupq_n_u8(u8::MIN);
            for yy in y0..y1 {
                let idx = yy * width + x;
                let mins = unsafe { vld1q_u8(row_min.as_ptr().add(idx)) };
                let maxes = unsafe { vld1q_u8(row_max.as_ptr().add(idx)) };
                min_v = vminq_u8(min_v, mins);
                max_v = vmaxq_u8(max_v, maxes);
            }
            let active = vcgeq_u8(vqsubq_u8(max_v, min_v), contrast_v);
            unsafe { vst1q_u8(dst.as_mut_ptr().add(x), active) };
            unsafe { vst1q_u8(lanes.as_mut_ptr(), active) };
            let bits = bits_from_lanes(&lanes);
            out.active_pixels += bits.count_ones() as u64;
            let prev_bits = ((bits << 1) & 0xffff) | prev_last;
            out.row_runs += (bits & !prev_bits).count_ones() as u64;
            prev_last = (bits >> 15) & 1;
            x += 16;
        }
        let mut in_run = prev_last != 0;
        while x < width {
            let active = local_contrast_active_from_rows(
                row_min, row_max, width, height, x, y, radius, contrast,
            );
            dst[x] = if active { 255 } else { 0 };
            record_pixel(&mut out, x, y, active, &mut in_run);
            x += 1;
        }
    }
    finish_stats(out)
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(unsafe_code)]
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
#[cfg_attr(target_arch = "arm", allow(unsafe_op_in_unsafe_fn))]
unsafe fn sparse_local_contrast_runs_neon_inner(
    row_min: &[u8],
    row_max: &[u8],
    width: usize,
    height: usize,
    contrast: u8,
    radius: usize,
    runs: &mut Vec<RawMaskCandidateRun>,
) -> RawMaskCandidateStats {
    #[cfg(target_arch = "aarch64")]
    use core::arch::aarch64::*;
    #[cfg(target_arch = "arm")]
    use eidos_frame::armv7::neon::*;

    let contrast_v = vdupq_n_u8(contrast);
    let mut out = RawMaskCandidateStats::default();
    let mut lanes = [0u8; 16];
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(height);
        let mut x = 0usize;
        let mut run_start = None::<usize>;
        while x + 16 <= width {
            let mut min_v = vdupq_n_u8(u8::MAX);
            let mut max_v = vdupq_n_u8(u8::MIN);
            for yy in y0..y1 {
                let idx = yy * width + x;
                let mins = unsafe { vld1q_u8(row_min.as_ptr().add(idx)) };
                let maxes = unsafe { vld1q_u8(row_max.as_ptr().add(idx)) };
                min_v = vminq_u8(min_v, mins);
                max_v = vmaxq_u8(max_v, maxes);
            }
            let active = vcgeq_u8(vqsubq_u8(max_v, min_v), contrast_v);
            unsafe { vst1q_u8(lanes.as_mut_ptr(), active) };
            let bits = bits_from_lanes(&lanes);
            out.active_pixels += bits.count_ones() as u64;
            out.row_runs += count_run_starts(bits, run_start.is_some());
            append_runs_from_bits(bits, 16, x, y, &mut run_start, runs);
            x += 16;
        }
        while x < width {
            let active = local_contrast_active_from_rows(
                row_min, row_max, width, height, x, y, radius, contrast,
            );
            record_run_pixel(&mut out, &mut run_start, x, y, active, runs);
            x += 1;
        }
        flush_run(&mut run_start, y, width, runs);
    }
    finish_stats(out)
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
#[allow(unsafe_code)]
fn sparse_local_contrast_mask_x86(
    luma: &[u8],
    width: usize,
    height: usize,
    contrast: u8,
    radius: usize,
    scratch: &mut RawMaskCandidateScratch,
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    if !eidos_core::x86_feature_detected!("sse2") {
        return sparse_local_contrast_mask(luma, width, height, contrast, radius, scratch, mask);
    }
    prepare_local_contrast_rows(luma, width, height, radius, scratch);
    unsafe {
        sparse_local_contrast_mask_sse2(
            &scratch.row_min,
            &scratch.row_max,
            width,
            height,
            contrast,
            radius,
            mask,
        )
    }
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
#[allow(unsafe_code)]
fn sparse_local_contrast_runs_x86(
    luma: &[u8],
    width: usize,
    height: usize,
    contrast: u8,
    radius: usize,
    scratch: &mut RawMaskCandidateScratch,
) -> RawMaskCandidateStats {
    if !eidos_core::x86_feature_detected!("sse2") {
        return sparse_local_contrast_chunk_runs(
            luma, width, height, contrast, radius, 32, scratch,
        );
    }
    prepare_local_contrast_rows(luma, width, height, radius, scratch);
    scratch.runs.clear();
    unsafe {
        sparse_local_contrast_runs_sse2(
            &scratch.row_min,
            &scratch.row_max,
            width,
            height,
            contrast,
            radius,
            &mut scratch.runs,
        )
    }
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
#[allow(unsafe_code)]
#[target_feature(enable = "sse2")]
unsafe fn sparse_local_contrast_mask_sse2(
    row_min: &[u8],
    row_max: &[u8],
    width: usize,
    height: usize,
    contrast: u8,
    radius: usize,
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    let contrast_v = _mm_set1_epi8(contrast as i8);
    let mut out = RawMaskCandidateStats::default();
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(height);
        let row = y * width;
        let dst = &mut mask[row..row + width];
        let mut x = 0usize;
        let mut prev_last = 0u32;
        while x + 16 <= width {
            let mut min_v = _mm_set1_epi8(-1);
            let mut max_v = _mm_set1_epi8(0);
            for yy in y0..y1 {
                let idx = yy * width + x;
                let mins = unsafe { _mm_loadu_si128(row_min.as_ptr().add(idx) as *const __m128i) };
                let maxes = unsafe { _mm_loadu_si128(row_max.as_ptr().add(idx) as *const __m128i) };
                min_v = _mm_min_epu8(min_v, mins);
                max_v = _mm_max_epu8(max_v, maxes);
            }
            let active = cmp_ge_epu8_sse2(_mm_subs_epu8(max_v, min_v), contrast_v);
            unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, active) };
            let bits = (_mm_movemask_epi8(active) as u32) & 0xffff;
            out.active_pixels += bits.count_ones() as u64;
            let prev_bits = ((bits << 1) & 0xffff) | prev_last;
            out.row_runs += (bits & !prev_bits).count_ones() as u64;
            prev_last = (bits >> 15) & 1;
            x += 16;
        }
        let mut in_run = prev_last != 0;
        while x < width {
            let active = local_contrast_active_from_rows(
                row_min, row_max, width, height, x, y, radius, contrast,
            );
            dst[x] = if active { 255 } else { 0 };
            record_pixel(&mut out, x, y, active, &mut in_run);
            x += 1;
        }
    }
    finish_stats(out)
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
#[allow(unsafe_code)]
#[target_feature(enable = "sse2")]
unsafe fn sparse_local_contrast_runs_sse2(
    row_min: &[u8],
    row_max: &[u8],
    width: usize,
    height: usize,
    contrast: u8,
    radius: usize,
    runs: &mut Vec<RawMaskCandidateRun>,
) -> RawMaskCandidateStats {
    let contrast_v = _mm_set1_epi8(contrast as i8);
    let mut out = RawMaskCandidateStats::default();
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(height);
        let mut x = 0usize;
        let mut run_start = None::<usize>;
        while x + 16 <= width {
            let mut min_v = _mm_set1_epi8(-1);
            let mut max_v = _mm_set1_epi8(0);
            for yy in y0..y1 {
                let idx = yy * width + x;
                let mins = unsafe { _mm_loadu_si128(row_min.as_ptr().add(idx) as *const __m128i) };
                let maxes = unsafe { _mm_loadu_si128(row_max.as_ptr().add(idx) as *const __m128i) };
                min_v = _mm_min_epu8(min_v, mins);
                max_v = _mm_max_epu8(max_v, maxes);
            }
            let active = cmp_ge_epu8_sse2(_mm_subs_epu8(max_v, min_v), contrast_v);
            let bits = (_mm_movemask_epi8(active) as u32) & 0xffff;
            out.active_pixels += bits.count_ones() as u64;
            out.row_runs += count_run_starts(bits, run_start.is_some());
            append_runs_from_bits(bits, 16, x, y, &mut run_start, runs);
            x += 16;
        }
        while x < width {
            let active = local_contrast_active_from_rows(
                row_min, row_max, width, height, x, y, radius, contrast,
            );
            record_run_pixel(&mut out, &mut run_start, x, y, active, runs);
            x += 1;
        }
        flush_run(&mut run_start, y, width, runs);
    }
    finish_stats(out)
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
fn bits_from_lanes(lanes: &[u8; 16]) -> u32 {
    let mut bits = 0u32;
    for (idx, value) in lanes.iter().enumerate() {
        bits |= u32::from(*value != 0) << idx;
    }
    bits
}

fn prepare_local_contrast_rows(
    luma: &[u8],
    width: usize,
    height: usize,
    radius: usize,
    scratch: &mut RawMaskCandidateScratch,
) {
    let pixels = width * height;
    scratch.row_min.resize(pixels, 0);
    scratch.row_max.resize(pixels, 0);
    if pixels == 0 {
        return;
    }
    let deque_len = width.max(1);
    scratch.deque_min.resize(deque_len, 0);
    scratch.deque_max.resize(deque_len, 0);
    for y in 0..height {
        let row = y * width;
        sliding_row_minmax(
            &luma[row..row + width],
            radius,
            &mut scratch.row_min[row..row + width],
            &mut scratch.row_max[row..row + width],
            &mut scratch.deque_min,
            &mut scratch.deque_max,
        );
    }
}

#[cfg(feature = "rayon")]
fn prepare_local_contrast_rows_rayon(
    luma: &[u8],
    width: usize,
    height: usize,
    radius: usize,
    scratch: &mut RawMaskCandidateScratch,
) {
    let pixels = width * height;
    scratch.row_min.resize(pixels, 0);
    scratch.row_max.resize(pixels, 0);
    if pixels == 0 {
        return;
    }
    let deque_len = width.max(1);
    scratch
        .row_min
        .par_chunks_mut(width)
        .zip(scratch.row_max.par_chunks_mut(width))
        .zip(luma.par_chunks(width))
        .for_each(|((row_min, row_max), row)| {
            let mut deque_min = vec![0usize; deque_len];
            let mut deque_max = vec![0usize; deque_len];
            sliding_row_minmax(
                row,
                radius,
                row_min,
                row_max,
                &mut deque_min,
                &mut deque_max,
            );
        });
}

#[allow(clippy::too_many_arguments)]
fn local_contrast_active_from_rows(
    row_min: &[u8],
    row_max: &[u8],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    radius: usize,
    contrast: u8,
) -> bool {
    let (min_v, max_v) =
        local_contrast_minmax_from_rows(row_min, row_max, width, height, x, y, radius);
    max_v.saturating_sub(min_v) >= contrast
}

fn local_contrast_minmax_from_rows(
    row_min: &[u8],
    row_max: &[u8],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    radius: usize,
) -> (u8, u8) {
    let y0 = y.saturating_sub(radius);
    let y1 = (y + radius + 1).min(height);
    let mut min_v = u8::MAX;
    let mut max_v = u8::MIN;
    for yy in y0..y1 {
        let idx = yy * width + x;
        min_v = min_v.min(row_min[idx]);
        max_v = max_v.max(row_max[idx]);
    }
    (min_v, max_v)
}

#[allow(clippy::too_many_arguments)]
fn local_contrast_chunk_may_be_active(
    row_min: &[u8],
    row_max: &[u8],
    width: usize,
    height: usize,
    y: usize,
    start: usize,
    end: usize,
    radius: usize,
    contrast: u8,
) -> bool {
    let y0 = y.saturating_sub(radius);
    let y1 = (y + radius + 1).min(height);
    let mut min_v = u8::MAX;
    let mut max_v = u8::MIN;
    for yy in y0..y1 {
        let row = yy * width;
        for x in start..end {
            min_v = min_v.min(row_min[row + x]);
            max_v = max_v.max(row_max[row + x]);
        }
    }
    max_v.saturating_sub(min_v) >= contrast
}

#[allow(dead_code)]
fn local_contrast_active(
    luma: &[u8],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    radius: usize,
    contrast: u8,
) -> bool {
    let y0 = y.saturating_sub(radius);
    let y1 = (y + radius + 1).min(height);
    let x0 = x.saturating_sub(radius);
    let x1 = (x + radius + 1).min(width);
    let mut min_v = u8::MAX;
    let mut max_v = u8::MIN;
    for yy in y0..y1 {
        let row = &luma[yy * width + x0..yy * width + x1];
        for value in row {
            min_v = min_v.min(*value);
            max_v = max_v.max(*value);
        }
    }
    max_v.saturating_sub(min_v) >= contrast
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LocalStatsMode {
    Sauvola { r: u32 },
    Niblack,
}

#[allow(clippy::too_many_arguments)]
fn local_stats_mask(
    luma: &[u8],
    width: usize,
    height: usize,
    mode: LocalStatsMode,
    window: usize,
    k_milli: i32,
    scratch: &mut RawMaskCandidateScratch,
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    scratch.vertical_u32.resize(width, 0);
    scratch.vertical_sumsq.resize(width, 0);
    let vertical_sum = &mut scratch.vertical_u32[..width];
    let vertical_sumsq = &mut scratch.vertical_sumsq[..width];
    vertical_sum.fill(0);
    vertical_sumsq.fill(0);
    let radius = window / 2;
    let k = k_milli as f32 / 1000.0;
    let mut out = RawMaskCandidateStats::default();
    let mut y0_prev = 0usize;
    let mut y1_prev = 0usize;
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(height);
        update_local_stats_vertical(
            luma,
            width,
            y0,
            y1,
            &mut y0_prev,
            &mut y1_prev,
            vertical_sum,
            vertical_sumsq,
        );
        let row_start = y * width;
        emit_local_stats_row_mask(
            &luma[row_start..row_start + width],
            vertical_sum,
            vertical_sumsq,
            y,
            y1 - y0,
            radius,
            mode,
            k,
            &mut mask[row_start..row_start + width],
            &mut out,
        );
    }
    finish_stats(out)
}

#[cfg(feature = "rayon")]
#[allow(clippy::too_many_arguments)]
fn local_stats_mask_rayon(
    luma: &[u8],
    width: usize,
    height: usize,
    mode: LocalStatsMode,
    window: usize,
    k_milli: i32,
    scratch: &mut RawMaskCandidateScratch,
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    build_integrals(luma, width, height, scratch);
    let stride = width + 1;
    let radius = window / 2;
    let k = k_milli as f32 / 1000.0;
    let sum_integral = &scratch.sum_integral;
    let sumsq_integral = &scratch.sumsq_integral;
    let out = mask
        .par_chunks_mut(width)
        .zip(luma.par_chunks(width))
        .enumerate()
        .map(|(y, (dst, row))| {
            let y0 = y.saturating_sub(radius);
            let y1 = (y + radius + 1).min(height);
            let mut vertical_sum = vec![0u32; width];
            let mut vertical_sumsq = vec![0u64; width];
            fill_local_stats_vertical_from_integrals(
                width,
                stride,
                y0,
                y1,
                sum_integral,
                sumsq_integral,
                &mut vertical_sum,
                &mut vertical_sumsq,
            );
            let mut out = RawMaskCandidateStats::default();
            emit_local_stats_row_mask(
                row,
                &vertical_sum,
                &vertical_sumsq,
                y,
                y1 - y0,
                radius,
                mode,
                k,
                dst,
                &mut out,
            );
            out
        })
        .reduce(RawMaskCandidateStats::default, merge_stats);
    finish_stats(out)
}

#[allow(clippy::too_many_arguments)]
fn local_stats_runs(
    luma: &[u8],
    width: usize,
    height: usize,
    mode: LocalStatsMode,
    window: usize,
    k_milli: i32,
    scratch: &mut RawMaskCandidateScratch,
) -> RawMaskCandidateStats {
    scratch.vertical_u32.resize(width, 0);
    scratch.vertical_sumsq.resize(width, 0);
    let vertical_sum = &mut scratch.vertical_u32[..width];
    let vertical_sumsq = &mut scratch.vertical_sumsq[..width];
    vertical_sum.fill(0);
    vertical_sumsq.fill(0);
    let radius = window / 2;
    let k = k_milli as f32 / 1000.0;
    let mut runs = core::mem::take(&mut scratch.runs);
    runs.clear();
    let mut out = RawMaskCandidateStats::default();
    let mut y0_prev = 0usize;
    let mut y1_prev = 0usize;
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(height);
        update_local_stats_vertical(
            luma,
            width,
            y0,
            y1,
            &mut y0_prev,
            &mut y1_prev,
            vertical_sum,
            vertical_sumsq,
        );
        let row = &luma[y * width..y * width + width];
        emit_local_stats_row_runs(
            row,
            vertical_sum,
            vertical_sumsq,
            y,
            y1 - y0,
            radius,
            mode,
            k,
            &mut runs,
            &mut out,
        );
    }
    scratch.runs = runs;
    finish_stats(out)
}

#[allow(clippy::too_many_arguments)]
fn update_local_stats_vertical(
    luma: &[u8],
    width: usize,
    y0: usize,
    y1: usize,
    y0_prev: &mut usize,
    y1_prev: &mut usize,
    vertical_sum: &mut [u32],
    vertical_sumsq: &mut [u64],
) {
    while *y1_prev < y1 && *y0_prev < y0 {
        let add_row = *y1_prev * width;
        let sub_row = *y0_prev * width;
        add_sub_luma_stats_row(
            &luma[add_row..add_row + width],
            &luma[sub_row..sub_row + width],
            vertical_sum,
            vertical_sumsq,
        );
        *y1_prev += 1;
        *y0_prev += 1;
    }
    while *y1_prev < y1 {
        let row = *y1_prev * width;
        add_luma_stats_row(&luma[row..row + width], vertical_sum, vertical_sumsq);
        *y1_prev += 1;
    }
    while *y0_prev < y0 {
        let row = *y0_prev * width;
        subtract_luma_stats_row(&luma[row..row + width], vertical_sum, vertical_sumsq);
        *y0_prev += 1;
    }
}

fn add_luma_stats_row(row: &[u8], vertical_sum: &mut [u32], vertical_sumsq: &mut [u64]) {
    for ((sum, sumsq), value) in vertical_sum
        .iter_mut()
        .zip(vertical_sumsq.iter_mut())
        .zip(row.iter().copied())
    {
        let value = u32::from(value);
        *sum += value;
        *sumsq += u64::from(value * value);
    }
}

fn subtract_luma_stats_row(row: &[u8], vertical_sum: &mut [u32], vertical_sumsq: &mut [u64]) {
    for ((sum, sumsq), value) in vertical_sum
        .iter_mut()
        .zip(vertical_sumsq.iter_mut())
        .zip(row.iter().copied())
    {
        let value = u32::from(value);
        *sum -= value;
        *sumsq -= u64::from(value * value);
    }
}

fn add_sub_luma_stats_row(
    add: &[u8],
    sub: &[u8],
    vertical_sum: &mut [u32],
    vertical_sumsq: &mut [u64],
) {
    for (((sum, sumsq), add), sub) in vertical_sum
        .iter_mut()
        .zip(vertical_sumsq.iter_mut())
        .zip(add.iter().copied())
        .zip(sub.iter().copied())
    {
        let add = u32::from(add);
        let sub = u32::from(sub);
        *sum += add;
        *sum -= sub;
        *sumsq += u64::from(add * add);
        *sumsq -= u64::from(sub * sub);
    }
}

#[cfg_attr(not(feature = "rayon"), allow(dead_code))]
#[allow(clippy::too_many_arguments)]
fn fill_local_stats_vertical_from_integrals(
    width: usize,
    stride: usize,
    y0: usize,
    y1: usize,
    sum_integral: &[u32],
    sumsq_integral: &[u64],
    vertical_sum: &mut [u32],
    vertical_sumsq: &mut [u64],
) {
    let top = y0 * stride;
    let bottom = y1 * stride;
    for x in 0..width {
        vertical_sum[x] = sum_integral[bottom + x + 1]
            .wrapping_sub(sum_integral[bottom + x])
            .wrapping_sub(sum_integral[top + x + 1])
            .wrapping_add(sum_integral[top + x]);
        vertical_sumsq[x] = sumsq_integral[bottom + x + 1]
            .wrapping_sub(sumsq_integral[bottom + x])
            .wrapping_sub(sumsq_integral[top + x + 1])
            .wrapping_add(sumsq_integral[top + x]);
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_local_stats_row_mask(
    row: &[u8],
    vertical_sum: &[u32],
    vertical_sumsq: &[u64],
    y: usize,
    vertical_count: usize,
    radius: usize,
    mode: LocalStatsMode,
    k: f32,
    dst: &mut [u8],
    out: &mut RawMaskCandidateStats,
) {
    let width = row.len();
    let mut x0_prev = 0usize;
    let mut x1_prev = 0usize;
    let mut window_sum = 0u64;
    let mut window_sumsq = 0u64;
    let mut in_run = false;
    for (x, value) in row.iter().copied().enumerate() {
        let x0 = x.saturating_sub(radius);
        let x1 = (x + radius + 1).min(width);
        while x1_prev < x1 {
            window_sum += u64::from(vertical_sum[x1_prev]);
            window_sumsq += vertical_sumsq[x1_prev];
            x1_prev += 1;
        }
        while x0_prev < x0 {
            window_sum -= u64::from(vertical_sum[x0_prev]);
            window_sumsq -= vertical_sumsq[x0_prev];
            x0_prev += 1;
        }
        let active = local_stats_active(
            mode,
            value,
            window_sum,
            window_sumsq,
            (x1 - x0) * vertical_count,
            k,
        );
        dst[x] = if active { 255 } else { 0 };
        record_pixel(out, x, y, active, &mut in_run);
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_local_stats_row_runs(
    row: &[u8],
    vertical_sum: &[u32],
    vertical_sumsq: &[u64],
    y: usize,
    vertical_count: usize,
    radius: usize,
    mode: LocalStatsMode,
    k: f32,
    runs: &mut Vec<RawMaskCandidateRun>,
    out: &mut RawMaskCandidateStats,
) {
    let width = row.len();
    let mut x0_prev = 0usize;
    let mut x1_prev = 0usize;
    let mut window_sum = 0u64;
    let mut window_sumsq = 0u64;
    let mut run_start = None::<usize>;
    for (x, value) in row.iter().copied().enumerate() {
        let x0 = x.saturating_sub(radius);
        let x1 = (x + radius + 1).min(width);
        while x1_prev < x1 {
            window_sum += u64::from(vertical_sum[x1_prev]);
            window_sumsq += vertical_sumsq[x1_prev];
            x1_prev += 1;
        }
        while x0_prev < x0 {
            window_sum -= u64::from(vertical_sum[x0_prev]);
            window_sumsq -= vertical_sumsq[x0_prev];
            x0_prev += 1;
        }
        let active = local_stats_active(
            mode,
            value,
            window_sum,
            window_sumsq,
            (x1 - x0) * vertical_count,
            k,
        );
        record_run_pixel(out, &mut run_start, x, y, active, runs);
    }
    flush_run(&mut run_start, y, width, runs);
}

fn local_stats_active(
    mode: LocalStatsMode,
    value: u8,
    window_sum: u64,
    window_sumsq: u64,
    count: usize,
    k: f32,
) -> bool {
    let count = count as f32;
    let mean = window_sum as f32 / count;
    let variance = (window_sumsq as f32 / count - mean * mean).max(0.0);
    let threshold = local_stats_threshold(mode, mean, variance.sqrt(), k);
    f32::from(value) <= threshold
}

fn local_stats_threshold(mode: LocalStatsMode, mean: f32, std: f32, k: f32) -> f32 {
    match mode {
        LocalStatsMode::Sauvola { r } => mean * (1.0 + k * (std / r as f32 - 1.0)),
        LocalStatsMode::Niblack => mean + k * std,
    }
}

#[cfg_attr(not(feature = "rayon"), allow(dead_code))]
fn build_integrals(
    luma: &[u8],
    width: usize,
    height: usize,
    scratch: &mut RawMaskCandidateScratch,
) {
    let stride = width + 1;
    let needed = stride * (height + 1);
    scratch.sum_integral.clear();
    scratch.sumsq_integral.clear();
    scratch.sum_integral.resize(needed, 0);
    scratch.sumsq_integral.resize(needed, 0);
    for y in 0..height {
        let mut row_sum = 0u32;
        let mut row_sumsq = 0u64;
        let src_row = y * width;
        let int_row = (y + 1) * stride;
        let prev_row = y * stride;
        for x in 0..width {
            let value = luma[src_row + x] as u32;
            row_sum += value;
            row_sumsq += (value * value) as u64;
            scratch.sum_integral[int_row + x + 1] =
                scratch.sum_integral[prev_row + x + 1] + row_sum;
            scratch.sumsq_integral[int_row + x + 1] =
                scratch.sumsq_integral[prev_row + x + 1] + row_sumsq;
        }
    }
}

#[cfg_attr(not(feature = "rayon"), allow(dead_code))]
fn build_sum_integral(
    luma: &[u8],
    width: usize,
    height: usize,
    scratch: &mut RawMaskCandidateScratch,
) {
    let stride = width + 1;
    let needed = stride * (height + 1);
    scratch.sum_integral.clear();
    scratch.sum_integral.resize(needed, 0);
    for y in 0..height {
        let mut row_sum = 0u32;
        let src_row = y * width;
        let int_row = (y + 1) * stride;
        let prev_row = y * stride;
        for x in 0..width {
            row_sum += u32::from(luma[src_row + x]);
            scratch.sum_integral[int_row + x + 1] =
                scratch.sum_integral[prev_row + x + 1] + row_sum;
        }
    }
}

#[cfg_attr(not(feature = "rayon"), allow(dead_code))]
fn rect_sum_u32(
    integral: &[u32],
    stride: usize,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
) -> u32 {
    integral[y1 * stride + x1]
        .wrapping_add(integral[y0 * stride + x0])
        .wrapping_sub(integral[y0 * stride + x1])
        .wrapping_sub(integral[y1 * stride + x0])
}

#[allow(clippy::too_many_arguments)]
fn morph_contrast_mask(
    luma: &[u8],
    width: usize,
    height: usize,
    mode: MorphContrastMode,
    window: usize,
    range_threshold: u8,
    contrast_threshold: u8,
    scratch: &mut RawMaskCandidateScratch,
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    let pixels = width * height;
    if pixels == 0 {
        return finish_stats(RawMaskCandidateStats::default());
    }
    let radius = window / 2;
    scratch.row_min.resize(pixels, 0);
    scratch.row_max.resize(pixels, 0);
    scratch.row_active_prev.resize(height, 0);
    scratch.row_active_prev.fill(0);
    let deque_len = width.max(height).saturating_add(1);
    scratch.deque_min.resize(deque_len, 0);
    scratch.deque_max.resize(deque_len, 0);

    for y in 0..height {
        let row = y * width;
        sliding_row_minmax(
            &luma[row..row + width],
            radius,
            &mut scratch.row_min[row..row + width],
            &mut scratch.row_max[row..row + width],
            &mut scratch.deque_min,
            &mut scratch.deque_max,
        );
    }

    let out = emit_morph_contrast_columns(
        luma,
        width,
        height,
        radius,
        mode,
        range_threshold,
        contrast_threshold,
        &scratch.row_min[..pixels],
        &scratch.row_max[..pixels],
        &mut scratch.row_active_prev,
        &mut scratch.deque_min,
        &mut scratch.deque_max,
        mask,
    );
    finish_stats(out)
}

#[allow(clippy::too_many_arguments)]
#[cfg(feature = "simd")]
fn morph_contrast_mask_materialized(
    luma: &[u8],
    width: usize,
    height: usize,
    mode: MorphContrastMode,
    window: usize,
    range_threshold: u8,
    contrast_threshold: u8,
    scratch: &mut RawMaskCandidateScratch,
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    let pixels = width * height;
    if pixels == 0 {
        return finish_stats(RawMaskCandidateStats::default());
    }
    let radius = window / 2;
    scratch.row_min.resize(pixels, 0);
    scratch.row_max.resize(pixels, 0);
    scratch.local_min.resize(pixels, 0);
    scratch.local_max.resize(pixels, 0);
    let deque_len = width.max(height).saturating_add(1);
    scratch.deque_min.resize(deque_len, 0);
    scratch.deque_max.resize(deque_len, 0);

    separable_local_minmax(
        luma,
        width,
        height,
        radius,
        &mut scratch.row_min[..pixels],
        &mut scratch.row_max[..pixels],
        &mut scratch.local_min[..pixels],
        &mut scratch.local_max[..pixels],
        &mut scratch.deque_min,
        &mut scratch.deque_max,
    );

    let out = emit_morph_contrast_rows(
        luma,
        width,
        height,
        mode,
        range_threshold,
        contrast_threshold,
        &scratch.local_min[..pixels],
        &scratch.local_max[..pixels],
        mask,
    );
    finish_stats(out)
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(clippy::too_many_arguments)]
fn morph_contrast_mask_neon(
    luma: &[u8],
    width: usize,
    height: usize,
    mode: MorphContrastMode,
    window: usize,
    range_threshold: u8,
    contrast_threshold: u8,
    scratch: &mut RawMaskCandidateScratch,
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    let pixels = width * height;
    if pixels == 0 {
        return finish_stats(RawMaskCandidateStats::default());
    }
    let radius = window / 2;
    scratch.row_min.resize(pixels, 0);
    scratch.row_max.resize(pixels, 0);
    scratch.local_min.resize(pixels, 0);
    scratch.local_max.resize(pixels, 0);
    let deque_len = width.max(height).saturating_add(1);
    scratch.deque_min.resize(deque_len, 0);
    scratch.deque_max.resize(deque_len, 0);

    separable_local_minmax(
        luma,
        width,
        height,
        radius,
        &mut scratch.row_min[..pixels],
        &mut scratch.row_max[..pixels],
        &mut scratch.local_min[..pixels],
        &mut scratch.local_max[..pixels],
        &mut scratch.deque_min,
        &mut scratch.deque_max,
    );

    let out = emit_morph_contrast_rows_neon(
        luma,
        width,
        height,
        mode,
        range_threshold,
        contrast_threshold,
        &scratch.local_min[..pixels],
        &scratch.local_max[..pixels],
        mask,
    );
    finish_stats(out)
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
#[allow(unsafe_code, clippy::too_many_arguments)]
fn morph_contrast_mask_x86(
    luma: &[u8],
    width: usize,
    height: usize,
    mode: MorphContrastMode,
    window: usize,
    range_threshold: u8,
    contrast_threshold: u8,
    scratch: &mut RawMaskCandidateScratch,
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    let pixels = width * height;
    if pixels == 0 {
        return finish_stats(RawMaskCandidateStats::default());
    }
    let radius = window / 2;
    scratch.row_min.resize(pixels, 0);
    scratch.row_max.resize(pixels, 0);
    scratch.local_min.resize(pixels, 0);
    scratch.local_max.resize(pixels, 0);
    let deque_len = width.max(height).saturating_add(1);
    scratch.deque_min.resize(deque_len, 0);
    scratch.deque_max.resize(deque_len, 0);

    separable_local_minmax(
        luma,
        width,
        height,
        radius,
        &mut scratch.row_min[..pixels],
        &mut scratch.row_max[..pixels],
        &mut scratch.local_min[..pixels],
        &mut scratch.local_max[..pixels],
        &mut scratch.deque_min,
        &mut scratch.deque_max,
    );

    let out = if eidos_core::x86_feature_detected!("sse2") {
        unsafe {
            emit_morph_contrast_rows_sse2(
                luma,
                width,
                height,
                mode,
                range_threshold,
                contrast_threshold,
                &scratch.local_min[..pixels],
                &scratch.local_max[..pixels],
                mask,
            )
        }
    } else {
        emit_morph_contrast_rows(
            luma,
            width,
            height,
            mode,
            range_threshold,
            contrast_threshold,
            &scratch.local_min[..pixels],
            &scratch.local_max[..pixels],
            mask,
        )
    };
    finish_stats(out)
}

#[cfg(feature = "rayon")]
#[allow(clippy::too_many_arguments)]
fn morph_contrast_mask_rayon(
    luma: &[u8],
    width: usize,
    height: usize,
    mode: MorphContrastMode,
    window: usize,
    range_threshold: u8,
    contrast_threshold: u8,
    scratch: &mut RawMaskCandidateScratch,
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    let pixels = width * height;
    if pixels == 0 {
        return finish_stats(RawMaskCandidateStats::default());
    }
    let radius = window / 2;
    scratch.row_min.resize(pixels, 0);
    scratch.row_max.resize(pixels, 0);
    scratch.local_min.resize(pixels, 0);
    scratch.local_max.resize(pixels, 0);
    let deque_len = width.max(height).saturating_add(1);

    scratch
        .row_min
        .par_chunks_mut(width)
        .zip(scratch.row_max.par_chunks_mut(width))
        .zip(luma.par_chunks(width))
        .for_each(|((row_min, row_max), row)| {
            let mut deque_min = vec![0usize; deque_len];
            let mut deque_max = vec![0usize; deque_len];
            sliding_row_minmax(
                row,
                radius,
                row_min,
                row_max,
                &mut deque_min,
                &mut deque_max,
            );
        });

    morph_vertical_minmax_rayon(
        width,
        height,
        radius,
        &scratch.row_min[..pixels],
        &scratch.row_max[..pixels],
        &mut scratch.local_min[..pixels],
        &mut scratch.local_max[..pixels],
        deque_len,
    );

    let out = emit_morph_contrast_rows_rayon(
        luma,
        width,
        mode,
        range_threshold,
        contrast_threshold,
        &scratch.local_min[..pixels],
        &scratch.local_max[..pixels],
        mask,
    );
    finish_stats(out)
}

#[cfg(feature = "rayon")]
#[allow(unsafe_code)]
fn morph_vertical_minmax_rayon(
    width: usize,
    height: usize,
    radius: usize,
    row_min: &[u8],
    row_max: &[u8],
    local_min: &mut [u8],
    local_max: &mut [u8],
    deque_len: usize,
) {
    let local_min_addr = local_min.as_mut_ptr() as usize;
    let local_max_addr = local_max.as_mut_ptr() as usize;
    (0..width).into_par_iter().for_each(|x| {
        let mut deque_min = vec![0usize; deque_len];
        let mut deque_max = vec![0usize; deque_len];
        let local_min = local_min_addr as *mut u8;
        let local_max = local_max_addr as *mut u8;

        let mut min_head = 0usize;
        let mut min_tail = 0usize;
        let mut max_head = 0usize;
        let mut max_tail = 0usize;
        let mut next_bottom = 0usize;
        for y in 0..height {
            let top = y.saturating_sub(radius);
            let bottom = (y + radius).min(height - 1);
            while next_bottom <= bottom {
                push_col_min(
                    row_min,
                    width,
                    x,
                    &mut deque_min,
                    &mut min_head,
                    &mut min_tail,
                    next_bottom,
                );
                push_col_max(
                    row_max,
                    width,
                    x,
                    &mut deque_max,
                    &mut max_head,
                    &mut max_tail,
                    next_bottom,
                );
                next_bottom += 1;
            }
            while min_head < min_tail && deque_min[min_head] < top {
                min_head += 1;
            }
            while max_head < max_tail && deque_max[max_head] < top {
                max_head += 1;
            }
            let idx = y * width + x;
            // Each parallel worker owns one output column, so these strided writes are disjoint.
            unsafe {
                *local_min.add(idx) = row_min[deque_min[min_head] * width + x];
                *local_max.add(idx) = row_max[deque_max[max_head] * width + x];
            }
        }
    });
}

#[cfg(feature = "rayon")]
fn emit_morph_contrast_rows_rayon(
    luma: &[u8],
    width: usize,
    mode: MorphContrastMode,
    range_threshold: u8,
    contrast_threshold: u8,
    local_min: &[u8],
    local_max: &[u8],
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    mask.par_chunks_mut(width)
        .zip(luma.par_chunks(width))
        .zip(local_min.par_chunks(width))
        .zip(local_max.par_chunks(width))
        .map(|(((dst, row), min_row), max_row)| {
            let mut out = RawMaskCandidateStats::default();
            let mut in_run = false;
            for x in 0..row.len() {
                let active = morph_contrast_active(
                    row[x],
                    min_row[x],
                    max_row[x],
                    mode,
                    range_threshold,
                    contrast_threshold,
                );
                dst[x] = if active { 255 } else { 0 };
                record_pixel(&mut out, x, 0, active, &mut in_run);
            }
            out
        })
        .reduce(RawMaskCandidateStats::default, merge_stats)
}

#[allow(clippy::too_many_arguments)]
#[cfg(any(
    feature = "simd",
    all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ),
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
))]
fn separable_local_minmax(
    src: &[u8],
    width: usize,
    height: usize,
    radius: usize,
    row_min: &mut [u8],
    row_max: &mut [u8],
    local_min: &mut [u8],
    local_max: &mut [u8],
    deque_min: &mut [usize],
    deque_max: &mut [usize],
) {
    for y in 0..height {
        let row = y * width;
        sliding_row_minmax(
            &src[row..row + width],
            radius,
            &mut row_min[row..row + width],
            &mut row_max[row..row + width],
            deque_min,
            deque_max,
        );
    }

    for x in 0..width {
        sliding_col_minmax(
            row_min, row_max, width, height, x, radius, local_min, local_max, deque_min, deque_max,
        );
    }
}

#[allow(clippy::too_many_arguments)]
#[cfg(any(
    feature = "simd",
    all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ),
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
))]
fn sliding_col_minmax(
    row_min: &[u8],
    row_max: &[u8],
    width: usize,
    height: usize,
    x: usize,
    radius: usize,
    dst_min: &mut [u8],
    dst_max: &mut [u8],
    deque_min: &mut [usize],
    deque_max: &mut [usize],
) {
    let mut min_head = 0usize;
    let mut min_tail = 0usize;
    let mut max_head = 0usize;
    let mut max_tail = 0usize;
    let mut next_bottom = 0usize;

    for y in 0..height {
        let top = y.saturating_sub(radius);
        let bottom = (y + radius).min(height - 1);
        while next_bottom <= bottom {
            push_col_min(
                row_min,
                width,
                x,
                deque_min,
                &mut min_head,
                &mut min_tail,
                next_bottom,
            );
            push_col_max(
                row_max,
                width,
                x,
                deque_max,
                &mut max_head,
                &mut max_tail,
                next_bottom,
            );
            next_bottom += 1;
        }
        while min_head < min_tail && deque_min[min_head] < top {
            min_head += 1;
        }
        while max_head < max_tail && deque_max[max_head] < top {
            max_head += 1;
        }
        let idx = y * width + x;
        dst_min[idx] = row_min[deque_min[min_head] * width + x];
        dst_max[idx] = row_max[deque_max[max_head] * width + x];
    }
}

#[allow(clippy::too_many_arguments)]
#[cfg(any(
    feature = "simd",
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
))]
fn emit_morph_contrast_rows(
    luma: &[u8],
    width: usize,
    height: usize,
    mode: MorphContrastMode,
    range_threshold: u8,
    contrast_threshold: u8,
    local_min: &[u8],
    local_max: &[u8],
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    let mut out = RawMaskCandidateStats::default();
    for y in 0..height {
        let row = y * width;
        let mut in_run = false;
        for x in 0..width {
            let idx = row + x;
            let active = morph_contrast_active(
                luma[idx],
                local_min[idx],
                local_max[idx],
                mode,
                range_threshold,
                contrast_threshold,
            );
            mask[idx] = if active { 255 } else { 0 };
            record_pixel(&mut out, x, y, active, &mut in_run);
        }
    }
    out
}

#[cfg(any(
    feature = "simd",
    feature = "rayon",
    all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ),
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
))]
fn morph_contrast_active(
    value: u8,
    min: u8,
    max: u8,
    mode: MorphContrastMode,
    range_threshold: u8,
    contrast_threshold: u8,
) -> bool {
    let range = max.saturating_sub(min);
    match mode {
        MorphContrastMode::DarkBlackHat => {
            range >= range_threshold && max.saturating_sub(value) >= contrast_threshold
        }
        MorphContrastMode::BrightTopHat => {
            range >= range_threshold && value.saturating_sub(min) >= contrast_threshold
        }
        MorphContrastMode::LocalRange => range >= range_threshold.max(contrast_threshold),
    }
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(unsafe_code, clippy::too_many_arguments)]
fn emit_morph_contrast_rows_neon(
    luma: &[u8],
    width: usize,
    height: usize,
    mode: MorphContrastMode,
    range_threshold: u8,
    contrast_threshold: u8,
    local_min: &[u8],
    local_max: &[u8],
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    #[cfg(target_arch = "aarch64")]
    use core::arch::aarch64::*;
    #[cfg(target_arch = "arm")]
    use eidos_frame::armv7::neon::*;

    let mut out = RawMaskCandidateStats::default();
    let range_threshold_v = unsafe { vdupq_n_u8(range_threshold) };
    let contrast_threshold_v = unsafe { vdupq_n_u8(contrast_threshold) };
    let local_range_threshold_v = unsafe { vdupq_n_u8(range_threshold.max(contrast_threshold)) };

    for y in 0..height {
        let row_start = y * width;
        let row = &luma[row_start..row_start + width];
        let min_row = &local_min[row_start..row_start + width];
        let max_row = &local_max[row_start..row_start + width];
        let dst = &mut mask[row_start..row_start + width];
        let mut x = 0usize;
        let mut prev_last = 0u32;
        while x + 16 <= width {
            let values = unsafe { vld1q_u8(row.as_ptr().add(x)) };
            let mins = unsafe { vld1q_u8(min_row.as_ptr().add(x)) };
            let maxes = unsafe { vld1q_u8(max_row.as_ptr().add(x)) };
            let range = unsafe { vqsubq_u8(maxes, mins) };
            let active = match mode {
                MorphContrastMode::DarkBlackHat => {
                    let contrast = unsafe { vqsubq_u8(maxes, values) };
                    unsafe {
                        vandq_u8(
                            vcgeq_u8(range, range_threshold_v),
                            vcgeq_u8(contrast, contrast_threshold_v),
                        )
                    }
                }
                MorphContrastMode::BrightTopHat => {
                    let contrast = unsafe { vqsubq_u8(values, mins) };
                    unsafe {
                        vandq_u8(
                            vcgeq_u8(range, range_threshold_v),
                            vcgeq_u8(contrast, contrast_threshold_v),
                        )
                    }
                }
                MorphContrastMode::LocalRange => unsafe {
                    vcgeq_u8(range, local_range_threshold_v)
                },
            };
            unsafe { vst1q_u8(dst.as_mut_ptr().add(x), active) };

            let mut lanes = [0u8; 16];
            unsafe { vst1q_u8(lanes.as_mut_ptr(), active) };
            let mut bits = 0u32;
            for (idx, value) in lanes.iter().enumerate() {
                bits |= u32::from(*value != 0) << idx;
            }
            out.active_pixels += bits.count_ones() as u64;
            let prev_bits = ((bits << 1) & 0xffff) | prev_last;
            out.row_runs += (bits & !prev_bits).count_ones() as u64;
            prev_last = (bits >> 15) & 1;
            x += 16;
        }

        let mut in_run = prev_last != 0;
        while x < width {
            let active = morph_contrast_active(
                row[x],
                min_row[x],
                max_row[x],
                mode,
                range_threshold,
                contrast_threshold,
            );
            dst[x] = if active { 255 } else { 0 };
            record_pixel(&mut out, x, y, active, &mut in_run);
            x += 1;
        }
    }
    out
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
#[allow(unsafe_code, clippy::too_many_arguments)]
#[target_feature(enable = "sse2")]
unsafe fn emit_morph_contrast_rows_sse2(
    luma: &[u8],
    width: usize,
    height: usize,
    mode: MorphContrastMode,
    range_threshold: u8,
    contrast_threshold: u8,
    local_min: &[u8],
    local_max: &[u8],
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    let mut out = RawMaskCandidateStats::default();
    let range_threshold_v = _mm_set1_epi8(range_threshold as i8);
    let contrast_threshold_v = _mm_set1_epi8(contrast_threshold as i8);
    let local_range_threshold_v = _mm_set1_epi8(range_threshold.max(contrast_threshold) as i8);

    for y in 0..height {
        let row_start = y * width;
        let row = &luma[row_start..row_start + width];
        let min_row = &local_min[row_start..row_start + width];
        let max_row = &local_max[row_start..row_start + width];
        let dst = &mut mask[row_start..row_start + width];
        let mut x = 0usize;
        let mut prev_last = 0u32;
        while x + 16 <= width {
            let values = unsafe { _mm_loadu_si128(row.as_ptr().add(x) as *const __m128i) };
            let mins = unsafe { _mm_loadu_si128(min_row.as_ptr().add(x) as *const __m128i) };
            let maxes = unsafe { _mm_loadu_si128(max_row.as_ptr().add(x) as *const __m128i) };
            let range = _mm_subs_epu8(maxes, mins);
            let active = match mode {
                MorphContrastMode::DarkBlackHat => {
                    let contrast = _mm_subs_epu8(maxes, values);
                    _mm_and_si128(
                        cmp_ge_epu8_sse2(range, range_threshold_v),
                        cmp_ge_epu8_sse2(contrast, contrast_threshold_v),
                    )
                }
                MorphContrastMode::BrightTopHat => {
                    let contrast = _mm_subs_epu8(values, mins);
                    _mm_and_si128(
                        cmp_ge_epu8_sse2(range, range_threshold_v),
                        cmp_ge_epu8_sse2(contrast, contrast_threshold_v),
                    )
                }
                MorphContrastMode::LocalRange => cmp_ge_epu8_sse2(range, local_range_threshold_v),
            };
            unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, active) };
            let bits = (_mm_movemask_epi8(active) as u32) & 0xffff;
            out.active_pixels += bits.count_ones() as u64;
            let prev_bits = ((bits << 1) & 0xffff) | prev_last;
            out.row_runs += (bits & !prev_bits).count_ones() as u64;
            prev_last = (bits >> 15) & 1;
            x += 16;
        }

        let mut in_run = prev_last != 0;
        while x < width {
            let active = morph_contrast_active(
                row[x],
                min_row[x],
                max_row[x],
                mode,
                range_threshold,
                contrast_threshold,
            );
            dst[x] = if active { 255 } else { 0 };
            record_pixel(&mut out, x, y, active, &mut in_run);
            x += 1;
        }
    }
    out
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
#[allow(unsafe_code)]
#[target_feature(enable = "sse2")]
fn cmp_ge_epu8_sse2(values: __m128i, threshold: __m128i) -> __m128i {
    _mm_cmpeq_epi8(_mm_max_epu8(values, threshold), values)
}

#[allow(clippy::too_many_arguments)]
fn emit_morph_contrast_columns(
    luma: &[u8],
    width: usize,
    height: usize,
    radius: usize,
    mode: MorphContrastMode,
    range_threshold: u8,
    contrast_threshold: u8,
    row_min: &[u8],
    row_max: &[u8],
    row_active_prev: &mut [u8],
    deque_min: &mut [usize],
    deque_max: &mut [usize],
    mask: &mut [u8],
) -> RawMaskCandidateStats {
    match mode {
        MorphContrastMode::DarkBlackHat => emit_morph_contrast_columns_by(
            width,
            height,
            radius,
            row_min,
            row_max,
            row_active_prev,
            deque_min,
            deque_max,
            mask,
            |idx, min, max| {
                let value = luma[idx];
                max.saturating_sub(value) >= contrast_threshold
                    && max.saturating_sub(min) >= range_threshold
            },
        ),
        MorphContrastMode::BrightTopHat => emit_morph_contrast_columns_by(
            width,
            height,
            radius,
            row_min,
            row_max,
            row_active_prev,
            deque_min,
            deque_max,
            mask,
            |idx, min, max| {
                let value = luma[idx];
                value.saturating_sub(min) >= contrast_threshold
                    && max.saturating_sub(min) >= range_threshold
            },
        ),
        MorphContrastMode::LocalRange => {
            let threshold = range_threshold.max(contrast_threshold);
            emit_morph_contrast_columns_by(
                width,
                height,
                radius,
                row_min,
                row_max,
                row_active_prev,
                deque_min,
                deque_max,
                mask,
                |_idx, min, max| max.saturating_sub(min) >= threshold,
            )
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_morph_contrast_columns_by<F>(
    width: usize,
    height: usize,
    radius: usize,
    row_min: &[u8],
    row_max: &[u8],
    row_active_prev: &mut [u8],
    deque_min: &mut [usize],
    deque_max: &mut [usize],
    mask: &mut [u8],
    mut is_active: F,
) -> RawMaskCandidateStats
where
    F: FnMut(usize, u8, u8) -> bool,
{
    let mut out = RawMaskCandidateStats::default();
    for x in 0..width {
        let mut min_head = 0usize;
        let mut min_tail = 0usize;
        let mut max_head = 0usize;
        let mut max_tail = 0usize;
        let mut next_bottom = 0usize;
        for y in 0..height {
            let top = y.saturating_sub(radius);
            let bottom = (y + radius).min(height - 1);
            while next_bottom <= bottom {
                push_col_min(
                    row_min,
                    width,
                    x,
                    deque_min,
                    &mut min_head,
                    &mut min_tail,
                    next_bottom,
                );
                push_col_max(
                    row_max,
                    width,
                    x,
                    deque_max,
                    &mut max_head,
                    &mut max_tail,
                    next_bottom,
                );
                next_bottom += 1;
            }
            while min_head < min_tail && deque_min[min_head] < top {
                min_head += 1;
            }
            while max_head < max_tail && deque_max[max_head] < top {
                max_head += 1;
            }
            let idx = y * width + x;
            let min = row_min[deque_min[min_head] * width + x];
            let max = row_max[deque_max[max_head] * width + x];
            let active = is_active(idx, min, max);
            mask[idx] = if active { 255 } else { 0 };
            if active {
                out.active_pixels += 1;
                out.row_runs += u64::from(row_active_prev[y] == 0);
            }
            row_active_prev[y] = u8::from(active);
        }
    }
    out
}

fn sliding_row_minmax(
    src: &[u8],
    radius: usize,
    dst_min: &mut [u8],
    dst_max: &mut [u8],
    deque_min: &mut [usize],
    deque_max: &mut [usize],
) {
    let len = src.len();
    let mut min_head = 0usize;
    let mut min_tail = 0usize;
    let mut max_head = 0usize;
    let mut max_tail = 0usize;
    let mut next_right = 0usize;
    for x in 0..len {
        let left = x.saturating_sub(radius);
        let right = (x + radius).min(len - 1);
        while next_right <= right {
            push_min(src, deque_min, &mut min_head, &mut min_tail, next_right);
            push_max(src, deque_max, &mut max_head, &mut max_tail, next_right);
            next_right += 1;
        }
        while min_head < min_tail && deque_min[min_head] < left {
            min_head += 1;
        }
        while max_head < max_tail && deque_max[max_head] < left {
            max_head += 1;
        }
        dst_min[x] = src[deque_min[min_head]];
        dst_max[x] = src[deque_max[max_head]];
    }
}

fn push_min(values: &[u8], deque: &mut [usize], head: &mut usize, tail: &mut usize, index: usize) {
    while *head < *tail && values[deque[*tail - 1]] >= values[index] {
        *tail -= 1;
    }
    deque[*tail] = index;
    *tail += 1;
}

fn push_max(values: &[u8], deque: &mut [usize], head: &mut usize, tail: &mut usize, index: usize) {
    while *head < *tail && values[deque[*tail - 1]] <= values[index] {
        *tail -= 1;
    }
    deque[*tail] = index;
    *tail += 1;
}

fn push_col_min(
    values: &[u8],
    width: usize,
    x: usize,
    deque: &mut [usize],
    head: &mut usize,
    tail: &mut usize,
    y: usize,
) {
    while *head < *tail && values[deque[*tail - 1] * width + x] >= values[y * width + x] {
        *tail -= 1;
    }
    deque[*tail] = y;
    *tail += 1;
}

fn push_col_max(
    values: &[u8],
    width: usize,
    x: usize,
    deque: &mut [usize],
    head: &mut usize,
    tail: &mut usize,
    y: usize,
) {
    while *head < *tail && values[deque[*tail - 1] * width + x] <= values[y * width + x] {
        *tail -= 1;
    }
    deque[*tail] = y;
    *tail += 1;
}

fn record_pixel(
    out: &mut RawMaskCandidateStats,
    _x: usize,
    _y: usize,
    active: bool,
    in_run: &mut bool,
) {
    if active {
        out.active_pixels += 1;
        out.row_runs += u64::from(!*in_run);
    }
    *in_run = active;
}

fn record_run_pixel(
    out: &mut RawMaskCandidateStats,
    run_start: &mut Option<usize>,
    x: usize,
    y: usize,
    active: bool,
    runs: &mut Vec<RawMaskCandidateRun>,
) {
    if active {
        out.active_pixels += 1;
        if run_start.is_none() {
            out.row_runs += 1;
            *run_start = Some(x);
        }
    } else {
        flush_run(run_start, y, x, runs);
    }
}

fn flush_run(
    run_start: &mut Option<usize>,
    y: usize,
    end_x: usize,
    runs: &mut Vec<RawMaskCandidateRun>,
) {
    if let Some(start_x) = run_start.take() {
        runs.push(RawMaskCandidateRun {
            y: y as u32,
            start_x: start_x as u32,
            end_x: end_x as u32,
        });
    }
}

fn finish_stats(mut out: RawMaskCandidateStats) -> RawMaskCandidateStats {
    out.checksum = stats_checksum(out.active_pixels, out.row_runs);
    out
}

fn stats_checksum(active_pixels: u64, row_runs: u64) -> u64 {
    active_pixels
        .wrapping_mul(1_000_003)
        .wrapping_add(row_runs.wrapping_mul(9_176))
        .wrapping_add(0x9e37_79b9)
}

#[cfg_attr(not(feature = "rayon"), allow(dead_code))]
fn merge_stats(a: RawMaskCandidateStats, b: RawMaskCandidateStats) -> RawMaskCandidateStats {
    RawMaskCandidateStats {
        active_pixels: a.active_pixels + b.active_pixels,
        row_runs: a.row_runs + b.row_runs,
        checksum: a.checksum.wrapping_add(b.checksum),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn threshold_fixture() -> (Vec<u8>, usize, usize, u8) {
        let width = 35usize;
        let height = 4usize;
        let threshold = 96u8;
        let mut luma = vec![180u8; width * height];

        for x in [0, 1, 15, 16, 17, 31, 32, 34] {
            luma[x] = 40;
        }
        for x in 8..24 {
            luma[width + x] = 80;
        }
        for x in [14, 30] {
            luma[2 * width + x] = 10;
        }
        for x in 0..width {
            luma[3 * width + x] = if x % 3 == 0 { 95 } else { 140 };
        }

        (luma, width, height, threshold)
    }

    fn bradley_fixture() -> (Vec<u8>, usize, usize, usize, u32) {
        let width = 37usize;
        let height = 11usize;
        let window = 9usize;
        let threshold_pct = 18u32;
        let mut luma = vec![180u8; width * height];

        for y in 0..height {
            for x in 0..width {
                let idx = y * width + x;
                luma[idx] = ((x * 7 + y * 13 + (x * y) % 29) % 220 + 24) as u8;
            }
        }
        for y in 3..8 {
            for x in 5..14 {
                luma[y * width + x] = 30;
            }
        }
        for y in 1..height {
            luma[y * width + (y * 3) % width] = 12;
        }

        (luma, width, height, window, threshold_pct)
    }

    #[cfg(any(
        feature = "simd",
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    ))]
    fn run_threshold_runs(
        backend: RawMaskCandidateBackend,
    ) -> (RawMaskCandidateStats, Vec<RawMaskCandidateRun>) {
        let (luma, width, height, threshold) = threshold_fixture();
        let mut scratch = RawMaskCandidateScratch::new();
        let stats = run_raw_mask_candidate(
            &luma,
            width,
            height,
            RawMaskCandidateKind::SparseThresholdRuns { threshold },
            backend,
            &mut scratch,
            None,
        );
        (stats, scratch.runs().to_vec())
    }

    #[cfg(feature = "rayon")]
    fn run_bradley_runs(
        kind: RawMaskCandidateKind,
        backend: RawMaskCandidateBackend,
    ) -> (RawMaskCandidateStats, Vec<RawMaskCandidateRun>) {
        let (luma, width, height, _, _) = bradley_fixture();
        let mut scratch = RawMaskCandidateScratch::new();
        let stats = run_raw_mask_candidate(&luma, width, height, kind, backend, &mut scratch, None);
        (stats, scratch.runs().to_vec())
    }

    fn local_stats_fixture() -> (Vec<u8>, usize, usize) {
        let width = 37usize;
        let height = 9usize;
        let mut luma = vec![176u8; width * height];
        for y in 0..height {
            for x in 0..width {
                let idx = y * width + x;
                luma[idx] = 190u8.saturating_sub(((x * 5 + y * 13) % 54) as u8);
                if (x + 2 * y) % 11 == 0 || (x > 13 && x < 22 && y > 2 && y < 7) {
                    luma[idx] = 34 + ((x + y) % 17) as u8;
                }
            }
        }
        (luma, width, height)
    }

    #[cfg(any(
        feature = "simd",
        all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    ))]
    fn sparse_local_contrast_fixture() -> (Vec<u8>, usize, usize, u8, usize) {
        let width = 39usize;
        let height = 8usize;
        let contrast = 28u8;
        let radius = 2usize;
        let mut luma = vec![144u8; width * height];
        for y in 0..height {
            for x in 0..width {
                let idx = y * width + x;
                luma[idx] = 120u8.saturating_add(((x * 7 + y * 11 + x * y) % 49) as u8);
                if (x > 4 && x < 11 && y > 1 && y < 6)
                    || (x > 22 && x < 31 && y > 0 && y < 7)
                    || (x + 3 * y) % 17 == 0
                {
                    luma[idx] = 36u8.saturating_add(((x + y) % 9) as u8);
                }
            }
        }
        (luma, width, height, contrast, radius)
    }

    fn materialize_runs(width: usize, height: usize, runs: &[RawMaskCandidateRun]) -> Vec<u8> {
        let mut mask = vec![0u8; width * height];
        for run in runs {
            let row = run.y as usize * width;
            for x in run.start_x as usize..run.end_x as usize {
                mask[row + x] = 255;
            }
        }
        mask
    }

    fn assert_local_stats_mask_matches_runs(
        mask_kind: RawMaskCandidateKind,
        runs_kind: RawMaskCandidateKind,
    ) {
        let (luma, width, height) = local_stats_fixture();
        let mut mask = vec![0u8; width * height];
        let mut mask_scratch = RawMaskCandidateScratch::new();
        let mask_stats = run_raw_mask_candidate(
            &luma,
            width,
            height,
            mask_kind,
            RawMaskCandidateBackend::Scalar,
            &mut mask_scratch,
            Some(&mut mask),
        );

        let mut runs_scratch = RawMaskCandidateScratch::new();
        let runs_stats = run_raw_mask_candidate(
            &luma,
            width,
            height,
            runs_kind,
            RawMaskCandidateBackend::Scalar,
            &mut runs_scratch,
            None,
        );

        assert_eq!(mask_stats, runs_stats);
        assert_eq!(mask, materialize_runs(width, height, runs_scratch.runs()));
    }

    #[cfg(any(
        feature = "simd",
        feature = "rayon",
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    ))]
    fn assert_local_stats_backend_matches_scalar(
        kind: RawMaskCandidateKind,
        backend: RawMaskCandidateBackend,
    ) {
        let (luma, width, height) = local_stats_fixture();
        let mut scalar_scratch = RawMaskCandidateScratch::new();
        let mut backend_scratch = RawMaskCandidateScratch::new();

        if kind.emits_mask() {
            let mut scalar_mask = vec![0u8; width * height];
            let mut backend_mask = vec![0u8; width * height];
            let scalar_stats = run_raw_mask_candidate(
                &luma,
                width,
                height,
                kind,
                RawMaskCandidateBackend::Scalar,
                &mut scalar_scratch,
                Some(&mut scalar_mask),
            );
            let backend_stats = run_raw_mask_candidate(
                &luma,
                width,
                height,
                kind,
                backend,
                &mut backend_scratch,
                Some(&mut backend_mask),
            );
            assert_eq!(backend_stats, scalar_stats);
            assert_eq!(backend_mask, scalar_mask);
        } else {
            let scalar_stats = run_raw_mask_candidate(
                &luma,
                width,
                height,
                kind,
                RawMaskCandidateBackend::Scalar,
                &mut scalar_scratch,
                None,
            );
            let backend_stats = run_raw_mask_candidate(
                &luma,
                width,
                height,
                kind,
                backend,
                &mut backend_scratch,
                None,
            );
            assert_eq!(backend_stats, scalar_stats);
            assert_eq!(backend_scratch.runs(), scalar_scratch.runs());
        }
    }

    #[cfg(any(
        feature = "simd",
        all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    ))]
    fn assert_sparse_local_contrast_backend_matches_scalar(backend: RawMaskCandidateBackend) {
        let (luma, width, height, contrast, radius) = sparse_local_contrast_fixture();

        for kind in [
            RawMaskCandidateKind::SparseLocalContrastMask { contrast, radius },
            RawMaskCandidateKind::SparseLocalContrastChunkRuns {
                contrast,
                radius,
                chunk_width: 16,
            },
        ] {
            let mut scalar_scratch = RawMaskCandidateScratch::new();
            let mut backend_scratch = RawMaskCandidateScratch::new();

            if kind.emits_mask() {
                let mut scalar_mask = vec![0u8; width * height];
                let mut backend_mask = vec![0u8; width * height];
                let scalar_stats = run_raw_mask_candidate(
                    &luma,
                    width,
                    height,
                    kind,
                    RawMaskCandidateBackend::Scalar,
                    &mut scalar_scratch,
                    Some(&mut scalar_mask),
                );
                let backend_stats = run_raw_mask_candidate(
                    &luma,
                    width,
                    height,
                    kind,
                    backend,
                    &mut backend_scratch,
                    Some(&mut backend_mask),
                );
                assert_eq!(backend_stats, scalar_stats);
                assert_eq!(backend_mask, scalar_mask);
            } else {
                let scalar_stats = run_raw_mask_candidate(
                    &luma,
                    width,
                    height,
                    kind,
                    RawMaskCandidateBackend::Scalar,
                    &mut scalar_scratch,
                    None,
                );
                let backend_stats = run_raw_mask_candidate(
                    &luma,
                    width,
                    height,
                    kind,
                    backend,
                    &mut backend_scratch,
                    None,
                );
                assert_eq!(backend_stats, scalar_stats);
                assert_eq!(backend_scratch.runs(), scalar_scratch.runs());
            }
        }
    }

    #[test]
    fn bradley_rolling_mask_matches_fast_run_stats() {
        let (luma, width, height, window, threshold_pct) = bradley_fixture();
        let mut mask = vec![0u8; width * height];
        let mut mask_scratch = RawMaskCandidateScratch::new();
        let mask_stats = run_raw_mask_candidate(
            &luma,
            width,
            height,
            RawMaskCandidateKind::BradleyRollingMask {
                window,
                threshold_pct,
            },
            RawMaskCandidateBackend::Scalar,
            &mut mask_scratch,
            Some(&mut mask),
        );

        let mut runs_scratch = RawMaskCandidateScratch::new();
        let runs_stats = run_raw_mask_candidate(
            &luma,
            width,
            height,
            RawMaskCandidateKind::BradleyRollingRunsFast {
                window,
                threshold_pct,
            },
            RawMaskCandidateBackend::Scalar,
            &mut runs_scratch,
            None,
        );

        assert_eq!(mask_stats, runs_stats);
    }

    #[test]
    fn local_stats_niblack_mask_matches_runs() {
        assert_local_stats_mask_matches_runs(
            RawMaskCandidateKind::LocalStatsNiblackMask {
                window: 7,
                k_milli: -200,
            },
            RawMaskCandidateKind::LocalStatsNiblackRuns {
                window: 7,
                k_milli: -200,
            },
        );
    }

    #[test]
    fn local_stats_sauvola_mask_matches_runs() {
        assert_local_stats_mask_matches_runs(
            RawMaskCandidateKind::LocalStatsSauvolaMask {
                window: 7,
                k_milli: 340,
                r: 128,
            },
            RawMaskCandidateKind::LocalStatsSauvolaRuns {
                window: 7,
                k_milli: 340,
                r: 128,
            },
        );
    }

    #[cfg(feature = "simd")]
    #[test]
    fn local_stats_simd_matches_scalar() {
        for kind in local_stats_test_kinds() {
            assert_local_stats_backend_matches_scalar(kind, RawMaskCandidateBackend::Simd);
        }
    }

    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    #[test]
    fn local_stats_x86_matches_scalar() {
        for kind in local_stats_test_kinds() {
            assert_local_stats_backend_matches_scalar(kind, RawMaskCandidateBackend::X86);
        }
    }

    #[cfg(feature = "simd")]
    #[test]
    fn sparse_local_contrast_simd_matches_scalar() {
        assert_sparse_local_contrast_backend_matches_scalar(RawMaskCandidateBackend::Simd);
    }

    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    #[test]
    fn sparse_local_contrast_x86_matches_scalar() {
        assert_sparse_local_contrast_backend_matches_scalar(RawMaskCandidateBackend::X86);
    }

    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    #[test]
    fn sparse_local_contrast_neon_matches_scalar() {
        if !eidos_frame::neon_ready() {
            return;
        }
        assert_sparse_local_contrast_backend_matches_scalar(RawMaskCandidateBackend::Neon);
    }

    #[cfg(feature = "rayon")]
    #[test]
    fn local_stats_rayon_matches_scalar() {
        for kind in local_stats_test_kinds() {
            assert_local_stats_backend_matches_scalar(kind, RawMaskCandidateBackend::Rayon);
        }
    }

    #[cfg(any(
        feature = "simd",
        feature = "rayon",
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    ))]
    fn local_stats_test_kinds() -> [RawMaskCandidateKind; 4] {
        [
            RawMaskCandidateKind::LocalStatsNiblackMask {
                window: 7,
                k_milli: -200,
            },
            RawMaskCandidateKind::LocalStatsNiblackRuns {
                window: 7,
                k_milli: -200,
            },
            RawMaskCandidateKind::LocalStatsSauvolaMask {
                window: 7,
                k_milli: 340,
                r: 128,
            },
            RawMaskCandidateKind::LocalStatsSauvolaRuns {
                window: 7,
                k_milli: 340,
                r: 128,
            },
        ]
    }

    #[test]
    fn sparse_threshold_chunk_runs_match_scalar_runs() {
        let (luma, width, height, threshold) = threshold_fixture();
        let mut scalar_scratch = RawMaskCandidateScratch::new();
        let scalar_stats =
            sparse_threshold_runs(&luma, width, height, threshold, &mut scalar_scratch);

        let mut chunk_scratch = RawMaskCandidateScratch::new();
        let chunk_stats =
            sparse_threshold_chunk_runs(&luma, width, height, threshold, 7, &mut chunk_scratch);

        assert_eq!(chunk_stats, scalar_stats);
        assert_eq!(chunk_scratch.runs(), scalar_scratch.runs());
    }

    #[cfg(feature = "simd")]
    #[test]
    fn sparse_threshold_simd_runs_match_scalar_runs() {
        let (scalar_stats, scalar_runs) = run_threshold_runs(RawMaskCandidateBackend::Scalar);
        let (simd_stats, simd_runs) = run_threshold_runs(RawMaskCandidateBackend::Simd);

        assert_eq!(simd_stats, scalar_stats);
        assert_eq!(simd_runs, scalar_runs);
    }

    #[cfg(feature = "rayon")]
    #[test]
    fn bradley_rayon_runs_match_scalar_runs() {
        let (_, _, _, window, threshold_pct) = bradley_fixture();
        for kind in [
            RawMaskCandidateKind::BradleyRollingRuns {
                window,
                threshold_pct,
            },
            RawMaskCandidateKind::BradleyRollingRunsFast {
                window,
                threshold_pct,
            },
        ] {
            let (scalar_stats, scalar_runs) =
                run_bradley_runs(kind, RawMaskCandidateBackend::Scalar);
            let (rayon_stats, rayon_runs) = run_bradley_runs(kind, RawMaskCandidateBackend::Rayon);

            assert_eq!(rayon_stats, scalar_stats);
            assert_eq!(rayon_runs, scalar_runs);
        }
    }

    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    #[test]
    fn sparse_threshold_x86_runs_match_scalar_runs() {
        let (scalar_stats, scalar_runs) = run_threshold_runs(RawMaskCandidateBackend::Scalar);
        let (x86_stats, x86_runs) = run_threshold_runs(RawMaskCandidateBackend::X86);

        assert_eq!(x86_stats, scalar_stats);
        assert_eq!(x86_runs, scalar_runs);
    }

    #[test]
    fn sparse_threshold_chunk_runs_match_plain_runs_across_chunk_states() {
        let width = 17;
        let height = 4;
        let threshold = 96;
        let luma = vec![
            200, 200, 200, 200, 200, 200, 200, 200, 90, 90, 90, 90, 90, 90, 90, 90, 200, 80, 80,
            80, 80, 80, 80, 80, 80, 80, 80, 80, 80, 80, 80, 80, 80, 200, 200, 80, 80, 80, 200, 200,
            200, 200, 80, 80, 80, 80, 200, 200, 80, 80, 200, 200, 200, 200, 200, 200, 200, 200,
            200, 200, 200, 200, 200, 200, 80, 80, 80, 80,
        ];

        let mut plain = RawMaskCandidateScratch::new();
        let plain_stats = sparse_threshold_runs(&luma, width, height, threshold, &mut plain);

        for chunk_width in [1, 4, 8, 16, 64] {
            let mut chunked = RawMaskCandidateScratch::new();
            let chunked_stats = sparse_threshold_chunk_runs(
                &luma,
                width,
                height,
                threshold,
                chunk_width,
                &mut chunked,
            );
            assert_eq!(chunked_stats, plain_stats, "chunk width {chunk_width}");
            assert_eq!(chunked.runs(), plain.runs(), "chunk width {chunk_width}");
        }
    }
}
