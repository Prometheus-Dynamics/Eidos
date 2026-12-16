//! A catalog node's frame input is read in place: the `FrameRef` its op gets
//! (`ValueRef::frame`, the read every catalog node makes of a frame input)
//! points into the frame's own buffer for each kind of frame, so no pixel is
//! copied. Uses the frame read's API, so it does not build on a tree without
//! it (see `plugin_frame_read_catalog.rs` for the fail-before run).

mod common;
mod plugin_frame;

use daedalus::layers::value::Value;
use daedalus_runner::UNSTAMPED;
use eidos_core::catalog::{IoKind, OpInputs};
use eidos_core::{FrameLease, FrameRef};
use eidos_daedalus::catalog::value;
use eidos_daedalus::frames::StyxFrame;
use plugin_frame::{host_meta_lease, relay, unit};

/// The address of `frame`'s first visible pixel, as its op reads it.
fn first_pixel(frame: FrameRef<'_>) -> *const u8 {
    frame.planes()[0].data().as_ptr()
}

/// What a catalog node hands its op for `frame` on a frame input: the
/// address of the first pixel and the plane's bytes.
fn as_the_op_reads_it(frame: &StyxFrame) -> (*const u8, Vec<u8>) {
    let carried = Value::foreign(UNSTAMPED.0, UNSTAMPED.1, frame.handle());
    let read = value(IoKind::Frame, &carried).expect("a frame value");
    let read = read
        .frame()
        .expect("a frame input")
        .expect("readable frame");
    let frames = [Some(read.frame_ref())];
    let inputs = OpInputs::with_frames(&[None], &frames);
    let seen = inputs.frame(0).expect("the op's frame");
    (
        first_pixel(seen),
        seen.luma_rows().expect("rows").as_bytes().to_vec(),
    )
}

fn scene() -> FrameLease {
    common::samples::scene(0, 1)
}

#[test]
fn a_unit_lease_is_read_in_its_own_buffer() {
    let frame = scene();
    let (address, bytes) = as_the_op_reads_it(&unit(&frame));
    assert_eq!(address, first_pixel(FrameRef::from(&frame)));
    assert_eq!(bytes, common::visible_bytes(&frame));
}

#[test]
fn a_host_metadata_lease_is_read_in_its_own_buffer() {
    let frame = scene();
    let (pool, lease) = host_meta_lease(&frame);
    let read = lease.read().expect("readable");
    let own = first_pixel(FrameRef::new(
        lease.entry(),
        read.bytes(),
        lease.memory_kind(),
    ));
    drop(read);
    let value = StyxFrame::from_lease(lease, pool.buffer_size()).expect("frame value");
    let (address, bytes) = as_the_op_reads_it(&value);
    assert_eq!(address, own);
    assert_eq!(bytes, common::visible_bytes(&frame));
}

#[test]
fn another_builds_frame_is_read_in_the_buffer_it_names() {
    let frame = scene();
    let (address, bytes) = as_the_op_reads_it(&relay(unit(&frame)));
    assert_eq!(address, first_pixel(FrameRef::from(&frame)));
    assert_eq!(bytes, common::visible_bytes(&frame));
}

/// Without a frame of its own at an index, `OpInputs::frame` views the
/// `FrameLease` value there in place.
#[test]
fn a_lease_value_is_viewed_in_place() {
    let frame = scene();
    let values = [Some(&frame as &dyn std::any::Any)];
    let seen = OpInputs::new(&values).frame(0).expect("frame");
    assert_eq!(first_pixel(seen), first_pixel(FrameRef::from(&frame)));
    assert!(OpInputs::new(&[None]).frame(0).is_err());
    assert!(
        OpInputs::new(&[None])
            .optional_frame(0)
            .expect("optional")
            .is_none()
    );
    let not_a_frame = [Some(&1u8 as &dyn std::any::Any)];
    assert!(OpInputs::new(&not_a_frame).frame(0).is_err());
}

/// `detectors.aruco` and `detectors.aruco_tracked` have hand-written nodes,
/// so no generated node runs their catalog ops: they are run here as a
/// catalog node runs an op, on each kind of frame read with `read_frame`,
/// and find the scene's markers alike on all three.
#[test]
fn the_detector_catalog_ops_read_every_kind_of_frame() {
    use eidos_aruco::ArucoDetections;
    use eidos_core::catalog::OpOutputs;
    use eidos_daedalus::frames::read_frame;

    let frames: Vec<FrameLease> = (0..3)
        .map(|shift| {
            common::marker_scene(
                eidos_aruco::ArucoDictionaryKind::Aruco4x4_50,
                &[3, 10, 17],
                320,
                200,
                4 * shift,
                1 + shift as u64,
            )
        })
        .collect();
    for name in ["detectors.aruco", "detectors.aruco_tracked"] {
        let descriptor = eidos_daedalus::catalog::descriptor(name).expect("descriptor");
        let mut reports = Vec::new();
        for (index, kind) in plugin_frame::KINDS.iter().enumerate() {
            let mut op = descriptor.instantiate_default().expect("op");
            let mut report = Vec::new();
            for frame in &frames {
                let value = plugin_frame::kinds(frame)[index].1.clone();
                let read = read_frame(&value).expect("readable frame");
                let views = [Some(read.frame_ref())];
                let mut detections = ArucoDetections::default();
                op.apply(
                    &OpInputs::with_frames(&[None], &views),
                    &mut OpOutputs::new(&mut [&mut detections as &mut dyn std::any::Any]),
                )
                .unwrap_or_else(|err| panic!("{name} on {kind}: {err}"));
                report.push(detections.items);
            }
            if index == 0 {
                assert!(
                    report.iter().all(|items| items.len() == 3),
                    "{name}: lease<()> finds the three markers in every frame: {report:?}"
                );
            }
            reports.push(report);
        }
        for (kind, report) in plugin_frame::KINDS.iter().zip(&reports).skip(1) {
            assert_eq!(
                report, &reports[0],
                "{name}: {kind} finds what lease<()> finds"
            );
        }
    }
}
