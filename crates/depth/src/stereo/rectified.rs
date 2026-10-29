//! A calibrated stereo pair rectified with `eidos-calibration`'s Bouguet
//! rectification, and disparities back to depth.

use alloc::vec::Vec;
use eidos_frame::BorrowedLuma;

use eidos_calibration::{
    StereoCameraModel, StereoRectification, StereoRectifyConfig, UndistortRemap, stereo_rectify,
    stereo_rectify_maps,
};
use eidos_core::EidosError;

use crate::stereo::DISP_SCALE;
use crate::{DepthMap, EidosResult, remap_bilinear};

/// The rectification of one calibrated pair ([`stereo_rectify`]) with its
/// two maps, and the rectified frames of the last [`Self::rectify`] call.
/// Both matchers then run on the rectified frames, and
/// [`disparity_to_depth_map`] turns their disparities into depth in the
/// rectified left camera.
#[derive(Clone, Debug)]
pub struct RectifiedStereo {
    rectification: StereoRectification,
    maps: (UndistortRemap, UndistortRemap),
    left: Vec<u8>,
    right: Vec<u8>,
}

impl RectifiedStereo {
    /// The rectification of `model` for frames of `image_size` `(width,
    /// height)`; `None` when [`stereo_rectify`] has none. Only side-by-side
    /// pairs (disparity along rows) suit the matchers.
    pub fn new(
        model: &StereoCameraModel,
        image_size: (u32, u32),
        config: StereoRectifyConfig,
    ) -> Option<Self> {
        let rectification = stereo_rectify(model, image_size, config)?;
        if rectification.vertical {
            return None;
        }
        let maps = stereo_rectify_maps(model, &rectification)?;
        Some(Self {
            rectification,
            maps,
            left: Vec::new(),
            right: Vec::new(),
        })
    }

    pub fn rectification(&self) -> &StereoRectification {
        &self.rectification
    }

    /// Rectified frame size `(width, height)`.
    pub fn size(&self) -> (usize, usize) {
        let (w, h) = self.rectification.size;
        (w as usize, h as usize)
    }

    /// Rectifies one pair of frames (bilinear, black outside the source);
    /// the results are [`Self::left`] and [`Self::right`].
    pub fn rectify(&mut self, left: BorrowedLuma<'_>, right: BorrowedLuma<'_>) {
        remap_bilinear(left, &self.maps.0, 0, &mut self.left);
        remap_bilinear(right, &self.maps.1, 0, &mut self.right);
    }

    /// The rectified left frame of the last [`Self::rectify`].
    pub fn left(&self) -> EidosResult<BorrowedLuma<'_>> {
        let (w, h) = self.size();
        BorrowedLuma::tight_grey(&self.left, w, h)
    }

    /// The rectified right frame of the last [`Self::rectify`].
    pub fn right(&self) -> EidosResult<BorrowedLuma<'_>> {
        let (w, h) = self.size();
        BorrowedLuma::tight_grey(&self.right, w, h)
    }
}

/// Fixed-point disparities (1/16 pixel, as [`crate::StereoSgbm`] and
/// [`crate::StereoBm`] write them) of the rectified left frame into depth
/// through `rectification.q` (OpenCV's `reprojectImageTo3D`, the `Z`
/// coordinate). Pixels without a disparity (below `min_disparity`, or not
/// positive) or whose point is not in front get none; the others have
/// confidence 1 and one view.
pub fn disparity_to_depth_map(
    disparity: &[i16],
    width: usize,
    height: usize,
    rectification: &StereoRectification,
    min_disparity: i32,
    out: &mut DepthMap,
) -> EidosResult<()> {
    if disparity.len() != width * height {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "disparity map size does not match",
        });
    }
    out.reset(width, height);
    for (i, &d) in disparity.iter().enumerate() {
        let d = i32::from(d);
        if d < min_disparity * DISP_SCALE || d <= 0 {
            continue;
        }
        let (x, y) = ((i % width) as f64, (i / width) as f64);
        let Some(point) = rectification.reproject(x, y, f64::from(d) / f64::from(DISP_SCALE))
        else {
            continue;
        };
        if point.z > 0.0 {
            out.depth[i] = point.z as f32;
            out.confidence[i] = 1.0;
            out.views[i] = 1;
        }
    }
    Ok(())
}
