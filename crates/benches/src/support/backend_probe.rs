//! Optional per-cell backend probe for the Myra matrix runner.
//!
//! When enabled, the runner makes one extra untimed call per cell after its
//! samples (and after any heap probe) inside an outer
//! [`eidos_frame::backend_tally`] scope. Operations that note the backend
//! writing their output pixels report it here; operations that note nothing
//! are recorded as `unreported`, never guessed from feature flags.

use std::fmt::Write as _;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use eidos_core::CvBackendKind;
use eidos_frame::backend_tally::{TallySummary, tally_summary};

use super::backend_kind_label;

/// Header of the sidecar CSV written by [`backend_probe_csv`].
pub const BACKEND_PROBE_CSV_HEADER: &str =
    "category,operation,input_format,output_format,eidos_backend,noted_output_pixels";

/// Label for a probe call that noted no output pixels.
pub const BACKEND_PROBE_UNREPORTED: &str = "unreported";

static ENABLED: AtomicBool = AtomicBool::new(false);
static ROWS: Mutex<Vec<BackendProbeRow>> = Mutex::new(Vec::new());

#[derive(Clone, Debug, PartialEq, Eq)]
struct BackendProbeRow {
    cell: [&'static str; 4],
    summary: TallySummary,
}

/// Turns the probe on for this process.
pub fn enable_backend_probe() {
    ENABLED.store(true, Ordering::Relaxed);
}

/// Whether [`enable_backend_probe`] was called.
pub fn backend_probe_enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

/// Runs `call` once inside a backend tally and records the result for
/// `cell` (category, operation, input format, output format).
pub fn probe_cell_backend<T>(cell: [&'static str; 4], call: impl FnOnce() -> T) -> T {
    let (value, summary) = tally_summary(CvBackendKind::Unknown, call);
    ROWS.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .push(BackendProbeRow { cell, summary });
    value
}

/// The sidecar CSV of every probed cell, in probe order.
pub fn backend_probe_csv() -> String {
    let rows = ROWS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut output = String::from(BACKEND_PROBE_CSV_HEADER);
    output.push('\n');
    for row in rows.iter() {
        let backend = if row.summary.pixels == 0 {
            BACKEND_PROBE_UNREPORTED
        } else {
            backend_kind_label(row.summary.backend)
        };
        let [category, operation, input_format, output_format] = row.cell;
        let _ = writeln!(
            output,
            "{category},{operation},{input_format},{output_format},{backend},{}",
            row.summary.pixels
        );
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_noted_backend_and_unreported_calls() {
        probe_cell_backend(["probe_test", "noted", "R8", "R8"], || {
            eidos_frame::backend_tally::note(CvBackendKind::Scalar, 12);
        });
        probe_cell_backend(["probe_test", "silent", "R8", "R8"], || ());
        let csv = backend_probe_csv();
        assert!(csv.starts_with(BACKEND_PROBE_CSV_HEADER));
        assert!(csv.contains("probe_test,noted,R8,R8,scalar,12\n"));
        assert!(csv.contains("probe_test,silent,R8,R8,unreported,0\n"));
    }
}
