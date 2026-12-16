use core::ptr::NonNull;

use crate::{
    CalibrationBoardFixture, FixtureFormat, FixturePattern, FixtureQuad, FixtureSize, FlowFixture,
    FrameFixture, FrameRoiFixture, GeometryFixture, KeypointFixture, KnownMarkerDictionary,
    KnownMarkerSpec, MotionPairFixture, QuadFrameFixture, TemplateFixture,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{
    BufferMemory, BufferSize, EidosError, FrameEntry, FrameLease, FrameMutability, FramePool,
    MaskFrame, MediaFormat, MemoryKind, PlaneLayout, Resolution, allocate_host_frame,
    layouts_from_slice, plane_layout_with_stride,
};
use eidos_frame::{FrameFormatClass, FrameRoi, visible_row_bytes};
use eidos_geometry::{LineSegment, PointF, PointI, Quad, RectI};

use crate::patterns::{fill_after_rows, fill_first_plane, pattern_value};

impl FrameFixture {
    pub fn new(size: FixtureSize) -> Self {
        Self {
            size,
            format: FixtureFormat::R8,
            stride_padding: 0,
            pattern: FixturePattern::Zero,
            mutability: FrameMutability::Mutable,
        }
    }

    pub fn format(mut self, format: FixtureFormat) -> Self {
        self.format = format;
        self
    }

    pub fn stride_padding(mut self, stride_padding: usize) -> Self {
        self.stride_padding = stride_padding;
        self
    }

    pub fn pattern(mut self, pattern: FixturePattern) -> Self {
        self.pattern = pattern;
        self
    }

    pub fn mutability(mut self, mutability: FrameMutability) -> Self {
        self.mutability = mutability;
        self
    }

    pub fn read_only(self) -> Self {
        self.mutability(FrameMutability::ReadOnly)
    }

    pub fn writable(self) -> Self {
        self.mutability(FrameMutability::Mutable)
    }

    pub fn build(self) -> Result<FrameLease, EidosError> {
        let fourcc = self.format.fourcc();
        let resolution = Resolution::new(self.size.width, self.size.height).ok_or(
            EidosError::InvalidFrameDescriptor {
                reason: "fixture width and height must be non-zero",
            },
        )?;
        let format = MediaFormat::with_defaults(fourcc, resolution);
        let format_class = FrameFormatClass::from_fourcc(fourcc);
        if matches!(self.format, FixtureFormat::Nv12 | FixtureFormat::Nv21) {
            return self.build_nv12(format);
        }
        if matches!(self.format, FixtureFormat::Uyvy) {
            return self.build_uyvy(format);
        }
        if matches!(format_class, FrameFormatClass::Compressed) {
            return self.build_compressed(format);
        }
        let row_bytes = visible_row_bytes(self.size.width, format_class)
            .ok_or(EidosError::UnsupportedFormat { fourcc })?;
        let stride = row_bytes.saturating_add(self.stride_padding);
        let layout = plane_layout_with_stride(resolution.width, resolution.height, stride);
        // GREY rides the luma plane of an NV12 buffer (a hardware block's
        // GREY input is one): the plane runs on over the chroma rows, which
        // hold junk an op must not read into its result.
        let len = if self.format == FixtureFormat::Grey {
            layout
                .len
                .saturating_add(stride.saturating_mul(self.size.height.div_ceil(2) as usize))
        } else {
            layout.len
        };
        let layouts = layouts_from_slice(&[PlaneLayout::new(0, stride, len)])?;
        let pool: FramePool<()> = FramePool::host(1, BufferSize::new(len.max(1), 0))?;
        let mut frame = pool.acquire(FrameEntry::new(0, 0, format, layouts))?;
        fill_first_plane(&mut frame, self.size, format_class, row_bytes, self.pattern);
        fill_after_rows(&mut frame, layout.len, 0x5A);
        if self.mutability == FrameMutability::ReadOnly {
            make_read_only(frame)
        } else {
            Ok(frame)
        }
    }

    pub fn build_gpu_only(self) -> Result<FrameLease, EidosError> {
        let fourcc = self.format.fourcc();
        let resolution = Resolution::new(self.size.width, self.size.height).ok_or(
            EidosError::InvalidFrameDescriptor {
                reason: "fixture width and height must be non-zero",
            },
        )?;
        let format = MediaFormat::with_defaults(fourcc, resolution);
        let row_bytes = visible_row_bytes(self.size.width, FrameFormatClass::from_fourcc(fourcc))
            .ok_or(EidosError::UnsupportedFormat { fourcc })?;
        let stride = row_bytes.saturating_add(self.stride_padding);
        let len = stride.saturating_mul(self.size.height as usize);
        let layouts = layouts_from_slice(&[PlaneLayout::new(0, stride, len)])?;
        let pool: FramePool<()> = FramePool::new(
            BufferSize::new(len, 0),
            [Box::new(GpuOnlyBacking { len }) as Box<dyn BufferMemory>],
        )?;
        Ok(pool.acquire(FrameEntry::new(0, 0, format, layouts))?)
    }

    fn build_compressed(self, format: MediaFormat) -> Result<FrameLease, EidosError> {
        let layouts = layouts_from_slice(&[PlaneLayout::new(0, 0, 0)])?;
        let pool: FramePool<()> = FramePool::host(1, BufferSize::new(1, 0))?;
        let frame = pool.acquire(FrameEntry::new(0, 0, format, layouts))?;
        if self.mutability == FrameMutability::ReadOnly {
            make_read_only(frame)
        } else {
            Ok(frame)
        }
    }

    fn build_nv12(self, format: MediaFormat) -> Result<FrameLease, EidosError> {
        let mut frame = allocate_host_frame(format, 0, None, None)?;
        {
            let mut y_rows = frame.visible_rows_mut(0)?;
            y_rows.for_each_row_mut(|y, mut row| {
                for (x, byte) in row.data().iter_mut().enumerate() {
                    *byte = pattern_value(self.pattern, x, y);
                }
            });
        }
        {
            let mut uv_rows = frame.visible_rows_mut(1)?;
            uv_rows.for_each_row_mut(|_, mut row| row.data().fill(128));
        }
        if self.mutability == FrameMutability::ReadOnly {
            make_read_only(frame)
        } else {
            Ok(frame)
        }
    }

    /// Frame formats Eidos reads only through their planes get a host
    /// allocation of Styx's layout, the pattern in every byte.
    fn build_uyvy(self, format: MediaFormat) -> Result<FrameLease, EidosError> {
        let mut frame = allocate_host_frame(format, 0, None, None)?;
        frame.visible_rows_mut(0)?.for_each_row_mut(|y, mut row| {
            for (x, byte) in row.data().iter_mut().enumerate() {
                *byte = pattern_value(self.pattern, x, y);
            }
        });
        if self.mutability == FrameMutability::ReadOnly {
            make_read_only(frame)
        } else {
            Ok(frame)
        }
    }

    pub fn build_mask(self) -> Result<MaskFrame, EidosError> {
        let frame = self.format(FixtureFormat::R8).build()?;
        MaskFrame::try_from_frame(frame)
    }

    pub fn build_with_roi(self, roi: FrameRoi) -> Result<FrameRoiFixture, EidosError> {
        Ok(FrameRoiFixture {
            frame: self.build()?,
            roi,
        })
    }

    pub fn build_packed_roi(self, roi: FrameRoi) -> Result<FrameRoiFixture, EidosError> {
        if !matches!(
            self.format,
            FixtureFormat::Rgb3
                | FixtureFormat::Rgb3FourCc
                | FixtureFormat::Bgr3
                | FixtureFormat::Bg24
                | FixtureFormat::Rgba
                | FixtureFormat::Bgra
        ) {
            return Err(EidosError::UnsupportedFormat {
                fourcc: self.format.fourcc(),
            });
        }
        self.build_with_roi(roi)
    }

    pub fn build_quad_fixture(self, quad: FixtureQuad) -> Result<QuadFrameFixture, EidosError> {
        Ok(QuadFrameFixture {
            frame: self.build()?,
            quad,
        })
    }

    pub fn subpixel_gradient(mut self, origin: u8, x_step: u8, y_step: u8) -> Self {
        self.pattern = FixturePattern::SubpixelGradient {
            origin,
            x_step,
            y_step,
        };
        self
    }

    pub fn low_contrast_checkerboard(mut self, tile: u32, base: u8, delta: u8) -> Self {
        self.pattern = FixturePattern::LowContrastCheckerboard { tile, base, delta };
        self
    }

    pub fn deterministic_noise(mut self, seed: u32, low: u8, high: u8) -> Self {
        self.pattern = FixturePattern::DeterministicNoise { seed, low, high };
        self
    }

    pub fn single_rect(mut self, rect: RectI, value: u8) -> Self {
        self.pattern = FixturePattern::SingleRect {
            rect,
            value,
            background: 0,
        };
        self
    }

    pub fn line(mut self, start: PointI, end: PointI, thickness: u32, value: u8) -> Self {
        self.pattern = FixturePattern::Line {
            start,
            end,
            thickness,
            value,
            background: 0,
        };
        self
    }

    pub fn circle(mut self, center: PointI, radius: u32, value: u8) -> Self {
        self.pattern = FixturePattern::Circle {
            center,
            radius,
            value,
            background: 0,
        };
        self
    }

    pub fn polygon(mut self, points: &'static [PointI], value: u8) -> Self {
        self.pattern = FixturePattern::Polygon {
            points,
            value,
            background: 0,
        };
        self
    }

    pub fn blur_spot(mut self, center: PointF, radius: f32, high: u8, low: u8) -> Self {
        self.pattern = FixturePattern::BlurSpot {
            center,
            radius,
            high,
            low,
        };
        self
    }

    pub fn calibration_grid(mut self, rows: u32, cols: u32, spacing: u32, dot_radius: u32) -> Self {
        self.pattern = FixturePattern::CalibrationGrid {
            rows,
            cols,
            spacing,
            dot_radius,
            foreground: 255,
            background: 0,
        };
        self
    }

    pub fn hough_lines(mut self) -> Self {
        self.pattern = FixturePattern::HoughLines {
            value: 255,
            background: 0,
        };
        self
    }

    pub fn mask_with_hole(mut self, outer: RectI, inner: RectI) -> Self {
        self.pattern = FixturePattern::MaskWithHole { outer, inner };
        self
    }

    pub fn known_marker(
        mut self,
        dictionary: KnownMarkerDictionary,
        id: u32,
        rotation: u8,
    ) -> Self {
        self.pattern = FixturePattern::KnownMarker(KnownMarkerSpec {
            dictionary,
            id,
            rotation,
            black: 0,
            white: 255,
        });
        self
    }

    pub fn build_motion_pair(
        self,
        rect: RectI,
        displacement: PointI,
    ) -> Result<MotionPairFixture, EidosError> {
        let previous = self
            .pattern(FixturePattern::SingleRect {
                rect,
                value: 255,
                background: 0,
            })
            .build()?;
        let current_rect = RectI {
            x: rect.x.saturating_add(displacement.x),
            y: rect.y.saturating_add(displacement.y),
            ..rect
        };
        let current = self
            .pattern(FixturePattern::SingleRect {
                rect: current_rect,
                value: 255,
                background: 0,
            })
            .build()?;
        Ok(MotionPairFixture {
            previous,
            current,
            displacement,
        })
    }

    pub fn build_template_fixture(
        self,
        source_rect: RectI,
        template_size: FixtureSize,
    ) -> Result<TemplateFixture, EidosError> {
        let source = self.single_rect(source_rect, 255).build()?;
        let template = FrameFixture::new(template_size)
            .format(self.format)
            .pattern(FixturePattern::Solid(255))
            .build()?;
        Ok(TemplateFixture {
            source,
            template,
            top_left: PointI {
                x: source_rect.x,
                y: source_rect.y,
            },
        })
    }
}

pub fn geometry_fixture() -> GeometryFixture {
    GeometryFixture {
        lines: vec![
            LineSegment::new(PointF { x: 0.0, y: 0.0 }, PointF { x: 12.0, y: 8.0 }),
            LineSegment::new(PointF { x: 3.0, y: 14.0 }, PointF { x: 17.0, y: 14.0 }),
        ],
        circles: vec![(PointF { x: 8.0, y: 8.0 }, 4.0)],
        polygons: vec![vec![
            PointF { x: 2.0, y: 2.0 },
            PointF { x: 12.0, y: 3.0 },
            PointF { x: 9.0, y: 12.0 },
            PointF { x: 3.0, y: 10.0 },
        ]],
        quads: vec![Quad::new([
            PointF { x: 1.0, y: 1.0 },
            PointF { x: 10.0, y: 2.0 },
            PointF { x: 9.0, y: 9.0 },
            PointF { x: 2.0, y: 10.0 },
        ])],
    }
}

pub fn calibration_board_fixture(rows: u32, cols: u32, spacing: f32) -> CalibrationBoardFixture {
    let mut frame_points = Vec::new();
    let mut board_points = Vec::new();
    for y in 0..rows {
        for x in 0..cols {
            let board = PointF {
                x: x as f32 * spacing,
                y: y as f32 * spacing,
            };
            board_points.push(board);
            frame_points.push(PointF {
                x: 20.0 + board.x * 1.1 + board.y * 0.05,
                y: 12.0 + board.y * 0.9,
            });
        }
    }
    CalibrationBoardFixture {
        frame_points,
        board_points,
        rows,
        cols,
        spacing,
    }
}

pub fn constant_flow_fixture(width: u32, height: u32, vector: PointF) -> FlowFixture {
    FlowFixture {
        width,
        height,
        vectors: vec![vector; width.saturating_mul(height) as usize],
    }
}

pub fn keypoint_fixture() -> KeypointFixture {
    KeypointFixture {
        points: vec![
            PointF { x: 4.0, y: 4.0 },
            PointF { x: 12.0, y: 5.0 },
            PointF { x: 7.0, y: 15.0 },
        ],
    }
}

fn make_read_only(frame: FrameLease) -> Result<FrameLease, EidosError> {
    let entry = *frame.entry();
    let bytes: Box<[u8]> = {
        let read = frame.read().ok_or(EidosError::FrameNotReadable {
            residency: frame.memory_kind(),
        })?;
        read.bytes().to_vec().into_boxed_slice()
    };
    let payload = bytes.len();
    let pool: FramePool<()> = FramePool::new(
        BufferSize::new(payload, 0),
        [Box::new(ReadOnlyHostMemory(bytes)) as Box<dyn BufferMemory>],
    )?;
    Ok(pool.acquire(entry)?)
}

struct ReadOnlyHostMemory(Box<[u8]>);

// SAFETY: `self.0` is a heap-allocated `Box<[u8]>` owned by this value, so its pointer
// remains valid and at the same address until drop, and `cpu_writable` is `false`.
#[allow(unsafe_code)]
unsafe impl BufferMemory for ReadOnlyHostMemory {
    fn kind(&self) -> MemoryKind {
        MemoryKind::Host
    }

    fn len(&self) -> usize {
        self.0.len()
    }

    fn cpu_ptr(&self) -> Option<NonNull<u8>> {
        NonNull::new(self.0.as_ptr().cast_mut())
    }
}

struct GpuOnlyBacking {
    len: usize,
}

// SAFETY: `cpu_ptr` always returns `None` and `cpu_writable` is `false`, so no CPU
// pointer dereference can occur through this `BufferMemory`.
#[allow(unsafe_code)]
unsafe impl BufferMemory for GpuOnlyBacking {
    fn kind(&self) -> MemoryKind {
        MemoryKind::Gpu
    }

    fn len(&self) -> usize {
        self.len
    }

    fn cpu_ptr(&self) -> Option<NonNull<u8>> {
        None
    }
}
