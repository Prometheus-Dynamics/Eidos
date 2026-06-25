use super::*;
use crate::types::MarkPlane;

const SUZUKI_NO_CONTOUR: u32 = u32::MAX;
const CONTOUR_STAGE_EXTERNAL_BACKGROUND_TOTAL: u16 = 1;
const CONTOUR_STAGE_LABEL_SETUP: u16 = 2;
const CONTOUR_STAGE_RASTER_FOLLOW: u16 = 3;
const CONTOUR_STAGE_BACKGROUND_CLEAR: u16 = 4;
const CONTOUR_STAGE_BACKGROUND_SCAN: u16 = 5;

mod background;
mod entry_paths;
mod i16_paths;
mod prepared_u8_paths;
mod u8_paths;

pub(crate) use background::*;
