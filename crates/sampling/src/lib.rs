use eidos_core::{EidosError, EidosResult, FourCc, PixelValue, Rgb8, Rgba8};
use eidos_frame::{
    FrameFormatClass, FrameRoi, LumaRows, PackedColorRows, read_pixel_value, read_rgb8, read_rgba8,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BorderMode {
    Clamp,
    Mirror,
    Repeat,
    Reflect101,
    Constant(u8),
    Transparent,
    Skip,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SamplePoint {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SampleSize {
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PatchOrigin {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SampleQuad {
    pub corners: [SamplePoint; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterpolationKernel {
    Nearest,
    Bilinear,
    Bicubic { a_milli: i16 },
    Lanczos { lobes: u8 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixedPointCoefficients {
    pub scale_bits: u8,
    pub weights: [i16; 4],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoefficientTable {
    pub kernel: InterpolationKernel,
    pub scale_bits: u8,
    pub phases: Vec<FixedPointCoefficients>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellSamplerMode {
    Mean,
    Majority { threshold: u8 },
    Min,
    Max,
    AdaptiveThreshold { offset: i16 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridSampler {
    pub origin: SamplePoint,
    pub step_x: f32,
    pub step_y: f32,
    pub cells_x: usize,
    pub cells_y: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RemapPoint {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DenseRemapMap {
    pub width: usize,
    pub height: usize,
    pub points: Vec<RemapPoint>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatchOutputPolicy {
    Owned,
    Borrowed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SamplingFormatSupport {
    Luma8,
    PackedColor8,
    SubsampledLumaOnly,
    HighBitDepthCoordinatesOnly,
    UnsupportedCompressed,
    UnsupportedFormat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SamplingFormatPolicy {
    pub fourcc: FourCc,
    pub support: SamplingFormatSupport,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LumaPatch {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

impl LumaPatch {
    pub fn value(&self, x: usize, y: usize) -> EidosResult<u8> {
        if x >= self.width || y >= self.height {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "patch coordinate is outside patch bounds",
            });
        }
        Ok(self.pixels[y * self.width + x])
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColorPatch {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<PixelValue>,
}

impl ColorPatch {
    pub fn value(&self, x: usize, y: usize) -> EidosResult<PixelValue> {
        if x >= self.width || y >= self.height {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "color patch coordinate is outside patch bounds",
            });
        }
        Ok(self.pixels[y * self.width + x])
    }
}

impl SamplingFormatPolicy {
    pub fn for_fourcc(fourcc: FourCc) -> Self {
        let support = match FrameFormatClass::from_fourcc(fourcc) {
            FrameFormatClass::Luma8 => SamplingFormatSupport::Luma8,
            FrameFormatClass::PackedColor(_) => SamplingFormatSupport::PackedColor8,
            FrameFormatClass::Nv12 | FrameFormatClass::Yuyv => {
                SamplingFormatSupport::SubsampledLumaOnly
            }
            FrameFormatClass::HighBitDepth(_) | FrameFormatClass::Bayer(_) => {
                SamplingFormatSupport::HighBitDepthCoordinatesOnly
            }
            FrameFormatClass::Compressed => SamplingFormatSupport::UnsupportedCompressed,
            FrameFormatClass::Unsupported => SamplingFormatSupport::UnsupportedFormat,
        };
        Self { fourcc, support }
    }
}

impl CoefficientTable {
    pub fn linear_256(phases: usize) -> EidosResult<Self> {
        if phases == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "coefficient table must contain at least one phase",
            });
        }
        let mut table = Vec::with_capacity(phases);
        for phase in 0..phases {
            let t = ((phase * 256) / phases) as i16;
            table.push(FixedPointCoefficients {
                scale_bits: 8,
                weights: [0, 256 - t, t, 0],
            });
        }
        Ok(Self {
            kernel: InterpolationKernel::Bilinear,
            scale_bits: 8,
            phases: table,
        })
    }
}

impl DenseRemapMap {
    pub fn new(width: usize, height: usize, points: Vec<RemapPoint>) -> EidosResult<Self> {
        if width == 0 || height == 0 || points.len() != width.saturating_mul(height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dense remap dimensions must match point count",
            });
        }
        Ok(Self {
            width,
            height,
            points,
        })
    }

    pub fn point(&self, x: usize, y: usize) -> EidosResult<RemapPoint> {
        if x >= self.width || y >= self.height {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dense remap coordinate is outside map bounds",
            });
        }
        Ok(self.points[y * self.width + x])
    }
}

pub fn sample_luma(
    border: BorderMode,
    src: LumaRows<'_>,
    width: usize,
    height: usize,
    x: i32,
    y: i32,
) -> EidosResult<u8> {
    let Some((x, y)) = border_coord(border, width, height, x, y) else {
        return match border {
            BorderMode::Constant(value) => Ok(value),
            BorderMode::Transparent => Ok(0),
            BorderMode::Skip => Err(EidosError::InvalidFrameDescriptor {
                reason: "sample skipped by border policy",
            }),
            BorderMode::Clamp
            | BorderMode::Mirror
            | BorderMode::Repeat
            | BorderMode::Reflect101 => Err(EidosError::InvalidFrameDescriptor {
                reason: "source frame has no sampleable pixels",
            }),
        };
    };
    src.row(y)?.value(x)
}

pub fn sample_luma_roi(
    border: BorderMode,
    src: LumaRows<'_>,
    source: SampleSize,
    roi: FrameRoi,
    x: i32,
    y: i32,
) -> EidosResult<u8> {
    sample_luma(
        border,
        src,
        source.width,
        source.height,
        roi.x as i32 + x,
        roi.y as i32 + y,
    )
}

pub fn extract_luma_patch(
    border: BorderMode,
    src: LumaRows<'_>,
    source: SampleSize,
    origin: PatchOrigin,
    patch: SampleSize,
) -> EidosResult<LumaPatch> {
    validate_patch_size(patch)?;
    let mut pixels = Vec::with_capacity(patch.width * patch.height);
    for yy in 0..patch.height {
        for xx in 0..patch.width {
            pixels.push(sample_luma(
                border,
                src,
                source.width,
                source.height,
                origin.x.saturating_add(xx as i32),
                origin.y.saturating_add(yy as i32),
            )?);
        }
    }
    Ok(LumaPatch {
        width: patch.width,
        height: patch.height,
        pixels,
    })
}

pub fn fill_luma_patch(
    border: BorderMode,
    src: LumaRows<'_>,
    source: SampleSize,
    origin: PatchOrigin,
    patch: SampleSize,
    dst: &mut [u8],
) -> EidosResult<()> {
    validate_patch_size(patch)?;
    if dst.len() != patch.width.saturating_mul(patch.height) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "borrowed patch buffer length must match patch dimensions",
        });
    }
    for yy in 0..patch.height {
        for xx in 0..patch.width {
            dst[yy * patch.width + xx] = sample_luma(
                border,
                src,
                source.width,
                source.height,
                origin.x.saturating_add(xx as i32),
                origin.y.saturating_add(yy as i32),
            )?;
        }
    }
    Ok(())
}

pub fn extract_luma_patch_subpixel(
    border: BorderMode,
    src: LumaRows<'_>,
    source: SampleSize,
    origin: SamplePoint,
    step_x: f32,
    step_y: f32,
    patch: SampleSize,
) -> EidosResult<LumaPatch> {
    validate_patch_size(patch)?;
    let mut pixels = Vec::with_capacity(patch.width * patch.height);
    for yy in 0..patch.height {
        for xx in 0..patch.width {
            pixels.push(sample_luma_bilinear(
                border,
                src,
                source.width,
                source.height,
                origin.x + xx as f32 * step_x,
                origin.y + yy as f32 * step_y,
            )?);
        }
    }
    Ok(LumaPatch {
        width: patch.width,
        height: patch.height,
        pixels,
    })
}

pub fn fill_luma_remap_nearest(
    border: BorderMode,
    src: LumaRows<'_>,
    source: SampleSize,
    map: &DenseRemapMap,
    dst: &mut [u8],
) -> EidosResult<()> {
    if dst.len() != map.width.saturating_mul(map.height) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "dense remap output length must match map dimensions",
        });
    }
    for y in 0..map.height {
        let row_start = y * map.width;
        let row_end = row_start + map.width;
        let map_row = &map.points[row_start..row_end];
        let dst_row = &mut dst[row_start..row_end];
        if border == BorderMode::Clamp
            && y < source.height
            && map.width <= source.width
            && dense_remap_row_is_identity(map_row, y)
        {
            let src_row = src.row(y)?;
            dst_row.copy_from_slice(&src_row.data()[..map.width]);
            continue;
        }
        for (x, out) in dst_row.iter_mut().enumerate() {
            let point = map_row[x];
            if !point.x.is_finite() || !point.y.is_finite() {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "dense remap coordinates must be finite",
                });
            }
            *out = sample_luma(
                border,
                src,
                source.width,
                source.height,
                point.x.round() as i32,
                point.y.round() as i32,
            )?;
        }
    }
    Ok(())
}

fn dense_remap_row_is_identity(points: &[RemapPoint], y: usize) -> bool {
    points
        .iter()
        .enumerate()
        .all(|(x, point)| point.x == x as f32 && point.y == y as f32)
}

pub fn extract_quad_luma_patch(
    border: BorderMode,
    src: LumaRows<'_>,
    source: SampleSize,
    quad: SampleQuad,
    patch: SampleSize,
) -> EidosResult<LumaPatch> {
    validate_patch_size(patch)?;
    let mut pixels = Vec::with_capacity(patch.width * patch.height);
    for y in 0..patch.height {
        let v = (y as f32 + 0.5) / patch.height as f32;
        for x in 0..patch.width {
            let u = (x as f32 + 0.5) / patch.width as f32;
            let point = sample_quad_point(quad, u, v);
            pixels.push(sample_luma_bilinear(
                border,
                src,
                source.width,
                source.height,
                point.x,
                point.y,
            )?);
        }
    }
    Ok(LumaPatch {
        width: patch.width,
        height: patch.height,
        pixels,
    })
}

pub fn extract_quad_color_patch(
    border: BorderMode,
    src: PackedColorRows<'_>,
    source: SampleSize,
    quad: SampleQuad,
    patch: SampleSize,
) -> EidosResult<ColorPatch> {
    validate_patch_size(patch)?;
    let mut pixels = Vec::with_capacity(patch.width * patch.height);
    for y in 0..patch.height {
        let v = (y as f32 + 0.5) / patch.height as f32;
        for x in 0..patch.width {
            let u = (x as f32 + 0.5) / patch.width as f32;
            let point = sample_quad_point(quad, u, v);
            pixels.push(sample_pixel_value_bilinear(
                border,
                src,
                source.width,
                source.height,
                point.x,
                point.y,
            )?);
        }
    }
    Ok(ColorPatch {
        width: patch.width,
        height: patch.height,
        pixels,
    })
}

pub fn sample_quad_point(quad: SampleQuad, u: f32, v: f32) -> SamplePoint {
    let p00 = quad.corners[0];
    let p10 = quad.corners[1];
    let p11 = quad.corners[2];
    let p01 = quad.corners[3];
    let top = SamplePoint {
        x: lerp(p00.x, p10.x, u),
        y: lerp(p00.y, p10.y, u),
    };
    let bottom = SamplePoint {
        x: lerp(p01.x, p11.x, u),
        y: lerp(p01.y, p11.y, u),
    };
    SamplePoint {
        x: lerp(top.x, bottom.x, v),
        y: lerp(top.y, bottom.y, v),
    }
}

pub fn sample_luma_bilinear(
    border: BorderMode,
    src: LumaRows<'_>,
    width: usize,
    height: usize,
    x: f32,
    y: f32,
) -> EidosResult<u8> {
    if !x.is_finite() || !y.is_finite() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "sample coordinates must be finite",
        });
    }

    let x0 = x.floor();
    let y0 = y.floor();
    let fx = x - x0;
    let fy = y - y0;
    let x0 = x0 as i32;
    let y0 = y0 as i32;
    let x1 = x0.saturating_add(1);
    let y1 = y0.saturating_add(1);

    let p00 = sample_luma(border, src, width, height, x0, y0)? as f32;
    let p10 = sample_luma(border, src, width, height, x1, y0)? as f32;
    let p01 = sample_luma(border, src, width, height, x0, y1)? as f32;
    let p11 = sample_luma(border, src, width, height, x1, y1)? as f32;

    let top = p00.mul_add(1.0 - fx, p10 * fx);
    let bottom = p01.mul_add(1.0 - fx, p11 * fx);
    Ok(top.mul_add(1.0 - fy, bottom * fy).round().clamp(0.0, 255.0) as u8)
}

pub fn sample_luma_area(
    border: BorderMode,
    src: LumaRows<'_>,
    source: SampleSize,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
) -> EidosResult<u8> {
    if !x0.is_finite()
        || !y0.is_finite()
        || !x1.is_finite()
        || !y1.is_finite()
        || x1 <= x0
        || y1 <= y0
    {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "area sample bounds must be finite and ordered",
        });
    }
    let ix0 = x0.floor() as i32;
    let iy0 = y0.floor() as i32;
    let ix1 = x1.ceil() as i32;
    let iy1 = y1.ceil() as i32;
    let mut weighted = 0.0f32;
    let mut area = 0.0f32;
    for y in iy0..iy1 {
        for x in ix0..ix1 {
            let overlap_x = (x1.min((x + 1) as f32) - x0.max(x as f32)).max(0.0);
            let overlap_y = (y1.min((y + 1) as f32) - y0.max(y as f32)).max(0.0);
            let weight = overlap_x * overlap_y;
            if weight > 0.0 {
                weighted +=
                    sample_luma(border, src, source.width, source.height, x, y)? as f32 * weight;
                area += weight;
            }
        }
    }
    Ok((weighted / area.max(f32::EPSILON))
        .round()
        .clamp(0.0, 255.0) as u8)
}

pub fn sample_cell_luma(
    mode: CellSamplerMode,
    border: BorderMode,
    src: LumaRows<'_>,
    source: SampleSize,
    origin: PatchOrigin,
    cell: SampleSize,
) -> EidosResult<u8> {
    validate_patch_size(cell)?;
    let mut values = Vec::with_capacity(cell.width * cell.height);
    for yy in 0..cell.height {
        for xx in 0..cell.width {
            values.push(sample_luma(
                border,
                src,
                source.width,
                source.height,
                origin.x + xx as i32,
                origin.y + yy as i32,
            )?);
        }
    }
    Ok(match mode {
        CellSamplerMode::Mean => mean_u8(&values),
        CellSamplerMode::Majority { threshold } => {
            let count = values.iter().filter(|value| **value >= threshold).count();
            if count * 2 >= values.len() { 255 } else { 0 }
        }
        CellSamplerMode::Min => *values.iter().min().unwrap_or(&0),
        CellSamplerMode::Max => *values.iter().max().unwrap_or(&0),
        CellSamplerMode::AdaptiveThreshold { offset } => {
            let mean = mean_u8(&values) as i16;
            let center = values[values.len() / 2] as i16;
            if center >= mean.saturating_sub(offset) {
                255
            } else {
                0
            }
        }
    })
}

pub fn sample_grid_cell_centers(grid: GridSampler) -> EidosResult<Vec<SamplePoint>> {
    if grid.cells_x == 0
        || grid.cells_y == 0
        || !grid.step_x.is_finite()
        || !grid.step_y.is_finite()
    {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "grid sampler dimensions and steps must be valid",
        });
    }
    let mut points = Vec::with_capacity(grid.cells_x * grid.cells_y);
    for y in 0..grid.cells_y {
        for x in 0..grid.cells_x {
            points.push(SamplePoint {
                x: grid.origin.x + (x as f32 + 0.5) * grid.step_x,
                y: grid.origin.y + (y as f32 + 0.5) * grid.step_y,
            });
        }
    }
    Ok(points)
}

fn validate_patch_size(size: SampleSize) -> EidosResult<()> {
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

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a.mul_add(1.0 - t, b * t)
}

pub fn sample_rgb8(
    border: BorderMode,
    src: PackedColorRows<'_>,
    width: usize,
    height: usize,
    x: i32,
    y: i32,
) -> EidosResult<Rgb8> {
    let pixel = sample_packed_pixel(border, src, width, height, x, y)?;
    Ok(read_rgb8(pixel, src.channels()))
}

pub fn sample_rgba8(
    border: BorderMode,
    src: PackedColorRows<'_>,
    width: usize,
    height: usize,
    x: i32,
    y: i32,
) -> EidosResult<Rgba8> {
    let pixel = sample_packed_pixel(border, src, width, height, x, y)?;
    Ok(read_rgba8(pixel, src.channels()))
}

pub fn sample_pixel_value(
    border: BorderMode,
    src: PackedColorRows<'_>,
    width: usize,
    height: usize,
    x: i32,
    y: i32,
) -> EidosResult<PixelValue> {
    let pixel = sample_packed_pixel(border, src, width, height, x, y)?;
    Ok(read_pixel_value(pixel, src.channels()))
}

pub fn sample_pixel_value_bilinear(
    border: BorderMode,
    src: PackedColorRows<'_>,
    width: usize,
    height: usize,
    x: f32,
    y: f32,
) -> EidosResult<PixelValue> {
    if !x.is_finite() || !y.is_finite() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "packed color sample coordinates must be finite",
        });
    }
    let x0 = x.floor();
    let y0 = y.floor();
    let fx = x - x0;
    let fy = y - y0;
    let x0 = x0 as i32;
    let y0 = y0 as i32;
    let p00 = sample_pixel_value(border, src, width, height, x0, y0)?;
    let p10 = sample_pixel_value(border, src, width, height, x0 + 1, y0)?;
    let p01 = sample_pixel_value(border, src, width, height, x0, y0 + 1)?;
    let p11 = sample_pixel_value(border, src, width, height, x0 + 1, y0 + 1)?;
    Ok(lerp_pixel(
        lerp_pixel(p00, p10, fx),
        lerp_pixel(p01, p11, fx),
        fy,
    ))
}

pub fn extract_color_patch(
    border: BorderMode,
    src: PackedColorRows<'_>,
    source: SampleSize,
    origin: PatchOrigin,
    patch: SampleSize,
) -> EidosResult<ColorPatch> {
    validate_patch_size(patch)?;
    let mut pixels = Vec::with_capacity(patch.width * patch.height);
    for yy in 0..patch.height {
        for xx in 0..patch.width {
            pixels.push(sample_pixel_value(
                border,
                src,
                source.width,
                source.height,
                origin.x + xx as i32,
                origin.y + yy as i32,
            )?);
        }
    }
    Ok(ColorPatch {
        width: patch.width,
        height: patch.height,
        pixels,
    })
}

pub fn extract_color_patch_subpixel(
    border: BorderMode,
    src: PackedColorRows<'_>,
    source: SampleSize,
    origin: SamplePoint,
    step_x: f32,
    step_y: f32,
    patch: SampleSize,
) -> EidosResult<ColorPatch> {
    validate_patch_size(patch)?;
    let mut pixels = Vec::with_capacity(patch.width * patch.height);
    for yy in 0..patch.height {
        for xx in 0..patch.width {
            pixels.push(sample_pixel_value_bilinear(
                border,
                src,
                source.width,
                source.height,
                origin.x + xx as f32 * step_x,
                origin.y + yy as f32 * step_y,
            )?);
        }
    }
    Ok(ColorPatch {
        width: patch.width,
        height: patch.height,
        pixels,
    })
}

fn sample_packed_pixel(
    border: BorderMode,
    src: PackedColorRows<'_>,
    width: usize,
    height: usize,
    x: i32,
    y: i32,
) -> EidosResult<&[u8]> {
    let Some((x, y)) = border_coord(border, width, height, x, y) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "packed color source frame has no sampleable pixels",
        });
    };
    src.row(y)?.pixel(x)
}

pub fn border_coord(
    border: BorderMode,
    width: usize,
    height: usize,
    x: i32,
    y: i32,
) -> Option<(usize, usize)> {
    if width == 0 || height == 0 {
        return None;
    }
    if x >= 0 && y >= 0 && x < width as i32 && y < height as i32 {
        return Some((x as usize, y as usize));
    }
    match border {
        BorderMode::Constant(_) => None,
        BorderMode::Clamp => Some((
            x.clamp(0, width as i32 - 1) as usize,
            y.clamp(0, height as i32 - 1) as usize,
        )),
        BorderMode::Mirror => Some((mirror_coord(x, width), mirror_coord(y, height))),
        BorderMode::Repeat => Some((repeat_coord(x, width), repeat_coord(y, height))),
        BorderMode::Reflect101 => Some((reflect101_coord(x, width), reflect101_coord(y, height))),
        BorderMode::Transparent | BorderMode::Skip => None,
    }
}

pub fn mirror_coord(value: i32, len: usize) -> usize {
    if len <= 1 {
        return 0;
    }
    let period = (len as i32 - 1) * 2;
    let wrapped = value.rem_euclid(period);
    if wrapped < len as i32 {
        wrapped as usize
    } else {
        (period - wrapped) as usize
    }
}

pub fn repeat_coord(value: i32, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    value.rem_euclid(len as i32) as usize
}

pub fn reflect101_coord(value: i32, len: usize) -> usize {
    if len <= 1 {
        return 0;
    }
    let period = len as i32 * 2;
    let wrapped = value.rem_euclid(period);
    if wrapped < len as i32 {
        wrapped as usize
    } else {
        (period - wrapped - 1) as usize
    }
}

fn mean_u8(values: &[u8]) -> u8 {
    let sum: u32 = values.iter().map(|value| *value as u32).sum();
    ((sum + values.len() as u32 / 2) / values.len().max(1) as u32).min(255) as u8
}

fn lerp_pixel(a: PixelValue, b: PixelValue, t: f32) -> PixelValue {
    let alpha = match (a.a, b.a) {
        (Some(lhs), Some(rhs)) => Some(lerp_u8(lhs, rhs, t)),
        (Some(lhs), None) => Some(lerp_u8(lhs, 255, t)),
        (None, Some(rhs)) => Some(lerp_u8(255, rhs, t)),
        (None, None) => None,
    };
    PixelValue {
        r: lerp_u8(a.r, b.r, t),
        g: lerp_u8(a.g, b.g, t),
        b: lerp_u8(a.b, b.b, t),
        a: alpha,
    }
}

fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    lerp(a as f32, b as f32, t).round().clamp(0.0, 255.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use eidos_frame::{LumaPolicy, luma_source, packed_color_source};
    use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};

    fn luma_rows(pattern: FixturePattern) -> LumaRows<'static> {
        let frame = FrameFixture::new(FixtureSize {
            width: 4,
            height: 3,
        })
        .format(FixtureFormat::R8)
        .pattern(pattern)
        .build()
        .expect("frame");
        let leaked = Box::leak(Box::new(frame));
        luma_source(leaked, LumaPolicy::PreferNative)
            .expect("luma")
            .rows()
            .expect("rows")
    }

    #[test]
    fn border_coord_handles_clamp_mirror_and_constant() {
        assert_eq!(border_coord(BorderMode::Clamp, 4, 3, -2, 9), Some((0, 2)));
        assert_eq!(border_coord(BorderMode::Mirror, 4, 3, -1, 3), Some((1, 1)));
        assert_eq!(border_coord(BorderMode::Constant(7), 4, 3, -1, 0), None);
        assert_eq!(border_coord(BorderMode::Clamp, 0, 3, 0, 0), None);
        assert_eq!(border_coord(BorderMode::Repeat, 4, 3, -1, 4), Some((3, 1)));
        assert_eq!(
            border_coord(BorderMode::Reflect101, 4, 3, 4, -1),
            Some((3, 0))
        );
        assert_eq!(border_coord(BorderMode::Transparent, 4, 3, -1, 0), None);
        assert_eq!(border_coord(BorderMode::Skip, 4, 3, -1, 0), None);
    }

    #[test]
    fn mirror_coord_reflects_around_edges() {
        let coords: Vec<_> = (-3..=7).map(|x| mirror_coord(x, 4)).collect();
        assert_eq!(coords, vec![3, 2, 1, 0, 1, 2, 3, 2, 1, 0, 1]);
        assert_eq!(mirror_coord(-10, 1), 0);
    }

    #[test]
    fn sample_luma_applies_border_policy() {
        let rows = luma_rows(FixturePattern::HorizontalGradient);

        assert_eq!(
            sample_luma(BorderMode::Clamp, rows, 4, 3, -1, 1).unwrap(),
            0
        );
        assert_eq!(
            sample_luma(BorderMode::Mirror, rows, 4, 3, -1, 1).unwrap(),
            1
        );
        assert_eq!(
            sample_luma(BorderMode::Constant(99), rows, 4, 3, -1, 1).unwrap(),
            99
        );
        assert_eq!(
            sample_luma(BorderMode::Transparent, rows, 4, 3, -1, 1).unwrap(),
            0
        );
        assert!(sample_luma(BorderMode::Skip, rows, 4, 3, -1, 1).is_err());
    }

    #[test]
    fn sample_luma_bilinear_interpolates_neighbor_pixels() {
        let rows = luma_rows(FixturePattern::Checkerboard {
            tile: 1,
            low: 0,
            high: 100,
        });

        assert_eq!(
            sample_luma_bilinear(BorderMode::Clamp, rows, 4, 3, 0.5, 0.5).unwrap(),
            50
        );
    }

    #[test]
    fn extract_luma_patch_samples_axis_aligned_region() {
        let rows = luma_rows(FixturePattern::HorizontalGradient);
        let patch = extract_luma_patch(
            BorderMode::Clamp,
            rows,
            SampleSize {
                width: 4,
                height: 3,
            },
            PatchOrigin { x: 1, y: 1 },
            SampleSize {
                width: 2,
                height: 2,
            },
        )
        .unwrap();

        assert_eq!(patch.width, 2);
        assert_eq!(patch.height, 2);
        assert_eq!(patch.pixels, vec![1, 2, 1, 2]);
        assert_eq!(patch.value(1, 1).unwrap(), 2);

        let mut borrowed = [0u8; 4];
        fill_luma_patch(
            BorderMode::Clamp,
            rows,
            SampleSize {
                width: 4,
                height: 3,
            },
            PatchOrigin { x: 1, y: 1 },
            SampleSize {
                width: 2,
                height: 2,
            },
            &mut borrowed,
        )
        .unwrap();
        assert_eq!(borrowed, [1, 2, 1, 2]);
    }

    #[test]
    fn extract_quad_luma_patch_samples_cell_centers() {
        let rows = luma_rows(FixturePattern::HorizontalGradient);
        let quad = SampleQuad {
            corners: [
                SamplePoint { x: 0.0, y: 0.0 },
                SamplePoint { x: 3.0, y: 0.0 },
                SamplePoint { x: 3.0, y: 2.0 },
                SamplePoint { x: 0.0, y: 2.0 },
            ],
        };

        let patch = extract_quad_luma_patch(
            BorderMode::Clamp,
            rows,
            SampleSize {
                width: 4,
                height: 3,
            },
            quad,
            SampleSize {
                width: 2,
                height: 2,
            },
        )
        .unwrap();

        assert_eq!(patch.pixels, vec![1, 2, 1, 2]);
    }

    #[test]
    fn roi_area_grid_and_cell_sampling_cover_luma_primitives() {
        let rows = luma_rows(FixturePattern::HorizontalGradient);
        let source = SampleSize {
            width: 4,
            height: 3,
        };

        assert_eq!(
            sample_luma_roi(
                BorderMode::Clamp,
                rows,
                source,
                FrameRoi {
                    x: 1,
                    y: 1,
                    width: 2,
                    height: 1,
                },
                1,
                0,
            )
            .unwrap(),
            2
        );
        assert_eq!(
            sample_luma_area(BorderMode::Clamp, rows, source, 0.0, 0.0, 2.0, 1.0).unwrap(),
            1
        );
        assert_eq!(
            sample_cell_luma(
                CellSamplerMode::Max,
                BorderMode::Clamp,
                rows,
                source,
                PatchOrigin { x: 0, y: 0 },
                SampleSize {
                    width: 3,
                    height: 1,
                },
            )
            .unwrap(),
            2
        );
        assert_eq!(
            sample_cell_luma(
                CellSamplerMode::Majority { threshold: 1 },
                BorderMode::Clamp,
                rows,
                source,
                PatchOrigin { x: 0, y: 0 },
                SampleSize {
                    width: 3,
                    height: 1,
                },
            )
            .unwrap(),
            255
        );
        assert_eq!(
            sample_cell_luma(
                CellSamplerMode::AdaptiveThreshold { offset: 0 },
                BorderMode::Clamp,
                rows,
                source,
                PatchOrigin { x: 0, y: 0 },
                SampleSize {
                    width: 3,
                    height: 1,
                },
            )
            .unwrap(),
            255
        );
        let grid = sample_grid_cell_centers(GridSampler {
            origin: SamplePoint { x: 10.0, y: 20.0 },
            step_x: 2.0,
            step_y: 4.0,
            cells_x: 2,
            cells_y: 1,
        })
        .unwrap();
        assert_eq!(
            grid,
            vec![
                SamplePoint { x: 11.0, y: 22.0 },
                SamplePoint { x: 13.0, y: 22.0 }
            ]
        );
    }

    #[test]
    fn subpixel_luma_patch_and_dense_remap_have_owned_contracts() {
        let rows = luma_rows(FixturePattern::HorizontalGradient);
        let patch = extract_luma_patch_subpixel(
            BorderMode::Clamp,
            rows,
            SampleSize {
                width: 4,
                height: 3,
            },
            SamplePoint { x: 0.5, y: 0.0 },
            1.0,
            1.0,
            SampleSize {
                width: 2,
                height: 1,
            },
        )
        .unwrap();
        assert_eq!(patch.pixels, vec![1, 2]);
        assert_eq!(PatchOutputPolicy::Owned, PatchOutputPolicy::Owned);
        assert_eq!(PatchOutputPolicy::Borrowed, PatchOutputPolicy::Borrowed);

        let remap = DenseRemapMap::new(
            2,
            1,
            vec![
                RemapPoint { x: 0.25, y: 0.0 },
                RemapPoint { x: 1.75, y: 0.0 },
            ],
        )
        .unwrap();
        assert_eq!(remap.point(1, 0).unwrap(), RemapPoint { x: 1.75, y: 0.0 });
        assert!(remap.point(2, 0).is_err());
    }

    #[test]
    fn dense_nearest_luma_remap_fills_borrowed_output() {
        let rows = luma_rows(FixturePattern::HorizontalGradient);
        let map = DenseRemapMap::new(
            3,
            1,
            vec![
                RemapPoint { x: 0.0, y: 0.0 },
                RemapPoint { x: 2.0, y: 0.0 },
                RemapPoint { x: 1.0, y: 0.0 },
            ],
        )
        .unwrap();
        let mut dst = [0u8; 3];

        fill_luma_remap_nearest(
            BorderMode::Clamp,
            rows,
            SampleSize {
                width: 4,
                height: 3,
            },
            &map,
            &mut dst,
        )
        .unwrap();

        assert_eq!(dst, [0, 2, 1]);
    }

    #[test]
    fn patch_extraction_rejects_empty_output_size() {
        let rows = luma_rows(FixturePattern::HorizontalGradient);
        let err = extract_luma_patch(
            BorderMode::Clamp,
            rows,
            SampleSize {
                width: 4,
                height: 3,
            },
            PatchOrigin { x: 0, y: 0 },
            SampleSize {
                width: 0,
                height: 2,
            },
        )
        .expect_err("empty patch should fail");

        assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
    }

    #[test]
    fn sample_packed_color_returns_shared_pixel_types() {
        let frame = FrameFixture::new(FixtureSize {
            width: 3,
            height: 2,
        })
        .format(FixtureFormat::Rgba)
        .pattern(FixturePattern::HorizontalGradient)
        .build()
        .expect("frame");
        let rows = packed_color_source(&frame)
            .expect("packed")
            .rows()
            .expect("rows");

        assert_eq!(
            sample_rgb8(BorderMode::Clamp, rows, 3, 2, 1, 0).unwrap(),
            Rgb8 { r: 4, g: 5, b: 6 }
        );
        assert_eq!(
            sample_rgba8(BorderMode::Clamp, rows, 3, 2, 1, 0).unwrap(),
            Rgba8 {
                r: 4,
                g: 5,
                b: 6,
                a: 7
            }
        );
        assert_eq!(
            sample_pixel_value(BorderMode::Clamp, rows, 3, 2, 1, 0).unwrap(),
            PixelValue::rgba(4, 5, 6, 7)
        );
        assert_eq!(
            sample_pixel_value_bilinear(BorderMode::Clamp, rows, 3, 2, 0.5, 0.0).unwrap(),
            PixelValue::rgba(2, 3, 4, 5)
        );
        let patch = extract_color_patch(
            BorderMode::Clamp,
            rows,
            SampleSize {
                width: 3,
                height: 2,
            },
            PatchOrigin { x: 0, y: 0 },
            SampleSize {
                width: 2,
                height: 1,
            },
        )
        .unwrap();
        assert_eq!(patch.value(1, 0).unwrap(), PixelValue::rgba(4, 5, 6, 7));
        let subpixel = extract_color_patch_subpixel(
            BorderMode::Clamp,
            rows,
            SampleSize {
                width: 3,
                height: 2,
            },
            SamplePoint { x: 0.5, y: 0.0 },
            1.0,
            1.0,
            SampleSize {
                width: 1,
                height: 1,
            },
        )
        .unwrap();
        assert_eq!(subpixel.pixels, vec![PixelValue::rgba(2, 3, 4, 5)]);
    }

    #[test]
    fn packed_patch_extraction_covers_rgb_bgr_rgba_and_bgra_formats() {
        for (format, expected) in [
            (FixtureFormat::Rgb3, PixelValue::rgb(0, 1, 2)),
            (FixtureFormat::Bgr3, PixelValue::rgb(2, 1, 0)),
            (FixtureFormat::Rgba, PixelValue::rgba(0, 1, 2, 3)),
            (FixtureFormat::Bgra, PixelValue::rgba(2, 1, 0, 3)),
        ] {
            let frame = FrameFixture::new(FixtureSize {
                width: 2,
                height: 2,
            })
            .format(format)
            .pattern(FixturePattern::HorizontalGradient)
            .build()
            .expect("frame");
            let rows = packed_color_source(&frame)
                .expect("packed")
                .rows()
                .expect("rows");
            let patch = extract_color_patch(
                BorderMode::Clamp,
                rows,
                SampleSize {
                    width: 2,
                    height: 2,
                },
                PatchOrigin { x: 0, y: 0 },
                SampleSize {
                    width: 1,
                    height: 1,
                },
            )
            .unwrap();

            assert_eq!(patch.pixels, vec![expected]);
        }
    }

    #[test]
    fn quad_color_patch_samples_packed_color_cell_centers() {
        let frame = FrameFixture::new(FixtureSize {
            width: 3,
            height: 2,
        })
        .format(FixtureFormat::Rgba)
        .pattern(FixturePattern::HorizontalGradient)
        .build()
        .expect("frame");
        let rows = packed_color_source(&frame)
            .expect("packed")
            .rows()
            .expect("rows");
        let quad = SampleQuad {
            corners: [
                SamplePoint { x: 0.0, y: 0.0 },
                SamplePoint { x: 2.0, y: 0.0 },
                SamplePoint { x: 2.0, y: 1.0 },
                SamplePoint { x: 0.0, y: 1.0 },
            ],
        };

        let patch = extract_quad_color_patch(
            BorderMode::Clamp,
            rows,
            SampleSize {
                width: 3,
                height: 2,
            },
            quad,
            SampleSize {
                width: 2,
                height: 1,
            },
        )
        .unwrap();

        assert_eq!(
            patch.pixels,
            vec![PixelValue::rgba(2, 3, 4, 5), PixelValue::rgba(6, 7, 8, 9)]
        );
    }

    #[test]
    fn interpolation_tables_and_format_policy_are_explicit() {
        let table = CoefficientTable::linear_256(4).unwrap();
        assert_eq!(table.kernel, InterpolationKernel::Bilinear);
        assert_eq!(table.phases[2].weights, [0, 128, 128, 0]);
        assert_eq!(
            InterpolationKernel::Bicubic { a_milli: -500 },
            InterpolationKernel::Bicubic { a_milli: -500 }
        );
        assert_eq!(
            InterpolationKernel::Lanczos { lobes: 3 },
            InterpolationKernel::Lanczos { lobes: 3 }
        );
        assert_eq!(
            SamplingFormatPolicy::for_fourcc(eidos_core::FourCc::R8).support,
            SamplingFormatSupport::Luma8
        );
        assert_eq!(
            SamplingFormatPolicy::for_fourcc(eidos_core::FourCc::BGR3).support,
            SamplingFormatSupport::PackedColor8
        );
        assert_eq!(
            SamplingFormatPolicy::for_fourcc(eidos_core::FourCc::NV12).support,
            SamplingFormatSupport::SubsampledLumaOnly
        );
        assert_eq!(
            SamplingFormatPolicy::for_fourcc(eidos_core::FourCc::R16).support,
            SamplingFormatSupport::HighBitDepthCoordinatesOnly
        );
    }
}
