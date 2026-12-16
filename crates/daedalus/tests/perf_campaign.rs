//! 5-round performance campaign benchmark harness (AVG / P50 / P90 / P99 / MAX
//! latency + warm-frame heap allocation count) for:
//! 1. `apriltag-live` (`640×400` tracked + untracked + `format_apriltag_json`)
//! 2. `stereo-depth-live` (`320×240` real `usb_stereo.jpg` SGBM + 4-stage
//!    post-filter + `200×150` `format_depth_json`)
//! 3. `ml-classify-live` (real `mobilenet_v1_0.5_160_quant.tflite` + JSON export)

mod common;

use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use common::alloc::{CountingAllocator, allocations_during, exclusive};
use daedalus_cpu::Ctx;
use eidos_aruco::ArucoDictionaryKind;
use eidos_daedalus::aruco::{
    AprilTagPoseConfig, AprilTagPoseState, apriltag_pose, format_apriltag_json,
};
use eidos_daedalus::frames::StyxFrame;
use eidos_daedalus::ml::{
    ClassifyConfig, ClassifyState, MlAccelerator, classify, format_detections_2d_json,
};
use eidos_daedalus::stereo_export::{
    DepthJsonConfig, SplitSbsConfig, SplitSbsState, StereoDepthConfig, StereoDepthState,
    depth_stereo, format_depth_json, split_sbs,
};
use eidos_daedalus::types::CameraCalibration;

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

struct Stats {
    avg: f64,
    p50: f64,
    p90: f64,
    p99: f64,
    max: f64,
}

fn summarize(samples: &mut [f64]) -> Stats {
    samples.sort_by(f64::total_cmp);
    let n = samples.len();
    let avg = samples.iter().sum::<f64>() / n as f64;
    let pct = |p: usize| -> f64 {
        let idx = ((n - 1) * p) / 100;
        samples[idx]
    };
    Stats {
        avg,
        p50: pct(50),
        p90: pct(90),
        p99: pct(99),
        max: samples[n - 1],
    }
}

#[test]
#[ignore = "5-round performance campaign benchmark (run with --release -- --ignored --nocapture)"]
#[allow(clippy::print_stdout)]
fn bench_perf_campaign_all() {
    let _exclusive = exclusive();
    let ctx = Ctx::new();

    // -----------------------------------------------------------------------
    // 1. apriltag-live (640x400, 3 AprilTag 36h11 tags, subtle motion)
    // -----------------------------------------------------------------------
    let frames: Vec<_> = (0..8usize)
        .map(|i| {
            let lease = Arc::new(common::marker_scene(
                ArucoDictionaryKind::AprilTag36h11,
                &[1, 2, 3],
                640,
                400,
                (i % 4) * 2,
                (i as u64 + 1) * 8_333_333,
            ));
            common::styx_frame(&lease)
        })
        .collect();
    let cam = CameraCalibration {
        fx: 600.0,
        fy: 600.0,
        cx: 320.0,
        cy: 200.0,
        width: 640,
        height: 400,
        ..CameraCalibration::default()
    };

    // 1a. Tracked apriltag-live (120 warm frames = 1 second at 120 Hz)
    {
        let mut state = AprilTagPoseState::default();
        let cfg = AprilTagPoseConfig::default();
        for i in 0..16usize {
            let f = &frames[i % frames.len()];
            let res = apriltag_pose(&ctx, f, Some(&cam), None, None, None, cfg, &mut state)
                .expect("warmup tracked");
            drop(res);
        }
        let mut det_ms = Vec::with_capacity(120);
        let mut json_ms = Vec::with_capacity(120);
        let mut total_ms = Vec::with_capacity(120);
        let mut total_tags = 0usize;
        for i in 0..120usize {
            let f = &frames[i % frames.len()];
            let t0 = Instant::now();
            let (_ann, dets, _ref, poses, _sols, _cam_pose) =
                apriltag_pose(&ctx, f, Some(&cam), None, None, None, cfg, &mut state)
                    .expect("tracked");
            let t1 = Instant::now();
            let js = format_apriltag_json(&dets, Some(&poses));
            let t2 = Instant::now();
            total_tags += dets.detections.items.len();
            det_ms.push((t1 - t0).as_secs_f64() * 1e3);
            json_ms.push((t2 - t1).as_secs_f64() * 1e3);
            total_ms.push((t2 - t0).as_secs_f64() * 1e3);
            std::hint::black_box(&js);
        }
        let (pose_allocs, ()) = allocations_during(|| {
            for i in 0..24usize {
                let f = &frames[i % frames.len()];
                let res = apriltag_pose(&ctx, f, Some(&cam), None, None, None, cfg, &mut state)
                    .expect("alloc tracked");
                drop(res);
            }
        });
        let (json_allocs, ()) = allocations_during(|| {
            for i in 0..24usize {
                let f = &frames[i % frames.len()];
                let (_ann, dets, _ref, poses, _sols, _cam_pose) =
                    apriltag_pose(&ctx, f, Some(&cam), None, None, None, cfg, &mut state)
                        .expect("alloc tracked+json");
                let js = format_apriltag_json(&dets, Some(&poses));
                std::hint::black_box(js);
            }
        });
        let s_det = summarize(&mut det_ms);
        let s_js = summarize(&mut json_ms);
        let s_tot = summarize(&mut total_ms);
        println!(
            "[apriltag-live tracked 640x400 (120f)] tags={total_tags}/360 | \
             pose AVG={:.3} P50={:.3} P90={:.3} P99={:.3} MAX={:.3} ms | \
             json AVG={:.4} P99={:.4} ms | \
             total AVG={:.3} P50={:.3} P90={:.3} P99={:.3} MAX={:.3} ms | \
             warm_allocs(24f): pose={pose_allocs} (+json={json_allocs})",
            s_det.avg,
            s_det.p50,
            s_det.p90,
            s_det.p99,
            s_det.max,
            s_js.avg,
            s_js.p99,
            s_tot.avg,
            s_tot.p50,
            s_tot.p90,
            s_tot.p99,
            s_tot.max,
        );
    }

    // 1b. Untracked full-frame apriltag_pose (60 warm frames, overlay off)
    {
        let mut state = AprilTagPoseState::default();
        let cfg = AprilTagPoseConfig {
            tracked: false,
            draw_overlay: false,
            ..AprilTagPoseConfig::default()
        };
        for i in 0..8usize {
            let f = &frames[i % frames.len()];
            let res = apriltag_pose(&ctx, f, Some(&cam), None, None, None, cfg, &mut state)
                .expect("warmup untracked");
            drop(res);
        }
        let mut det_ms = Vec::with_capacity(60);
        let mut total_tags = 0usize;
        for i in 0..60usize {
            let f = &frames[i % frames.len()];
            let t0 = Instant::now();
            let (_ann, dets, _ref, _poses, _sols, _cam_pose) =
                apriltag_pose(&ctx, f, Some(&cam), None, None, None, cfg, &mut state)
                    .expect("untracked");
            det_ms.push(t0.elapsed().as_secs_f64() * 1e3);
            total_tags += dets.detections.items.len();
        }
        let (pose_allocs, ()) = allocations_during(|| {
            for i in 0..10usize {
                let f = &frames[i % frames.len()];
                let res = apriltag_pose(&ctx, f, Some(&cam), None, None, None, cfg, &mut state)
                    .expect("alloc untracked");
                drop(res);
            }
        });
        let s = summarize(&mut det_ms);
        println!(
            "[apriltag-live untracked 640x400 (60f)] tags={total_tags}/180 | \
             AVG={:.3} P50={:.3} P90={:.3} P99={:.3} MAX={:.3} ms | warm_allocs(10f)={pose_allocs}",
            s.avg, s.p50, s.p90, s.p99, s.max,
        );
    }

    // -----------------------------------------------------------------------
    // 2. stereo-depth-live (320x240 real usb_stereo.jpg + 200x150 depth_json)
    // -----------------------------------------------------------------------
    let stereo_path = Path::new("/mnt/nvme-wd/agy/target/helios/diag/usb_stereo.jpg");
    if stereo_path.exists() {
        let jpg_bytes = std::fs::read(stereo_path).expect("read usb_stereo.jpg");
        let sbs_lease = Arc::new(eidos_io::decode_jpeg(&jpg_bytes).expect("decode usb_stereo.jpg"));
        let sbs_frame = common::styx_frame(&sbs_lease);
        let mut split_state = SplitSbsState::default();
        let mut stereo_state = StereoDepthState::default();
        let split_cfg = SplitSbsConfig::default();
        let stereo_cfg = StereoDepthConfig {
            focal_px: 320.0,
            ..StereoDepthConfig::default()
        };
        let dj_cfg = DepthJsonConfig {
            focal_px: 320.0,
            world_frame: false,
            ..DepthJsonConfig::default()
        };

        for _ in 0..5 {
            let (l, r) = split_sbs(&ctx, &sbs_frame, split_cfg, &mut split_state).expect("split");
            let (d, _p) = depth_stereo(&ctx, &l, &r, None, None, stereo_cfg, &mut stereo_state)
                .expect("stereo");
            let _js = format_depth_json(&d, None, None, dj_cfg);
        }

        let mut split_ms = Vec::with_capacity(50);
        let mut depth_ms = Vec::with_capacity(50);
        let mut json_ms = Vec::with_capacity(50);
        let mut total_ms = Vec::with_capacity(50);
        let mut valid_px = 0usize;
        let mut json_bytes = 0usize;

        for _ in 0..50 {
            let t0 = Instant::now();
            let (l, r) = split_sbs(&ctx, &sbs_frame, split_cfg, &mut split_state).expect("split");
            let t1 = Instant::now();
            let (d, _p) = depth_stereo(&ctx, &l, &r, None, None, stereo_cfg, &mut stereo_state)
                .expect("stereo");
            let t2 = Instant::now();
            let js = format_depth_json(&d, None, None, dj_cfg);
            let t3 = Instant::now();
            valid_px = d.depth_mm.iter().filter(|&&b| b > 0).count();
            json_bytes = js.len();
            split_ms.push((t1 - t0).as_secs_f64() * 1e3);
            depth_ms.push((t2 - t1).as_secs_f64() * 1e3);
            json_ms.push((t3 - t2).as_secs_f64() * 1e3);
            total_ms.push((t3 - t0).as_secs_f64() * 1e3);
            std::hint::black_box(&js);
        }
        let (stereo_allocs, ()) = allocations_during(|| {
            for _ in 0..10 {
                let (l, r) =
                    split_sbs(&ctx, &sbs_frame, split_cfg, &mut split_state).expect("split alloc");
                let (d, p) = depth_stereo(&ctx, &l, &r, None, None, stereo_cfg, &mut stereo_state)
                    .expect("stereo alloc");
                drop((d, p, l, r));
            }
        });
        let (json_allocs, ()) = allocations_during(|| {
            let (l, r) = split_sbs(&ctx, &sbs_frame, split_cfg, &mut split_state).expect("s");
            let (d, _p) =
                depth_stereo(&ctx, &l, &r, None, None, stereo_cfg, &mut stereo_state).expect("d");
            for _ in 0..10 {
                let js = format_depth_json(&d, None, None, dj_cfg);
                std::hint::black_box(js);
            }
        });
        let ss = summarize(&mut split_ms);
        let sd = summarize(&mut depth_ms);
        let sj = summarize(&mut json_ms);
        let st = summarize(&mut total_ms);
        println!(
            "[stereo-depth-live 320x240 (50f)] valid={valid_px}/76800 json_bytes={json_bytes} | \
             split AVG={:.3} | depth AVG={:.3} P50={:.3} P90={:.3} P99={:.3} MAX={:.3} ms | \
             json AVG={:.3} P99={:.3} ms | \
             total AVG={:.3} P50={:.3} P90={:.3} P99={:.3} MAX={:.3} ms | \
             warm_allocs(10f): stereo={stereo_allocs} json={json_allocs}",
            ss.avg,
            sd.avg,
            sd.p50,
            sd.p90,
            sd.p99,
            sd.max,
            sj.avg,
            sj.p99,
            st.avg,
            st.p50,
            st.p90,
            st.p99,
            st.max,
        );
    }

    // -----------------------------------------------------------------------
    // 3. ml-classify-live (real mobilenet_v1_0.5_160_quant.tflite)
    // -----------------------------------------------------------------------
    // The model directory and image can be moved (EIDOS_ML_MODELS_DIR,
    // EIDOS_PERF_IMAGE) so the same binary runs on a board. With
    // EIDOS_PERF_NPU_DEVICE set (a Lemnos npu/1 device name; "any" for the
    // first), a second row runs Google's Edge TPU build of the same model on
    // that device through lemnosd (EIDOS_LEMNOS_SOCKET, else the default).
    let models = std::env::var("EIDOS_ML_MODELS_DIR")
        .unwrap_or_else(|_| "/mnt/nvme-wd/agy/target/helios/ml-models".to_owned());
    let models = Path::new(&models);
    let img_path = std::env::var("EIDOS_PERF_IMAGE")
        .unwrap_or_else(|_| "/mnt/nvme-wd/agy/wt/eidos/Myra.jpg".to_owned());
    let img_path = Path::new(&img_path);
    let labels_path = models.join("imagenet_labels.txt");
    let model_path = models.join("mobilenet_v1_0.5_160_quant.tflite");
    if model_path.exists() && img_path.exists() {
        let img_bytes = std::fs::read(img_path).expect("read the perf image");
        let img_lease = Arc::new(eidos_io::decode_jpeg(&img_bytes).expect("decode the perf image"));
        let img_frame = common::styx_frame(&img_lease);
        let cfg = ClassifyConfig {
            model_path: model_path.to_string_lossy().into(),
            labels_path: labels_path.to_string_lossy().into(),
            top_k: 5,
            ..ClassifyConfig::default()
        };
        ml_classify_live(&ctx, &img_frame, "mobilenet_v1_0.5_160", cfg);
        if let Ok(device) = std::env::var("EIDOS_PERF_NPU_DEVICE") {
            let cfg = ClassifyConfig {
                model_path: models
                    .join("mobilenet_v1_0.5_160_quant_edgetpu.tflite")
                    .to_string_lossy()
                    .into(),
                labels_path: labels_path.to_string_lossy().into(),
                top_k: 5,
                accelerator: MlAccelerator::Npu,
                npu_device: if device == "any" {
                    String::new()
                } else {
                    device
                },
                lemnos_socket: std::env::var("EIDOS_LEMNOS_SOCKET")
                    .unwrap_or_else(|_| ClassifyConfig::default().lemnos_socket),
            };
            ml_classify_live(&ctx, &img_frame, "mobilenet_v1_0.5_160 edgetpu npu/1", cfg);
        }
    }
}

/// 3 warm-up frames (the Edge TPU's first run also loads its parameters), 30
/// timed frames, then the heap allocations over 5 more.
#[allow(clippy::print_stdout)]
fn ml_classify_live(ctx: &Ctx, frame: &StyxFrame, label: &str, cfg: ClassifyConfig) {
    let mut cls_state = ClassifyState::default();
    for _ in 0..3 {
        let out = classify(ctx, frame, cfg.clone(), &mut cls_state).expect("warmup ml");
        drop(out);
    }
    let mut cls_ms = Vec::with_capacity(30);
    let mut json_ms = Vec::with_capacity(30);
    let (mut pre_us, mut h2d_us, mut inv_us, mut d2h_us, mut post_us) =
        (0u64, 0u64, 0u64, 0u64, 0u64);
    let mut top1_id = 0u32;
    let mut top1_conf = 0.0f32;
    let cfgs: Vec<ClassifyConfig> = (0..30).map(|_| cfg.clone()).collect();
    for c in cfgs {
        let t0 = Instant::now();
        let out = classify(ctx, frame, c, &mut cls_state).expect("classify");
        let t1 = Instant::now();
        let js = format_detections_2d_json(None, Some(&out));
        let t2 = Instant::now();
        pre_us += out.timing_us.preprocess_us;
        h2d_us += out.timing_us.h2d_us;
        inv_us += out.timing_us.invoke_us;
        d2h_us += out.timing_us.d2h_us;
        post_us += out.timing_us.postprocess_us;
        if let Some(first) = out.items.first() {
            top1_id = first.class_id;
            top1_conf = first.confidence;
        }
        cls_ms.push((t1 - t0).as_secs_f64() * 1e3);
        json_ms.push((t2 - t1).as_secs_f64() * 1e3);
        std::hint::black_box(&js);
    }
    let alloc_cfgs: Vec<ClassifyConfig> = (0..5).map(|_| cfg.clone()).collect();
    let (ml_allocs, ()) = allocations_during(|| {
        for c in alloc_cfgs {
            let out = classify(ctx, frame, c, &mut cls_state).expect("alloc ml");
            drop(out);
        }
    });
    let sc = summarize(&mut cls_ms);
    let sj = summarize(&mut json_ms);
    println!(
        "[ml-classify-live {label} (30f)] top1={top1_id} ({top1_conf:.3}) | \
         AVG={:.3} P50={:.3} P90={:.3} P99={:.3} MAX={:.3} ms \
         (pre={}us inv={}us post={}us; h2d={}us d2h={}us) | json AVG={:.4} ms | warm_allocs(5f)={ml_allocs}",
        sc.avg,
        sc.p50,
        sc.p90,
        sc.p99,
        sc.max,
        pre_us / 30,
        inv_us / 30,
        post_us / 30,
        h2d_us / 30,
        d2h_us / 30,
        sj.avg,
    );
}
