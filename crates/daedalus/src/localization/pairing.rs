//! Pair vision sources across ticks without treating an IMU tick as a new frame.
use crate::types::MultiTagPose;

const FALLBACK_NS: u64 = 35_000_000;
const ACTIVE_NS: u64 = 500_000_000;
const HISTORY: usize = 16;

#[derive(Default)]
struct Cadence {
    last_ns: u64,
    steps: [u64; HISTORY],
    len: usize,
    next: usize,
}

impl Cadence {
    fn observe(&mut self, ts: u64) {
        if ts == 0 || ts == self.last_ns {
            return;
        }
        let step = ts.saturating_sub(self.last_ns);
        if ts < self.last_ns || step > ACTIVE_NS {
            self.len = 0;
            self.next = 0;
        } else if self.last_ns != 0 && step >= 500_000 {
            self.steps[self.next] = step;
            self.next = (self.next + 1) % HISTORY;
            self.len = (self.len + 1).min(HISTORY);
        }
        self.last_ns = ts;
    }

    fn window_ns(&self) -> u64 {
        if self.len < 3 {
            return FALLBACK_NS;
        }
        let mut sorted = self.steps;
        let steps = &mut sorted[..self.len];
        steps.sort_unstable();
        // Newest-wins edges can deliver every second frame regularly. Estimate
        // the upper quartile of the delivered intervals, ignoring an isolated
        // drop. Limit the allowance to two ordinary steps even during bursts
        // of stalls. The second shortest step tolerates a single early stamp.
        let period = steps[3 * (self.len - 1) / 4].min(2 * steps[1]);
        period + period / 10
    }
}

pub(super) struct Pairing {
    pub poses: [MultiTagPose; 4],
    cadence: [Cadence; 4],
    pub window_ns: u64,
}

impl Default for Pairing {
    fn default() -> Self {
        Self {
            poses: Default::default(),
            cadence: Default::default(),
            window_ns: FALLBACK_NS,
        }
    }
}

impl Pairing {
    pub fn reset(&mut self) {
        self.cadence = Default::default();
        self.window_ns = FALLBACK_NS;
        for pose in &mut self.poses {
            pose.pose.valid = false;
        }
    }

    pub fn select(
        &mut self,
        inputs: [Option<&MultiTagPose>; 4],
        window_ms: u32,
        rejected: &mut usize,
    ) -> [bool; 4] {
        let mut newest = 0;
        for (i, incoming) in inputs.iter().enumerate() {
            let Some(p) = incoming else { continue };
            newest = newest.max(p.stamp.timestamp_ns);
            // An invalid solve still measures a delivery and clears this camera.
            self.cadence[i].observe(p.stamp.timestamp_ns);
            let held = &mut self.poses[i];
            held.pose.valid = p.pose.valid;
            if p.pose.valid {
                // Copy only the inputs fusion uses. Reuse the tag storage.
                held.stamp = p.stamp;
                held.pose.status = p.pose.status;
                held.pose.reference_from_camera = p.pose.reference_from_camera;
                held.pose.reference_from_rig = p.pose.reference_from_rig;
                held.pose.rms_px = p.pose.rms_px;
                held.pose.inlier_tags = p.pose.inlier_tags;
                held.pose.ambiguity = p.pose.ambiguity;
                held.pose.tags.clone_from(&p.pose.tags);
            }
        }
        if newest != 0 {
            self.window_ns = if window_ms != 0 {
                u64::from(window_ms) * 1_000_000
            } else {
                self.cadence
                    .iter()
                    .filter(|c| c.last_ns != 0 && newest.abs_diff(c.last_ns) <= ACTIVE_NS)
                    .map(Cadence::window_ns)
                    .max()
                    .unwrap_or(FALLBACK_NS)
            };
        }
        std::array::from_fn(|i| {
            let held = &mut self.poses[i];
            if !held.pose.valid {
                return false;
            }
            let ts = held.stamp.timestamp_ns;
            if ts == 0 {
                return inputs[i].is_some();
            }
            if newest == 0 || ts > newest {
                return false;
            }
            if newest - ts > self.window_ns {
                held.pose.valid = false;
                *rejected += usize::from(inputs[i].is_some());
                return false;
            }
            true
        })
    }
}
