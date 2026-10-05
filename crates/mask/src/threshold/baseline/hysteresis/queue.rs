use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub(crate) trait HysteresisQueue {
    fn queue_len(&self) -> usize;
    fn queue_index(&self, index: usize) -> usize;
    fn push_index(&mut self, index: usize);
    fn clear_queue(&mut self);
}

#[derive(Clone, Copy)]
pub(crate) struct HysteresisShape {
    pub(crate) width: usize,
    pub(crate) height: usize,
}

#[derive(Clone, Copy)]
pub(crate) struct StridedHysteresisShape {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) stride: usize,
}

impl StridedHysteresisShape {
    #[inline]
    pub(crate) fn new(shape: HysteresisShape, stride: usize) -> Self {
        Self {
            width: shape.width,
            height: shape.height,
            stride,
        }
    }
}

#[derive(Default)]
pub(crate) struct HysteresisQueueStats {
    pub(crate) queued_promotions: usize,
    pub(crate) queue_high_water: usize,
}

impl HysteresisQueueStats {
    #[inline]
    fn record_queue_len(&mut self, queue_len: usize) {
        self.queue_high_water = self.queue_high_water.max(queue_len);
    }

    #[inline]
    fn record_drain<Q: HysteresisQueue>(&mut self, queue: &Q) {
        let queue_len = queue.queue_len();
        self.record_queue_len(queue_len);
        self.queued_promotions = self.queued_promotions.saturating_add(queue_len);
    }
}

impl HysteresisQueue for Vec<u16> {
    #[inline(always)]
    fn queue_len(&self) -> usize {
        self.len()
    }

    #[inline(always)]
    fn queue_index(&self, index: usize) -> usize {
        self[index] as usize
    }

    #[inline(always)]
    fn push_index(&mut self, index: usize) {
        self.push(index as u16);
    }

    #[inline(always)]
    fn clear_queue(&mut self) {
        self.clear();
    }
}

impl HysteresisQueue for Vec<u32> {
    #[inline(always)]
    fn queue_len(&self) -> usize {
        self.len()
    }

    #[inline(always)]
    fn queue_index(&self, index: usize) -> usize {
        self[index] as usize
    }

    #[inline(always)]
    fn push_index(&mut self, index: usize) {
        self.push(index as u32);
    }

    #[inline(always)]
    fn clear_queue(&mut self) {
        self.clear();
    }
}

#[inline]
pub(crate) fn drain_hysteresis_queue_contiguous_scan_if_large<Q: HysteresisQueue>(
    state: &mut [u8],
    queue: &mut Q,
    shape: HysteresisShape,
    scan_index: usize,
    stats: &mut HysteresisQueueStats,
) {
    if queue.queue_len() >= 4096 {
        drain_hysteresis_queue_contiguous_scan(state, queue, shape, scan_index, stats);
    }
}

pub(crate) fn drain_hysteresis_queue_contiguous<Q: HysteresisQueue>(
    state: &mut [u8],
    queue: &mut Q,
    shape: HysteresisShape,
    stats: &mut HysteresisQueueStats,
) {
    let mut head = 0usize;
    while head < queue.queue_len() {
        stats.record_queue_len(queue.queue_len());
        let index = queue.queue_index(head);
        head += 1;
        let x = index % shape.width;
        let y = index / shape.width;
        promote_weak_hysteresis_neighbors_contiguous(state, queue, shape.width, shape.height, x, y);
    }
    stats.record_drain(queue);
    queue.clear_queue();
}

pub(crate) fn drain_hysteresis_queue_contiguous_scan<Q: HysteresisQueue>(
    state: &mut [u8],
    queue: &mut Q,
    shape: HysteresisShape,
    scan_index: usize,
    stats: &mut HysteresisQueueStats,
) {
    let mut head = 0usize;
    while head < queue.queue_len() {
        stats.record_queue_len(queue.queue_len());
        let index = queue.queue_index(head);
        head += 1;
        let x = index % shape.width;
        let y = index / shape.width;
        promote_weak_hysteresis_neighbors_contiguous_scan(
            state,
            queue,
            shape.width,
            shape.height,
            x,
            y,
            index.max(scan_index),
        );
    }
    stats.record_drain(queue);
    queue.clear_queue();
}

#[inline]
pub(crate) fn drain_hysteresis_queue_strided_scan_if_large<Q: HysteresisQueue>(
    state: &mut [u8],
    queue: &mut Q,
    shape: StridedHysteresisShape,
    scan_index: usize,
    stats: &mut HysteresisQueueStats,
) {
    if queue.queue_len() >= 4096 {
        drain_hysteresis_queue_strided_scan(state, queue, shape, scan_index, stats);
    }
}

pub(crate) fn drain_hysteresis_queue_strided_scan<Q: HysteresisQueue>(
    state: &mut [u8],
    queue: &mut Q,
    shape: StridedHysteresisShape,
    scan_index: usize,
    stats: &mut HysteresisQueueStats,
) {
    let mut head = 0usize;
    while head < queue.queue_len() {
        stats.record_queue_len(queue.queue_len());
        let index = queue.queue_index(head);
        head += 1;
        let x = index % shape.width;
        let y = index / shape.width;
        promote_weak_hysteresis_neighbors_strided_scan(
            state,
            queue,
            shape,
            x,
            y,
            index.max(scan_index),
        );
    }
    stats.record_drain(queue);
    queue.clear_queue();
}

pub(crate) fn drain_hysteresis_queue_strided<Q: HysteresisQueue>(
    state: &mut [u8],
    queue: &mut Q,
    shape: StridedHysteresisShape,
    stats: &mut HysteresisQueueStats,
) {
    let mut head = 0usize;
    while head < queue.queue_len() {
        stats.record_queue_len(queue.queue_len());
        let index = queue.queue_index(head);
        head += 1;
        let x = index % shape.width;
        let y = index / shape.width;
        promote_weak_hysteresis_neighbors_strided(state, queue, shape, x, y);
    }
    stats.record_drain(queue);
    queue.clear_queue();
}
