use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::Path,
    str::FromStr,
};

#[cfg(feature = "json")]
use eidos_core::PlaneLayout;
use eidos_core::prelude::*;
use eidos_core::{
    BufferSize, ColorRange, ColorSpace, CvBackendKind, CvDimensions, CvEventKind, CvOperationId,
    CvOperationMetrics, CvOutputStorage, CvParallelismKind, CvPathKind, EidosError, FourCc,
    FrameEntry, FrameLease, FramePool, MediaFormat, OperationContext, RasterRole, Resolution,
    layouts_from_slice, plane_layout_with_stride,
};
use eidos_frame::{FrameFormatClass, LumaPolicy, roi_view_ref, visible_row_bytes};

pub mod catalog;
mod types;
pub use types::*;
mod reports;
pub use reports::*;
mod bundles;
pub use bundles::*;
mod pnm;
pub use pnm::*;
#[cfg(feature = "png")]
mod png;
#[cfg(feature = "png")]
pub use png::{decode_png, encode_png, read_png, write_png};
#[cfg(feature = "jpeg")]
mod jpeg;
#[cfg(feature = "jpeg")]
pub use jpeg::{decode_jpeg, read_jpeg};

#[cfg(test)]
mod tests;
