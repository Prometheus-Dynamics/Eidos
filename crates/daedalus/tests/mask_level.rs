//! `aruco.mask_prep` and `aruco.mask_prep_runs` take the frame's half-size
//! level as an optional `level` input the host pairs with the frame (Styx
//! `next` frames carry no companions), read it in place, and fall back to
//! the frame itself when it is not fed.

mod common;

use std::sync::Arc;

use common::{TestGraph, compile, half_level, marker_scene, registry, visible_bytes};
use daedalus::layers::value::Owner;
use eidos_aruco::{ArucoDictionaryKind, ArucoMaskPrep, ArucoMaskPrepArgs};
use eidos_aruco::{CompactRunImage, RowRun};
use eidos_core::{FrameLease, FrameLeaseCompat as _};
use eidos_daedalus::aruco::MaskPrepConfig;
use eidos_daedalus::ids;
use eidos_daedalus::types::{Mask, Runs};

fn scene(shift: usize) -> FrameLease {
    marker_scene(
        ArucoDictionaryKind::Aruco4x4_50,
        &[3, 10],
        320,
        200,
        shift,
        1,
    )
}

/// The mask and runs the stage writes on `plane` directly.
fn direct(plane: &FrameLease) -> (Vec<u8>, Vec<RowRun>) {
    let mut prep = ArucoMaskPrep::new(MaskPrepConfig::default().stage_config());
    let rows = plane.visible_rows(0).expect("plane");
    let (width, height) = (
        rows.row(0).expect("row").data().len() as u32,
        rows.len() as u32,
    );
    let mut mask = eidos_frame::allocate_mask(width, height).expect("mask");
    prep.apply(ArucoMaskPrepArgs {
        src: plane.into(),
        dst: &mut mask,
    })
    .expect("mask prep");
    let mut runs = CompactRunImage::new(width, height);
    prep.apply_runs_into(plane.into(), &mut runs).expect("runs");
    (visible_bytes(mask.as_frame()), runs.runs().to_vec())
}

/// One tick of mask prep and runs on `frame`, with `level` fed when given.
fn tick(
    frame: &Arc<FrameLease>,
    level: Option<&Arc<FrameLease>>,
) -> Result<(Arc<Mask>, Arc<Runs>), String> {
    let registry = registry();
    let mut b = TestGraph::new();
    b.host_frame_input("frame", false);
    b.host_frame_input("level", false);
    b.add_node(ids::MASK_PREP, "mask_prep");
    b.add_node(ids::MASK_PREP_RUNS, "runs");
    for node in ["mask_prep", "runs"] {
        b.from_host("frame", node, "frame");
        b.from_host("level", node, "level");
    }
    b.to_host("mask_prep", "mask", "mask");
    b.to_host("runs", "runs", "runs");
    let mut host = compile(&registry, b.build());
    host.host()
        .feed_typed("frame", Arc::clone(frame))
        .expect("feed frame");
    if let Some(level) = level {
        host.host()
            .feed_typed("level", Arc::clone(level))
            .expect("feed level");
    }
    let report = host.step().expect("tick");
    if report.faults != 0 {
        let reasons: Vec<String> = host
            .fault_reports()
            .map(|fault| {
                format!(
                    "{} {}: {}",
                    fault.code,
                    fault.at.unwrap_or("?"),
                    fault.reason()
                )
            })
            .collect();
        return Err(reasons.join("; "));
    }
    Ok((taken(&mut host, "mask"), taken(&mut host, "runs")))
}

/// The value on output `port`, as the node produced it.
fn taken<T: Send + Sync + 'static>(host: &mut daedalus::prelude::LoadedHost, port: &str) -> Arc<T> {
    let value = host.host().take_value(port).expect("take").expect(port);
    let Owner::Typed(payload) = value.owner else {
        panic!("{port} is not a typed value");
    };
    let payload: Arc<dyn core::any::Any + Send + Sync> = payload;
    payload
        .downcast::<T>()
        .unwrap_or_else(|_| panic!("{port} type"))
}

#[test]
fn a_fed_half_level_is_thresholded_not_one_built_from_the_frame() {
    let frame = Arc::new(scene(0));
    // A level that is not the frame's box level, so the output shows which
    // plane was read: the half level of another scene, as an ISP's would be.
    let level = Arc::new(half_level(&scene(5)));
    assert_ne!(
        visible_bytes(&level),
        visible_bytes(&half_level(&frame)),
        "the test level differs from the frame's box level"
    );
    let (mask, runs) = tick(&frame, Some(&level)).expect("tick");
    let (want_mask, want_runs) = direct(&level);
    assert_eq!(visible_bytes(mask.mask.as_frame()), want_mask);
    assert_eq!(runs.runs.runs(), want_runs.as_slice());
    for placement in [mask.placement, runs.placement] {
        assert_eq!(placement.level, 1);
        assert_eq!((placement.width, placement.height), (160, 100));
        assert_eq!((placement.frame_width, placement.frame_height), (320, 200));
    }
}

#[test]
fn without_a_level_the_frame_is_downscaled_as_before() {
    let frame = Arc::new(scene(0));
    let (mask, runs) = tick(&frame, None).expect("tick");
    let (want_mask, want_runs) = direct(&half_level(&frame));
    assert_eq!(visible_bytes(mask.mask.as_frame()), want_mask);
    assert_eq!(runs.runs.runs(), want_runs.as_slice());
    assert_eq!(mask.placement.level, 1);
}

#[test]
fn a_level_that_is_not_half_the_frame_faults() {
    let frame = Arc::new(scene(0));
    let wrong = Arc::new(half_level(&half_level(&frame)));
    let Err(fault) = tick(&frame, Some(&wrong)) else {
        panic!("a quarter level is refused");
    };
    // Both nodes fault, each naming the wrong level.
    let reason = eidos_daedalus::aruco::WRONG_LEVEL_SIZE;
    assert_eq!(fault.matches(reason).count(), 2, "{fault}");
}

/// Two different failures of the same nodes give two different faults: each
/// carries its Eidos error's stable code and its own reason.
#[test]
fn two_failures_give_two_reasons_with_their_codes() {
    let frame = Arc::new(scene(0));
    let wrong = Arc::new(half_level(&half_level(&frame)));
    let Err(wrong_level) = tick(&frame, Some(&wrong)) else {
        panic!("a quarter level is refused");
    };
    // A frame too small to have a half-size level, with none fed.
    let tiny = Arc::new(eidos_frame::allocate(eidos_core::FourCc::GREY, 1, 1).expect("frame"));
    let Err(too_small) = tick(&tiny, None) else {
        panic!("a 1x1 frame has no half-size level");
    };
    let code = eidos_daedalus::faults::INVALID_FRAME_DESCRIPTOR;
    assert_eq!(
        wrong_level,
        two(code, eidos_daedalus::aruco::WRONG_LEVEL_SIZE)
    );
    assert!(too_small.starts_with(&format!("{code} ")), "{too_small}");
    assert_ne!(wrong_level, too_small, "two failures, two reasons");
}

/// The fault text `tick` reports for both nodes failing with `reason`.
fn two(code: u32, reason: &str) -> String {
    format!("{code} mask_prep: {reason}; {code} runs: {reason}")
}
