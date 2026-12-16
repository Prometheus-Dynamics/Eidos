use super::*;

fn square(x: f32, y: f32, side: f32) -> [PointF; 4] {
    [
        PointF { x, y },
        PointF { x: x + side, y },
        PointF {
            x: x + side,
            y: y + side,
        },
        PointF { x, y: y + side },
    ]
}

fn config(every: u32) -> TagTrackerConfig {
    TagTrackerConfig {
        full_search_every: every,
        change_threshold: 0.0,
        ..TagTrackerConfig::DEFAULT
    }
}

#[test]
fn the_schedule_searches_in_full_every_n_frames_and_at_the_start() {
    let mut tracker = TagTracker::new(config(3));
    let mut reasons = Vec::new();
    for _ in 0..7 {
        let plan = tracker.plan_frame(640, 480, None);
        reasons.push(plan.full_search);
        tracker.update(core::iter::empty());
    }
    use FullSearchReason::*;
    assert_eq!(
        reasons,
        [
            Some(Start),
            None,
            None,
            Some(Schedule),
            None,
            None,
            Some(Schedule)
        ]
    );
    // N = 1 (and 0) search every frame.
    for every in [0, 1] {
        let mut tracker = TagTracker::new(config(every));
        for _ in 0..4 {
            assert!(tracker.plan_frame(64, 64, None).full_search.is_some());
            tracker.update(core::iter::empty());
        }
    }
}

#[test]
fn tracked_frames_get_a_window_around_the_constant_velocity_prediction() {
    let mut tracker = TagTracker::new(config(100));
    tracker.plan_frame(640, 480, None);
    tracker.update([(7, square(100.0, 100.0, 20.0))]);
    assert!(tracker.plan_frame(640, 480, None).full_search.is_none());
    tracker.update([(7, square(110.0, 104.0, 20.0))]);
    assert_eq!(tracker.tracks()[0].velocity[0], PointF { x: 10.0, y: 4.0 });

    let plan = tracker.plan_frame(640, 480, None);
    assert!(plan.full_search.is_none());
    let rois = tracker.rois();
    assert_eq!(rois.len(), 1);
    let predicted = tracker.predicted_corners(&tracker.tracks()[0], plan.frame);
    assert_eq!(predicted[0], PointF { x: 120.0, y: 108.0 });
    // Last and predicted corners, grown by 16 + 0.5 * 20 + 0.75 * |(10, 4)|.
    let margin = 16.0 + 10.0 + 0.75 * (116.0f32).sqrt();
    let roi = rois[0];
    assert!((roi.x0 - (110.0 - margin)).abs() < 1e-3, "{roi:?}");
    assert!((roi.y0 - (104.0 - margin)).abs() < 1e-3, "{roi:?}");
    assert!((roi.x1 - (140.0 + margin + 1.0)).abs() < 1e-3, "{roi:?}");
    assert!((roi.y1 - (128.0 + margin + 1.0)).abs() < 1e-3, "{roi:?}");

    // Constant position keeps the window on the last corners.
    let mut still = TagTracker::new(TagTrackerConfig {
        prediction: PredictionMode::ConstantPosition,
        ..config(100)
    });
    still.plan_frame(640, 480, None);
    still.update([(7, square(100.0, 100.0, 20.0))]);
    still.plan_frame(640, 480, None);
    still.update([(7, square(110.0, 104.0, 20.0))]);
    let plan = still.plan_frame(640, 480, None);
    assert_eq!(
        still.predicted_corners(&still.tracks()[0], plan.frame)[0],
        PointF { x: 110.0, y: 104.0 }
    );
}

#[test]
fn windows_are_clipped_to_the_frame() {
    let mut tracker = TagTracker::new(config(100));
    tracker.plan_frame(100, 80, None);
    tracker.update([(1, square(2.0, 70.0, 9.0))]);
    tracker.plan_frame(100, 80, None);
    let roi = tracker.rois()[0];
    assert_eq!((roi.x0, roi.y1), (0.0, 80.0));
    assert!(roi.x1 <= 100.0 && roi.y0 >= 0.0);
}

#[test]
fn a_missed_track_brings_on_a_full_search_and_is_dropped_after_max_missed() {
    let mut tracker = TagTracker::new(TagTrackerConfig {
        max_missed_frames: 1,
        loss_search: LossSearch::NextFrame,
        ..config(100)
    });
    tracker.plan_frame(640, 480, None);
    tracker.update([
        (3, square(50.0, 50.0, 20.0)),
        (4, square(300.0, 50.0, 20.0)),
    ]);
    assert!(tracker.plan_frame(640, 480, None).full_search.is_none());
    let update = tracker.update([(3, square(51.0, 50.0, 20.0))]);
    assert_eq!((update.matched, update.missed, update.dropped), (1, 1, 0));
    assert_eq!(
        tracker.plan_frame(640, 480, None).full_search,
        Some(FullSearchReason::TrackLost)
    );
    let update = tracker.update([(3, square(52.0, 50.0, 20.0))]);
    assert_eq!((update.missed, update.dropped), (1, 1));
    assert_eq!(tracker.tracks().len(), 1);
    assert_eq!(tracker.tracks()[0].id, 3);

    // `Off`: a miss does not change the schedule.
    let mut tracker = TagTracker::new(TagTrackerConfig {
        loss_search: LossSearch::Off,
        ..config(100)
    });
    tracker.plan_frame(640, 480, None);
    tracker.update([(3, square(50.0, 50.0, 20.0))]);
    tracker.plan_frame(640, 480, None);
    tracker.update(core::iter::empty());
    assert!(tracker.plan_frame(640, 480, None).full_search.is_none());
}

#[test]
fn change_cue_and_requests_bring_on_full_searches() {
    let mut tracker = TagTracker::new(TagTrackerConfig {
        change_threshold: 10.0,
        ..config(100)
    });
    tracker.plan_frame(64, 64, None);
    tracker.update(core::iter::empty());
    assert!(tracker.plan_frame(64, 64, Some(9.0)).full_search.is_none());
    tracker.update(core::iter::empty());
    assert_eq!(
        tracker.plan_frame(64, 64, Some(11.0)).full_search,
        Some(FullSearchReason::FrameChange)
    );
    tracker.update(core::iter::empty());
    tracker.request_full_search();
    assert_eq!(
        tracker.plan_frame(64, 64, None).full_search,
        Some(FullSearchReason::Requested)
    );
    tracker.update(core::iter::empty());
    assert!(tracker.plan_frame(64, 64, None).full_search.is_none());
    tracker.reset();
    assert_eq!(
        tracker.plan_frame(64, 64, None).full_search,
        Some(FullSearchReason::Start)
    );
}

#[test]
fn detections_match_the_nearest_track_of_their_id() {
    let mut tracker = TagTracker::new(config(100));
    tracker.plan_frame(640, 480, None);
    tracker.update([
        (5, square(100.0, 100.0, 20.0)),
        (5, square(400.0, 100.0, 20.0)),
    ]);
    let keys: Vec<u64> = tracker.tracks().iter().map(|track| track.key).collect();
    tracker.plan_frame(640, 480, None);
    // Reported in the other order: each still extends its own track.
    let update = tracker.update([
        (5, square(402.0, 101.0, 20.0)),
        (5, square(99.0, 99.0, 20.0)),
    ]);
    assert_eq!((update.matched, update.started), (2, 0));
    let tracks = tracker.tracks();
    assert_eq!(tracks.iter().map(|t| t.key).collect::<Vec<_>>(), keys);
    assert_eq!(tracks[0].corners[0], PointF { x: 99.0, y: 99.0 });
    assert_eq!(tracks[1].corners[0], PointF { x: 402.0, y: 101.0 });
    // Same id far outside every gate: a new track.
    tracker.plan_frame(640, 480, None);
    let update = tracker.update([
        (5, square(98.0, 98.0, 20.0)),
        (5, square(404.0, 102.0, 20.0)),
        (5, square(250.0, 400.0, 20.0)),
    ]);
    assert_eq!((update.matched, update.started), (2, 1));
    assert!(tracker.all_tracks_found([]) == tracker.tracks().is_empty());
}

#[test]
fn the_track_table_is_bounded_and_never_reallocates() {
    let mut tracker = TagTracker::new(TagTrackerConfig {
        max_tracks: 3,
        max_missed_frames: 0,
        ..config(2)
    });
    let capacity = tracker.tracks.capacity();
    for frame in 0..20u32 {
        tracker.plan_frame(640, 480, None);
        let count = (frame % 6) as usize;
        let update =
            tracker.update((0..count).map(|k| (k as u32, square(40.0 * k as f32, 10.0, 20.0))));
        assert!(tracker.tracks().len() <= 3);
        assert_eq!(update.overflow, count.saturating_sub(3));
    }
    assert_eq!(tracker.tracks.capacity(), capacity);
    assert!(tracker.rois.capacity() >= 3);
}

#[test]
fn all_tracks_found_checks_without_changing_state() {
    let mut tracker = TagTracker::new(config(100));
    tracker.plan_frame(640, 480, None);
    tracker.update([
        (1, square(10.0, 10.0, 20.0)),
        (2, square(200.0, 10.0, 20.0)),
    ]);
    tracker.plan_frame(640, 480, None);
    let both = [
        (1, square(11.0, 10.0, 20.0)),
        (2, square(201.0, 10.0, 20.0)),
    ];
    assert!(tracker.all_tracks_found(both));
    assert!(!tracker.all_tracks_found([both[0]]));
    let before = tracker.tracks().to_vec();
    let _ = tracker.all_tracks_found([both[0]]);
    assert_eq!(tracker.tracks(), before.as_slice());
    tracker.escalate_to_full_search(FullSearchReason::TrackLost);
    assert_eq!(
        tracker.plan().full_search,
        Some(FullSearchReason::TrackLost)
    );
    assert!(tracker.rois().is_empty());
}

#[test]
fn the_change_cue_measures_mean_absolute_difference_of_samples() {
    use eidos_core::{
        ColorRange, ColorSpace, FourCc, FrameLease, MediaFormat, Resolution, allocate_host_frame,
    };
    let frame = |value: u8| {
        let format = MediaFormat::new(
            FourCc::GREY,
            Resolution::new(8, 8).expect("size"),
            ColorSpace::Unknown,
            ColorRange::Unknown,
        );
        let mut lease = allocate_host_frame(format, 0, None, None).expect("frame");
        lease
            .write()
            .expect("write")
            .plane(0)
            .expect("plane")
            .data
            .fill(value);
        lease
    };
    fn rows(frame: &FrameLease) -> eidos_frame::LumaRows<'_> {
        eidos_frame::luma_source(frame, eidos_frame::LumaPolicy::PreferNative)
            .expect("source")
            .rows()
            .expect("rows")
    }
    let mut cue = FrameChangeCue::new(4);
    let (a, b) = (frame(10), frame(30));
    assert_eq!(cue.measure(rows(&a)).expect("first"), None);
    assert_eq!(cue.measure(rows(&a)).expect("same"), Some(0.0));
    assert_eq!(cue.measure(rows(&b)).expect("changed"), Some(20.0));
    cue.reset();
    assert_eq!(cue.measure(rows(&a)).expect("after reset"), None);
}

#[test]
fn recovery_widens_missed_tracks_and_escalates_after_k_blind_misses() {
    let mut tracker = TagTracker::new(TagTrackerConfig {
        loss_full_search_after: 2,
        max_missed_frames: 5,
        ..config(100)
    });
    assert_eq!(tracker.config().loss_search, LossSearch::Recover);
    tracker.plan_frame(640, 480, None);
    tracker.update([
        (3, square(100.0, 100.0, 20.0)),
        (4, square(400.0, 100.0, 20.0)),
    ]);
    tracker.plan_frame(640, 480, None);
    let normal = tracker.rois()[0];
    // The tracked pass found 4 only: one widened window, around 3.
    assert_eq!(
        tracker.fill_recovery_rois([(4, square(400.0, 100.0, 20.0))]),
        1
    );
    let widened = tracker.rois()[0];
    assert_eq!(widened.track, 0);
    assert!(widened.x0 < normal.x0 && widened.x1 > normal.x1);
    // Missed once: no full search yet, and the next window stays widened.
    let update = tracker.update([(4, square(400.0, 100.0, 20.0))]);
    assert_eq!(update.missed, 1);
    assert!(tracker.plan_frame(640, 480, None).full_search.is_none());
    let grown = tracker.rois()[0];
    assert!(grown.x1 - grown.x0 > widened.x1 - widened.x0);
    // A miss on an unreadable quad does not count toward the full search.
    tracker.mark_unreadable(0);
    tracker.update([(4, square(400.0, 100.0, 20.0))]);
    assert_eq!(tracker.tracks()[0].blind, 1);
    assert!(tracker.plan_frame(640, 480, None).full_search.is_none());
    // The second blind miss does.
    tracker.update([(4, square(400.0, 100.0, 20.0))]);
    assert_eq!(
        tracker.plan_frame(640, 480, None).full_search,
        Some(FullSearchReason::TrackLost)
    );
    // A miss on a full search counts for nothing.
    tracker.update([(4, square(400.0, 100.0, 20.0))]);
    assert_eq!(tracker.tracks()[0].blind, 2);
    assert!(tracker.plan_frame(640, 480, None).full_search.is_none());
}

#[test]
fn recovery_ends_tracks_leaving_the_frame() {
    let mut tracker = TagTracker::new(config(100));
    tracker.plan_frame(640, 480, None);
    tracker.update([(3, square(600.0, 100.0, 20.0))]);
    tracker.plan_frame(640, 480, None);
    // Moving right 30 px a frame: next prediction is at x 630..650.
    tracker.update([(3, square(630.0, 100.0, 20.0))]);
    tracker.plan_frame(640, 480, None);
    assert!(tracker.leaving_frame(&tracker.tracks()[0]));
    assert_eq!(tracker.fill_recovery_rois([]), 0);
    let update = tracker.update([]);
    assert_eq!((update.left_frame, update.dropped), (1, 1));
    assert!(tracker.tracks().is_empty());
    assert!(tracker.plan_frame(640, 480, None).full_search.is_none());
}

#[test]
fn dormant_tracks_keep_a_bounded_window_and_escalate_once() {
    let mut tracker = TagTracker::new(config(100));
    assert_eq!(tracker.config().max_missed_frames, 12);
    tracker.plan_frame(640, 480, None);
    tracker.update([(3, square(100.0, 100.0, 20.0))]);
    tracker.plan_frame(640, 480, None);
    tracker.update([(3, square(110.0, 100.0, 20.0))]);
    // Missed from here on: one full search (K = 1), then dormant frames.
    tracker.plan_frame(640, 480, None);
    tracker.update(core::iter::empty());
    assert_eq!(
        tracker.plan_frame(640, 480, None).full_search,
        Some(FullSearchReason::TrackLost)
    );
    tracker.update(core::iter::empty());
    let mut widths = Vec::new();
    for _ in 0..8 {
        let plan = tracker.plan_frame(640, 480, None);
        assert!(plan.full_search.is_none(), "{plan:?}");
        let roi = tracker.rois()[0];
        widths.push(roi.x1 - roi.x0);
        tracker.update(core::iter::empty());
    }
    // Widened for the first 3 misses; then the prediction stops 3 frames
    // out, the margin stops growing and the window holds.
    assert!(widths[1] > widths[2], "{widths:?}");
    assert!(widths[2..].windows(2).all(|w| w[0] == w[1]), "{widths:?}");
    assert_eq!(tracker.tracks().len(), 1);
    // The tag back near its last place: found in the dormant window.
    tracker.plan_frame(640, 480, None);
    let update = tracker.update([(3, square(125.0, 104.0, 20.0))]);
    assert_eq!((update.matched, update.started), (1, 0));
}

#[test]
fn a_blind_miss_escalates_only_when_the_frame_moved() {
    let mut tracker = TagTracker::new(TagTrackerConfig {
        change_threshold: 30.0,
        ..config(100)
    });
    assert_eq!(tracker.config().loss_escalation_change, 12.0);
    tracker.plan_frame(640, 480, Some(2.0));
    tracker.update([(3, square(100.0, 100.0, 20.0))]);
    // Missed on a still frame: no full search, the dormant window looks on.
    tracker.plan_frame(640, 480, Some(4.0));
    tracker.update(core::iter::empty());
    assert!(
        tracker
            .plan_frame(640, 480, Some(4.0))
            .full_search
            .is_none()
    );
    // A fresh track missed on a frame that moved: full search next.
    tracker.update([(3, square(100.0, 100.0, 20.0))]);
    tracker.plan_frame(640, 480, Some(15.0));
    tracker.update(core::iter::empty());
    assert_eq!(
        tracker.plan_frame(640, 480, Some(4.0)).full_search,
        Some(FullSearchReason::TrackLost)
    );
}

#[test]
fn full_search_due_predicts_the_plan_without_planning() {
    let mut tracker = TagTracker::new(TagTrackerConfig {
        change_threshold: 10.0,
        ..config(3)
    });
    let changes = [
        None,
        Some(9.0),
        Some(11.0),
        None,
        None,
        Some(30.0),
        None,
        None,
        None,
    ];
    for (step, &change) in changes.iter().cycle().take(40).enumerate() {
        if step == 17 {
            tracker.request_full_search();
        }
        if step == 29 {
            tracker.reset();
        }
        let due = tracker.full_search_due(change);
        let without_change = tracker.full_search_due(None);
        let before = tracker.clone();
        let plan = tracker.plan_frame(64, 64, change);
        assert_eq!(due, plan.full_search.is_some(), "step {step}");
        // Due without the measure means due whatever it is.
        if without_change {
            let mut other = before.clone();
            assert!(
                other.plan_frame(64, 64, Some(0.0)).full_search.is_some(),
                "step {step}"
            );
        }
        tracker.update(core::iter::empty());
    }
}

#[test]
fn discovery_slices_suppresses_implicit_full_searches_but_honors_explicit_request() {
    let mut cfg = TagTrackerConfig::FAST_TRACK;
    cfg.discovery_slices = 6;
    cfg.full_search_every = 4;
    cfg.change_threshold = 10.0;
    cfg.loss_search = LossSearch::NextFrame;
    let mut tracker = TagTracker::new(cfg);

    // Frame 0 (start), scheduled frames, huge frame change, and lost tracks must
    // NEVER trigger an implicit monolithic full search when discovery_slices >= 2.
    let quad = [
        PointF { x: 100.0, y: 100.0 },
        PointF { x: 140.0, y: 100.0 },
        PointF { x: 140.0, y: 140.0 },
        PointF { x: 100.0, y: 140.0 },
    ];
    for frame in 0..20 {
        let change = if frame == 5 { Some(99.0) } else { Some(1.0) };
        assert!(!tracker.full_search_due(change), "frame {frame}");
        let plan = tracker.plan_frame(1280, 960, change);
        assert!(plan.full_search.is_none(), "frame {frame}: {plan:?}");
        if frame < 8 {
            tracker.update([(3u32, quad)]);
        } else {
            // Drop the track — still must not escalate to full search.
            tracker.update(core::iter::empty());
        }
    }

    // Explicit request_full_search() is still honored.
    tracker.request_full_search();
    assert!(tracker.full_search_due(None));
    let plan = tracker.plan_frame(1280, 960, None);
    assert_eq!(plan.full_search, Some(FullSearchReason::Requested));
}

#[test]
fn the_sliced_change_cue_measures_what_the_whole_frame_one_does() {
    use eidos_core::{
        BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FrameLease, FramePool, MediaFormat,
        Resolution, packed_layouts,
    };
    let (width, height) = (37usize, 29usize);
    let format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(width as u32, height as u32).expect("size"),
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let layouts =
        packed_layouts(FourCc::GREY, width as u32, height as u32, None, None).expect("layouts");
    let pool: FramePool<()> = FramePool::host(4, BufferSize::new(width * height, 0)).expect("pool");
    let frame = |seed: u32| {
        let mut lease = pool
            .acquire(FrameEntry::new(0, 0, format, layouts))
            .expect("acquire");
        {
            let mut write = lease.write().expect("write");
            let plane = write.plane(0).expect("plane");
            for (i, value) in plane.data.iter_mut().enumerate() {
                *value = ((i as u32)
                    .wrapping_mul(2_654_435_761)
                    .wrapping_add(seed * 97)
                    >> 24) as u8;
            }
        }
        lease
    };
    fn rows(frame: &FrameLease) -> eidos_frame::LumaRows<'_> {
        eidos_frame::luma_source(frame, eidos_frame::LumaPolicy::PreferNative)
            .expect("source")
            .rows()
            .expect("rows")
    }
    let (mut whole, mut sliced) = (FrameChangeCue::new(4), FrameChangeCue::new(4));
    let mut slices = ChangeCueSlices::default();
    for seed in 0..12u32 {
        let src = frame(seed % 5);
        let expected = whole.measure(rows(&src)).expect("whole");
        sliced.begin_slices(width, height, &mut slices);
        let mut exceeded = false;
        for mark in [0, 3, 4, 9, 9, 20, 28] {
            sliced
                .advance_slices(rows(&src), mark, &mut slices)
                .expect("advance");
            // Once above a threshold, the frame's measure is too.
            exceeded |= sliced.exceeds_so_far(&slices, 30.0);
        }
        // A dropped frame leaves the previous samples alone.
        if seed == 6 {
            sliced.begin_slices(width, height, &mut slices);
            sliced
                .advance_slices(rows(&frame(99)), 20, &mut slices)
                .expect("dropped");
            sliced.begin_slices(width, height, &mut slices);
            sliced
                .advance_slices(rows(&src), 28, &mut slices)
                .expect("again");
        }
        let got = sliced
            .finish_slices(rows(&src), &mut slices)
            .expect("finish");
        assert_eq!(
            got.map(f32::to_bits),
            expected.map(f32::to_bits),
            "frame {seed}"
        );
        if exceeded {
            assert!(got.is_some_and(|change| change > 30.0), "frame {seed}");
        }
    }
}
