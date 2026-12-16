//! Runs the rectified two-view matchers of `eidos-depth` on one pair of
//! tight grey frames and writes the disparity, for comparison against
//! OpenCV's `StereoSGBM` and `StereoBM`.
//!
//! ```text
//! depth_stereo sgbm|bm LEFT.raw RIGHT.raw WIDTH HEIGHT OUT.raw [NAME=VALUE...]
//! ```
//!
//! `OUT.raw` holds the `CV_16S` disparities, little-endian. The parameters
//! take OpenCV's names (`minDisparity`, `numDisparities`, `blockSize`,
//! `P1`, `P2`, `disp12MaxDiff`, `preFilterCap`, `uniquenessRatio`,
//! `speckleWindowSize`, `speckleRange`, `mode` = `sgbm` | `hh` for SGBM;
//! `preFilterType` = `xsobel` | `norm`, `preFilterSize`,
//! `textureThreshold` for BM), with OpenCV's defaults. The time of the
//! matching call (median of `repeat=N` runs) goes to stderr.
use eidos_frame::BorrowedLuma;
use std::time::Instant;

use eidos_depth::{BmPreFilter, SgbmMode, StereoBm, StereoBmConfig, StereoSgbm, StereoSgbmConfig};

type BoxError = Box<dyn std::error::Error>;

fn main() -> Result<(), BoxError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 6 {
        return Err(
            "usage: depth_stereo sgbm|bm LEFT RIGHT WIDTH HEIGHT OUT [NAME=VALUE...]".into(),
        );
    }
    let (width, height): (usize, usize) = (args[3].parse()?, args[4].parse()?);
    let left = std::fs::read(&args[1])?;
    let right = std::fs::read(&args[2])?;
    let (left, right) = (
        BorrowedLuma::tight_grey(&left, width, height)?,
        BorrowedLuma::tight_grey(&right, width, height)?,
    );
    let mut sgbm = StereoSgbmConfig::default();
    let mut bm = StereoBmConfig::default();
    let mut repeat = 1usize;
    for pair in &args[6..] {
        let (name, value) = pair.split_once('=').ok_or("parameters are NAME=VALUE")?;
        let int = || value.parse::<i32>();
        match name {
            "minDisparity" => (sgbm.min_disparity, bm.min_disparity) = (int()?, int()?),
            "numDisparities" => {
                (sgbm.num_disparities, bm.num_disparities) = (value.parse()?, value.parse()?)
            }
            "blockSize" => (sgbm.block_size, bm.block_size) = (value.parse()?, value.parse()?),
            "P1" => sgbm.p1 = int()?,
            "P2" => sgbm.p2 = int()?,
            "disp12MaxDiff" => (sgbm.disp12_max_diff, bm.disp12_max_diff) = (int()?, int()?),
            "preFilterCap" => (sgbm.pre_filter_cap, bm.pre_filter_cap) = (int()?, int()?),
            "uniquenessRatio" => (sgbm.uniqueness_ratio, bm.uniqueness_ratio) = (int()?, int()?),
            "speckleWindowSize" => {
                (sgbm.speckle_window_size, bm.speckle_window_size) =
                    (value.parse()?, value.parse()?)
            }
            "speckleRange" => (sgbm.speckle_range, bm.speckle_range) = (int()?, int()?),
            "mode" => {
                sgbm.mode = match value {
                    "sgbm" => SgbmMode::Sgbm,
                    "hh" => SgbmMode::Hh,
                    _ => return Err("mode is sgbm or hh".into()),
                }
            }
            "preFilterType" => {
                bm.pre_filter = match value {
                    "xsobel" => BmPreFilter::XSobel,
                    "norm" => BmPreFilter::NormalizedResponse,
                    _ => return Err("preFilterType is xsobel or norm".into()),
                }
            }
            "preFilterSize" => bm.pre_filter_size = value.parse()?,
            "textureThreshold" => bm.texture_threshold = int()?,
            "repeat" => repeat = value.parse::<usize>()?.max(1),
            _ => return Err(format!("unknown parameter {name}").into()),
        }
    }
    let mut out = Vec::new();
    let mut times = Vec::new();
    match args[0].as_str() {
        "sgbm" => {
            let mut matcher = StereoSgbm::new(sgbm);
            for _ in 0..repeat {
                let start = Instant::now();
                matcher.compute(left.as_borrowed(), right.as_borrowed(), &mut out)?;
                times.push(start.elapsed().as_secs_f64());
            }
        }
        "bm" => {
            let mut matcher = StereoBm::new(bm);
            for _ in 0..repeat {
                let start = Instant::now();
                matcher.compute(left.as_borrowed(), right.as_borrowed(), &mut out)?;
                times.push(start.elapsed().as_secs_f64());
            }
        }
        _ => return Err("the matcher is sgbm or bm".into()),
    }
    times.sort_by(f64::total_cmp);
    let bytes: Vec<u8> = out.iter().flat_map(|d| d.to_le_bytes()).collect();
    std::fs::write(&args[5], bytes)?;
    let mut err = std::io::stderr().lock();
    use std::io::Write;
    writeln!(
        err,
        "{} {}x{}: {:.2} ms",
        args[0],
        width,
        height,
        times[times.len() / 2] * 1e3
    )?;
    Ok(())
}
