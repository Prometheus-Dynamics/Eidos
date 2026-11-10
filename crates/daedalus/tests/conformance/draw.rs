//! The `draw.overlays` cases: each eidos-draw op on frames of every format it
//! writes (the reference and this build's CPU path, tight and strided), and
//! its GPU path (`eidos_daedalus::gpu::GpuDraw`), byte for byte.
//!
//! Each op lists its jobs once and both paths walk that list. A job is listed
//! with whether the CPU must refuse it (a source or mask of the wrong size);
//! the CPU half asserts that, so no job passes because both sides refused it.
//! The primitive scenes overlap on purpose: order and blending are what the
//! tile painter must reproduce.

use eidos_aruco::{ArucoDetection2d, ArucoDetections, ArucoQuad};
use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DevicePose, DistortionCoefficients, LensModel, Rotation3,
    Translation3,
};
use eidos_contour::{Contour, Contours};
use eidos_core::{EidosError, FrameLease, HeatMapFrame, MaskFrame, OverlayFrame};
use eidos_draw::{
    BlendMode, ClipMode, ComponentLabelDrawArgs, ComponentLabelDrawer, ComponentLabelStyle,
    ContourDrawArgs, ContourDrawer, DetectionDrawArgs, DetectionDrawer, DrawArgs, DrawConfig,
    DrawPrimitive, FlowVectorDrawArgs, FlowVectorDrawer, FlowVectorStyle, FrameOverlay,
    FrameOverlayArgs, HeatMapColorMap, HeatMapDrawArgs, HeatMapDrawer, HeatMapStyle,
    LabelMapDrawArgs, LabelMapDrawer, LabelMapStyle, LabelMapView, LineType, MaskOverlay,
    MaskOverlayArgs, PointF, PointI, PoseAxesDrawArgs, PoseAxesDrawer, PoseAxesStyle,
    PreparedDrawBatch, PreparedDrawBatchArgs, PreparedFrameOverlayArgs, PreparedMaskOverlayArgs,
    PreparedOverlayWindow, PrimitiveDrawer, Quad, RectI, Rgba8, RotatedRect, SizeF, Stroke,
};
use eidos_mask::{Component, Components};
use eidos_motion::{FlowVector, MotionPoint, SparseFlowObservation, SparseFlowStatus};

use super::filter_ops::outcome;
use super::motion::{Layout, both_routes, frame_of, grey_of, layout_bytes, tight_bytes, xorshift};
use super::{Input, Output};

#[cfg(feature = "gpu")]
use eidos_daedalus::gpu::{DrawImage, DrawSurface, GpuDraw};
#[cfg(feature = "gpu")]
use eidos_frame::PackedChannels;

#[cfg(feature = "gpu")]
type Device = eidos_daedalus::gpu::GpuDevice;

const SIZES: [(usize, usize); 9] = [
    (1, 1),
    (3, 1),
    (1, 5),
    (2, 2),
    (17, 9),
    (33, 2),
    (40, 33),
    (130, 37),
    (211, 97),
];

/// One noise input per size; the frames are built from its size.
pub(super) fn draw_inputs() -> Vec<Input> {
    SIZES
        .iter()
        .map(|&(w, h)| Input::grey(format!("draw {w}x{h}"), w, h, vec![0; w * h]))
        .collect()
}

const PACKED: [Layout; 4] = [Layout::Rgb, Layout::Bgr, Layout::Rgba, Layout::Bgra];
const DRAWN: [Layout; 6] = [
    Layout::Rgb,
    Layout::Bgr,
    Layout::Rgba,
    Layout::Bgra,
    Layout::Grey,
    Layout::R8,
];

/// A destination frame: its layout, size and tight bytes.
#[derive(Clone)]
struct Surface {
    layout: Layout,
    w: usize,
    h: usize,
    bytes: Vec<u8>,
}

fn is_small(input: &Input) -> bool {
    input.width * input.height <= 40 * 33
}

fn seed_of(input: &Input, salt: u64) -> u64 {
    (input.width as u64) << 32 ^ (input.height as u64) << 8 ^ salt ^ 0x51
}

fn surface(layout: Layout, w: usize, h: usize, seed: &mut u64) -> Surface {
    Surface {
        layout,
        w,
        h,
        bytes: layout_bytes(layout, w, h, seed),
    }
}

/// A job's parameters, the frame it draws on and whether the CPU must refuse it.
type Job<P> = (Surface, P, bool);

/// A mask with its size, the color and the blend.
type MaskJob = (Vec<u8>, usize, usize, Rgba8, BlendMode);
/// A heat map with its size, the style and the blend.
type HeatJob = (Vec<u8>, usize, usize, HeatMapStyle, BlendMode);
/// Labels with their map's size, the style and the blend.
type LabelJob = (Vec<u32>, usize, usize, LabelMapStyle, BlendMode);

fn expect_refused<T>(result: &Result<T, EidosError>, refused: bool) {
    assert_eq!(
        result.is_err(),
        refused,
        "a job's refusal is not what it lists"
    );
}

/// Runs each job's CPU path, tight and strided.
fn run_cpu<P>(
    jobs: &[Job<P>],
    apply: impl Fn(&P, &mut FrameLease) -> Result<(), EidosError>,
) -> Output {
    let mut out = Vec::new();
    for (surface, params, refused) in jobs {
        out.extend(both_routes(|pad| {
            let mut frame = frame_of(surface.layout, surface.w, surface.h, &surface.bytes, pad);
            let result = apply(params, &mut frame);
            expect_refused(&result, *refused);
            outcome(
                result.map(|()| tight_bytes(&frame, surface.w * surface.layout.bpp(), surface.h)),
            )
        }));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn run_gpu<P>(
    device: &Device,
    jobs: &[Job<P>],
    apply: impl Fn(&mut GpuDraw, &Device, &P, DrawImage<'_>) -> Result<Vec<u8>, String>,
) -> Output {
    let mut kernel = GpuDraw::new(device).expect("kernel");
    let mut out = Vec::new();
    for (surface, params, _) in jobs {
        let image = DrawImage {
            surface: draw_surface(surface.layout),
            width: surface.w,
            height: surface.h,
            data: &surface.bytes,
        };
        out.extend(outcome(apply(&mut kernel, device, params, image)));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn channels_of(layout: Layout) -> PackedChannels {
    match layout {
        Layout::Rgb => PackedChannels::Rgb,
        Layout::Bgr => PackedChannels::Bgr,
        Layout::Rgba => PackedChannels::Rgba,
        Layout::Bgra => PackedChannels::Bgra,
        _ => unreachable!("not a packed layout"),
    }
}

#[cfg(feature = "gpu")]
fn draw_surface(layout: Layout) -> DrawSurface {
    match layout {
        Layout::Grey | Layout::R8 => DrawSurface::Luma,
        _ => DrawSurface::Packed(channels_of(layout)),
    }
}

#[cfg(feature = "gpu")]
fn packed_dst(image: DrawImage<'_>) -> (PackedChannels, &[u8]) {
    let DrawSurface::Packed(channels) = image.surface else {
        unreachable!("an overlay destination is packed")
    };
    (channels, image.data)
}

fn config(blend: BlendMode, thickness: u32, line_type: LineType) -> DrawConfig {
    DrawConfig {
        clip: ClipMode::Clip,
        blend,
        stroke: Stroke {
            thickness,
            line_type,
        },
    }
}

const BLENDS: [BlendMode; 3] = [
    BlendMode::Replace,
    BlendMode::SourceOver,
    BlendMode::Additive,
];

fn plain(blend: BlendMode) -> DrawConfig {
    config(blend, 1, LineType::Connected8)
}

/// The strokes: plain, thick and anti-aliased, in every blend.
fn configs(small: bool) -> Vec<DrawConfig> {
    let mut out = vec![
        plain(BlendMode::Replace),
        plain(BlendMode::SourceOver),
        config(BlendMode::SourceOver, 2, LineType::AntiAliased),
    ];
    if small {
        out.extend([
            plain(BlendMode::Additive),
            config(BlendMode::Replace, 3, LineType::Connected8),
            config(BlendMode::Additive, 1, LineType::AntiAliased),
            config(BlendMode::Replace, 5, LineType::AntiAliased),
        ]);
    }
    out
}

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Rgba8 {
    Rgba8 { r, g, b, a }
}

const INK: [(u8, u8, u8, u8); 5] = [
    (250, 40, 30, 255),
    (20, 240, 60, 128),
    (30, 40, 250, 200),
    (200, 200, 60, 40),
    (9, 180, 90, 0),
];

fn ink(k: usize) -> Rgba8 {
    let (r, g, b, a) = INK[k % INK.len()];
    rgba(r, g, b, a)
}

fn pt(x: i32, y: i32) -> PointI {
    PointI { x, y }
}

fn ptf(x: f32, y: f32) -> PointF {
    PointF { x, y }
}

/// A random coordinate near a frame of `limit` pixels, sometimes well outside.
fn around(seed: &mut u64, limit: usize) -> i32 {
    let r = xorshift(seed);
    let span = limit as i32 + 8;
    let base = ((r >> 16) as u32 % span as u32) as i32 - 4;
    match r % 7 {
        0 => base - 200,
        1 => base + 200,
        _ => base,
    }
}

/// Overlapping primitives of every kind, some leaving the frame.
fn scene(w: usize, h: usize, seed: &mut u64) -> Vec<DrawPrimitive> {
    let (iw, ih) = (w as i32, h as i32);
    let (cx, cy) = (iw / 2, ih / 2);
    let mut out = vec![
        DrawPrimitive::Rect {
            rect: RectI {
                x: 1,
                y: 1,
                // Half the frame: the rest keeps its noise for the later
                // primitives to blend over.
                width: (iw / 2).max(1) as u32,
                height: (ih - 1).max(1) as u32,
            },
            color: ink(1),
            filled: true,
        },
        DrawPrimitive::Rect {
            rect: RectI {
                x: -3,
                y: cy,
                width: iw as u32 + 6,
                height: 1,
            },
            color: ink(0),
            filled: true,
        },
        DrawPrimitive::Rect {
            rect: RectI {
                x: cx,
                y: 0,
                width: 1,
                height: (ih as u32).max(1),
            },
            color: ink(2),
            filled: false,
        },
        DrawPrimitive::Rect {
            rect: RectI {
                x: 0,
                y: 0,
                width: w as u32,
                height: h as u32,
            },
            color: ink(3),
            filled: false,
        },
        DrawPrimitive::Rect {
            rect: RectI {
                x: 2,
                y: 3,
                width: 0,
                height: 4,
            },
            color: ink(0),
            filled: true,
        },
        DrawPrimitive::Rect {
            rect: RectI {
                x: 1,
                y: ih - 2,
                width: 3,
                height: 1,
            },
            color: ink(4),
            filled: true,
        },
        DrawPrimitive::Line {
            start: pt(-4, cy),
            end: pt(iw + 4, cy),
            color: ink(0),
        },
        DrawPrimitive::Line {
            start: pt(iw + 2, 1),
            end: pt(-2, 1),
            color: ink(4),
        },
        DrawPrimitive::Line {
            start: pt(cx, -3),
            end: pt(cx, ih + 3),
            color: ink(2),
        },
        DrawPrimitive::Line {
            start: pt(0, 0),
            end: pt(iw - 1, ih - 1),
            color: ink(0),
        },
        DrawPrimitive::Line {
            start: pt(iw + 5, -6),
            end: pt(-7, ih + 4),
            color: ink(1),
        },
        DrawPrimitive::Line {
            start: pt(cx, cy),
            end: pt(cx, cy),
            color: ink(0),
        },
        DrawPrimitive::Point {
            point: pt(cx, cy),
            color: ink(4),
        },
        DrawPrimitive::Point {
            point: pt(-1, 0),
            color: ink(0),
        },
        DrawPrimitive::Point {
            point: pt(iw - 1, ih - 1),
            color: ink(2),
        },
        DrawPrimitive::Arrow {
            start: pt(2, ih - 1),
            end: pt(iw - 2, 1),
            color: ink(0),
            head_len: 5,
        },
        DrawPrimitive::Arrow {
            start: pt(1, 1),
            end: pt(1, 1),
            color: ink(1),
            head_len: 3,
        },
        DrawPrimitive::Vector {
            start: pt(cx, cy),
            dx: 7,
            dy: -5,
            color: ink(2),
            head_len: 2,
        },
        DrawPrimitive::Track {
            previous: pt(iw - 1, cy),
            current: pt(cx, 0),
            color: ink(3),
            head_len: 4,
        },
        DrawPrimitive::Circle {
            center: pt(cx, cy),
            radius: 6,
            color: ink(1),
            filled: true,
        },
        DrawPrimitive::Circle {
            center: pt(cx, cy),
            radius: 9,
            color: ink(0),
            filled: false,
        },
        DrawPrimitive::Circle {
            center: pt(-1, cy),
            radius: 4,
            color: ink(2),
            filled: false,
        },
        DrawPrimitive::Circle {
            center: pt(cx, 0),
            radius: 0,
            color: ink(0),
            filled: false,
        },
        DrawPrimitive::Ellipse {
            center: pt(cx, cy),
            radius_x: 9,
            radius_y: 4,
            color: ink(3),
            filled: true,
        },
        DrawPrimitive::Ellipse {
            center: pt(cx + 2, cy),
            radius_x: 6,
            radius_y: 11,
            color: ink(0),
            filled: false,
        },
        DrawPrimitive::Ellipse {
            center: pt(1, 1),
            radius_x: 0,
            radius_y: 3,
            color: ink(0),
            filled: true,
        },
        DrawPrimitive::Ellipse {
            center: pt(cx, cy),
            radius_x: 20,
            radius_y: 14,
            color: ink(1),
            filled: false,
        },
        DrawPrimitive::Crosshair {
            center: pt(cx, cy),
            arm: 5,
            color: ink(2),
        },
        DrawPrimitive::Keypoint {
            point: pt(cx + 3, cy - 2),
            radius: 3,
            color: ink(1),
        },
        DrawPrimitive::Frustum {
            corners: [
                pt(1, 1),
                pt(iw - 1, 2),
                pt(iw - 2, ih - 1),
                pt(2, ih - 2),
                pt(cx - 2, cy - 2),
                pt(cx + 2, cy - 2),
                pt(cx + 2, cy + 2),
                pt(cx - 2, cy + 2),
            ],
            color: ink(0),
        },
        DrawPrimitive::Points {
            points: vec![pt(0, 0), pt(0, 0), pt(iw - 1, 0), pt(5, 5), pt(iw + 2, 1)],
            color: ink(1),
        },
        DrawPrimitive::Polyline {
            points: vec![pt(0, ih - 1), pt(cx, 0), pt(iw - 1, ih - 1)],
            closed: false,
            color: ink(2),
        },
        DrawPrimitive::Polyline {
            points: vec![pt(1, 1), pt(iw - 2, 1), pt(cx, ih - 2)],
            closed: true,
            color: ink(0),
        },
        DrawPrimitive::Polyline {
            points: vec![pt(2, 2)],
            closed: true,
            color: ink(0),
        },
        // Concave and self-crossing fills, an edge exactly on a pixel centre
        // column, fills past the frame.
        DrawPrimitive::Polygon {
            points: vec![
                pt(2, 1),
                pt(iw - 1, 3),
                pt(cx, cy),
                pt(iw - 2, ih - 1),
                pt(1, ih - 2),
            ],
            color: ink(1),
            filled: true,
        },
        DrawPrimitive::Polygon {
            points: vec![pt(0, 0), pt(iw + 3, ih + 2), pt(iw + 3, -2), pt(-2, ih + 2)],
            color: ink(2),
            filled: true,
        },
        DrawPrimitive::Polygon {
            points: vec![pt(1, 1), pt(4, 1)],
            color: ink(0),
            filled: true,
        },
        // Two points: no fill, however it is filled; the edges cross on
        // whole columns.
        DrawPrimitive::Polygon {
            points: vec![pt(2, 0), pt(2, 6)],
            color: ink(1),
            filled: true,
        },
        DrawPrimitive::Polygon {
            points: vec![pt(cx, 0), pt(cx + 4, 4), pt(cx - 4, 4)],
            color: ink(3),
            filled: false,
        },
        DrawPrimitive::Quad {
            quad: Quad {
                corners: [
                    ptf(1.5, 1.2),
                    ptf(iw as f32 - 1.4, 1.5),
                    ptf(iw as f32 - 2.5, ih as f32 - 1.5),
                    ptf(2.5, ih as f32 - 2.5),
                ],
            },
            color: ink(1),
            filled: true,
        },
        DrawPrimitive::RotatedRect {
            rect: RotatedRect {
                center: ptf(cx as f32, cy as f32),
                size: SizeF {
                    width: 11.0,
                    height: 5.0,
                },
                angle_degrees: 30.0,
            },
            color: ink(0),
            filled: false,
        },
    ];
    // Random segments and arrows through the frame, some leaving it, for
    // the walk's closed form and the stroke's band in every octant.
    for k in 0..12 {
        let start = pt(around(seed, w), around(seed, h));
        let end = pt(around(seed, w), around(seed, h));
        out.push(DrawPrimitive::Line {
            start,
            end,
            color: ink(k),
        });
        if k % 3 == 0 {
            out.push(DrawPrimitive::Arrow {
                start: end,
                end: start,
                color: ink(k + 1),
                head_len: 3 + k as u32 % 4,
            });
        }
    }
    out
}

fn primitive_jobs(input: &Input) -> Vec<Job<(Vec<DrawPrimitive>, DrawConfig)>> {
    let (w, h) = (input.width, input.height);
    let small = is_small(input);
    let mut seed = seed_of(input, 1);
    let primitives = scene(w, h, &mut seed);
    let mut jobs = Vec::new();
    for layout in DRAWN {
        let surface = surface(layout, w, h, &mut seed);
        for cfg in configs(small || layout == Layout::Rgba) {
            jobs.push((surface.clone(), (primitives.clone(), cfg), false));
        }
    }
    jobs
}

pub(super) fn primitives_cpu(input: &Input) -> Output {
    run_cpu(&primitive_jobs(input), |(primitives, cfg), frame| {
        let mut drawer = PrimitiveDrawer::new(*cfg);
        let direct = {
            let mut copy = clone_frame(frame);
            drawer
                .apply(DrawArgs {
                    frame: &mut copy,
                    primitives,
                })
                .map(|()| copy)
        }?;
        let batch = PreparedDrawBatch::new(primitives.clone());
        drawer.apply_batch(PreparedDrawBatchArgs {
            frame,
            batch: &batch,
        })?;
        let row = frame.descriptor().width as usize * bpp_of(frame);
        let h = frame.descriptor().height as usize;
        assert_eq!(
            tight_bytes(&direct, row, h),
            tight_bytes(frame, row, h),
            "the direct and prepared-batch routes differ"
        );
        Ok(())
    })
}

/// A deep copy of `frame`, same layout and stride.
fn clone_frame(frame: &FrameLease) -> FrameLease {
    let width = frame.descriptor().width as usize;
    let height = frame.descriptor().height as usize;
    let layout = layout_of(frame);
    let bytes = tight_bytes(frame, width * layout.bpp(), height);
    frame_of(layout, width, height, &bytes, 0)
}

fn layout_of(frame: &FrameLease) -> Layout {
    use eidos_core::FourCc;
    match frame.descriptor().fourcc {
        FourCc::RGB3 | FourCc::RG24 => Layout::Rgb,
        FourCc::BGR3 | FourCc::BG24 => Layout::Bgr,
        FourCc::RGBA => Layout::Rgba,
        FourCc::BGRA => Layout::Bgra,
        FourCc::R8 => Layout::R8,
        _ => Layout::Grey,
    }
}

fn bpp_of(frame: &FrameLease) -> usize {
    layout_of(frame).bpp()
}

#[cfg(feature = "gpu")]
pub(super) fn primitives_gpu(device: &Device, input: &Input) -> Output {
    run_gpu(
        device,
        &primitive_jobs(input),
        |kernel, d, (primitives, cfg), image| kernel.primitives(d, image, primitives, *cfg),
    )
}

// ------------------------------------------------------------ frame overlays

fn overlay_frame_jobs(input: &Input) -> Vec<Job<(Surface, BlendMode)>> {
    let (w, h) = (input.width, input.height);
    let mut seed = seed_of(input, 2);
    let mut jobs = Vec::new();
    let pairs: &[(Layout, Layout)] = if is_small(input) {
        &[
            (Layout::Rgb, Layout::Rgb),
            (Layout::Rgb, Layout::Bgr),
            (Layout::Rgb, Layout::Rgba),
            (Layout::Rgb, Layout::Bgra),
            (Layout::Bgr, Layout::Bgr),
            (Layout::Bgr, Layout::Rgb),
            (Layout::Bgr, Layout::Rgba),
            (Layout::Bgr, Layout::Bgra),
            (Layout::Rgba, Layout::Rgba),
            (Layout::Rgba, Layout::Bgra),
            (Layout::Rgba, Layout::Rgb),
            (Layout::Rgba, Layout::Bgr),
            (Layout::Bgra, Layout::Bgra),
            (Layout::Bgra, Layout::Rgba),
            (Layout::Bgra, Layout::Rgb),
            (Layout::Bgra, Layout::Bgr),
        ]
    } else {
        &[(Layout::Rgba, Layout::Rgba), (Layout::Rgb, Layout::Bgra)]
    };
    for &(src_layout, dst_layout) in pairs {
        let dst = surface(dst_layout, w, h, &mut seed);
        let src = surface(src_layout, w, h, &mut seed);
        for blend in BLENDS {
            jobs.push((dst.clone(), (src.clone(), blend), false));
        }
    }
    // A source of another size is refused.
    let dst = surface(Layout::Rgba, w, h, &mut seed);
    let src = surface(Layout::Rgba, w, h + 1, &mut seed);
    jobs.push((dst, (src, BlendMode::SourceOver), true));
    jobs
}

fn overlay_of(src: &Surface, pad: usize) -> OverlayFrame {
    OverlayFrame::from_frame_unchecked(frame_of(src.layout, src.w, src.h, &src.bytes, pad))
}

pub(super) fn overlay_frame_cpu(input: &Input) -> Output {
    run_cpu(&overlay_frame_jobs(input), |(src, blend), frame| {
        let overlay = overlay_of(src, 1);
        let mut op = FrameOverlay::new(plain(*blend));
        let mut prepared = clone_frame(frame);
        op.apply_prepared(PreparedFrameOverlayArgs {
            src: &overlay,
            dst: &mut prepared,
            window: PreparedOverlayWindow::from_overlay_frame(&overlay),
        })?;
        op.apply(FrameOverlayArgs {
            src: &overlay,
            dst: frame,
        })?;
        let row = frame.descriptor().width as usize * bpp_of(frame);
        let h = frame.descriptor().height as usize;
        assert_eq!(
            tight_bytes(&prepared, row, h),
            tight_bytes(frame, row, h),
            "the plain and prepared routes differ"
        );
        Ok(())
    })
}

#[cfg(feature = "gpu")]
pub(super) fn overlay_frame_gpu(device: &Device, input: &Input) -> Output {
    run_gpu(
        device,
        &overlay_frame_jobs(input),
        |kernel, d, (src, blend), image| {
            kernel.overlay_frame(
                d,
                (channels_of(src.layout), &src.bytes),
                packed_dst(image),
                image.width,
                image.height,
                *blend,
            )
        },
    )
}

// ------------------------------------------------------------- mask overlays

fn mask_colors() -> [Rgba8; 4] {
    [
        rgba(10, 200, 50, 255),
        rgba(10, 200, 50, 128),
        rgba(10, 200, 50, 0),
        rgba(255, 255, 255, 7),
    ]
}

fn mask_bytes(w: usize, h: usize, seed: &mut u64) -> Vec<u8> {
    (0..w * h)
        .map(|_| {
            let v = xorshift(seed);
            if v & 3 == 0 { 0 } else { (v >> 16) as u8 | 1 }
        })
        .collect()
}

fn overlay_mask_jobs(input: &Input) -> Vec<Job<MaskJob>> {
    let (w, h) = (input.width, input.height);
    let mut seed = seed_of(input, 3);
    let mut jobs = Vec::new();
    let colors = mask_colors();
    let layouts: &[Layout] = if is_small(input) {
        &PACKED
    } else {
        &[Layout::Rgba, Layout::Bgr]
    };
    for &layout in layouts {
        let dst = surface(layout, w, h, &mut seed);
        for blend in BLENDS {
            for color in colors {
                jobs.push((
                    dst.clone(),
                    (mask_bytes(w, h, &mut seed), w, h, color, blend),
                    false,
                ));
            }
        }
    }
    // A mask of another size is refused.
    let dst = surface(Layout::Rgb, w, h, &mut seed);
    jobs.push((
        dst,
        (
            vec![1; (w + 1) * h],
            w + 1,
            h,
            colors[0],
            BlendMode::Replace,
        ),
        true,
    ));
    jobs
}

pub(super) fn overlay_mask_cpu(input: &Input) -> Output {
    run_cpu(
        &overlay_mask_jobs(input),
        |(mask, mw, mh, color, blend), frame| {
            let mask = MaskFrame::from_frame_unchecked(grey_of(mask, *mw, *mh, 2));
            let mut op = MaskOverlay::new(*color, plain(*blend));
            let mut prepared = clone_frame(frame);
            op.apply_prepared(PreparedMaskOverlayArgs {
                frame: &mut prepared,
                mask: &mask,
                window: PreparedOverlayWindow::from_mask(&mask),
            })?;
            op.apply(MaskOverlayArgs { frame, mask: &mask })?;
            let row = frame.descriptor().width as usize * bpp_of(frame);
            let h = frame.descriptor().height as usize;
            assert_eq!(
                tight_bytes(&prepared, row, h),
                tight_bytes(frame, row, h),
                "the plain and prepared routes differ"
            );
            Ok(())
        },
    )
}

#[cfg(feature = "gpu")]
pub(super) fn overlay_mask_gpu(device: &Device, input: &Input) -> Output {
    run_gpu(
        device,
        &overlay_mask_jobs(input),
        |kernel, d, (mask, _, _, color, blend), image| {
            kernel.overlay_mask(
                d,
                mask,
                packed_dst(image),
                image.width,
                image.height,
                *color,
                *blend,
            )
        },
    )
}

// ---------------------------------------------------------- heat, label maps

fn heat_styles() -> Vec<HeatMapStyle> {
    let style = |color_map, min_value, max_value, alpha| HeatMapStyle {
        color_map,
        min_value,
        max_value,
        alpha,
    };
    vec![
        // The full range (the CPU's vector route).
        style(HeatMapColorMap::BlueRed, 0, 255, 255),
        style(HeatMapColorMap::Grayscale, 0, 255, 90),
        // Any other range normalizes per value and saturates past its end;
        // one starting at 255 maps everything to 0.
        style(HeatMapColorMap::BlueRed, 50, 60, 200),
        style(HeatMapColorMap::Grayscale, 100, 101, 255),
        style(HeatMapColorMap::BlueRed, 7, 7, 128),
        style(HeatMapColorMap::Grayscale, 200, 10, 0),
        style(HeatMapColorMap::Grayscale, 255, 255, 255),
        style(HeatMapColorMap::BlueRed, 255, 0, 77),
        style(HeatMapColorMap::BlueRed, 254, 255, 200),
    ]
}

fn heat_map_jobs(input: &Input) -> Vec<Job<HeatJob>> {
    let (w, h) = (input.width, input.height);
    let mut seed = seed_of(input, 4);
    let mut jobs = Vec::new();
    let layouts: &[Layout] = if is_small(input) {
        &PACKED
    } else {
        &[Layout::Bgra]
    };
    for &layout in layouts {
        let dst = surface(layout, w, h, &mut seed);
        let heat = layout_bytes(Layout::Grey, w, h, &mut seed);
        for style in heat_styles() {
            for blend in BLENDS {
                jobs.push((dst.clone(), (heat.clone(), w, h, style, blend), false));
            }
        }
    }
    let dst = surface(Layout::Rgb, w, h, &mut seed);
    jobs.push((
        dst,
        (
            vec![3; w * (h + 1)],
            w,
            h + 1,
            HeatMapStyle::default(),
            BlendMode::Replace,
        ),
        true,
    ));
    jobs
}

pub(super) fn heat_map_cpu(input: &Input) -> Output {
    run_cpu(
        &heat_map_jobs(input),
        |(heat, hw, hh, style, blend), frame| {
            let heatmap = HeatMapFrame::from_frame_unchecked(grey_of(heat, *hw, *hh, 1));
            HeatMapDrawer::new(*style, plain(*blend)).apply(HeatMapDrawArgs {
                frame,
                heatmap: &heatmap,
            })
        },
    )
}

#[cfg(feature = "gpu")]
pub(super) fn heat_map_gpu(device: &Device, input: &Input) -> Output {
    run_gpu(
        device,
        &heat_map_jobs(input),
        |kernel, d, (heat, _, _, style, blend), image| {
            kernel.heat_map(
                d,
                heat,
                packed_dst(image),
                image.width,
                image.height,
                *style,
                *blend,
            )
        },
    )
}

fn label_styles() -> Vec<LabelMapStyle> {
    vec![
        LabelMapStyle {
            background: None,
            alpha: 255,
        },
        LabelMapStyle {
            background: None,
            alpha: 130,
        },
        LabelMapStyle {
            background: Some(rgba(1, 2, 3, 200)),
            alpha: 64,
        },
        LabelMapStyle {
            background: Some(rgba(40, 50, 60, 0)),
            alpha: 255,
        },
    ]
}

fn label_values(w: usize, h: usize, seed: &mut u64) -> Vec<u32> {
    (0..w * h)
        .map(|_| {
            let v = xorshift(seed);
            match v % 5 {
                0 => 0,
                1 => 1,
                2 => (v >> 32) as u32,
                _ => (v >> 8) as u32 & 0xff,
            }
        })
        .collect()
}

fn label_map_jobs(input: &Input) -> Vec<Job<LabelJob>> {
    let (w, h) = (input.width, input.height);
    let mut seed = seed_of(input, 5);
    let mut jobs = Vec::new();
    let layouts: &[Layout] = if is_small(input) {
        &PACKED
    } else {
        &[Layout::Rgba]
    };
    for &layout in layouts {
        let dst = surface(layout, w, h, &mut seed);
        let labels = label_values(w, h, &mut seed);
        for style in label_styles() {
            for blend in BLENDS {
                jobs.push((dst.clone(), (labels.clone(), w, h, style, blend), false));
            }
        }
    }
    let dst = surface(Layout::Bgr, w, h, &mut seed);
    jobs.push((
        dst,
        (
            vec![1; w * h],
            w + 2,
            h,
            LabelMapStyle::default(),
            BlendMode::Replace,
        ),
        true,
    ));
    let dst = surface(Layout::Bgr, w, h, &mut seed);
    jobs.push((
        dst,
        (
            vec![1; (w * h).saturating_sub(1)],
            w,
            h,
            LabelMapStyle::default(),
            BlendMode::Replace,
        ),
        true,
    ));
    jobs
}

pub(super) fn label_map_cpu(input: &Input) -> Output {
    run_cpu(
        &label_map_jobs(input),
        |(labels, lw, lh, style, blend), frame| {
            LabelMapDrawer::new(*style, plain(*blend)).apply(LabelMapDrawArgs {
                frame,
                labels: LabelMapView {
                    labels,
                    width: *lw as u32,
                    height: *lh as u32,
                },
            })
        },
    )
}

#[cfg(feature = "gpu")]
pub(super) fn label_map_gpu(device: &Device, input: &Input) -> Output {
    run_gpu(
        device,
        &label_map_jobs(input),
        |kernel, d, (labels, lw, lh, style, blend), image| {
            if *lw != image.width || *lh != image.height {
                return Err("draw: label map size".to_string());
            }
            kernel.label_map(
                d,
                labels,
                packed_dst(image),
                image.width,
                image.height,
                *style,
                *blend,
            )
        },
    )
}

// ------------------------------------------------------ the adapters' scenes

fn scene_configs(small: bool) -> Vec<DrawConfig> {
    let mut out = vec![plain(BlendMode::Replace), plain(BlendMode::SourceOver)];
    if small {
        out.push(config(BlendMode::Additive, 2, LineType::AntiAliased));
        out.push(config(BlendMode::SourceOver, 2, LineType::AntiAliased));
        out.push(config(BlendMode::Replace, 3, LineType::Connected8));
    }
    out
}

/// Every drawable layout, the small inputs with all its configs.
fn surfaces_with_configs(input: &Input, salt: u64) -> Vec<(Surface, DrawConfig)> {
    let (w, h) = (input.width, input.height);
    let mut seed = seed_of(input, salt);
    let mut out = Vec::new();
    for layout in DRAWN {
        let surface = surface(layout, w, h, &mut seed);
        for cfg in scene_configs(is_small(input)) {
            out.push((surface.clone(), cfg));
        }
    }
    out
}

fn contour_scene(input: &Input) -> Contours {
    let (w, h) = (input.width as i32, input.height as i32);
    Contours {
        items: vec![
            Contour {
                points: vec![pt(0, 0), pt(w - 1, h / 2), pt(w / 2, h - 1), pt(0, 0)],
            },
            Contour {
                points: vec![pt(w / 2, 0), pt(w / 2, h / 2)],
            },
            Contour {
                points: vec![pt(1, 1)],
            },
            Contour {
                points: vec![
                    pt(-5, 2),
                    pt(w + 6, 2),
                    pt(w + 6, h + 3),
                    pt(-2, h + 3),
                    pt(-5, 2),
                ],
            },
        ],
    }
}

fn contour_jobs(input: &Input) -> Vec<Job<(DrawConfig, Rgba8)>> {
    surfaces_with_configs(input, 6)
        .into_iter()
        .flat_map(|(surface, cfg)| {
            [
                (surface.clone(), (cfg, ink(0)), false),
                (surface.clone(), (cfg, ink(1)), false),
                (surface, (cfg, ink(4)), false),
            ]
        })
        .collect()
}

pub(super) fn contours_cpu(input: &Input) -> Output {
    let contours = contour_scene(input);
    run_cpu(&contour_jobs(input), |(cfg, color), frame| {
        ContourDrawer::new(*color, *cfg).apply(ContourDrawArgs {
            frame,
            contours: &contours,
        })
    })
}

#[cfg(feature = "gpu")]
pub(super) fn contours_gpu(device: &Device, input: &Input) -> Output {
    let contours = contour_scene(input);
    run_gpu(
        device,
        &contour_jobs(input),
        |kernel, d, (cfg, color), image| kernel.contours(d, image, &contours, *color, *cfg),
    )
}

fn detection_scene(input: &Input) -> ArucoDetections {
    let (w, h) = (input.width as i32, input.height as i32);
    let quad = |corners: [PointI; 4]| ArucoDetection2d {
        id: 7,
        rotation: 0,
        hamming_distance: 0,
        quad: ArucoQuad { corners },
    };
    ArucoDetections {
        items: vec![
            quad([pt(1, 1), pt(w - 1, 1), pt(w - 2, h - 1), pt(2, h - 2)]),
            quad([
                pt(w / 2, -3),
                pt(w + 3, h / 2),
                pt(w / 2, h + 3),
                pt(-3, h / 2),
            ]),
            quad([pt(0, 0), pt(0, 0), pt(0, 0), pt(0, 0)]),
        ],
    }
}

fn detection_jobs(input: &Input) -> Vec<Job<(DrawConfig, Rgba8)>> {
    surfaces_with_configs(input, 7)
        .into_iter()
        .flat_map(|(surface, cfg)| {
            [
                (surface.clone(), (cfg, ink(0)), false),
                (surface, (cfg, ink(3)), false),
            ]
        })
        .collect()
}

pub(super) fn detections_cpu(input: &Input) -> Output {
    let detections = detection_scene(input);
    run_cpu(&detection_jobs(input), |(cfg, color), frame| {
        DetectionDrawer::new(*color, *cfg).apply(DetectionDrawArgs {
            frame,
            detections: &detections,
        })
    })
}

#[cfg(feature = "gpu")]
pub(super) fn detections_gpu(device: &Device, input: &Input) -> Output {
    let detections = detection_scene(input);
    run_gpu(
        device,
        &detection_jobs(input),
        |kernel, d, (cfg, color), image| kernel.detections(d, image, &detections, *color, *cfg),
    )
}

fn component_scene(input: &Input) -> Components {
    let (w, h) = (input.width as u32, input.height as u32);
    let (x1, y1) = (w.saturating_sub(1), h.saturating_sub(1));
    let comp = |label, min_x, min_y, max_x, max_y| Component {
        label,
        area: 9,
        min_x,
        min_y,
        max_x,
        max_y,
    };
    Components {
        items: vec![
            comp(1, 0, 0, x1, y1),
            comp(2, 0, 0, 0, 0),
            comp(3, x1 / 2, y1 / 2, x1, y1),
            comp(4, 0, y1, x1, y1),
            comp(5, x1, 0, x1, y1),
            comp(
                6,
                x1 / 3,
                y1 / 3,
                (x1 / 3 + 2).min(x1),
                (y1 / 3 + 1).min(y1),
            ),
        ],
    }
}

fn component_jobs(input: &Input) -> Vec<Job<(DrawConfig, ComponentLabelStyle)>> {
    surfaces_with_configs(input, 8)
        .into_iter()
        .flat_map(|(surface, cfg)| {
            let style = |bounds_color| ComponentLabelStyle {
                bounds_color,
                ..ComponentLabelStyle::default()
            };
            [
                (surface.clone(), (cfg, style(ink(0))), false),
                (surface, (cfg, style(ink(1))), false),
            ]
        })
        .collect()
}

pub(super) fn component_labels_cpu(input: &Input) -> Output {
    let components = component_scene(input);
    run_cpu(&component_jobs(input), |(cfg, style), frame| {
        let mut drawer = ComponentLabelDrawer::new(*style, *cfg);
        let mut bounds = clone_frame(frame);
        drawer.apply_bounds(ComponentLabelDrawArgs {
            frame: &mut bounds,
            components: &components,
        })?;
        let labels = drawer.apply(ComponentLabelDrawArgs {
            frame,
            components: &components,
        })?;
        assert_eq!(labels.len(), components.items.len());
        let row = frame.descriptor().width as usize * bpp_of(frame);
        let h = frame.descriptor().height as usize;
        assert_eq!(
            tight_bytes(&bounds, row, h),
            tight_bytes(frame, row, h),
            "apply and apply_bounds differ"
        );
        Ok(())
    })
}

#[cfg(feature = "gpu")]
pub(super) fn component_labels_gpu(device: &Device, input: &Input) -> Output {
    let components = component_scene(input);
    run_gpu(
        device,
        &component_jobs(input),
        |kernel, d, (cfg, style), image| {
            let drawer = ComponentLabelDrawer::new(*style, *cfg);
            kernel.component_labels(d, image, &drawer, &components, *cfg)
        },
    )
}

fn flow(x: f32, y: f32, dx: f32, dy: f32, status: SparseFlowStatus) -> SparseFlowObservation {
    SparseFlowObservation {
        flow: FlowVector {
            start: MotionPoint { x, y },
            end: MotionPoint {
                x: x + dx,
                y: y + dy,
            },
            dx,
            dy,
        },
        status,
        error: 0.0,
    }
}

fn flow_scene(input: &Input) -> Vec<SparseFlowObservation> {
    let (w, h) = (input.width as f32, input.height as f32);
    let (cx, cy) = (w / 2.0, h / 2.0);
    vec![
        flow(0.5, 0.5, w, h, SparseFlowStatus::Tracked),
        flow(cx, cy, 7.5, -3.25, SparseFlowStatus::Tracked),
        flow(cx, cy, -9.0, 0.0, SparseFlowStatus::Tracked),
        flow(cx + 2.0, 1.0, 0.0, h, SparseFlowStatus::LowTexture),
        flow(w - 1.0, h - 1.0, 40.0, 40.0, SparseFlowStatus::NotConverged),
        flow(1.0, 1.0, 0.0, 0.0, SparseFlowStatus::Tracked),
        // Not finite: the CPU draws nothing for it.
        flow(f32::NAN, 1.0, 1.0, 1.0, SparseFlowStatus::Tracked),
        flow(1.0, 1.0, f32::INFINITY, 1.0, SparseFlowStatus::OutOfBounds),
    ]
}

fn flow_styles() -> Vec<FlowVectorStyle> {
    vec![
        FlowVectorStyle::default(),
        FlowVectorStyle {
            draw_rejected: true,
            scale: 2.5,
            head_len: 5,
            tracked_color: ink(1),
            rejected_color: ink(3),
        },
    ]
}

fn flow_jobs(input: &Input) -> Vec<Job<(DrawConfig, FlowVectorStyle)>> {
    surfaces_with_configs(input, 9)
        .into_iter()
        .flat_map(|(surface, cfg)| {
            flow_styles()
                .into_iter()
                .map(move |style| (surface.clone(), (cfg, style), false))
        })
        .collect()
}

pub(super) fn flow_vectors_cpu(input: &Input) -> Output {
    let observations = flow_scene(input);
    run_cpu(&flow_jobs(input), |(cfg, style), frame| {
        FlowVectorDrawer::new(*style, *cfg).apply(FlowVectorDrawArgs {
            frame,
            observations: &observations,
        })
    })
}

#[cfg(feature = "gpu")]
pub(super) fn flow_vectors_gpu(device: &Device, input: &Input) -> Output {
    let observations = flow_scene(input);
    run_gpu(
        device,
        &flow_jobs(input),
        |kernel, d, (cfg, style), image| kernel.flow_vectors(d, image, &observations, *style, *cfg),
    )
}

fn calibration(input: &Input) -> CameraCalibration {
    CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: input.width as f64,
            fy: input.width as f64,
            cx: input.width as f64 / 2.0,
            cy: input.height as f64 / 2.0,
            skew: 0.0,
        },
        distortion: DistortionCoefficients::default(),
        undistort_iters: 8,
        lens_model: LensModel::Pinhole,
    }
}

fn pose(x: f64, y: f64, z: f64, roll: f64, pitch: f64, yaw: f64) -> DevicePose {
    DevicePose {
        translation: Translation3 { x, y, z },
        rotation: Rotation3 { roll, pitch, yaw },
    }
}

fn pose_jobs(input: &Input) -> Vec<Job<(DrawConfig, DevicePose)>> {
    let poses = [
        pose(0.0, 0.0, 3.0, 0.2, -0.3, 0.5),
        pose(0.3, -0.2, 2.0, 1.1, 0.4, -0.9),
        pose(-0.1, 0.1, 0.8, 0.0, 0.0, 0.0),
        // The origin behind the camera: the CPU draws nothing.
        pose(0.0, 0.0, -2.0, 0.0, 0.0, 0.0),
    ];
    surfaces_with_configs(input, 10)
        .into_iter()
        .flat_map(|(surface, cfg)| poses.map(move |p| (surface.clone(), (cfg, p), false)))
        .collect()
}

fn pose_style() -> PoseAxesStyle {
    PoseAxesStyle {
        axis_length: 0.5,
        head_len: 3,
        x_color: ink(0),
        y_color: ink(1),
        z_color: ink(2),
    }
}

pub(super) fn pose_axes_cpu(input: &Input) -> Output {
    let cal = calibration(input);
    run_cpu(&pose_jobs(input), |(cfg, pose), frame| {
        PoseAxesDrawer::new(pose_style(), *cfg).apply(PoseAxesDrawArgs {
            frame,
            pose: *pose,
            calibration: cal,
        })
    })
}

#[cfg(feature = "gpu")]
pub(super) fn pose_axes_gpu(device: &Device, input: &Input) -> Output {
    let cal = calibration(input);
    run_gpu(
        device,
        &pose_jobs(input),
        |kernel, d, (cfg, pose), image| kernel.pose_axes(d, image, *pose, cal, pose_style(), *cfg),
    )
}
