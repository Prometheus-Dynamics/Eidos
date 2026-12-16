//! Data-flow audit of the tag detector (local instrumentation): per frame,
//! the `eidos_core::dataflow` counters of every pass and sub-stage, the L0
//! lines the samplers touched, and image statistics of the level (flat
//! tiles, coverage of the eventual candidates). One JSON line per frame.
//!
//! dataflow_audit --raw RAW --width W --height H --mode full|tracked
//!     [--frames N] [--stats] --out OUT.jsonl
#![allow(clippy::print_stdout, clippy::print_stderr)]

use std::{
    fs,
    io::{BufWriter, Read, Write},
};

use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FrameLease, FramePool, MediaFormat,
    Resolution, dataflow as flow, packed_layouts,
};
use eidos_daedalus::aruco::{Dictionary, TrackedGroupConfig};
use eidos_detectors::aruco::{
    ArucoMaskPrep, ArucoMaskPrepConfig, CompactRunImage, TrackedTagArgs, TrackedTagDetector,
    TrackedTagOutput,
};
use eidos_frame::{LumaPolicy, luma_source};

type BoxResult<T> = Result<T, Box<dyn std::error::Error>>;

fn plane_bytes(frame: &FrameLease) -> BoxResult<(Vec<u8>, usize, usize, *const u8, usize)> {
    let source = luma_source(frame, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let plane = source.first_plane()?;
    let (w, h, stride) = (rows.width(), rows.len(), plane.stride());
    let data = plane.data();
    let mut out = vec![0u8; w * h];
    for y in 0..h {
        out[y * w..(y + 1) * w].copy_from_slice(&data[y * stride..y * stride + w]);
    }
    Ok((out, w, h, data.as_ptr(), data.len()))
}

/// Sliding min and max of radius `r` along rows then columns (clamped).
fn range_map(p: &[u8], w: usize, h: usize, r: usize) -> Vec<u8> {
    let mut mn = vec![0u8; w * h];
    let mut mx = vec![0u8; w * h];
    for y in 0..h {
        let row = &p[y * w..(y + 1) * w];
        for x in 0..w {
            let (a, b) = (x.saturating_sub(r), (x + r).min(w - 1));
            let s = &row[a..=b];
            mn[y * w + x] = *s.iter().min().unwrap();
            mx[y * w + x] = *s.iter().max().unwrap();
        }
    }
    let mut out = vec![0u8; w * h];
    for x in 0..w {
        for y in 0..h {
            let (a, b) = (y.saturating_sub(r), (y + r).min(h - 1));
            let (mut lo, mut hi) = (255u8, 0u8);
            for yy in a..=b {
                lo = lo.min(mn[yy * w + x]);
                hi = hi.max(mx[yy * w + x]);
            }
            out[y * w + x] = hi - lo;
        }
    }
    out
}

/// Per tile of `t` px (with a `halo` px border), the range of `p` over it.
fn tile_ranges(p: &[u8], w: usize, h: usize, t: usize, halo: usize) -> (Vec<u8>, usize, usize) {
    let (tw, th) = (w.div_ceil(t), h.div_ceil(t));
    let mut out = vec![0u8; tw * th];
    for ty in 0..th {
        for tx in 0..tw {
            let x0 = (tx * t).saturating_sub(halo);
            let x1 = ((tx + 1) * t + halo).min(w);
            let y0 = (ty * t).saturating_sub(halo);
            let y1 = ((ty + 1) * t + halo).min(h);
            let (mut lo, mut hi) = (255u8, 0u8);
            for y in y0..y1 {
                for &v in &p[y * w + x0..y * w + x1] {
                    lo = lo.min(v);
                    hi = hi.max(v);
                }
            }
            out[ty * tw + tx] = hi - lo;
        }
    }
    (out, tw, th)
}

fn box2(p: &[u8], w: usize, h: usize) -> (Vec<u8>, usize, usize) {
    let (w2, h2) = (w / 2, h / 2);
    let mut out = vec![0u8; w2 * h2];
    for y in 0..h2 {
        for x in 0..w2 {
            let s = u16::from(p[2 * y * w + 2 * x])
                + u16::from(p[2 * y * w + 2 * x + 1])
                + u16::from(p[(2 * y + 1) * w + 2 * x])
                + u16::from(p[(2 * y + 1) * w + 2 * x + 1]);
            out[y * w2 + x] = ((s + 2) / 4) as u8;
        }
    }
    (out, w2, h2)
}

struct Cover {
    bits: Vec<bool>,
    w: usize,
    h: usize,
}

impl Cover {
    fn new(w: usize, h: usize) -> Self {
        Self {
            bits: vec![false; w * h],
            w,
            h,
        }
    }
    fn add(&mut self, x0: i64, y0: i64, x1: i64, y1: i64) {
        let (x0, y0) = (x0.max(0) as usize, y0.max(0) as usize);
        let (x1, y1) = (
            (x1.max(-1) + 1).min(self.w as i64) as usize,
            (y1.max(-1) + 1).min(self.h as i64) as usize,
        );
        for y in y0..y1.max(y0) {
            for b in &mut self.bits[y * self.w + x0..y * self.w + x1.max(x0)] {
                *b = true;
            }
        }
    }
    fn fraction(&self) -> f64 {
        self.bits.iter().filter(|b| **b).count() as f64 / self.bits.len() as f64
    }
}

fn main() -> BoxResult<()> {
    let mut a = std::env::args().skip(1);
    let (mut raw, mut width, mut height, mut mode, mut frames, mut stats, mut out) = (
        String::new(),
        0usize,
        0usize,
        String::from("full"),
        0usize,
        false,
        String::new(),
    );
    while let Some(k) = a.next() {
        match k.as_str() {
            "--raw" => raw = a.next().ok_or("raw")?,
            "--width" => width = a.next().ok_or("w")?.parse()?,
            "--height" => height = a.next().ok_or("h")?.parse()?,
            "--mode" => mode = a.next().ok_or("mode")?,
            "--frames" => frames = a.next().ok_or("frames")?.parse()?,
            "--stats" => stats = true,
            "--out" => out = a.next().ok_or("out")?,
            other => return Err(format!("unknown {other}").into()),
        }
    }
    let frame_bytes = width * height;
    let resolution = Resolution::new(width as u32, height as u32).ok_or("res")?;
    let format = MediaFormat::new(
        FourCc::GREY,
        resolution,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let layouts = packed_layouts(FourCc::GREY, width as u32, height as u32, None, None)?;
    let pool: FramePool<()> = FramePool::host(2, BufferSize::new(frame_bytes.max(1), 0))?;
    let mut detector: TrackedTagDetector = TrackedGroupConfig {
        dictionary: Dictionary::AprilTag36h11,
        ..TrackedGroupConfig::default()
    }
    .detector();
    let mut result = TrackedTagOutput::default();
    let mut prep = ArucoMaskPrep::new(ArucoMaskPrepConfig::default());
    let mut runs = CompactRunImage::default();
    let mut file = fs::File::open(&raw)?;
    let mut count = file.metadata()?.len() as usize / frame_bytes;
    if frames > 0 {
        count = count.min(frames);
    }
    let mut pixels = vec![0u8; frame_bytes];
    let mut o = BufWriter::new(fs::File::create(&out)?);
    for index in 0..count {
        file.read_exact(&mut pixels)?;
        let mut frame =
            pool.acquire(FrameEntry::new(index as u64, index as u64, format, layouts))?;
        {
            let mut planes = frame.write().ok_or("frame not writable")?;
            let plane = planes.plane(0).ok_or("missing plane 0")?;
            plane.data[..frame_bytes].copy_from_slice(&pixels);
        }
        let level = eidos_frame::pyramid::box_downscale_luma(&frame, 1)?;
        {
            let source = luma_source(&frame, LumaPolicy::PreferNative)?;
            flow::register_plane(source.first_plane()?.data());
        }
        flow::reset();
        let args = TrackedTagArgs {
            frame: (&frame).into(),
            level: (&level).into(),
        };
        let report = if mode == "full" {
            detector.apply_still_into(args, &mut result)?
        } else {
            detector.apply_into(args, &mut result)?
        };
        let mut line = format!(
            "{{\"frame\":{index},\"full\":{},\"tracked_pass\":{},\"recovery\":{},\"rois\":{},\"level_pixels\":{},\"coarse_pixels\":{},\"fine_pixels\":{},\"fine_band\":{},\"tracks\":{},\"dets\":{},\"level_quads\":{}",
            report.plan.full_search.is_some(),
            report.tracked_pass,
            report.recovery_pass,
            report.rois,
            report.level_pixels,
            report.coarse_pixels,
            report.fine_pixels,
            report.fine_band.is_some(),
            report.tracks,
            result.validated.kept.items.len(),
            detector.level_quads().items.len(),
        );
        line.push_str(",\"c\":{");
        let mut first = true;
        for (p, pass) in flow::C.iter().enumerate() {
            for (s, sub) in pass.iter().enumerate() {
                let v: Vec<u64> = sub
                    .iter()
                    .map(|c| c.load(std::sync::atomic::Ordering::Relaxed))
                    .collect();
                if v.iter().any(|&x| x > 0) {
                    if !first {
                        line.push(',');
                    }
                    first = false;
                    line.push_str(&format!("\"{p}.{s}\":{v:?}"));
                }
            }
        }
        line.push('}');
        let (lines, any) = flow::lines_touched();
        line.push_str(&format!(",\"lines\":{lines:?},\"lines_any\":{any}"));
        if stats {
            let (l1, lw, lh, _, _) = plane_bytes(&level)?;
            prep.apply_runs_into((&level).into(), &mut runs)?;
            let mut fg = vec![false; lw * lh];
            let offsets = runs.row_offsets();
            for y in 0..lh {
                for r in &runs.runs()[offsets[y]..offsets[y + 1]] {
                    for x in r.start_x as usize..r.end_x as usize {
                        fg[y * lw + x] = true;
                    }
                }
            }
            let fg_n = fg.iter().filter(|b| **b).count();
            let range = range_map(&l1, lw, lh, 3);
            let mut flat = [0usize; 3];
            let mut viol = [0usize; 3];
            for (i, &r) in range.iter().enumerate() {
                for (k, t) in [6u8, 7, 8].iter().enumerate() {
                    if r <= *t {
                        flat[k] += 1;
                        viol[k] += usize::from(fg[i]);
                    }
                }
            }
            line.push_str(&format!(
                ",\"l1\":[{lw},{lh}],\"fg\":{fg_n},\"runs\":{},\"flat_px\":{flat:?},\"flat_viol\":{viol:?}",
                runs.runs().len()
            ));
            // Detections' boxes on the level (corner / 2) and the full pass's
            // kept components.
            let dets: Vec<(f32, f32, f32, f32)> = result
                .refined
                .items
                .iter()
                .map(|q| {
                    let xs = q.corners.map(|c| c.x / 2.0);
                    let ys = q.corners.map(|c| c.y / 2.0);
                    (
                        xs.iter().cloned().fold(f32::MAX, f32::min),
                        ys.iter().cloned().fold(f32::MAX, f32::min),
                        xs.iter().cloned().fold(f32::MIN, f32::max),
                        ys.iter().cloned().fold(f32::MIN, f32::max),
                    )
                })
                .collect();
            let nbox = flow::BOX_N[0]
                .load(std::sync::atomic::Ordering::Relaxed)
                .min(flow::MAX_BOXES);
            let boxes: Vec<(u32, u32, u32, u32)> = (0..nbox)
                .map(|i| {
                    let v = flow::BOXES[0][i].load(std::sync::atomic::Ordering::Relaxed);
                    (
                        (v & 0xffff) as u32,
                        (v >> 16 & 0xffff) as u32,
                        (v >> 32 & 0xffff) as u32,
                        (v >> 48) as u32,
                    )
                })
                .collect();
            let (l2, w2, h2) = box2(&l1, lw, lh);
            line.push_str(",\"tiles\":{");
            for (ti, t) in [16usize, 32, 64].iter().enumerate() {
                let (exact, tw, th) = tile_ranges(&l1, lw, lh, *t, 3);
                let (coarse, _, _) = tile_ranges(&l2, w2, h2, t / 2, 2);
                let n = tw * th;
                let mut tile_fg = vec![0usize; n];
                for y in 0..lh {
                    for x in 0..lw {
                        if fg[y * lw + x] {
                            tile_fg[(y / t) * tw + x / t] += 1;
                        }
                    }
                }
                let empty = tile_fg.iter().filter(|&&c| c == 0).count();
                let exact_flat = exact.iter().filter(|&&r| r <= 7).count();
                let exact_viol: usize = (0..n).filter(|&i| exact[i] <= 7).map(|i| tile_fg[i]).sum();
                let mut parts = Vec::new();
                for k in [4u8, 7, 10, 14] {
                    let flagged: Vec<bool> = coarse.iter().map(|&r| r <= k).collect();
                    let nf = flagged.iter().filter(|b| **b).count();
                    let lost_fg: usize = (0..n).filter(|&i| flagged[i]).map(|i| tile_fg[i]).sum();
                    let hit = |x0: f32, y0: f32, x1: f32, y1: f32| {
                        let (tx0, ty0) = ((x0.max(0.0) as usize) / t, (y0.max(0.0) as usize) / t);
                        let (tx1, ty1) = (
                            ((x1.max(0.0) as usize) / t).min(tw - 1),
                            ((y1.max(0.0) as usize) / t).min(th - 1),
                        );
                        (ty0..=ty1).any(|ty| (tx0..=tx1).any(|tx| flagged[ty * tw + tx]))
                    };
                    let det_hit = dets.iter().filter(|d| hit(d.0, d.1, d.2, d.3)).count();
                    let comp_hit = boxes
                        .iter()
                        .filter(|b| hit(b.0 as f32, b.1 as f32, b.2 as f32, b.3 as f32))
                        .count();
                    parts.push(format!("[{k},{nf},{lost_fg},{det_hit},{comp_hit}]"));
                }
                if ti > 0 {
                    line.push(',');
                }
                line.push_str(&format!(
                    "\"{t}\":{{\"n\":{n},\"empty\":{empty},\"exact_flat\":{exact_flat},\"exact_viol\":{exact_viol},\"l2\":[{}]}}",
                    parts.join(",")
                ));
            }
            line.push('}');
            // Coverage of the eventual work: kept components, candidate
            // quads, detections (level pixels, margins in level pixels).
            let mut comp_cov = Cover::new(lw, lh);
            for b in &boxes {
                comp_cov.add(
                    i64::from(b.0) - 3,
                    i64::from(b.1) - 3,
                    i64::from(b.2) + 3,
                    i64::from(b.3) + 3,
                );
            }
            let mut quad_cov = Cover::new(lw, lh);
            for q in &detector.level_quads().items {
                let xs = q.corners.map(|c| i64::from(c.x));
                let ys = q.corners.map(|c| i64::from(c.y));
                quad_cov.add(
                    *xs.iter().min().unwrap() - 4,
                    *ys.iter().min().unwrap() - 4,
                    *xs.iter().max().unwrap() + 4,
                    *ys.iter().max().unwrap() + 4,
                );
            }
            let mut det_cov = Cover::new(lw, lh);
            for d in &dets {
                let m = ((d.2 - d.0).max(d.3 - d.1) / 8.0).max(4.0);
                det_cov.add(
                    (d.0 - m) as i64,
                    (d.1 - m) as i64,
                    (d.2 + m) as i64,
                    (d.3 + m) as i64,
                );
            }
            line.push_str(&format!(
                ",\"kept_boxes\":{nbox},\"cov_comp\":{:.5},\"cov_quad\":{:.5},\"cov_det\":{:.5}",
                comp_cov.fraction(),
                quad_cov.fraction(),
                det_cov.fraction()
            ));
        }
        line.push('}');
        writeln!(o, "{line}")?;
    }
    o.flush()?;
    println!("frames {count} done");
    Ok(())
}
