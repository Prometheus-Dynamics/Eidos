//! Evaluates Eidos AprilTag 36h11 full-frame detectors (`L0` full-res and `L1`
//! 2x decimated + full-res L0 corner refinement) directly on exported NAPA
//! official benchmark corpus packs (`ECOR` format) using NAPA's exact scoring
//! semantics (ID match, wrong IDs, duplicates, and worst-corner Euclidean error
//! across best cyclic/reflected corner alignment).
//!
//! Zero `unsafe` code; cross-compiles cleanly to static `aarch64-unknown-linux-musl`
//! (`--features neon`) for direct execution on Raze hardware.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::Path;
use std::time::Instant;

use eidos_aruco::{
    ArucoDetections, ArucoDictionaryKind, ArucoMaskPrep, ArucoMaskPrepConfig, ArucoQuads,
    CandidateQuadFinder, CandidateQuadFinderConfig, CompactRunImage, CornerRefineCornersArgs,
    CornerRefiner, CornerRefinerConfig, DecodeSubpixelQuadsArgs, MarkerValidateSubpixelArgs,
    MarkerValidationConfig, MarkerValidator, QuadDecodePolicy, QuadDetectionDecoder,
    RefinedCorners, SUBPIXEL_QUAD_EDGE_OFFSET, ValidatedDetections, dictionary,
    rescale_quads_subpixel,
};
use eidos_core::{
    BandExecutor, ColorRange, ColorSpace, EidosError, FourCc, FrameLease, FrameLeaseCompat as _,
    FrameRef, InlineExecutor, MediaFormat, Resolution, frame_from_visible_bytes,
};
use eidos_frame::pyramid::{box_downscale_luma_into_ref, box_downscale_luma_ref};

struct GtTag {
    id: i32,
    corners: [[f64; 2]; 4],
}

struct EcorFrame {
    scenario: String,
    lease: FrameLease,
    gt: Vec<GtTag>,
}

fn read_u8(data: &[u8], off: &mut usize) -> Result<u8, String> {
    let v = *data.get(*off).ok_or("unexpected EOF (u8)")?;
    *off += 1;
    Ok(v)
}

fn read_u16(data: &[u8], off: &mut usize) -> Result<u16, String> {
    let s = data.get(*off..*off + 2).ok_or("unexpected EOF (u16)")?;
    *off += 2;
    Ok(u16::from_le_bytes([s[0], s[1]]))
}

fn read_u32(data: &[u8], off: &mut usize) -> Result<u32, String> {
    let s = data.get(*off..*off + 4).ok_or("unexpected EOF (u32)")?;
    *off += 4;
    Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn read_i32(data: &[u8], off: &mut usize) -> Result<i32, String> {
    let s = data.get(*off..*off + 4).ok_or("unexpected EOF (i32)")?;
    *off += 4;
    Ok(i32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn read_f64(data: &[u8], off: &mut usize) -> Result<f64, String> {
    let s = data.get(*off..*off + 8).ok_or("unexpected EOF (f64)")?;
    *off += 8;
    Ok(f64::from_le_bytes([
        s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7],
    ]))
}

fn load_ecor(path: &Path) -> Result<Vec<EcorFrame>, String> {
    let data = fs::read(path).map_err(|e| format!("failed to read {}: {e}", path.display()))?;
    if data.len() < 8 || &data[0..4] != b"ECOR" {
        return Err("invalid ECOR magic".to_owned());
    }
    let mut off = 4usize;
    let num_frames = read_u32(&data, &mut off)? as usize;
    let mut frames = Vec::with_capacity(num_frames);
    for idx in 0..num_frames {
        let _suite_kind = read_u8(&data, &mut off)?;
        let slen = read_u16(&data, &mut off)? as usize;
        let sb = data
            .get(off..off + slen)
            .ok_or("unexpected EOF (scenario)")?;
        off += slen;
        let scenario = String::from_utf8_lossy(sb).into_owned();
        let width = read_u32(&data, &mut off)?;
        let height = read_u32(&data, &mut off)?;
        let num_gt = read_u16(&data, &mut off)? as usize;
        let mut gt = Vec::with_capacity(num_gt);
        for _ in 0..num_gt {
            let id = read_i32(&data, &mut off)?;
            let mut corners = [[0.0f64; 2]; 4];
            for c in &mut corners {
                c[0] = read_f64(&data, &mut off)?;
                c[1] = read_f64(&data, &mut off)?;
            }
            gt.push(GtTag { id, corners });
        }
        let npix = (width as usize) * (height as usize);
        let pix = data.get(off..off + npix).ok_or("unexpected EOF (pixels)")?;
        off += npix;
        let format = MediaFormat::new(
            FourCc::GREY,
            Resolution::new(width, height).ok_or("zero resolution")?,
            ColorSpace::Unknown,
            ColorRange::Full,
        );
        let lease = frame_from_visible_bytes(format, (idx as u64 + 1) * 1_000_000, pix)
            .map_err(|e| format!("frame_from_visible_bytes: {e}"))?;
        frames.push(EcorFrame {
            scenario,
            lease,
            gt,
        });
    }
    Ok(frames)
}

struct FullFrameDetector {
    mask: ArucoMaskPrep,
    quads: CandidateQuadFinder,
    decoder: QuadDetectionDecoder,
    validator: MarkerValidator,
    refiner: CornerRefiner,
    runs: CompactRunImage,
    quad_out: ArucoQuads,
    subpixel_quads: RefinedCorners,
    decoded: ArucoDetections,
    decoded_subpixel: RefinedCorners,
    validated: ValidatedDetections,
    kept_subpixel: RefinedCorners,
    refined: RefinedCorners,
    level_buf: Option<FrameLease>,
    pyramid_level: u8,
}

impl FullFrameDetector {
    fn new(pyramid_level: u8) -> Self {
        let dict = dictionary(ArucoDictionaryKind::AprilTag36h11);
        let decode_policy = QuadDecodePolicy {
            validation: None,
            ..QuadDecodePolicy::ADAPTIVE
        };
        Self {
            mask: ArucoMaskPrep::new(ArucoMaskPrepConfig::default()),
            quads: CandidateQuadFinder::new(CandidateQuadFinderConfig::default()),
            decoder: QuadDetectionDecoder::new_with_policy(
                dict,
                dict.max_correction_bits,
                decode_policy,
            ),
            validator: MarkerValidator::new(dict, MarkerValidationConfig::DEFAULT),
            refiner: CornerRefiner::new(CornerRefinerConfig::default())
                .with_marker_cells(dict.marker_size + 2),
            runs: CompactRunImage::default(),
            quad_out: ArucoQuads::default(),
            subpixel_quads: RefinedCorners::default(),
            decoded: ArucoDetections::default(),
            decoded_subpixel: RefinedCorners::default(),
            validated: ValidatedDetections::default(),
            kept_subpixel: RefinedCorners::default(),
            refined: RefinedCorners::default(),
            level_buf: None,
            pyramid_level,
        }
    }

    fn run(&mut self, frame: FrameRef<'_>, exec: &impl BandExecutor) -> Result<(), EidosError> {
        let res = frame.format().resolution;
        let (fw, fh) = (res.width.get(), res.height.get());
        let shift = self.pyramid_level;
        if shift >= 1 && fw >= (1 << shift) && fh >= (1 << shift) {
            let (lw, lh) = if (shift == 1 || shift == 2)
                && self.mask.radius() == 3
                && self
                    .mask
                    .apply_box_downscaled_runs_with_executor(
                        frame,
                        u32::from(shift),
                        &mut self.runs,
                        exec,
                    )
                    .is_ok()
            {
                (self.runs.width(), self.runs.height())
            } else {
                let need_alloc = self.level_buf.as_ref().is_none_or(|b| {
                    let r = b.format().resolution;
                    r.width.get() != (fw >> shift) || r.height.get() != (fh >> shift)
                });
                if need_alloc {
                    self.level_buf = Some(box_downscale_luma_ref(frame, usize::from(shift))?);
                } else if let Some(buf) = self.level_buf.as_mut() {
                    box_downscale_luma_into_ref(frame, buf)?;
                }
                let level = self.level_buf.as_ref().expect("level_buf");
                self.mask
                    .apply_runs_with_executor(level.frame_ref(), &mut self.runs, exec)?;
                let r = level.format().resolution;
                (r.width.get(), r.height.get())
            };
            self.quads
                .apply_runs_into_with_executor(&self.runs, &mut self.quad_out, exec)?;
            rescale_quads_subpixel(
                &self.quad_out,
                (lw as usize, lh as usize),
                (fw as usize, fh as usize),
                SUBPIXEL_QUAD_EDGE_OFFSET,
                &mut self.subpixel_quads,
            );
        } else {
            self.mask
                .apply_runs_with_executor(frame, &mut self.runs, exec)?;
            self.quads
                .apply_runs_into_with_executor(&self.runs, &mut self.quad_out, exec)?;
            rescale_quads_subpixel(
                &self.quad_out,
                (fw as usize, fh as usize),
                (fw as usize, fh as usize),
                SUBPIXEL_QUAD_EDGE_OFFSET,
                &mut self.subpixel_quads,
            );
        }
        self.decoder.apply_subpixel_into_with_executor(
            DecodeSubpixelQuadsArgs {
                frame,
                quads: &self.subpixel_quads,
            },
            &mut self.decoded,
            &mut self.decoded_subpixel,
            exec,
        )?;
        self.validator.apply_subpixel_into_with_executor(
            MarkerValidateSubpixelArgs {
                frame,
                detections: &self.decoded,
                corners: &self.decoded_subpixel,
            },
            &mut self.validated,
            &mut self.kept_subpixel,
            exec,
        )?;
        self.refiner.apply_corners_into_with_executor(
            CornerRefineCornersArgs {
                frame,
                corners: &self.kept_subpixel,
            },
            &mut self.refined,
            exec,
        )?;
        Ok(())
    }
}

fn best_corner_error(det: &[[f64; 2]; 4], gt: &[[f64; 2]; 4]) -> f64 {
    let mut best_inf = f64::INFINITY;
    let mut best_euc = f64::INFINITY;
    for rev in 0..2 {
        for shift in 0..4 {
            let mut max_inf = 0.0f64;
            let mut max_euc = 0.0f64;
            for k in 0..4 {
                let idx = if rev == 1 {
                    (3 - k + shift) & 3
                } else {
                    (k + shift) & 3
                };
                let dx = det[idx][0] - gt[k][0];
                let dy = det[idx][1] - gt[k][1];
                max_inf = max_inf.max(dx.abs().max(dy.abs()));
                max_euc = max_euc.max((dx * dx + dy * dy).sqrt());
            }
            if max_inf < best_inf {
                best_inf = max_inf;
                best_euc = max_euc;
            }
        }
    }
    best_euc
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = (p / 100.0) * (sorted.len() - 1) as f64;
    let lo = idx.floor() as usize;
    let hi = idx.ceil() as usize;
    if lo == hi {
        sorted[lo]
    } else {
        let frac = idx - lo as f64;
        sorted[lo] * (1.0 - frac) + sorted[hi] * frac
    }
}

#[derive(Default)]
struct ScenarioStats {
    frames: usize,
    total_tags: usize,
    found_tags: usize,
    wrong_ids: usize,
    sum_ms: f64,
}

fn gt_center(gt: &[[f64; 2]; 4]) -> [f64; 2] {
    [
        0.25 * (gt[0][0] + gt[1][0] + gt[2][0] + gt[3][0]),
        0.25 * (gt[0][1] + gt[1][1] + gt[2][1] + gt[3][1]),
    ]
}

fn gt_min_max_side(gt: &[[f64; 2]; 4]) -> (f64, f64) {
    let mut mn = f64::INFINITY;
    let mut mx = 0.0f64;
    for i in 0..4 {
        let j = (i + 1) & 3;
        let len = ((gt[j][0] - gt[i][0]).powi(2) + (gt[j][1] - gt[i][1]).powi(2)).sqrt();
        mn = mn.min(len);
        mx = mx.max(len);
    }
    (mn, mx)
}

fn quad_center(q: &eidos_aruco::RefinedQuad) -> [f64; 2] {
    [
        0.25 * f64::from(q.corners[0].x + q.corners[1].x + q.corners[2].x + q.corners[3].x),
        0.25 * f64::from(q.corners[0].y + q.corners[1].y + q.corners[2].y + q.corners[3].y),
    ]
}

fn eval_eidos(frames: &[EcorFrame], pyramid_level: u8, reps: usize, label: &str, diagnose: bool) {
    let mut det = FullFrameDetector::new(pyramid_level);
    let exec = InlineExecutor;
    let mut lats = Vec::with_capacity(frames.len() * reps);
    let mut errs = Vec::with_capacity(frames.len() * 4);
    let mut sc_order: Vec<String> = Vec::new();
    let mut sc_stats: BTreeMap<String, ScenarioStats> = BTreeMap::new();
    let mut sc_errs: BTreeMap<String, Vec<(f64, bool)>> = BTreeMap::new();

    let mut total_tags = 0usize;
    let mut found_tags = 0usize;
    let mut wrong_ids = 0usize;
    let mut duplicates = 0usize;
    let mut sum_ms = 0.0f64;
    let mut miss_no_quad = 0usize;
    let mut miss_no_decode = 0usize;
    let mut miss_rejected_validate = 0usize;

    for (fi, fr) in frames.iter().enumerate() {
        let fref = fr.lease.frame_ref();
        det.run(fref, &exec).expect("warmup");
        let mut f_sum = 0.0f64;
        for _ in 0..reps {
            let t0 = Instant::now();
            det.run(fref, &exec).expect("detect");
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            lats.push(ms);
            f_sum += ms;
            sum_ms += ms;
        }

        if !sc_stats.contains_key(&fr.scenario) {
            sc_order.push(fr.scenario.clone());
        }
        let st = sc_stats.entry(fr.scenario.clone()).or_default();
        st.frames += 1;
        st.total_tags += fr.gt.len();
        st.sum_ms += f_sum / reps as f64;
        total_tags += fr.gt.len();

        let mut matched = vec![false; fr.gt.len()];
        for (item, quad) in det
            .validated
            .kept
            .items
            .iter()
            .zip(det.refined.items.iter())
        {
            let tid = item.id as i32;
            let mut m_idx = None;
            let mut already = false;
            for (gi, gt) in fr.gt.iter().enumerate() {
                if gt.id == tid {
                    if !matched[gi] {
                        m_idx = Some(gi);
                        break;
                    }
                    already = true;
                }
            }
            if let Some(gi) = m_idx {
                matched[gi] = true;
                found_tags += 1;
                st.found_tags += 1;
                let c4 = [
                    [f64::from(quad.corners[0].x), f64::from(quad.corners[0].y)],
                    [f64::from(quad.corners[1].x), f64::from(quad.corners[1].y)],
                    [f64::from(quad.corners[2].x), f64::from(quad.corners[2].y)],
                    [f64::from(quad.corners[3].x), f64::from(quad.corners[3].y)],
                ];
                let e = best_corner_error(&c4, &fr.gt[gi].corners);
                errs.push(e);
                if diagnose {
                    sc_errs
                        .entry(fr.scenario.clone())
                        .or_default()
                        .push((e, quad.refined));
                }
            } else if already {
                duplicates += 1;
            } else {
                wrong_ids += 1;
                st.wrong_ids += 1;
            }
        }

        if diagnose {
            for (gi, gt) in fr.gt.iter().enumerate() {
                if matched[gi] {
                    continue;
                }
                let gc = gt_center(&gt.corners);
                let (mn_side, mx_side) = gt_min_max_side(&gt.corners);
                let has_quad = det.subpixel_quads.items.iter().any(|q| {
                    let qc = quad_center(q);
                    ((qc[0] - gc[0]).powi(2) + (qc[1] - gc[1]).powi(2)).sqrt() < mx_side * 0.6
                });
                let decoded_match = det.decoded.items.iter().find(|d| d.id as i32 == gt.id);
                let rejected_match = det
                    .validated
                    .rejected
                    .iter()
                    .find(|r| r.detection.id as i32 == gt.id);
                let stage = if let Some(rej) = rejected_match {
                    miss_rejected_validate += 1;
                    format!(
                        "VALIDATE_REJECT({:?},ham={})",
                        rej.reason, rej.detection.hamming_distance
                    )
                } else if decoded_match.is_some() {
                    miss_rejected_validate += 1;
                    "VALIDATE_DROPPED_DUP_OR_NESTED".to_owned()
                } else if has_quad {
                    miss_no_decode += 1;
                    "DECODE_MISS".to_owned()
                } else {
                    miss_no_quad += 1;
                    "NO_QUAD".to_owned()
                };
                println!(
                    "  MISS [{stage}] f={fi} sc={} id={} side={mn_side:.1}..{mx_side:.1}px n_quads={} n_dec={}",
                    fr.scenario,
                    gt.id,
                    det.subpixel_quads.items.len(),
                    det.decoded.items.len()
                );
            }
        }
    }

    lats.sort_unstable_by(f64::total_cmp);
    errs.sort_unstable_by(f64::total_cmp);

    let avg_ms = sum_ms / lats.len().max(1) as f64;
    let p50 = percentile(&lats, 50.0);
    let p95 = percentile(&lats, 95.0);
    let p99 = percentile(&lats, 99.0);
    let max_ms = lats.last().copied().unwrap_or(0.0);
    let e_med = percentile(&errs, 50.0);
    let e_p95 = percentile(&errs, 95.0);
    let e_max = errs.last().copied().unwrap_or(0.0);
    let recall = if total_tags > 0 {
        100.0 * found_tags as f64 / total_tags as f64
    } else {
        100.0
    };

    println!(
        "SUMMARY | {label} | frames={} | AVG={avg_ms:.3} | P50={p50:.3} | P95={p95:.3} | P99={p99:.3} | MAX={max_ms:.3} ms | found={found_tags}/{total_tags} ({recall:.2}%) | wrong={wrong_ids} | dup={duplicates} | corner med/p95/max={e_med:.3}/{e_p95:.3}/{e_max:.3} px",
        frames.len()
    );
    if diagnose {
        println!(
            "  MISS_BREAKDOWN | NO_QUAD={miss_no_quad} | DECODE_MISS={miss_no_decode} | VALIDATE_REJECT={miss_rejected_validate}"
        );
        for sc in &sc_order {
            if let Some(list) = sc_errs.get_mut(sc)
                && !list.is_empty()
            {
                let mut vals: Vec<f64> = list.iter().map(|(e, _)| *e).collect();
                vals.sort_unstable_by(f64::total_cmp);
                let unref = list.iter().filter(|(_, r)| !*r).count();
                let p50e = percentile(&vals, 50.0);
                let p95e = percentile(&vals, 95.0);
                let maxe = vals.last().copied().unwrap_or(0.0);
                if p95e > 0.08 || unref > 0 {
                    println!(
                        "  CORNER_ERR | {sc:<20} | n={:3} | unrefined={:2} | med/p95/max={p50e:.3}/{p95e:.3}/{maxe:.3} px",
                        list.len(),
                        unref
                    );
                }
            }
        }
    }
    for sc in &sc_order {
        let s = &sc_stats[sc];
        println!(
            "  SCENARIO | {sc:<20} | f={:3} | avg={:.3} ms | found={:4}/{:<4} | wrong={}",
            s.frames,
            s.sum_ms / s.frames.max(1) as f64,
            s.found_tags,
            s.total_tags,
            s.wrong_ids
        );
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: {} <corpus.ecor> [reps=3] [--diagnose]", args[0]);
        std::process::exit(2);
    }
    let diagnose = args.iter().any(|a| a == "--diagnose");
    let reps = args
        .get(2)
        .filter(|s| !s.starts_with("--"))
        .and_then(|s| s.parse().ok())
        .unwrap_or(3);
    let frames = load_ecor(Path::new(&args[1]))?;
    eval_eidos(
        &frames,
        1,
        reps,
        "Eidos Full-Frame (L1 -> L0 refine, 1T)",
        diagnose,
    );
    eval_eidos(
        &frames,
        0,
        reps,
        "Eidos Full-Frame (L0 full-res, 1T)",
        diagnose,
    );
    Ok(())
}
