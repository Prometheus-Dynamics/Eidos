//! Thin facade for the Eidos raw CV crates.
//!
//! The facade re-exports stable crate namespaces plus the core frame and raster
//! wrapper types that users commonly pass between operations. Operation,
//! configuration, and args types stay in their owning crate namespaces so API
//! ownership remains obvious while the workspace is still moving.
//!
//! ## Baseline Ownership
//!
//! - `core`: shared contracts, frame aliases, raster wrappers, errors, and reports.
//! - `frame`: frame validation, ROI, row access, pixel helpers, and allocation policy.
//! - `sampling`: border policy, interpolation, patch extraction, and remap readers.
//! - `mask`: thresholding, morphology, connected components, flood fill, and mask logic.
//! - `filter`: convolution, blur, edges, pyramids, enhancement, denoise, and local filters.
//! - `geometry`: resize, warp, remap, fixed maps, and camera-map application.
//! - `color`: color conversion, adjustment, thresholding, histograms, and color statistics.
//! - `contour`: contour extraction, hierarchy, measurement, selection, and shape primitives.
//! - `draw`: raster overlays, clipped drawing, and packed-format blending.
//! - `features`: FAST, Shi-Tomasi/Harris and sub-pixel corners, ORB and BRIEF
//!   descriptors, and brute-force descriptor matching.
//! - `aruco`: dictionaries, marker bit grids, correction, and marker decode primitives.
//! - `detectors`: composed detector pipelines built from primitive crates.
//! - `calibration`: camera, projection, pose, homography, stereo, and calibration math.
//! - `estimation`: sparse least squares, bundle adjustment, and pose graphs.
//! - `depth`: multi-view plane-sweep depth with semi-global matching, depth
//!   consistency, and rectified two-view stereo (OpenCV's SGBM and BM).
//! - `reconstruction`: TSDF fusion of depth images, marching cubes, raycasting, and mesh export.
//! - `motion`: frame difference, motion masks, background models, flow reports, and regions.
//! - `temporal`: smoothing, prediction, confidence, and observation lifecycle helpers.
//! - `io`: debug reports, raw planes, deterministic fixture IO, and PGM/PPM inspection.
//!
//! ## Features and `no_std`
//!
//! The default features keep every namespace. Without `std` the facade is
//! `no_std` + `alloc` and re-exports only the crates that build without std:
//! `core`, `frame`, `sampling`, `filter`, `color`, `geometry`, `mask`,
//! `contour`, `draw`, `features`, `motion`, `calibration`, `estimation`,
//! `depth` and `reconstruction`.
//! `aruco`, `detectors`, `temporal`, `io` and `daedalus` are features of their own
//! (all but `daedalus` in `default`), and each implies `std`.
//!
//! The facade does not implement CV kernels or detector orchestration. It keeps
//! stable APIs grouped by owning crate so callers can see where each method lives.
//!
//! ## Quick start
//!
//! Frames go in and out as tightly packed bytes. Every operation is built once
//! from its config and then applied to a source and a destination it does not
//! allocate, so a reused operation keeps its scratch memory between frames.
//!
//! ```
//! use eidos::{FourCc, LumaFrame, core::FrameLeaseCompat as _, filter, frame, geometry, mask};
//!
//! # fn main() -> eidos::core::EidosResult<()> {
//! let (width, height) = (64, 48);
//! let pixels: Vec<u8> = (0..width * height).map(|i| (i % 251) as u8).collect();
//! let src = frame::from_bytes(FourCc::R8, width, height, &pixels)?;
//!
//! // Rotate: the operation sizes its own output.
//! let rotation = geometry::Rotation::Rotate90;
//! let mut rotated = geometry::FrameRotator::allocate_output(&src, rotation)?;
//! geometry::FrameRotator::new().apply(geometry::RotateArgs {
//!     src: (&src).into(),
//!     dst: &mut rotated,
//!     rotation,
//! })?;
//!
//! // Blur, then threshold into a mask.
//! let mut blurred = LumaFrame::try_from_frame(frame::allocate(FourCc::R8, height, width)?)?;
//! filter::GaussianBlur::new(filter::BlurConfig {
//!     radius: 1,
//!     border: filter::BorderMode::Clamp,
//! })
//! .apply(filter::FrameToFrameArgs {
//!     src: (&rotated).into(),
//!     dst: &mut blurred,
//! })?;
//! let mut binary = frame::allocate_mask(height, width)?;
//! mask::ThresholdLuma::new(mask::ThresholdConfig { level: 120 }).apply(mask::ThresholdArgs {
//!     src: blurred.as_frame().into(),
//!     dst: &mut binary,
//! })?;
//!
//! // Read the result back without row padding.
//! let bytes = binary.as_frame().to_visible_vec()?;
//! assert_eq!(bytes.len(), (width * height) as usize);
//! # Ok(())
//! # }
//! ```
//!
//! ```no_run
//! use eidos::{FrameLease, MaskFrame, frame, mask};
//!
//! fn threshold(frame: &FrameLease, mask_frame: &mut MaskFrame) -> eidos::core::EidosResult<()> {
//!     let _description = frame::describe(frame);
//!     let mut op = mask::ThresholdLuma::new(mask::ThresholdConfig { level: 120 });
//!     op.apply(mask::ThresholdArgs {
//!         src: frame.into(),
//!         dst: mask_frame,
//!     })
//! }
//! ```
//!
//! ```no_run
//! # #[cfg(all(feature = "aruco", feature = "detectors"))]
//! # mod example {
//! use eidos::{FrameLease, detectors};
//!
//! fn detect(frame: &FrameLease) -> eidos::core::EidosResult<eidos::aruco::ArucoDetections> {
//!     let mut detector = detectors::aruco::ArucoDetector::new(
//!         detectors::aruco::ArucoDetectorConfig::default(),
//!     );
//!     detector.apply(frame)
//! }
//! # }
//! ```
//!
//! ```no_run
//! use eidos::{FrameLease, OverlayFrame, draw};
//!
//! fn overlay(src: &OverlayFrame, dst: &mut FrameLease) -> eidos::core::EidosResult<()> {
//!     draw::FrameOverlay::new(draw::DrawConfig::default()).apply(draw::FrameOverlayArgs {
//!         src,
//!         dst,
//!     })
//! }
//! ```
//!
//! ```no_run
//! use eidos::{FrameLease, MaskFrame, mask};
//!
//! fn run_reused_threshold(
//!     op: &mut mask::ThresholdLuma,
//!     frame: &FrameLease,
//!     dst: &mut MaskFrame,
//! ) -> eidos::core::EidosResult<()> {
//!     op.apply(mask::ThresholdArgs {
//!         src: frame.into(),
//!         dst,
//!     })
//! }
//! ```
// Unit tests link std (the harness) while the code under test takes the
// `no_std` paths.
#![cfg_attr(not(any(feature = "std", test)), no_std)]

#[cfg(feature = "aruco")]
pub use eidos_aruco as aruco;
pub use eidos_calibration as calibration;
pub use eidos_color as color;
pub use eidos_contour as contour;
pub use eidos_core as core;
pub use eidos_core::{
    EdgeFrame, EidosError, EidosId, FourCc, FrameLease, HeatMapFrame, LumaFrame, MaskFrame,
    MotionMask, OverlayFrame, RasterRole,
};
/// Eidos operations as Daedalus graph nodes (feature `daedalus`): see the
/// `eidos-daedalus` crate and `docs/daedalus.md`.
#[cfg(feature = "daedalus")]
pub use eidos_daedalus as daedalus;
pub use eidos_depth as depth;
#[cfg(feature = "detectors")]
pub use eidos_detectors as detectors;
pub use eidos_draw as draw;
pub use eidos_estimation as estimation;
pub use eidos_features as features;
pub use eidos_filter as filter;
pub use eidos_frame as frame;
pub use eidos_geometry as geometry;
#[cfg(feature = "io")]
pub use eidos_io as io;
pub use eidos_mask as mask;
pub use eidos_motion as motion;
pub use eidos_reconstruction as reconstruction;
pub use eidos_sampling as sampling;
#[cfg(feature = "temporal")]
pub use eidos_temporal as temporal;

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FacadeNamespace {
    pub name: &'static str,
    pub crate_name: &'static str,
    pub owns: &'static str,
    pub facade_role: &'static str,
}

pub const BASELINE_NAMESPACES: &[FacadeNamespace] = &[
    FacadeNamespace {
        name: "core",
        crate_name: "eidos-core",
        owns: "shared contracts, frame aliases, raster wrappers, errors, and reports",
        facade_role: "re-export namespace and common wrapper types",
    },
    FacadeNamespace {
        name: "frame",
        crate_name: "eidos-frame",
        owns: "frame validation, ROI, row access, pixel helpers, and allocation policy",
        facade_role: "re-export namespace",
    },
    FacadeNamespace {
        name: "sampling",
        crate_name: "eidos-sampling",
        owns: "border policy, interpolation, patch extraction, and remap readers",
        facade_role: "re-export namespace",
    },
    FacadeNamespace {
        name: "mask",
        crate_name: "eidos-mask",
        owns: "thresholding, morphology, connected components, flood fill, and mask logic",
        facade_role: "re-export namespace",
    },
    FacadeNamespace {
        name: "filter",
        crate_name: "eidos-filter",
        owns: "convolution, blur, edges, pyramids, enhancement, denoise, and local filters",
        facade_role: "re-export namespace",
    },
    FacadeNamespace {
        name: "geometry",
        crate_name: "eidos-geometry",
        owns: "resize, warp, remap, fixed maps, and camera-map application",
        facade_role: "re-export namespace",
    },
    FacadeNamespace {
        name: "color",
        crate_name: "eidos-color",
        owns: "color conversion, adjustment, thresholding, histograms, and color statistics",
        facade_role: "re-export namespace",
    },
    FacadeNamespace {
        name: "contour",
        crate_name: "eidos-contour",
        owns: "contour extraction, hierarchy, measurement, selection, and shape primitives",
        facade_role: "re-export namespace",
    },
    FacadeNamespace {
        name: "draw",
        crate_name: "eidos-draw",
        owns: "raster overlays, clipped drawing, and packed-format blending",
        facade_role: "re-export namespace",
    },
    #[cfg(feature = "aruco")]
    FacadeNamespace {
        name: "aruco",
        crate_name: "eidos-aruco",
        owns: "dictionaries, marker bit grids, correction, and marker decode primitives",
        facade_role: "re-export namespace",
    },
    #[cfg(feature = "detectors")]
    FacadeNamespace {
        name: "detectors",
        crate_name: "eidos-detectors",
        owns: "composed detector pipelines built from primitive crates",
        facade_role: "re-export namespace",
    },
    FacadeNamespace {
        name: "calibration",
        crate_name: "eidos-calibration",
        owns: "camera, projection, pose, homography, stereo, and calibration math",
        facade_role: "re-export namespace",
    },
    FacadeNamespace {
        name: "estimation",
        crate_name: "eidos-estimation",
        owns: "sparse least squares, bundle adjustment, and pose graphs",
        facade_role: "re-export namespace",
    },
    FacadeNamespace {
        name: "reconstruction",
        crate_name: "eidos-reconstruction",
        owns: "TSDF fusion of depth images, marching cubes, raycasting, and mesh export",
        facade_role: "re-export namespace",
    },
    FacadeNamespace {
        name: "motion",
        crate_name: "eidos-motion",
        owns: "frame difference, motion masks, background models, flow reports, and regions",
        facade_role: "re-export namespace",
    },
    #[cfg(feature = "temporal")]
    FacadeNamespace {
        name: "temporal",
        crate_name: "eidos-temporal",
        owns: "smoothing, prediction, confidence, and observation lifecycle helpers",
        facade_role: "re-export namespace",
    },
    #[cfg(feature = "io")]
    FacadeNamespace {
        name: "io",
        crate_name: "eidos-io",
        owns: "debug reports, raw planes, deterministic fixture IO, and PGM/PPM inspection",
        facade_role: "re-export namespace",
    },
];

pub fn baseline_namespace(name: &str) -> Option<&'static FacadeNamespace> {
    BASELINE_NAMESPACES
        .iter()
        .find(|namespace| namespace.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn facade_exports_major_namespaces_and_core_wrappers() {
        fn assert_frame(_: Option<FrameLease>) {}
        fn assert_mask(_: Option<MaskFrame>) {}
        fn assert_overlay(_: Option<OverlayFrame>) {}
        fn assert_error(_: Option<EidosError>) {}

        assert_frame(None);
        assert_mask(None);
        assert_overlay(None);
        assert_error(None);

        let _ = frame::FrameFormatClass::Luma8;
        let _ = mask::ThresholdConfig { level: 1 };
        let _ = filter::BlurConfig {
            radius: 1,
            border: filter::BorderMode::Clamp,
        };
        let _ = geometry::PointI { x: 0, y: 0 };
        #[cfg(feature = "io")]
        let _ = io::STABLE_IO_FORMATS;
        let _ = color::ColorAdjustConfig::default();
        let _ = contour::ContourFinderConfig::default();
        let _ = draw::DrawConfig::default();
        #[cfg(feature = "detectors")]
        let _ = detectors::aruco::ArucoDetectorConfig::default();
        #[cfg(feature = "aruco")]
        let _ = aruco::ArucoDictionaryKind::Aruco4x4_50;
        let _ = motion::FrameDifferenceConfig::default();
        let _ = sampling::BorderMode::Clamp;
        #[cfg(feature = "temporal")]
        let _ = temporal::SmoothingConfig::default();
        let _ = calibration::CameraIntrinsics {
            fx: 1.0,
            fy: 1.0,
            cx: 0.0,
            cy: 0.0,
            skew: 0.0,
        };
    }

    #[cfg(all(feature = "aruco", feature = "detectors", feature = "io"))]
    #[test]
    fn facade_documents_ownership_without_hiding_crate_boundaries() {
        let names = BASELINE_NAMESPACES
            .iter()
            .map(|namespace| namespace.name)
            .collect::<Vec<_>>();

        assert!(names.contains(&"io"));
        assert_eq!(
            baseline_namespace("detectors")
                .expect("detectors")
                .crate_name,
            "eidos-detectors"
        );
        assert_eq!(
            baseline_namespace("aruco").expect("aruco").owns,
            "dictionaries, marker bit grids, correction, and marker decode primitives"
        );
        assert!(baseline_namespace("unknown").is_none());
    }
}
