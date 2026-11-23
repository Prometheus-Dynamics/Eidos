//! Timing of the feature operations on one grey frame (1280x800 by
//! default): FAST, Shi-Tomasi and Harris corners with sub-pixel refinement,
//! ORB, BRIEF and brute-force Hamming matching.
//!
//! Each operation is built once and run `--warmup` times, then timed over
//! `--iterations` calls on the same frame; the table gives the minimum,
//! median, p99 and mean per call in milliseconds and the output count.
//!
//! ```text
//! features_bench [--input IMAGE] [--width 1280] [--height 800]
//!                [--iterations 200] [--warmup 20]
//! ```
//!
//! Without `--input` the frame is a synthetic scene (filled rectangles,
//! triangles and disks over a striped background, with noise). An input
//! image is converted to grey and resized to the frame size. The matching
//! rows match the frame's ORB descriptors (500, and 1500 for the last
//! row) against those of the frame shifted by (5, 3) pixels.

#![allow(clippy::print_stdout, clippy::print_stderr)] // the table is the output

use eidos_frame::BorrowedLuma;
use std::error::Error;
use std::hint::black_box;
use std::path::PathBuf;
use std::time::Instant;

use eidos_features::{
    BinaryDescriptors, Brief, BriefConfig, BruteForceMatcher, CornerSubPix, CornerSubPixConfig,
    FastConfig, FastDetector, GoodFeatures, GoodFeaturesConfig, KeyPoint, KnnMatches, Orb,
    OrbConfig, ratio_test,
};

type BenchResult<T> = Result<T, Box<dyn Error>>;

struct Args {
    input: Option<PathBuf>,
    width: usize,
    height: usize,
    iterations: usize,
    warmup: usize,
}

fn parse_args() -> BenchResult<Args> {
    let mut args = Args {
        input: None,
        width: 1280,
        height: 800,
        iterations: 200,
        warmup: 20,
    };
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        let mut value = || it.next().ok_or_else(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--input" => args.input = Some(PathBuf::from(value()?)),
            "--width" => args.width = value()?.parse()?,
            "--height" => args.height = value()?.parse()?,
            "--iterations" => args.iterations = value()?.parse()?,
            "--warmup" => args.warmup = value()?.parse()?,
            "--help" | "-h" => {
                println!(
                    "features_bench [--input IMAGE] [--width W] [--height H] [--iterations N] [--warmup N]"
                );
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument {other}").into()),
        }
    }
    Ok(args)
}

/// The synthetic scene of the features crate's tests, at any size.
fn scene(width: usize, height: usize, seed: u32) -> Vec<u8> {
    let mut state = seed;
    let mut next = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        i64::from(state >> 8)
    };
    let (w, h) = (width as i64, height as i64);
    let mut img: Vec<i64> = (0..h)
        .flat_map(|y| (0..w).map(move |x| 90 + (x * 3 + y * 2) % 40))
        .collect();
    for _ in 0..12 + (w * h) / 4000 {
        let kind = next() % 3;
        let (cx, cy) = (next() % w, next() % h);
        let r = 4 + next() % 28;
        let val = next() % 256;
        let tri: Vec<(i64, i64)> = if kind == 1 {
            (0..3)
                .map(|_| (cx + next() % (2 * r + 1) - r, cy + next() % (2 * r + 1) - r))
                .collect()
        } else {
            Vec::new()
        };
        // A collinear triangle's edge test holds along its whole line, so
        // triangles are tested over the frame, as the tests' scene does.
        let (ys, xs) = if kind == 1 {
            (0..h, 0..w)
        } else {
            (
                (cy - r).max(0)..(cy + r + 1).min(h),
                (cx - r).max(0)..(cx + r + 1).min(w),
            )
        };
        for y in ys {
            for x in xs.clone() {
                let inside = match kind {
                    0 => (x - cx).abs() <= r && (y - cy).abs() <= (r * 2) / 3,
                    1 => {
                        let [(x0, y0), (x1, y1), (x2, y2)] = [tri[0], tri[1], tri[2]];
                        let area = (x1 - x0) * (y2 - y0) - (y1 - y0) * (x2 - x0);
                        let s = if area >= 0 { 1 } else { -1 };
                        ((x1 - x0) * (y - y0) - (y1 - y0) * (x - x0)) * s >= 0
                            && ((x2 - x1) * (y - y1) - (y2 - y1) * (x - x1)) * s >= 0
                            && ((x0 - x2) * (y - y2) - (y0 - y2) * (x - x2)) * s >= 0
                    }
                    _ => (x - cx) * (x - cx) + (y - cy) * (y - cy) <= r * r,
                };
                if inside {
                    img[(y * w + x) as usize] = val;
                }
            }
        }
    }
    img.iter()
        .map(|&v| (v + next() % 7 - 3).clamp(0, 255) as u8)
        .collect()
}

fn load(args: &Args) -> BenchResult<Vec<u8>> {
    let Some(path) = &args.input else {
        return Ok(scene(args.width, args.height, 17));
    };
    let grey = image::open(path)?.into_luma8();
    let resized = image::imageops::resize(
        &grey,
        args.width as u32,
        args.height as u32,
        image::imageops::FilterType::Triangle,
    );
    Ok(resized.into_raw())
}

struct Row {
    name: &'static str,
    times_ms: Vec<f64>,
    count: usize,
}

fn time(name: &'static str, args: &Args, mut run: impl FnMut() -> usize) -> Row {
    for _ in 0..args.warmup {
        black_box(run());
    }
    let mut times_ms = Vec::with_capacity(args.iterations);
    let mut count = 0;
    for _ in 0..args.iterations {
        let start = Instant::now();
        count = black_box(run());
        times_ms.push(start.elapsed().as_secs_f64() * 1e3);
    }
    times_ms.sort_by(f64::total_cmp);
    Row {
        name,
        times_ms,
        count,
    }
}

fn main() -> BenchResult<()> {
    let args = parse_args()?;
    let (w, h) = (args.width, args.height);
    let pixels = load(&args)?;
    let image = BorrowedLuma::tight_grey(&pixels, w, h)?;
    // The frame moved by (5, 3), for the matching rows.
    let shifted: Vec<u8> = (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            pixels[y.saturating_sub(3) * w + x.saturating_sub(5)]
        })
        .collect();
    let shifted_image = BorrowedLuma::tight_grey(&shifted, w, h)?;

    let mut rows = Vec::new();
    let mut keypoints: Vec<KeyPoint> = Vec::new();

    let mut fast = FastDetector::new(FastConfig {
        threshold: 20,
        ..FastConfig::default()
    });
    rows.push(time("fast 9/16 t20 nms", &args, || {
        fast.detect(image.as_borrowed(), &mut keypoints)
            .expect("fast");
        keypoints.len()
    }));
    let mut fast10 = FastDetector::new(FastConfig::default());
    rows.push(time("fast 9/16 t10 nms", &args, || {
        fast10
            .detect(image.as_borrowed(), &mut keypoints)
            .expect("fast");
        keypoints.len()
    }));

    let gftt_config = GoodFeaturesConfig {
        max_corners: 1000,
        quality_level: 0.01,
        min_distance: 10.0,
        ..GoodFeaturesConfig::default()
    };
    let mut shi_tomasi = GoodFeatures::new(gftt_config);
    let mut corners = Vec::new();
    rows.push(time("shi-tomasi 1000 bs3 d10", &args, || {
        shi_tomasi
            .detect(image.as_borrowed(), &mut corners)
            .expect("gftt");
        corners.len()
    }));
    let mut harris = GoodFeatures::new(GoodFeaturesConfig {
        use_harris: true,
        ..gftt_config
    });
    rows.push(time("harris 1000 bs3 d10", &args, || {
        harris
            .detect(image.as_borrowed(), &mut corners)
            .expect("gftt");
        corners.len()
    }));
    shi_tomasi.detect(image.as_borrowed(), &mut corners)?;
    let initial = corners.clone();
    let mut subpix = CornerSubPix::new(CornerSubPixConfig::default());
    rows.push(time("corner subpix 11x11", &args, || {
        corners.clear();
        corners.extend_from_slice(&initial);
        subpix
            .refine(image.as_borrowed(), &mut corners)
            .expect("subpix");
        corners.len()
    }));

    let mut orb = Orb::new(OrbConfig::default());
    let mut descriptors = BinaryDescriptors::default();
    rows.push(time("orb 500", &args, || {
        orb.detect_and_compute(image.as_borrowed(), &mut keypoints, &mut descriptors)
            .expect("orb");
        keypoints.len()
    }));
    rows.push(time("orb 500 detect only", &args, || {
        orb.detect(image.as_borrowed(), &mut keypoints)
            .expect("orb");
        keypoints.len()
    }));
    let mut orb2000 = Orb::new(OrbConfig {
        n_features: 2000,
        ..OrbConfig::default()
    });
    rows.push(time("orb 2000", &args, || {
        orb2000
            .detect_and_compute(image.as_borrowed(), &mut keypoints, &mut descriptors)
            .expect("orb");
        keypoints.len()
    }));

    fast.detect(image.as_borrowed(), &mut keypoints)?;
    let fast_points = keypoints.clone();
    let mut brief = Brief::new(BriefConfig::default());
    rows.push(time("brief on fast t20", &args, || {
        keypoints.clear();
        keypoints.extend_from_slice(&fast_points);
        brief
            .compute(image.as_borrowed(), &mut keypoints, &mut descriptors)
            .expect("brief");
        keypoints.len()
    }));

    let (mut query, mut train) = (BinaryDescriptors::default(), BinaryDescriptors::default());
    orb.detect_and_compute(image.as_borrowed(), &mut keypoints, &mut query)?;
    let mut train_points = Vec::new();
    orb.detect_and_compute(shifted_image.as_borrowed(), &mut train_points, &mut train)?;
    let mut matcher = BruteForceMatcher::new(false);
    let mut matches = Vec::new();
    rows.push(time("match 500x500", &args, || {
        matcher
            .match_hamming(&query, &train, &mut matches)
            .expect("match");
        matches.len()
    }));
    let mut cross = BruteForceMatcher::new(true);
    rows.push(time("match 500x500 cross-check", &args, || {
        cross
            .match_hamming(&query, &train, &mut matches)
            .expect("match");
        matches.len()
    }));
    let mut knn = KnnMatches::default();
    rows.push(time("knn2 500x500 + ratio 0.8", &args, || {
        matcher
            .knn_match_hamming(&query, &train, 2, &mut knn)
            .expect("knn");
        ratio_test(&knn, 0.8, &mut matches);
        matches.len()
    }));

    // The point-cloud case: 1500 ORB features a frame.
    let mut orb1500 = Orb::new(OrbConfig {
        n_features: 1500,
        ..OrbConfig::default()
    });
    let (mut query1500, mut train1500) =
        (BinaryDescriptors::default(), BinaryDescriptors::default());
    orb1500.detect_and_compute(image.as_borrowed(), &mut keypoints, &mut query1500)?;
    orb1500.detect_and_compute(
        shifted_image.as_borrowed(),
        &mut train_points,
        &mut train1500,
    )?;
    rows.push(time("knn2 1500x1500 + ratio 0.75", &args, || {
        matcher
            .knn_match_hamming(&query1500, &train1500, 2, &mut knn)
            .expect("knn");
        ratio_test(&knn, 0.75, &mut matches);
        matches.len()
    }));

    println!(
        "features_bench {w}x{h} {} iterations {} warmup ({})",
        args.iterations,
        args.warmup,
        args.input
            .as_ref()
            .map_or("synthetic scene".to_owned(), |p| p.display().to_string())
    );
    println!(
        "{:<28} {:>9} {:>9} {:>9} {:>9} {:>7}",
        "operation", "min ms", "p50 ms", "p99 ms", "mean ms", "count"
    );
    for row in &rows {
        let n = row.times_ms.len();
        let at = |q: f64| row.times_ms[((n as f64 - 1.0) * q).round() as usize];
        let mean = row.times_ms.iter().sum::<f64>() / n as f64;
        println!(
            "{:<28} {:>9.3} {:>9.3} {:>9.3} {:>9.3} {:>7}",
            row.name,
            row.times_ms[0],
            at(0.5),
            at(0.99),
            mean,
            row.count
        );
    }
    Ok(())
}
