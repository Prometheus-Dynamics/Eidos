//! Corner-order stability across frames: whether corner 0 of a tracked tag
//! stays the same physical corner from one frame to the next.
//!
//! A pair is the same id detected exactly once in each of two consecutive
//! frames, with centres closer than [`MAX_CENTRE_JUMP_SIDES`] mean sides.
//! Its shift is the cyclic rotation `k` that best aligns the current corners
//! with the previous ones once both are centred on their centroids
//! (`current[(i + k) % 4]` against `previous[i]`), so the previous corner 0
//! is now corner `k`: 0 when the order is stable, 1 to 3 when it moved. Centring first
//! keeps fast motion from reading as a shift (matching corner 0 to the
//! nearest current corner does, once a tag moves half a side in a frame).

use super::reference::{Corners, centre, distance, mean_side};

/// Largest centre distance between the two detections of a pair, in mean
/// sides of the earlier one; farther apart they are taken for two tags.
pub(crate) const MAX_CENTRE_JUMP_SIDES: f32 = 2.0;

/// Pair and shift counts; `shifts[k]` pairs shifted by `k` corners.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct OrderShifts {
    pub(crate) pairs: usize,
    pub(crate) shifts: [usize; 4],
}

impl OrderShifts {
    /// Pairs whose corner 0 moved.
    pub(crate) fn shifted(&self) -> usize {
        self.shifts[1] + self.shifts[2] + self.shifts[3]
    }
}

impl std::fmt::Display for OrderShifts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "pairs {}  shifted {}  (+1 {}, +2 {}, +3 {})",
            self.pairs,
            self.shifted(),
            self.shifts[1],
            self.shifts[2],
            self.shifts[3]
        )
    }
}

/// The cyclic shift that best aligns `current` with `previous`, both
/// centred on their centroids.
pub(crate) fn cyclic_shift(previous: &Corners, current: &Corners) -> usize {
    let (pc, cc) = (centre(previous), centre(current));
    let cost = |k: usize| -> f32 {
        (0..4)
            .map(|i| {
                let a = current[(i + k) % 4];
                let b = previous[i];
                distance([a[0] - cc[0], a[1] - cc[1]], [b[0] - pc[0], b[1] - pc[1]])
            })
            .sum()
    };
    (0..4)
        .min_by(|&a, &b| cost(a).total_cmp(&cost(b)))
        .unwrap_or(0)
}

/// Pairs up the detections of consecutive frames and counts their shifts.
#[derive(Debug, Default)]
pub(crate) struct OrderTracker {
    previous_frame: Option<usize>,
    previous: Vec<(u32, Corners)>,
    current: Vec<(u32, Corners)>,
    pub(crate) counts: OrderShifts,
}

impl OrderTracker {
    /// Adds frame `frame`'s detections (id and reported corners).
    pub(crate) fn push_frame(
        &mut self,
        frame: usize,
        markers: impl IntoIterator<Item = (u32, Corners)>,
    ) {
        self.current.clear();
        self.current.extend(markers);
        let consecutive = self
            .previous_frame
            .is_some_and(|previous| previous + 1 == frame);
        if consecutive {
            for (id, corners) in &self.current {
                let (Some(previous), Some(_)) =
                    (unique(&self.previous, *id), unique(&self.current, *id))
                else {
                    continue;
                };
                if distance(centre(previous), centre(corners))
                    > MAX_CENTRE_JUMP_SIDES * mean_side(previous)
                {
                    continue;
                }
                self.counts.pairs += 1;
                self.counts.shifts[cyclic_shift(previous, corners)] += 1;
            }
        }
        std::mem::swap(&mut self.previous, &mut self.current);
        self.previous_frame = Some(frame);
    }
}

/// The corners of the only detection of `id`, if there is exactly one.
fn unique(markers: &[(u32, Corners)], id: u32) -> Option<&Corners> {
    let mut found = markers.iter().filter(|(other, _)| *other == id);
    let first = found.next()?;
    found.next().is_none().then_some(&first.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(x: f32, y: f32, side: f32, start: usize) -> Corners {
        let corners = [[x, y], [x + side, y], [x + side, y + side], [x, y + side]];
        [0, 1, 2, 3].map(|i| corners[(start + i) % 4])
    }

    #[test]
    fn shifts_count_corner_zero_moves_between_consecutive_frames() {
        let mut tracker = OrderTracker::default();
        tracker.push_frame(0, [(5, square(100.0, 100.0, 30.0, 0))]);
        // Moved most of a side: still no shift (corner 0 is now nearer the
        // previous position of corner 1, which a nearest-corner match would
        // count as one).
        tracker.push_frame(1, [(5, square(118.0, 100.0, 30.0, 0))]);
        tracker.push_frame(2, [(5, square(118.0, 100.0, 30.0, 1))]);
        tracker.push_frame(3, [(5, square(118.0, 100.0, 30.0, 3))]);
        // Not consecutive with frame 3: no pair.
        tracker.push_frame(5, [(5, square(118.0, 100.0, 30.0, 1))]);
        // Two detections of id 5: ambiguous, no pair; id 6 starts a track.
        tracker.push_frame(
            6,
            [
                (5, square(118.0, 100.0, 30.0, 0)),
                (5, square(300.0, 100.0, 30.0, 0)),
                (6, square(10.0, 10.0, 20.0, 0)),
            ],
        );
        // Id 6 jumps far: a different tag, no pair; id 5 has no unique
        // previous detection.
        tracker.push_frame(
            7,
            [
                (5, square(118.0, 100.0, 30.0, 2)),
                (6, square(400.0, 400.0, 20.0, 2)),
            ],
        );
        tracker.push_frame(8, [(5, square(118.0, 100.0, 30.0, 1))]);
        assert_eq!(
            tracker.counts,
            OrderShifts {
                pairs: 4,
                shifts: [1, 1, 1, 1],
            }
        );
        assert_eq!(tracker.counts.shifted(), 3);
    }

    #[test]
    fn cyclic_shift_follows_rotated_and_moving_tags() {
        let a = square(0.0, 0.0, 10.0, 0);
        for start in 0..4 {
            // Starting `start` corners later puts the old corner 0 at index
            // `4 - start`.
            assert_eq!(
                cyclic_shift(&a, &square(3.0, -4.0, 10.0, start)),
                (4 - start) % 4
            );
        }
    }
}
