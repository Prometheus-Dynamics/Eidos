use super::*;
use eidos_core::CvBackendKind;
#[allow(unused_imports)]
use eidos_core::prelude::*;

mod cell_mean;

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

pub fn sample_grid_luma_centers_into(
    border: BorderMode,
    src: &LumaRows<'_>,
    source: SampleSize,
    grid: GridSampler,
    interpolation: InterpolationKernel,
    dst: &mut [u8],
) -> EidosResult<()> {
    sample_grid_luma_centers_routed(border, src, source, grid, interpolation, dst).map(|_| ())
}

/// [`sample_grid_luma_centers_into`], returning the backend that wrote the
/// samples: Clamp bilinear grids sample on the vector lanes where
/// [`sample_bilinear_clamp_luma`] can.
pub(crate) fn sample_grid_luma_centers_routed(
    border: BorderMode,
    src: &LumaRows<'_>,
    source: SampleSize,
    grid: GridSampler,
    interpolation: InterpolationKernel,
    dst: &mut [u8],
) -> EidosResult<CvBackendKind> {
    validate_grid_sampler(grid)?;
    let count = grid.cells_x * grid.cells_y;
    if dst.len() != count {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "grid luma output length must match grid cell count",
        });
    }
    match interpolation {
        InterpolationKernel::Nearest => {
            for y in 0..grid.cells_y {
                let cy = grid.origin.y + (y as f32 + 0.5) * grid.step_y;
                for x in 0..grid.cells_x {
                    let cx = grid.origin.x + (x as f32 + 0.5) * grid.step_x;
                    dst[y * grid.cells_x + x] =
                        sample_luma_nearest(border, src, source, SamplePoint { x: cx, y: cy })?;
                }
            }
            Ok(CvBackendKind::Scalar)
        }
        InterpolationKernel::Bilinear if border == BorderMode::Clamp => {
            let (mut x, mut y) = (0, 0);
            sample_bilinear_clamp_luma(src, source, dst, || {
                let point = SamplePoint {
                    x: grid.origin.x + (x as f32 + 0.5) * grid.step_x,
                    y: grid.origin.y + (y as f32 + 0.5) * grid.step_y,
                };
                x += 1;
                if x == grid.cells_x {
                    (x, y) = (0, y + 1);
                }
                Ok(point)
            })
        }
        InterpolationKernel::Bilinear => {
            for y in 0..grid.cells_y {
                let cy = grid.origin.y + (y as f32 + 0.5) * grid.step_y;
                for x in 0..grid.cells_x {
                    let cx = grid.origin.x + (x as f32 + 0.5) * grid.step_x;
                    dst[y * grid.cells_x + x] =
                        sample_luma_bilinear(border, src, source.width, source.height, cx, cy)?;
                }
            }
            Ok(CvBackendKind::Scalar)
        }
        InterpolationKernel::Bicubic { .. } | InterpolationKernel::Lanczos { .. } => {
            Err(EidosError::IncompatibleFrames {
                reason: "direct grid luma sampling supports nearest and bilinear interpolation",
            })
        }
    }
}

pub fn sample_cell_grid_luma_into(
    mode: CellSamplerMode,
    border: BorderMode,
    src: &LumaRows<'_>,
    source: SampleSize,
    grid: GridSampler,
    cell: SampleSize,
    dst: &mut [u8],
) -> EidosResult<()> {
    let mut column_sums = Vec::new();
    sample_cell_grid_luma_with_scratch(mode, border, src, source, grid, cell, dst, &mut column_sums)
}

/// [`sample_cell_grid_luma_into`] with the caller's scratch row for the
/// column sums, kept between calls so a steady stream of grids allocates
/// nothing. The scratch is only grown by the vector route.
#[allow(clippy::too_many_arguments)]
pub fn sample_cell_grid_luma_with_scratch(
    mode: CellSamplerMode,
    border: BorderMode,
    src: &LumaRows<'_>,
    source: SampleSize,
    grid: GridSampler,
    cell: SampleSize,
    dst: &mut [u8],
    column_sums: &mut Vec<i16>,
) -> EidosResult<()> {
    sample_cell_grid_luma_routed(mode, border, src, source, grid, cell, dst, column_sums)
        .map(|_| ())
}

/// [`sample_cell_grid_luma_into`], returning the kernel backend: the vector
/// column sums or the specialized scalar loop for Clamp means over native
/// luma, generic per-cell sampling otherwise. `column_sums` is the vector
/// route's scratch row, kept by the caller between calls.
pub(crate) fn sample_cell_grid_luma_routed(
    mode: CellSamplerMode,
    border: BorderMode,
    src: &LumaRows<'_>,
    source: SampleSize,
    grid: GridSampler,
    cell: SampleSize,
    dst: &mut [u8],
    column_sums: &mut Vec<i16>,
) -> EidosResult<CvBackendKind> {
    validate_grid_sampler(grid)?;
    validate_patch_size(cell)?;
    let count = grid.cells_x * grid.cells_y;
    if dst.len() != count {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "cell-grid luma output length must match grid cell count",
        });
    }
    if cell_grid_uses_mean_clamp_native(mode, border, src.kind()) {
        if cell_mean::column_sums_apply(source, grid, cell) {
            return cell_mean::sample_cell_grid_mean_clamp_columns(
                src,
                source,
                grid,
                cell,
                dst,
                column_sums,
            );
        }
        sample_cell_grid_luma_mean_clamp_native(src, source, grid, cell, dst)?;
        return Ok(CvBackendKind::ScalarSpecialized);
    }
    for y in 0..grid.cells_y {
        let oy = grid.origin.y + y as f32 * grid.step_y;
        for x in 0..grid.cells_x {
            let ox = grid.origin.x + x as f32 * grid.step_x;
            dst[y * grid.cells_x + x] = sample_cell_luma(
                mode,
                border,
                src,
                source,
                PatchOrigin {
                    x: ox.round() as i32,
                    y: oy.round() as i32,
                },
                cell,
            )?;
        }
    }
    Ok(CvBackendKind::Scalar)
}

pub fn sample_homography_grid_luma_centers_into(
    border: BorderMode,
    src: &LumaRows<'_>,
    source: SampleSize,
    dst_to_src: [[f32; 3]; 3],
    grid: GridSampler,
    interpolation: InterpolationKernel,
    dst: &mut [u8],
) -> EidosResult<()> {
    sample_homography_grid_luma_centers_routed(
        border,
        src,
        source,
        dst_to_src,
        grid,
        interpolation,
        dst,
    )
    .map(|_| ())
}

/// [`sample_homography_grid_luma_centers_into`], returning the backend that
/// wrote the samples: Clamp bilinear grids sample on the vector lanes where
/// [`sample_bilinear_clamp_luma`] can. The points themselves come from the
/// exact fixed-point stepper, whose `f64` quotients have no lane form.
pub(crate) fn sample_homography_grid_luma_centers_routed(
    border: BorderMode,
    src: &LumaRows<'_>,
    source: SampleSize,
    dst_to_src: [[f32; 3]; 3],
    grid: GridSampler,
    interpolation: InterpolationKernel,
    dst: &mut [u8],
) -> EidosResult<CvBackendKind> {
    validate_grid_sampler(grid)?;
    let count = grid.cells_x * grid.cells_y;
    if dst.len() != count {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "homography grid luma output length must match grid cell count",
        });
    }
    let stepper = FixedHomographyGridStepper::new(dst_to_src, grid)?;
    match interpolation {
        InterpolationKernel::Nearest => {
            for y in 0..grid.cells_y {
                let mut row = stepper.row(y);
                for x in 0..grid.cells_x {
                    let point = row.next_point()?;
                    dst[y * grid.cells_x + x] = sample_luma_nearest(border, src, source, point)?;
                }
            }
            Ok(CvBackendKind::Scalar)
        }
        InterpolationKernel::Bilinear if border == BorderMode::Clamp => {
            let (mut row, mut x, mut y) = (stepper.row(0), 0, 0);
            sample_bilinear_clamp_luma(src, source, dst, || {
                if x == grid.cells_x {
                    y += 1;
                    (row, x) = (stepper.row(y), 0);
                }
                x += 1;
                row.next_point()
            })
        }
        InterpolationKernel::Bilinear => {
            for y in 0..grid.cells_y {
                let mut row = stepper.row(y);
                for x in 0..grid.cells_x {
                    let point = row.next_point()?;
                    dst[y * grid.cells_x + x] = sample_luma_bilinear(
                        border,
                        src,
                        source.width,
                        source.height,
                        point.x,
                        point.y,
                    )?;
                }
            }
            Ok(CvBackendKind::Scalar)
        }
        InterpolationKernel::Bicubic { .. } | InterpolationKernel::Lanczos { .. } => {
            Err(EidosError::IncompatibleFrames {
                reason: "homography grid luma sampling supports nearest and bilinear interpolation",
            })
        }
    }
}

pub fn fill_homography_luma_patch_into(
    border: BorderMode,
    src: &LumaRows<'_>,
    source: SampleSize,
    dst_to_src: [[f32; 3]; 3],
    patch: SampleSize,
    dst: &mut [u8],
) -> EidosResult<()> {
    validate_patch_size(patch)?;
    sample_homography_grid_luma_centers_into(
        border,
        src,
        source,
        dst_to_src,
        GridSampler {
            origin: SamplePoint { x: 0.0, y: 0.0 },
            step_x: 1.0,
            step_y: 1.0,
            cells_x: patch.width,
            cells_y: patch.height,
        },
        InterpolationKernel::Bilinear,
        dst,
    )
}

/// Whether [`sample_cell_grid_luma_into`] takes its specialized
/// native-plane Mean/Clamp route rather than per-sample border handling.
pub(crate) fn cell_grid_uses_mean_clamp_native(
    mode: CellSamplerMode,
    border: BorderMode,
    kind: eidos_frame::LumaSourceKind,
) -> bool {
    mode == CellSamplerMode::Mean
        && border == BorderMode::Clamp
        && matches!(
            kind,
            eidos_frame::LumaSourceKind::Native | eidos_frame::LumaSourceKind::Nv12
        )
}

fn sample_cell_grid_luma_mean_clamp_native(
    src: &LumaRows<'_>,
    source: SampleSize,
    grid: GridSampler,
    cell: SampleSize,
    dst: &mut [u8],
) -> EidosResult<()> {
    for y in 0..grid.cells_y {
        let oy = (grid.origin.y + y as f32 * grid.step_y).round() as i32;
        for x in 0..grid.cells_x {
            let ox = (grid.origin.x + x as f32 * grid.step_x).round() as i32;
            let mut sum = 0u32;
            let mut len = 0u32;
            for yy in 0..cell.height {
                let sy = oy
                    .saturating_add(yy as i32)
                    .clamp(0, source.height.saturating_sub(1) as i32)
                    as usize;
                let row = src.row(sy)?;
                let data = row.data();
                if data.len() < source.width {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "native luma row is shorter than source width",
                    });
                }
                if ox >= 0 && ox.saturating_add(cell.width as i32) <= source.width as i32 {
                    let x0 = ox as usize;
                    for value in &data[x0..x0 + cell.width] {
                        sum += u32::from(*value);
                    }
                    len += cell.width as u32;
                } else {
                    for xx in 0..cell.width {
                        let sx = ox
                            .saturating_add(xx as i32)
                            .clamp(0, source.width.saturating_sub(1) as i32)
                            as usize;
                        sum += u32::from(data[sx]);
                        len += 1;
                    }
                }
            }
            dst[y * grid.cells_x + x] = ((sum + len / 2) / len.max(1)).min(255) as u8;
        }
    }
    Ok(())
}

const HOMOGRAPHY_SCALE_BITS: u8 = 16;
const HOMOGRAPHY_SCALE: f32 = (1u32 << HOMOGRAPHY_SCALE_BITS) as f32;

#[derive(Clone, Copy, Debug)]
struct FixedHomographyGridStepper {
    matrix: [[i64; 3]; 3],
    start_x: i64,
    start_y: i64,
    step_y: i64,
    row_step_x: [i128; 3],
}

impl FixedHomographyGridStepper {
    fn new(matrix: [[f32; 3]; 3], grid: GridSampler) -> EidosResult<Self> {
        let mut fixed = [[0i64; 3]; 3];
        for y in 0..3 {
            for x in 0..3 {
                let value = matrix[y][x];
                if !value.is_finite() {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "homography coefficients must be finite",
                    });
                }
                fixed[y][x] = (value * HOMOGRAPHY_SCALE).round() as i64;
            }
        }
        let (first_x, first_y) = (
            grid.origin.x + 0.5 * grid.step_x,
            grid.origin.y + 0.5 * grid.step_y,
        );
        if !first_x.is_finite() || !first_y.is_finite() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "sample coordinates must be finite",
            });
        }
        let start_x = (first_x * HOMOGRAPHY_SCALE).round() as i64;
        let start_y = (first_y * HOMOGRAPHY_SCALE).round() as i64;
        let step_x = (grid.step_x * HOMOGRAPHY_SCALE).round() as i64;
        let step_y = (grid.step_y * HOMOGRAPHY_SCALE).round() as i64;
        Ok(Self {
            matrix: fixed,
            start_x,
            start_y,
            step_y,
            row_step_x: [
                i128::from(fixed[0][0]) * i128::from(step_x),
                i128::from(fixed[1][0]) * i128::from(step_x),
                i128::from(fixed[2][0]) * i128::from(step_x),
            ],
        })
    }

    fn row(self, y: usize) -> FixedHomographyGridRow {
        let yq = self
            .start_y
            .saturating_add((y as i64).saturating_mul(self.step_y));
        FixedHomographyGridRow {
            numerator_x: self.apply_row(0, self.start_x, yq),
            numerator_y: self.apply_row(1, self.start_x, yq),
            denominator: self.apply_row(2, self.start_x, yq),
            step_x: self.row_step_x[0],
            step_y: self.row_step_x[1],
            step_w: self.row_step_x[2],
        }
    }

    fn apply_row(self, row: usize, xq: i64, yq: i64) -> i128 {
        i128::from(self.matrix[row][0]) * i128::from(xq)
            + i128::from(self.matrix[row][1]) * i128::from(yq)
            + i128::from(self.matrix[row][2]) * i128::from(1i64 << HOMOGRAPHY_SCALE_BITS)
    }
}

#[derive(Clone, Copy, Debug)]
struct FixedHomographyGridRow {
    numerator_x: i128,
    numerator_y: i128,
    denominator: i128,
    step_x: i128,
    step_y: i128,
    step_w: i128,
}

impl FixedHomographyGridRow {
    fn next_point(&mut self) -> EidosResult<SamplePoint> {
        if self.denominator == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "homography denominator reached zero",
            });
        }
        let point = SamplePoint {
            x: (self.numerator_x as f64 / self.denominator as f64) as f32,
            y: (self.numerator_y as f64 / self.denominator as f64) as f32,
        };
        self.numerator_x += self.step_x;
        self.numerator_y += self.step_y;
        self.denominator += self.step_w;
        Ok(point)
    }
}

/// The nearest tap of a point, refused like the bilinear sample when the
/// point is not finite.
fn sample_luma_nearest(
    border: BorderMode,
    src: &LumaRows<'_>,
    source: SampleSize,
    point: SamplePoint,
) -> EidosResult<u8> {
    if !point.x.is_finite() || !point.y.is_finite() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "sample coordinates must be finite",
        });
    }
    sample_luma(
        border,
        src,
        source.width,
        source.height,
        point.x.round() as i32,
        point.y.round() as i32,
    )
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
    #[cfg(all(feature = "std", any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        a.mul_add(1.0 - t, b * t)
    }
    #[cfg(not(all(feature = "std", any(target_arch = "x86_64", target_arch = "aarch64"))))]
    {
        a * (1.0 - t) + b * t
    }
}
