# Rejected Performance Experiments

This file records measured experiments that should not be repeated without new
evidence. Entries must include the kept baseline, rejected variant, fixture, and
report paths.

## CCL

### Compact overlap helper extraction

- Status: rejected and reverted.
- Fixture: component-prefilter video fixture, 1280x800, 200 frames, x86.
- Kept baseline: direct-index duplicated overlap scans.
- Rejected variant: shared helper returning overlap count, first label, and scan end.
- Result: CCL worsened from 397.75 us avg to 404.21 us avg.
- Baseline report: `metrics/current/component_prefilter_ccl_direct_index_overlap_x86_1280x800_200f.md`.
- Rejected report: `metrics/current/component_prefilter_ccl_overlap_helper_x86_1280x800_200f.md`.

### Forced inline assignment functions

- Status: rejected and reverted.
- Fixture: component-prefilter video fixture, 1280x800, 200 frames, CM5 NEON.
- Kept baseline: direct-index duplicated overlap scans.
- Rejected variant: `#[inline(always)]` on the compact assignment functions.
- Result: CM5 CCL worsened from 1.14 ms avg / 1.39 ms P95 / 1.67 ms max to
  1.17 ms avg / 1.43 ms P95 / 1.70 ms max.
- Baseline report: `metrics/current/cm5/component_prefilter_ccl_direct_index_overlap_cm5_neon_rerun_1280x800_200f.md`.
- Rejected report: `metrics/current/cm5/component_prefilter_ccl_assign_inline_cm5_neon_1280x800_200f.md`.

### Cold multi-overlap helper extraction

- Status: rejected and reverted.
- Fixture: component-prefilter video fixture, 1280x800, 200 frames, x86.
- Kept baseline: duplicated inline multi-overlap union loop.
- Rejected variant: `#[cold]` helper used only for the multi-overlap union loop,
  leaving zero/single overlap local.
- Result: counts matched, but local estimated total worsened from the recent
  fail-flag baseline at 871.05 us avg to 884.80 us avg. The CCL path did not
  show a useful win, so the variant was not promoted to CM5 timing.
- Baseline report: `metrics/current/component_prefilter_count_compare_failflag_x86_1280x800_200f.md`.
- Rejected report: `metrics/current/component_prefilter_ccl_cold_multi_overlap_x86_1280x800_200f.md`.

### Direct canonical root expansion

- Status: rejected and reverted.
- Fixture: component-prefilter video fixture, 1280x800, 200 frames, x86 with
  `ccl-root-hit-diagnostics`.
- Kept baseline: call `find_label_u16_counted`, which already has an inline
  canonical fast path.
- Rejected variant: duplicate the canonical-parent check directly at the
  single-overlap and first multi-overlap call sites.
- Result: counts matched, but local estimated total worsened to 899.62 us avg.
  The generated helper shape is better than expanding the branch at each call
  site.
- Baseline report: `metrics/current/component_prefilter_root_hits_x86_1280x800_200f.md`.
- Rejected report: `metrics/current/component_prefilter_root_direct_canonical_x86_1280x800_200f.md`.

## ROI Contour

### Foreground-start-only external tracing

- Status: rejected and reverted.
- Fixture: component-prefilter video fixture, 1280x800, 200 frames, x86.
- Kept baseline: Suzuki-Abe external border following with frame-connected
  background marking.
- Rejected variant: foreground-start-only Moore external tracing that skipped
  frame-connected background marking.
- Result: faster local ROI contour timing, but invalid output. The variant
  produced 128 count mismatches; first mismatch was frame 5, `roi_quads`
  baseline 2 versus current 3. Without background connectivity, enclosed
  internal regions can be traced as extra external candidates.
- Baseline report: `metrics/current/component_prefilter_ccl_direct_index_overlap_x86_1280x800_200f.md`.
- Rejected report: `metrics/current/component_prefilter_foreground_external_x86_1280x800_200f.md`.
