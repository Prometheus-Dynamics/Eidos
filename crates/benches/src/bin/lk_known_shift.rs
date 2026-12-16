//! Lucas-Kanade error on pure known motions: a frame of a raw grey clip is
//! warped by an exact translation (or a rotation about the image centre),
//! and points of the original are tracked into the warped frame with the
//! node's tracker configuration. The error is the tracked position minus
//! the known position; with companions, the levels come from
//! `with_box_pyramid` (built before the call), as the node reads them.
//!
//! ```text
//! lk_known_shift RAW WIDTH HEIGHT [--frame N] [--points N] [--levels L]
//!                [--radius R] [--iter N] [--epsilon E] [--companions]
//! ```
//!
//! The warp is bilinear (the sampled image has no exact subpixel shift);
//! the known motion is the warp's, so the error includes the resampling.

#![allow(clippy::print_stdout, clippy::print_stderr)]

use std::error::Error;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;

use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FrameLease, FramePool, MediaFormat,
    Resolution, packed_layouts,
};
use eidos_features::{GoodFeatures, GoodFeaturesConfig, KeyPoint};
use eidos_motion::{
    FrameGeneration, MotionPoint, SparseFlowStatus, SparseLucasKanade, SparseLucasKanadeArgs,
    SparseLucasKanadeConfig,
};

type BenchResult<T> = Result<T, Box<dyn Error>>;

struct Args {
    raw: PathBuf,
    width: usize,
    height: usize,
    frame: usize,
    points: u32,
    levels: u8,
    radius: u32,
    iterations: u16,
    epsilon: f32,
    companions: bool,
}

fn parse() -> BenchResult<Args> {
    let mut words = std::env::args().skip(1);
    let raw = PathBuf::from(words.next().ok_or("RAW")?);
    let width = words.next().ok_or("WIDTH")?.parse()?;
    let height = words.next().ok_or("HEIGHT")?.parse()?;
    let mut a = Args {
        raw,
        width,
        height,
        frame: 0,
        points: 200,
        levels: 3,
        radius: 7,
        iterations: 10,
        epsilon: 0.01,
        companions: false,
    };
    while let Some(flag) = words.next() {
        let mut value = || words.next().ok_or_else(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--frame" => a.frame = value()?.parse()?,
            "--points" => a.points = value()?.parse()?,
            "--levels" => a.levels = value()?.parse()?,
            "--radius" => a.radius = value()?.parse()?,
            "--iter" => a.iterations = value()?.parse()?,
            "--epsilon" => a.epsilon = value()?.parse()?,
            "--companions" => a.companions = true,
            other => return Err(format!("unknown flag {other}").into()),
        }
    }
    Ok(a)
}

/// Bilinear sample of a tight grey image at `(x, y)` (clamped to the edge).
fn sample(src: &[u8], w: usize, h: usize, x: f64, y: f64) -> f64 {
    let x = x.clamp(0.0, (w - 1) as f64);
    let y = y.clamp(0.0, (h - 1) as f64);
    let (x0, y0) = (x.floor() as usize, y.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let (fx, fy) = (x - x0 as f64, y - y0 as f64);
    let p = |xx: usize, yy: usize| f64::from(src[yy * w + xx]);
    (p(x0, y0) * (1.0 - fx) + p(x1, y0) * fx) * (1.0 - fy)
        + (p(x0, y1) * (1.0 - fx) + p(x1, y1) * fx) * fy
}

/// `src` warped so that output `p` takes the value of `src` at `M p`, where
/// `M` maps a point of the original to where it moves: a translation
/// `(dx, dy)` or a rotation by `angle` about the image centre.
fn warp(src: &[u8], w: usize, h: usize, motion: Motion) -> Vec<u8> {
    let (cx, cy) = ((w as f64 - 1.0) / 2.0, (h as f64 - 1.0) / 2.0);
    let mut out = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            let (sx, sy) = match motion {
                Motion::Translate(dx, dy) => (x as f64 - dx, y as f64 - dy),
                Motion::Rotate(angle) => {
                    let (c, s) = (angle.cos(), angle.sin());
                    let (rx, ry) = (x as f64 - cx, y as f64 - cy);
                    // Inverse rotation: where the output pixel came from.
                    (cx + c * rx + s * ry, cy - s * rx + c * ry)
                }
            };
            out[y * w + x] = sample(src, w, h, sx, sy).round().clamp(0.0, 255.0) as u8;
        }
    }
    out
}

#[derive(Clone, Copy)]
enum Motion {
    Translate(f64, f64),
    Rotate(f64),
}

/// The known position of point `p` after `motion`.
fn moved(p: (f64, f64), motion: Motion, w: usize, h: usize) -> (f64, f64) {
    match motion {
        Motion::Translate(dx, dy) => (p.0 + dx, p.1 + dy),
        Motion::Rotate(angle) => {
            let (cx, cy) = ((w as f64 - 1.0) / 2.0, (h as f64 - 1.0) / 2.0);
            let (c, s) = (angle.cos(), angle.sin());
            let (rx, ry) = (p.0 - cx, p.1 - cy);
            (cx + c * rx - s * ry, cy + s * rx + c * ry)
        }
    }
}

fn lease(
    pixels: &[u8],
    w: usize,
    h: usize,
    index: u64,
    pool: &FramePool,
    _companions: bool,
) -> BenchResult<FrameLease> {
    let format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(w as u32, h as u32).ok_or("size")?,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let layouts = packed_layouts(FourCc::GREY, w as u32, h as u32, None, None)?;
    let mut frame = pool.acquire(FrameEntry::new(index, index, format, layouts))?;
    {
        let mut planes = frame.write().ok_or("frame not writable")?;
        let plane = planes.plane(0).ok_or("missing plane 0")?;
        plane.data[..pixels.len()].copy_from_slice(pixels);
    }
    Ok(frame)
}

fn main() -> BenchResult<()> {
    let a = parse()?;
    let size = a.width * a.height;
    let mut raw = File::open(&a.raw)?;
    raw.seek(SeekFrom::Start((a.frame * size) as u64))?;
    let mut pixels = vec![0u8; size];
    raw.read_exact(&mut pixels)?;

    // The points: the node's detector on the original.
    let mut good = GoodFeatures::new(GoodFeaturesConfig {
        max_corners: a.points,
        quality_level: 0.01,
        min_distance: 8.0,
        ..GoodFeaturesConfig::default()
    });
    let pool: FramePool<()> = FramePool::host(8, BufferSize::new(size.max(1), 0))?;
    let original = lease(&pixels, a.width, a.height, 0, &pool, a.companions)?;
    let original_levels = if a.companions {
        Some(eidos_frame::pyramid::build_box_pyramid(
            &original,
            a.levels as u8,
            1,
        )?)
    } else {
        None
    };
    let mut corners: Vec<KeyPoint> = Vec::new();
    good.detect_frame(&original, &mut corners)?;
    let points: Vec<MotionPoint> = corners
        .iter()
        .map(|k| MotionPoint { x: k.x, y: k.y })
        .collect();

    let config = SparseLucasKanadeConfig {
        window_radius: a.radius,
        pyramid_levels: a.levels,
        max_iterations: a.iterations,
        epsilon: a.epsilon,
        min_eigenvalue: 1e-4,
        ..SparseLucasKanadeConfig::default()
    };
    println!(
        "lk_known_shift: frame {} ({}x{}), {} points, radius {}, {} levels, {} iterations, epsilon {}, companions {}",
        a.frame,
        a.width,
        a.height,
        points.len(),
        a.radius,
        a.levels,
        a.iterations,
        a.epsilon,
        if a.companions { "on" } else { "off" }
    );
    let motions = [
        ("translate (0.25, 0)", Motion::Translate(0.25, 0.0)),
        ("translate (0.5, 0.5)", Motion::Translate(0.5, 0.5)),
        ("translate (1.5, -0.75)", Motion::Translate(1.5, -0.75)),
        ("translate (4.3, 2.1)", Motion::Translate(4.3, 2.1)),
        ("translate (12, -6)", Motion::Translate(12.0, -6.0)),
        ("translate (22, 0)", Motion::Translate(22.0, 0.0)),
        ("translate (22, 3)", Motion::Translate(22.0, 3.0)),
        ("rotate 0.5 deg", Motion::Rotate(0.5f64.to_radians())),
        ("rotate 2 deg", Motion::Rotate(2.0f64.to_radians())),
    ];
    let mut lk = SparseLucasKanade::new(config);
    for (name, motion) in motions {
        let warped = warp(&pixels, a.width, a.height, motion);
        let current = lease(&warped, a.width, a.height, 1, &pool, a.companions)?;
        let mut out = Vec::new();
        if a.companions {
            let current_levels =
                eidos_frame::pyramid::build_box_pyramid(&current, a.levels as u8, 1)?;
            lk.track_chained_pyramid_into(
                SparseLucasKanadeArgs {
                    prev: (&original).into(),
                    current: (&current).into(),
                    points: &points,
                },
                original_levels.as_ref(),
                Some(&current_levels),
                FrameGeneration(1_000_000 + 2 * a.frame as u64),
                FrameGeneration(1_000_001 + 2 * a.frame as u64),
                &mut out,
            )?;
        } else {
            lk.track_into(
                SparseLucasKanadeArgs {
                    prev: (&original).into(),
                    current: (&current).into(),
                    points: &points,
                },
                &mut out,
            )?;
        }
        let mut errors: Vec<f64> = Vec::new();
        for (point, obs) in points.iter().zip(&out) {
            if obs.status != SparseFlowStatus::Tracked {
                continue;
            }
            let want = moved(
                (f64::from(point.x), f64::from(point.y)),
                motion,
                a.width,
                a.height,
            );
            let got = (f64::from(obs.flow.end.x), f64::from(obs.flow.end.y));
            errors.push(((got.0 - want.0).powi(2) + (got.1 - want.1).powi(2)).sqrt());
        }
        errors.sort_by(f64::total_cmp);
        let pct = |p: f64| {
            if errors.is_empty() {
                f64::NAN
            } else {
                errors[(((p / 100.0) * errors.len() as f64).ceil() as usize).clamp(1, errors.len())
                    - 1]
            }
        };
        println!(
            "  {:<24} tracked {:>3}/{:<3}  error median {:.3} px  p90 {:.3} px  p99 {:.3} px",
            name,
            errors.len(),
            points.len(),
            pct(50.0),
            pct(90.0),
            pct(99.0)
        );
    }
    Ok(())
}
