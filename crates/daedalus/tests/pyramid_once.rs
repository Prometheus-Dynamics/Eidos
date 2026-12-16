//! Tests for `eidos:pyramid.build` and `eidos:pyramid.from_hardware` (`A10`, `PYRAMID-ONCE`).

mod common;

use common::alloc::{CountingAllocator, allocations_during, exclusive};
use common::{marker_scene, visible_bytes};
use daedalus::layers::graph::GraphBody;
use daedalus::layers::planner::explain::explain_plan;
use daedalus::prelude::{Config, LoadOptions, LoadedHost, node, plan};
use daedalus_cpu::CpuBackend;
use eidos_aruco::ArucoDictionaryKind;
use eidos_core::FrameLease;
use eidos_daedalus::frames::{StyxFrame, read_frame, styx_frame, styx_frame_with_second};
use eidos_daedalus::ids;
use eidos_daedalus::pyramid::{
    FramePyramid, LEVEL_STRIDE_ALIGNMENT, Level1Source, PyramidBuilderState,
    WRONG_HARDWARE_LEVEL_SIZE, pyramid_from_hardware,
};
use eidos_frame::pyramid::box_downscale_luma;

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

fn scene(shift: usize) -> FrameLease {
    marker_scene(
        ArucoDictionaryKind::Aruco4x4_50,
        &[3, 10, 17],
        320,
        200,
        shift,
        1,
    )
}

#[node(
    id = "test:pyramid.read_l1_sum",
    inputs("pyramid"),
    outputs("sum"),
    shareable
)]
fn read_l1_sum(pyramid: &FramePyramid) -> u64 {
    let Some(read) = pyramid.read_level1().expect("level1 read") else {
        return 0;
    };
    let rows = read.frame_ref().luma_rows().expect("luma");
    let mut sum = 0u64;
    for y in 0..rows.len() {
        for &px in rows.row(y).expect("row").data() {
            sum += u64::from(px);
        }
    }
    sum
}

#[node(
    id = "test:pyramid.read_frame_width",
    inputs("frame"),
    outputs("width"),
    shareable
)]
fn read_frame_width(frame: &StyxFrame) -> u32 {
    let read = read_frame(frame).expect("frame read");
    read.frame_ref().luma_rows().expect("luma").row_bytes() as u32
}

#[test]
fn pyramid_build_produces_bit_identical_box2_level1_from_fixed_pool() {
    let _exclusive = exclusive();
    let frame = scene(0);
    let expected = box_downscale_luma(&frame, LEVEL_STRIDE_ALIGNMENT).expect("box2");
    let styx = styx_frame(frame.share()).expect("styx");

    let mut builder = PyramidBuilderState::default();
    let pyramid = builder.build(&styx).expect("build");
    assert_eq!(pyramid.level1_source(), Level1Source::Box2);
    assert_eq!(builder.frames_built(), 1);
    assert_eq!(builder.pool_misses(), 0);
    let level1 = pyramid.trusted_box_level1().expect("box level 1");
    assert_eq!(visible_bytes(level1), visible_bytes(&expected));
}

#[test]
fn pyramid_build_exhausted_pool_is_a_counted_skip_without_allocating() {
    let _exclusive = exclusive();
    let frame_a = scene(0);
    let frame_b = scene(5);
    let styx_a = styx_frame(frame_a.share()).expect("styx a");
    let styx_b = styx_frame(frame_b.share()).expect("styx b");

    let mut builder = PyramidBuilderState::with_pool_slots(1);
    let held = builder.build(&styx_a).expect("warm slot 0");
    assert_eq!(held.level1_source(), Level1Source::Box2);
    assert_eq!(builder.pool_misses(), 0);

    // Pool has only 1 slot and `held` owns it: next build must be a counted
    // skip with zero heap allocations and no blocking.
    let (allocs, skipped) = allocations_during(|| builder.build(&styx_b).expect("skip"));
    assert_eq!(allocs, 0, "pool miss must never allocate");
    assert_eq!(skipped.level1_source(), Level1Source::PoolExhausted);
    assert!(skipped.trusted_box_level1().is_none());
    assert!(skipped.read_level1().expect("read").is_none());
    assert_eq!(builder.pool_misses(), 1);

    // Dropping `held` returns the buffer to the fixed pool; steady-state build
    // succeeds with zero heap allocations.
    drop(held);
    let (allocs, rebuilt) = allocations_during(|| builder.build(&styx_b).expect("rebuilt"));
    assert_eq!(allocs, 0, "steady-state pool acquire must not allocate");
    assert_eq!(rebuilt.level1_source(), Level1Source::Box2);
    assert_eq!(builder.pool_misses(), 1);
    assert_eq!(builder.frames_built(), 2);
}

#[test]
fn pyramid_build_steady_state_allocates_nothing() {
    let _exclusive = exclusive();
    let frames = [scene(0), scene(4), scene(8)];
    let styxes: Vec<_> = frames
        .iter()
        .map(|f| styx_frame(f.share()).expect("styx"))
        .collect();
    let mut builder = PyramidBuilderState::default();
    let warm = builder.build(&styxes[0]).expect("warm");
    drop(warm);
    for styx in styxes.iter().cycle().take(18) {
        let (allocs, pyramid) = allocations_during(|| builder.build(styx).expect("tick"));
        assert_eq!(allocs, 0, "steady-state pyramid build allocated");
        assert_eq!(pyramid.level1_source(), Level1Source::Box2);
        drop(pyramid);
    }
    assert_eq!(builder.pool_misses(), 0);
}

#[test]
fn pyramid_build_node_reports_metrics_and_fans_out_to_multiple_readers() {
    let _exclusive = exclusive();
    let mut registry = common::registry();
    registry.register(&READ_L1_SUM_NODE).expect("register");

    let mut b = common::TestGraph::new();
    b.host_frame_input("frame", false);
    b.host_input("sum1", "u64", false);
    b.host_input("sum2", "u64", false);
    b.add_node(ids::PYRAMID_BUILD, "pyr");
    b.add_node("test:pyramid.read_l1_sum", "r1");
    b.add_node("test:pyramid.read_l1_sum", "r2");
    b.from_host("frame", "pyr", "frame");
    b.connect("pyr", "pyramid", "r1", "pyramid");
    b.connect("pyr", "pyramid", "r2", "pyramid");
    b.to_host("r1", "sum", "sum1");
    b.to_host("r2", "sum", "sum2");

    let body: GraphBody = b.build();
    let planned =
        plan(&body, &registry, &[&CpuBackend], &Config::default()).expect("plan pyramid graph");
    let mut loaded = LoadedHost::load(
        planned,
        LoadOptions {
            node_metrics: true,
            ..LoadOptions::default()
        },
    )
    .expect("load with node_metrics");

    let frame = scene(0);
    let expected_sum: u64 =
        visible_bytes(&box_downscale_luma(&frame, LEVEL_STRIDE_ALIGNMENT).unwrap())
            .into_iter()
            .map(u64::from)
            .sum();
    let styx = styx_frame(frame).expect("styx");

    let host = loaded.host();
    host.feed_foreign("frame", styx.handle()).expect("feed");
    host.step().expect("step");
    let sum1 = host.take_copy::<u64>("sum1").expect("sum1").expect("v1");
    let sum2 = host.take_copy::<u64>("sum2").expect("sum2").expect("v2");
    assert_eq!(sum1, expected_sum);
    assert_eq!(sum2, expected_sum);

    let metrics = loaded.metrics();
    let rows = loaded.metric_rows();
    assert!(
        metrics.iter().any(|m| m.name == "build_ns")
            && metrics.iter().any(|m| m.name == "pool_misses"),
        "expected build_ns and pool_misses metrics: {metrics:?}"
    );
    assert!(
        !rows.is_empty(),
        "expected non-empty metric rows after ticking eidos:pyramid.build"
    );
}

#[test]
fn pyramid_from_hardware_pairs_isp_second_level1_and_validates_size() {
    let _exclusive = exclusive();
    let full = scene(0);
    let half = common::half_level(&full);
    let styx_full = styx_frame(full.share()).expect("full");
    let styx_half = styx_frame(half.share()).expect("half");

    let pyramid = pyramid_from_hardware(&styx_full, Some(&styx_half)).expect("hardware pyramid");
    assert_eq!(pyramid.level1_source(), Level1Source::HardwareIsp);
    assert!(
        pyramid.trusted_box_level1().is_none(),
        "hardware ISP level 1 must be labelled distinctly from box2"
    );
    let read = pyramid.read_level1().expect("read").expect("some");
    let rows = read.frame_ref().luma_rows().expect("luma");
    assert_eq!((rows.row_bytes(), rows.len()), (160, 100));

    // Also adopts Styx P3 `StyxFrame::second()` when `level1` port is omitted.
    let paired =
        styx_frame_with_second(full.share(), Some(styx_half.clone())).expect("paired p3 frame");
    let from_second = pyramid_from_hardware(&paired, None).expect("hardware pyramid from second");
    assert_eq!(from_second.level1_source(), Level1Source::HardwareIsp);

    // Wrong dimensions or absent companion are refused with WRONG_HARDWARE_LEVEL_SIZE.
    let err = pyramid_from_hardware(&styx_full, Some(&styx_full)).unwrap_err();
    assert_eq!(err.reason, WRONG_HARDWARE_LEVEL_SIZE);
    let missing = pyramid_from_hardware(&styx_full, None).unwrap_err();
    assert_eq!(missing.reason, WRONG_HARDWARE_LEVEL_SIZE);
}

#[test]
fn pyramid_build_adopts_styx_p3_second_hardware_companion_without_box2() {
    let _exclusive = exclusive();
    let full = scene(0);
    let half = common::half_level(&full);
    let styx_half = styx_frame(half.share()).expect("half");
    let paired =
        styx_frame_with_second(full.share(), Some(styx_half.clone())).expect("paired p3 frame");

    // 1. Direct builder adopts `second()` with 0 box2 builds, 0 pool misses, and 0 allocs.
    let mut builder = PyramidBuilderState::default();
    let (allocs, pyramid) = allocations_during(|| builder.build(&paired).expect("adopt p3"));
    assert_eq!(
        allocs, 0,
        "adopting P3 hardware companion must not allocate"
    );
    assert_eq!(pyramid.level1_source(), Level1Source::HardwareIsp);
    assert_eq!(builder.hardware_adopted(), 1);
    assert_eq!(builder.frames_built(), 0);
    assert_eq!(builder.pool_misses(), 0);
    let read = pyramid.read_level1().expect("read").expect("level1");
    let rows = read.frame_ref().luma_rows().expect("luma");
    assert_eq!((rows.row_bytes(), rows.len()), (160, 100));

    // 2. Wrong-size `second()` falls back cleanly to pool-backed Box2.
    let wrong_second = styx_frame(full.share()).expect("wrong second");
    let mismatched = styx_frame_with_second(full.share(), Some(wrong_second)).expect("mismatched");
    let fallback = builder.build(&mismatched).expect("fallback box2");
    assert_eq!(fallback.level1_source(), Level1Source::Box2);
    assert_eq!(builder.frames_built(), 1);
    assert_eq!(builder.hardware_adopted(), 1);

    // 3. Planner-inserted `eidos:pyramid.build` in a graph adopts `second()` and
    //    records the `hardware_adopted` metric.
    let mut registry = common::registry();
    registry.register(&READ_L1_SUM_NODE).expect("register");
    let mut b = common::TestGraph::new();
    b.host_frame_input("frame", false);
    b.host_input("sum", "u64", false);
    b.add_node("test:pyramid.read_l1_sum", "r1");
    b.from_host("frame", "r1", "pyramid");
    b.to_host("r1", "sum", "sum");

    let planned =
        plan(&b.build(), &registry, &[&CpuBackend], &Config::default()).expect("plan p3 graph");
    let mut loaded = LoadedHost::load(
        planned,
        LoadOptions {
            node_metrics: true,
            ..LoadOptions::default()
        },
    )
    .expect("load");
    let expected_sum: u64 = visible_bytes(&half).into_iter().map(u64::from).sum();
    let host = loaded.host();
    host.feed_foreign("frame", paired.handle()).expect("feed");
    host.step().expect("step");
    let got_sum = host.take_copy::<u64>("sum").expect("sum").expect("val");
    assert_eq!(got_sum, expected_sum);
    assert!(
        loaded
            .metrics()
            .iter()
            .any(|m| m.name == "hardware_adopted"),
        "expected hardware_adopted metric: {:?}",
        loaded.metrics()
    );
}

#[test]
fn planner_inserts_one_pyramid_build_for_multiple_readers_leaving_frame_readers_direct() {
    let _exclusive = exclusive();
    let mut registry = common::registry();
    registry.register(&READ_FRAME_WIDTH_NODE).expect("register");

    let mut b = common::TestGraph::new();
    b.host_frame_input("frame", false);
    b.host_input("width", "u32", false);
    // Two Eidos pyramid readers (`mask_prep` and `mask_prep_runs`) wired
    // directly to `styx:frame`, plus four direct `styx:frame` readers:
    // `calibration.camera`, `mapping.live_map`, `dense.map`, and the test's.
    b.add_node(ids::MASK_PREP, "mask");
    b.add_node(ids::MASK_PREP_RUNS, "mask_runs");
    b.add_node(ids::CALIBRATION_CAMERA, "calib");
    b.add_node(ids::LIVE_MAP, "map");
    b.add_node(ids::DENSE_MAP, "dense");
    b.add_node("test:pyramid.read_frame_width", "plain");
    b.from_host("frame", "mask", "frame");
    b.from_host("frame", "mask_runs", "frame");
    b.from_host("frame", "calib", "frame");
    b.from_host("frame", "map", "frame");
    b.from_host("frame", "dense", "frame");
    b.connect("map", "pose", "dense", "pose");
    b.from_host("frame", "plain", "frame");
    b.to_host("plain", "width", "width");

    let body: GraphBody = b.build();
    let planned =
        plan(&body, &registry, &[&CpuBackend], &Config::default()).expect("plan multi-reader");
    let explain = explain_plan(&planned);

    let pyramid_adds: Vec<_> = explain
        .added
        .iter()
        .filter(|a| a.id == ids::PYRAMID_BUILD)
        .collect();
    assert_eq!(
        pyramid_adds.len(),
        1,
        "planner must insert exactly one eidos:pyramid.build conversion node; got: {:?}",
        explain.added
    );
    let added = pyramid_adds[0];
    assert_eq!(
        added.readers.len(),
        2,
        "inserted pyramid conversion must fan out to both pyramid readers (and not plain frame readers); got: {:?}",
        added.readers
    );

    // Load and execute one tick to verify runtime execution with the planner-inserted conversion.
    let mut loaded = LoadedHost::load(planned, LoadOptions::default()).expect("load");
    let frame = scene(0);
    let styx = styx_frame(frame).expect("styx");
    let host = loaded.host();
    host.feed_foreign("frame", styx.handle()).expect("feed");
    host.step().expect("step");
    let width = host.take_copy::<u32>("width").expect("take").expect("w");
    assert_eq!(width, 320);
}
