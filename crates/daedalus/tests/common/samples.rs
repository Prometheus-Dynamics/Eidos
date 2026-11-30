//! Sample values of every catalog `IoKind`, from one marker scene, to feed
//! catalog ops in tests.

use std::any::Any;

use eidos_aruco::catalog::PackedBitGrids;
use eidos_aruco::{
    ArucoDetections, ArucoDictionaryKind, ArucoMaskPrep, ArucoMaskPrepArgs, ArucoMaskPrepConfig,
    ArucoQuads, BitGridSampleMode, BitGridSampler, BitGridSamplerArgs, BitGridSamplerConfig,
    CameraCalibration, CameraIntrinsics, CandidateQuadFinder, CandidateQuadFinderArgs,
    CandidateQuadFinderConfig, CompactRunImage, CornerRefineArgs, CornerRefiner,
    CornerRefinerConfig, DecodeQuadsArgs, DistortionCoefficients, LensModel, QuadDecodePolicy,
    QuadDetectionDecoder, RefinedCorners, RefinedPoseArgs, TagPoseEstimator, TagPoses, dictionary,
};
use eidos_calibration::catalog::PointCorrespondences;
use eidos_calibration::{PixelCoordinate, Point3, ReprojectionResiduals};
use eidos_color::{ColorHistogramResult, ColorPercentiles, ColorStatsResult, JointHistogramResult};
use eidos_contour::catalog::{ContourAnalyses, ContourDefects, EnclosingCircles};
use eidos_contour::{
    ContourFinder, ContourFinderArgs, ContourFinderConfig, ContourMeasurements, Contours,
    QuadCandidates,
};
use eidos_core::catalog::IoKind;
use eidos_core::{FourCc, FrameLease, MaskFrame};
use eidos_draw::{DrawPrimitive, PointI, RectI};
use eidos_features::{BinaryDescriptors, KeyPoints, Matches};
use eidos_filter::{F32KernelConfig, ImagePyramidOutput};
use eidos_geometry::PerspectiveTransform;
use eidos_mask::{
    Components, ConnectedComponents, ConnectedComponentsArgs, LabelImage, ThresholdArgs,
    ThresholdConfig, ThresholdLuma,
};
use eidos_motion::catalog::FlowObservations;
use eidos_motion::{
    FlowVector, MotionPoint, SceneChangeScore, SparseFlowObservation, SparseFlowStatus,
};
use eidos_sampling::{BorderMode, DenseRemapMap, RemapPoint};
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};

use super::{marker_scene, size, visible_bytes};

pub const WIDTH: u32 = 160;
pub const HEIGHT: u32 = 96;

/// A sample value, type-erased.
pub type Sample = Box<dyn Any + Send + Sync>;

/// The luma scene the samples come from: two 4x4_50 markers on a light
/// background.
pub fn scene(shift: usize, timestamp: u64) -> FrameLease {
    marker_scene(
        ArucoDictionaryKind::Aruco4x4_50,
        &[3, 10],
        WIDTH,
        HEIGHT,
        shift,
        timestamp,
    )
}

/// A fixture frame of the scene's size.
pub fn fixture(format: FixtureFormat, pattern: FixturePattern) -> FrameLease {
    FrameFixture::new(FixtureSize {
        width: WIDTH,
        height: HEIGHT,
    })
    .format(format)
    .pattern(pattern)
    .build()
    .expect("fixture frame")
}

/// The frames an op taking frames is tried with, in order: the luma scene,
/// then packed colour, alpha, Bayer and YUYV frames.
pub fn frame_candidates(timestamp: u64) -> Vec<FrameLease> {
    let gradient = FixturePattern::HorizontalGradient;
    vec![
        scene(0, timestamp),
        fixture(FixtureFormat::Rgb3, gradient),
        fixture(FixtureFormat::Rgba, gradient),
        fixture(FixtureFormat::BayerRggb, gradient),
        fixture(FixtureFormat::Yuyv, gradient),
    ]
}

/// The scene's foreground (dark) mask.
pub fn mask() -> MaskFrame {
    let frame = scene(0, 1);
    let mut mask = eidos_frame::allocate_mask(WIDTH, HEIGHT).expect("mask");
    let mut threshold = ThresholdLuma::new(ThresholdConfig { level: 100 });
    threshold
        .apply(ThresholdArgs {
            src: (&frame).into(),
            dst: &mut mask,
        })
        .expect("threshold");
    eidos_mask::InvertMask::new()
        .apply(eidos_mask::InvertMaskArgs { mask: &mut mask })
        .expect("invert");
    mask
}

/// The ArUco stages run on the scene.
pub struct Markers {
    pub runs: CompactRunImage,
    pub quads: ArucoQuads,
    pub detections: ArucoDetections,
    pub refined: RefinedCorners,
    pub poses: TagPoses,
    pub bit_grids: PackedBitGrids,
}

pub fn calibration() -> CameraCalibration {
    CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: 200.0,
            fy: 200.0,
            cx: 80.0,
            cy: 48.0,
            skew: 0.0,
        },
        distortion: DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    }
}

pub fn markers() -> Markers {
    let frame = scene(0, 1);
    let mut prep = ArucoMaskPrep::new(ArucoMaskPrepConfig::default());
    let mut mask = eidos_frame::allocate_mask(WIDTH, HEIGHT).expect("mask");
    prep.apply(ArucoMaskPrepArgs {
        src: (&frame).into(),
        dst: &mut mask,
    })
    .expect("mask prep");
    let mut runs = CompactRunImage::default();
    prep.apply_runs_into((&frame).into(), &mut runs)
        .expect("runs");
    let mut finder = CandidateQuadFinder::new(CandidateQuadFinderConfig::default());
    let quads = finder
        .apply(CandidateQuadFinderArgs { mask: &mask })
        .expect("quads")
        .0
        .clone();
    let kind = ArucoDictionaryKind::Aruco4x4_50;
    let dict = dictionary(kind);
    let mut decoder = QuadDetectionDecoder::new_with_policy(
        dict,
        dict.max_correction_bits,
        QuadDecodePolicy::default(),
    );
    let mut detections = ArucoDetections::default();
    decoder
        .apply_into(
            DecodeQuadsArgs {
                frame: (&frame).into(),
                quads: &quads,
            },
            &mut detections,
        )
        .expect("decode");
    assert!(!detections.items.is_empty(), "the scene has markers");
    let mut refined = RefinedCorners::default();
    CornerRefiner::new(CornerRefinerConfig::default())
        .apply_into(
            CornerRefineArgs {
                frame: (&frame).into(),
                detections: &detections,
            },
            &mut refined,
        )
        .expect("refine");
    let mut poses = TagPoses::default();
    TagPoseEstimator::new(0.1)
        .apply_refined_into(
            RefinedPoseArgs {
                detections: &detections,
                corners: &refined,
                calibration: &calibration(),
            },
            &mut poses,
        )
        .expect("pose");
    let mut sampler = BitGridSampler::new(BitGridSamplerConfig {
        marker_size: dict.marker_size,
        threshold: 128,
        border_bits: 1,
        sample_mode: BitGridSampleMode::Mean3x3Otsu,
    });
    let bit_grids = PackedBitGrids {
        items: quads
            .items
            .iter()
            .map(|quad| {
                sampler
                    .sample_packed_bytes(BitGridSamplerArgs {
                        frame: (&frame).into(),
                        quad,
                    })
                    .expect("bit grid")
            })
            .collect(),
    };
    Markers {
        runs,
        quads,
        detections,
        refined,
        poses,
        bit_grids,
    }
}

pub fn contours() -> Contours {
    let mask = mask();
    ContourFinder::new(ContourFinderConfig::default())
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours")
        .clone()
}

pub fn components() -> (Components, LabelImage) {
    let mask = mask();
    let mut op = ConnectedComponents::new();
    let components = op
        .apply(ConnectedComponentsArgs { mask: &mask })
        .expect("components")
        .clone();
    (components, op.label_image())
}

/// A binary PGM of the scene.
pub fn pgm() -> Vec<u8> {
    let frame = scene(0, 1);
    let mut bytes = format!("P5\n{WIDTH} {HEIGHT}\n255\n").into_bytes();
    bytes.extend(visible_bytes(&frame));
    bytes
}

/// A binary PPM of a colour gradient.
pub fn ppm() -> Vec<u8> {
    let frame = fixture(FixtureFormat::Rgb3, FixturePattern::HorizontalGradient);
    let mut bytes = format!("P6\n{WIDTH} {HEIGHT}\n255\n").into_bytes();
    bytes.extend(visible_bytes(&frame));
    bytes
}

/// Sample values of an input `kind`, tried in order.
/// ORB keypoints and descriptors of the scene.
pub fn features() -> (KeyPoints, BinaryDescriptors) {
    let frame = scene(0, 1);
    let mut keypoints = KeyPoints::default();
    let mut descriptors = BinaryDescriptors::default();
    eidos_features::Orb::new(eidos_features::OrbConfig {
        edge_threshold: 16,
        ..eidos_features::OrbConfig::default()
    })
    .detect_and_compute_frame(&frame, &mut keypoints.items, &mut descriptors)
    .expect("orb");
    (keypoints, descriptors)
}

pub fn inputs(kind: IoKind, timestamp: u64) -> Vec<Sample> {
    let one = |value: Sample| vec![value];
    match kind {
        IoKind::Keypoints => one(Box::new(features().0)),
        IoKind::Descriptors => one(Box::new(features().1)),
        IoKind::Frame => frame_candidates(timestamp)
            .into_iter()
            .map(|frame| Box::new(frame) as Sample)
            .collect(),
        IoKind::Mask => one(Box::new(mask())),
        IoKind::Runs => one(Box::new(markers().runs)),
        IoKind::Quads => one(Box::new(markers().quads)),
        IoKind::Detections => one(Box::new(markers().detections)),
        IoKind::RefinedCorners => one(Box::new(markers().refined)),
        IoKind::TagPoses => one(Box::new(markers().poses)),
        IoKind::BitGrids => one(Box::new(markers().bit_grids)),
        IoKind::Contours => one(Box::new(contours())),
        IoKind::Components => one(Box::new(components().0)),
        IoKind::Labels => one(Box::new(components().1)),
        IoKind::Kernel => one(Box::new(F32KernelConfig {
            kernel: vec![1.0 / 9.0; 9],
            width: 3,
            height: 3,
            anchor_x: 1,
            anchor_y: 1,
            scale: 1.0,
            offset: 0.0,
            border: BorderMode::Clamp,
        })),
        IoKind::Lut => {
            let mut table = [0u8; 256];
            for (index, value) in table.iter_mut().enumerate() {
                *value = 255 - index as u8;
            }
            one(Box::new(table))
        }
        IoKind::Transform => one(Box::new(PerspectiveTransform {
            m: [[1.0, 0.1, 4.0], [0.0, 1.0, 2.0], [0.0, 0.0, 1.0]],
        })),
        IoKind::RemapGrid => {
            let points = (0..HEIGHT)
                .flat_map(|y| {
                    (0..WIDTH).map(move |x| RemapPoint {
                        x: x as f32 * 0.5,
                        y: y as f32 * 0.5,
                    })
                })
                .collect();
            one(Box::new(DenseRemapMap {
                width: WIDTH as usize,
                height: HEIGHT as usize,
                points,
            }))
        }
        IoKind::Flow => {
            let observation = |x: f32, y: f32, status| SparseFlowObservation {
                flow: FlowVector {
                    start: MotionPoint { x, y },
                    end: MotionPoint {
                        x: x + 6.0,
                        y: y + 3.0,
                    },
                    dx: 6.0,
                    dy: 3.0,
                },
                status,
                error: 0.5,
            };
            one(Box::new(FlowObservations {
                items: vec![
                    observation(20.0, 20.0, SparseFlowStatus::Tracked),
                    observation(60.0, 40.0, SparseFlowStatus::LowTexture),
                ],
            }))
        }
        IoKind::DrawPrimitives => one(Box::new(vec![
            DrawPrimitive::Rect {
                rect: RectI {
                    x: 10,
                    y: 10,
                    width: 40,
                    height: 20,
                },
                color: eidos_core::Rgba8 {
                    r: 255,
                    g: 0,
                    b: 0,
                    a: 255,
                },
                filled: false,
            },
            DrawPrimitive::Line {
                start: PointI { x: 0, y: 0 },
                end: PointI { x: 100, y: 50 },
                color: eidos_core::Rgba8 {
                    r: 0,
                    g: 255,
                    b: 0,
                    a: 255,
                },
            },
        ])),
        IoKind::Bytes => vec![
            Box::new(pgm()),
            Box::new(ppm()),
            Box::new(vec![128u8; 640 * 480]),
        ],
        IoKind::Correspondences => {
            let object: Vec<Point3> = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.5, 0.5)]
                .into_iter()
                .map(|(x, y)| Point3 { x, y, z: 4.0 })
                .collect();
            let image = object
                .iter()
                .map(|point| PixelCoordinate {
                    u: 1.0 + point.x / point.z,
                    v: 2.0 + point.y / point.z,
                })
                .collect();
            one(Box::new(PointCorrespondences { object, image }))
        }
        IoKind::ContourMeasurements
        | IoKind::ContourAnalyses
        | IoKind::ContourDefects
        | IoKind::Circles
        | IoKind::QuadCandidates
        | IoKind::Pyramid
        | IoKind::Histogram
        | IoKind::JointHistogram
        | IoKind::ColorStats
        | IoKind::ColorPercentiles
        | IoKind::SceneChange
        | IoKind::RejectedMarkers
        | IoKind::Residuals
        | IoKind::Matches => panic!("no op reads {kind:?}"),
    }
}

/// An empty output value of `kind`.
pub fn output(kind: IoKind) -> Sample {
    match kind {
        IoKind::Frame => Box::new(eidos_frame::allocate(FourCc::R8, 1, 1).expect("frame")),
        IoKind::Mask => Box::new(eidos_frame::allocate_mask(1, 1).expect("mask")),
        IoKind::Runs => Box::new(CompactRunImage::default()),
        IoKind::Contours => Box::new(Contours::default()),
        IoKind::ContourMeasurements => Box::new(ContourMeasurements::default()),
        IoKind::ContourAnalyses => Box::new(ContourAnalyses::default()),
        IoKind::ContourDefects => Box::new(ContourDefects::default()),
        IoKind::Circles => Box::new(EnclosingCircles::default()),
        IoKind::QuadCandidates => Box::new(QuadCandidates::default()),
        IoKind::Components => Box::new(Components::default()),
        IoKind::Labels => Box::new(LabelImage::default()),
        IoKind::Pyramid => Box::new(ImagePyramidOutput::default()),
        IoKind::Histogram => Box::new(ColorHistogramResult {
            channel_count: 0,
            channels: [[0; 256]; 4],
        }),
        IoKind::JointHistogram => Box::new(JointHistogramResult {
            first_channel: 0,
            second_channel: 1,
            bins: Vec::new(),
        }),
        IoKind::ColorStats => Box::new(ColorStatsResult {
            channel_count: 0,
            count: 0,
            mean: [0.0; 4],
            stddev: [0.0; 4],
            min: [0; 4],
            max: [0; 4],
        }),
        IoKind::ColorPercentiles => Box::new(ColorPercentiles {
            channel_count: 0,
            p50: [0; 4],
            p90: [0; 4],
        }),
        IoKind::SceneChange => Box::new(SceneChangeScore {
            width: 0,
            height: 0,
            total_pixels: 0,
            changed_pixels: 0,
            changed_fraction: 0.0,
            mean_abs_delta: 0.0,
            normalized_score: 0.0,
            max_delta: 0,
            high_delta_pixels: 0,
        }),
        IoKind::Quads => Box::new(ArucoQuads::default()),
        IoKind::BitGrids => Box::new(PackedBitGrids::default()),
        IoKind::Detections => Box::new(ArucoDetections::default()),
        IoKind::RejectedMarkers => Box::new(Vec::<eidos_aruco::RejectedMarker>::new()),
        IoKind::RefinedCorners => Box::new(RefinedCorners::default()),
        IoKind::TagPoses => Box::new(TagPoses::default()),
        IoKind::Residuals => Box::new(ReprojectionResiduals::default()),
        IoKind::Flow => Box::new(FlowObservations::default()),
        IoKind::Keypoints => Box::new(KeyPoints::default()),
        IoKind::Descriptors => Box::new(BinaryDescriptors::default()),
        IoKind::Matches => Box::new(Matches::default()),
        IoKind::Kernel
        | IoKind::Lut
        | IoKind::Transform
        | IoKind::RemapGrid
        | IoKind::DrawPrimitives
        | IoKind::Bytes
        | IoKind::Correspondences => panic!("no op writes {kind:?}"),
    }
}

/// What an output value holds, to compare runs: pixels by checksum,
/// everything else by its `Debug` form.
pub fn describe(value: &dyn Any) -> String {
    macro_rules! debug {
        ($($ty:ty),* $(,)?) => {$(
            if let Some(value) = value.downcast_ref::<$ty>() {
                return format!("{value:?}");
            }
        )*};
    }
    if let Some(frame) = value.downcast_ref::<FrameLease>() {
        return describe_frame(frame);
    }
    if let Some(mask) = value.downcast_ref::<MaskFrame>() {
        return describe_frame(mask.as_frame());
    }
    if let Some(pyramid) = value.downcast_ref::<ImagePyramidOutput>() {
        return pyramid
            .levels
            .iter()
            .map(|level| describe_frame(level.as_frame()))
            .collect::<Vec<_>>()
            .join("; ");
    }
    debug!(
        CompactRunImage,
        Contours,
        ContourMeasurements,
        ContourAnalyses,
        ContourDefects,
        EnclosingCircles,
        QuadCandidates,
        Components,
        LabelImage,
        ColorHistogramResult,
        JointHistogramResult,
        ColorStatsResult,
        ColorPercentiles,
        SceneChangeScore,
        ArucoQuads,
        PackedBitGrids,
        ArucoDetections,
        Vec<eidos_aruco::RejectedMarker>,
        RefinedCorners,
        TagPoses,
        ReprojectionResiduals,
        FlowObservations,
        KeyPoints,
        BinaryDescriptors,
        Matches,
    );
    panic!("describe: unknown output type");
}

fn describe_frame(frame: &FrameLease) -> String {
    format!(
        "{:?} {:?} {:x?}",
        frame.format().code,
        size(frame),
        checksum(&visible_bytes(frame))
    )
}

fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}
