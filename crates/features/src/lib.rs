//! Feature detectors, binary descriptors and descriptor matching for Eidos.
//!
//! Everything here is implemented natively; OpenCV is the reference its
//! outputs are checked against (see each module for the exact semantics and
//! the documented differences):
//!
//! - [`FastDetector`]: FAST 9/16, 7/12 and 5/8 with OpenCV's score and
//!   non-maximum suppression;
//! - [`GoodFeatures`]: Shi-Tomasi and Harris corners with
//!   `goodFeaturesToTrack` semantics (quality level, minimum distance,
//!   block size), and the response maps behind them
//!   ([`corner_min_eigen_val`], [`corner_harris`]);
//! - [`CornerSubPix`]: iterative sub-pixel corner refinement
//!   (`cornerSubPix`);
//! - [`Orb`]: oriented FAST with Harris ranking on OpenCV's scale pyramid,
//!   intensity-centroid orientation and rotated BRIEF with OpenCV's learned
//!   256-test pattern; [`Brief`]: the same tests without rotation;
//! - [`BruteForceMatcher`]: Hamming (popcount) and L2 brute-force matching,
//!   k nearest neighbours, Lowe's ratio test and cross-checking.
//!
//! Every operation keeps its scratch memory between calls and writes into
//! caller-owned outputs, so a reused operation does not allocate once its
//! buffers have grown to the frame size. Vector backends (`simd`, `x86`,
//! `neon`) compute exactly what the scalar code does.
//!
//! Without the default `std` feature the crate is `no_std` + `alloc`.
// Unit tests link std (the harness) while the code under test takes the
// `no_std` paths.
#![cfg_attr(not(any(feature = "std", test)), no_std)]

extern crate alloc;

use eidos_core::EidosError;

pub type EidosResult<T> = Result<T, EidosError>;

#[cfg(test)]
mod accel;
mod brief;
pub mod catalog;
mod distance;
mod fast;
mod gftt;
mod image;
mod matcher;
mod orb;
mod pattern;
mod pyramid;
mod response;
mod route;
mod subpix;
mod types;

pub use brief::{Brief, BriefConfig};
pub use fast::{FastConfig, FastDetector, FastType};
pub use gftt::{GoodFeatures, GoodFeaturesConfig};
pub(crate) use image::grey_dimensions;
pub use matcher::{BruteForceMatcher, KnnMatches, ratio_test};
pub use orb::{ORB_DESCRIPTOR_BYTES, Orb, OrbConfig, OrbScore};
#[doc(hidden)]
pub use orb::{orb_pyramid_border, orb_test_pattern, orb_validate};
#[doc(hidden)]
pub use pyramid::{PyramidLevel, orb_pyramid};
#[doc(hidden)]
pub use pyramid::{orb_level_shape, orb_linear_weights};
pub use response::{CornerMeasure, MAX_BLOCK_SIZE, corner_harris, corner_min_eigen_val};
pub use subpix::{CornerSubPix, CornerSubPixConfig, MAX_SUBPIX_ITERATIONS};
pub use types::{BinaryDescriptors, DMatch, FloatDescriptors, KeyPoint, KeyPoints, Matches};

#[cfg(test)]
mod tests;
