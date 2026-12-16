//! Op cases outside the support-matrix catalogue: the feature, stereo,
//! sparse-flow and tag-path ops of the registry, on deterministic synthetic
//! inputs (a textured scene, the same scene moved, and a scene of 36h11
//! tags). Each runner does its setup, then `iterations` calls of the op,
//! like the support runners, so the region difference of
//! [`super::OpCase`] cancels the setup. The inputs are generated once per
//! size and shared.

use std::cell::RefCell;
use std::collections::HashMap;
use std::hint::black_box;
use std::rc::Rc;

use eidos_aruco::{
    ArucoDetections, ArucoDictionaryKind, ArucoQuads, BitGridSampleMode, BitGridSamplerConfig,
    CompactRunImage, DecodeQuadsArgs, DictionaryLookupTable, QuadDetectionDecoder,
    QuadDetectionDecoderConfig, dictionary, scale_coord_between_levels,
};
use eidos_core::{
    ColorRange, ColorSpace, FourCc, FrameLease, MediaFormat, Resolution, frame_from_visible_bytes,
};
use eidos_depth::{StereoBm, StereoBmConfig, StereoSgbm, StereoSgbmConfig};
use eidos_detectors::aruco::{
    ArucoMaskPrep, ArucoMaskPrepConfig, CandidateQuadFinder, CandidateQuadFinderConfig,
};
use eidos_features::{
    BinaryDescriptors, Brief, BriefConfig, BruteForceMatcher, CornerSubPix, CornerSubPixConfig,
    FastConfig, FastDetector, GoodFeatures, GoodFeaturesConfig, KeyPoint, Orb, OrbConfig,
    orb_pyramid,
};
use eidos_frame::BorrowedLuma;
use eidos_motion::{
    MotionPoint, SparseFlowObservation, SparseLucasKanade, SparseLucasKanadeArgs,
    SparseLucasKanadeConfig,
};

use crate::BenchFrameSize;

/// A custom runner: setup, then `iterations` calls; returns a checksum.
pub type CustomRun = fn(BenchFrameSize, u64) -> Result<u64, String>;

/// A custom case: id, input and output labels, the analytic floor in bytes
/// per input pixel (read + written), and the runner.
pub struct CustomCase {
    pub id: &'static str,
    pub input: &'static str,
    pub output: &'static str,
    pub reads_per_px: u8,
    pub writes_per_px: u8,
    pub run: CustomRun,
}

/// Every custom case.
pub fn custom_cases() -> Vec<CustomCase> {
    let c = |id, input, output, reads_per_px, writes_per_px, run| CustomCase {
        id,
        input,
        output,
        reads_per_px,
        writes_per_px,
        run,
    };
    vec![
        c(
            "features.fast",
            "GREY texture",
            "keypoints",
            1,
            0,
            fast as CustomRun,
        ),
        c(
            "features.good_features",
            "GREY texture",
            "corners",
            1,
            0,
            good_features,
        ),
        c(
            "features.corner_subpix",
            "GREY texture",
            "corners",
            0,
            0,
            corner_subpix,
        ),
        c(
            "features.orb",
            "GREY texture",
            "keypoints+descriptors",
            1,
            0,
            orb,
        ),
        c("features.brief", "GREY texture", "descriptors", 0, 0, brief),
        c(
            "features.feature_pyramid",
            "GREY texture",
            "8 levels",
            1,
            1,
            feature_pyramid,
        ),
        c(
            "features.match",
            "500+500 descriptors",
            "matches",
            0,
            0,
            matching,
        ),
        c(
            "motion.lucas_kanade_driver",
            "GREY pair",
            "flow",
            0,
            0,
            lucas_kanade,
        ),
        c(
            "depth.stereo_block_matching",
            "GREY pair",
            "i16 disparity",
            2,
            2,
            stereo_bm,
        ),
        c(
            "depth.stereo_sgbm",
            "GREY pair",
            "i16 disparity",
            2,
            2,
            stereo_sgbm,
        ),
        c(
            "aruco.mask_runs",
            "GREY tags half level",
            "foreground runs",
            1,
            0,
            aruco_mask_runs,
        ),
        c(
            "contour.run_quad_tracer",
            "half-level runs",
            "quads",
            0,
            0,
            run_quad_tracer,
        ),
        c(
            "aruco.aruco_decode",
            "GREY tags + quads",
            "detections",
            0,
            0,
            aruco_decode,
        ),
        #[cfg(feature = "graph")]
        c(
            "daedalus.catalog_step",
            "GREY texture",
            "mask via catalog node",
            1,
            1,
            daedalus_catalog_step,
        ),
        #[cfg(feature = "graph")]
        c(
            "daedalus.graph_tick",
            "GREY tags",
            "detections via 5-node graph",
            1,
            0,
            daedalus_graph_tick,
        ),
    ]
}

// ---------------------------------------------------------------- inputs

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Scene {
    /// Tiles of hashed brightness (corners at every junction) under fine
    /// noise.
    Texture,
    /// The texture moved by (5, 3) px.
    Moved,
    /// The texture moved by 7 px to the left (a constant disparity).
    StereoRight,
    /// 36h11 tags in a grid on a low-contrast texture, edges softened.
    Tags,
}

type Image = Rc<Vec<u8>>;

thread_local! {
    static IMAGES: RefCell<HashMap<(Scene, u32, u32), Image>> = RefCell::new(HashMap::new());
}

fn hash(x: u32, y: u32, seed: u32) -> u32 {
    let mut h = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77) ^ seed;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h
}

fn texture_px(x: i64, y: i64) -> u8 {
    let (tx, ty) = (x.div_euclid(24) as u32, y.div_euclid(24) as u32);
    let base = 40 + (hash(tx, ty, 7) % 176) as i32;
    let fine = (hash(x as u32, y as u32, 11) % 9) as i32 - 4;
    (base + fine).clamp(0, 255) as u8
}

fn image(scene: Scene, size: BenchFrameSize) -> Image {
    let key = (scene, size.width, size.height);
    if let Some(found) = IMAGES.with(|m| m.borrow().get(&key).cloned()) {
        return found;
    }
    let (w, h) = (size.width as usize, size.height as usize);
    let mut data = vec![0u8; w * h];
    match scene {
        Scene::Texture | Scene::Moved | Scene::StereoRight => {
            let (dx, dy) = match scene {
                Scene::Moved => (5, 3),
                Scene::StereoRight => (-7, 0),
                _ => (0, 0),
            };
            for y in 0..h {
                for x in 0..w {
                    data[y * w + x] = texture_px(x as i64 - dx, y as i64 - dy);
                }
            }
        }
        Scene::Tags => tag_scene(&mut data, w, h),
    }
    let image = Rc::new(data);
    IMAGES.with(|m| m.borrow_mut().insert(key, image.clone()));
    image
}

/// 36h11 cells of `id` (rotation 0) from the dictionary's `table`, 10x10
/// with the white quiet ring, as the synthetic scene renders them.
fn tag_cells(table: &DictionaryLookupTable, id: u32) -> Option<[[bool; 10]; 10]> {
    let entry = table
        .entries
        .iter()
        .find(|e| e.id == id && e.rotation == 0)?;
    let mut cells = [[true; 10]; 10];
    for (j, row) in cells.iter_mut().enumerate() {
        for (i, cell) in row.iter_mut().enumerate() {
            if i == 0 || i == 9 || j == 0 || j == 9 {
                continue;
            }
            let (x, y) = (i - 1, j - 1);
            if x == 0 || x == 7 || y == 0 || y == 7 {
                *cell = false;
                continue;
            }
            let idx = (y - 1) * 6 + (x - 1);
            *cell = (entry.bytes[idx / 8] >> (7 - idx % 8)) & 1 == 1;
        }
    }
    Some(cells)
}

fn tag_scene(data: &mut [u8], w: usize, h: usize) {
    for y in 0..h {
        for x in 0..w {
            let t = i32::from(texture_px(x as i64, y as i64));
            data[y * w + x] = (96 + (t - 128) / 4) as u8;
        }
    }
    // Built once: the instruction count logs the setup's blocks too.
    let table = dictionary(ArucoDictionaryKind::AprilTag36h11).compact_lookup_table();
    // A grid of tags whose sides step from 1/6 to 1/16 of the height.
    let mut id = 0u32;
    let mut y0 = h / 40;
    let mut side = (h / 6).max(20);
    while y0 + side < h {
        let mut x0 = w / 40;
        while x0 + side < w {
            if let Some(cells) = tag_cells(&table, id) {
                for y in 0..side {
                    for x in 0..side {
                        let white = cells[y * 10 / side][x * 10 / side];
                        data[(y0 + y) * w + x0 + x] = if white { 220 } else { 30 };
                    }
                }
            }
            id += 1;
            x0 += side + side / 3;
        }
        y0 += side + side / 3;
        side = (side * 3 / 4).max(h / 16).max(20);
    }
    // Soften the edges: a 3x3 box, so corners land between pixels.
    let src = data.to_vec();
    for y in 1..h.saturating_sub(1) {
        for x in 1..w.saturating_sub(1) {
            let mut sum = 0u32;
            for dy in 0..3 {
                for dx in 0..3 {
                    sum += u32::from(src[(y + dy - 1) * w + x + dx - 1]);
                }
            }
            data[y * w + x] = ((sum + 4) / 9) as u8;
        }
    }
}

fn luma(data: &[u8], size: BenchFrameSize) -> Result<BorrowedLuma<'_>, String> {
    BorrowedLuma::tight_grey(data, size.width as usize, size.height as usize)
        .map_err(|e| format!("{e:?}"))
}

fn err<E: std::fmt::Debug>(e: E) -> String {
    format!("{e:?}")
}

fn grey_frame(data: &[u8], size: BenchFrameSize, index: u64) -> Result<FrameLease, String> {
    let format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(size.width, size.height).ok_or("size")?,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    frame_from_visible_bytes(format, index, data).map_err(err)
}

fn r8_frame(data: &[u8], w: usize, h: usize) -> Result<FrameLease, String> {
    let resolution = Resolution::new(w as u32, h as u32).ok_or("size")?;
    let format = MediaFormat::new(
        FourCc::R8,
        resolution,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    frame_from_visible_bytes(format, 0, data).map_err(err)
}

fn half(data: &[u8], w: usize, h: usize) -> Vec<u8> {
    let (hw, hh) = (w / 2, h / 2);
    let mut out = vec![0u8; hw * hh];
    for y in 0..hh {
        for x in 0..hw {
            let s = u16::from(data[2 * y * w + 2 * x])
                + u16::from(data[2 * y * w + 2 * x + 1])
                + u16::from(data[(2 * y + 1) * w + 2 * x])
                + u16::from(data[(2 * y + 1) * w + 2 * x + 1]);
            out[y * hw + x] = ((s + 2) >> 2) as u8;
        }
    }
    out
}

// ---------------------------------------------------------------- features

fn fast(size: BenchFrameSize, iterations: u64) -> Result<u64, String> {
    let data = image(Scene::Texture, size);
    let img = luma(&data, size)?;
    let mut detector = FastDetector::new(FastConfig {
        threshold: 20,
        ..FastConfig::default()
    });
    let mut keypoints = Vec::new();
    let mut sum = 0;
    crate::case::counted(|| -> Result<(), String> {
        for _ in 0..iterations {
            detector
                .detect(img.as_borrowed(), &mut keypoints)
                .map_err(err)?;
            sum += keypoints.len() as u64;
        }
        Ok(())
    })?;
    Ok(sum)
}

fn gftt_config() -> GoodFeaturesConfig {
    GoodFeaturesConfig {
        max_corners: 1000,
        quality_level: 0.01,
        min_distance: 10.0,
        ..GoodFeaturesConfig::default()
    }
}

fn good_features(size: BenchFrameSize, iterations: u64) -> Result<u64, String> {
    let data = image(Scene::Texture, size);
    let img = luma(&data, size)?;
    let mut detector = GoodFeatures::new(gftt_config());
    let mut corners = Vec::new();
    let mut sum = 0;
    crate::case::counted(|| -> Result<(), String> {
        for _ in 0..iterations {
            detector
                .detect(img.as_borrowed(), &mut corners)
                .map_err(err)?;
            sum += corners.len() as u64;
        }
        Ok(())
    })?;
    Ok(sum)
}

fn corner_subpix(size: BenchFrameSize, iterations: u64) -> Result<u64, String> {
    let data = image(Scene::Texture, size);
    let img = luma(&data, size)?;
    let mut initial = Vec::new();
    GoodFeatures::new(gftt_config())
        .detect(img.as_borrowed(), &mut initial)
        .map_err(err)?;
    let mut subpix = CornerSubPix::new(CornerSubPixConfig::default());
    let mut corners = Vec::with_capacity(initial.len());
    let mut sum = 0;
    crate::case::counted(|| -> Result<(), String> {
        for _ in 0..iterations {
            corners.clear();
            corners.extend_from_slice(&initial);
            subpix
                .refine(img.as_borrowed(), &mut corners)
                .map_err(err)?;
            sum += corners.len() as u64;
        }
        Ok(())
    })?;
    Ok(sum)
}

fn orb(size: BenchFrameSize, iterations: u64) -> Result<u64, String> {
    let data = image(Scene::Texture, size);
    let img = luma(&data, size)?;
    let mut orb = Orb::new(OrbConfig::default());
    let (mut keypoints, mut descriptors) = (Vec::new(), BinaryDescriptors::default());
    let mut sum = 0;
    crate::case::counted(|| -> Result<(), String> {
        for _ in 0..iterations {
            orb.detect_and_compute(img.as_borrowed(), &mut keypoints, &mut descriptors)
                .map_err(err)?;
            sum += keypoints.len() as u64;
        }
        Ok(())
    })?;
    Ok(sum)
}

fn brief(size: BenchFrameSize, iterations: u64) -> Result<u64, String> {
    let data = image(Scene::Texture, size);
    let img = luma(&data, size)?;
    let mut points = Vec::new();
    FastDetector::new(FastConfig {
        threshold: 20,
        ..FastConfig::default()
    })
    .detect(img.as_borrowed(), &mut points)
    .map_err(err)?;
    let mut brief = Brief::new(BriefConfig::default());
    let (mut keypoints, mut descriptors): (Vec<KeyPoint>, _) = (
        Vec::with_capacity(points.len()),
        BinaryDescriptors::default(),
    );
    let mut sum = 0;
    crate::case::counted(|| -> Result<(), String> {
        for _ in 0..iterations {
            keypoints.clear();
            keypoints.extend_from_slice(&points);
            brief
                .compute(img.as_borrowed(), &mut keypoints, &mut descriptors)
                .map_err(err)?;
            sum += keypoints.len() as u64;
        }
        Ok(())
    })?;
    Ok(sum)
}

fn feature_pyramid(size: BenchFrameSize, iterations: u64) -> Result<u64, String> {
    let data = image(Scene::Texture, size);
    let img = luma(&data, size)?;
    let mut sum = 0;
    crate::case::counted(|| {
        for _ in 0..iterations {
            let levels = orb_pyramid(img.as_borrowed(), 8, 1.2, 31);
            sum += black_box(levels.len()) as u64;
        }
    });
    Ok(sum)
}

fn matching(size: BenchFrameSize, iterations: u64) -> Result<u64, String> {
    let a = image(Scene::Texture, size);
    let b = image(Scene::Moved, size);
    let mut orb = Orb::new(OrbConfig::default());
    let (mut ka, mut kb) = (Vec::new(), Vec::new());
    let (mut query, mut train) = (BinaryDescriptors::default(), BinaryDescriptors::default());
    orb.detect_and_compute(luma(&a, size)?, &mut ka, &mut query)
        .map_err(err)?;
    orb.detect_and_compute(luma(&b, size)?, &mut kb, &mut train)
        .map_err(err)?;
    let mut matcher = BruteForceMatcher::new(false);
    let mut matches = Vec::new();
    let mut sum = 0;
    crate::case::counted(|| -> Result<(), String> {
        for _ in 0..iterations {
            matcher
                .match_hamming(&query, &train, &mut matches)
                .map_err(err)?;
            sum += matches.len() as u64;
        }
        Ok(())
    })?;
    Ok(sum)
}

// ---------------------------------------------------------------- motion

fn lucas_kanade(size: BenchFrameSize, iterations: u64) -> Result<u64, String> {
    let a = image(Scene::Texture, size);
    let b = image(Scene::Moved, size);
    let prev = grey_frame(&a, size, 1)?;
    let current = grey_frame(&b, size, 2)?;
    let mut corners = Vec::new();
    GoodFeatures::new(GoodFeaturesConfig {
        max_corners: 500,
        quality_level: 0.01,
        min_distance: 14.0,
        ..GoodFeaturesConfig::default()
    })
    .detect(luma(&a, size)?, &mut corners)
    .map_err(err)?;
    let points: Vec<MotionPoint> = corners
        .iter()
        .map(|k| MotionPoint { x: k.x, y: k.y })
        .collect();
    let mut tracker =
        SparseLucasKanade::new(SparseLucasKanadeConfig::opencv(21, 3, 30, 0.01, 1e-4));
    let mut out: Vec<SparseFlowObservation> = Vec::new();
    let mut sum = 0;
    crate::case::counted(|| -> Result<(), String> {
        for _ in 0..iterations {
            tracker
                .track_into(
                    SparseLucasKanadeArgs {
                        prev: (&prev).into(),
                        current: (&current).into(),
                        points: &points,
                    },
                    &mut out,
                )
                .map_err(err)?;
            sum += out.len() as u64;
        }
        Ok(())
    })?;
    Ok(sum)
}

// ---------------------------------------------------------------- stereo

fn stereo_bm(size: BenchFrameSize, iterations: u64) -> Result<u64, String> {
    let l = image(Scene::Texture, size);
    let r = image(Scene::StereoRight, size);
    let mut matcher = StereoBm::new(StereoBmConfig::default());
    let mut out = Vec::new();
    let mut sum = 0;
    crate::case::counted(|| -> Result<(), String> {
        for _ in 0..iterations {
            matcher
                .compute(luma(&l, size)?, luma(&r, size)?, &mut out)
                .map_err(err)?;
            sum += out.len() as u64;
        }
        Ok(())
    })?;
    Ok(sum)
}

fn stereo_sgbm(size: BenchFrameSize, iterations: u64) -> Result<u64, String> {
    let l = image(Scene::Texture, size);
    let r = image(Scene::StereoRight, size);
    let mut matcher = StereoSgbm::new(StereoSgbmConfig::default());
    let mut out = Vec::new();
    let mut sum = 0;
    crate::case::counted(|| -> Result<(), String> {
        for _ in 0..iterations {
            matcher
                .compute(luma(&l, size)?, luma(&r, size)?, &mut out)
                .map_err(err)?;
            sum += out.len() as u64;
        }
        Ok(())
    })?;
    Ok(sum)
}

// ---------------------------------------------------------------- tags

/// The tag scene's half-size level and its foreground runs, as the
/// detector's mask stage leaves them.
fn tag_runs(size: BenchFrameSize) -> Result<(Vec<u8>, CompactRunImage), String> {
    let (w, h) = (size.width as usize, size.height as usize);
    let full = image(Scene::Tags, size);
    let level = half(&full, w, h);
    let frame = r8_frame(&level, w / 2, h / 2)?;
    let mut prep = ArucoMaskPrep::new(ArucoMaskPrepConfig::default());
    let mut runs = CompactRunImage::default();
    prep.apply_runs_into((&frame).into(), &mut runs)
        .map_err(err)?;
    Ok((level, runs))
}

/// The full search's mask stage: the tag scene's half-size level
/// thresholded into foreground runs by the detector's mask prep.
fn aruco_mask_runs(size: BenchFrameSize, iterations: u64) -> Result<u64, String> {
    let (w, h) = (size.width as usize, size.height as usize);
    let level = half(&image(Scene::Tags, size), w, h);
    let frame = r8_frame(&level, w / 2, h / 2)?;
    let mut prep = ArucoMaskPrep::new(ArucoMaskPrepConfig::default());
    let mut runs = CompactRunImage::default();
    let mut slices = eidos_mask::CompactRunSlices::default();
    let mut sum = 0;
    // The detector's route: the sliced pass, fed in strips of 16 rows (as the still path).
    crate::case::counted(|| -> Result<(), String> {
        for _ in 0..iterations {
            prep.begin_runs_slices((&frame).into(), &mut runs, &mut slices)
                .map_err(err)?;
            let mut ready = 0;
            while ready < h / 2 {
                ready = (ready + 16).min(h / 2);
                prep.advance_runs_slices((&frame).into(), ready, &mut runs, &mut slices)
                    .map_err(err)?;
            }
            sum += runs.runs().len() as u64;
        }
        Ok(())
    })?;
    Ok(sum)
}

fn run_quad_tracer(size: BenchFrameSize, iterations: u64) -> Result<u64, String> {
    let (_, runs) = tag_runs(size)?;
    let mut finder = CandidateQuadFinder::new(CandidateQuadFinderConfig::default());
    let mut quads = ArucoQuads::default();
    let mut sum = 0;
    crate::case::counted(|| -> Result<(), String> {
        for _ in 0..iterations {
            finder.apply_runs_into(&runs, &mut quads).map_err(err)?;
            sum += quads.items.len() as u64;
        }
        Ok(())
    })?;
    Ok(sum)
}

fn aruco_decode(size: BenchFrameSize, iterations: u64) -> Result<u64, String> {
    let (w, h) = (size.width as usize, size.height as usize);
    let (_, runs) = tag_runs(size)?;
    let mut quads = ArucoQuads::default();
    CandidateQuadFinder::new(CandidateQuadFinderConfig::default())
        .apply_runs_into(&runs, &mut quads)
        .map_err(err)?;
    let mut scaled = ArucoQuads::default();
    for quad in &quads.items {
        let mut quad = *quad;
        for corner in &mut quad.corners {
            corner.x = scale_coord_between_levels(corner.x, w, w / 2);
            corner.y = scale_coord_between_levels(corner.y, h, h / 2);
        }
        scaled.items.push(quad);
    }
    let full = image(Scene::Tags, size);
    let frame = r8_frame(&full, w, h)?;
    let dict = dictionary(ArucoDictionaryKind::AprilTag36h11);
    let mut decoder = QuadDetectionDecoder::new_with_config(
        dict,
        QuadDetectionDecoderConfig {
            max_correction_bits: dict.max_correction_bits,
            sampler: BitGridSamplerConfig {
                marker_size: dict.marker_size,
                threshold: 128,
                border_bits: 1,
                sample_mode: BitGridSampleMode::Mean3x3,
            },
        },
    );
    let mut detections = ArucoDetections::default();
    let mut sum = 0;
    crate::case::counted(|| -> Result<(), String> {
        for _ in 0..iterations {
            decoder
                .apply_into(
                    DecodeQuadsArgs {
                        frame: (&frame).into(),
                        quads: &scaled,
                    },
                    &mut detections,
                )
                .map_err(err)?;
            sum += detections.items.len() as u64;
        }
        Ok(())
    })?;
    Ok(sum)
}

// ---------------------------------------------------------------- daedalus

#[cfg(feature = "graph")]
fn compile_daedalus_graph(
    graph: daedalus::layers::graph::GraphBody,
) -> Result<daedalus::prelude::LoadedHost, String> {
    let mut registry = daedalus::prelude::Registry::new();
    eidos_daedalus::register(&mut registry).map_err(|e| format!("{e:?}"))?;
    let planned = daedalus::prelude::plan(
        &graph,
        &registry,
        &[&daedalus_cpu::CpuBackend],
        &daedalus::prelude::Config::default(),
    )
    .map_err(|e| format!("{e:?}"))?;
    daedalus::prelude::LoadedHost::load(planned, daedalus::prelude::LoadOptions::default())
        .map_err(|e| format!("{e:?}"))
}

#[cfg(feature = "graph")]
fn daedalus_catalog_step(size: BenchFrameSize, iterations: u64) -> Result<u64, String> {
    use daedalus::layers::graph::{
        EdgeDoc, EdgePolicyDoc, GraphBody, NodeDoc, NodeKindDoc, PortRefDoc,
    };

    let mut bridge = NodeDoc::new("host");
    bridge.kind = NodeKindDoc::HostBridge;
    bridge.label = Some("host".to_owned());
    bridge.port_types.insert(
        "frame".to_owned(),
        eidos_daedalus::types::FRAME_TYPE_KEY.to_owned(),
    );
    bridge.port_types.insert(
        "mask".to_owned(),
        eidos_daedalus::types::MASK_TYPE_KEY.to_owned(),
    );
    let mut threshold = NodeDoc::new("eidos:mask.threshold");
    threshold.label = Some("threshold".to_owned());
    let graph = GraphBody {
        nodes: vec![bridge, threshold],
        edges: vec![
            EdgeDoc {
                from: PortRefDoc {
                    node: 0,
                    port: "frame".to_owned(),
                },
                to: PortRefDoc {
                    node: 1,
                    port: "frame".to_owned(),
                },
                policy: EdgePolicyDoc::LatestOnly,
            },
            EdgeDoc {
                from: PortRefDoc {
                    node: 1,
                    port: "mask".to_owned(),
                },
                to: PortRefDoc {
                    node: 0,
                    port: "mask".to_owned(),
                },
                policy: EdgePolicyDoc::LatestOnly,
            },
        ],
        groups: Vec::new(),
    };
    let mut host = compile_daedalus_graph(graph)?;
    let bytes = image(Scene::Texture, size);
    let frame = grey_frame(&bytes, size, 1)?;
    let mut tick = || -> Result<u64, String> {
        host.host()
            .feed_foreign(
                "frame",
                eidos_daedalus::frames::styx_frame(frame.share())
                    .ok_or_else(|| "frame value".to_owned())?
                    .into_handle(),
            )
            .map_err(|e| format!("{e:?}"))?;
        let report = host.step().map_err(|e| format!("{e:?}"))?;
        if report.faults != 0 {
            return Err(format!("daedalus.catalog_step faulted: {report:?}"));
        }
        let mask = host
            .host()
            .take_value("mask")
            .map_err(|e| format!("{e:?}"))?
            .ok_or_else(|| "missing mask output".to_owned())?;
        black_box(&mask);
        Ok(1)
    };
    // Warm up the node's pooled output and op state before counting.
    let _ = tick()?;
    let mut sum = 0;
    crate::case::counted(|| -> Result<(), String> {
        for _ in 0..iterations {
            sum += tick()?;
        }
        Ok(())
    })?;
    Ok(sum)
}

#[cfg(feature = "graph")]
fn daedalus_graph_tick(size: BenchFrameSize, iterations: u64) -> Result<u64, String> {
    let graph = eidos_daedalus::templates::detector_group_graph(
        eidos_daedalus::aruco::Dictionary::AprilTag36h11,
    )
    .map_err(|e| format!("{e:?}"))?;
    let mut host = compile_daedalus_graph(graph)?;
    let bytes = image(Scene::Tags, size);
    let frame = grey_frame(&bytes, size, 1)?;
    let mut tick = || -> Result<u64, String> {
        host.host()
            .feed_foreign(
                eidos_daedalus::templates::ports::FRAME,
                eidos_daedalus::frames::styx_frame(frame.share())
                    .ok_or_else(|| "frame value".to_owned())?
                    .into_handle(),
            )
            .map_err(|e| format!("{e:?}"))?;
        let report = host.step().map_err(|e| format!("{e:?}"))?;
        if report.faults != 0 {
            return Err(format!("daedalus.graph_tick faulted: {report:?}"));
        }
        let dets = host
            .host()
            .take::<eidos_daedalus::types::Detections>(eidos_daedalus::templates::ports::DETECTIONS)
            .map_err(|e| format!("{e:?}"))?
            .ok_or_else(|| "missing detections output".to_owned())?;
        Ok(dets.detections.items.len() as u64)
    };
    let _ = tick()?;
    let mut sum = 0;
    crate::case::counted(|| -> Result<(), String> {
        for _ in 0..iterations {
            sum += tick()?;
        }
        Ok(())
    })?;
    Ok(sum)
}
