use std::{fs::File, io::Write, path::Path};

use eidos_aruco::BitGridSampleMode;
use eidos_core::{ColorSpace, FourCc, FrameLease, LumaFrame, MaskFrame, MediaFormat, Resolution};

use crate::RoiFill;

pub(super) fn write_pgm(
    path: &Path,
    width: usize,
    height: usize,
    data: &[u8],
) -> Result<(), Box<dyn std::error::Error>> {
    let mut file = File::create(path)?;
    write!(file, "P5\n{width} {height}\n255\n")?;
    file.write_all(data)?;
    Ok(())
}

pub(super) fn write_mask_pgm(
    path: &Path,
    width: usize,
    height: usize,
    mask: &MaskFrame,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut out = vec![0u8; width * height];
    let rows = mask.as_frame().visible_rows(0)?;
    for y in 0..height {
        let row = rows.row(y).ok_or("mask row outside plane")?;
        out[y * width..y * width + width].copy_from_slice(&row.data()[..width]);
    }
    write_pgm(path, width, height, &out)
}

pub(super) fn luma_frame(
    width: usize,
    height: usize,
) -> Result<LumaFrame, Box<dyn std::error::Error>> {
    let resolution = Resolution::new(width as u32, height as u32).ok_or("invalid resolution")?;
    let format = MediaFormat::new(FourCc::R8, resolution, ColorSpace::Unknown);
    Ok(LumaFrame::from_frame_unchecked(
        FrameLease::allocate_host_owned(format, 0)?,
    ))
}

pub(super) fn mask_frame(
    width: usize,
    height: usize,
) -> Result<MaskFrame, Box<dyn std::error::Error>> {
    let resolution = Resolution::new(width as u32, height as u32).ok_or("invalid resolution")?;
    let format = MediaFormat::new(FourCc::R8, resolution, ColorSpace::Unknown);
    Ok(MaskFrame::from_frame_unchecked(
        FrameLease::allocate_host_owned(format, 0)?,
    ))
}

pub(super) fn copy_gray_to_frame(
    raw: &[u8],
    frame: &mut LumaFrame,
) -> Result<(), Box<dyn std::error::Error>> {
    let descriptor = frame.as_frame().descriptor();
    let width = descriptor.width as usize;
    let mut rows = frame.as_frame_mut().visible_rows_mut(0)?;
    rows.for_each_row_mut(|y, mut row| {
        row.data()[..width].copy_from_slice(&raw[y * width..y * width + width]);
    });
    Ok(())
}

pub(super) fn parse_decode_sample_mode(
    value: &str,
) -> Result<BitGridSampleMode, Box<dyn std::error::Error>> {
    match value {
        "point" => Ok(BitGridSampleMode::Point),
        "mean3x3" => Ok(BitGridSampleMode::Mean3x3),
        "mean3x3-border-sweep3" | "mean3x3_border_sweep3" | "border-sweep3" => {
            Ok(BitGridSampleMode::Mean3x3BorderSweep3)
        }
        _ => Err("unsupported --decode-sample-mode for debug binary".into()),
    }
}

pub(super) fn parse_roi_fill(value: &str) -> Result<RoiFill, Box<dyn std::error::Error>> {
    match value {
        "none" | "off" | "false" => Ok(RoiFill::None),
        "close3x3" | "close-3x3" | "close" => Ok(RoiFill::Close3x3),
        "open3x3-close3x3" | "open-close3x3" | "open-close" | "despeckle-close" => {
            Ok(RoiFill::OpenClose3x3)
        }
        "isolated-close3x3" | "isolated-close" | "despeckle1-close" => {
            Ok(RoiFill::DespeckleClose3x3)
        }
        _ => {
            Err("--roi-fill must be none, close3x3, open3x3-close3x3, or isolated-close3x3".into())
        }
    }
}

pub(super) fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find_map(|pair| (pair[0] == name).then(|| pair[1].clone()))
}
