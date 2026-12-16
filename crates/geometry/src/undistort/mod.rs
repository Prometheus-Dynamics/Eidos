//! Undistortion maps on the existing remap.
//!
//! [`eidos_calibration::UndistortRemap`] holds the source pixel per output
//! pixel as `f32` pairs. [`undistort_remap_plan`] converts it once into a
//! [`PreparedRemapPlan`] of [`PointF`] (the float map the bilinear lanes read
//! directly), and [`undistort_frame`] runs the existing [`Remapper`] on it.
//! Luma and packed colour frames take the same call.

use crate::{
    EidosResult, Interpolation, PointF, PreparedRemapArgs, PreparedRemapPlan, RemapGrid, Remapper,
};
use eidos_calibration::UndistortRemap;
use eidos_core::FrameLease;
use eidos_sampling::BorderMode;

/// The float remap plan for an undistortion map. Converts the map's points
/// once; apply the plan with [`undistort_frame`] or [`Remapper::apply_prepared`]
/// for as many frames as the map serves.
pub fn undistort_remap_plan(map: &UndistortRemap) -> EidosResult<PreparedRemapPlan> {
    let points = map
        .points
        .iter()
        .map(|point| PointF {
            x: point[0],
            y: point[1],
        })
        .collect();
    let grid = RemapGrid::new(map.width, map.height, points)?;
    Ok(PreparedRemapPlan::from_remap_grid(grid))
}

/// Undistorts `src` into `dst` with `plan`, through the existing [`Remapper`]
/// with `interpolation` and [`BorderMode::Clamp`]: source points outside the
/// frame read the nearest edge pixel. `dst` must be the plan's size.
pub fn undistort_frame(
    remapper: &mut Remapper,
    src: &FrameLease,
    dst: &mut FrameLease,
    plan: &PreparedRemapPlan,
    interpolation: Interpolation,
) -> EidosResult<()> {
    remapper.apply_prepared(PreparedRemapArgs {
        src: src.into(),
        dst,
        plan,
        interpolation,
        border: BorderMode::Clamp,
    })
}
