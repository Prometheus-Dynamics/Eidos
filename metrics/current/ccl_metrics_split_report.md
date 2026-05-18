# CCL Metrics Split Report

## Issue

`eidos-benches` enables `eidos-mask/metrics`. The CCL substage diagnostic pass had `Instant::now()` calls inside the per-run hot loop under the broad `metrics` feature, so normal benchmark runs were measuring thousands of timer calls per frame.

## Fix

Moved per-run CCL substage timers behind `eidos-mask/ccl-substage-timing`. Normal `metrics` builds still report total CCL scan/finalize timing, but the expensive row-scan/run-emit/overlap/component-stat timers stay zero unless the diagnostic feature is explicitly enabled.

## Corrected Timings

Input: `recording_7d7ca24f`, 200 predecoded `1280x800` gray frames.

| Target | Path | CCL Avg | Scan Avg | Finalize Avg | ROI total Avg | Scratch Avg |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| x86 | run-length | 456.48 us | 434.85 us | 21.11 us | 4.12 ms | 205,469 B |
| x86 | exact 4-band prototype | 593.88 us | 449.49 us | 143.22 us | 4.17 ms | 339,367 B |
| CM5 NEON | run-length | 1.28 ms | 1.24 ms | 39.75 us | 10.84 ms | 205,469 B |
| CM5 NEON | exact 4-band prototype | 1.65 ms | 1.35 ms | 287.40 us | 10.93 ms | 339,367 B |

## Decision

Run-length remains the correct default. The exact banded CCL prototype is useful for future rayon/band work, but it is slower in single-thread mode because the boundary/final merge cost is larger than the scan benefit.

The attempted NEON scalar bit-compression mask pack was also rejected. It measured worse on CM5 than the existing compare-and-weight mask pack, matching the earlier `ccl_neon_mask_pack_report.md` finding.

This means the earlier multi-millisecond CCL reports should not be used as performance evidence. They were diagnostic-instrumentation measurements, not production-path measurements.

## Reports

- x86 run-length: `metrics/current/ccl_metrics_split_run_length_x86_1280x800_200f.md`
- x86 banded: `metrics/current/ccl_metrics_split_banded4_x86_1280x800_200f.md`
- CM5 run-length: `metrics/current/cm5/ccl_metrics_split_run_length_cm5_1280x800_200f.md`
- CM5 banded: `metrics/current/cm5/ccl_metrics_split_banded4_cm5_1280x800_200f.md`
