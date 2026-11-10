//! The `detectors.tracked` case: `eidos_detectors::aruco::TrackWindowSearch::apply_windows_mask_into`
//! (the tracked tag detector's window search) against
//! `eidos_daedalus::gpu::GpuTrackedWindows`, quad for quad in order and the
//! same pixel count, with the window mask and the full search's mask.
//!
//! The levels are the run quad case's scenes (markers at every size,
//! turned, at the edges, touching clutter; shapes at the gates' edges)
//! painted dark on a light textured ground, so the inverted adaptive mean
//! finds them, and two textured scenes. Each level runs window lists in
//! frame pixels of a frame the level's size and of one about twice it: the
//! whole frame, random windows (some past the frame, some empty, some
//! overlapping so they merge), and small windows at the corners. The
//! settings: the default mask prep and finder, a wider radius with other
//! offsets, radius 1 without inversion, and no solid gate with a loose
//! finder. No job is one the GPU refuses.

use eidos_aruco::{ArucoMaskPrepConfig, ArucoQuads, CandidateQuadFinderConfig};
use eidos_detectors::aruco::{TrackRoi, TrackWindowSearch};
use eidos_mask::AdaptiveThresholdConfig;

use super::motion::xorshift;
use super::run_quads::run_quad_inputs;
use super::{Input, Output, grey_frame, texture};

#[cfg(feature = "gpu")]
type Device = eidos_daedalus::gpu::GpuDevice;

fn prep(radius: usize, offset: i16, invert: bool) -> ArucoMaskPrepConfig {
    ArucoMaskPrepConfig {
        adaptive: AdaptiveThresholdConfig { radius, offset },
        invert,
    }
}

/// The searches every input runs: full mask, window mask, finder.
fn searches() -> Vec<TrackWindowSearch> {
    let base = CandidateQuadFinderConfig::default();
    let loose = CandidateQuadFinderConfig {
        min_width: 1,
        min_height: 1,
        solid_max_side: 0,
        douglas_peucker_fraction_x1000: 120,
        douglas_peucker_min_x100: 0,
        dp_hull_fallback_min_side: 6,
        ..base
    };
    [
        (prep(3, 7, true), prep(3, 4, true), base),
        (prep(5, 10, true), prep(5, 2, true), base),
        (prep(1, -6, false), prep(1, -3, false), base),
        (prep(3, 7, true), prep(3, 12, true), loose),
    ]
    .into_iter()
    .map(|(full, window, quads)| TrackWindowSearch::new(full, window, quads, 16))
    .collect()
}

/// The run quad scenes painted dark on a light textured ground, and two
/// textured scenes.
pub(super) fn tracked_inputs() -> Vec<Input> {
    let mut out: Vec<Input> = run_quad_inputs()
        .into_iter()
        .filter(|input| input.width >= 8 && input.height >= 8)
        .map(|input| {
            let w = input.width;
            let grey = input
                .grey
                .iter()
                .enumerate()
                .map(|(i, &m)| {
                    let (x, y) = ((i % w) as f64, (i / w) as f64);
                    let t = 30.0 * (texture(x, y) / 255.0 - 0.5);
                    let base = if m != 0 { 45.0 } else { 205.0 };
                    (base + t).clamp(0.0, 255.0) as u8
                })
                .collect();
            Input::grey(format!("{} painted", input.name), w, input.height, grey)
        })
        .collect();
    for &(w, h) in &[(97, 61), (320, 240)] {
        let grey = (0..w * h)
            .map(|i| {
                let (x, y) = ((i % w) as f64, (i / w) as f64);
                texture(3.0 * x, 3.0 * y) as u8
            })
            .collect();
        out.push(Input::grey(format!("texture {w}x{h}"), w, h, grey));
    }
    out
}

/// The frame sizes and window lists of `input`.
fn window_sets(input: &Input) -> Vec<((u32, u32), Vec<TrackRoi>)> {
    let (w, h) = (input.width as u32, input.height as u32);
    let mut seed = 0x7ac4_e0d1_93b5_26f8u64 ^ (u64::from(w) << 20) ^ u64::from(h);
    let mut out = Vec::new();
    for frame in [(w, h), (2 * w + 1, 2 * h - 1)] {
        let (fw, fh) = (frame.0 as f32, frame.1 as f32);
        let window = |x0: f32, y0: f32, x1: f32, y1: f32| TrackRoi {
            x0,
            y0,
            x1,
            y1,
            track: 0,
        };
        out.push((frame, vec![window(0.0, 0.0, fw, fh)]));
        for _ in 0..3 {
            let count = 1 + xorshift(&mut seed) % 5;
            let mut list = Vec::new();
            for _ in 0..count {
                let mut unit = || (xorshift(&mut seed) % 10_000) as f32 / 10_000.0;
                let x0 = fw * (1.2 * unit() - 0.1);
                let y0 = fh * (1.2 * unit() - 0.1);
                let x1 = x0 + fw * (0.7 * unit() - 0.05);
                let y1 = y0 + fh * (0.7 * unit() - 0.05);
                list.push(window(x0, y0, x1, y1));
            }
            out.push((frame, list));
        }
        let (sx, sy) = (fw * 0.3, fh * 0.3);
        out.push((
            frame,
            vec![
                window(0.5, 0.5, sx, sy),
                window(fw - sx, 1.25, fw - 0.5, sy),
                window(0.0, fh - sy, sx + 0.75, fh),
                window(fw - sx - 0.25, fh - sy + 0.5, fw + 3.0, fh + 3.0),
                window(fw * 0.25, fh * 0.25, fw * 0.75, fh * 0.75),
                window(fw * 0.5, fh * 0.5, fw * 0.6, fh * 0.6),
            ],
        ));
    }
    out
}

fn push_quads(out: &mut Vec<u8>, quads: &[eidos_aruco::ArucoQuad], pixels: u64) {
    out.extend(pixels.to_le_bytes());
    out.extend((quads.len() as u32).to_le_bytes());
    for q in quads {
        for c in &q.corners {
            out.extend(c.x.to_le_bytes());
            out.extend(c.y.to_le_bytes());
        }
    }
}

pub(super) fn tracked_cpu(input: &Input) -> Output {
    let level = grey_frame(&input.grey, input.width, input.height);
    let mut out = Vec::new();
    let mut quads = ArucoQuads::default();
    for mut search in searches() {
        for (frame, windows) in window_sets(input) {
            for full_mask in [false, true] {
                let pixels = search
                    .apply_windows_mask_into(&level, &windows, frame, full_mask, &mut quads)
                    .expect("window search");
                push_quads(&mut out, &quads.items, pixels);
            }
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn tracked_gpu(device: &Device, input: &Input) -> Output {
    let mut kernel = eidos_daedalus::gpu::GpuTrackedWindows::new(device).expect("kernel");
    let mut out = Vec::new();
    for search in searches() {
        for (frame, windows) in window_sets(input) {
            for full_mask in [false, true] {
                let (quads, pixels) = kernel
                    .apply(
                        device,
                        &search,
                        &input.grey,
                        input.width,
                        input.height,
                        &windows,
                        frame,
                        full_mask,
                    )
                    .expect("window search");
                push_quads(&mut out, &quads, pixels);
            }
        }
    }
    Output::Bytes(out)
}
