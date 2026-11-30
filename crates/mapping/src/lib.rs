//! The live mapper: one causal estimator of the camera's pose and of a map
//! from fiducial tags and image features.
//!
//! Use it per frame:
//!
//! ```text
//! let mut mapper = LiveMapper::new(MapperConfig::new(tag_m, w, h), CameraSetup::Known(cal));
//! for frame in frames {
//!     let out = mapper.process(FrameInput::new(t_ns, &frame).with_previous(&last))?;
//!     // out.status, out.pose, out.delta
//! }
//! let snapshot = mapper.snapshot();
//! ```
//!
//! The mapper is single-threaded and owns all its state; the caller owns the
//! frames and decides when to snapshot. See `api` for the frame conventions.

#[cfg(test)]
mod accel;
mod api;
mod calibrate;
mod guided;
mod held;
mod mapfile;
mod mapper;

pub use api::*;
pub use calibrate::{CalibrationConfig, CalibrationStep, TagCalibrator, ViewDiversity};
#[doc(hidden)]
pub use guided::{GuidedReference, GuidedTemplate, guided_align, guided_template};
pub use held::{FrameHolder, MapFrame, MapFrameRead};
pub use mapfile::{
    Covariance6, DESCRIPTOR_BYTES, FileKeyframe, FilePoint, FileTag, MAP_FILE_MAGIC,
    MAP_FILE_VERSION, MapFile,
};
pub use mapper::{LiveMapper, MapRun, OnlineRun, TrajectoryRecord};
