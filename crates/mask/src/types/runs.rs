use crate::EidosResult;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
        self.runs.capacity() * std::mem::size_of::<RowRun>()
            + self.row_offsets.capacity() * std::mem::size_of::<usize>()
    }
}

fn append_mask_row_compact_runs(row: &[u8], width: usize, runs: &mut CompactRunImage) {
    const NO_RUN: usize = usize::MAX;
    const WORD_BYTES: usize = 8;
    let mut run_start = NO_RUN;
    let row = &row[..width.min(row.len())];
    let mut x = 0usize;
    let mut chunks = row.chunks_exact(WORD_BYTES);
    for chunk in &mut chunks {
        let word = u64::from_ne_bytes([
            chunk[0], chunk[1], chunk[2], chunk[3], chunk[4], chunk[5], chunk[6], chunk[7],
        ]);
        if word == 0 {
            if run_start != NO_RUN {
                runs.push_run_reserved(RowRun {
                    start_x: run_start as u16,
                    end_x: x as u16,
                });
                run_start = NO_RUN;
            }
        } else if word == u64::MAX {
            if run_start == NO_RUN {
                run_start = x;
            }
        } else {
            for (offset, value) in chunk.iter().copied().enumerate() {
                if value != 0 {
                    if run_start == NO_RUN {
                        run_start = x + offset;
                    }
                } else if run_start != NO_RUN {
                    runs.push_run_reserved(RowRun {
                        start_x: run_start as u16,
                        end_x: (x + offset) as u16,
                    });
                    run_start = NO_RUN;
                }
            }
        }
        x += WORD_BYTES;
    }
    for value in chunks.remainder().iter().copied() {
        if value != 0 {
            if run_start == NO_RUN {
                run_start = x;
            }
        } else if run_start != NO_RUN {
            runs.push_run_reserved(RowRun {
                start_x: run_start as u16,
                end_x: x as u16,
            });
            run_start = NO_RUN;
        }
        x += 1;
    }
    if run_start != NO_RUN {
        runs.push_run_reserved(RowRun {
            start_x: run_start as u16,
            end_x: width as u16,
        });
    }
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
        self.runs.capacity() * std::mem::size_of::<BinaryRun>()
            + self.row_offsets.capacity() * std::mem::size_of::<usize>()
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
