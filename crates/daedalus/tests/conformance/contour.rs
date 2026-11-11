//! The `contour.tracing` cases: `eidos_contour::ContourFinder` (the
//! reference and this build's CPU path, on a strided mask frame) against
//! `eidos_daedalus::gpu::GpuContourTracing`, contour for contour: every
//! point in order, the hierarchy links and the measurements.
//!
//! The jobs walk the CPU's routes: each trace algorithm with 4- and
//! 8-connected components, with and without holes, the chain approximations
//! (none, simple, both Teh-Chin curvatures), the output gate (on hierarchy
//! calls, where it does not apply, and external-only ones), ROI offsets (at
//! and near the i32 limits, which every label width saturates alike), the
//! all-foreground frame contour (one-row and one-column frames there and
//! back, ChainApproxSimple, gated), the
//! cropped CCOMP trace and its 8-, 16- and 32-bit label routes (the dot grid
//! has more than 32766 borders). No job is one the CPU refuses: every mask
//! is valid, so both sides must trace it.

use eidos_contour::{
    ContourApproximationMode, ContourConnectivity, ContourFinder, ContourFinderArgs,
    ContourFinderConfig, ContourFinderOutput, ContourOutputFilterConfig, ContourTraceAlgorithm,
    PointI,
};

use super::mask::mask_frame;
use super::motion::xorshift;
use super::{Input, Output, texture};

#[cfg(feature = "gpu")]
type Device = eidos_daedalus::gpu::GpuDevice;

use ContourApproximationMode::{ChainApproxSimple, None as Plain, Tc89Kcos, Tc89L1};
use ContourConnectivity::{Eight, Four};
use ContourTraceAlgorithm::{
    ConnectedComponentBoundary, LinkRunsExternalBoundary, RasterBoundaryScan,
    SuzukiAbeCcompBorderFollowing, SuzukiAbeExternalBorderFollowing,
};

/// Masks of every shape: noise at two densities (on pixels of assorted
/// values), one row, one column, rings in rings with islands, a frame ring,
/// a one-pixel spiral, holes touching the outer border (thin left walls),
/// a checkerboard, all set and all clear, texture blobs,
/// and a dot grid with more borders than 16-bit labels number.
pub(super) fn contour_inputs() -> Vec<Input> {
    let mut seed = 0x6a09_e667_f3bc_c908u64;
    let mut out = Vec::new();
    for &(w, h) in &[(1, 1), (3, 1), (1, 5), (2, 2), (17, 9), (40, 23)] {
        for density in [2u64, 3] {
            let mask = (0..w * h)
                .map(|_| {
                    let r = xorshift(&mut seed);
                    if r.is_multiple_of(density) {
                        (r >> 20) as u8 | 1
                    } else {
                        0
                    }
                })
                .collect();
            out.push(Input::grey(
                format!("noise 1/{density} {w}x{h}"),
                w,
                h,
                mask,
            ));
        }
    }
    for &(w, h) in &[(1, 1), (5, 1), (1, 4), (6, 5)] {
        out.push(Input::grey(format!("full {w}x{h}"), w, h, vec![255; w * h]));
    }
    out.push(Input::grey("clear 4x3".into(), 4, 3, vec![0; 12]));
    out.push(drawn("rings 29x23", 29, 23, |x, y| {
        let d = (x - 14).abs().max((y - 11).abs());
        d == 10 || d == 7 || (5..=6).contains(&d) || d == 2 || d == 0 || (x == 4 && y == 4)
    }));
    out.push(drawn("frame ring 9x7", 9, 7, |x, y| {
        x == 0 || y == 0 || x == 8 || y == 6 || (x == 4 && y == 3)
    }));
    out.push(drawn("touching 12x8", 12, 8, |x, y| {
        // A one-pixel ring, a diagonal line, a 2x2 hole and a plus.
        ((1..=4).contains(&x) && (1..=4).contains(&y) && !(x == 2 || x == 3) && !(y == 2))
            || ((x == 1 || x == 4) && (1..=4).contains(&y))
            || (x == y + 3 && x < 11)
            || ((7..=10).contains(&x)
                && (4..=7).contains(&y)
                && !((8..=9).contains(&x) && (5..=6).contains(&y)))
            || (x == 11 && y == 0)
    }));
    out.push(spiral(31, 27));
    // Holes touching the outer border: a hole whose left pixel lies on the
    // outer border, its right side inside the component (the 4x4 ring
    // tiled, and squares with a one-pixel left wall and thicker others, at
    // quad sizes, some turned diamonds).
    out.push(drawn("ring tiles 24x16", 24, 16, |x, y| {
        let (u, v) = (x % 4, y % 4);
        matches!(
            (u, v),
            (1, 0) | (2, 0) | (0, 1) | (2, 1) | (3, 1) | (1, 2) | (2, 2)
        )
    }));
    out.push(drawn("thin left walls 120x64", 120, 64, |x, y| {
        [
            (2, 2, 9),
            (14, 3, 14),
            (32, 4, 22),
            (58, 2, 30),
            (92, 6, 26),
        ]
        .iter()
        .any(|&(x0, y0, side)| {
            let (u, v) = (x - x0, y - y0);
            let inside = (0..side).contains(&u) && (0..side).contains(&v);
            let hole = (1..side - 2).contains(&u) && (2..side - 3).contains(&v);
            inside && !hole
        })
    }));
    out.push(drawn("thin left diamonds 64x40", 64, 40, |x, y| {
        [(12, 12, 9), (40, 20, 15)].iter().any(|&(cx, cy, r)| {
            let d = (x - cx).abs() + (y - cy).abs();
            d <= r && !(d < r - 1 && x > cx - r + 1 && (x - cx) + (y - cy).abs() < r - 2)
        })
    }));
    out.push(drawn("checker 9x7", 9, 7, |x, y| (x + y) % 2 == 0));
    for &(w, h) in &[(64, 1), (211, 97)] {
        out.push(drawn(&format!("blobs {w}x{h}"), w, h, |x, y| {
            texture(f64::from(x) * 0.11, f64::from(y) * 0.11) > 0.55
        }));
    }
    // 126 and 127 borders: the last the 8-bit labels number, and the first
    // past it.
    for w in [251, 253] {
        out.push(drawn(&format!("dots {w}x1"), w, 1, |x, _| x % 2 == 0));
    }
    out.push(drawn("dots 512x256", 512, 256, |x, y| {
        x % 2 == 0 && y % 2 == 0
    }));
    out
}

pub(super) fn drawn(name: &str, w: usize, h: usize, on: impl Fn(i32, i32) -> bool) -> Input {
    let mask = (0..w * h)
        .map(|i| {
            if on((i % w) as i32, (i / w) as i32) {
                255
            } else {
                0
            }
        })
        .collect();
    Input::grey(name.into(), w, h, mask)
}

/// A one-pixel-wide square spiral: a long border and a slow propagation.
pub(super) fn spiral(w: usize, h: usize) -> Input {
    let mut mask = vec![0u8; w * h];
    let (mut x, mut y) = (1i32, 1i32);
    mask[w + 1] = 255;
    let mut draw = |dx: i32, dy: i32, len: i32| {
        for _ in 0..len {
            x += dx;
            y += dy;
            mask[y as usize * w + x as usize] = 255;
        }
    };
    let (mut hl, mut vl) = (w as i32 - 3, h as i32 - 3);
    draw(1, 0, hl);
    draw(0, 1, vl);
    draw(-1, 0, hl);
    for turn in 0.. {
        let (dx, dy, len) = match turn % 4 {
            0 => {
                vl -= 2;
                (0, -1, vl)
            }
            1 => {
                hl -= 2;
                (1, 0, hl)
            }
            2 => {
                vl -= 2;
                (0, 1, vl)
            }
            _ => {
                hl -= 2;
                (-1, 0, hl)
            }
        };
        if len <= 0 {
            break;
        }
        draw(dx, dy, len);
    }
    Input::grey(format!("spiral {w}x{h}"), w, h, mask)
}

fn config(
    algorithm: ContourTraceAlgorithm,
    connectivity: ContourConnectivity,
    external_only: bool,
    approximation: ContourApproximationMode,
) -> ContourFinderConfig {
    ContourFinderConfig {
        external_only,
        roi_offset: PointI { x: 0, y: 0 },
        connectivity,
        algorithm,
        approximation,
        output_filter: None,
    }
}

fn offset(mut c: ContourFinderConfig, x: i32, y: i32) -> ContourFinderConfig {
    c.roi_offset = PointI { x, y };
    c
}

fn gated(mut c: ContourFinderConfig, min_points: usize, min_width: u32) -> ContourFinderConfig {
    c.output_filter = Some(ContourOutputFilterConfig {
        min_width,
        min_height: 1,
        min_points,
    });
    c
}

/// The jobs of a case: configs, all run on the input mask.
fn component_jobs(external_only: bool) -> Vec<ContourFinderConfig> {
    let c = |conn, approx| config(ConnectedComponentBoundary, conn, external_only, approx);
    vec![
        c(Four, Plain),
        offset(c(Eight, Plain), 5, -3),
        c(Eight, Tc89L1),
    ]
}

fn link_jobs(external_only: bool) -> Vec<ContourFinderConfig> {
    let c = |conn| config(LinkRunsExternalBoundary, conn, external_only, Plain);
    vec![c(Four), offset(c(Eight), -7, 2)]
}

fn raster_jobs() -> Vec<ContourFinderConfig> {
    let c = |approx| config(RasterBoundaryScan, Four, false, approx);
    vec![c(Plain), offset(c(Tc89Kcos), 3, 4)]
}

fn suzuki_external_jobs() -> Vec<ContourFinderConfig> {
    let c = |approx| config(SuzukiAbeExternalBorderFollowing, Four, false, approx);
    vec![
        c(Plain),
        offset(c(ChainApproxSimple), -2, 9),
        c(Tc89L1),
        offset(c(Plain), i32::MIN, i32::MIN),
    ]
}

fn suzuki_ccomp_jobs() -> Vec<ContourFinderConfig> {
    let c =
        |external_only, approx| config(SuzukiAbeCcompBorderFollowing, Four, external_only, approx);
    vec![
        c(false, Plain),
        offset(c(false, ChainApproxSimple), 4, -6),
        gated(c(false, Plain), 6, 2),
        c(false, Tc89Kcos),
        offset(c(false, Plain), i32::MIN, i32::MAX - 2),
        c(true, Plain),
        offset(gated(c(true, ChainApproxSimple), 3, 3), -1, 1),
        offset(c(true, Plain), i32::MAX - 1, i32::MIN + 1),
        offset(c(true, ChainApproxSimple), i32::MIN, i32::MIN),
        gated(c(true, Plain), 6, 2),
    ]
}

/// Contours, hierarchy and measurements as bytes.
fn encode(out: &mut Vec<u8>, output: &ContourFinderOutput) {
    let opt = |v: Option<usize>| v.map_or(-1i64, |v| v as i64);
    out.extend((output.contours.items.len() as u32).to_le_bytes());
    for contour in &output.contours.items {
        out.extend((contour.points.len() as u32).to_le_bytes());
        for p in &contour.points {
            out.extend(p.x.to_le_bytes());
            out.extend(p.y.to_le_bytes());
        }
    }
    out.extend((output.hierarchy.len() as u32).to_le_bytes());
    for h in &output.hierarchy {
        out.extend(opt(h.parent).to_le_bytes());
        out.extend(opt(h.first_child).to_le_bytes());
        out.extend(opt(h.next_sibling).to_le_bytes());
        out.push(u8::from(h.is_hole));
    }
    out.extend((output.measurements.items.len() as u32).to_le_bytes());
    for m in &output.measurements.items {
        out.extend(m.bounds.x.to_le_bytes());
        out.extend(m.bounds.y.to_le_bytes());
        out.extend(m.bounds.width.to_le_bytes());
        out.extend(m.bounds.height.to_le_bytes());
        out.extend((m.point_count as u64).to_le_bytes());
    }
}

fn cpu_trace(finder: &mut ContourFinder, input: &Input) -> ContourFinderOutput {
    let frame = mask_frame(&input.grey, input.width, input.height);
    finder
        .apply(ContourFinderArgs { mask: &frame })
        .expect("contours");
    finder.take_output()
}

fn run_cpu(input: &Input, jobs: Vec<ContourFinderConfig>) -> Output {
    let mut out = Vec::new();
    for job in jobs {
        let mut finder = ContourFinder::new(job);
        encode(&mut out, &cpu_trace(&mut finder, input));
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn run_gpu(device: &Device, input: &Input, jobs: Vec<ContourFinderConfig>) -> Output {
    let mut gpu = eidos_daedalus::gpu::GpuContourTracing::new(device).expect("kernel");
    let mut out = Vec::new();
    for job in jobs {
        let output = gpu
            .find(device, job, input.width, input.height, &input.grey)
            .expect("gpu contours");
        encode(&mut out, &output);
    }
    Output::Bytes(out)
}

macro_rules! contour_case {
    ($cpu:ident, $gpu:ident, $jobs:expr) => {
        pub(super) fn $cpu(input: &Input) -> Output {
            run_cpu(input, $jobs)
        }

        #[cfg(feature = "gpu")]
        pub(super) fn $gpu(device: &Device, input: &Input) -> Output {
            run_gpu(device, input, $jobs)
        }
    };
}

contour_case!(component_cpu, component_gpu, component_jobs(false));
contour_case!(
    component_external_cpu,
    component_external_gpu,
    component_jobs(true)
);
contour_case!(link_ccomp_cpu, link_ccomp_gpu, link_jobs(false));
contour_case!(link_external_cpu, link_external_gpu, link_jobs(true));
contour_case!(raster_cpu, raster_gpu, raster_jobs());
contour_case!(
    suzuki_external_cpu,
    suzuki_external_gpu,
    suzuki_external_jobs()
);
contour_case!(suzuki_ccomp_cpu, suzuki_ccomp_gpu, suzuki_ccomp_jobs());

/// The masks a reused finder traces in turn: the input, an empty mask, the
/// input after releasing the retained scratch, and its complement.
fn reuse_masks(input: &Input) -> Vec<Input> {
    let empty = Input::grey(
        "empty".into(),
        input.width,
        input.height,
        vec![0; input.grey.len()],
    );
    let complement = Input::grey(
        "complement".into(),
        input.width,
        input.height,
        input
            .grey
            .iter()
            .map(|&v| if v == 0 { 7 } else { 0 })
            .collect(),
    );
    vec![input.clone(), empty, input.clone(), complement]
}

fn reuse_jobs() -> Vec<ContourFinderConfig> {
    vec![
        config(SuzukiAbeCcompBorderFollowing, Four, false, Plain),
        config(SuzukiAbeCcompBorderFollowing, Four, true, ChainApproxSimple),
    ]
}

/// `release_retained_scratch` between traces of one finder.
pub(super) fn ccomp_reuse_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for job in reuse_jobs() {
        let mut finder = ContourFinder::new(job);
        for (i, mask) in reuse_masks(input).iter().enumerate() {
            if i == 2 {
                finder.release_retained_scratch();
            }
            encode(&mut out, &cpu_trace(&mut finder, mask));
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn ccomp_reuse_gpu(device: &Device, input: &Input) -> Output {
    let mut out = Vec::new();
    for job in reuse_jobs() {
        let mut gpu = eidos_daedalus::gpu::GpuContourTracing::new(device).expect("kernel");
        for (i, mask) in reuse_masks(input).iter().enumerate() {
            if i == 2 {
                gpu.release_retained_scratch(device).expect("release");
            }
            let output = gpu
                .find(device, job, mask.width, mask.height, &mask.grey)
                .expect("gpu contours");
            encode(&mut out, &output);
        }
    }
    Output::Bytes(out)
}
