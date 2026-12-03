//! Plain (unrotated) BRIEF: ORB's 256 tests at their upright positions on
//! the same 7x7, sigma 2 Gaussian-smoothed full-size image, for keypoints
//! from any detector. This is OpenCV ORB's descriptor with the rotation
//! left out ("steered BRIEF" without steering), so an ORB matcher reads it
//! unchanged. OpenCV's contrib `BriefDescriptorExtractor` uses its own
//! random pattern and box smoothing, which are not reproduced.

use crate::grey_dimensions;
use alloc::vec::Vec;
use eidos_core::FrameRef;
use eidos_frame::BorrowedLuma;

use crate::orb::{Sampler, run_by_image_border};
use crate::pyramid::Pyramid;
use crate::route::Route;
use crate::{BinaryDescriptors, EidosResult, KeyPoint};
use eidos_core::{
    CvMetricsState, CvOperationId, CvPathDeclaration, CvPathKind, CvRun, EidosError, FourCc,
};

/// Configuration of [`Brief`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BriefConfig {
    /// Side of the test patch: 31 takes OpenCV's learned ORB pattern, other
    /// sizes OpenCV ORB's seeded random pattern.
    pub patch_size: u32,
}

impl Default for BriefConfig {
    fn default() -> Self {
        Self { patch_size: 31 }
    }
}

/// BRIEF descriptors with the smoothed image buffer.
#[derive(Debug)]
pub struct Brief {
    config: BriefConfig,
    metrics: CvMetricsState,
    sampler: Sampler,
    pyramid: Pyramid,
}

pub(crate) const BRIEF_PATHS: &[CvPathDeclaration] = &[
    CvPathDeclaration::new(
        CvOperationId::FeaturesBrief,
        CvPathKind::Native,
        FourCc::R8,
        FourCc::R8,
        1,
        0,
    ),
    CvPathDeclaration::new(
        CvOperationId::FeaturesBrief,
        CvPathKind::Native,
        FourCc::GREY,
        FourCc::R8,
        1,
        0,
    ),
    CvPathDeclaration::new(
        CvOperationId::FeaturesBrief,
        CvPathKind::Native,
        FourCc::NV12,
        FourCc::R8,
        1,
        0,
    ),
];

eidos_core::impl_cv_instrumented_op!(Brief, CvOperationId::FeaturesBrief, paths = BRIEF_PATHS);

impl Brief {
    pub fn new(config: BriefConfig) -> Self {
        Self {
            config,
            metrics: CvMetricsState::new(CvOperationId::FeaturesBrief),
            sampler: Sampler::new(config.patch_size),
            pyramid: Pyramid::default(),
        }
    }

    pub fn config(&self) -> BriefConfig {
        self.config
    }

    /// Descriptors of `keypoints` (full-size coordinates; octave and angle
    /// are ignored). Points closer than `patch_size / 2 + 1` to the border
    /// are dropped from `keypoints`, as OpenCV's `compute` drops them.
    pub fn compute(
        &mut self,
        image: BorrowedLuma<'_>,
        keypoints: &mut Vec<KeyPoint>,
        descriptors: &mut BinaryDescriptors,
    ) -> EidosResult<()> {
        self.compute_routed(image, FourCc::R8, keypoints, descriptors, Route::best())
    }

    /// [`compute`](Self::compute) on the luma plane of `frame`.
    pub fn compute_frame<'f>(
        &mut self,
        frame: impl Into<FrameRef<'f>>,
        keypoints: &mut Vec<KeyPoint>,
        descriptors: &mut BinaryDescriptors,
    ) -> EidosResult<()> {
        let frame = frame.into();
        let image = BorrowedLuma::from_frame_ref(frame)?;
        self.compute_routed(
            image,
            frame.format().code,
            keypoints,
            descriptors,
            Route::best(),
        )
    }

    pub(crate) fn compute_routed(
        &mut self,
        image: BorrowedLuma<'_>,
        format: FourCc,
        keypoints: &mut Vec<KeyPoint>,
        descriptors: &mut BinaryDescriptors,
        route: Route,
    ) -> EidosResult<()> {
        if self.config.patch_size < 2 || self.config.patch_size > 255 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "BRIEF patch size must be in 2..=255",
            });
        }
        let border = self.config.patch_size / 2 + 1;
        let Self {
            metrics,
            sampler,
            pyramid,
            ..
        } = self;
        metrics.measure(format, FourCc::R8, grey_dimensions(&image), || {
            run_by_image_border(keypoints, image.width(), image.height(), border);
            let backend = if keypoints.is_empty() {
                descriptors.reset(crate::ORB_DESCRIPTOR_BYTES);
                eidos_core::CvBackendKind::Scalar
            } else {
                let backend = pyramid.smooth_level0_around(
                    &image,
                    3,
                    keypoints,
                    sampler.reach(false),
                    route,
                );
                sampler.describe(pyramid, keypoints, descriptors, false, route);
                backend
            };
            let mut run = CvRun::new(CvPathKind::Native, backend);
            run.input_pixels = (image.width() * image.height()) as u64;
            run.output_pixels = keypoints.len() as u64;
            Ok(((), run))
        })
    }
}
