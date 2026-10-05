// Without `std` the tally is one global count (a no_std build has no
// threads): run these tests with `--test-threads=1` in that build
// (scripts/check-nostd.sh does).
use crate::backend_tally::{capture, note, tally, tally_summary};
use eidos_core::CvBackendKind;

#[test]
fn tally_reports_the_backend_that_wrote_most_output_pixels() {
    let ((), backend) = tally(CvBackendKind::ScalarSpecialized, || {
        note(CvBackendKind::X86Avx2, 96);
        note(CvBackendKind::ScalarSpecialized, 4);
    });
    assert_eq!(backend, CvBackendKind::X86Avx2);

    let ((), backend) = tally(CvBackendKind::ScalarSpecialized, || {
        note(CvBackendKind::X86Avx2, 4);
        note(CvBackendKind::ScalarSpecialized, 96);
    });
    assert_eq!(backend, CvBackendKind::ScalarSpecialized);
}

#[test]
fn reused_counts_start_empty() {
    for _ in 0..3 {
        let ((), summary) = tally_summary(CvBackendKind::Scalar, || {
            note(CvBackendKind::PortableSimd, 7);
            let ((), inner) = tally_summary(CvBackendKind::Scalar, || note(CvBackendKind::Neon, 2));
            assert_eq!((inner.backend, inner.pixels), (CvBackendKind::Neon, 2));
        });
        assert_eq!(summary.backend, CvBackendKind::PortableSimd);
        assert_eq!(summary.pixels, 9);
    }
}

#[test]
fn tally_falls_back_when_nothing_is_noted_and_ignores_notes_outside_a_tally() {
    note(CvBackendKind::Neon, 1_000);
    let ((), backend) = tally(CvBackendKind::Scalar, || note(CvBackendKind::Neon, 0));
    assert_eq!(backend, CvBackendKind::Scalar);
}

#[test]
fn nested_tallies_roll_up_into_the_enclosing_call() {
    let (inner, outer) = tally(CvBackendKind::Scalar, || {
        note(CvBackendKind::ScalarSpecialized, 10);
        tally(CvBackendKind::Scalar, || {
            note(CvBackendKind::PortableSimd, 50)
        })
        .1
    });
    assert_eq!(inner, CvBackendKind::PortableSimd);
    assert_eq!(outer, CvBackendKind::PortableSimd);
}

#[test]
fn captured_tally_counts_work_run_on_other_threads() {
    let ((), backend) = tally(CvBackendKind::Scalar, || {
        let context = capture();
        std::thread::scope(|scope| {
            for _ in 0..4 {
                let context = context.clone();
                scope.spawn(move || context.run(|| note(CvBackendKind::X86Sse2, 25)));
            }
        });
    });
    assert_eq!(backend, CvBackendKind::X86Sse2);
}

#[cfg(feature = "rayon")]
#[test]
fn row_execution_carries_the_tally_onto_rayon_workers() {
    use crate::row_execution::{RowExecutionPolicy, for_each_visible_row_mut_with_policy};

    let mut frame = crate::allocate(eidos_core::FourCc::R8, 64, 256).expect("frame");
    let (report, backend) = tally(CvBackendKind::Scalar, || {
        for_each_visible_row_mut_with_policy(&mut frame, 0, RowExecutionPolicy::Rayon, |_, row| {
            note(CvBackendKind::Neon, row.len());
            Ok(())
        })
        .expect("rayon rows")
    });
    assert!(report.used_rayon());
    assert_eq!(backend, CvBackendKind::Neon);
}
