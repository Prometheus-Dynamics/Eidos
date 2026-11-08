//! Frames, a graph runner and the stage chain called directly, shared by
//! the graph tests.
#![allow(dead_code)]

#[allow(unsafe_code)]
pub mod alloc;
pub mod samples;

use std::path::Path;
use std::sync::Arc;

use daedalus::engine::{Engine, EngineConfig, HostGraph};
use daedalus::planner::Graph;
use daedalus::runtime::handler_registry::HandlerRegistry;
use daedalus::runtime::plugins::PluginRegistry;
use eidos_aruco::{
    ArucoDetections, ArucoDictionaryKind, ArucoMaskPrep, ArucoMaskPrepArgs, ArucoQuads, BitGrid,
    CandidateQuadFinder, CandidateQuadFinderArgs, CompactRunImage, CornerRefineCornersArgs,
    CornerRefiner, DecodeSubpixelQuadsArgs, MarkerValidateSubpixelArgs, MarkerValidator,
    QuadDetectionDecoder, RefinedCorners, RejectedMarker, ValidatedDetections, dictionary,
};
use eidos_core::{FrameLease, MaskFrame};
use eidos_daedalus::aruco::{
    DecodeConfig, MaskPrepConfig, QuadConfig, RefineConfig, ValidateConfig, rescale_quads_to_frame,
    subpixel_quads_to_frame,
};
use eidos_daedalus::templates::{MaskRoute, ports};
use eidos_daedalus::types::{Detections, PyramidPlacement, RefinedCorners as RefinedOutput};
use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture};
use styx_core::daedalus::shared_frame_payload;

/// A registry with Styx frames and the Eidos plugin.
pub fn registry() -> PluginRegistry {
    let mut registry = PluginRegistry::new();
    eidos_daedalus::install(&mut registry).expect("install plugins");
    registry
}

pub fn compile(registry: &PluginRegistry, graph: Graph) -> HostGraph<HandlerRegistry> {
    Engine::new(EngineConfig::default())
        .expect("engine")
        .compile_registry(registry, graph)
        .expect("compile graph")
}

/// Runs `work` on every item (with its index) on up to eight threads. For
/// test loops whose iterations share nothing mutable (each builds its own
/// graphs): the same checks, spread over the cores, where one such loop was
/// the longest test of its binary. A failed check panics its thread and,
/// once every thread is done, the caller.
pub fn for_each_parallel<T: Sync>(items: &[T], work: impl Fn(usize, &T) + Sync) {
    let threads = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(8);
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(item) = items.get(index) else { break };
                    work(index, item);
                }
            });
        }
    });
}

/// What one frame produced.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Output {
    pub detections: ArucoDetections,
    pub rejected: Vec<RejectedMarker>,
    pub refined: RefinedCorners,
}

/// Pushes `frame`, ticks once and takes the outputs.
pub fn run_graph(host: &mut HostGraph<HandlerRegistry>, frame: &Arc<FrameLease>) -> Output {
    host.push_payload(ports::FRAME, shared_frame_payload(Arc::clone(frame)));
    // A node failure no longer fails the tick: it is in the telemetry.
    let telemetry = host.tick().expect("tick");
    assert!(telemetry.errors.is_empty(), "{:?}", telemetry.errors);
    host.recycle_telemetry(telemetry);
    let mut output = Output::default();
    if let Some(payload) = host.take_payload(ports::DETECTIONS) {
        output.detections = payload
            .get_ref::<Detections>()
            .expect("detections payload")
            .detections
            .clone();
    }
    if let Some(payload) = host.take_payload(ports::REJECTED) {
        output.rejected = payload
            .get_ref::<eidos_daedalus::types::RejectedMarkers>()
            .expect("rejected payload")
            .items
            .clone();
    }
    if let Some(payload) = host.take_payload(ports::REFINED_CORNERS) {
        output.refined = payload
            .get_ref::<RefinedOutput>()
            .expect("refined payload")
            .corners
            .clone();
    }
    output
}

/// The ArUco stages called directly, in the order the detector graph runs
/// them: mask prep and quads on `level`, quads rescaled with sub-pixel
/// corners, decode with its validation off, the validation stage and
/// refinement, all on the sub-pixel corners.
pub struct DirectChain {
    prep: ArucoMaskPrep,
    finder: CandidateQuadFinder,
    decoder: QuadDetectionDecoder,
    validator: MarkerValidator,
    refiner: CornerRefiner,
    mask: Option<MaskFrame>,
    runs: CompactRunImage,
    quads: ArucoQuads,
    subpixel: RefinedCorners,
    decoded: ArucoDetections,
    decoded_corners: RefinedCorners,
    validated: ValidatedDetections,
    kept_corners: RefinedCorners,
    refined: RefinedCorners,
}

impl DirectChain {
    pub fn new(kind: ArucoDictionaryKind) -> Self {
        let dict = dictionary(kind);
        let decode = DecodeConfig {
            validate: false,
            ..DecodeConfig::default()
        };
        Self {
            prep: ArucoMaskPrep::new(MaskPrepConfig::default().stage_config()),
            finder: CandidateQuadFinder::new(QuadConfig::default().stage_config()),
            decoder: QuadDetectionDecoder::new_with_policy(
                dict,
                dict.max_correction_bits,
                decode.policy(),
            ),
            validator: MarkerValidator::new(dict, ValidateConfig::default().gates()),
            refiner: CornerRefiner::new(RefineConfig::default().stage_config()),
            mask: None,
            runs: CompactRunImage::default(),
            quads: ArucoQuads::default(),
            subpixel: RefinedCorners::default(),
            decoded: ArucoDetections::default(),
            decoded_corners: RefinedCorners::default(),
            validated: ValidatedDetections::default(),
            kept_corners: RefinedCorners::default(),
            refined: RefinedCorners::default(),
        }
    }

    /// Runs the chain on `frame`, thresholding `plane` (a pyramid level of
    /// it, or the frame itself).
    pub fn run(&mut self, frame: &FrameLease, plane: &FrameLease, route: MaskRoute) -> Output {
        let (frame_width, frame_height) = size(frame);
        let (width, height) = size(plane);
        let placement = PyramidPlacement {
            level: 0,
            width,
            height,
            frame_width,
            frame_height,
        };
        match route {
            MaskRoute::Mask => {
                let needs_mask = self
                    .mask
                    .as_ref()
                    .is_none_or(|mask| size(mask.as_frame()) != (width, height));
                if needs_mask {
                    self.mask = Some(eidos_frame::allocate_mask(width, height).expect("mask"));
                }
                let mask = self.mask.as_mut().expect("mask");
                self.prep
                    .apply(ArucoMaskPrepArgs {
                        src: plane,
                        dst: mask,
                    })
                    .expect("mask prep");
                let (found, _) = self
                    .finder
                    .apply(CandidateQuadFinderArgs { mask })
                    .expect("quads");
                self.quads.items.clone_from(&found.items);
            }
            MaskRoute::Runs => {
                self.prep
                    .apply_runs_into(plane, &mut self.runs)
                    .expect("runs prep");
                self.finder
                    .apply_runs_into(&self.runs, &mut self.quads)
                    .expect("run quads");
            }
        }
        subpixel_quads_to_frame(&self.quads, &placement, true, &mut self.subpixel);
        rescale_quads_to_frame(&mut self.quads, &placement);
        self.decoder
            .apply_subpixel_into(
                DecodeSubpixelQuadsArgs {
                    frame,
                    quads: &self.subpixel,
                },
                &mut self.decoded,
                &mut self.decoded_corners,
            )
            .expect("decode");
        self.validator
            .apply_subpixel_into(
                MarkerValidateSubpixelArgs {
                    frame,
                    detections: &self.decoded,
                    corners: &self.decoded_corners,
                },
                &mut self.validated,
                &mut self.kept_corners,
            )
            .expect("validate");
        self.refiner
            .apply_corners_into(
                CornerRefineCornersArgs {
                    frame,
                    corners: &self.kept_corners,
                },
                &mut self.refined,
            )
            .expect("refine");
        Output {
            detections: self.validated.kept.clone(),
            rejected: self.validated.rejected.clone(),
            refined: self.refined.clone(),
        }
    }
}

pub fn size(frame: &FrameLease) -> (u32, u32) {
    let resolution = frame.meta().format.resolution;
    (resolution.width.get(), resolution.height.get())
}

/// A textured frame with a row of markers of `kind`, shifted by `shift`
/// pixels so frames differ, and dark blobs so the background has
/// components to trace.
pub fn marker_scene(
    kind: ArucoDictionaryKind,
    ids: &[u32],
    width: u32,
    height: u32,
    shift: usize,
    timestamp: u64,
) -> FrameLease {
    let dict = dictionary(kind);
    let cells = usize::from(dict.marker_size) + 2;
    let mut frame = FrameFixture::new(FixtureSize { width, height })
        .pattern(FixturePattern::Solid(180))
        .build()
        .expect("frame");
    let cell = (width as usize / (ids.len() * (cells + 3))).clamp(4, 12);
    let markers: Vec<(BitGrid, usize, usize)> = ids
        .iter()
        .enumerate()
        .map(|(index, id)| {
            let grid = BitGrid::from_marker(dict, *id, 0).expect("marker grid");
            let x = cell * 2 + shift + index * cell * (cells + 3);
            (grid, x, cell * 3 + shift / 2)
        })
        .collect();
    let mut state = 0x9e37_79b9_7f4a_7c15u64 ^ timestamp;
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..width as usize].iter_mut().enumerate() {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                let noise = (state >> 59) as u8;
                let blob = (x / 9 + y / 7) % 5 == 0 && (x % 9) < 4 && (y % 7) < 3;
                *value = if blob { 40 + noise } else { 170 + noise };
                for (grid, left, top) in &markers {
                    if x < *left || y < *top {
                        continue;
                    }
                    let (cx, cy) = ((x - left) / cell, (y - top) / cell);
                    if cx >= cells || cy >= cells {
                        continue;
                    }
                    let border = cx == 0 || cy == 0 || cx == cells - 1 || cy == cells - 1;
                    let white = !border && grid.bit(cx - 1, cy - 1);
                    *value = if white { 240 } else { 15 };
                }
            }
        });
    frame_with_timestamp(frame, timestamp)
}

fn frame_with_timestamp(frame: FrameLease, timestamp: u64) -> FrameLease {
    let mut frame = frame;
    frame.meta_mut().timestamp = timestamp;
    frame
}

/// `frame` with its half-size box-filter companion attached.
pub fn with_half_level(frame: FrameLease) -> FrameLease {
    frame.with_box_pyramid(1, 1).expect("pyramid")
}

/// A dma-buf the CPU maps uncached (`CpuAccess::Uncached`, as Styx reports
/// an ISP buffer mapped write-combined): its reads give the bytes host
/// memory would, only slower on a board.
struct UncachedBacking(Vec<u8>);

impl styx_core::buffer::ExternalBacking for UncachedBacking {
    fn plane_data(&self, index: usize) -> Option<&[u8]> {
        (index == 0).then_some(self.0.as_slice())
    }

    fn residency(&self) -> eidos_core::FrameResidency {
        eidos_core::FrameResidency::Dmabuf
    }

    fn cpu_access(&self) -> eidos_core::CpuAccess {
        eidos_core::CpuAccess::Uncached
    }
}

/// `frame` (one plane) and its companions over uncached dma-bufs holding
/// the same bytes.
pub fn uncached(frame: &FrameLease) -> FrameLease {
    let over = |frame: &FrameLease| {
        let mut meta = frame.meta().clone();
        meta.residency = None;
        FrameLease::from_external(
            meta,
            frame.layouts(),
            styx_core::buffer::shared_backing(UncachedBacking(frame.planes()[0].data().to_vec())),
        )
    };
    let mut out = over(frame);
    for (kind, companion) in frame.companions() {
        out = out
            .with_companion(kind, over(companion))
            .expect("companion");
    }
    assert_eq!(out.cpu_access(), eidos_core::CpuAccess::Uncached);
    out
}

/// Frame `index` of a 640x400 stream with one distant, dim, oblique 16h5
/// marker (id 6, cells 2.1 x 3.8 px of 205 and 140 over a background of
/// 170, 13 x 23 px with a quiet zone of one cell), too thin for the
/// half-size level to read on most frames: area-sampled 4x4 per pixel and
/// blurred by a 3x3 box, drifting a third of a pixel per frame over a noisy
/// background. Carries its half-size level.
pub fn thin_tag_scene(index: usize) -> FrameLease {
    let (width, height) = (640usize, 400usize);
    let (cell_w, cell_h) = (2.1f32, 3.8f32);
    let grid = BitGrid::from_marker(dictionary(ArucoDictionaryKind::AprilTag16h5), 6, 0)
        .expect("marker grid");
    let (left, top) = (300.0 + index as f32 / 3.0, 150.0 + index as f32 / 5.0);
    let marker = |x: f32, y: f32| -> Option<f32> {
        let cx = ((x - left) / cell_w + 1.0).floor();
        let cy = ((y - top) / cell_h + 1.0).floor();
        if !(0.0..8.0).contains(&cx) || !(0.0..8.0).contains(&cy) {
            return None;
        }
        let (cx, cy) = (cx as usize, cy as usize);
        if cx == 0 || cy == 0 || cx == 7 || cy == 7 {
            return Some(205.0);
        }
        let (cx, cy) = (cx - 1, cy - 1);
        let border = cx == 0 || cy == 0 || cx == 5 || cy == 5;
        Some(if !border && grid.bit(cx - 1, cy - 1) {
            205.0
        } else {
            140.0
        })
    };
    let mut sharp = vec![0f32; width * height];
    let mut state = 0x9e37_79b9_7f4a_7c15u64 ^ index as u64;
    for y in 0..height {
        for x in 0..width {
            let (mut sum, mut inside) = (0.0, 0);
            for sy in 0..4 {
                for sx in 0..4 {
                    let at = (
                        x as f32 + (sx as f32 + 0.5) / 4.0,
                        y as f32 + (sy as f32 + 0.5) / 4.0,
                    );
                    if let Some(value) = marker(at.0, at.1) {
                        sum += value;
                        inside += 1;
                    }
                }
            }
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let background = 170.0 + (state >> 59) as f32;
            sharp[y * width + x] = (sum + background * (16 - inside) as f32) / 16.0;
        }
    }
    let mut frame = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .pattern(FixturePattern::Solid(180))
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..width].iter_mut().enumerate() {
                let mut sum = 0.0;
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        let xx = (x as i32 + dx).clamp(0, width as i32 - 1) as usize;
                        let yy = (y as i32 + dy).clamp(0, height as i32 - 1) as usize;
                        sum += sharp[yy * width + xx];
                    }
                }
                *value = (sum / 9.0).round() as u8;
            }
        });
    with_half_level(frame_with_timestamp(frame, 1000 + index as u64))
}

/// A committed real camera fixture (`testing/aruco16h5_webcam_cases`), a
/// binary 8-bit PGM.
///
/// Read here rather than with `eidos-io`: that crate turns on
/// `eidos-core/serde`, which would make this test build's Eidos types
/// differ from the plugin library's in `dylib_load`.
pub fn webcam_case(name: &str, timestamp: u64) -> FrameLease {
    testing_pgm(&format!("aruco16h5_webcam_cases/{name}.pgm"), timestamp)
}

/// The binary PGM at `path` under `testing/` as an R8 frame stamped
/// `timestamp`.
pub fn testing_pgm(path: &str, timestamp: u64) -> FrameLease {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testing")
        .join(path);
    let bytes = std::fs::read(&path).expect("testing fixture");
    let mut fields = Vec::new();
    let mut at = 0;
    while fields.len() < 4 {
        while bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        let start = at;
        while !bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        fields.push(std::str::from_utf8(&bytes[start..at]).expect("header"));
    }
    assert_eq!(fields[0], "P5", "binary PGM");
    let width: u32 = fields[1].parse().expect("width");
    let height: u32 = fields[2].parse().expect("height");
    let pixels = &bytes[at + 1..at + 1 + (width * height) as usize];
    let mut frame =
        eidos_frame::from_bytes(eidos_core::FourCc::R8, width, height, pixels).expect("frame");
    frame.meta_mut().timestamp = timestamp;
    frame
}
