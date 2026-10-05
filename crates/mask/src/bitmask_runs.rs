use crate::run_interval_merge::{
    MergeableLabeledRunAppendArgs, MergeableLabeledRunAppendConfig,
    MergeableLabeledRunAppendScratch, MergeableLabeledRunAppender, MergeableLabeledRunSpan,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BitmaskRunGap {
    None,
    FillOne,
    FillTwo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BitmaskRunEmitConfig {
    pub gap: BitmaskRunGap,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BitmaskRunEmitArgs {
    pub y: usize,
    pub x0: usize,
    pub bits: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BitmaskRunEmitArgs32 {
    pub y: usize,
    pub x0: usize,
    pub bits: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BitmaskRunEmitArgs64 {
    pub y: usize,
    pub x0: usize,
    pub bits: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BitmaskRunEmitReport {
    pub run_count: usize,
    pub pixel_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BitmaskRunEmitScratch;

pub struct BitmaskRunEmitter {
    config: BitmaskRunEmitConfig,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirectLabeledBitmaskRunEmitConfig {
    pub gap: BitmaskRunGap,
    pub merge_gap: usize,
}

pub type DirectLabeledBitmaskRunEmitArgs = BitmaskRunEmitArgs;
pub type DirectLabeledBitmaskRunEmitReport = BitmaskRunEmitReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DirectLabeledBitmaskRunEmitScratch {
    bitmask: BitmaskRunEmitScratch,
    append: MergeableLabeledRunAppendScratch,
}

pub struct DirectLabeledBitmaskRunEmitter {
    config: DirectLabeledBitmaskRunEmitConfig,
}

pub trait LabeledRunSpanEntry: Copy {
    fn new_labeled_run(y: usize, x0: usize, x1: usize, label: usize) -> Self;
}

#[derive(Debug)]
pub struct LabeledRunSpanAppendArgs<'a, R> {
    pub runs: &'a mut Vec<R>,
    pub y: usize,
    pub x0: usize,
    pub x1: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LabeledRunSpanAppendConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LabeledRunSpanAppendReport {
    pub label: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LabeledRunSpanAppendScratch;

pub struct LabeledRunSpanAppender {
    config: LabeledRunSpanAppendConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PendingBitmaskRunState {
    pub valid: bool,
    pub x0: usize,
    pub x1: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PendingBitmaskRunEmitConfig {
    pub fill_gap: BitmaskRunGap,
    pub merge_gap: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PendingBitmaskRunEmitArgs {
    pub y: usize,
    pub x0: usize,
    pub bits: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PendingBitmaskRunEmitArgs32 {
    pub y: usize,
    pub x0: usize,
    pub bits: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PendingBitmaskRunEmitArgs64 {
    pub y: usize,
    pub x0: usize,
    pub bits: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PendingBitmaskRunEmitReport {
    pub source_run_count: usize,
    pub flushed_run_count: usize,
    pub pixel_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PendingBitmaskRunEmitScratch {
    bitmask: BitmaskRunEmitScratch,
}

pub struct PendingBitmaskRunEmitter {
    config: PendingBitmaskRunEmitConfig,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PendingLabeledRunEmitScratch {
    pending: PendingBitmaskRunEmitScratch,
    append: LabeledRunSpanAppendScratch,
}

pub struct PendingLabeledRunEmitter {
    config: PendingBitmaskRunEmitConfig,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PackedBitmaskRunEmitArgs32<'a> {
    pub y: usize,
    pub x0: usize,
    pub bits: u32,
    pub lut: &'a [u64],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PackedBitmaskRunEmitArgs64<'a> {
    pub y: usize,
    pub x0: usize,
    pub bits: u64,
    pub chunks: usize,
    pub lut: &'a [u64],
}

impl BitmaskRunEmitter {
    pub fn new(config: BitmaskRunEmitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> BitmaskRunEmitConfig {
        self.config
    }

    pub fn emit_u16<F>(
        &self,
        args: BitmaskRunEmitArgs,
        _scratch: &mut BitmaskRunEmitScratch,
        mut emit: F,
    ) -> BitmaskRunEmitReport
    where
        F: FnMut(usize, usize, usize),
    {
        let mut bits = match self.config.gap {
            BitmaskRunGap::None => args.bits,
            BitmaskRunGap::FillOne => fill_bitmask16_gap1(args.bits),
            BitmaskRunGap::FillTwo => fill_bitmask16_gap2(args.bits),
        };
        let mut report = BitmaskRunEmitReport::default();
        if bits == 0 {
            return report;
        }
        if bits == 0xffff {
            emit(args.y, args.x0, args.x0 + 16);
            report.run_count = 1;
            report.pixel_count = 16;
            return report;
        }
        while bits != 0 {
            let start = bits.trailing_zeros() as usize;
            let shifted = bits >> start;
            let len = (!shifted).trailing_zeros() as usize;
            let end = (start + len).min(16);
            emit(args.y, args.x0 + start, args.x0 + end);
            report.run_count += 1;
            report.pixel_count += end.saturating_sub(start);
            bits &= bits.wrapping_add(1u16 << start);
        }
        report
    }

    pub fn emit_packed_u16<F>(
        &self,
        y: usize,
        x0: usize,
        mut packed: u64,
        mut emit: F,
    ) -> BitmaskRunEmitReport
    where
        F: FnMut(usize, usize, usize),
    {
        let count = (packed & 0x0f) as usize;
        packed >>= 4;
        let mut report = BitmaskRunEmitReport::default();
        for _ in 0..count {
            let run = packed & 0xff;
            let start = (run & 0x0f) as usize;
            let len = ((run >> 4) as usize) + 1;
            emit(y, x0 + start, x0 + start + len);
            report.run_count += 1;
            report.pixel_count += len;
            packed >>= 8;
        }
        report
    }

    pub fn emit_u32<F>(&self, args: BitmaskRunEmitArgs32, mut emit: F) -> BitmaskRunEmitReport
    where
        F: FnMut(usize, usize, usize),
    {
        let bits = match self.config.gap {
            BitmaskRunGap::None => args.bits,
            BitmaskRunGap::FillOne => fill_bitmask32_gap1(args.bits),
            BitmaskRunGap::FillTwo => fill_bitmask32_gap2(args.bits),
        };
        emit_bits(args.y, args.x0, bits, 32, &mut emit)
    }

    pub fn emit_u64<F>(&self, args: BitmaskRunEmitArgs64, mut emit: F) -> BitmaskRunEmitReport
    where
        F: FnMut(usize, usize, usize),
    {
        let bits = match self.config.gap {
            BitmaskRunGap::None => args.bits,
            BitmaskRunGap::FillOne => fill_bitmask64_gap1(args.bits),
            BitmaskRunGap::FillTwo => fill_bitmask64_gap2(args.bits),
        };
        emit_bits(args.y, args.x0, bits, 64, &mut emit)
    }

    pub fn emit_packed_chunks_u32<F>(
        &self,
        args: PackedBitmaskRunEmitArgs32<'_>,
        mut emit: F,
    ) -> BitmaskRunEmitReport
    where
        F: FnMut(usize, usize, usize),
    {
        emit_packed_chunks(args.y, args.x0, args.bits as u64, 2, args.lut, &mut emit)
    }

    pub fn emit_packed_chunks_u64<F>(
        &self,
        args: PackedBitmaskRunEmitArgs64<'_>,
        mut emit: F,
    ) -> BitmaskRunEmitReport
    where
        F: FnMut(usize, usize, usize),
    {
        emit_packed_chunks(
            args.y,
            args.x0,
            args.bits,
            args.chunks.min(4),
            args.lut,
            &mut emit,
        )
    }
}

impl DirectLabeledBitmaskRunEmitter {
    pub fn new(config: DirectLabeledBitmaskRunEmitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DirectLabeledBitmaskRunEmitConfig {
        self.config
    }

    pub fn emit_u16<R: MergeableLabeledRunSpan>(
        &self,
        runs: &mut Vec<R>,
        args: DirectLabeledBitmaskRunEmitArgs,
        scratch: &mut DirectLabeledBitmaskRunEmitScratch,
    ) -> DirectLabeledBitmaskRunEmitReport {
        BitmaskRunEmitter::new(BitmaskRunEmitConfig {
            gap: self.config.gap,
        })
        .emit_u16(args, &mut scratch.bitmask, |y, x0, x1| {
            append_mergeable_labeled_run(
                runs,
                y,
                x0,
                x1,
                self.config.merge_gap,
                &mut scratch.append,
            );
        })
    }

    pub fn emit_packed_u16<R: MergeableLabeledRunSpan>(
        &self,
        runs: &mut Vec<R>,
        y: usize,
        x0: usize,
        packed: u64,
        scratch: &mut DirectLabeledBitmaskRunEmitScratch,
    ) -> DirectLabeledBitmaskRunEmitReport {
        BitmaskRunEmitter::new(BitmaskRunEmitConfig {
            gap: BitmaskRunGap::None,
        })
        .emit_packed_u16(y, x0, packed, |y, x0, x1| {
            append_mergeable_labeled_run(
                runs,
                y,
                x0,
                x1,
                self.config.merge_gap,
                &mut scratch.append,
            );
        })
    }
}

impl Default for DirectLabeledBitmaskRunEmitter {
    fn default() -> Self {
        Self::new(DirectLabeledBitmaskRunEmitConfig {
            gap: BitmaskRunGap::None,
            merge_gap: 0,
        })
    }
}

impl LabeledRunSpanAppender {
    pub fn new(config: LabeledRunSpanAppendConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> LabeledRunSpanAppendConfig {
        self.config
    }

    pub fn append<R: LabeledRunSpanEntry>(
        &self,
        args: LabeledRunSpanAppendArgs<'_, R>,
        _scratch: &mut LabeledRunSpanAppendScratch,
    ) -> LabeledRunSpanAppendReport {
        let label = args.runs.len();
        args.runs
            .push(R::new_labeled_run(args.y, args.x0, args.x1, label));
        LabeledRunSpanAppendReport { label }
    }
}

impl Default for LabeledRunSpanAppender {
    fn default() -> Self {
        Self::new(LabeledRunSpanAppendConfig)
    }
}

#[inline]
fn append_mergeable_labeled_run<R: MergeableLabeledRunSpan>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    x1: usize,
    merge_gap: usize,
    scratch: &mut MergeableLabeledRunAppendScratch,
) {
    MergeableLabeledRunAppender::new(MergeableLabeledRunAppendConfig { merge_gap })
        .append(MergeableLabeledRunAppendArgs { runs, y, x0, x1 }, scratch);
}

impl PendingBitmaskRunEmitter {
    pub fn new(config: PendingBitmaskRunEmitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> PendingBitmaskRunEmitConfig {
        self.config
    }

    pub fn emit_u16<F>(
        &self,
        args: PendingBitmaskRunEmitArgs,
        state: &mut PendingBitmaskRunState,
        scratch: &mut PendingBitmaskRunEmitScratch,
        mut flush: F,
    ) -> PendingBitmaskRunEmitReport
    where
        F: FnMut(usize, usize, usize),
    {
        let emitter = BitmaskRunEmitter::new(BitmaskRunEmitConfig {
            gap: self.config.fill_gap,
        });
        let mut report = PendingBitmaskRunEmitReport::default();
        let bitmask_report = emitter.emit_u16(
            BitmaskRunEmitArgs {
                y: args.y,
                x0: args.x0,
                bits: args.bits,
            },
            &mut scratch.bitmask,
            |y, x0, x1| {
                report.flushed_run_count += usize::from(push_pending_run(
                    y,
                    x0,
                    x1,
                    self.config.merge_gap,
                    state,
                    &mut flush,
                ));
            },
        );
        report.source_run_count = bitmask_report.run_count;
        report.pixel_count = bitmask_report.pixel_count;
        report
    }

    pub fn flush<F>(&self, y: usize, state: &mut PendingBitmaskRunState, mut flush: F) -> bool
    where
        F: FnMut(usize, usize, usize),
    {
        flush_pending_run(y, state, &mut flush)
    }

    pub fn push_run<F>(
        &self,
        y: usize,
        x0: usize,
        x1: usize,
        state: &mut PendingBitmaskRunState,
        mut flush: F,
    ) -> bool
    where
        F: FnMut(usize, usize, usize),
    {
        push_pending_run(y, x0, x1, self.config.merge_gap, state, &mut flush)
    }

    pub fn emit_packed_u16<F>(
        &self,
        y: usize,
        x0: usize,
        packed: u64,
        state: &mut PendingBitmaskRunState,
        mut flush: F,
    ) -> PendingBitmaskRunEmitReport
    where
        F: FnMut(usize, usize, usize),
    {
        let emitter = BitmaskRunEmitter::new(BitmaskRunEmitConfig {
            gap: BitmaskRunGap::None,
        });
        let mut report = PendingBitmaskRunEmitReport::default();
        let bitmask_report = emitter.emit_packed_u16(y, x0, packed, |y, x0, x1| {
            report.flushed_run_count += usize::from(push_pending_run(
                y,
                x0,
                x1,
                self.config.merge_gap,
                state,
                &mut flush,
            ));
        });
        report.source_run_count = bitmask_report.run_count;
        report.pixel_count = bitmask_report.pixel_count;
        report
    }

    pub fn emit_u32<F>(
        &self,
        args: PendingBitmaskRunEmitArgs32,
        state: &mut PendingBitmaskRunState,
        mut flush: F,
    ) -> PendingBitmaskRunEmitReport
    where
        F: FnMut(usize, usize, usize),
    {
        let emitter = BitmaskRunEmitter::new(BitmaskRunEmitConfig {
            gap: self.config.fill_gap,
        });
        let mut report = PendingBitmaskRunEmitReport::default();
        let bitmask_report = emitter.emit_u32(
            BitmaskRunEmitArgs32 {
                y: args.y,
                x0: args.x0,
                bits: args.bits,
            },
            |y, x0, x1| {
                report.flushed_run_count += usize::from(push_pending_run(
                    y,
                    x0,
                    x1,
                    self.config.merge_gap,
                    state,
                    &mut flush,
                ));
            },
        );
        report.source_run_count = bitmask_report.run_count;
        report.pixel_count = bitmask_report.pixel_count;
        report
    }

    pub fn emit_u64<F>(
        &self,
        args: PendingBitmaskRunEmitArgs64,
        state: &mut PendingBitmaskRunState,
        mut flush: F,
    ) -> PendingBitmaskRunEmitReport
    where
        F: FnMut(usize, usize, usize),
    {
        let emitter = BitmaskRunEmitter::new(BitmaskRunEmitConfig {
            gap: self.config.fill_gap,
        });
        let mut report = PendingBitmaskRunEmitReport::default();
        let bitmask_report = emitter.emit_u64(
            BitmaskRunEmitArgs64 {
                y: args.y,
                x0: args.x0,
                bits: args.bits,
            },
            |y, x0, x1| {
                report.flushed_run_count += usize::from(push_pending_run(
                    y,
                    x0,
                    x1,
                    self.config.merge_gap,
                    state,
                    &mut flush,
                ));
            },
        );
        report.source_run_count = bitmask_report.run_count;
        report.pixel_count = bitmask_report.pixel_count;
        report
    }

    pub fn emit_packed_chunks_u32<F>(
        &self,
        args: PackedBitmaskRunEmitArgs32<'_>,
        state: &mut PendingBitmaskRunState,
        mut flush: F,
    ) -> PendingBitmaskRunEmitReport
    where
        F: FnMut(usize, usize, usize),
    {
        let emitter = BitmaskRunEmitter::new(BitmaskRunEmitConfig {
            gap: BitmaskRunGap::None,
        });
        let mut report = PendingBitmaskRunEmitReport::default();
        let bitmask_report = emitter.emit_packed_chunks_u32(args, |y, x0, x1| {
            report.flushed_run_count += usize::from(push_pending_run(
                y,
                x0,
                x1,
                self.config.merge_gap,
                state,
                &mut flush,
            ));
        });
        report.source_run_count = bitmask_report.run_count;
        report.pixel_count = bitmask_report.pixel_count;
        report
    }

    pub fn emit_packed_chunks_u64<F>(
        &self,
        args: PackedBitmaskRunEmitArgs64<'_>,
        state: &mut PendingBitmaskRunState,
        mut flush: F,
    ) -> PendingBitmaskRunEmitReport
    where
        F: FnMut(usize, usize, usize),
    {
        let emitter = BitmaskRunEmitter::new(BitmaskRunEmitConfig {
            gap: BitmaskRunGap::None,
        });
        let mut report = PendingBitmaskRunEmitReport::default();
        let bitmask_report = emitter.emit_packed_chunks_u64(args, |y, x0, x1| {
            report.flushed_run_count += usize::from(push_pending_run(
                y,
                x0,
                x1,
                self.config.merge_gap,
                state,
                &mut flush,
            ));
        });
        report.source_run_count = bitmask_report.run_count;
        report.pixel_count = bitmask_report.pixel_count;
        report
    }
}

impl PendingLabeledRunEmitter {
    pub fn new(config: PendingBitmaskRunEmitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> PendingBitmaskRunEmitConfig {
        self.config
    }

    pub fn flush<R: LabeledRunSpanEntry>(
        &self,
        runs: &mut Vec<R>,
        y: usize,
        state: &mut PendingBitmaskRunState,
        scratch: &mut PendingLabeledRunEmitScratch,
    ) -> bool {
        PendingBitmaskRunEmitter::new(self.config).flush(y, state, |y, x0, x1| {
            append_labeled_run(runs, y, x0, x1, &mut scratch.append);
        })
    }

    pub fn flush_fields<R: LabeledRunSpanEntry>(
        &self,
        runs: &mut Vec<R>,
        y: usize,
        pending_valid: &mut bool,
        pending_x0: usize,
        pending_x1: usize,
        scratch: &mut PendingLabeledRunEmitScratch,
    ) -> bool {
        let mut state = pending_state_from_fields(*pending_valid, pending_x0, pending_x1);
        let flushed = self.flush(runs, y, &mut state, scratch);
        *pending_valid = state.valid;
        flushed
    }

    pub fn push_run<R: LabeledRunSpanEntry>(
        &self,
        runs: &mut Vec<R>,
        y: usize,
        x0: usize,
        x1: usize,
        state: &mut PendingBitmaskRunState,
        scratch: &mut PendingLabeledRunEmitScratch,
    ) -> bool {
        PendingBitmaskRunEmitter::new(self.config).push_run(y, x0, x1, state, |y, x0, x1| {
            append_labeled_run(runs, y, x0, x1, &mut scratch.append);
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn push_run_fields<R: LabeledRunSpanEntry>(
        &self,
        runs: &mut Vec<R>,
        y: usize,
        x0: usize,
        x1: usize,
        pending_valid: &mut bool,
        pending_x0: &mut usize,
        pending_x1: &mut usize,
        scratch: &mut PendingLabeledRunEmitScratch,
    ) -> bool {
        let mut state = pending_state_from_fields(*pending_valid, *pending_x0, *pending_x1);
        let flushed = self.push_run(runs, y, x0, x1, &mut state, scratch);
        store_pending_state_fields(state, pending_valid, pending_x0, pending_x1);
        flushed
    }

    pub fn emit_u16<R: LabeledRunSpanEntry>(
        &self,
        runs: &mut Vec<R>,
        args: PendingBitmaskRunEmitArgs,
        state: &mut PendingBitmaskRunState,
        scratch: &mut PendingLabeledRunEmitScratch,
    ) -> PendingBitmaskRunEmitReport {
        PendingBitmaskRunEmitter::new(self.config).emit_u16(
            args,
            state,
            &mut scratch.pending,
            |y, x0, x1| append_labeled_run(runs, y, x0, x1, &mut scratch.append),
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn emit_u16_fields<R: LabeledRunSpanEntry>(
        &self,
        runs: &mut Vec<R>,
        args: PendingBitmaskRunEmitArgs,
        pending_valid: &mut bool,
        pending_x0: &mut usize,
        pending_x1: &mut usize,
        scratch: &mut PendingLabeledRunEmitScratch,
    ) -> PendingBitmaskRunEmitReport {
        let mut state = pending_state_from_fields(*pending_valid, *pending_x0, *pending_x1);
        let report = self.emit_u16(runs, args, &mut state, scratch);
        store_pending_state_fields(state, pending_valid, pending_x0, pending_x1);
        report
    }

    pub fn emit_packed_u16<R: LabeledRunSpanEntry>(
        &self,
        runs: &mut Vec<R>,
        y: usize,
        x0: usize,
        packed: u64,
        state: &mut PendingBitmaskRunState,
        scratch: &mut PendingLabeledRunEmitScratch,
    ) -> PendingBitmaskRunEmitReport {
        PendingBitmaskRunEmitter::new(self.config).emit_packed_u16(
            y,
            x0,
            packed,
            state,
            |y, x0, x1| append_labeled_run(runs, y, x0, x1, &mut scratch.append),
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn emit_packed_u16_fields<R: LabeledRunSpanEntry>(
        &self,
        runs: &mut Vec<R>,
        y: usize,
        x0: usize,
        packed: u64,
        pending_valid: &mut bool,
        pending_x0: &mut usize,
        pending_x1: &mut usize,
        scratch: &mut PendingLabeledRunEmitScratch,
    ) -> PendingBitmaskRunEmitReport {
        let mut state = pending_state_from_fields(*pending_valid, *pending_x0, *pending_x1);
        let report = self.emit_packed_u16(runs, y, x0, packed, &mut state, scratch);
        store_pending_state_fields(state, pending_valid, pending_x0, pending_x1);
        report
    }

    pub fn emit_u32<R: LabeledRunSpanEntry>(
        &self,
        runs: &mut Vec<R>,
        args: PendingBitmaskRunEmitArgs32,
        state: &mut PendingBitmaskRunState,
        scratch: &mut PendingLabeledRunEmitScratch,
    ) -> PendingBitmaskRunEmitReport {
        PendingBitmaskRunEmitter::new(self.config).emit_u32(args, state, |y, x0, x1| {
            append_labeled_run(runs, y, x0, x1, &mut scratch.append);
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn emit_u32_fields<R: LabeledRunSpanEntry>(
        &self,
        runs: &mut Vec<R>,
        args: PendingBitmaskRunEmitArgs32,
        pending_valid: &mut bool,
        pending_x0: &mut usize,
        pending_x1: &mut usize,
        scratch: &mut PendingLabeledRunEmitScratch,
    ) -> PendingBitmaskRunEmitReport {
        let mut state = pending_state_from_fields(*pending_valid, *pending_x0, *pending_x1);
        let report = self.emit_u32(runs, args, &mut state, scratch);
        store_pending_state_fields(state, pending_valid, pending_x0, pending_x1);
        report
    }

    pub fn emit_packed_chunks_u32<R: LabeledRunSpanEntry>(
        &self,
        runs: &mut Vec<R>,
        args: PackedBitmaskRunEmitArgs32<'_>,
        state: &mut PendingBitmaskRunState,
        scratch: &mut PendingLabeledRunEmitScratch,
    ) -> PendingBitmaskRunEmitReport {
        PendingBitmaskRunEmitter::new(self.config).emit_packed_chunks_u32(
            args,
            state,
            |y, x0, x1| append_labeled_run(runs, y, x0, x1, &mut scratch.append),
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn emit_packed_chunks_u32_fields<R: LabeledRunSpanEntry>(
        &self,
        runs: &mut Vec<R>,
        args: PackedBitmaskRunEmitArgs32<'_>,
        pending_valid: &mut bool,
        pending_x0: &mut usize,
        pending_x1: &mut usize,
        scratch: &mut PendingLabeledRunEmitScratch,
    ) -> PendingBitmaskRunEmitReport {
        let mut state = pending_state_from_fields(*pending_valid, *pending_x0, *pending_x1);
        let report = self.emit_packed_chunks_u32(runs, args, &mut state, scratch);
        store_pending_state_fields(state, pending_valid, pending_x0, pending_x1);
        report
    }

    pub fn emit_u64<R: LabeledRunSpanEntry>(
        &self,
        runs: &mut Vec<R>,
        args: PendingBitmaskRunEmitArgs64,
        state: &mut PendingBitmaskRunState,
        scratch: &mut PendingLabeledRunEmitScratch,
    ) -> PendingBitmaskRunEmitReport {
        PendingBitmaskRunEmitter::new(self.config).emit_u64(args, state, |y, x0, x1| {
            append_labeled_run(runs, y, x0, x1, &mut scratch.append);
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn emit_u64_fields<R: LabeledRunSpanEntry>(
        &self,
        runs: &mut Vec<R>,
        args: PendingBitmaskRunEmitArgs64,
        pending_valid: &mut bool,
        pending_x0: &mut usize,
        pending_x1: &mut usize,
        scratch: &mut PendingLabeledRunEmitScratch,
    ) -> PendingBitmaskRunEmitReport {
        let mut state = pending_state_from_fields(*pending_valid, *pending_x0, *pending_x1);
        let report = self.emit_u64(runs, args, &mut state, scratch);
        store_pending_state_fields(state, pending_valid, pending_x0, pending_x1);
        report
    }

    pub fn emit_packed_chunks_u64<R: LabeledRunSpanEntry>(
        &self,
        runs: &mut Vec<R>,
        args: PackedBitmaskRunEmitArgs64<'_>,
        state: &mut PendingBitmaskRunState,
        scratch: &mut PendingLabeledRunEmitScratch,
    ) -> PendingBitmaskRunEmitReport {
        PendingBitmaskRunEmitter::new(self.config).emit_packed_chunks_u64(
            args,
            state,
            |y, x0, x1| append_labeled_run(runs, y, x0, x1, &mut scratch.append),
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn emit_packed_chunks_u64_fields<R: LabeledRunSpanEntry>(
        &self,
        runs: &mut Vec<R>,
        args: PackedBitmaskRunEmitArgs64<'_>,
        pending_valid: &mut bool,
        pending_x0: &mut usize,
        pending_x1: &mut usize,
        scratch: &mut PendingLabeledRunEmitScratch,
    ) -> PendingBitmaskRunEmitReport {
        let mut state = pending_state_from_fields(*pending_valid, *pending_x0, *pending_x1);
        let report = self.emit_packed_chunks_u64(runs, args, &mut state, scratch);
        store_pending_state_fields(state, pending_valid, pending_x0, pending_x1);
        report
    }
}

#[inline(always)]
pub fn flush_pending_labeled_run<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    pending_valid: &mut bool,
    pending_x0: usize,
    pending_x1: usize,
) {
    let emitter = PendingLabeledRunEmitter::new(PendingBitmaskRunEmitConfig {
        fill_gap: BitmaskRunGap::None,
        merge_gap: 0,
    });
    let mut scratch = PendingLabeledRunEmitScratch::default();
    emitter.flush_fields(runs, y, pending_valid, pending_x0, pending_x1, &mut scratch);
}

#[inline(always)]
pub fn push_pending_labeled_run_gap1<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    x1: usize,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    push_pending_labeled_run_gap(runs, y, x0, x1, 1, pending_valid, pending_x0, pending_x1);
}

#[inline(always)]
pub fn push_pending_labeled_run_gap2<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    x1: usize,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    push_pending_labeled_run_gap(runs, y, x0, x1, 2, pending_valid, pending_x0, pending_x1);
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn push_pending_labeled_run_gap<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    x1: usize,
    merge_gap: usize,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    let emitter = PendingLabeledRunEmitter::new(PendingBitmaskRunEmitConfig {
        fill_gap: BitmaskRunGap::None,
        merge_gap,
    });
    let mut scratch = PendingLabeledRunEmitScratch::default();
    emitter.push_run_fields(
        runs,
        y,
        x0,
        x1,
        pending_valid,
        pending_x0,
        pending_x1,
        &mut scratch,
    );
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn emit_pending_labeled_bitmask16_runs<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u16,
    fill_gap: BitmaskRunGap,
    merge_gap: usize,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    let emitter = PendingLabeledRunEmitter::new(PendingBitmaskRunEmitConfig {
        fill_gap,
        merge_gap,
    });
    let mut scratch = PendingLabeledRunEmitScratch::default();
    emitter.emit_u16_fields(
        runs,
        PendingBitmaskRunEmitArgs { y, x0, bits },
        pending_valid,
        pending_x0,
        pending_x1,
        &mut scratch,
    );
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn emit_pending_labeled_packed_bitmask16_runs<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    packed: u64,
    merge_gap: usize,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    let emitter = PendingLabeledRunEmitter::new(PendingBitmaskRunEmitConfig {
        fill_gap: BitmaskRunGap::None,
        merge_gap,
    });
    let mut scratch = PendingLabeledRunEmitScratch::default();
    emitter.emit_packed_u16_fields(
        runs,
        y,
        x0,
        packed,
        pending_valid,
        pending_x0,
        pending_x1,
        &mut scratch,
    );
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn emit_pending_labeled_bitmask32_runs<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u32,
    fill_gap: BitmaskRunGap,
    merge_gap: usize,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    let emitter = PendingLabeledRunEmitter::new(PendingBitmaskRunEmitConfig {
        fill_gap,
        merge_gap,
    });
    let mut scratch = PendingLabeledRunEmitScratch::default();
    emitter.emit_u32_fields(
        runs,
        PendingBitmaskRunEmitArgs32 { y, x0, bits },
        pending_valid,
        pending_x0,
        pending_x1,
        &mut scratch,
    );
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn emit_pending_labeled_packed_bitmask32_runs<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u32,
    merge_gap: usize,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
    lut: &[u64],
) {
    let emitter = PendingLabeledRunEmitter::new(PendingBitmaskRunEmitConfig {
        fill_gap: BitmaskRunGap::None,
        merge_gap,
    });
    let mut scratch = PendingLabeledRunEmitScratch::default();
    emitter.emit_packed_chunks_u32_fields(
        runs,
        PackedBitmaskRunEmitArgs32 { y, x0, bits, lut },
        pending_valid,
        pending_x0,
        pending_x1,
        &mut scratch,
    );
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn emit_pending_labeled_bitmask64_runs<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u64,
    fill_gap: BitmaskRunGap,
    merge_gap: usize,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    let emitter = PendingLabeledRunEmitter::new(PendingBitmaskRunEmitConfig {
        fill_gap,
        merge_gap,
    });
    let mut scratch = PendingLabeledRunEmitScratch::default();
    emitter.emit_u64_fields(
        runs,
        PendingBitmaskRunEmitArgs64 { y, x0, bits },
        pending_valid,
        pending_x0,
        pending_x1,
        &mut scratch,
    );
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn emit_pending_labeled_packed_bitmask64_runs<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u64,
    chunks: usize,
    merge_gap: usize,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
    lut: &[u64],
) {
    let emitter = PendingLabeledRunEmitter::new(PendingBitmaskRunEmitConfig {
        fill_gap: BitmaskRunGap::None,
        merge_gap,
    });
    let mut scratch = PendingLabeledRunEmitScratch::default();
    emitter.emit_packed_chunks_u64_fields(
        runs,
        PackedBitmaskRunEmitArgs64 {
            y,
            x0,
            bits,
            chunks,
            lut,
        },
        pending_valid,
        pending_x0,
        pending_x1,
        &mut scratch,
    );
}

#[inline(always)]
pub fn push_pending_labeled_runs_from_bitmask16_gap1<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u16,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    emit_pending_labeled_bitmask16_runs(
        runs,
        y,
        x0,
        bits,
        BitmaskRunGap::FillOne,
        1,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[inline(always)]
pub fn push_pending_labeled_runs_from_filled_bitmask16_gap1<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u16,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    emit_pending_labeled_bitmask16_runs(
        runs,
        y,
        x0,
        bits,
        BitmaskRunGap::None,
        1,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[inline(always)]
pub fn push_pending_labeled_runs_from_bitmask16_gap1_lut<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u16,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
    lut: &[u64],
) {
    emit_pending_labeled_packed_bitmask16_runs(
        runs,
        y,
        x0,
        lut[usize::from(bits)],
        1,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[inline(always)]
pub fn push_pending_labeled_runs_from_filled_bitmask16_gap1_lut<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u16,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
    lut: &[u64],
) {
    if bits == 0 {
        return;
    }
    if bits == 0xffff {
        push_pending_labeled_run_gap1(runs, y, x0, x0 + 16, pending_valid, pending_x0, pending_x1);
        return;
    }
    let packed = lut[usize::from(bits)];
    let count = (packed & 0x0f) as usize;
    if count == 0x0f {
        push_pending_labeled_runs_from_filled_bitmask16_gap1(
            runs,
            y,
            x0,
            bits,
            pending_valid,
            pending_x0,
            pending_x1,
        );
        return;
    }
    emit_pending_labeled_packed_bitmask16_runs(
        runs,
        y,
        x0,
        packed,
        1,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[inline(always)]
pub fn push_pending_labeled_runs_from_bitmask16_gap2<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u16,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    emit_pending_labeled_bitmask16_runs(
        runs,
        y,
        x0,
        bits,
        BitmaskRunGap::FillTwo,
        2,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[inline(always)]
pub fn push_pending_labeled_runs_from_bitmask16_gap2_inner<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u16,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    emit_pending_labeled_bitmask16_runs(
        runs,
        y,
        x0,
        bits,
        BitmaskRunGap::FillTwo,
        1,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[inline(always)]
pub fn push_pending_labeled_runs_from_bitmask16_gap2_inner_lut<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u16,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
    lut: &[u64],
) {
    push_pending_labeled_runs_from_filled_bitmask16_gap1_lut(
        runs,
        y,
        x0,
        fill_bitmask16_gap2(bits),
        pending_valid,
        pending_x0,
        pending_x1,
        lut,
    );
}

#[inline(always)]
pub fn push_pending_labeled_runs_from_bitmask32_gap1<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u32,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    emit_pending_labeled_bitmask32_runs(
        runs,
        y,
        x0,
        bits,
        BitmaskRunGap::FillOne,
        1,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[inline(always)]
pub fn push_pending_labeled_runs_from_filled_bitmask32_gap1<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u32,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    emit_pending_labeled_bitmask32_runs(
        runs,
        y,
        x0,
        bits,
        BitmaskRunGap::None,
        1,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[inline(always)]
pub fn push_pending_labeled_runs_from_bitmask32_gap1_lut<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u32,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
    lut: &[u64],
) {
    emit_pending_labeled_packed_bitmask32_runs(
        runs,
        y,
        x0,
        bits,
        1,
        pending_valid,
        pending_x0,
        pending_x1,
        lut,
    );
}

#[inline(always)]
pub fn push_pending_labeled_runs_from_bitmask32_gap2<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u32,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    emit_pending_labeled_bitmask32_runs(
        runs,
        y,
        x0,
        bits,
        BitmaskRunGap::FillTwo,
        2,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[inline(always)]
pub fn push_pending_labeled_runs_from_bitmask32_gap2_inner<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u32,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    emit_pending_labeled_bitmask32_runs(
        runs,
        y,
        x0,
        bits,
        BitmaskRunGap::FillTwo,
        1,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[inline(always)]
pub fn push_pending_labeled_runs_from_bitmask32_gap2_inner_lut<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u32,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
    lut: &[u64],
) {
    if bits == 0 {
        return;
    }
    if bits == u32::MAX {
        push_pending_labeled_run_gap1(runs, y, x0, x0 + 32, pending_valid, pending_x0, pending_x1);
        return;
    }
    emit_pending_labeled_packed_bitmask32_runs(
        runs,
        y,
        x0,
        fill_bitmask32_gap2(bits),
        1,
        pending_valid,
        pending_x0,
        pending_x1,
        lut,
    );
}

#[inline(always)]
pub fn push_pending_labeled_runs_from_bitmask64_gap1<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u64,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    emit_pending_labeled_bitmask64_runs(
        runs,
        y,
        x0,
        bits,
        BitmaskRunGap::FillOne,
        1,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[inline(always)]
pub fn push_pending_labeled_runs_from_filled_bitmask64_gap1<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u64,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    emit_pending_labeled_bitmask64_runs(
        runs,
        y,
        x0,
        bits,
        BitmaskRunGap::None,
        1,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn push_pending_labeled_runs_from_bitmask64_gap1_lut<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u64,
    chunks: usize,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
    lut: &[u64],
) {
    emit_pending_labeled_packed_bitmask64_runs(
        runs,
        y,
        x0,
        bits,
        chunks,
        1,
        pending_valid,
        pending_x0,
        pending_x1,
        lut,
    );
}

#[inline(always)]
pub fn push_pending_labeled_runs_from_bitmask64_gap2<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u64,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    emit_pending_labeled_bitmask64_runs(
        runs,
        y,
        x0,
        bits,
        BitmaskRunGap::FillTwo,
        2,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[inline(always)]
pub fn push_pending_labeled_runs_from_bitmask64_gap2_inner<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u64,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    emit_pending_labeled_bitmask64_runs(
        runs,
        y,
        x0,
        bits,
        BitmaskRunGap::FillTwo,
        1,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn push_pending_labeled_runs_from_bitmask64_gap2_inner_lut<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u64,
    chunks: usize,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
    lut: &[u64],
) {
    if bits == 0 {
        return;
    }
    if bits == u64::MAX {
        push_pending_labeled_run_gap1(runs, y, x0, x0 + 64, pending_valid, pending_x0, pending_x1);
        return;
    }
    emit_pending_labeled_packed_bitmask64_runs(
        runs,
        y,
        x0,
        fill_bitmask64_gap2(bits),
        chunks,
        1,
        pending_valid,
        pending_x0,
        pending_x1,
        lut,
    );
}

#[inline(always)]
pub fn row_threshold_bitmask32_same_cutoff_row_base(
    gray: &[u8],
    row_base: usize,
    x0: usize,
    cutoff: u8,
) -> u32 {
    let mut scratch = crate::RowThresholdBitmaskWideScratch::default();
    crate::RowThresholdBitmaskWideReader::default()
        .read_same_cutoff_u32(
            crate::RowThresholdBitmask32SameCutoffArgs {
                gray,
                row_base,
                x0,
                cutoff,
            },
            &mut scratch,
        )
        .bits
}

#[inline(always)]
pub fn row_threshold_bitmask32_cutoffs_row_base(
    gray: &[u8],
    row_base: usize,
    x0: usize,
    cutoff0: u8,
    cutoff1: u8,
) -> u32 {
    let mut scratch = crate::RowThresholdBitmaskWideScratch::default();
    crate::RowThresholdBitmaskWideReader::default()
        .read_cutoffs_u32(
            crate::RowThresholdBitmask32CutoffsArgs {
                gray,
                row_base,
                x0,
                cutoff0,
                cutoff1,
            },
            &mut scratch,
        )
        .bits
}

#[inline(always)]
pub fn row_threshold_bitmask64_cutoffs_row_base(
    gray: &[u8],
    row_base: usize,
    x0: usize,
    cutoffs: [u8; 4],
    count: usize,
) -> u64 {
    let mut scratch = crate::RowThresholdBitmaskWideScratch::default();
    crate::RowThresholdBitmaskWideReader::default()
        .read_cutoffs_u64(
            crate::RowThresholdBitmask64CutoffsArgs {
                gray,
                row_base,
                x0,
                cutoffs,
                count,
            },
            &mut scratch,
        )
        .bits
}

#[inline(always)]
pub fn row_threshold_bitmask64_same_cutoff_row_base(
    gray: &[u8],
    row_base: usize,
    x0: usize,
    cutoff: u8,
    count: usize,
) -> u64 {
    let mut scratch = crate::RowThresholdBitmaskWideScratch::default();
    crate::RowThresholdBitmaskWideReader::default()
        .read_same_cutoff_u64(
            crate::RowThresholdBitmask64SameCutoffArgs {
                gray,
                row_base,
                x0,
                cutoff,
                count,
            },
            &mut scratch,
        )
        .bits
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn push_pending_labeled_runs_from_pair_bitmask16_gap1_row_base<R: LabeledRunSpanEntry>(
    gray: &[u8],
    row_base: usize,
    x0: usize,
    y: usize,
    cutoff: u8,
    runs: &mut Vec<R>,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    let bits = row_threshold_bitmask32_same_cutoff_row_base(gray, row_base, x0, cutoff);
    push_pending_labeled_runs_from_bitmask32_gap1(
        runs,
        y,
        x0,
        bits,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn push_pending_labeled_runs_from_pair_bitmask16_gap1_row_base_lut<R: LabeledRunSpanEntry>(
    gray: &[u8],
    row_base: usize,
    x0: usize,
    y: usize,
    cutoff: u8,
    runs: &mut Vec<R>,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
    lut: &[u64],
) {
    let bits = row_threshold_bitmask32_same_cutoff_row_base(gray, row_base, x0, cutoff);
    push_pending_labeled_runs_from_bitmask32_gap1_lut(
        runs,
        y,
        x0,
        bits,
        pending_valid,
        pending_x0,
        pending_x1,
        lut,
    );
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn push_pending_labeled_runs_from_pair_bitmask16_gap2_row_base<R: LabeledRunSpanEntry>(
    gray: &[u8],
    row_base: usize,
    x0: usize,
    y: usize,
    cutoff: u8,
    runs: &mut Vec<R>,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    let bits = row_threshold_bitmask32_same_cutoff_row_base(gray, row_base, x0, cutoff);
    push_pending_labeled_runs_from_bitmask32_gap2(
        runs,
        y,
        x0,
        bits,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn push_pending_labeled_runs_from_pair_bitmask16_gap2_inner_row_base<R: LabeledRunSpanEntry>(
    gray: &[u8],
    row_base: usize,
    x0: usize,
    y: usize,
    cutoff: u8,
    runs: &mut Vec<R>,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    let bits = row_threshold_bitmask32_same_cutoff_row_base(gray, row_base, x0, cutoff);
    push_pending_labeled_runs_from_bitmask32_gap2_inner(
        runs,
        y,
        x0,
        bits,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn push_pending_labeled_runs_from_quad_bitmask16_gap1_row_base_cutoffs<
    R: LabeledRunSpanEntry,
>(
    gray: &[u8],
    row_base: usize,
    x0: usize,
    y: usize,
    cutoffs: [u8; 4],
    count: usize,
    runs: &mut Vec<R>,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    let bits = row_threshold_bitmask64_cutoffs_row_base(gray, row_base, x0, cutoffs, count);
    push_pending_labeled_runs_from_bitmask64_gap1(
        runs,
        y,
        x0,
        bits,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn push_pending_labeled_runs_from_quad_bitmask16_gap1_row_base_cutoffs_lut<
    R: LabeledRunSpanEntry,
>(
    gray: &[u8],
    row_base: usize,
    x0: usize,
    y: usize,
    cutoffs: [u8; 4],
    count: usize,
    runs: &mut Vec<R>,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
    lut: &[u64],
) {
    let bits = row_threshold_bitmask64_cutoffs_row_base(gray, row_base, x0, cutoffs, count);
    push_pending_labeled_runs_from_bitmask64_gap1_lut(
        runs,
        y,
        x0,
        bits,
        count,
        pending_valid,
        pending_x0,
        pending_x1,
        lut,
    );
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn push_pending_labeled_runs_from_quad_bitmask16_gap2_row_base_cutoffs<
    R: LabeledRunSpanEntry,
>(
    gray: &[u8],
    row_base: usize,
    x0: usize,
    y: usize,
    cutoffs: [u8; 4],
    count: usize,
    runs: &mut Vec<R>,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    let bits = row_threshold_bitmask64_cutoffs_row_base(gray, row_base, x0, cutoffs, count);
    push_pending_labeled_runs_from_bitmask64_gap2(
        runs,
        y,
        x0,
        bits,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn push_pending_labeled_runs_from_quad_bitmask16_gap2_inner_row_base_cutoffs<
    R: LabeledRunSpanEntry,
>(
    gray: &[u8],
    row_base: usize,
    x0: usize,
    y: usize,
    cutoffs: [u8; 4],
    count: usize,
    runs: &mut Vec<R>,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    let bits = row_threshold_bitmask64_cutoffs_row_base(gray, row_base, x0, cutoffs, count);
    push_pending_labeled_runs_from_bitmask64_gap2_inner(
        runs,
        y,
        x0,
        bits,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn push_pending_labeled_runs_from_oct_bitmask16_gap2_inner_row_base_cutoffs<
    R: LabeledRunSpanEntry,
>(
    gray: &[u8],
    row_base: usize,
    x0: usize,
    y: usize,
    cutoffs: [u8; 8],
    count: usize,
    runs: &mut Vec<R>,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    let low = row_threshold_bitmask64_cutoffs_row_base(
        gray,
        row_base,
        x0,
        [cutoffs[0], cutoffs[1], cutoffs[2], cutoffs[3]],
        count.min(4),
    );
    push_pending_labeled_runs_from_bitmask64_gap2_inner(
        runs,
        y,
        x0,
        low,
        pending_valid,
        pending_x0,
        pending_x1,
    );
    if count <= 4 {
        return;
    }
    let high_count = count.saturating_sub(4).min(4);
    let high = row_threshold_bitmask64_cutoffs_row_base(
        gray,
        row_base,
        x0 + 64,
        [cutoffs[4], cutoffs[5], cutoffs[6], cutoffs[7]],
        high_count,
    );
    push_pending_labeled_runs_from_bitmask64_gap2_inner(
        runs,
        y,
        x0 + 64,
        high,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn push_pending_labeled_runs_from_pair_bitmask16_gap1_row_base_cutoffs<
    R: LabeledRunSpanEntry,
>(
    gray: &[u8],
    row_base: usize,
    x0: usize,
    y: usize,
    cutoff0: u8,
    cutoff1: u8,
    runs: &mut Vec<R>,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    let bits = row_threshold_bitmask32_cutoffs_row_base(gray, row_base, x0, cutoff0, cutoff1);
    push_pending_labeled_runs_from_bitmask32_gap1(
        runs,
        y,
        x0,
        bits,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn push_pending_labeled_runs_from_pair_bitmask16_gap1_row_base_cutoffs_lut<
    R: LabeledRunSpanEntry,
>(
    gray: &[u8],
    row_base: usize,
    x0: usize,
    y: usize,
    cutoff0: u8,
    cutoff1: u8,
    runs: &mut Vec<R>,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
    lut: &[u64],
) {
    let bits = row_threshold_bitmask32_cutoffs_row_base(gray, row_base, x0, cutoff0, cutoff1);
    push_pending_labeled_runs_from_bitmask32_gap1_lut(
        runs,
        y,
        x0,
        bits,
        pending_valid,
        pending_x0,
        pending_x1,
        lut,
    );
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn push_pending_labeled_runs_from_pair_bitmask16_gap2_row_base_cutoffs<
    R: LabeledRunSpanEntry,
>(
    gray: &[u8],
    row_base: usize,
    x0: usize,
    y: usize,
    cutoff0: u8,
    cutoff1: u8,
    runs: &mut Vec<R>,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    let bits = row_threshold_bitmask32_cutoffs_row_base(gray, row_base, x0, cutoff0, cutoff1);
    push_pending_labeled_runs_from_bitmask32_gap2(
        runs,
        y,
        x0,
        bits,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn push_pending_labeled_runs_from_pair_bitmask16_gap2_inner_row_base_cutoffs<
    R: LabeledRunSpanEntry,
>(
    gray: &[u8],
    row_base: usize,
    x0: usize,
    y: usize,
    cutoff0: u8,
    cutoff1: u8,
    runs: &mut Vec<R>,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    let bits = row_threshold_bitmask32_cutoffs_row_base(gray, row_base, x0, cutoff0, cutoff1);
    push_pending_labeled_runs_from_bitmask32_gap2_inner(
        runs,
        y,
        x0,
        bits,
        pending_valid,
        pending_x0,
        pending_x1,
    );
}

#[inline(always)]
pub fn push_labeled_runs_from_bitmask16<R: MergeableLabeledRunSpan>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u16,
) {
    let emitter = DirectLabeledBitmaskRunEmitter::new(DirectLabeledBitmaskRunEmitConfig {
        gap: BitmaskRunGap::None,
        merge_gap: 0,
    });
    let mut scratch = DirectLabeledBitmaskRunEmitScratch::default();
    emitter.emit_u16(runs, BitmaskRunEmitArgs { y, x0, bits }, &mut scratch);
}

#[inline(always)]
pub fn push_labeled_runs_from_bitmask16_gap<R: MergeableLabeledRunSpan>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u16,
    gap: usize,
) {
    if gap == 0 {
        push_labeled_runs_from_bitmask16(runs, y, x0, bits);
        return;
    }
    if bits == 0 {
        return;
    }
    let gap_mode = if gap == 1 {
        BitmaskRunGap::FillOne
    } else {
        BitmaskRunGap::None
    };
    let emitter = DirectLabeledBitmaskRunEmitter::new(DirectLabeledBitmaskRunEmitConfig {
        gap: gap_mode,
        merge_gap: gap,
    });
    let mut scratch = DirectLabeledBitmaskRunEmitScratch::default();
    emitter.emit_u16(runs, BitmaskRunEmitArgs { y, x0, bits }, &mut scratch);
}

#[inline(always)]
pub fn push_labeled_runs_from_bitmask16_gap1<R: MergeableLabeledRunSpan>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u16,
) {
    let emitter = DirectLabeledBitmaskRunEmitter::new(DirectLabeledBitmaskRunEmitConfig {
        gap: BitmaskRunGap::FillOne,
        merge_gap: 1,
    });
    let mut scratch = DirectLabeledBitmaskRunEmitScratch::default();
    emitter.emit_u16(runs, BitmaskRunEmitArgs { y, x0, bits }, &mut scratch);
}

pub fn bitmask16_gap1_run_lut() -> &'static [u64] {
    static LUT: eidos_core::sync::OnceLock<Box<[u64]>> = eidos_core::sync::OnceLock::new();
    LUT.get_or_init(|| {
        let mut table = Vec::with_capacity(usize::from(u16::MAX) + 1);
        for bits in 0..=u16::MAX {
            table.push(encode_bitmask16_gap1_run_lut_entry(bits));
        }
        table.into_boxed_slice()
    })
    .as_ref()
}

pub fn bitmask16_filled_run_lut() -> &'static [u64] {
    static LUT: eidos_core::sync::OnceLock<Box<[u64]>> = eidos_core::sync::OnceLock::new();
    LUT.get_or_init(|| {
        let mut table = Vec::with_capacity(usize::from(u16::MAX) + 1);
        for bits in 0..=u16::MAX {
            table.push(encode_bitmask16_run_lut_entry(bits));
        }
        table.into_boxed_slice()
    })
    .as_ref()
}

impl Default for PendingLabeledRunEmitter {
    fn default() -> Self {
        Self::new(PendingBitmaskRunEmitConfig {
            fill_gap: BitmaskRunGap::None,
            merge_gap: 0,
        })
    }
}

#[inline]
fn append_labeled_run<R: LabeledRunSpanEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    x1: usize,
    scratch: &mut LabeledRunSpanAppendScratch,
) {
    LabeledRunSpanAppender::default().append(LabeledRunSpanAppendArgs { runs, y, x0, x1 }, scratch);
}

#[inline]
fn pending_state_from_fields(
    pending_valid: bool,
    pending_x0: usize,
    pending_x1: usize,
) -> PendingBitmaskRunState {
    PendingBitmaskRunState {
        valid: pending_valid,
        x0: pending_x0,
        x1: pending_x1,
    }
}

#[inline]
fn store_pending_state_fields(
    state: PendingBitmaskRunState,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    *pending_valid = state.valid;
    *pending_x0 = state.x0;
    *pending_x1 = state.x1;
}

fn emit_bits<T, F>(
    y: usize,
    x0: usize,
    mut bits: T,
    width: usize,
    emit: &mut F,
) -> BitmaskRunEmitReport
where
    T: BitScanWord,
    F: FnMut(usize, usize, usize),
{
    let mut report = BitmaskRunEmitReport::default();
    if bits.is_zero() {
        return report;
    }
    if bits.is_full() {
        emit(y, x0, x0 + width);
        report.run_count = 1;
        report.pixel_count = width;
        return report;
    }
    while !bits.is_zero() {
        let start = bits.trailing_zeros();
        let shifted = bits.shr(start);
        let len = shifted.inverted_trailing_zeros();
        let end = (start + len).min(width);
        emit(y, x0 + start, x0 + end);
        report.run_count += 1;
        report.pixel_count += end.saturating_sub(start);
        bits.clear_from(start);
    }
    report
}

trait BitScanWord: Copy {
    fn is_zero(self) -> bool;
    fn is_full(self) -> bool;
    fn trailing_zeros(self) -> usize;
    fn inverted_trailing_zeros(self) -> usize;
    fn shr(self, by: usize) -> Self;
    fn clear_from(&mut self, start: usize);
}

impl BitScanWord for u32 {
    fn is_zero(self) -> bool {
        self == 0
    }

    fn is_full(self) -> bool {
        self == u32::MAX
    }

    fn trailing_zeros(self) -> usize {
        self.trailing_zeros() as usize
    }

    fn inverted_trailing_zeros(self) -> usize {
        (!self).trailing_zeros() as usize
    }

    fn shr(self, by: usize) -> Self {
        self >> by
    }

    fn clear_from(&mut self, start: usize) {
        *self &= self.wrapping_add(1u32 << start);
    }
}

impl BitScanWord for u64 {
    fn is_zero(self) -> bool {
        self == 0
    }

    fn is_full(self) -> bool {
        self == u64::MAX
    }

    fn trailing_zeros(self) -> usize {
        self.trailing_zeros() as usize
    }

    fn inverted_trailing_zeros(self) -> usize {
        (!self).trailing_zeros() as usize
    }

    fn shr(self, by: usize) -> Self {
        self >> by
    }

    fn clear_from(&mut self, start: usize) {
        *self &= self.wrapping_add(1u64 << start);
    }
}

fn emit_packed_chunks<F>(
    y: usize,
    x0: usize,
    bits: u64,
    chunks: usize,
    lut: &[u64],
    emit: &mut F,
) -> BitmaskRunEmitReport
where
    F: FnMut(usize, usize, usize),
{
    let mut report = BitmaskRunEmitReport::default();
    if bits == 0 {
        return report;
    }
    for chunk in 0..chunks {
        let chunk_bits = ((bits >> (chunk * 16)) & 0xffff) as u16;
        if chunk_bits == 0 {
            continue;
        }
        let chunk_report =
            emit_packed_lut_entry(y, x0 + chunk * 16, lut[usize::from(chunk_bits)], emit);
        report.run_count += chunk_report.run_count;
        report.pixel_count += chunk_report.pixel_count;
    }
    report
}

fn emit_packed_lut_entry<F>(
    y: usize,
    x0: usize,
    mut packed: u64,
    emit: &mut F,
) -> BitmaskRunEmitReport
where
    F: FnMut(usize, usize, usize),
{
    let count = (packed & 0x0f) as usize;
    packed >>= 4;
    let mut report = BitmaskRunEmitReport::default();
    for _ in 0..count {
        let run = packed & 0xff;
        let start = (run & 0x0f) as usize;
        let len = ((run >> 4) as usize) + 1;
        emit(y, x0 + start, x0 + start + len);
        report.run_count += 1;
        report.pixel_count += len;
        packed >>= 8;
    }
    report
}

pub fn encode_bitmask16_run_lut_entry(mut bits: u16) -> u64 {
    let mut packed = 0u64;
    let mut count = 0u64;
    while bits != 0 {
        let start = bits.trailing_zeros() as usize;
        let shifted = bits >> start;
        let len = (!shifted).trailing_zeros() as usize;
        let end = (start + len).min(16);
        if count >= 7 {
            return 0x0f;
        }
        let len_minus_one = end.saturating_sub(start).saturating_sub(1);
        let run = (start as u64) | ((len_minus_one as u64) << 4);
        packed |= run << (4 + count * 8);
        count += 1;
        bits &= bits.wrapping_add(1u16 << start);
    }
    packed | count
}

pub fn encode_bitmask16_gap1_run_lut_entry(bits: u16) -> u64 {
    encode_bitmask16_run_lut_entry(fill_bitmask16_gap1(bits))
}

fn push_pending_run<F>(
    y: usize,
    x0: usize,
    x1: usize,
    merge_gap: usize,
    state: &mut PendingBitmaskRunState,
    flush: &mut F,
) -> bool
where
    F: FnMut(usize, usize, usize),
{
    if x0 >= x1 {
        return false;
    }
    if state.valid {
        if state.x1.saturating_add(merge_gap) >= x0 {
            state.x1 = state.x1.max(x1);
            return false;
        }
        let flushed = flush_pending_run(y, state, flush);
        state.valid = true;
        state.x0 = x0;
        state.x1 = x1;
        return flushed;
    }
    state.valid = true;
    state.x0 = x0;
    state.x1 = x1;
    false
}

fn flush_pending_run<F>(y: usize, state: &mut PendingBitmaskRunState, flush: &mut F) -> bool
where
    F: FnMut(usize, usize, usize),
{
    if !state.valid || state.x0 >= state.x1 {
        return false;
    }
    flush(y, state.x0, state.x1);
    state.valid = false;
    true
}

#[inline(always)]
pub fn fill_bitmask16_gap1(bits: u16) -> u16 {
    bits | ((bits << 1) & (bits >> 1))
}

#[inline(always)]
pub fn fill_bitmask32_gap1(bits: u32) -> u32 {
    bits | ((bits << 1) & (bits >> 1))
}

#[inline(always)]
pub fn fill_bitmask64_gap1(bits: u64) -> u64 {
    bits | ((bits << 1) & (bits >> 1))
}

#[inline(always)]
pub fn fill_bitmask16_gap2(bits: u16) -> u16 {
    let gap1 = (bits << 1) & (bits >> 1);
    let gap2_left = (bits << 1) & (bits >> 2);
    bits | gap1 | gap2_left | (gap2_left << 1)
}

#[inline(always)]
pub fn fill_bitmask32_gap2(bits: u32) -> u32 {
    let gap1 = (bits << 1) & (bits >> 1);
    let gap2_left = (bits << 1) & (bits >> 2);
    bits | gap1 | gap2_left | (gap2_left << 1)
}

#[inline(always)]
pub fn fill_bitmask64_gap2(bits: u64) -> u64 {
    let gap1 = (bits << 1) & (bits >> 1);
    let gap2_left = (bits << 1) & (bits >> 2);
    bits | gap1 | gap2_left | (gap2_left << 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct TestLabeledRun {
        y: usize,
        x0: usize,
        x1: usize,
        label: usize,
    }

    impl LabeledRunSpanEntry for TestLabeledRun {
        fn new_labeled_run(y: usize, x0: usize, x1: usize, label: usize) -> Self {
            Self { y, x0, x1, label }
        }
    }

    impl MergeableLabeledRunSpan for TestLabeledRun {
        fn new_labeled_run(y: usize, x0: usize, x1: usize, label: usize) -> Self {
            Self { y, x0, x1, label }
        }

        fn interval(self) -> crate::run_interval_merge::RunInterval {
            crate::run_interval_merge::RunInterval {
                y: self.y,
                x0: self.x0,
                x1: self.x1,
            }
        }

        fn set_x1(&mut self, x1: usize) {
            self.x1 = x1;
        }
    }

    #[test]
    fn appends_labeled_runs_with_next_vec_index() {
        let appender = LabeledRunSpanAppender::default();
        let mut scratch = LabeledRunSpanAppendScratch;
        let mut runs = vec![TestLabeledRun {
            y: 0,
            x0: 1,
            x1: 2,
            label: 0,
        }];

        let report = appender.append(
            LabeledRunSpanAppendArgs {
                runs: &mut runs,
                y: 3,
                x0: 4,
                x1: 9,
            },
            &mut scratch,
        );

        assert_eq!(report, LabeledRunSpanAppendReport { label: 1 });
        assert_eq!(
            runs,
            vec![
                TestLabeledRun {
                    y: 0,
                    x0: 1,
                    x1: 2,
                    label: 0,
                },
                TestLabeledRun {
                    y: 3,
                    x0: 4,
                    x1: 9,
                    label: 1,
                },
            ]
        );
    }

    #[test]
    fn emits_pending_bitmask_into_labeled_runs() {
        let emitter = PendingLabeledRunEmitter::new(PendingBitmaskRunEmitConfig {
            fill_gap: BitmaskRunGap::FillOne,
            merge_gap: 1,
        });
        let mut scratch = PendingLabeledRunEmitScratch::default();
        let mut state = PendingBitmaskRunState::default();
        let mut runs: Vec<TestLabeledRun> = Vec::new();

        let report = emitter.emit_u16(
            &mut runs,
            PendingBitmaskRunEmitArgs {
                y: 4,
                x0: 10,
                bits: 0b0000_0000_0001_0101,
            },
            &mut state,
            &mut scratch,
        );
        assert_eq!(report.source_run_count, 1);
        assert!(runs.is_empty());

        assert!(emitter.flush(&mut runs, 4, &mut state, &mut scratch));
        assert_eq!(
            runs,
            vec![TestLabeledRun {
                y: 4,
                x0: 10,
                x1: 15,
                label: 0,
            }]
        );
    }

    #[test]
    fn emits_pending_bitmask_with_external_state_fields() {
        let emitter = PendingLabeledRunEmitter::new(PendingBitmaskRunEmitConfig {
            fill_gap: BitmaskRunGap::FillOne,
            merge_gap: 1,
        });
        let mut scratch = PendingLabeledRunEmitScratch::default();
        let mut pending_valid = false;
        let mut pending_x0 = 0;
        let mut pending_x1 = 0;
        let mut runs: Vec<TestLabeledRun> = Vec::new();

        let report = emitter.emit_u16_fields(
            &mut runs,
            PendingBitmaskRunEmitArgs {
                y: 4,
                x0: 10,
                bits: 0b0000_0000_0001_0101,
            },
            &mut pending_valid,
            &mut pending_x0,
            &mut pending_x1,
            &mut scratch,
        );

        assert_eq!(report.source_run_count, 1);
        assert!(pending_valid);
        assert_eq!((pending_x0, pending_x1), (10, 15));
        assert!(runs.is_empty());

        assert!(emitter.flush_fields(
            &mut runs,
            4,
            &mut pending_valid,
            pending_x0,
            pending_x1,
            &mut scratch,
        ));
        assert!(!pending_valid);
        assert_eq!(
            runs,
            vec![TestLabeledRun {
                y: 4,
                x0: 10,
                x1: 15,
                label: 0,
            }]
        );
    }

    #[test]
    fn pending_labeled_bitmask_helpers_emit_and_flush_external_runs() {
        let mut pending_valid = false;
        let mut pending_x0 = 0;
        let mut pending_x1 = 0;
        let mut runs: Vec<TestLabeledRun> = Vec::new();

        push_pending_labeled_runs_from_bitmask16_gap1(
            &mut runs,
            6,
            20,
            0b0000_0000_0001_0101,
            &mut pending_valid,
            &mut pending_x0,
            &mut pending_x1,
        );

        assert!(pending_valid);
        assert_eq!((pending_x0, pending_x1), (20, 25));
        assert!(runs.is_empty());

        flush_pending_labeled_run(&mut runs, 6, &mut pending_valid, pending_x0, pending_x1);

        assert!(!pending_valid);
        assert_eq!(
            runs,
            vec![TestLabeledRun {
                y: 6,
                x0: 20,
                x1: 25,
                label: 0,
            }]
        );
    }

    #[test]
    fn pending_labeled_packed_lut_helper_accepts_external_runs() {
        let mut pending_valid = false;
        let mut pending_x0 = 0;
        let mut pending_x1 = 0;
        let mut runs: Vec<TestLabeledRun> = Vec::new();
        let mut lut = vec![0u64; usize::from(u16::MAX) + 1];
        for (bits, entry) in lut.iter_mut().enumerate() {
            *entry = encode_bitmask16_gap1_run_lut_entry(bits as u16);
        }

        push_pending_labeled_runs_from_bitmask16_gap1_lut(
            &mut runs,
            2,
            8,
            0b0000_0000_0001_0101,
            &mut pending_valid,
            &mut pending_x0,
            &mut pending_x1,
            &lut,
        );
        flush_pending_labeled_run(&mut runs, 2, &mut pending_valid, pending_x0, pending_x1);

        assert_eq!(
            runs,
            vec![TestLabeledRun {
                y: 2,
                x0: 8,
                x1: 13,
                label: 0,
            }]
        );
    }

    #[test]
    fn emits_direct_bitmask_into_mergeable_labeled_runs() {
        let emitter = DirectLabeledBitmaskRunEmitter::new(DirectLabeledBitmaskRunEmitConfig {
            gap: BitmaskRunGap::None,
            merge_gap: 1,
        });
        let mut scratch = DirectLabeledBitmaskRunEmitScratch::default();
        let mut runs: Vec<TestLabeledRun> = Vec::new();

        let report = emitter.emit_u16(
            &mut runs,
            BitmaskRunEmitArgs {
                y: 2,
                x0: 10,
                bits: 0b0000_0000_0001_1011,
            },
            &mut scratch,
        );

        assert_eq!(report.run_count, 2);
        assert_eq!(
            runs,
            vec![TestLabeledRun {
                y: 2,
                x0: 10,
                x1: 15,
                label: 0,
            }]
        );
    }

    #[test]
    fn emits_runs_without_gap_fill() {
        let emitter = BitmaskRunEmitter::new(BitmaskRunEmitConfig {
            gap: BitmaskRunGap::None,
        });
        let mut scratch = BitmaskRunEmitScratch;
        let mut runs = Vec::new();

        let report = emitter.emit_u16(
            BitmaskRunEmitArgs {
                y: 3,
                x0: 10,
                bits: 0b0000_0000_1110_0011,
            },
            &mut scratch,
            |y, x0, x1| runs.push((y, x0, x1)),
        );

        assert_eq!(runs, vec![(3, 10, 12), (3, 15, 18)]);
        assert_eq!(
            report,
            BitmaskRunEmitReport {
                run_count: 2,
                pixel_count: 5,
            }
        );
    }

    #[test]
    fn fills_one_pixel_gaps() {
        let emitter = BitmaskRunEmitter::new(BitmaskRunEmitConfig {
            gap: BitmaskRunGap::FillOne,
        });
        let mut scratch = BitmaskRunEmitScratch;
        let mut runs = Vec::new();

        emitter.emit_u16(
            BitmaskRunEmitArgs {
                y: 0,
                x0: 0,
                bits: 0b101,
            },
            &mut scratch,
            |_, x0, x1| runs.push((x0, x1)),
        );

        assert_eq!(runs, vec![(0, 3)]);
    }

    #[test]
    fn fills_two_pixel_gaps() {
        assert_eq!(fill_bitmask16_gap2(0b1001), 0b1111);
    }

    #[test]
    fn decodes_packed_lut_runs() {
        let packed = encode_bitmask16_run_lut_entry(0b0000_0000_1110_0011);
        let emitter = BitmaskRunEmitter::new(BitmaskRunEmitConfig {
            gap: BitmaskRunGap::None,
        });
        let mut runs = Vec::new();

        let report = emitter.emit_packed_u16(2, 20, packed, |y, x0, x1| runs.push((y, x0, x1)));

        assert_eq!(runs, vec![(2, 20, 22), (2, 25, 28)]);
        assert_eq!(
            report,
            BitmaskRunEmitReport {
                run_count: 2,
                pixel_count: 5,
            }
        );
    }

    #[test]
    fn emits_u32_runs_with_gap_fill() {
        let emitter = BitmaskRunEmitter::new(BitmaskRunEmitConfig {
            gap: BitmaskRunGap::FillOne,
        });
        let mut runs = Vec::new();

        let report = emitter.emit_u32(
            BitmaskRunEmitArgs32 {
                y: 5,
                x0: 100,
                bits: 0b0000_0000_0000_0000_0000_0000_0001_0101,
            },
            |y, x0, x1| runs.push((y, x0, x1)),
        );

        assert_eq!(runs, vec![(5, 100, 105)]);
        assert_eq!(
            report,
            BitmaskRunEmitReport {
                run_count: 1,
                pixel_count: 5,
            }
        );
    }

    #[test]
    fn emits_u64_runs() {
        let emitter = BitmaskRunEmitter::new(BitmaskRunEmitConfig {
            gap: BitmaskRunGap::None,
        });
        let mut runs = Vec::new();

        emitter.emit_u64(
            BitmaskRunEmitArgs64 {
                y: 1,
                x0: 3,
                bits: (0b11u64 << 40) | 0b111,
            },
            |y, x0, x1| runs.push((y, x0, x1)),
        );

        assert_eq!(runs, vec![(1, 3, 6), (1, 43, 45)]);
    }

    #[test]
    fn merges_pending_runs_and_flushes_on_gap() {
        let emitter = PendingBitmaskRunEmitter::new(PendingBitmaskRunEmitConfig {
            fill_gap: BitmaskRunGap::None,
            merge_gap: 1,
        });
        let mut state = PendingBitmaskRunState::default();
        let mut scratch = PendingBitmaskRunEmitScratch::default();
        let mut flushed = Vec::new();

        emitter.emit_u16(
            PendingBitmaskRunEmitArgs {
                y: 4,
                x0: 0,
                bits: 0b0000_0000_0000_1011,
            },
            &mut state,
            &mut scratch,
            |y, x0, x1| flushed.push((y, x0, x1)),
        );
        assert_eq!(
            state,
            PendingBitmaskRunState {
                valid: true,
                x0: 0,
                x1: 4,
            }
        );
        assert!(flushed.is_empty());

        assert!(emitter.flush(4, &mut state, |y, x0, x1| flushed.push((y, x0, x1))));
        assert_eq!(flushed, vec![(4, 0, 4)]);
    }

    #[test]
    fn pushes_explicit_pending_runs_with_configured_merge_gap() {
        let emitter = PendingBitmaskRunEmitter::new(PendingBitmaskRunEmitConfig {
            fill_gap: BitmaskRunGap::None,
            merge_gap: 2,
        });
        let mut state = PendingBitmaskRunState::default();
        let mut flushed = Vec::new();

        assert!(!emitter.push_run(8, 3, 6, &mut state, |y, x0, x1| {
            flushed.push((y, x0, x1))
        }));
        assert!(!emitter.push_run(8, 8, 10, &mut state, |y, x0, x1| {
            flushed.push((y, x0, x1))
        }));
        assert!(emitter.push_run(8, 13, 15, &mut state, |y, x0, x1| {
            flushed.push((y, x0, x1))
        }));

        assert_eq!(flushed, vec![(8, 3, 10)]);
        assert_eq!(
            state,
            PendingBitmaskRunState {
                valid: true,
                x0: 13,
                x1: 15,
            }
        );
    }

    #[test]
    fn merges_pending_packed_lut_runs() {
        let packed = encode_bitmask16_gap1_run_lut_entry(0b101);
        let emitter = PendingBitmaskRunEmitter::new(PendingBitmaskRunEmitConfig {
            fill_gap: BitmaskRunGap::None,
            merge_gap: 1,
        });
        let mut state = PendingBitmaskRunState::default();
        let mut flushed = Vec::new();

        let report = emitter.emit_packed_u16(7, 4, packed, &mut state, |y, x0, x1| {
            flushed.push((y, x0, x1))
        });

        assert_eq!(report.source_run_count, 1);
        assert_eq!(
            state,
            PendingBitmaskRunState {
                valid: true,
                x0: 4,
                x1: 7,
            }
        );
        assert!(flushed.is_empty());
    }

    #[test]
    fn merges_pending_packed_chunk_runs() {
        let mut lut = vec![0u64; 1 << 16];
        for (bits, entry) in lut.iter_mut().enumerate() {
            *entry = encode_bitmask16_gap1_run_lut_entry(bits as u16);
        }
        let emitter = PendingBitmaskRunEmitter::new(PendingBitmaskRunEmitConfig {
            fill_gap: BitmaskRunGap::None,
            merge_gap: 1,
        });
        let mut state = PendingBitmaskRunState::default();
        let mut flushed = Vec::new();

        let report = emitter.emit_packed_chunks_u32(
            PackedBitmaskRunEmitArgs32 {
                y: 3,
                x0: 10,
                bits: (0b11 << 16) | 0b101,
                lut: &lut,
            },
            &mut state,
            |y, x0, x1| flushed.push((y, x0, x1)),
        );

        assert_eq!(report.source_run_count, 2);
        assert_eq!(report.pixel_count, 5);
        assert_eq!(flushed, vec![(3, 10, 13)]);
        assert_eq!(
            state,
            PendingBitmaskRunState {
                valid: true,
                x0: 26,
                x1: 28,
            }
        );
    }

    #[test]
    fn merges_pending_u64_runs() {
        let emitter = PendingBitmaskRunEmitter::new(PendingBitmaskRunEmitConfig {
            fill_gap: BitmaskRunGap::FillTwo,
            merge_gap: 2,
        });
        let mut state = PendingBitmaskRunState::default();
        let mut flushed = Vec::new();

        emitter.emit_u64(
            PendingBitmaskRunEmitArgs64 {
                y: 2,
                x0: 0,
                bits: 0b1001,
            },
            &mut state,
            |y, x0, x1| flushed.push((y, x0, x1)),
        );

        assert_eq!(
            state,
            PendingBitmaskRunState {
                valid: true,
                x0: 0,
                x1: 4,
            }
        );
        assert!(flushed.is_empty());
    }
}
