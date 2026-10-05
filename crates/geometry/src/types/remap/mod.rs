use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoordinateOrigin {
    pub src: PointF,
    pub dst: PointF,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RemapGrid {
    pub width: u32,
    pub height: u32,
    pub points: Vec<PointF>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixedPointRemapGrid {
    pub width: u32,
    pub height: u32,
    pub scale_bits: u8,
    pub points: Vec<(i32, i32)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompactFixedPointRemapGrid {
    pub width: u32,
    pub height: u32,
    pub scale_bits: u8,
    pub points: Vec<(i16, i16)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PreparedRemapPlan {
    pub width: u32,
    pub height: u32,
    pub map: PreparedRemapMap,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PreparedRemapMap {
    Floating(Vec<PointF>),
    FixedPoint {
        scale_bits: u8,
        points: Vec<(i32, i32)>,
    },
    CompactFixedPoint {
        scale_bits: u8,
        points: Vec<(i16, i16)>,
    },
    Affine(AffineTransform),
    Translation {
        dx: f32,
        dy: f32,
    },
}

/// Reusable prepared remap workspace.
///
/// `PreparedRemapPlan` owns the retained dense or compact map representation,
/// or a zero-storage affine/translation description for repeated remap calls.
pub type RemapWorkspace = PreparedRemapPlan;

pub trait CameraMapModel {
    fn map_pixel(&self, dst: PointF) -> Option<PointF>;
}

impl RemapGrid {
    pub fn new(width: u32, height: u32, points: Vec<PointF>) -> EidosResult<Self> {
        let expected = (width as usize).checked_mul(height as usize).ok_or(
            EidosError::InvalidFrameDescriptor {
                reason: "remap grid dimensions overflowed",
            },
        )?;
        if expected != points.len() {
            return Err(EidosError::IncompatibleFrames {
                reason: "remap grid point count must match dimensions",
            });
        }
        Ok(Self {
            width,
            height,
            points,
        })
    }

    pub fn from_affine(width: u32, height: u32, transform: AffineTransform) -> EidosResult<Self> {
        Self::from_fn(width, height, |point| Some(transform.apply(point)))
    }

    pub fn fill_points_from_affine(
        width: u32,
        height: u32,
        transform: AffineTransform,
        points: &mut Vec<PointF>,
    ) -> EidosResult<()> {
        Self::fill_points_from_fn(width, height, points, |point| Some(transform.apply(point)))
    }

    pub fn from_affine_with_origin(
        width: u32,
        height: u32,
        origin: CoordinateOrigin,
        transform: AffineTransform,
    ) -> EidosResult<Self> {
        Self::from_fn(width, height, |point| {
            let local = PointF {
                x: point.x + origin.dst.x,
                y: point.y + origin.dst.y,
            };
            let mapped = transform.apply(local);
            Some(PointF {
                x: mapped.x - origin.src.x,
                y: mapped.y - origin.src.y,
            })
        })
    }

    pub fn fill_points_from_affine_with_origin(
        width: u32,
        height: u32,
        origin: CoordinateOrigin,
        transform: AffineTransform,
        points: &mut Vec<PointF>,
    ) -> EidosResult<()> {
        Self::fill_points_from_fn(width, height, points, |point| {
            let local = PointF {
                x: point.x + origin.dst.x,
                y: point.y + origin.dst.y,
            };
            let mapped = transform.apply(local);
            Some(PointF {
                x: mapped.x - origin.src.x,
                y: mapped.y - origin.src.y,
            })
        })
    }

    pub fn from_perspective(
        width: u32,
        height: u32,
        transform: PerspectiveTransform,
    ) -> EidosResult<Self> {
        Self::from_fn(width, height, |point| transform.apply(point))
    }

    pub fn fill_points_from_perspective(
        width: u32,
        height: u32,
        transform: PerspectiveTransform,
        points: &mut Vec<PointF>,
    ) -> EidosResult<()> {
        Self::fill_points_from_fn(width, height, points, |point| transform.apply(point))
    }

    pub fn from_perspective_with_origin(
        width: u32,
        height: u32,
        origin: CoordinateOrigin,
        transform: PerspectiveTransform,
    ) -> EidosResult<Self> {
        Self::from_fn(width, height, |point| {
            let local = PointF {
                x: point.x + origin.dst.x,
                y: point.y + origin.dst.y,
            };
            transform.apply(local).map(|mapped| PointF {
                x: mapped.x - origin.src.x,
                y: mapped.y - origin.src.y,
            })
        })
    }

    pub fn fill_points_from_perspective_with_origin(
        width: u32,
        height: u32,
        origin: CoordinateOrigin,
        transform: PerspectiveTransform,
        points: &mut Vec<PointF>,
    ) -> EidosResult<()> {
        Self::fill_points_from_fn(width, height, points, |point| {
            let local = PointF {
                x: point.x + origin.dst.x,
                y: point.y + origin.dst.y,
            };
            transform.apply(local).map(|mapped| PointF {
                x: mapped.x - origin.src.x,
                y: mapped.y - origin.src.y,
            })
        })
    }

    pub fn from_camera_model<M: CameraMapModel>(
        width: u32,
        height: u32,
        model: &M,
    ) -> EidosResult<Self> {
        Self::from_fn(width, height, |point| model.map_pixel(point))
    }

    pub fn fill_points_from_camera_model<M: CameraMapModel>(
        width: u32,
        height: u32,
        model: &M,
        points: &mut Vec<PointF>,
    ) -> EidosResult<()> {
        Self::fill_points_from_fn(width, height, points, |point| model.map_pixel(point))
    }

    pub fn point(&self, x: usize, y: usize) -> EidosResult<PointF> {
        if x >= self.width as usize || y >= self.height as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "remap grid coordinate is outside grid bounds",
            });
        }
        Ok(self.points[y * self.width as usize + x])
    }

    pub fn storage_bytes(&self) -> usize {
        self.points
            .capacity()
            .saturating_mul(core::mem::size_of::<PointF>())
    }

    fn from_fn<F>(width: u32, height: u32, map: F) -> EidosResult<Self>
    where
        F: FnMut(PointF) -> Option<PointF>,
    {
        let count = remap_point_count(width, height)?;
        let mut points = Vec::with_capacity(count);
        Self::fill_points_from_fn(width, height, &mut points, map)?;
        Self::new(width, height, points)
    }

    fn fill_points_from_fn<F>(
        width: u32,
        height: u32,
        points: &mut Vec<PointF>,
        mut map: F,
    ) -> EidosResult<()>
    where
        F: FnMut(PointF) -> Option<PointF>,
    {
        let count = remap_point_count(width, height)?;
        points.clear();
        if points.capacity() < count {
            points.reserve(count);
        }
        for y in 0..height {
            for x in 0..width {
                let Some(point) = map(PointF {
                    x: x as f32,
                    y: y as f32,
                }) else {
                    points.clear();
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "remap grid transform produced an unmappable point",
                    });
                };
                points.push(point);
            }
        }
        Ok(())
    }
}

impl FixedPointRemapGrid {
    pub fn new(
        width: u32,
        height: u32,
        scale_bits: u8,
        points: Vec<(i32, i32)>,
    ) -> EidosResult<Self> {
        let expected = (width as usize).checked_mul(height as usize).ok_or(
            EidosError::InvalidFrameDescriptor {
                reason: "fixed-point remap grid dimensions overflowed",
            },
        )?;
        if expected != points.len() || scale_bits > 24 {
            return Err(EidosError::IncompatibleFrames {
                reason: "fixed-point remap grid point count or scale is invalid",
            });
        }
        Ok(Self {
            width,
            height,
            scale_bits,
            points,
        })
    }

    pub fn point(&self, x: usize, y: usize) -> EidosResult<PointF> {
        if x >= self.width as usize || y >= self.height as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "fixed-point remap coordinate is outside grid bounds",
            });
        }
        let scale = (1u32 << self.scale_bits) as f32;
        let point = self.points[y * self.width as usize + x];
        Ok(PointF {
            x: point.0 as f32 / scale,
            y: point.1 as f32 / scale,
        })
    }

    pub fn to_remap_grid(&self) -> EidosResult<RemapGrid> {
        let mut points = Vec::with_capacity(self.points.len());
        self.fill_points(&mut points)?;
        RemapGrid::new(self.width, self.height, points)
    }

    pub fn fill_points(&self, points: &mut Vec<PointF>) -> EidosResult<()> {
        points.clear();
        if points.capacity() < self.points.len() {
            points.reserve(self.points.len());
        }
        let scale = (1u32 << self.scale_bits) as f32;
        for point in &self.points {
            points.push(PointF {
                x: point.0 as f32 / scale,
                y: point.1 as f32 / scale,
            });
        }
        Ok(())
    }

    pub fn storage_bytes(&self) -> usize {
        self.points
            .capacity()
            .saturating_mul(core::mem::size_of::<(i32, i32)>())
    }
}

impl CompactFixedPointRemapGrid {
    pub fn new(
        width: u32,
        height: u32,
        scale_bits: u8,
        points: Vec<(i16, i16)>,
    ) -> EidosResult<Self> {
        let expected = remap_point_count(width, height)?;
        if expected != points.len() || scale_bits > 14 {
            return Err(EidosError::IncompatibleFrames {
                reason: "compact fixed-point remap grid point count or scale is invalid",
            });
        }
        Ok(Self {
            width,
            height,
            scale_bits,
            points,
        })
    }

    pub fn point(&self, x: usize, y: usize) -> EidosResult<PointF> {
        if x >= self.width as usize || y >= self.height as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "compact fixed-point remap coordinate is outside grid bounds",
            });
        }
        let scale = (1u32 << self.scale_bits) as f32;
        let point = self.points[y * self.width as usize + x];
        Ok(PointF {
            x: point.0 as f32 / scale,
            y: point.1 as f32 / scale,
        })
    }

    pub fn to_remap_grid(&self) -> EidosResult<RemapGrid> {
        let mut points = Vec::with_capacity(self.points.len());
        self.fill_points(&mut points)?;
        RemapGrid::new(self.width, self.height, points)
    }

    pub fn fill_points(&self, points: &mut Vec<PointF>) -> EidosResult<()> {
        points.clear();
        if points.capacity() < self.points.len() {
            points.reserve(self.points.len());
        }
        let scale = (1u32 << self.scale_bits) as f32;
        for point in &self.points {
            points.push(PointF {
                x: point.0 as f32 / scale,
                y: point.1 as f32 / scale,
            });
        }
        Ok(())
    }

    pub fn storage_bytes(&self) -> usize {
        self.points
            .capacity()
            .saturating_mul(core::mem::size_of::<(i16, i16)>())
    }
}

fn remap_point_count(width: u32, height: u32) -> EidosResult<usize> {
    (width as usize)
        .checked_mul(height as usize)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "remap grid dimensions overflowed",
        })
}

impl PreparedRemapPlan {
    pub fn from_remap_grid(grid: RemapGrid) -> Self {
        Self {
            width: grid.width,
            height: grid.height,
            map: PreparedRemapMap::Floating(grid.points),
        }
    }

    pub fn from_fixed_point_grid(grid: FixedPointRemapGrid) -> Self {
        Self {
            width: grid.width,
            height: grid.height,
            map: PreparedRemapMap::FixedPoint {
                scale_bits: grid.scale_bits,
                points: grid.points,
            },
        }
    }

    pub fn from_compact_fixed_point_grid(grid: CompactFixedPointRemapGrid) -> Self {
        Self {
            width: grid.width,
            height: grid.height,
            map: PreparedRemapMap::CompactFixedPoint {
                scale_bits: grid.scale_bits,
                points: grid.points,
            },
        }
    }

    pub fn from_affine(width: u32, height: u32, transform: AffineTransform) -> Self {
        Self {
            width,
            height,
            map: PreparedRemapMap::Affine(transform),
        }
    }

    pub fn from_translation(width: u32, height: u32, dx: f32, dy: f32) -> Self {
        Self {
            width,
            height,
            map: PreparedRemapMap::Translation { dx, dy },
        }
    }

    pub fn point_count(&self) -> usize {
        match &self.map {
            PreparedRemapMap::Floating(points) => points.len(),
            PreparedRemapMap::FixedPoint { points, .. } => points.len(),
            PreparedRemapMap::CompactFixedPoint { points, .. } => points.len(),
            PreparedRemapMap::Affine(_) | PreparedRemapMap::Translation { .. } => {
                (self.width as usize).saturating_mul(self.height as usize)
            }
        }
    }

    pub fn storage_bytes(&self) -> usize {
        match &self.map {
            PreparedRemapMap::Floating(points) => {
                points.capacity() * core::mem::size_of::<PointF>()
            }
            PreparedRemapMap::FixedPoint { points, .. } => {
                points.capacity() * core::mem::size_of::<(i32, i32)>()
            }
            PreparedRemapMap::CompactFixedPoint { points, .. } => {
                points.capacity() * core::mem::size_of::<(i16, i16)>()
            }
            PreparedRemapMap::Affine(_) | PreparedRemapMap::Translation { .. } => 0,
        }
    }
}
