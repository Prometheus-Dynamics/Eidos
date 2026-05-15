use super::*;
pub fn sample_grid_cell_centers(grid: GridSampler) -> EidosResult<Vec<SamplePoint>> {
    validate_grid_sampler(grid)?;
    let mut points = Vec::with_capacity(grid.cells_x * grid.cells_y);
    sample_grid_cell_centers_into(grid, &mut points)?;
    Ok(points)
}

pub fn sample_grid_cell_centers_into(
    grid: GridSampler,
    points: &mut Vec<SamplePoint>,
) -> EidosResult<()> {
    validate_grid_sampler(grid)?;
    points.clear();
    let count = grid.cells_x * grid.cells_y;
    if points.capacity() < count {
        points.reserve(count);
    }
    for y in 0..grid.cells_y {
        for x in 0..grid.cells_x {
            points.push(SamplePoint {
                x: grid.origin.x + (x as f32 + 0.5) * grid.step_x,
                y: grid.origin.y + (y as f32 + 0.5) * grid.step_y,
            });
        }
    }
    Ok(())
}

fn validate_grid_sampler(grid: GridSampler) -> EidosResult<()> {
    if grid.cells_x == 0
        || grid.cells_y == 0
        || !grid.step_x.is_finite()
        || !grid.step_y.is_finite()
    {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "grid sampler dimensions and steps must be valid",
        });
    }
    grid.cells_x
        .checked_mul(grid.cells_y)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "grid sampler point count overflowed",
        })?;
    Ok(())
}

pub(super) fn validate_patch_size(size: SampleSize) -> EidosResult<()> {
    if size.width == 0 || size.height == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "patch width and height must be non-zero",
        });
    }
    size.width
        .checked_mul(size.height)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "patch pixel count overflowed",
        })?;
    Ok(())
}

pub(super) fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a.mul_add(1.0 - t, b * t)
}
