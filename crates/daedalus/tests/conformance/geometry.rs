//! The `geometry.resample` cases: flip, rotate, crop, every resize, remap and
//! warp of eidos-geometry (the reference and this build's CPU path, tight and
//! strided) against the GPU path, byte for byte. The job lists walk the CPU's
//! routes: the exact 2x and 1/2 resizes, integer ratios, general tables, ROI;
//! the identity and integer-translation copies, axis-aligned maps, transforms
//! with and without a 16.16 form, sums that saturate, every border, windows,
//! points and coefficients that are not finite, and the parameters every path
//! must refuse (which compare as the [`REFUSED`](super::filter_ops) marker,
//! so nothing is skipped).

use eidos_geometry::{
    AffineTransform, CropArgs, FixedPointRemapArgs, FixedPointRemapGrid, FixedPointRemapWindowArgs,
    FlipArgs, FlipAxis, FrameCropper, FrameFlipper, FrameRotator, FrameWarper, Interpolation,
    NearestResizer, PerspectiveTransform, PointF, PreparedRemapArgs, PreparedRemapMap,
    PreparedRemapPlan, PreparedRemapWindowArgs, RectI, RemapArgs, RemapWindowArgs, Remapper,
    ResizeArgs, ResizeRoiArgs, RotateArgs, Rotation, WarpAffineArgs, WarpAffineWindowArgs,
    WarpPerspectiveArgs, WarpPerspectiveWindowArgs,
};
use eidos_sampling::BorderMode;

use super::filter_ops::outcome;
use super::motion::{Layout, both_routes, frame_of, layout_bytes, tight_bytes, xorshift};
use super::{Input, Output};

#[cfg(feature = "gpu")]
use eidos_daedalus::gpu::{GeometryImage, GpuGeometry};

#[cfg(feature = "gpu")]
type Device = eidos_daedalus::gpu::GpuDevice;

use BorderMode::{Clamp, Constant, Mirror, Reflect101, Repeat, Skip, Transparent};
use Interpolation::{Area, Cubic, Lanczos3, Linear, LinearFixedPoint, Nearest};

const LARGE: usize = 160;

/// Small images in every shape (one row, one column, even sides for the
/// exact scales), a contrast pattern for the ringing kernels, and a few
/// larger ones.
pub(super) fn geometry_inputs() -> Vec<Input> {
    let mut seed = 0x6a09_e667_f3bc_c908u64;
    let mut out = Vec::new();
    for &(w, h) in &[
        (1, 1),
        (3, 1),
        (1, 5),
        (2, 2),
        (4, 4),
        (5, 4),
        (8, 6),
        (12, 9),
        (17, 9),
        (64, 1),
        (1, 40),
        (31, 22),
        (64, 48),
    ] {
        let grey = (0..w * h)
            .map(|_| (xorshift(&mut seed) >> 8) as u8)
            .collect();
        out.push(Input::grey(format!("noise {w}x{h}"), w, h, grey));
    }
    for &(w, h) in &[(8, 8), (24, 16)] {
        let grey = (0..w * h)
            .map(|i| if (i % w + i / w) % 2 == 0 { 255 } else { 0 })
            .collect();
        out.push(Input::grey(format!("checker {w}x{h}"), w, h, grey));
    }
    out
}

/// One call of a geometry op.
#[derive(Clone)]
enum Job {
    Flip(FlipAxis),
    Rotate(Rotation),
    Crop(RectI),
    Resize {
        size: (usize, usize),
        interpolation: Interpolation,
    },
    ResizeRoi {
        roi: RectI,
        size: (usize, usize),
        interpolation: Interpolation,
    },
    Remap {
        size: (usize, usize),
        window: Option<RectI>,
        interpolation: Interpolation,
        border: BorderMode,
        map: Vec<PointF>,
    },
    RemapFixed {
        size: (usize, usize),
        window: Option<RectI>,
        interpolation: Interpolation,
        border: BorderMode,
        map: FixedPointRemapGrid,
    },
    Prepared {
        size: (usize, usize),
        window: Option<RectI>,
        interpolation: Interpolation,
        border: BorderMode,
        plan: PreparedRemapPlan,
    },
    Affine {
        transform: AffineTransform,
        size: (usize, usize),
        window: Option<RectI>,
        interpolation: Interpolation,
        border: BorderMode,
    },
    Perspective {
        transform: PerspectiveTransform,
        size: (usize, usize),
        window: Option<RectI>,
        interpolation: Interpolation,
        border: BorderMode,
    },
}

/// The destination of `job` on a `w` x `h` source.
fn dst_size(job: &Job, w: usize, h: usize) -> (usize, usize) {
    match job {
        Job::Flip(_) => (w, h),
        Job::Rotate(rotation) => {
            let (a, b) = rotation.output_size(w as u32, h as u32);
            (a as usize, b as usize)
        }
        Job::Crop(rect) => {
            let clipped = rect.clipped_to(RectI {
                x: 0,
                y: 0,
                width: w as u32,
                height: h as u32,
            });
            (clipped.width as usize, clipped.height as usize)
        }
        Job::Resize { size, .. }
        | Job::ResizeRoi { size, .. }
        | Job::Remap { size, .. }
        | Job::RemapFixed { size, .. }
        | Job::Prepared { size, .. }
        | Job::Affine { size, .. }
        | Job::Perspective { size, .. } => *size,
    }
}

fn job_window(job: &Job) -> Option<RectI> {
    match job {
        Job::Remap { window, .. }
        | Job::RemapFixed { window, .. }
        | Job::Prepared { window, .. }
        | Job::Affine { window, .. }
        | Job::Perspective { window, .. } => *window,
        _ => None,
    }
}

/// The CPU op on a frame with `pad` bytes of row padding: the destination
/// (the window's bytes for a window).
fn cpu_job(job: &Job, layout: Layout, w: usize, h: usize, bytes: &[u8], pad: usize) -> Vec<u8> {
    let bpp = layout.bpp();
    let (dw, dh) = dst_size(job, w, h);
    let src = frame_of(layout, w, h, bytes, pad);
    let mut dst = frame_of(layout, dw, dh, &vec![0; dw * dh * bpp], pad);
    let result = match job.clone() {
        Job::Flip(axis) => FrameFlipper::new().apply(FlipArgs {
            src: &src,
            dst: &mut dst,
            axis,
        }),
        Job::Rotate(rotation) => FrameRotator::new().apply(RotateArgs {
            src: &src,
            dst: &mut dst,
            rotation,
        }),
        Job::Crop(rect) => FrameCropper::new().apply(CropArgs {
            src: &src,
            dst: &mut dst,
            rect,
        }),
        Job::Resize { interpolation, .. } => NearestResizer::new().apply(ResizeArgs {
            src: &src,
            dst: &mut dst,
            interpolation,
        }),
        Job::ResizeRoi {
            roi, interpolation, ..
        } => NearestResizer::new().apply_roi(ResizeRoiArgs {
            src: &src,
            dst: &mut dst,
            src_roi: roi,
            interpolation,
        }),
        Job::Remap {
            map,
            window,
            interpolation,
            border,
            ..
        } => match window {
            None => Remapper::new().apply(RemapArgs {
                src: &src,
                dst: &mut dst,
                map: &map,
                interpolation,
                border,
            }),
            Some(dst_window) => Remapper::new().apply_window(RemapWindowArgs {
                src: &src,
                dst: &mut dst,
                dst_window,
                map: &map,
                interpolation,
                border,
            }),
        },
        Job::RemapFixed {
            map,
            window,
            interpolation,
            border,
            ..
        } => match window {
            None => Remapper::new().apply_fixed_point(FixedPointRemapArgs {
                src: &src,
                dst: &mut dst,
                map: &map,
                interpolation,
                border,
            }),
            Some(dst_window) => {
                Remapper::new().apply_fixed_point_window(FixedPointRemapWindowArgs {
                    src: &src,
                    dst: &mut dst,
                    dst_window,
                    map: &map,
                    interpolation,
                    border,
                })
            }
        },
        Job::Prepared {
            plan,
            window,
            interpolation,
            border,
            ..
        } => match window {
            None => Remapper::new().apply_prepared(PreparedRemapArgs {
                src: &src,
                dst: &mut dst,
                plan: &plan,
                interpolation,
                border,
            }),
            Some(dst_window) => Remapper::new().apply_prepared_window(PreparedRemapWindowArgs {
                src: &src,
                dst: &mut dst,
                dst_window,
                plan: &plan,
                interpolation,
                border,
            }),
        },
        Job::Affine {
            transform,
            window,
            interpolation,
            border,
            ..
        } => match window {
            None => FrameWarper::new().warp_affine(WarpAffineArgs {
                src: &src,
                dst: &mut dst,
                dst_to_src: transform,
                interpolation,
                border,
            }),
            Some(dst_window) => FrameWarper::new().warp_affine_window(WarpAffineWindowArgs {
                src: &src,
                dst: &mut dst,
                dst_window,
                dst_to_src: transform,
                interpolation,
                border,
            }),
        },
        Job::Perspective {
            transform,
            window,
            interpolation,
            border,
            ..
        } => match window {
            None => FrameWarper::new().warp_perspective(WarpPerspectiveArgs {
                src: &src,
                dst: &mut dst,
                dst_to_src: transform,
                interpolation,
                border,
            }),
            Some(dst_window) => {
                FrameWarper::new().warp_perspective_window(WarpPerspectiveWindowArgs {
                    src: &src,
                    dst: &mut dst,
                    dst_window,
                    dst_to_src: transform,
                    interpolation,
                    border,
                })
            }
        },
    };
    outcome(result.map(|()| {
        let tight = tight_bytes(&dst, dw * bpp, dh);
        match job_window(job) {
            None => tight,
            Some(window) => {
                let (x, y) = (window.x as usize, window.y as usize);
                let (ww, wh) = (window.width as usize, window.height as usize);
                let mut out = Vec::with_capacity(ww * wh * bpp);
                for row in y..y + wh {
                    let at = (row * dw + x) * bpp;
                    out.extend_from_slice(&tight[at..at + ww * bpp]);
                }
                out
            }
        }
    }))
}

#[cfg(feature = "gpu")]
fn gpu_job(
    kernel: &mut GpuGeometry,
    device: &Device,
    job: &Job,
    src: GeometryImage<'_>,
) -> Vec<u8> {
    let (dw, dh) = dst_size(job, src.width, src.height);
    outcome(match job {
        Job::Flip(axis) => kernel.flip(device, src, *axis),
        Job::Rotate(rotation) => kernel.rotate(device, src, *rotation),
        Job::Crop(rect) => kernel.crop(device, src, *rect),
        Job::Resize { interpolation, .. } => kernel.resize(device, src, dw, dh, *interpolation),
        Job::ResizeRoi {
            roi, interpolation, ..
        } => kernel.resize_roi(device, src, *roi, dw, dh, *interpolation),
        Job::Remap {
            map,
            window,
            interpolation,
            border,
            ..
        } => kernel.remap(device, src, map, dw, dh, *window, *interpolation, *border),
        Job::RemapFixed {
            map,
            window,
            interpolation,
            border,
            ..
        } => kernel.remap_fixed(device, src, map, dw, dh, *window, *interpolation, *border),
        Job::Prepared {
            plan,
            window,
            interpolation,
            border,
            ..
        } => kernel.remap_prepared(device, src, plan, dw, dh, *window, *interpolation, *border),
        Job::Affine {
            transform,
            window,
            interpolation,
            border,
            ..
        } => kernel.warp_affine(
            device,
            src,
            dw,
            dh,
            *window,
            *transform,
            *interpolation,
            *border,
        ),
        Job::Perspective {
            transform,
            window,
            interpolation,
            border,
            ..
        } => kernel.warp_perspective(
            device,
            src,
            dw,
            dh,
            *window,
            *transform,
            *interpolation,
            *border,
        ),
    })
}

/// Grey on every image, the colour layouts on the small ones.
fn layouts(input: &Input) -> &'static [Layout] {
    if input.width * input.height <= LARGE {
        &[Layout::Grey, Layout::Rgb, Layout::Rgba]
    } else {
        &[Layout::Grey]
    }
}

fn source_bytes(input: &Input, layout: Layout, job: usize) -> Vec<u8> {
    if layout == Layout::Grey {
        return input.grey.clone();
    }
    let mut seed = (job as u64 + 1) << 40 | (input.width as u64) << 20 | input.height as u64;
    layout_bytes(layout, input.width, input.height, &mut seed)
}

fn run_cpu(input: &Input, jobs: &[Job]) -> Output {
    let mut out = Vec::new();
    for (i, job) in jobs.iter().enumerate() {
        for &layout in layouts(input) {
            let bytes = source_bytes(input, layout, i);
            out.extend(both_routes(|pad| {
                cpu_job(job, layout, input.width, input.height, &bytes, pad)
            }));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn run_gpu(device: &Device, input: &Input, jobs: &[Job]) -> Output {
    use std::cell::RefCell;
    // One device serves the whole test; the kernels compile once.
    thread_local! {
        static KERNEL: core::mem::ManuallyDrop<RefCell<Option<GpuGeometry>>> =
            const { core::mem::ManuallyDrop::new(RefCell::new(None)) };
    }
    KERNEL.with(|slot| {
        let mut slot = slot.borrow_mut();
        let kernel =
            slot.get_or_insert_with(|| GpuGeometry::new(device).expect("the geometry kernels"));
        let mut out = Vec::new();
        for (i, job) in jobs.iter().enumerate() {
            for &layout in layouts(input) {
                let bytes = source_bytes(input, layout, i);
                let src = GeometryImage {
                    data: &bytes,
                    width: input.width,
                    height: input.height,
                    bpp: layout.bpp(),
                };
                out.extend(gpu_job(kernel, device, job, src));
            }
        }
        Output::Bytes(out)
    })
}

macro_rules! geometry_case {
    ($jobs:ident, $cpu:ident, $gpu:ident) => {
        pub(super) fn $cpu(input: &Input) -> Output {
            run_cpu(input, &$jobs(input))
        }

        #[cfg(feature = "gpu")]
        pub(super) fn $gpu(device: &Device, input: &Input) -> Output {
            run_gpu(device, input, &$jobs(input))
        }
    };
}

fn is_large(input: &Input) -> bool {
    input.width * input.height > LARGE
}

fn rect(x: i32, y: i32, width: usize, height: usize) -> RectI {
    RectI {
        x,
        y,
        width: width as u32,
        height: height as u32,
    }
}

const BORDERS: [BorderMode; 7] = [
    Clamp,
    Constant(77),
    Mirror,
    Repeat,
    Reflect101,
    Transparent,
    Skip,
];

const NOT_CLAMP: [BorderMode; 6] = [Constant(77), Mirror, Repeat, Reflect101, Transparent, Skip];

// ------------------------------------------------------------ flip, rotate, crop

fn flip_jobs(_input: &Input) -> Vec<Job> {
    [FlipAxis::Horizontal, FlipAxis::Vertical, FlipAxis::Both]
        .map(Job::Flip)
        .to_vec()
}

fn rotate_jobs(_input: &Input) -> Vec<Job> {
    [Rotation::Rotate90, Rotation::Rotate180, Rotation::Rotate270]
        .map(Job::Rotate)
        .to_vec()
}

fn crop_jobs(input: &Input) -> Vec<Job> {
    let (w, h) = (input.width, input.height);
    let (iw, ih) = (w as i32, h as i32);
    vec![
        Job::Crop(rect(0, 0, w, h)),
        Job::Crop(rect(iw / 3, ih / 3, w.div_ceil(2), h.div_ceil(2))),
        Job::Crop(rect(iw - 1, ih - 1, 1, 1)),
        // Partly outside: clipped.
        Job::Crop(rect(-1, -1, w + 1, h + 3)),
        Job::Crop(rect(iw - 1, 0, 5, h)),
    ]
}

geometry_case!(flip_jobs, flip_cpu, flip_gpu);
geometry_case!(rotate_jobs, rotate_cpu, rotate_gpu);
geometry_case!(crop_jobs, crop_cpu, crop_gpu);

// ---------------------------------------------------------------------- resize

fn resize_targets(input: &Input) -> Vec<(usize, usize)> {
    let (w, h) = (input.width, input.height);
    let half = (w % 2 == 0 && h % 2 == 0).then_some((w / 2, h / 2));
    if is_large(input) {
        let mut out = vec![(w / 2 + 1, h / 2 + 1)];
        out.extend(half);
        return out;
    }
    let mut out = vec![
        (1, 1),
        (w, h),
        (w * 2, h * 2),
        (w * 2, h),
        (w, h * 2),
        (w + 3, h.div_ceil(2)),
        (w.div_ceil(3), h + 2),
    ];
    out.extend(half);
    if w % 4 == 0 && h % 4 == 0 {
        out.push((w / 4, h / 4));
    }
    out
}

fn resize_rois(input: &Input) -> Vec<RectI> {
    let (w, h) = (input.width, input.height);
    let (iw, ih) = (w as i32, h as i32);
    if is_large(input) {
        return vec![rect(iw / 4, ih / 4, w.div_ceil(2), h.div_ceil(2))];
    }
    vec![
        rect(0, 0, w, h),
        rect(iw / 4, ih / 4, w.div_ceil(2), h.div_ceil(2)),
        rect(iw - 1, ih - 1, 1, 1),
        // Refused: outside the source, or empty.
        rect(iw - 1, 0, 2, h),
        rect(-1, 0, 1, 1),
        rect(0, 0, 0, h),
    ]
}

fn resizes(input: &Input, interpolations: &[Interpolation], extra: &[(usize, usize)]) -> Vec<Job> {
    let mut out = Vec::new();
    let mut targets = resize_targets(input);
    targets.extend_from_slice(extra);
    for &interpolation in interpolations {
        for &size in &targets {
            out.push(Job::Resize {
                size,
                interpolation,
            });
        }
        for roi in resize_rois(input) {
            for size in [(3, 2), (input.width + 1, input.height + 1)] {
                out.push(Job::ResizeRoi {
                    roi,
                    size,
                    interpolation,
                });
            }
        }
    }
    out
}

fn resize_nearest_jobs(input: &Input) -> Vec<Job> {
    let (w, h) = (input.width, input.height);
    let extra: Vec<_> = if is_large(input) {
        Vec::new()
    } else {
        vec![(w * 3, h * 3), (w * 3, h)]
    };
    resizes(input, &[Nearest], &extra)
}

fn resize_linear_jobs(input: &Input) -> Vec<Job> {
    resizes(input, &[Linear, LinearFixedPoint], &[])
}

fn resize_cubic_jobs(input: &Input) -> Vec<Job> {
    resizes(input, &[Cubic], &[])
}

fn resize_lanczos_jobs(input: &Input) -> Vec<Job> {
    resizes(input, &[Lanczos3], &[])
}

fn resize_area_jobs(input: &Input) -> Vec<Job> {
    let (w, h) = (input.width, input.height);
    let mut sizes = vec![(w, h), (w + 1, h), (w, h + 1)];
    for div in [2, 3, 4] {
        if w % div == 0 {
            sizes.push((w / div, h));
            if h % div == 0 {
                sizes.push((w / div, h / div));
            }
        }
        if h % div == 0 {
            sizes.push((w, h / div));
        }
    }
    let mut out: Vec<Job> = sizes
        .into_iter()
        .map(|size| Job::Resize {
            size,
            interpolation: Area,
        })
        .collect();
    out.push(Job::ResizeRoi {
        roi: rect(0, 0, w, h),
        size: (w, h),
        interpolation: Area,
    });
    out
}

geometry_case!(resize_nearest_jobs, resize_nearest_cpu, resize_nearest_gpu);
geometry_case!(resize_linear_jobs, resize_linear_cpu, resize_linear_gpu);
geometry_case!(resize_area_jobs, resize_area_cpu, resize_area_gpu);
geometry_case!(resize_cubic_jobs, resize_cubic_cpu, resize_cubic_gpu);
geometry_case!(resize_lanczos_jobs, resize_lanczos_cpu, resize_lanczos_gpu);

// ----------------------------------------------------------------------- remap

fn window_in(dw: usize, dh: usize) -> RectI {
    rect(
        (dw / 4) as i32,
        (dh / 4) as i32,
        dw.div_ceil(2),
        dh.div_ceil(2),
    )
}

fn outside_window(dw: usize, dh: usize) -> RectI {
    rect(dw as i32 - 1, 0, 2, dh)
}

fn identity_map(dw: usize, dh: usize) -> Vec<PointF> {
    (0..dh)
        .flat_map(|y| {
            (0..dw).map(move |x| PointF {
                x: x as f32,
                y: y as f32,
            })
        })
        .collect()
}

/// Noise over the image and its surroundings, some of it on pixel centres
/// and exact halves.
fn noise_map(n: usize, w: usize, h: usize, seed: u64) -> Vec<PointF> {
    let mut seed = seed | 1;
    let mut coord = move |len: usize| {
        let raw = xorshift(&mut seed);
        let span = (len + 8) as f64;
        let at = (raw >> 12) as f64 / (1u64 << 52) as f64 * span - 4.0;
        (match raw & 7 {
            0 => at.round(),
            1 => at.floor() + 0.5,
            _ => at,
        }) as f32
    };
    (0..n)
        .map(|_| {
            let x = coord(w);
            let y = coord(h);
            PointF { x, y }
        })
        .collect()
}

fn with_bad_point(mut map: Vec<PointF>, bad: f32) -> Vec<PointF> {
    let at = map.len() / 2;
    map[at].x = bad;
    map
}

fn remap_sizes(input: &Input) -> Vec<(usize, usize)> {
    let (w, h) = (input.width, input.height);
    if is_large(input) {
        vec![(w / 2 + 1, h / 2 + 1)]
    } else {
        vec![(w, h), (w + 2, h.div_ceil(2))]
    }
}

fn remap_interp(input: &Input, interpolation: Interpolation) -> Vec<Job> {
    let (w, h) = (input.width, input.height);
    let mut out = Vec::new();
    for size in remap_sizes(input) {
        let (dw, dh) = size;
        let n = dw * dh;
        let borders: &[BorderMode] = if is_large(input) { &[Clamp] } else { &BORDERS };
        let noise = noise_map(n, w, h, 0x9e37_79b9 ^ (dw as u64) << 8);
        for &border in borders {
            out.push(Job::Remap {
                map: noise.clone(),
                size,
                window: None,
                interpolation,
                border,
            });
        }
        if is_large(input) {
            continue;
        }
        for bad in [f32::NAN, f32::INFINITY, 1.0e30] {
            for border in [Clamp, Constant(77), Transparent, Skip] {
                out.push(Job::Remap {
                    map: with_bad_point(noise.clone(), bad),
                    size,
                    window: None,
                    interpolation,
                    border,
                });
            }
        }
        let window = window_in(dw, dh);
        let count = window.width as usize * window.height as usize;
        out.push(Job::Remap {
            map: noise_map(count, w, h, 0x51_7c_c1 ^ count as u64),
            size,
            window: Some(window),
            interpolation,
            border: Reflect101,
        });
    }
    out
}

fn remap_general_nearest_jobs(input: &Input) -> Vec<Job> {
    let (w, h) = (input.width, input.height);
    let mut out = remap_interp(input, Nearest);
    for size in remap_sizes(input) {
        for border in [Clamp, Skip] {
            out.push(Job::Remap {
                map: identity_map(size.0, size.1),
                size,
                window: None,
                interpolation: Nearest,
                border,
            });
        }
    }
    // The identity map into the source's size (the copy route) and into
    // wider, taller and narrower destinations (the clamping route).
    for size in [
        (w, h),
        (w + 3, h),
        (w, h + 2),
        ((w / 2).max(1), h),
        (w + 1, h + 1),
    ] {
        out.push(Job::Remap {
            map: identity_map(size.0, size.1),
            size,
            window: None,
            interpolation: Nearest,
            border: Clamp,
        });
    }
    out
}

fn remap_linear_jobs(input: &Input) -> Vec<Job> {
    remap_interp(input, Linear)
}

fn remap_cubic_jobs(input: &Input) -> Vec<Job> {
    remap_interp(input, Cubic)
}

fn remap_lanczos_jobs(input: &Input) -> Vec<Job> {
    remap_interp(input, Lanczos3)
}

fn fixed_points(map: &[PointF], scale_bits: u32) -> Vec<(i32, i32)> {
    let scale = (1u64 << scale_bits) as f32;
    map.iter()
        .map(|p| ((p.x * scale) as i32, (p.y * scale) as i32))
        .collect()
}

/// `Remapper`'s entries beyond one interpolation: `LinearFixedPoint`, the
/// fixed-point map API, windows and what they refuse.
fn remap_jobs(input: &Input) -> Vec<Job> {
    let (w, h) = (input.width, input.height);
    let mut out = remap_interp(input, LinearFixedPoint);
    for size in remap_sizes(input) {
        let (dw, dh) = size;
        let noise = noise_map(dw * dh, w, h, 0xabc ^ (dh as u64) << 9);
        out.push(Job::Remap {
            map: noise.clone(),
            size,
            window: None,
            interpolation: Area,
            border: Clamp,
        });
        out.push(Job::Remap {
            map: noise[..dw * dh - 1].to_vec(),
            size,
            window: None,
            interpolation: Linear,
            border: Clamp,
        });
        out.push(Job::Remap {
            map: vec![PointF { x: 0.0, y: 0.0 }],
            size,
            window: Some(outside_window(dw, dh)),
            interpolation: Linear,
            border: Clamp,
        });
        let grids: &[u8] = if is_large(input) {
            &[8]
        } else {
            &[0, 4, 8, 16, 25]
        };
        for &scale_bits in grids {
            let interpolations: &[Interpolation] = if is_large(input) {
                &[Linear]
            } else {
                &[Nearest, Linear, LinearFixedPoint, Cubic]
            };
            for &interpolation in interpolations {
                out.push(Job::RemapFixed {
                    map: FixedPointRemapGrid {
                        width: dw as u32,
                        height: dh as u32,
                        scale_bits,
                        points: fixed_points(&noise, u32::from(scale_bits.min(16))),
                    },
                    size,
                    window: None,
                    interpolation,
                    border: if interpolation == Cubic {
                        Mirror
                    } else {
                        Clamp
                    },
                });
            }
        }
        if is_large(input) {
            continue;
        }
        let window = window_in(dw, dh);
        let (ww, wh) = (window.width as usize, window.height as usize);
        out.push(Job::RemapFixed {
            map: FixedPointRemapGrid {
                width: ww as u32,
                height: wh as u32,
                scale_bits: 8,
                points: fixed_points(&noise_map(ww * wh, w, h, 0x77 ^ ww as u64), 8),
            },
            size,
            window: Some(window),
            interpolation: Linear,
            border: Clamp,
        });
        out.push(Job::RemapFixed {
            map: FixedPointRemapGrid {
                width: dw as u32 + 1,
                height: dh as u32,
                scale_bits: 8,
                points: vec![(0, 0); (dw + 1) * dh],
            },
            size,
            window: None,
            interpolation: Linear,
            border: Clamp,
        });
    }
    out
}

/// The window choices of a prepared plan.
fn prepared_windows(input: &Input, dw: usize, dh: usize) -> Vec<Option<RectI>> {
    if is_large(input) {
        vec![None]
    } else {
        vec![None, Some(window_in(dw, dh))]
    }
}

fn prepared_interps(input: &Input) -> &'static [Interpolation] {
    if is_large(input) {
        &[Linear]
    } else {
        &[Nearest, Linear, LinearFixedPoint, Cubic]
    }
}

fn prepared_borders(input: &Input) -> &'static [BorderMode] {
    if is_large(input) {
        &[Clamp]
    } else {
        &[Clamp, Constant(77), Mirror, Skip]
    }
}

fn prepared_jobs(input: &Input, make: impl Fn(usize, usize) -> Vec<PreparedRemapMap>) -> Vec<Job> {
    let mut out = Vec::new();
    for size in remap_sizes(input) {
        let (dw, dh) = size;
        for map in make(dw, dh) {
            let plan = PreparedRemapPlan {
                width: dw as u32,
                height: dh as u32,
                map,
            };
            for window in prepared_windows(input, dw, dh) {
                for &interpolation in prepared_interps(input) {
                    for &border in prepared_borders(input) {
                        out.push(Job::Prepared {
                            plan: plan.clone(),
                            size,
                            window,
                            interpolation,
                            border,
                        });
                    }
                }
            }
        }
    }
    out
}

fn prepared_fixed_jobs(input: &Input) -> Vec<Job> {
    let (w, h) = (input.width, input.height);
    prepared_jobs(input, move |dw, dh| {
        let noise = noise_map(dw * dh, w, h, 0x1234 ^ dw as u64);
        vec![
            PreparedRemapMap::FixedPoint {
                scale_bits: 8,
                points: fixed_points(&noise, 8),
            },
            PreparedRemapMap::FixedPoint {
                scale_bits: 25,
                points: fixed_points(&noise, 8),
            },
        ]
    })
}

fn prepared_compact_jobs(input: &Input) -> Vec<Job> {
    let (w, h) = (input.width, input.height);
    prepared_jobs(input, move |dw, dh| {
        let noise = noise_map(dw * dh, w, h, 0x4321 ^ dh as u64);
        let compact = |bits: u32| -> Vec<(i16, i16)> {
            fixed_points(&noise, bits)
                .iter()
                .map(|p| (p.0 as i16, p.1 as i16))
                .collect()
        };
        vec![
            PreparedRemapMap::CompactFixedPoint {
                scale_bits: 4,
                points: compact(4),
            },
            PreparedRemapMap::CompactFixedPoint {
                scale_bits: 15,
                points: compact(4),
            },
        ]
    })
}

fn prepared_translation_jobs(input: &Input) -> Vec<Job> {
    let (w, h) = (input.width, input.height);
    prepared_jobs(input, move |dw, dh| {
        vec![
            PreparedRemapMap::Translation { dx: 2.0, dy: -1.0 },
            PreparedRemapMap::Translation { dx: 0.5, dy: 1.25 },
            PreparedRemapMap::Translation {
                dx: f32::NAN,
                dy: 0.0,
            },
            PreparedRemapMap::Translation { dx: 3.0e9, dy: 0.0 },
            PreparedRemapMap::Translation {
                dx: 0.5,
                dy: f32::INFINITY,
            },
            PreparedRemapMap::Floating(noise_map(dw * dh, w, h, 0xdead ^ dw as u64)),
            PreparedRemapMap::Affine(AffineTransform {
                m: [[0.8, -0.6, 1.3], [0.6, 0.8, -0.7]],
            }),
        ]
    })
}

geometry_case!(remap_jobs, remap_cpu, remap_gpu);
geometry_case!(remap_linear_jobs, remap_linear_cpu, remap_linear_gpu);
geometry_case!(remap_cubic_jobs, remap_cubic_cpu, remap_cubic_gpu);
geometry_case!(remap_lanczos_jobs, remap_lanczos_cpu, remap_lanczos_gpu);
geometry_case!(
    remap_general_nearest_jobs,
    remap_general_nearest_cpu,
    remap_general_nearest_gpu
);
geometry_case!(prepared_fixed_jobs, prepared_fixed_cpu, prepared_fixed_gpu);
geometry_case!(
    prepared_compact_jobs,
    prepared_compact_cpu,
    prepared_compact_gpu
);
geometry_case!(
    prepared_translation_jobs,
    prepared_translation_cpu,
    prepared_translation_gpu
);

// ------------------------------------------------------------------------ warp

const fn affine(m0: [f32; 3], m1: [f32; 3]) -> AffineTransform {
    AffineTransform { m: [m0, m1] }
}

const IDENTITY_AFFINE: AffineTransform = affine([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
const INTEGER: AffineTransform = affine([1.0, 0.0, 2.0], [0.0, 1.0, -1.0]);
const FRACTION: AffineTransform = affine([1.0, 0.0, 0.5], [0.0, 1.0, -0.25]);
const NOT_FIXED_SHIFT: AffineTransform = affine([1.0, 0.0, 0.3], [0.0, 1.0, 0.7]);
const AXIS: AffineTransform = affine([1.5, 0.0, 0.25], [0.0, 0.75, 1.0]);
const FIXED: AffineTransform = affine([0.5, -0.25, 2.0], [0.25, 0.5, 1.0]);
const GENERAL: AffineTransform = affine([0.8, -0.6, 1.3], [0.6, 0.8, -0.7]);
const SATURATING: AffineTransform = affine([4.0e13, 0.0, 1.0], [0.0, 4.0e13, 0.0]);
const NOT_FINITE: AffineTransform = affine([1.0, 0.0, f32::NAN], [0.0, 1.0, 0.0]);
const INFINITE: AffineTransform = affine([f32::INFINITY, 0.0, 0.0], [0.0, 1.0, 0.0]);
const SINGULAR: AffineTransform = affine([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);

/// Terms too large for the kernel's bound on the fixed-point sum, which
/// cancel so that the CPU's walk never saturates.
fn cancelling(dw: usize, dh: usize) -> AffineTransform {
    let step = (1u64 << 47) as f32 / dw.max(dh).next_power_of_two() as f32;
    affine([step, -step, 0.0], [0.0, 1.0, 0.0])
}

fn affine_list(input: &Input) -> Vec<AffineTransform> {
    if is_large(input) {
        vec![FIXED, GENERAL]
    } else {
        vec![
            IDENTITY_AFFINE,
            INTEGER,
            FRACTION,
            NOT_FIXED_SHIFT,
            AXIS,
            FIXED,
            GENERAL,
            SATURATING,
            NOT_FINITE,
            INFINITE,
            SINGULAR,
        ]
    }
}

fn affine_jobs(
    input: &Input,
    interpolations: &[Interpolation],
    across_borders: &[AffineTransform],
) -> Vec<Job> {
    let mut out = Vec::new();
    for size in remap_sizes(input) {
        let (dw, dh) = size;
        for &interpolation in interpolations {
            let mut transforms = affine_list(input);
            if !is_large(input) {
                transforms.push(cancelling(dw, dh));
            }
            for transform in transforms {
                out.push(Job::Affine {
                    transform,
                    size,
                    window: None,
                    interpolation,
                    border: Clamp,
                });
                if is_large(input) {
                    continue;
                }
                out.push(Job::Affine {
                    transform,
                    size,
                    window: Some(window_in(dw, dh)),
                    interpolation,
                    border: Clamp,
                });
            }
            if is_large(input) {
                continue;
            }
            for &transform in across_borders {
                for border in NOT_CLAMP {
                    out.push(Job::Affine {
                        transform,
                        size,
                        window: None,
                        interpolation,
                        border,
                    });
                }
            }
            out.push(Job::Affine {
                transform: GENERAL,
                size,
                window: Some(outside_window(dw, dh)),
                interpolation,
                border: Clamp,
            });
        }
    }
    out
}

fn identity_copy_jobs(input: &Input) -> Vec<Job> {
    let (w, h) = (input.width, input.height);
    let mut out = Vec::new();
    for size in [
        (w, h),
        (w + 1, h),
        (w, h + 1),
        ((w / 2).max(1), h),
        (w + 3, h + 2),
        (w, (h / 2).max(1)),
    ] {
        out.push(Job::Affine {
            transform: IDENTITY_AFFINE,
            size,
            window: None,
            interpolation: Nearest,
            border: Clamp,
        });
        out.push(Job::Affine {
            transform: IDENTITY_AFFINE,
            size,
            window: Some(window_in(size.0, size.1)),
            interpolation: Nearest,
            border: Clamp,
        });
    }
    out
}

fn translation_nearest_jobs(input: &Input) -> Vec<Job> {
    affine_jobs(input, &[Nearest], &[INTEGER, AXIS])
}

fn affine_linear_jobs(input: &Input) -> Vec<Job> {
    affine_jobs(input, &[Linear, LinearFixedPoint], &[FRACTION, GENERAL])
}

fn affine_cubic_jobs(input: &Input) -> Vec<Job> {
    affine_jobs(input, &[Cubic], &[GENERAL])
}

fn affine_lanczos_jobs(input: &Input) -> Vec<Job> {
    affine_jobs(input, &[Lanczos3], &[GENERAL])
}

const fn perspective(m0: [f32; 3], m1: [f32; 3], m2: [f32; 3]) -> PerspectiveTransform {
    PerspectiveTransform { m: [m0, m1, m2] }
}

const P_IDENTITY: PerspectiveTransform =
    perspective([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
const P_FIXED: PerspectiveTransform = perspective(
    [1.0, 0.25, 1.0],
    [-0.125, 1.0, 0.0],
    [0.0078125, 0.00390625, 1.0],
);
const P_GENERAL: PerspectiveTransform =
    perspective([1.1, 0.2, 0.3], [0.1, 0.9, 0.7], [0.003, 0.002, 1.0]);
const P_ZERO_W_FIXED: PerspectiveTransform =
    perspective([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 2.0]);
const P_ZERO_W_FLOAT: PerspectiveTransform =
    perspective([1.1, 0.0, 0.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 2.0]);
const P_NOT_FINITE: PerspectiveTransform =
    perspective([1.0, 0.0, f32::NAN], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
const P_SATURATING: PerspectiveTransform =
    perspective([4.0e13, 0.0, 1.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);

fn perspective_list(input: &Input) -> Vec<PerspectiveTransform> {
    if is_large(input) {
        vec![P_FIXED, P_GENERAL]
    } else {
        vec![
            P_IDENTITY,
            P_FIXED,
            P_GENERAL,
            P_ZERO_W_FIXED,
            P_ZERO_W_FLOAT,
            P_NOT_FINITE,
            P_SATURATING,
        ]
    }
}

fn perspective_jobs(input: &Input, interpolations: &[Interpolation]) -> Vec<Job> {
    let mut out = Vec::new();
    for size in remap_sizes(input) {
        let (dw, dh) = size;
        for &interpolation in interpolations {
            for transform in perspective_list(input) {
                out.push(Job::Perspective {
                    transform,
                    size,
                    window: None,
                    interpolation,
                    border: Clamp,
                });
                if is_large(input) {
                    continue;
                }
                out.push(Job::Perspective {
                    transform,
                    size,
                    window: Some(window_in(dw, dh)),
                    interpolation,
                    border: Clamp,
                });
            }
            if is_large(input) {
                continue;
            }
            for border in NOT_CLAMP {
                out.push(Job::Perspective {
                    transform: P_GENERAL,
                    size,
                    window: None,
                    interpolation,
                    border,
                });
            }
        }
    }
    out
}

fn perspective_linear_jobs(input: &Input) -> Vec<Job> {
    let mut out = perspective_jobs(input, &[Nearest, Linear, LinearFixedPoint]);
    out.push(Job::Perspective {
        transform: P_GENERAL,
        size: (input.width, input.height),
        window: None,
        interpolation: Area,
        border: Clamp,
    });
    out
}

fn perspective_cubic_jobs(input: &Input) -> Vec<Job> {
    perspective_jobs(input, &[Cubic])
}

fn perspective_lanczos_jobs(input: &Input) -> Vec<Job> {
    perspective_jobs(input, &[Lanczos3])
}

geometry_case!(identity_copy_jobs, identity_copy_cpu, identity_copy_gpu);
geometry_case!(
    translation_nearest_jobs,
    translation_nearest_cpu,
    translation_nearest_gpu
);
geometry_case!(affine_linear_jobs, affine_linear_cpu, affine_linear_gpu);
geometry_case!(affine_cubic_jobs, affine_cubic_cpu, affine_cubic_gpu);
geometry_case!(affine_lanczos_jobs, affine_lanczos_cpu, affine_lanczos_gpu);
geometry_case!(
    perspective_linear_jobs,
    perspective_linear_cpu,
    perspective_linear_gpu
);
geometry_case!(
    perspective_cubic_jobs,
    perspective_cubic_cpu,
    perspective_cubic_gpu
);
geometry_case!(
    perspective_lanczos_jobs,
    perspective_lanczos_cpu,
    perspective_lanczos_gpu
);
