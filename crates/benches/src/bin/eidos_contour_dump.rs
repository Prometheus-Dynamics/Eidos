use std::{
    fs,
    fs::File,
    io::{BufReader, Read, Write},
    path::PathBuf,
};

use eidos_contour::{
    ContourApproximationMode, ContourFinder, ContourFinderArgs, ContourFinderConfig,
    ContourTraceAlgorithm, polygon_area, polygon_perimeter,
};
use eidos_core::{ColorSpace, FourCc, FrameLease, MaskFrame, MediaFormat, Resolution};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let raw = arg_value(&args, "--mask-raw")
        .map(PathBuf::from)
        .ok_or("--mask-raw is required")?;
    let width = arg_value(&args, "--width")
        .ok_or("--width is required")?
        .parse::<usize>()?;
    let height = arg_value(&args, "--height")
        .ok_or("--height is required")?
        .parse::<usize>()?;
    let max_frames = arg_value(&args, "--max-frames")
        .map(|value| value.parse::<usize>())
        .transpose()?;
    let out = arg_value(&args, "--out").map(PathBuf::from);

    let mut reader = BufReader::new(File::open(raw)?);
    let mut raw = vec![0u8; width.saturating_mul(height)];
    let mut mask = mask_frame(width, height)?;
    let mut finder = ContourFinder::new(ContourFinderConfig {
        external_only: true,
        algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
        approximation: ContourApproximationMode::ChainApproxSimple,
        ..ContourFinderConfig::default()
    });
    let mut writer: Box<dyn Write> = match out {
        Some(path) => {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            Box::new(File::create(path)?)
        }
        None => Box::new(std::io::stdout()),
    };
    writeln!(writer, "frame,index,x,y,width,height,points,area,perimeter")?;

    let mut frame = 0usize;
    loop {
        match reader.read_exact(&mut raw) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(err) => return Err(err.into()),
        }
        copy_mask_to_frame(&raw, &mut mask)?;
        let contours = finder.apply(ContourFinderArgs { mask: &mask })?;
        for (index, contour) in contours.items.iter().enumerate() {
            let Some((min_x, min_y, max_x, max_y)) = contour_bounds(&contour.points) else {
                continue;
            };
            writeln!(
                writer,
                "{frame},{index},{min_x},{min_y},{},{},{},{:.6},{:.6}",
                max_x - min_x + 1,
                max_y - min_y + 1,
                contour.points.len(),
                polygon_area(&contour.points),
                polygon_perimeter(&contour.points, true)
            )?;
        }
        frame += 1;
        if max_frames.is_some_and(|max| frame >= max) {
            break;
        }
    }
    Ok(())
}

fn contour_bounds(points: &[eidos_contour::PointI]) -> Option<(i32, i32, i32, i32)> {
    let first = *points.first()?;
    let mut min_x = first.x;
    let mut min_y = first.y;
    let mut max_x = first.x;
    let mut max_y = first.y;
    for point in points {
        min_x = min_x.min(point.x);
        min_y = min_y.min(point.y);
        max_x = max_x.max(point.x);
        max_y = max_y.max(point.y);
    }
    Some((min_x, min_y, max_x, max_y))
}

fn mask_frame(width: usize, height: usize) -> Result<MaskFrame, Box<dyn std::error::Error>> {
    let resolution = Resolution::new(width as u32, height as u32).ok_or("invalid resolution")?;
    let format = MediaFormat::new(FourCc::R8, resolution, ColorSpace::Unknown);
    Ok(MaskFrame::from_frame_unchecked(
        FrameLease::allocate_host_owned(format, 0)?,
    ))
}

fn copy_mask_to_frame(raw: &[u8], frame: &mut MaskFrame) -> Result<(), Box<dyn std::error::Error>> {
    let descriptor = frame.as_frame().descriptor();
    let width = descriptor.width as usize;
    let mut rows = frame.as_frame_mut().visible_rows_mut(0)?;
    rows.for_each_row_mut(|y, mut row| {
        row.data()[..width].copy_from_slice(&raw[y * width..y * width + width]);
    });
    Ok(())
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find_map(|pair| (pair[0] == name).then(|| pair[1].clone()))
}
