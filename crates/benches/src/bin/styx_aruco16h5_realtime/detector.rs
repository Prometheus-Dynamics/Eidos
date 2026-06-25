use super::*;

pub(super) enum RealtimeDetector {
    FastedgeCurrent(Box<fastedge::LiveFastedgeDetector>),
    Component(Box<component_prefilter::RealtimeComponentPrefilterDetector>),
}

pub(super) struct RealtimeDetectorOutput {
    pub(super) rois: Vec<FrameRoi>,
    pub(super) quads: ArucoQuads,
    pub(super) detections: ArucoDetections,
    pub(super) timing: RealtimeTiming,
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct RealtimeTiming {
    total: Duration,
    mask_prep: Duration,
    ccl_roi_select: Duration,
    roi_quads: Duration,
    decode_post: Duration,
}

impl RealtimeDetector {
    pub(super) fn new(
        profile: DetectorProfile,
        width: usize,
        height: usize,
        dictionary: ArucoDictionaryKind,
    ) -> Result<Self, Box<dyn Error>> {
        match profile {
            DetectorProfile::CurrentNoRescue => Ok(Self::FastedgeCurrent(Box::new(
                fastedge::LiveFastedgeDetector::new_current_reviewed(width, height, dictionary)?,
            ))),
            DetectorProfile::TestedStillFast => Ok(Self::Component(Box::new(
                component_prefilter::RealtimeComponentPrefilterDetector::new_tested_still_fast(
                    width, height, dictionary,
                )?,
            ))),
            DetectorProfile::Universal3000 => Ok(Self::Component(Box::new(
                component_prefilter::RealtimeComponentPrefilterDetector::new(
                    width, height, dictionary,
                )?,
            ))),
        }
    }

    pub(super) fn detect_luma_arc(
        &mut self,
        raw_luma: Arc<[u8]>,
    ) -> Result<RealtimeDetectorOutput, Box<dyn Error>> {
        match self {
            Self::FastedgeCurrent(detector) => {
                let output = detector.detect_luma_arc(raw_luma)?;
                Ok(RealtimeDetectorOutput {
                    rois: output.rois.to_vec(),
                    quads: output.quads.clone(),
                    detections: output.detections.clone(),
                    timing: output.timing.into(),
                })
            }
            Self::Component(detector) => {
                let output = detector.detect_luma(raw_luma.as_ref())?;
                Ok(RealtimeDetectorOutput {
                    rois: output.rois.to_vec(),
                    quads: output.quads.clone(),
                    detections: output.detections.clone(),
                    timing: output.timing.into(),
                })
            }
        }
    }

    pub(super) fn materialize_threshold_mask(&mut self) -> Result<&MaskFrame, Box<dyn Error>> {
        match self {
            Self::FastedgeCurrent(detector) => detector.materialize_threshold_mask(),
            Self::Component(detector) => detector.materialize_threshold_mask(),
        }
    }
}

impl From<fastedge::LiveFastedgeTiming> for RealtimeTiming {
    fn from(timing: fastedge::LiveFastedgeTiming) -> Self {
        Self {
            total: timing.total,
            mask_prep: timing.mask_prep,
            ccl_roi_select: timing.ccl_roi_select,
            roi_quads: timing.roi_quads,
            decode_post: timing.decode_post,
        }
    }
}

impl From<component_prefilter::RealtimeComponentPrefilterTiming> for RealtimeTiming {
    fn from(timing: component_prefilter::RealtimeComponentPrefilterTiming) -> Self {
        Self {
            total: timing.total,
            mask_prep: timing.mask_prep,
            ccl_roi_select: timing.ccl_roi_select,
            roi_quads: timing.roi_quads,
            decode_post: timing.decode_post,
        }
    }
}

#[derive(Default)]
pub(super) struct TimingStats {
    samples_ns: Vec<u128>,
    mask_ns: Vec<u128>,
    ccl_roi_ns: Vec<u128>,
    roi_quads_ns: Vec<u128>,
    decode_ns: Vec<u128>,
    total_ns: u128,
    total_detections: usize,
    max_detections: usize,
}

impl TimingStats {
    pub(super) fn record(&mut self, timing: RealtimeTiming, detections: usize) {
        let ns = timing.total.as_nanos();
        self.samples_ns.push(ns);
        self.mask_ns.push(timing.mask_prep.as_nanos());
        self.ccl_roi_ns.push(timing.ccl_roi_select.as_nanos());
        self.roi_quads_ns.push(timing.roi_quads.as_nanos());
        self.decode_ns.push(timing.decode_post.as_nanos());
        self.total_ns = self.total_ns.saturating_add(ns);
        self.total_detections = self.total_detections.saturating_add(detections);
        self.max_detections = self.max_detections.max(detections);
    }

    pub(super) fn avg_ms(&self) -> f64 {
        if self.samples_ns.is_empty() {
            0.0
        } else {
            ns_to_ms(self.total_ns / self.samples_ns.len() as u128)
        }
    }

    pub(super) fn print_report(&mut self) {
        self.samples_ns.sort_unstable();
        let frames = self.samples_ns.len();
        if frames == 0 {
            println!("detector_frames=0");
            return;
        }
        println!("detector_frames={frames}");
        println!("total_detections={}", self.total_detections);
        println!(
            "avg_detections_per_frame={:.3}",
            self.total_detections as f64 / frames as f64
        );
        println!("max_detections_per_frame={}", self.max_detections);
        println!("avg_ms={:.4}", self.avg_ms());
        println!("p50_ms={:.4}", percentile_ms(&self.samples_ns, 0.50));
        println!("p90_ms={:.4}", percentile_ms(&self.samples_ns, 0.90));
        println!("p95_ms={:.4}", percentile_ms(&self.samples_ns, 0.95));
        println!("p99_ms={:.4}", percentile_ms(&self.samples_ns, 0.99));
        println!(
            "min_ms={:.4}",
            ns_to_ms(*self.samples_ns.first().unwrap_or(&0))
        );
        println!(
            "max_ms={:.4}",
            ns_to_ms(*self.samples_ns.last().unwrap_or(&0))
        );
        println!();
        println!("stage,avg_ms,p50_ms,p95_ms,p99_ms,max_ms");
        print_stage_report("mask_prep", &mut self.mask_ns);
        print_stage_report("ccl_roi_select", &mut self.ccl_roi_ns);
        print_stage_report("roi_quads", &mut self.roi_quads_ns);
        print_stage_report("decode_post", &mut self.decode_ns);
    }
}

fn print_stage_report(name: &str, values: &mut [u128]) {
    if values.is_empty() {
        return;
    }
    values.sort_unstable();
    let total = values.iter().copied().sum::<u128>();
    let avg = total / values.len() as u128;
    println!(
        "{},{:.4},{:.4},{:.4},{:.4},{:.4}",
        name,
        ns_to_ms(avg),
        percentile_ms(values, 0.50),
        percentile_ms(values, 0.95),
        percentile_ms(values, 0.99),
        ns_to_ms(*values.last().unwrap_or(&0))
    );
}

fn percentile_ms(sorted_ns: &[u128], q: f64) -> f64 {
    if sorted_ns.is_empty() {
        return 0.0;
    }
    let index = ((sorted_ns.len() - 1) as f64 * q).round() as usize;
    ns_to_ms(sorted_ns[index])
}

fn ns_to_ms(ns: u128) -> f64 {
    ns as f64 / 1_000_000.0
}
