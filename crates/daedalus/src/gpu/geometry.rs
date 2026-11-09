//! `geometry.resample` on the GPU (`shaders/geometry.wgsl`,
//! `shaders/geometry_lanczos.wgsl`): flip, rotate, crop, every resize route,
//! and the remap and warp samplers, each the CPU op's arithmetic and its
//! route choices (scale factors, border, interpolation, the fixed-point
//! forms of a transform). Axis tables and fixed-point conversions are
//! computed on the host the way the CPU computes them; the kernels apply
//! them. `tests/backend_conformance.rs` holds every op to the eidos-geometry
//! op, byte for byte; written, untested on board.
//!
//! Images are tight single planes of 1, 3 or 4 bytes a pixel. The result of
//! a warp or remap with a window is the window's bytes. `Err` is the CPU
//! op's error (a tap outside the image under `Skip`, a non-finite point,
//! parameters the op refuses).
//!
//! Lanczos3 weights take soft f64 sines (`geometry_lanczos.wgsl`): their
//! rounding matches a libm's in all but a vanishing share of weights, by
//! less than a level of the result.

use eidos_geometry::{
    AffineTransform, FixedPointRemapGrid, FlipAxis, Interpolation, PerspectiveTransform, PointF,
    PreparedRemapMap, PreparedRemapPlan, RectI, Rotation,
};
use eidos_sampling::BorderMode;

use super::GpuDevice;
use super::filter_common::groups;
use super::kernel::{ComputeKernel, Dispatch};

const SOURCE: &str = concat!(
    include_str!("shaders/exact.wgsl"),
    include_str!("shaders/exact_fma.wgsl"),
    include_str!("shaders/wide.wgsl"),
    include_str!("shaders/geometry.wgsl")
);

const LANCZOS_SOURCE: &str = concat!(
    include_str!("shaders/exact.wgsl"),
    include_str!("shaders/exact_fma.wgsl"),
    include_str!("shaders/wide.wgsl"),
    include_str!("shaders/geometry.wgsl"),
    include_str!("shaders/geometry_lanczos.wgsl")
);

const SRC: usize = 0;
const DST: usize = 1;
const POINTS: usize = 2;
const TAB_X: usize = 3;
const TAB_Y: usize = 4;
const COEF: usize = 5;
const FLAGS: usize = 6;
const SLOTS: usize = 7;

const PARAMS_LEN: u64 = 112;

const MOVE: usize = 0;
const RESIZE_INDEX: usize = 1;
const RESIZE_BILINEAR: usize = 2;
const RESIZE_BILINEAR_ROI: usize = 3;
const RESIZE_DOUBLE: usize = 4;
const RESIZE_AREA: usize = 5;
const RESIZE_KERNEL: usize = 6;
const POINTS_AFFINE: usize = 7;
const POINTS_PERSPECTIVE: usize = 8;
const POINTS_AFFINE_FIXED: usize = 9;
const POINTS_PERSPECTIVE_FIXED: usize = 10;
const SAMPLE: usize = 11;
const SAMPLE_LANCZOS: usize = 12;

const ENTRIES: &[(&str, &[usize])] = &[
    ("move_pixels", &[SRC, DST]),
    ("resize_index", &[SRC, DST, TAB_X, TAB_Y]),
    ("resize_bilinear", &[SRC, DST, TAB_X, TAB_Y]),
    ("resize_bilinear_roi", &[SRC, DST, TAB_X, TAB_Y]),
    ("resize_double", &[SRC, DST]),
    ("resize_area", &[SRC, DST]),
    ("resize_kernel", &[SRC, DST, TAB_X, TAB_Y]),
    ("points_affine", &[POINTS, COEF]),
    ("points_perspective", &[POINTS, COEF]),
    ("points_affine_fixed", &[POINTS, COEF]),
    ("points_perspective_fixed", &[POINTS, COEF]),
    ("run_sample", &[SRC, DST, POINTS, FLAGS]),
];

const LANCZOS_ENTRIES: &[(&str, &[usize])] = &[
    ("move_pixels", &[SRC, DST]),
    ("resize_index", &[SRC, DST, TAB_X, TAB_Y]),
    ("resize_bilinear", &[SRC, DST, TAB_X, TAB_Y]),
    ("resize_bilinear_roi", &[SRC, DST, TAB_X, TAB_Y]),
    ("resize_double", &[SRC, DST]),
    ("resize_area", &[SRC, DST]),
    ("resize_kernel", &[SRC, DST, TAB_X, TAB_Y]),
    ("points_affine", &[POINTS, COEF]),
    ("points_perspective", &[POINTS, COEF]),
    ("points_affine_fixed", &[POINTS, COEF]),
    ("points_perspective_fixed", &[POINTS, COEF]),
    ("run_sample", &[SRC, DST, POINTS, FLAGS]),
    ("run_sample_lanczos", &[SRC, DST, POINTS, FLAGS]),
];

const SAMPLE_NEAREST: u32 = 0;
const SAMPLE_LINEAR: u32 = 1;
const SAMPLE_FIXED: u32 = 2;
const SAMPLE_CUBIC: u32 = 3;

const POINT_GENERAL: u32 = 0;
const POINT_AXIS: u32 = 1;
const FIXED_FLOAT: u32 = 0;
const FIXED_ROUND: u32 = 1;

/// `AFFINE_FIXED_SCALE` of the CPU warps.
const FIXED_SCALE: f32 = 65536.0;

/// The bytes of an image: `width * height * bpp`, tight, on one plane.
#[derive(Clone, Copy, Debug)]
pub struct GeometryImage<'a> {
    pub data: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub bpp: usize,
}

impl GeometryImage<'_> {
    fn validate(&self) -> Result<(), String> {
        if !matches!(self.bpp, 1 | 3 | 4) {
            return Err("geometry: bytes per pixel must be 1, 3 or 4".to_string());
        }
        if self.data.len() != self.width * self.height * self.bpp {
            return Err(format!(
                "geometry: the plane holds {} bytes, not {}",
                self.data.len(),
                self.width * self.height * self.bpp
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
struct Params {
    src: [u32; 4],
    dst: [u32; 4],
    border: [u32; 4],
    move_x: [i32; 4],
    move_y: [i32; 4],
    extra: [u32; 4],
    fargs: [f32; 4],
}

impl Params {
    fn new(src: GeometryImage<'_>, dst_w: usize, dst_h: usize) -> Self {
        let bytes = dst_w * dst_h * src.bpp;
        Self {
            src: [src.width as u32, src.height as u32, src.bpp as u32, 0],
            dst: [dst_w as u32, dst_h as u32, bytes.div_ceil(4) as u32, 0],
            border: [0; 4],
            move_x: [0; 4],
            move_y: [0; 4],
            extra: [0; 4],
            fargs: [0.0; 4],
        }
    }

    fn words(&self) -> usize {
        self.dst[2] as usize
    }

    fn output_bytes(&self) -> usize {
        self.dst[0] as usize * self.dst[1] as usize * self.src[2] as usize
    }

    fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(PARAMS_LEN as usize);
        for v in [self.src, self.dst, self.border].iter().flatten() {
            out.extend(v.to_le_bytes());
        }
        for v in [self.move_x, self.move_y].iter().flatten() {
            out.extend(v.to_le_bytes());
        }
        for v in &self.extra {
            out.extend(v.to_le_bytes());
        }
        for v in &self.fargs {
            out.extend(v.to_le_bytes());
        }
        out
    }
}

fn border_code(border: BorderMode) -> [u32; 4] {
    match border {
        BorderMode::Clamp => [0, 0, 0, 0],
        BorderMode::Constant(value) => [1, u32::from(value), 0, 0],
        BorderMode::Mirror => [2, 0, 0, 0],
        BorderMode::Repeat => [3, 0, 0, 0],
        BorderMode::Reflect101 => [4, 0, 0, 0],
        BorderMode::Transparent => [5, 0, 0, 0],
        BorderMode::Skip => [6, 0, 0, 0],
    }
}

/// The CPU's `fixed_coeff`: the coefficient in 48.16 fixed point, when the
/// float has one (within 2^-10 of a 1/65536 step, the CPU's own tolerance).
fn fixed_coeff(value: f32) -> Option<i64> {
    if !value.is_finite() {
        return None;
    }
    let scaled = value * FIXED_SCALE;
    if !scaled.is_finite() || scaled < i64::MIN as f32 || scaled > i64::MAX as f32 {
        return None;
    }
    let rounded = scaled.round();
    ((scaled - rounded).abs() <= 0.000_976_562_5).then_some(rounded as i64)
}

fn affine_translation(t: AffineTransform) -> Option<(f32, f32)> {
    if t.m[0][0] != 1.0 || t.m[0][1] != 0.0 || t.m[1][0] != 0.0 || t.m[1][1] != 1.0 {
        return None;
    }
    let (tx, ty) = (t.m[0][2], t.m[1][2]);
    (tx.is_finite() && ty.is_finite()).then_some((tx, ty))
}

fn integer_translation(t: AffineTransform) -> Option<(i32, i32)> {
    let (tx, ty) = affine_translation(t)?;
    if tx.fract() != 0.0
        || ty.fract() != 0.0
        || tx < i32::MIN as f32
        || tx > i32::MAX as f32
        || ty < i32::MIN as f32
        || ty > i32::MAX as f32
    {
        return None;
    }
    Some((tx as i32, ty as i32))
}

fn axis_aligned(t: AffineTransform) -> Option<(f32, f32, f32, f32)> {
    if t.m[0][1] != 0.0 || t.m[1][0] != 0.0 {
        return None;
    }
    let (sx, sy, tx, ty) = (t.m[0][0], t.m[1][1], t.m[0][2], t.m[1][2]);
    (sx.is_finite() && sy.is_finite() && tx.is_finite() && ty.is_finite())
        .then_some((sx, sy, tx, ty))
}

/// Whether `m0 * x + m1 * y + m2` stays inside i64 over the window, so the
/// CPU's saturating row walk is the exact sum the kernel computes.
fn fixed_row_fits(m: [i64; 3], x_end: usize, y_end: usize) -> bool {
    let bound = i128::from(m[0]).abs() * x_end as i128
        + i128::from(m[1]).abs() * y_end as i128
        + i128::from(m[2]).abs();
    bound < i128::from(i64::MAX)
}

fn i64_words(values: &[i64]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|v| (*v as u64).to_le_bytes())
        .collect()
}

fn fixed_affine_point(x: i64, y: i64) -> (f32, f32) {
    (x as f32 / FIXED_SCALE, y as f32 / FIXED_SCALE)
}

fn fixed_perspective_point(x: i64, y: i64, w: i64) -> (f32, f32) {
    if w == 0 {
        return (f32::NAN, f32::NAN);
    }
    let w = w as f32;
    (x as f32 / w, y as f32 / w)
}

fn fixed_round_to_i32(value: i64) -> f32 {
    let rounded = if value >= 0 {
        value.wrapping_add(1i64 << 15) >> 16
    } else {
        -((value.wrapping_neg().wrapping_add(1i64 << 15)) >> 16)
    };
    rounded.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as f32
}

/// The output region of a warp or remap: the window, or the whole frame.
fn window_of(
    window: Option<RectI>,
    dst_w: usize,
    dst_h: usize,
) -> Result<(usize, usize, usize, usize), String> {
    let Some(w) = window else {
        return Ok((0, 0, dst_w, dst_h));
    };
    if w.x < 0
        || w.y < 0
        || w.width == 0
        || w.height == 0
        || w.right() as usize > dst_w
        || w.bottom() as usize > dst_h
    {
        return Err("geometry: the window is outside the destination".to_string());
    }
    Ok((
        w.x as usize,
        w.y as usize,
        w.width as usize,
        w.height as usize,
    ))
}

/// How a pixel is sampled from a source point.
#[derive(Clone, Copy)]
enum Sampler {
    Mode(u32),
    Lanczos,
}

fn sampler_of(interpolation: Interpolation) -> Result<Sampler, String> {
    match interpolation {
        Interpolation::Nearest => Ok(Sampler::Mode(SAMPLE_NEAREST)),
        Interpolation::Linear => Ok(Sampler::Mode(SAMPLE_LINEAR)),
        Interpolation::LinearFixedPoint => Ok(Sampler::Mode(SAMPLE_FIXED)),
        Interpolation::Cubic => Ok(Sampler::Mode(SAMPLE_CUBIC)),
        Interpolation::Lanczos3 => Ok(Sampler::Lanczos),
        Interpolation::Area => Err("geometry: warps and remaps take no area interpolation".into()),
    }
}

/// The source of a warp's or remap's points.
enum Points {
    /// Already in the points buffer.
    Uploaded,
    /// A float affine map (the coefficients in `COEF`).
    Affine { mode: u32 },
    /// A float perspective map.
    Perspective,
    /// A 48.16 affine map.
    AffineFixed { mode: u32 },
    /// A 48.16 perspective map.
    PerspectiveFixed,
}

/// `geometry.resample` with its buffers, kept across calls. The kernels
/// compile on first use (the Lanczos3 one holds the same entries plus its
/// sampler).
pub struct GpuGeometry {
    main: Option<ComputeKernel>,
    lanczos: Option<ComputeKernel>,
}

impl GpuGeometry {
    pub fn new(_gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            main: None,
            lanczos: None,
        })
    }

    fn kernel(&mut self, gpu: &GpuDevice, lanczos: bool) -> Result<&mut ComputeKernel, String> {
        let slot = if lanczos {
            &mut self.lanczos
        } else {
            &mut self.main
        };
        if slot.is_none() {
            *slot = Some(ComputeKernel::new(
                gpu,
                "eidos.geometry",
                if lanczos { LANCZOS_SOURCE } else { SOURCE },
                if lanczos { LANCZOS_ENTRIES } else { ENTRIES },
                PARAMS_LEN,
                SLOTS,
            )?);
        }
        Ok(slot.as_mut().expect("kernel"))
    }

    /// Runs `passes` over the output and reads it back, with its refusal
    /// flags when `flags` is set.
    fn finish(
        kernel: &mut ComputeKernel,
        gpu: &GpuDevice,
        params: &Params,
        passes: &[Dispatch],
        flags: bool,
    ) -> Result<Vec<u8>, String> {
        let bytes = params.output_bytes();
        let words = params.words();
        kernel.reserve(gpu, DST, 4 * words as u64)?;
        if flags {
            kernel.reserve(gpu, FLAGS, 4 * words as u64)?;
        }
        let reads: &[(usize, usize)] = if flags {
            &[(DST, bytes), (FLAGS, 4 * words)]
        } else {
            &[(DST, bytes)]
        };
        let mut read = kernel.run(gpu, &params.bytes(), passes, reads)?;
        if flags {
            let flag_bytes = read.pop().unwrap_or_default();
            if flag_bytes.iter().any(|&b| b != 0) {
                return Err("geometry: sample refused by the border policy".to_string());
            }
        }
        Ok(read.into_iter().next().unwrap_or_default())
    }

    fn upload_src(
        kernel: &mut ComputeKernel,
        gpu: &GpuDevice,
        src: GeometryImage<'_>,
    ) -> Result<(), String> {
        kernel.write(gpu, SRC, src.data)
    }

    /// An integer source coordinate per output pixel, clamped when `clamp`.
    #[allow(clippy::too_many_arguments)]
    fn move_image(
        &mut self,
        gpu: &GpuDevice,
        src: GeometryImage<'_>,
        dst_w: usize,
        dst_h: usize,
        x: [i32; 3],
        y: [i32; 3],
        clamp: bool,
    ) -> Result<Vec<u8>, String> {
        src.validate()?;
        if dst_w == 0 || dst_h == 0 || src.data.is_empty() {
            return Ok(Vec::new());
        }
        let mut params = Params::new(src, dst_w, dst_h);
        params.move_x = [x[0], x[1], x[2], i32::from(clamp)];
        params.move_y = [y[0], y[1], y[2], 0];
        let kernel = self.kernel(gpu, false)?;
        Self::upload_src(kernel, gpu, src)?;
        let group = groups(params.words(), 64);
        Self::finish(
            kernel,
            gpu,
            &params,
            &[Dispatch {
                entry: MOVE,
                groups: group,
            }],
            false,
        )
    }

    /// `FrameFlipper::apply`.
    pub fn flip(
        &mut self,
        gpu: &GpuDevice,
        src: GeometryImage<'_>,
        axis: FlipAxis,
    ) -> Result<Vec<u8>, String> {
        let (w, h) = (src.width as i32, src.height as i32);
        let (x, y) = match axis {
            FlipAxis::Horizontal => ([-1, 0, w - 1], [0, 1, 0]),
            FlipAxis::Vertical => ([1, 0, 0], [0, -1, h - 1]),
            FlipAxis::Both => ([-1, 0, w - 1], [0, -1, h - 1]),
        };
        self.move_image(gpu, src, src.width, src.height, x, y, false)
    }

    /// `FrameRotator::apply`; the output is `rotation.output_size` of the
    /// source.
    pub fn rotate(
        &mut self,
        gpu: &GpuDevice,
        src: GeometryImage<'_>,
        rotation: Rotation,
    ) -> Result<Vec<u8>, String> {
        let (w, h) = (src.width as i32, src.height as i32);
        let (dst_w, dst_h, x, y) = match rotation {
            Rotation::Rotate90 => (src.height, src.width, [0, 1, 0], [-1, 0, h - 1]),
            Rotation::Rotate180 => (src.width, src.height, [-1, 0, w - 1], [0, -1, h - 1]),
            Rotation::Rotate270 => (src.height, src.width, [0, -1, w - 1], [1, 0, 0]),
        };
        self.move_image(gpu, src, dst_w, dst_h, x, y, false)
    }

    /// `FrameCropper::apply`: the rectangle, clipped to the frame.
    pub fn crop(
        &mut self,
        gpu: &GpuDevice,
        src: GeometryImage<'_>,
        rect: RectI,
    ) -> Result<Vec<u8>, String> {
        let bounds = RectI {
            x: 0,
            y: 0,
            width: src.width as u32,
            height: src.height as u32,
        };
        let rect = rect.clipped_to(bounds);
        self.move_image(
            gpu,
            src,
            rect.width as usize,
            rect.height as usize,
            [1, 0, rect.x],
            [0, 1, rect.y],
            false,
        )
    }

    /// `NearestResizer::apply`: every route of the interpolation at this
    /// scale (the exact 2x and 1/2 routes, integer ratios, the general
    /// tables), `Err` where the op refuses (no integer area ratio, an empty
    /// side).
    pub fn resize(
        &mut self,
        gpu: &GpuDevice,
        src: GeometryImage<'_>,
        dst_w: usize,
        dst_h: usize,
        interpolation: Interpolation,
    ) -> Result<Vec<u8>, String> {
        src.validate()?;
        let (w, h) = (src.width, src.height);
        if w == 0 || h == 0 || dst_w == 0 || dst_h == 0 {
            return Err("geometry: resize sides must be non-zero".to_string());
        }
        let params = Params::new(src, dst_w, dst_h);
        match interpolation {
            Interpolation::Linear | Interpolation::LinearFixedPoint => {
                if w == 2 * dst_w && h == 2 * dst_h {
                    return self.area(gpu, src, params, 2, 2);
                }
                if dst_w == 2 * w && dst_h == 2 * h {
                    return self.single(gpu, src, params, RESIZE_DOUBLE, &[], &[]);
                }
                let (x, y) = (linear_table(w, dst_w), linear_table(h, dst_h));
                self.single(gpu, src, params, RESIZE_BILINEAR, &x, &y)
            }
            Interpolation::Area => {
                if !w.is_multiple_of(dst_w) || !h.is_multiple_of(dst_h) {
                    return Err("geometry: area resize needs integer ratios".to_string());
                }
                self.area(gpu, src, params, w / dst_w, h / dst_h)
            }
            Interpolation::Cubic | Interpolation::Lanczos3 => {
                let roi = (0, 0, w, h);
                self.kernel_resize(gpu, src, params, roi, interpolation)
            }
            Interpolation::Nearest => {
                let x: Vec<u32> = (0..dst_w).map(|d| (d * w / dst_w) as u32).collect();
                let y: Vec<u32> = (0..dst_h).map(|d| (d * h / dst_h) as u32).collect();
                self.single(gpu, src, params, RESIZE_INDEX, &x, &y)
            }
        }
    }

    /// `NearestResizer::apply_roi`.
    pub fn resize_roi(
        &mut self,
        gpu: &GpuDevice,
        src: GeometryImage<'_>,
        roi: RectI,
        dst_w: usize,
        dst_h: usize,
        interpolation: Interpolation,
    ) -> Result<Vec<u8>, String> {
        src.validate()?;
        if roi.x < 0
            || roi.y < 0
            || roi.width == 0
            || roi.height == 0
            || roi.right() as usize > src.width
            || roi.bottom() as usize > src.height
        {
            return Err("geometry: resize ROI must be inside the source".to_string());
        }
        if dst_w == 0 || dst_h == 0 {
            return Err("geometry: resize sides must be non-zero".to_string());
        }
        let params = Params::new(src, dst_w, dst_h);
        let (roi_x, roi_y) = (roi.x as usize, roi.y as usize);
        let (roi_w, roi_h) = (roi.width as usize, roi.height as usize);
        match interpolation {
            Interpolation::Nearest => {
                let x: Vec<u32> = (0..dst_w)
                    .map(|d| (roi_x + d * roi_w / dst_w) as u32)
                    .collect();
                let y: Vec<u32> = (0..dst_h)
                    .map(|d| (roi_y + d * roi_h / dst_h) as u32)
                    .collect();
                self.single(gpu, src, params, RESIZE_INDEX, &x, &y)
            }
            Interpolation::Linear | Interpolation::LinearFixedPoint => {
                let x = linear_roi_table(roi_x, roi_w, dst_w, roi.right() as usize);
                let y = linear_roi_table(roi_y, roi_h, dst_h, roi.bottom() as usize);
                self.single(gpu, src, params, RESIZE_BILINEAR_ROI, &x, &y)
            }
            Interpolation::Cubic | Interpolation::Lanczos3 => {
                let area = (roi_x, roi_y, roi_w, roi_h);
                self.kernel_resize(gpu, src, params, area, interpolation)
            }
            Interpolation::Area => Err("geometry: ROI resize takes no area".to_string()),
        }
    }

    fn area(
        &mut self,
        gpu: &GpuDevice,
        src: GeometryImage<'_>,
        mut params: Params,
        scale_x: usize,
        scale_y: usize,
    ) -> Result<Vec<u8>, String> {
        params.move_x[0] = scale_x as i32;
        params.move_x[1] = scale_y as i32;
        self.single(gpu, src, params, RESIZE_AREA, &[], &[])
    }

    fn kernel_resize(
        &mut self,
        gpu: &GpuDevice,
        src: GeometryImage<'_>,
        mut params: Params,
        roi: (usize, usize, usize, usize),
        interpolation: Interpolation,
    ) -> Result<Vec<u8>, String> {
        let cubic = matches!(interpolation, Interpolation::Cubic);
        let taps = if cubic { 4 } else { 6 };
        params.border[2] = taps as u32;
        let x = kernel_table(cubic, roi.0, roi.2, params.dst[0] as usize);
        let y = kernel_table(cubic, roi.1, roi.3, params.dst[1] as usize);
        self.single(gpu, src, params, RESIZE_KERNEL, &x, &y)
    }

    /// A resize of one pass with its axis tables.
    fn single(
        &mut self,
        gpu: &GpuDevice,
        src: GeometryImage<'_>,
        params: Params,
        entry: usize,
        tab_x: &[u32],
        tab_y: &[u32],
    ) -> Result<Vec<u8>, String> {
        let kernel = self.kernel(gpu, false)?;
        Self::upload_src(kernel, gpu, src)?;
        if !tab_x.is_empty() {
            let bytes: Vec<u8> = tab_x.iter().flat_map(|v| v.to_le_bytes()).collect();
            kernel.write(gpu, TAB_X, &bytes)?;
            let bytes: Vec<u8> = tab_y.iter().flat_map(|v| v.to_le_bytes()).collect();
            kernel.write(gpu, TAB_Y, &bytes)?;
        }
        let group = groups(params.words(), 64);
        Self::finish(
            kernel,
            gpu,
            &params,
            &[Dispatch {
                entry,
                groups: group,
            }],
            false,
        )
    }

    /// Samples the window's `points` (`Points`) with the `sampler`.
    #[allow(clippy::too_many_arguments)]
    fn warp(
        &mut self,
        gpu: &GpuDevice,
        src: GeometryImage<'_>,
        window: (usize, usize, usize, usize),
        border: BorderMode,
        sampler: Sampler,
        points: Points,
        coef: &[u8],
        upload: Option<&[(f32, f32)]>,
    ) -> Result<Vec<u8>, String> {
        src.validate()?;
        let (wx, wy, ww, wh) = window;
        if src.width == 0 || src.height == 0 || ww == 0 || wh == 0 {
            return Err("geometry: warp sides must be non-zero".to_string());
        }
        let n = ww * wh;
        let mut params = Params::new(src, ww, wh);
        params.border = border_code(border);
        params.extra = [wx as u32, wy as u32, 0, 0];
        let lanczos = matches!(sampler, Sampler::Lanczos);
        let kernel = self.kernel(gpu, lanczos)?;
        Self::upload_src(kernel, gpu, src)?;
        kernel.reserve(gpu, POINTS, 8 * n as u64)?;
        let mut passes: Vec<Dispatch> = Vec::with_capacity(2);
        let mut blocks = vec![params.bytes()];
        let point_groups = groups(n, 64);
        match points {
            Points::Uploaded => {
                let bytes: Vec<u8> = upload
                    .expect("uploaded points")
                    .iter()
                    .flat_map(|(x, y)| {
                        let mut pair = [0u8; 8];
                        pair[..4].copy_from_slice(&x.to_bits().to_le_bytes());
                        pair[4..].copy_from_slice(&y.to_bits().to_le_bytes());
                        pair
                    })
                    .collect();
                kernel.write(gpu, POINTS, &bytes)?;
            }
            Points::Affine { mode } => {
                let mut point_params = params;
                point_params.extra[2] = mode;
                blocks = vec![point_params.bytes(), Vec::new()];
                kernel.write(gpu, COEF, coef)?;
                passes.push(Dispatch {
                    entry: POINTS_AFFINE,
                    groups: point_groups,
                });
            }
            Points::Perspective => {
                blocks = vec![params.bytes(), Vec::new()];
                kernel.write(gpu, COEF, coef)?;
                passes.push(Dispatch {
                    entry: POINTS_PERSPECTIVE,
                    groups: point_groups,
                });
            }
            Points::AffineFixed { mode } => {
                let mut point_params = params;
                point_params.extra[2] = mode;
                blocks = vec![point_params.bytes(), Vec::new()];
                kernel.write(gpu, COEF, coef)?;
                passes.push(Dispatch {
                    entry: POINTS_AFFINE_FIXED,
                    groups: point_groups,
                });
            }
            Points::PerspectiveFixed => {
                blocks = vec![params.bytes(), Vec::new()];
                kernel.write(gpu, COEF, coef)?;
                passes.push(Dispatch {
                    entry: POINTS_PERSPECTIVE_FIXED,
                    groups: point_groups,
                });
            }
        }
        let (entry, mode) = match sampler {
            Sampler::Mode(mode) => (SAMPLE, mode),
            Sampler::Lanczos => (SAMPLE_LANCZOS, 0),
        };
        params.extra[2] = mode;
        let sample_groups = groups(params.words(), 64);
        passes.push(Dispatch {
            entry,
            groups: sample_groups,
        });
        *blocks.last_mut().expect("block") = params.bytes();
        let n_bytes = params.output_bytes();
        let words = params.words();
        kernel.reserve(gpu, DST, 4 * words as u64)?;
        kernel.reserve(gpu, FLAGS, 4 * words as u64)?;
        // The point and sample passes take their own blocks.
        let mut read = if blocks.len() == 1 {
            kernel.run(
                gpu,
                &blocks[0],
                &passes,
                &[(DST, n_bytes), (FLAGS, 4 * words)],
            )?
        } else {
            // STAGE is the unbound slot used for the per-dispatch blocks.
            kernel.run_blocks(
                gpu,
                TAB_Y,
                &blocks,
                &passes,
                &[(DST, n_bytes), (FLAGS, 4 * words)],
            )?
        };
        let flag_bytes = read.pop().unwrap_or_default();
        if flag_bytes.iter().any(|&b| b != 0) {
            return Err("geometry: sample refused by the border policy".to_string());
        }
        Ok(read.into_iter().next().unwrap_or_default())
    }

    /// `Remapper::apply` and `apply_window`: `map` holds a point per pixel of
    /// the window (the whole destination without one).
    #[allow(clippy::too_many_arguments)]
    pub fn remap(
        &mut self,
        gpu: &GpuDevice,
        src: GeometryImage<'_>,
        map: &[PointF],
        dst_w: usize,
        dst_h: usize,
        window: Option<RectI>,
        interpolation: Interpolation,
        border: BorderMode,
    ) -> Result<Vec<u8>, String> {
        let (wx, wy, ww, wh) = window_of(window, dst_w, dst_h)?;
        if map.len() != ww * wh {
            return Err("geometry: the map must hold a point per pixel".to_string());
        }
        // The CPU's identity route copies the first plane.
        if window.is_none()
            && interpolation == Interpolation::Nearest
            && border == BorderMode::Clamp
            && map.chunks_exact(dst_w).enumerate().all(|(y, row)| {
                row.iter()
                    .enumerate()
                    .all(|(x, p)| p.x == x as f32 && p.y == y as f32)
            })
        {
            return self.copy_first_plane(gpu, src, dst_w, dst_h);
        }
        let points: Vec<(f32, f32)> = map.iter().map(|p| (p.x, p.y)).collect();
        let sampler = sampler_of(interpolation)?;
        self.warp(
            gpu,
            src,
            (wx, wy, ww, wh),
            border,
            sampler,
            Points::Uploaded,
            &[],
            Some(&points),
        )
    }

    /// The CPU's `execute_copy_first_plane`: the source's rows, each at the
    /// head of its output row. It refuses a destination narrower or taller
    /// than the source, and leaves the bytes past a narrower source's rows
    /// as they were (zero here).
    fn copy_first_plane(
        &mut self,
        gpu: &GpuDevice,
        src: GeometryImage<'_>,
        dst_w: usize,
        dst_h: usize,
    ) -> Result<Vec<u8>, String> {
        if dst_w < src.width || dst_h > src.height {
            return Err("geometry: the identity copy needs the source's rows".to_string());
        }
        let rows = self.move_image(gpu, src, src.width, dst_h, [1, 0, 0], [0, 1, 0], false)?;
        if dst_w == src.width {
            return Ok(rows);
        }
        let (row, wide) = (src.width * src.bpp, dst_w * src.bpp);
        let mut out = vec![0; wide * dst_h];
        for (from, to) in rows.chunks_exact(row).zip(out.chunks_exact_mut(wide)) {
            to[..row].copy_from_slice(from);
        }
        Ok(out)
    }

    /// `Remapper::apply_fixed_point` and `apply_fixed_point_window`: `map`
    /// holds the window's points.
    #[allow(clippy::too_many_arguments)]
    pub fn remap_fixed(
        &mut self,
        gpu: &GpuDevice,
        src: GeometryImage<'_>,
        map: &FixedPointRemapGrid,
        dst_w: usize,
        dst_h: usize,
        window: Option<RectI>,
        interpolation: Interpolation,
        border: BorderMode,
    ) -> Result<Vec<u8>, String> {
        let (wx, wy, ww, wh) = window_of(window, dst_w, dst_h)?;
        if map.width as usize != ww
            || map.height as usize != wh
            || map.points.len() != ww * wh
            || map.scale_bits > 24
        {
            return Err("geometry: the fixed-point map must match the window".to_string());
        }
        let scale = (1u32 << map.scale_bits) as f32;
        let points: Vec<(f32, f32)> = map
            .points
            .iter()
            .map(|p| (p.0 as f32 / scale, p.1 as f32 / scale))
            .collect();
        let sampler = sampler_of(interpolation)?;
        self.warp(
            gpu,
            src,
            (wx, wy, ww, wh),
            border,
            sampler,
            Points::Uploaded,
            &[],
            Some(&points),
        )
    }

    /// `Remapper::apply_prepared` and `apply_prepared_window`: the plan
    /// covers the whole destination.
    #[allow(clippy::too_many_arguments)]
    pub fn remap_prepared(
        &mut self,
        gpu: &GpuDevice,
        src: GeometryImage<'_>,
        plan: &PreparedRemapPlan,
        dst_w: usize,
        dst_h: usize,
        window: Option<RectI>,
        interpolation: Interpolation,
        border: BorderMode,
    ) -> Result<Vec<u8>, String> {
        let (wx, wy, ww, wh) = window_of(window, dst_w, dst_h)?;
        if plan.width as usize != dst_w || plan.height as usize != dst_h {
            return Err("geometry: the plan must match the destination".to_string());
        }
        let window_region = (wx, wy, ww, wh);
        let sampler = sampler_of(interpolation)?;
        let cut = |x: usize, y: usize| y * dst_w + x;
        let warp_map = |this: &mut Self,
                        gpu: &GpuDevice,
                        points: Vec<(f32, f32)>|
         -> Result<Vec<u8>, String> {
            this.warp(
                gpu,
                src,
                window_region,
                border,
                sampler,
                Points::Uploaded,
                &[],
                Some(&points),
            )
        };
        match &plan.map {
            PreparedRemapMap::Floating(points) => {
                let mut out = Vec::with_capacity(ww * wh);
                for y in wy..wy + wh {
                    for x in wx..wx + ww {
                        let p = points[cut(x, y)];
                        out.push((p.x, p.y));
                    }
                }
                warp_map(self, gpu, out)
            }
            PreparedRemapMap::FixedPoint { scale_bits, points } => {
                if *scale_bits > 24 {
                    return Err("geometry: the fixed-point scale is invalid".to_string());
                }
                let scale = (1u32 << *scale_bits) as f32;
                let mut out = Vec::with_capacity(ww * wh);
                for y in wy..wy + wh {
                    for x in wx..wx + ww {
                        let p = points[cut(x, y)];
                        out.push((p.0 as f32 / scale, p.1 as f32 / scale));
                    }
                }
                warp_map(self, gpu, out)
            }
            PreparedRemapMap::CompactFixedPoint { scale_bits, points } => {
                if *scale_bits > 14 {
                    return Err("geometry: the compact scale is invalid".to_string());
                }
                let scale = (1u32 << *scale_bits) as f32;
                let mut out = Vec::with_capacity(ww * wh);
                for y in wy..wy + wh {
                    for x in wx..wx + ww {
                        let p = points[cut(x, y)];
                        out.push((f32::from(p.0) / scale, f32::from(p.1) / scale));
                    }
                }
                warp_map(self, gpu, out)
            }
            PreparedRemapMap::Affine(transform) => {
                let coef = affine_coef(*transform);
                self.warp(
                    gpu,
                    src,
                    window_region,
                    border,
                    sampler,
                    Points::Affine {
                        mode: POINT_GENERAL,
                    },
                    &coef,
                    None,
                )
            }
            PreparedRemapMap::Translation { dx, dy } => {
                let (dx, dy) = (*dx, *dy);
                if window.is_none()
                    && border == BorderMode::Clamp
                    && interpolation == Interpolation::Nearest
                    && dx.fract() == 0.0
                    && dy.fract() == 0.0
                    && dx >= i32::MIN as f32
                    && dx <= i32::MAX as f32
                    && dy >= i32::MIN as f32
                    && dy <= i32::MAX as f32
                {
                    return self.translate_clamp(gpu, src, dst_w, dst_h, dx as i32, dy as i32);
                }
                // The CPU's linear translation row does not refuse these:
                // its blend turns the NaN weights into zero bytes.
                if window.is_none()
                    && border == BorderMode::Clamp
                    && interpolation == Interpolation::Linear
                    && !(dx.is_finite() && dy.is_finite())
                {
                    src.validate()?;
                    return Ok(vec![0; dst_w * dst_h * src.bpp]);
                }
                if window.is_none()
                    && border == BorderMode::Clamp
                    && interpolation == Interpolation::Linear
                    && let Some((tx, ty)) = integer_translation(AffineTransform {
                        m: [[1.0, 0.0, dx], [0.0, 1.0, dy]],
                    })
                {
                    return self.translate_clamp(gpu, src, dst_w, dst_h, tx, ty);
                }
                let coef = affine_coef(AffineTransform {
                    m: [[1.0, 0.0, dx], [0.0, 1.0, dy]],
                });
                self.warp(
                    gpu,
                    src,
                    window_region,
                    border,
                    sampler,
                    Points::Affine {
                        mode: POINT_GENERAL,
                    },
                    &coef,
                    None,
                )
            }
        }
    }

    /// The CPU's `execute_translate_nearest_clamp_first_plane`.
    fn translate_clamp(
        &mut self,
        gpu: &GpuDevice,
        src: GeometryImage<'_>,
        dst_w: usize,
        dst_h: usize,
        tx: i32,
        ty: i32,
    ) -> Result<Vec<u8>, String> {
        self.move_image(gpu, src, dst_w, dst_h, [1, 0, tx], [0, 1, ty], true)
    }

    /// `FrameWarper::warp_affine` and `warp_affine_window`.
    #[allow(clippy::too_many_arguments)]
    pub fn warp_affine(
        &mut self,
        gpu: &GpuDevice,
        src: GeometryImage<'_>,
        dst_w: usize,
        dst_h: usize,
        window: Option<RectI>,
        transform: AffineTransform,
        interpolation: Interpolation,
        border: BorderMode,
    ) -> Result<Vec<u8>, String> {
        let region = window_of(window, dst_w, dst_h)?;
        let sampler = sampler_of(interpolation)?;
        let clamp = border == BorderMode::Clamp;
        let nearest = interpolation == Interpolation::Nearest;
        let linear = matches!(
            interpolation,
            Interpolation::Linear | Interpolation::LinearFixedPoint
        );
        let float_math = interpolation == Interpolation::Linear;
        let plain_identity = transform == AffineTransform::IDENTITY;
        if window.is_none() && nearest && clamp {
            if plain_identity {
                return self.copy_first_plane(gpu, src, dst_w, dst_h);
            }
            if let Some((tx, ty)) = integer_translation(transform) {
                return self.translate_clamp(gpu, src, dst_w, dst_h, tx, ty);
            }
            if let Some((sx, sy, tx, ty)) = axis_aligned(transform) {
                let coef = affine_coef(AffineTransform {
                    m: [[sx, 0.0, tx], [0.0, sy, ty]],
                });
                return self.warp(
                    gpu,
                    src,
                    region,
                    border,
                    sampler,
                    Points::Affine { mode: POINT_AXIS },
                    &coef,
                    None,
                );
            }
        }
        let route_fixed = (nearest || linear) && clamp;
        if window.is_none()
            && linear
            && clamp
            && float_math
            && let Some((tx, ty)) = affine_translation(transform)
        {
            if let Some((itx, ity)) = integer_translation(transform) {
                return self.translate_clamp(gpu, src, dst_w, dst_h, itx, ity);
            }
            let coef = affine_coef(AffineTransform {
                m: [[1.0, 0.0, tx], [0.0, 1.0, ty]],
            });
            return self.warp(
                gpu,
                src,
                region,
                border,
                sampler,
                Points::Affine {
                    mode: POINT_GENERAL,
                },
                &coef,
                None,
            );
        }
        if route_fixed && let Some(fixed) = fixed_affine(transform) {
            let mode = if nearest { FIXED_ROUND } else { FIXED_FLOAT };
            let (x_end, y_end) = (region.0 + region.2, region.1 + region.3);
            if fixed_row_fits([fixed[0], fixed[1], fixed[2]], x_end, y_end)
                && fixed_row_fits([fixed[3], fixed[4], fixed[5]], x_end, y_end)
            {
                let coef = i64_words(&fixed);
                return self.warp(
                    gpu,
                    src,
                    region,
                    border,
                    sampler,
                    Points::AffineFixed { mode },
                    &coef,
                    None,
                );
            }
            let points = fixed_affine_points(fixed, region, mode);
            return self.warp(
                gpu,
                src,
                region,
                border,
                sampler,
                Points::Uploaded,
                &[],
                Some(&points),
            );
        }
        let coef = affine_coef(transform);
        self.warp(
            gpu,
            src,
            region,
            border,
            sampler,
            Points::Affine {
                mode: POINT_GENERAL,
            },
            &coef,
            None,
        )
    }

    /// `FrameWarper::warp_perspective` and `warp_perspective_window`.
    #[allow(clippy::too_many_arguments)]
    pub fn warp_perspective(
        &mut self,
        gpu: &GpuDevice,
        src: GeometryImage<'_>,
        dst_w: usize,
        dst_h: usize,
        window: Option<RectI>,
        transform: PerspectiveTransform,
        interpolation: Interpolation,
        border: BorderMode,
    ) -> Result<Vec<u8>, String> {
        let region = window_of(window, dst_w, dst_h)?;
        let sampler = sampler_of(interpolation)?;
        let clamp = border == BorderMode::Clamp;
        let nearest = interpolation == Interpolation::Nearest;
        let linear = matches!(
            interpolation,
            Interpolation::Linear | Interpolation::LinearFixedPoint
        );
        if (nearest || linear)
            && clamp
            && let Some(fixed) = fixed_perspective(transform)
        {
            let (x_end, y_end) = (region.0 + region.2, region.1 + region.3);
            let fits = (0..3).all(|r| {
                fixed_row_fits(
                    [fixed[r * 3], fixed[r * 3 + 1], fixed[r * 3 + 2]],
                    x_end,
                    y_end,
                )
            });
            if fits {
                let coef = i64_words(&fixed);
                return self.warp(
                    gpu,
                    src,
                    region,
                    border,
                    sampler,
                    Points::PerspectiveFixed,
                    &coef,
                    None,
                );
            }
            let points = fixed_perspective_points(fixed, region);
            return self.warp(
                gpu,
                src,
                region,
                border,
                sampler,
                Points::Uploaded,
                &[],
                Some(&points),
            );
        }
        let coef: Vec<u8> = transform
            .m
            .iter()
            .flatten()
            .flat_map(|v| v.to_bits().to_le_bytes())
            .collect();
        self.warp(
            gpu,
            src,
            region,
            border,
            sampler,
            Points::Perspective,
            &coef,
            None,
        )
    }
}

fn affine_coef(t: AffineTransform) -> Vec<u8> {
    t.m.iter()
        .flatten()
        .flat_map(|v| v.to_bits().to_le_bytes())
        .collect()
}

fn fixed_affine(t: AffineTransform) -> Option<[i64; 6]> {
    Some([
        fixed_coeff(t.m[0][0])?,
        fixed_coeff(t.m[0][1])?,
        fixed_coeff(t.m[0][2])?,
        fixed_coeff(t.m[1][0])?,
        fixed_coeff(t.m[1][1])?,
        fixed_coeff(t.m[1][2])?,
    ])
}

fn fixed_perspective(t: PerspectiveTransform) -> Option<[i64; 9]> {
    Some([
        fixed_coeff(t.m[0][0])?,
        fixed_coeff(t.m[0][1])?,
        fixed_coeff(t.m[0][2])?,
        fixed_coeff(t.m[1][0])?,
        fixed_coeff(t.m[1][1])?,
        fixed_coeff(t.m[1][2])?,
        fixed_coeff(t.m[2][0])?,
        fixed_coeff(t.m[2][1])?,
        fixed_coeff(t.m[2][2])?,
    ])
}

/// The saturating fixed-point row walks of the CPU, for a transform whose
/// sums leave i64 (the kernels' sums are exact, not saturating).
fn fixed_affine_points(
    f: [i64; 6],
    region: (usize, usize, usize, usize),
    mode: u32,
) -> Vec<(f32, f32)> {
    let (wx, wy, ww, wh) = region;
    let mut out = Vec::with_capacity(ww * wh);
    for dy in wy..wy + wh {
        let mut x = f[0]
            .saturating_mul(wx as i64)
            .saturating_add(f[1].saturating_mul(dy as i64))
            .saturating_add(f[2]);
        let mut y = f[3]
            .saturating_mul(wx as i64)
            .saturating_add(f[4].saturating_mul(dy as i64))
            .saturating_add(f[5]);
        for _ in 0..ww {
            out.push(if mode == FIXED_ROUND {
                (fixed_round_to_i32(x), fixed_round_to_i32(y))
            } else {
                fixed_affine_point(x, y)
            });
            x = x.saturating_add(f[0]);
            y = y.saturating_add(f[3]);
        }
    }
    out
}

fn fixed_perspective_points(f: [i64; 9], region: (usize, usize, usize, usize)) -> Vec<(f32, f32)> {
    let (wx, wy, ww, wh) = region;
    let mut out = Vec::with_capacity(ww * wh);
    for dy in wy..wy + wh {
        let row = |m: [i64; 3]| {
            m[0].saturating_mul(wx as i64)
                .saturating_add(m[1].saturating_mul(dy as i64))
                .saturating_add(m[2])
        };
        let (mut x, mut y, mut w) = (
            row([f[0], f[1], f[2]]),
            row([f[3], f[4], f[5]]),
            row([f[6], f[7], f[8]]),
        );
        for _ in 0..ww {
            out.push(fixed_perspective_point(x, y, w));
            x = x.saturating_add(f[0]);
            y = y.saturating_add(f[3]);
            w = w.saturating_add(f[6]);
        }
    }
    out
}

/// The CPU's `build_linear_indices` as (first, weight) pairs.
fn linear_table(src_len: usize, dst_len: usize) -> Vec<u32> {
    let mut out = Vec::with_capacity(2 * dst_len);
    for d in 0..dst_len {
        let f = ((d as f64 + 0.5) * src_len as f64 / dst_len as f64 - 0.5)
            .clamp(0.0, (src_len - 1) as f64);
        let first = f.floor() as usize;
        out.push(first as u32);
        out.push(((f - first as f64) * 65_536.0).round().clamp(0.0, 65_536.0) as u32);
    }
    out
}

/// The CPU's ROI bilinear axis as (first, second, weight bits) triples.
fn linear_roi_table(origin: usize, len: usize, dst_len: usize, end: usize) -> Vec<u32> {
    let mut out = Vec::with_capacity(3 * dst_len);
    for d in 0..dst_len {
        let f = ((d as f32 + 0.5) * len as f32 / dst_len as f32 - 0.5).clamp(0.0, (len - 1) as f32);
        let first = origin + f.floor() as usize;
        let second = (first + 1).min(end - 1);
        out.push(first as u32);
        out.push(second as u32);
        out.push((f - f.floor()).to_bits());
    }
    out
}

/// The CPU's cubic and Lanczos3 resize axis: `taps` absolute source indices,
/// then their 11-bit weights (as i32), per output coordinate.
fn kernel_table(cubic: bool, origin: usize, src_len: usize, dst_len: usize) -> Vec<u32> {
    let taps = if cubic { 4usize } else { 6 };
    let lead = if cubic { 1i64 } else { 2 };
    let mut out = Vec::with_capacity(2 * taps * dst_len);
    let scale = 1.0 / (dst_len as f64 / src_len as f64);
    let last = src_len as i64 - 1;
    let mut indices = vec![0u32; taps];
    let mut coefs = vec![0u32; taps];
    for d in 0..dst_len {
        let f = ((d as f64 + 0.5) * scale - 0.5) as f32;
        let s = f.floor();
        let weights = if cubic {
            let w = cubic_weights(f - s);
            [w[0], w[1], w[2], w[3], 0.0, 0.0]
        } else {
            lanczos3_weights(f - s)
        };
        let first = s as i64 - lead;
        for k in 0..taps {
            let tap = (first + k as i64).clamp(0, last) as usize;
            indices[k] = (origin + tap) as u32;
            coefs[k] = i32::from((weights[k] * 2048.0).round_ties_even() as i16) as u32;
        }
        out.extend_from_slice(&indices);
        out.extend_from_slice(&coefs);
    }
    out
}

/// The CPU's `cubic_weights` (`interp_weights.rs`).
fn cubic_weights(x: f32) -> [f32; 4] {
    const A: f32 = -0.75;
    let w0 = ((A * (x + 1.0) - 5.0 * A) * (x + 1.0) + 8.0 * A) * (x + 1.0) - 4.0 * A;
    let w1 = ((A + 2.0) * x - (A + 3.0)) * x * x + 1.0;
    let w2 = ((A + 2.0) * (1.0 - x) - (A + 3.0)) * (1.0 - x) * (1.0 - x) + 1.0;
    [w0, w1, w2, 1.0 - w0 - w1 - w2]
}

/// The CPU's `lanczos3_weights` (`interp_weights.rs`).
fn lanczos3_weights(x: f32) -> [f32; 6] {
    use core::f64::consts::PI;
    const HALF: f64 = 0.5;
    const ROOT3_2: f64 = 0.866_025_403_784_438_6;
    const COS_K: [f64; 6] = [-HALF, HALF, 1.0, HALF, -HALF, -1.0];
    const SIN_K: [f64; 6] = [ROOT3_2, ROOT3_2, 0.0, -ROOT3_2, -ROOT3_2, 0.0];
    let x = f64::from(x);
    let s1 = (PI * x).sin();
    let (s3, c3) = (PI * x / 3.0).sin_cos();
    let mut weights = [0.0f64; 6];
    let mut sum = 0.0f64;
    for (i, weight) in weights.iter_mut().enumerate() {
        let t = x + 2.0 - i as f64;
        *weight = if t.abs() < 1e-9 {
            1.0
        } else {
            let sin_pi_t = if i % 2 == 0 { s1 } else { -s1 };
            let sin_pi_t3 = s3 * COS_K[i] + c3 * SIN_K[i];
            3.0 * sin_pi_t * sin_pi_t3 / (PI * PI * t * t)
        };
        sum += *weight;
    }
    let mut out = [0.0f32; 6];
    for (out, weight) in out.iter_mut().zip(weights) {
        *out = (weight / sum) as f32;
    }
    out
}
