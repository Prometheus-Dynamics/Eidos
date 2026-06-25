use std::{
    fs,
    path::{Path, PathBuf},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let a = arg_value(&args, "--a")
        .map(PathBuf::from)
        .ok_or("--a is required")?;
    let b = arg_value(&args, "--b")
        .map(PathBuf::from)
        .ok_or("--b is required")?;
    let width = arg_value(&args, "--width")
        .ok_or("--width is required")?
        .parse::<usize>()?;
    let height = arg_value(&args, "--height")
        .ok_or("--height is required")?
        .parse::<usize>()?;
    let border_radius = arg_value(&args, "--border-radius")
        .map(|value| value.parse::<usize>())
        .transpose()?
        .unwrap_or(0);
    let out = arg_value(&args, "--out").map(PathBuf::from);

    let a_bytes = fs::read(&a)?;
    let b_bytes = fs::read(&b)?;
    let frame_bytes = width
        .checked_mul(height)
        .ok_or("frame dimensions overflow")?;
    if frame_bytes == 0 {
        return Err("frame dimensions must be non-zero".into());
    }
    if a_bytes.len() != b_bytes.len() {
        return Err(format!(
            "mask dumps differ in byte length: {} vs {}",
            a_bytes.len(),
            b_bytes.len()
        )
        .into());
    }
    if a_bytes.len() % frame_bytes != 0 {
        return Err(format!(
            "mask dump length {} is not divisible by frame size {}",
            a_bytes.len(),
            frame_bytes
        )
        .into());
    }

    let frames = a_bytes.len() / frame_bytes;
    let mut totals = MaskCompareTotals::default();
    let mut worst_agreement = (usize::MAX, 1.0f64);
    for frame in 0..frames {
        let start = frame * frame_bytes;
        let end = start + frame_bytes;
        let metrics = compare_frame(
            &a_bytes[start..end],
            &b_bytes[start..end],
            width,
            height,
            border_radius,
        );
        totals.push(metrics);
        if metrics.pixel_agreement < worst_agreement.1 {
            worst_agreement = (frame, metrics.pixel_agreement);
        }
    }

    let markdown = render_report(
        MaskReportSummary {
            a: &a,
            b: &b,
            width,
            height,
            frames,
            border_radius,
        },
        totals,
        worst_agreement,
    );
    if let Some(path) = out {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, markdown)?;
    } else {
        print!("{markdown}");
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Default)]
struct MaskCompareFrame {
    a_foreground: usize,
    b_foreground: usize,
    agreement: usize,
    union: usize,
    intersection: usize,
    border_disagreements: usize,
    interior_disagreements: usize,
    pixel_agreement: f64,
}

#[derive(Clone, Copy, Debug, Default)]
struct MaskCompareTotals {
    frames: usize,
    pixels: usize,
    a_foreground: usize,
    b_foreground: usize,
    agreement: usize,
    union: usize,
    intersection: usize,
    border_disagreements: usize,
    interior_disagreements: usize,
}

#[derive(Clone, Copy, Debug)]
struct MaskReportSummary<'a> {
    a: &'a Path,
    b: &'a Path,
    width: usize,
    height: usize,
    frames: usize,
    border_radius: usize,
}

impl MaskCompareTotals {
    fn push(&mut self, frame: MaskCompareFrame) {
        self.frames = self.frames.saturating_add(1);
        self.pixels = self.pixels.saturating_add(
            frame.agreement + frame.border_disagreements + frame.interior_disagreements,
        );
        self.a_foreground = self.a_foreground.saturating_add(frame.a_foreground);
        self.b_foreground = self.b_foreground.saturating_add(frame.b_foreground);
        self.agreement = self.agreement.saturating_add(frame.agreement);
        self.union = self.union.saturating_add(frame.union);
        self.intersection = self.intersection.saturating_add(frame.intersection);
        self.border_disagreements = self
            .border_disagreements
            .saturating_add(frame.border_disagreements);
        self.interior_disagreements = self
            .interior_disagreements
            .saturating_add(frame.interior_disagreements);
    }
}

fn compare_frame(
    a: &[u8],
    b: &[u8],
    width: usize,
    height: usize,
    border_radius: usize,
) -> MaskCompareFrame {
    let mut frame = MaskCompareFrame::default();
    for y in 0..height {
        for x in 0..width {
            let index = y * width + x;
            let a_fg = a[index] != 0;
            let b_fg = b[index] != 0;
            frame.a_foreground += usize::from(a_fg);
            frame.b_foreground += usize::from(b_fg);
            frame.intersection += usize::from(a_fg && b_fg);
            frame.union += usize::from(a_fg || b_fg);
            if a_fg == b_fg {
                frame.agreement += 1;
            } else if x < border_radius
                || y < border_radius
                || x + border_radius >= width
                || y + border_radius >= height
            {
                frame.border_disagreements += 1;
            } else {
                frame.interior_disagreements += 1;
            }
        }
    }
    frame.pixel_agreement = frame.agreement as f64 / a.len().max(1) as f64;
    frame
}

fn render_report(
    summary: MaskReportSummary<'_>,
    totals: MaskCompareTotals,
    worst_agreement: (usize, f64),
) -> String {
    let pixels = totals.pixels.max(1) as f64;
    let iou = if totals.union == 0 {
        1.0
    } else {
        totals.intersection as f64 / totals.union as f64
    };
    let mut out = String::new();
    out.push_str("# Mask Dump Comparison\n\n");
    out.push_str(&format!("- a: `{}`\n", summary.a.display()));
    out.push_str(&format!("- b: `{}`\n", summary.b.display()));
    out.push_str(&format!("- size: {}x{}\n", summary.width, summary.height));
    out.push_str(&format!("- frames: {}\n", summary.frames));
    out.push_str(&format!("- border_radius: {}\n", summary.border_radius));
    if worst_agreement.0 != usize::MAX {
        out.push_str(&format!(
            "- worst_frame: {} ({:.2}% agreement)\n",
            worst_agreement.0,
            worst_agreement.1 * 100.0
        ));
    }
    out.push_str("\n| Metric | Value |\n");
    out.push_str("| --- | ---: |\n");
    out.push_str(&format!(
        "| a_foreground_avg | {:.2} |\n",
        totals.a_foreground as f64 / summary.frames.max(1) as f64
    ));
    out.push_str(&format!(
        "| b_foreground_avg | {:.2} |\n",
        totals.b_foreground as f64 / summary.frames.max(1) as f64
    ));
    out.push_str(&format!(
        "| pixel_agreement | {:.4}% |\n",
        totals.agreement as f64 * 100.0 / pixels
    ));
    out.push_str(&format!("| foreground_iou | {:.4}% |\n", iou * 100.0));
    out.push_str(&format!(
        "| border_disagreements | {} |\n",
        totals.border_disagreements
    ));
    out.push_str(&format!(
        "| interior_disagreements | {} |\n",
        totals.interior_disagreements
    ));
    out
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find_map(|pair| (pair[0] == name).then(|| pair[1].clone()))
}
