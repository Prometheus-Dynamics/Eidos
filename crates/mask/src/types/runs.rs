use crate::EidosResult;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{EidosError, MaskFrame};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BinaryRun {
    pub y: u32,
    pub start_x: u32,
    /// Exclusive end coordinate.
    pub end_x: u32,
}

impl BinaryRun {
    pub fn width(self) -> u32 {
        self.end_x.saturating_sub(self.start_x)
    }

    pub fn is_empty(self) -> bool {
        self.start_x >= self.end_x
    }
}

/// Row-indexed binary foreground runs.
///
/// `BinaryRun::end_x` is exclusive so consumers can use runs directly as Rust
/// slice ranges. This representation is intended as the shared binary output
/// form for thresholding, CCL, ROI proposal, and contour/candidate stages when
/// a byte mask would only be scanned again.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RunImage {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) runs: Vec<BinaryRun>,
    pub(crate) row_offsets: Vec<usize>,
}

/// `repr(C)`: the runs of a row are also written as one `u16` array of
/// alternating starts and ends (the NEON radius-3 emitter).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct RowRun {
    pub start_x: u16,
    /// Exclusive end coordinate.
    pub end_x: u16,
}

impl RowRun {
    pub fn width(self) -> u16 {
        self.end_x.saturating_sub(self.start_x)
    }

    pub fn is_empty(self) -> bool {
        self.start_x >= self.end_x
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompactRunImage {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) runs: Vec<RowRun>,
    pub(crate) row_offsets: Vec<usize>,
    pub(crate) current_row_start: usize,
}

impl CompactRunImage {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            runs: Vec::new(),
            row_offsets: vec![0; height as usize + 1],
            current_row_start: 0,
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn runs(&self) -> &[RowRun] {
        &self.runs
    }

    pub fn row_offsets(&self) -> &[usize] {
        &self.row_offsets
    }

    pub fn row_runs(&self, y: u32) -> &[RowRun] {
        if y >= self.height {
            return &[];
        }
        let y = y as usize;
        &self.runs[self.row_offsets[y]..self.row_offsets[y + 1]]
    }

    pub fn reset_dimensions(&mut self, width: u32, height: u32) -> EidosResult<()> {
        if width > u16::MAX as u32 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "compact run image width exceeds u16 coordinates",
            });
        }
        if self.width == width
            && self.height == height
            && self.row_offsets.len() == height as usize + 1
        {
            self.runs.clear();
            self.current_row_start = 0;
            return Ok(());
        }
        self.width = width;
        self.height = height;
        self.runs.clear();
        self.row_offsets.clear();
        self.row_offsets.resize(height as usize + 1, 0);
        self.current_row_start = 0;
        Ok(())
    }

    pub fn reserve_runs(&mut self, additional: usize) {
        self.runs.reserve(additional);
    }

    pub fn rebuild_from_mask(&mut self, mask: &MaskFrame) -> EidosResult<()> {
        let rows = mask.as_frame().visible_rows(0)?;
        let width = rows.row_bytes();
        let height = rows.len();
        self.reset_dimensions(width as u32, height as u32)?;
        self.reserve_runs(width.saturating_mul(height).saturating_div(32));
        for y in 0..height {
            self.begin_row(y);
            let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "compact run image source row is outside visible mask",
            })?;
            append_mask_row_compact_runs(&row.data()[..width], width, self);
        }
        self.finish_rows();
        Ok(())
    }

    pub fn rebuild_from_compact_row_bands<'a, I>(
        &mut self,
        width: u32,
        height: u32,
        bands: I,
    ) -> EidosResult<()>
    where
        I: IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        self.reset_dimensions(width, height)?;
        self.row_offsets.fill(0);
        let mut expected_row = 0usize;
        for (row_start, band) in bands {
            if band.width != width
                || row_start < expected_row
                || row_start + band.height as usize > height as usize
            {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "compact row band dimensions are not compatible",
                });
            }
            while expected_row < row_start {
                self.row_offsets[expected_row] = self.runs.len();
                expected_row += 1;
            }
            self.runs.reserve(band.runs.len());
            for local_y in 0..band.height as usize {
                self.row_offsets[row_start + local_y] = self.runs.len();
                let start = band.row_offsets[local_y];
                let end = band.row_offsets[local_y + 1];
                self.runs.extend_from_slice(&band.runs[start..end]);
            }
            expected_row = row_start + band.height as usize;
        }
        while expected_row < height as usize {
            self.row_offsets[expected_row] = self.runs.len();
            expected_row += 1;
        }
        self.finish_rows();
        Ok(())
    }

    pub fn rebuild_from_sorted_binary_runs<I>(
        &mut self,
        width: u32,
        height: u32,
        runs: I,
    ) -> EidosResult<()>
    where
        I: IntoIterator<Item = BinaryRun>,
    {
        self.reset_dimensions(width, height)?;
        self.row_offsets.fill(0);
        let mut previous: Option<BinaryRun> = None;
        for run in runs {
            if run.y >= self.height || run.end_x > self.width || run.is_empty() {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "binary run is outside compact run image bounds",
                });
            }
            if run.end_x > u16::MAX as u32 {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "compact run image width exceeds u16 coordinates",
                });
            }
            if let Some(previous_run) = previous
                && (run.y < previous_run.y
                    || (run.y == previous_run.y && run.start_x < previous_run.end_x))
            {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "binary runs must be appended in row-major non-overlapping order",
                });
            }
            self.row_offsets[run.y as usize + 1] += 1;
            self.runs.push(RowRun {
                start_x: run.start_x as u16,
                end_x: run.end_x as u16,
            });
            previous = Some(run);
        }

        let mut total = 0usize;
        self.row_offsets[0] = 0;
        for y in 0..height as usize {
            total = total.saturating_add(self.row_offsets[y + 1]);
            self.row_offsets[y + 1] = total;
        }
        Ok(())
    }

    pub fn rebuild_from_sorted_row_runs<I>(
        &mut self,
        width: u32,
        height: u32,
        runs: I,
    ) -> EidosResult<()>
    where
        I: IntoIterator<Item = (u32, u32, u32)>,
    {
        self.reset_dimensions(width, height)?;
        self.row_offsets.fill(0);
        let mut previous: Option<(u32, u32, u32)> = None;
        for (y, start_x, end_x) in runs {
            if y >= self.height || end_x > self.width || start_x >= end_x {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "row run is outside compact run image bounds",
                });
            }
            if end_x > u16::MAX as u32 {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "compact run image width exceeds u16 coordinates",
                });
            }
            if let Some((previous_y, _previous_start_x, previous_end_x)) = previous
                && (y < previous_y || (y == previous_y && start_x < previous_end_x))
            {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "row runs must be appended in row-major non-overlapping order",
                });
            }
            self.row_offsets[y as usize + 1] += 1;
            self.runs.push(RowRun {
                start_x: start_x as u16,
                end_x: end_x as u16,
            });
            previous = Some((y, start_x, end_x));
        }

        let mut total = 0usize;
        self.row_offsets[0] = 0;
        for y in 0..height as usize {
            total = total.saturating_add(self.row_offsets[y + 1]);
            self.row_offsets[y + 1] = total;
        }
        Ok(())
    }

    pub(crate) fn begin_row(&mut self, y: usize) {
        self.row_offsets[y] = self.runs.len();
        self.current_row_start = self.runs.len();
    }

    /// Closes row `y`: its runs end at the current length, so rows `0..=y`
    /// can be read before the image is finished. The next
    /// [`Self::begin_row`] writes the same offset again.
    pub(crate) fn end_row(&mut self, y: usize) {
        self.row_offsets[y + 1] = self.runs.len();
    }

    pub(crate) fn finish_rows(&mut self) {
        if let Some(last) = self.row_offsets.last_mut() {
            *last = self.runs.len();
        }
    }

    pub(crate) fn push_run_reserved(&mut self, run: RowRun) {
        debug_assert!(!run.is_empty());
        debug_assert!(u32::from(run.end_x) <= self.width);
        self.runs.push(run);
    }

    /// Reserves `max_runs` spare slots in `self.runs` once and passes a
    /// zero-reallocation cursor directly over the spare buffer, committing the
    /// final length once on return. Eliminates per-run `Vec::push` capacity
    /// checks and cold `RawVec::grow_one` calls from inner scalar loops.
    #[inline(always)]
    #[allow(unsafe_code)]
    pub(crate) fn with_reserved_row<R>(
        &mut self,
        max_runs: usize,
        f: impl FnOnce(&mut ReservedRowRuns<'_>) -> R,
    ) -> R {
        self.runs.reserve(max_runs);
        let base_len = self.runs.len();
        let width = self.width;
        let spare = self.runs.spare_capacity_mut();
        let mut writer = ReservedRowRuns {
            spare,
            written: 0,
            width,
        };
        let ret = f(&mut writer);
        let written = writer.written;
        debug_assert!(written <= max_runs);
        // SAFETY: `ReservedRowRuns::push` initializes `spare[0..written]`
        // contiguously and never advances past `spare.len()`.
        unsafe {
            self.runs.set_len(base_len + written);
        }
        ret
    }

    pub fn write_mask(&self, dst: &mut MaskFrame) -> EidosResult<()> {
        let mut rows = dst.as_frame_mut().visible_rows_mut(0)?;
        if rows.row_bytes() != self.width as usize || rows.len() != self.height as usize {
            return Err(EidosError::IncompatibleFrames {
                reason: "compact run image dimensions do not match destination mask",
            });
        }
        rows.for_each_row_mut(|y, mut row| {
            let data = &mut row.data()[..self.width as usize];
            data.fill(0);
            for run in self.row_runs(y as u32) {
                data[run.start_x as usize..run.end_x as usize].fill(255);
            }
        });
        Ok(())
    }

    pub fn retained_bytes(&self) -> usize {
        self.runs.capacity() * core::mem::size_of::<RowRun>()
            + self.row_offsets.capacity() * core::mem::size_of::<usize>()
    }

    /// Bytes of the runs and row offsets in use (what a fill writes).
    pub fn used_bytes(&self) -> usize {
        self.runs.len() * core::mem::size_of::<RowRun>()
            + self.row_offsets.len() * core::mem::size_of::<usize>()
    }
}

/// Direct spare-capacity writer for one row of [`CompactRunImage`].
pub(crate) struct ReservedRowRuns<'a> {
    spare: &'a mut [core::mem::MaybeUninit<RowRun>],
    written: usize,
    width: u32,
}

impl ReservedRowRuns<'_> {
    #[inline(always)]
    #[allow(unsafe_code)]
    pub(crate) fn push(&mut self, run: RowRun) {
        debug_assert!(!run.is_empty());
        debug_assert!(u32::from(run.end_x) <= self.width);
        debug_assert!(self.written < self.spare.len());
        // SAFETY: Caller reserved `width / 2 + 2`, which strictly bounds the
        // maximum number of disjoint non-empty runs in a row of `width` pixels.
        unsafe {
            self.spare.get_unchecked_mut(self.written).write(run);
        }
        self.written += 1;
    }
}

/// A row's runs written as the positions its foreground flips at
/// (`RowRun` is `repr(C)`, so a row's runs are one `u16` array of alternating
/// starts and ends): opened by [`ReservedRowRuns::flips`], fed one 64-lane
/// word of bits at a time.
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
pub(crate) struct RowFlips {
    at: *mut u16,
    /// The last lane's bit.
    last: u64,
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[allow(unsafe_code)]
impl RowFlips {
    /// Appends the flips of the 64 lanes from `x` on. Four positions are
    /// written at a time whether or not there are that many, and the cursor
    /// moves by their count: a word's number of flips follows the image, so
    /// a loop over them mispredicts its end often.
    ///
    /// # Safety
    /// The words given start at the row's first lane, or at the lane
    /// [`ReservedRowRuns::flips`] opened at, one after another within the
    /// row: `n` lanes flip at most `n` times, so with the open run's start
    /// and the three positions past the count, at most `width + 4` positions
    /// are written, which the reserved `width / 2 + 4` runs hold.
    #[inline(always)]
    pub(crate) unsafe fn word(&mut self, bits: u64, x: usize) {
        let mut flips = bits ^ ((bits << 1) | self.last);
        self.last = bits >> 63;
        if flips == 0 {
            return;
        }
        let count = flips.count_ones() as usize;
        let mut at = self.at;
        loop {
            for k in 0..4 {
                // SAFETY: as the function's.
                unsafe {
                    at.add(k)
                        .write((x + flips.trailing_zeros() as usize) as u16)
                };
                flips &= flips.wrapping_sub(1);
            }
            if flips == 0 {
                break;
            }
            // SAFETY: as the function's: more flips are left to write there.
            at = unsafe { at.add(4) };
        }
        // SAFETY: as the function's.
        self.at = unsafe { self.at.add(count) };
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[allow(unsafe_code)]
impl ReservedRowRuns<'_> {
    /// Opens the row's flips after the runs written so far; `run_start` is
    /// the start of the run left open, or `usize::MAX`.
    #[inline(always)]
    pub(crate) fn flips(&mut self, run_start: usize) -> RowFlips {
        debug_assert!(self.spare.len() - self.written >= self.width as usize / 2 + 4);
        // SAFETY: `written <= spare.len()`.
        let mut at = unsafe { self.spare.as_mut_ptr().add(self.written) }.cast::<u16>();
        let open = run_start != usize::MAX;
        if open {
            // SAFETY: the row's reserved runs are spare from there on.
            unsafe {
                at.write(run_start as u16);
                at = at.add(1);
            }
        }
        RowFlips {
            at,
            last: u64::from(open),
        }
    }

    /// Takes back the runs `flips` wrote; returns the start of the run left
    /// open, or `usize::MAX`.
    #[inline(always)]
    pub(crate) fn close_flips(&mut self, flips: RowFlips) -> usize {
        // SAFETY: `flips.at` came from this writer's `flips`, so points into
        // `spare`, at or after `written`.
        let count = unsafe {
            flips
                .at
                .offset_from(self.spare.as_ptr().add(self.written).cast::<u16>())
        } as usize;
        self.written += count / 2;
        if count % 2 == 1 {
            // SAFETY: `count` is at least 1, and that position was written.
            usize::from(unsafe { flips.at.sub(1).read() })
        } else {
            usize::MAX
        }
    }
}

/// Appends the runs of the nonzero bytes of `row[..width]` to `runs`.
///
/// Rows are read 64 bytes at a time: each 8-byte word becomes eight
/// foreground bits with an exact per-byte nonzero test, all-background and
/// all-foreground spans are skipped whole, and runs are cut only where the
/// bits flip.
pub(crate) fn append_mask_row_compact_runs(row: &[u8], width: usize, runs: &mut CompactRunImage) {
    const NO_RUN: usize = usize::MAX;
    let row = &row[..width.min(row.len())];
    let mut run_start = NO_RUN;
    let mut blocks = row.chunks_exact(64);
    let mut x = 0usize;
    for block in &mut blocks {
        let mut bits = 0u64;
        for (index, word) in block.chunks_exact(8).enumerate() {
            let word = u64::from_ne_bytes([
                word[0], word[1], word[2], word[3], word[4], word[5], word[6], word[7],
            ]);
            bits |= u64::from(nonzero_byte_bits(word)) << (index * 8);
        }
        append_bit_runs(bits, 64, x, &mut run_start, runs);
        x += 64;
    }
    let mut bits = 0u64;
    for (index, value) in blocks.remainder().iter().enumerate() {
        bits |= u64::from(*value != 0) << index;
    }
    append_bit_runs(bits, row.len() - x, x, &mut run_start, runs);
    if run_start != NO_RUN {
        runs.push_run_reserved(RowRun {
            start_x: run_start as u16,
            end_x: row.len() as u16,
        });
    }
}

/// Bit `i` set when byte `i` of `word` (in memory order) is nonzero.
#[inline]
fn nonzero_byte_bits(word: u64) -> u8 {
    const LOW_SEVEN_BITS: u64 = 0x7f7f_7f7f_7f7f_7f7f;
    const HIGH_BITS: u64 = 0x8080_8080_8080_8080;
    // A byte's low seven bits carry into its high bit only when one is set,
    // and no carry crosses a byte.
    let nonzero = (((word & LOW_SEVEN_BITS) + LOW_SEVEN_BITS) | word) & HIGH_BITS;
    let lanes = if cfg!(target_endian = "little") {
        nonzero
    } else {
        nonzero.swap_bytes()
    };
    // Gather the high bit of byte `i` into bit `i`.
    ((lanes >> 7).wrapping_mul(0x0102_0408_1020_4080) >> 56) as u8
}

/// Cuts runs from the low `lanes` bits of `bits` (bit `i` is pixel
/// `base_x + i`), continuing the run left open in `run_start`.
#[inline]
pub(crate) fn append_bit_runs(
    bits: u64,
    lanes: usize,
    base_x: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if zbb_runs() {
        // SAFETY: the core implements Zbb (checked).
        #[allow(unsafe_code)]
        return unsafe { append_bit_runs_zbb(bits, lanes, base_x, run_start, runs) };
    }
    append_bit_runs_words(bits, lanes, base_x, run_start, runs);
}

/// [`append_bit_runs`] with Zbb's `ctz` per flip (one instruction where the
/// base ISA needs about a dozen). Written, untested on board.
///
/// # Safety
/// The core implements Zbb.
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
#[allow(unsafe_code)]
#[target_feature(enable = "zbb")]
unsafe fn append_bit_runs_zbb(
    bits: u64,
    lanes: usize,
    base_x: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    append_bit_runs_words(bits, lanes, base_x, run_start, runs);
}

/// Whether the bit runs are read with Zbb (a test can turn it off on its
/// thread through `ZBB_OFF`, so one process checks both forms).
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
#[inline]
fn zbb_runs() -> bool {
    #[cfg(test)]
    if ZBB_OFF.with(|off| off.get()) {
        return false;
    }
    eidos_frame::rvv::zbb()
}

#[cfg(all(test, feature = "rvv", target_arch = "riscv64"))]
std::thread_local! {
    /// Test switch: read the bit runs without Zbb on this thread.
    pub(crate) static ZBB_OFF: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

#[inline(always)]
fn append_bit_runs_words(
    bits: u64,
    lanes: usize,
    base_x: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    const NO_RUN: usize = usize::MAX;
    if lanes == 0 {
        return;
    }
    let lane_mask = if lanes >= 64 {
        u64::MAX
    } else {
        (1u64 << lanes) - 1
    };
    let bits = bits & lane_mask;
    let mut open = *run_start != NO_RUN;
    // Lanes where foreground flips; lane -1 is the open run. Flips alternate
    // between run starts and run ends.
    let mut flips = (bits ^ ((bits << 1) | u64::from(open))) & lane_mask;
    let mut start = *run_start;
    while flips != 0 {
        let x = base_x + flips.trailing_zeros() as usize;
        if open {
            runs.push_run_reserved(RowRun {
                start_x: start as u16,
                end_x: x as u16,
            });
        } else {
            start = x;
        }
        open = !open;
        flips &= flips - 1;
    }
    *run_start = if open { start } else { NO_RUN };
}

/// Emits runs for `lanes` (1..=64) packed mask bits directly into a
/// pre-reserved row cursor, avoiding per-run `Vec::push` capacity checks.
#[inline(always)]
#[allow(dead_code)]
pub(crate) fn append_bit_runs_reserved_u64(
    bits: u64,
    lanes: usize,
    base_x: usize,
    run_start: &mut usize,
    writer: &mut ReservedRowRuns<'_>,
) {
    const NO_RUN: usize = usize::MAX;
    if lanes == 0 {
        return;
    }
    let lane_mask = if lanes >= 64 {
        u64::MAX
    } else {
        (1u64 << lanes) - 1
    };
    let bits = bits & lane_mask;
    let mut start = *run_start;
    if bits == 0 {
        if start != NO_RUN {
            writer.push(RowRun {
                start_x: start as u16,
                end_x: base_x as u16,
            });
            *run_start = NO_RUN;
        }
        return;
    }
    if bits == lane_mask {
        if start == NO_RUN {
            *run_start = base_x;
        }
        return;
    }
    let mut open = start != NO_RUN;
    let mut flips = (bits ^ ((bits << 1) | u64::from(open))) & lane_mask;
    while flips != 0 {
        let x = base_x + flips.trailing_zeros() as usize;
        if open {
            writer.push(RowRun {
                start_x: start as u16,
                end_x: x as u16,
            });
        } else {
            start = x;
        }
        open = !open;
        flips &= flips - 1;
    }
    *run_start = if open { start } else { NO_RUN };
}

impl RunImage {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            runs: Vec::new(),
            row_offsets: vec![0; height as usize + 1],
        }
    }

    pub fn from_mask(mask: &MaskFrame) -> EidosResult<Self> {
        let mut out = Self::default();
        out.rebuild_from_mask(mask)?;
        Ok(out)
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn runs(&self) -> &[BinaryRun] {
        &self.runs
    }

    pub fn row_offsets(&self) -> &[usize] {
        &self.row_offsets
    }

    pub fn row_runs(&self, y: u32) -> &[BinaryRun] {
        if y >= self.height {
            return &[];
        }
        let y = y as usize;
        &self.runs[self.row_offsets[y]..self.row_offsets[y + 1]]
    }

    pub fn clear(&mut self) {
        self.runs.clear();
        self.row_offsets.fill(0);
    }

    pub fn reset_dimensions(&mut self, width: u32, height: u32) {
        if self.width == width
            && self.height == height
            && self.row_offsets.len() == height as usize + 1
        {
            self.runs.clear();
            return;
        }
        self.width = width;
        self.height = height;
        self.runs.clear();
        self.row_offsets.clear();
        self.row_offsets.resize(height as usize + 1, 0);
    }

    pub fn reserve_runs(&mut self, additional: usize) {
        self.runs.reserve(additional);
    }

    pub fn push_run(&mut self, run: BinaryRun) -> EidosResult<()> {
        self.validate_next_run(run)?;
        self.runs.push(run);
        for offset in &mut self.row_offsets[run.y as usize + 1..] {
            *offset += 1;
        }
        Ok(())
    }

    pub fn rebuild_from_sorted_runs<I>(
        &mut self,
        width: u32,
        height: u32,
        runs: I,
    ) -> EidosResult<()>
    where
        I: IntoIterator<Item = BinaryRun>,
    {
        self.reset_dimensions(width, height);
        self.row_offsets.fill(0);
        let mut previous: Option<BinaryRun> = None;
        for run in runs {
            if run.y >= self.height || run.end_x > self.width || run.is_empty() {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "binary run is outside run image bounds",
                });
            }
            if let Some(previous_run) = previous
                && (run.y < previous_run.y
                    || (run.y == previous_run.y && run.start_x < previous_run.end_x))
            {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "binary runs must be appended in row-major non-overlapping order",
                });
            }
            self.row_offsets[run.y as usize + 1] += 1;
            self.runs.push(run);
            previous = Some(run);
        }

        let mut total = 0usize;
        self.row_offsets[0] = 0;
        for y in 0..height as usize {
            total = total.saturating_add(self.row_offsets[y + 1]);
            self.row_offsets[y + 1] = total;
        }
        Ok(())
    }

    pub fn rebuild_from_trusted_sorted_runs<I>(&mut self, width: u32, height: u32, runs: I)
    where
        I: IntoIterator<Item = BinaryRun>,
    {
        self.reset_dimensions(width, height);
        self.row_offsets.fill(0);
        for run in runs {
            debug_assert!(run.y < self.height);
            debug_assert!(run.end_x <= self.width);
            debug_assert!(!run.is_empty());
            self.row_offsets[run.y as usize + 1] += 1;
            self.runs.push(run);
        }

        let mut total = 0usize;
        self.row_offsets[0] = 0;
        for y in 0..height as usize {
            total = total.saturating_add(self.row_offsets[y + 1]);
            self.row_offsets[y + 1] = total;
        }
    }

    pub fn rebuild_from_mask(&mut self, mask: &MaskFrame) -> EidosResult<()> {
        let rows = mask.as_frame().visible_rows(0)?;
        let width = rows.row_bytes();
        let height = rows.len();
        self.reset_dimensions(width as u32, height as u32);

        for y in 0..height {
            self.row_offsets[y] = self.runs.len();
            let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "run image source row is outside visible mask",
            })?;
            let data = &row.data()[..width];
            let mut x = 0usize;
            while x < width {
                while x < width && data[x] == 0 {
                    x += 1;
                }
                if x >= width {
                    break;
                }
                let start_x = x;
                while x < width && data[x] != 0 {
                    x += 1;
                }
                self.runs.push(BinaryRun {
                    y: y as u32,
                    start_x: start_x as u32,
                    end_x: x as u32,
                });
            }
        }
        self.row_offsets[height] = self.runs.len();
        Ok(())
    }

    pub fn write_mask(&self, dst: &mut MaskFrame) -> EidosResult<()> {
        let mut rows = dst.as_frame_mut().visible_rows_mut(0)?;
        if rows.row_bytes() != self.width as usize || rows.len() != self.height as usize {
            return Err(EidosError::IncompatibleFrames {
                reason: "run image dimensions do not match destination mask",
            });
        }
        rows.for_each_row_mut(|y, mut row| {
            let data = &mut row.data()[..self.width as usize];
            data.fill(0);
            for run in self.row_runs(y as u32) {
                data[run.start_x as usize..run.end_x as usize].fill(255);
            }
        });
        Ok(())
    }

    pub fn retained_bytes(&self) -> usize {
        self.runs.capacity() * core::mem::size_of::<BinaryRun>()
            + self.row_offsets.capacity() * core::mem::size_of::<usize>()
    }

    fn validate_next_run(&self, run: BinaryRun) -> EidosResult<()> {
        if run.y >= self.height || run.end_x > self.width || run.is_empty() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "binary run is outside run image bounds",
            });
        }
        if let Some(previous) = self.runs.last().copied()
            && (run.y < previous.y || (run.y == previous.y && run.start_x < previous.end_x))
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "binary runs must be appended in row-major non-overlapping order",
            });
        }
        Ok(())
    }
}

#[cfg(all(test, feature = "rvv", target_arch = "riscv64"))]
mod zbb_tests {
    use super::*;

    /// One row's runs from a sequence of words, through `append_bit_runs`.
    fn runs_of(words: &[(u64, usize)], zbb_off: bool) -> Vec<(u16, u16)> {
        ZBB_OFF.with(|off| off.set(zbb_off));
        let width: usize = words.iter().map(|&(_, lanes)| lanes).sum();
        let mut runs = CompactRunImage::new(width as u32, 1);
        runs.reserve_runs(width + 1);
        runs.begin_row(0);
        let mut run_start = usize::MAX;
        let mut x = 0;
        for &(bits, lanes) in words {
            append_bit_runs(bits, lanes, x, &mut run_start, &mut runs);
            x += lanes;
        }
        if run_start != usize::MAX {
            runs.push_run_reserved(RowRun {
                start_x: run_start as u16,
                end_x: x as u16,
            });
        }
        runs.end_row(0);
        runs.finish_rows();
        ZBB_OFF.with(|off| off.set(false));
        runs.row_runs(0)
            .iter()
            .map(|r| (r.start_x, r.end_x))
            .collect()
    }

    /// The bit runs read with Zbb's `ctz` against the plain scan, over words
    /// of every density and partial lane counts (recorded as the `rvv+zbb`
    /// evidence of the run-producing adaptive mean thresholds).
    #[test]
    fn zbb_bit_runs_match_the_plain_scan() {
        let zbb = eidos_frame::rvv::zbb();
        let check = || {
            if !zbb {
                return;
            }
            let mut seed = 0x0bad_5eed_1234_5678u64;
            let mut next = || {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                seed
            };
            for round in 0..300 {
                let count = 1 + (next() % 12) as usize;
                let words: Vec<(u64, usize)> = (0..count)
                    .map(|_| {
                        let bits = match round % 5 {
                            0 => 0,
                            1 => u64::MAX,
                            2 => next() & next(),
                            3 => next() | next(),
                            _ => next(),
                        };
                        let lanes = if next() % 4 == 0 {
                            1 + (next() % 64) as usize
                        } else {
                            64
                        };
                        (bits, lanes)
                    })
                    .collect();
                assert_eq!(
                    runs_of(&words, false),
                    runs_of(&words, true),
                    "round {round}"
                );
            }
        };
        if !zbb || std::env::var_os("ACCEL_SCALAR_LANE").is_some() {
            return check();
        }
        // One check, recorded for each op whose runs it extracts.
        let ops = [
            "eidos.mask.threshold_adaptive_mean",
            "eidos.mask.threshold_adaptive_mean_radius5",
            "eidos.mask.threshold_adaptive_mean_radius8",
        ];
        for op in ops {
            let recorded = daedalus_accel::conform_with(
                daedalus_accel::Evidence::new(op, daedalus_accel::Backend::Rvv)
                    .variant("zbb")
                    .extensions(&[daedalus_accel::Ext::Zbb]),
                || {
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(&check))
                        .map_err(|_| std::string::String::from("runs differ from the plain scan"))
                },
            );
            if !recorded {
                check();
            }
        }
    }
}
