//! The op nodes: each runs in a graph, matches its op called directly, and
//! makes no heap allocation per call once warm.
#![allow(unsafe_code)]

mod common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::Arc;

use daedalus::runtime::handles::PortHandle;
use daedalus::runtime::plugins::PluginRegistry;
use daedalus::transport::Payload;
use eidos_core::{FrameLease, LumaFrame, MaskFrame};
use eidos_daedalus::ops::*;
use eidos_daedalus::types::Mask;
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};
use styx_core::daedalus::shared_frame_payload;

struct CountingAllocator;

thread_local! {
    static COUNTING: Cell<bool> = const { Cell::new(false) };
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
}

fn note_allocation() {
    // `try_with` because the allocator also runs while thread-locals are
    // being torn down.
    let _ = COUNTING.try_with(|counting| {
        if counting.get() {
            let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
        }
    });
}

// SAFETY: every method forwards to `System` with the caller's arguments
// unchanged, so `System`'s guarantees carry over; the bookkeeping only
// touches const-initialised thread-locals, which never allocate.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note_allocation();
        // SAFETY: forwarded unchanged; the caller upholds `alloc`'s contract.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        note_allocation();
        // SAFETY: forwarded unchanged; the caller upholds `alloc_zeroed`'s
        // contract.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        note_allocation();
        // SAFETY: forwarded unchanged; the caller upholds `realloc`'s
        // contract for `ptr`, which `System` allocated.
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: forwarded unchanged; `ptr` came from `System` with
        // `layout`.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

/// Heap allocation calls made by `call` on this thread.
fn allocations_during(call: impl FnOnce()) -> u64 {
    ALLOCATIONS.with(|count| count.set(0));
    COUNTING.with(|counting| counting.set(true));
    call();
    COUNTING.with(|counting| counting.set(false));
    ALLOCATIONS.with(Cell::get)
}

/// A textured luma frame with dark blobs, shifted by `shift`.
fn luma_scene(shift: usize, timestamp: u64) -> FrameLease {
    common::marker_scene(
        eidos_aruco::ArucoDictionaryKind::Aruco4x4_50,
        &[3, 10],
        160,
        96,
        shift,
        timestamp,
    )
}

fn rgb_frame() -> FrameLease {
    FrameFixture::new(FixtureSize {
        width: 64,
        height: 48,
    })
    .format(FixtureFormat::Rgb3)
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("rgb frame")
}

/// Node ids taking a `frame`, with the output port.
const FRAME_NODES: &[(&str, &str)] = &[
    ("eidos:filter.gaussian_blur", "frame"),
    ("eidos:filter.box_blur", "frame"),
    ("eidos:filter.median_blur", "frame"),
    ("eidos:filter.bilateral", "frame"),
    ("eidos:filter.recursive_gaussian", "frame"),
    ("eidos:filter.speckle_denoise", "frame"),
    ("eidos:filter.difference_of_gaussians", "frame"),
    ("eidos:filter.gamma", "frame"),
    ("eidos:filter.equalize_histogram", "frame"),
    ("eidos:filter.contrast_stretch", "frame"),
    ("eidos:filter.min_max_normalize", "frame"),
    ("eidos:filter.clahe", "frame"),
    ("eidos:filter.unsharp_mask", "frame"),
    ("eidos:filter.high_boost", "frame"),
    ("eidos:filter.sobel", "frame"),
    ("eidos:filter.edges", "frame"),
    ("eidos:filter.laplacian_of_gaussian", "frame"),
    ("eidos:color.to_luma", "frame"),
    ("eidos:geometry.resize", "frame"),
    ("eidos:geometry.rotate", "frame"),
    ("eidos:geometry.flip", "frame"),
    ("eidos:geometry.crop", "frame"),
    ("eidos:mask.threshold", "mask"),
    ("eidos:mask.adaptive_mean_threshold", "mask"),
    ("eidos:mask.adaptive_gaussian_threshold", "mask"),
    ("eidos:mask.bradley_roth_threshold", "mask"),
    ("eidos:mask.sauvola_threshold", "mask"),
    ("eidos:mask.niblack_threshold", "mask"),
    ("eidos:mask.hysteresis_threshold", "mask"),
    ("eidos:mask.otsu_threshold", "mask"),
    ("eidos:mask.triangle_threshold", "mask"),
    ("eidos:motion.frame_difference", "mask"),
    ("eidos:motion.threshold_difference", "mask"),
];

/// Node ids taking a `mask`.
const MASK_NODES: &[&str] = &[
    "eidos:mask.morphology",
    "eidos:mask.skeletonize",
    "eidos:mask.invert",
    "eidos:mask.border_clear",
    "eidos:mask.hole_fill",
    "eidos:mask.majority",
    "eidos:mask.remove_small_noise",
    "eidos:mask.remove_small_holes",
];

/// Node ids taking packed RGB.
const RGB_NODES: &[&str] = &["eidos:color.rgb_to_hsv", "eidos:color.rgb_to_ycbcr"];

/// `frame` -> (`eidos:mask.threshold` ->) `id` -> host `out`.
fn op_graph(
    registry: &PluginRegistry,
    id: &str,
    input: &str,
    output: &str,
) -> daedalus::planner::Graph {
    let port = PortHandle::new;
    let mut builder = registry
        .graph_builder()
        .expect("builder")
        .input_typed::<FrameLease>("frame")
        .expect("frame input")
        .try_node_id(id, "op")
        .expect("op node");
    builder = if input == "mask" {
        builder
            .try_node_id("eidos:mask.threshold", "to_mask")
            .and_then(|builder| builder.try_connect("frame", &port("to_mask", "frame")))
            .and_then(|builder| builder.try_connect(&port("to_mask", "mask"), &port("op", "mask")))
            .expect("mask input")
    } else {
        builder
            .try_connect("frame", &port("op", "frame"))
            .expect("frame input")
    };
    builder
        .try_connect(&port("op", output), "out")
        .expect("output")
        .build()
}

fn run(
    host: &mut daedalus::engine::HostGraph<daedalus::runtime::handler_registry::HandlerRegistry>,
    frame: &Arc<FrameLease>,
) -> Payload {
    host.push_payload("frame", shared_frame_payload(Arc::clone(frame)));
    host.tick().expect("tick");
    host.take_payload("out").expect("output")
}

fn size_of_output(payload: &Payload) -> (u32, u32) {
    if let Some(frame) = payload.get_ref::<FrameLease>() {
        common::size(frame)
    } else if let Some(mask) = payload.get_ref::<Mask>() {
        common::size(mask.mask.as_frame())
    } else {
        panic!("unexpected output {:?}", payload.type_key());
    }
}

#[test]
fn every_op_node_runs_in_a_graph() {
    let registry = common::registry();
    let luma = [Arc::new(luma_scene(0, 1)), Arc::new(luma_scene(3, 2))];
    let rgb = Arc::new(rgb_frame());
    let mut cases: Vec<(&str, &str, &str, &Arc<FrameLease>)> = Vec::new();
    for (id, output) in FRAME_NODES {
        cases.push((id, "frame", output, &luma[1]));
    }
    for id in MASK_NODES {
        cases.push((id, "mask", "mask", &luma[1]));
    }
    for id in RGB_NODES {
        cases.push((id, "frame", "frame", &rgb));
    }
    for (id, input, output, frame) in cases {
        let mut host = common::compile(&registry, op_graph(&registry, id, input, output));
        if *id == *"eidos:motion.frame_difference" || *id == *"eidos:motion.threshold_difference" {
            run(&mut host, &luma[0]);
        }
        let payload = run(&mut host, frame);
        let size = size_of_output(&payload);
        let expected = match id {
            "eidos:geometry.resize" => (640, 480),
            "eidos:geometry.rotate" => (96, 160),
            _ => common::size(frame),
        };
        assert_eq!(size, expected, "{id}");
    }
    assert_eq!(
        FRAME_NODES.len() + MASK_NODES.len() + RGB_NODES.len(),
        registry
            .combined_transport_capabilities()
            .expect("capabilities")
            .nodes()
            .values()
            .filter(|decl| decl.id.0.starts_with("eidos:")
                && !decl.id.0.starts_with("eidos:aruco.")
                && !decl.id.0.starts_with("eidos:detectors."))
            .count(),
        "every op node is covered"
    );
}

fn pixels(frame: &FrameLease) -> Vec<u8> {
    frame.to_visible_vec().expect("pixels")
}

#[test]
fn op_nodes_match_their_ops() {
    let registry = common::registry();
    let frame = Arc::new(luma_scene(0, 1));
    let (width, height) = common::size(&frame);

    // A blur, through a graph and directly.
    let mut host = common::compile(
        &registry,
        op_graph(&registry, "eidos:filter.gaussian_blur", "frame", "frame"),
    );
    let blurred = run(&mut host, &frame);
    let mut expected = LumaFrame::try_from_frame(
        eidos_frame::allocate(eidos_core::FourCc::R8, width, height).expect("frame"),
    )
    .expect("luma");
    eidos_filter::GaussianBlur::new(eidos_filter::BlurConfig {
        radius: GaussianBlurConfig::default().radius,
        border: eidos_filter::BorderMode::Reflect101,
    })
    .apply(eidos_filter::FrameToFrameArgs {
        src: &frame,
        dst: &mut expected,
    })
    .expect("blur");
    assert_eq!(
        pixels(blurred.get_ref::<FrameLease>().expect("frame")),
        pixels(expected.as_frame())
    );

    // Threshold then morphology, through a graph and directly.
    let mut host = common::compile(
        &registry,
        op_graph(&registry, "eidos:mask.morphology", "mask", "mask"),
    );
    let opened = run(&mut host, &frame);
    let mut thresholded: MaskFrame = eidos_frame::allocate_mask(width, height).expect("mask");
    eidos_mask::ThresholdLuma::new(eidos_mask::ThresholdConfig {
        level: ThresholdNodeConfig::default().level,
    })
    .apply(eidos_mask::ThresholdArgs {
        src: &frame,
        dst: &mut thresholded,
    })
    .expect("threshold");
    let mut expected = eidos_frame::allocate_mask(width, height).expect("mask");
    eidos_mask::Morphology::new(eidos_mask::MorphologyConfig {
        op: eidos_mask::MorphologyOp::Open,
        radius: MorphologyNodeConfig::default().radius,
    })
    .apply(eidos_mask::MorphologyArgs {
        src: &thresholded,
        dst: &mut expected,
    })
    .expect("morphology");
    assert_eq!(
        pixels(opened.get_ref::<Mask>().expect("mask").mask.as_frame()),
        pixels(expected.as_frame())
    );
}

#[test]
fn op_masks_feed_the_aruco_quad_search() {
    let registry = common::registry();
    let frame = Arc::new(common::marker_scene(
        eidos_aruco::ArucoDictionaryKind::Aruco4x4_50,
        &[3, 10, 17],
        320,
        200,
        0,
        1,
    ));
    let port = PortHandle::new;
    let graph = registry
        .graph_builder()
        .expect("builder")
        .input_typed::<FrameLease>("frame")
        .expect("frame input")
        .try_node_id("eidos:mask.adaptive_mean_threshold", "threshold")
        .and_then(|builder| builder.try_node_id("eidos:aruco.quads", "quads"))
        .and_then(|builder| builder.try_node_id("eidos:aruco.decode", "decode"))
        .and_then(|builder| builder.try_connect("frame", &port("threshold", "frame")))
        .and_then(|builder| builder.try_connect("frame", &port("decode", "frame")))
        .and_then(|builder| builder.try_connect(&port("threshold", "mask"), &port("quads", "mask")))
        .and_then(|builder| builder.try_connect(&port("quads", "quads"), &port("decode", "quads")))
        .and_then(|builder| builder.try_connect(&port("decode", "detections"), "out"))
        .expect("graph")
        .const_input(
            &port("threshold", "invert"),
            Some(daedalus::data::model::Value::Bool(true)),
        )
        .build();
    let mut host = common::compile(&registry, graph);
    let detections = run(&mut host, &frame);
    let ids: Vec<u32> = detections
        .get_ref::<eidos_daedalus::types::Detections>()
        .expect("detections")
        .detections
        .items
        .iter()
        .map(|detection| detection.id)
        .collect();
    assert_eq!(ids.len(), 3, "{ids:?}");
}

/// Calls a node function `calls` times with one state, keeping the last
/// output alive across each call as a graph would.
macro_rules! warm_allocations {
    ($fn:path, $input:expr, $config:ty, $state:ty) => {{
        let mut state = <$state>::default();
        let config = <$config>::default();
        let mut held = Some($fn($input, config, &mut state).expect(stringify!($fn)));
        for _ in 0..3 {
            held = Some($fn($input, config, &mut state).expect(stringify!($fn)));
        }
        let count = allocations_during(|| {
            for _ in 0..4 {
                held = Some($fn($input, config, &mut state).expect(stringify!($fn)));
            }
        });
        drop(held);
        (stringify!($fn), count)
    }};
}

#[test]
fn op_nodes_allocate_nothing_once_warm() {
    let frame = luma_scene(0, 1);
    let rgb = rgb_frame();
    let mask = threshold_impl(
        &frame,
        ThresholdNodeConfig::default(),
        &mut ThresholdState::default(),
    )
    .expect("mask");
    let counts = [
        warm_allocations!(
            gaussian_blur_impl,
            &frame,
            GaussianBlurConfig,
            GaussianBlurState
        ),
        warm_allocations!(box_blur_impl, &frame, BoxBlurConfig, BoxBlurState),
        warm_allocations!(median_blur_impl, &frame, MedianBlurConfig, MedianBlurState),
        warm_allocations!(bilateral_impl, &frame, BilateralNodeConfig, BilateralState),
        warm_allocations!(
            recursive_gaussian_impl,
            &frame,
            RecursiveGaussianNodeConfig,
            RecursiveGaussianState
        ),
        warm_allocations!(
            speckle_denoise_impl,
            &frame,
            SpeckleDenoiseNodeConfig,
            SpeckleDenoiseState
        ),
        warm_allocations!(
            difference_of_gaussians_impl,
            &frame,
            DifferenceOfGaussiansNodeConfig,
            DifferenceOfGaussiansState
        ),
        warm_allocations!(gamma_impl, &frame, GammaNodeConfig, GammaState),
        warm_allocations!(
            equalize_histogram_impl,
            &frame,
            EqualizeHistogramConfig,
            EqualizeHistogramState
        ),
        warm_allocations!(
            contrast_stretch_impl,
            &frame,
            ContrastStretchNodeConfig,
            ContrastStretchState
        ),
        warm_allocations!(
            min_max_normalize_impl,
            &frame,
            MinMaxNormalizeConfig,
            MinMaxNormalizeState
        ),
        warm_allocations!(clahe_impl, &frame, ClaheNodeConfig, ClaheState),
        warm_allocations!(
            unsharp_mask_impl,
            &frame,
            UnsharpMaskNodeConfig,
            UnsharpMaskState
        ),
        warm_allocations!(high_boost_impl, &frame, HighBoostNodeConfig, HighBoostState),
        warm_allocations!(sobel_impl, &frame, SobelConfig, SobelState),
        warm_allocations!(edges_impl, &frame, EdgesConfig, EdgesState),
        warm_allocations!(
            laplacian_of_gaussian_impl,
            &frame,
            LaplacianOfGaussianNodeConfig,
            LaplacianOfGaussianState
        ),
        warm_allocations!(to_luma_impl, &frame, ToLumaConfig, ToLumaState),
        warm_allocations!(to_luma_impl, &rgb, ToLumaConfig, ToLumaState),
        warm_allocations!(rgb_to_hsv_impl, &rgb, ColorConvertConfig, RgbToHsvState),
        warm_allocations!(rgb_to_ycbcr_impl, &rgb, ColorConvertConfig, RgbToYcbcrState),
        warm_allocations!(resize_impl, &frame, ResizeConfig, ResizeState),
        warm_allocations!(rotate_impl, &frame, RotateConfig, RotateState),
        warm_allocations!(flip_impl, &frame, FlipConfig, FlipState),
        warm_allocations!(crop_impl, &frame, CropConfig, CropState),
        warm_allocations!(threshold_impl, &frame, ThresholdNodeConfig, ThresholdState),
        warm_allocations!(
            adaptive_mean_threshold_impl,
            &frame,
            AdaptiveMeanThresholdNodeConfig,
            AdaptiveMeanThresholdState
        ),
        warm_allocations!(
            adaptive_gaussian_threshold_impl,
            &frame,
            AdaptiveGaussianThresholdNodeConfig,
            AdaptiveGaussianThresholdState
        ),
        warm_allocations!(
            bradley_roth_threshold_impl,
            &frame,
            BradleyRothThresholdNodeConfig,
            BradleyRothThresholdState
        ),
        warm_allocations!(
            sauvola_threshold_impl,
            &frame,
            SauvolaThresholdNodeConfig,
            SauvolaThresholdState
        ),
        warm_allocations!(
            niblack_threshold_impl,
            &frame,
            NiblackThresholdNodeConfig,
            NiblackThresholdState
        ),
        warm_allocations!(
            hysteresis_threshold_impl,
            &frame,
            HysteresisThresholdNodeConfig,
            HysteresisThresholdState
        ),
        warm_allocations!(
            otsu_threshold_impl,
            &frame,
            OtsuThresholdConfig,
            OtsuThresholdState
        ),
        warm_allocations!(
            triangle_threshold_impl,
            &frame,
            TriangleThresholdConfig,
            TriangleThresholdState
        ),
        warm_allocations!(
            frame_difference_impl,
            &frame,
            FrameDifferenceNodeConfig,
            FrameDifferenceState
        ),
        warm_allocations!(
            threshold_difference_impl,
            &frame,
            ThresholdDifferenceNodeConfig,
            ThresholdDifferenceState
        ),
        warm_allocations!(
            morphology_impl,
            &mask,
            MorphologyNodeConfig,
            MorphologyState
        ),
        warm_allocations!(
            skeletonize_impl,
            &mask,
            SkeletonizeNodeConfig,
            SkeletonizeState
        ),
        warm_allocations!(invert_impl, &mask, InvertConfig, InvertState),
        warm_allocations!(
            border_clear_impl,
            &mask,
            BorderClearConfig,
            BorderClearState
        ),
        warm_allocations!(hole_fill_impl, &mask, HoleFillConfig, HoleFillState),
        warm_allocations!(majority_impl, &mask, MajorityConfig, MajorityState),
        warm_allocations!(
            remove_small_noise_impl,
            &mask,
            RemoveSmallNoiseConfig,
            RemoveSmallNoiseState
        ),
        warm_allocations!(
            remove_small_holes_impl,
            &mask,
            RemoveSmallHolesConfig,
            RemoveSmallHolesState
        ),
    ];
    // These ops allocate inside their own `apply` on every call (eidos-filter
    // and eidos-mask, not the node layer): Difference of Gaussians twice,
    // Laplacian of Gaussian, Sauvola and Niblack once. Listed exactly, so a
    // fix in the op crate or a new allocation anywhere fails this test.
    const OP_INTERNAL: &[(&str, u64)] = &[
        ("difference_of_gaussians_impl", 2),
        ("laplacian_of_gaussian_impl", 1),
        ("sauvola_threshold_impl", 1),
        ("niblack_threshold_impl", 1),
    ];
    let unexpected: Vec<_> = counts
        .iter()
        .filter(|(name, count)| {
            let known = OP_INTERNAL
                .iter()
                .find(|(known, _)| known == name)
                .map_or(0, |(_, per_call)| per_call * 4);
            *count != known
        })
        .collect();
    assert!(
        unexpected.is_empty(),
        "allocations per 4 warm calls: {unexpected:?}"
    );
}
