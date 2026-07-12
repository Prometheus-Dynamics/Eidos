use crate::EidosResult;
use eidos_core::{EidosError, MaskFrame};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BitMaskImage {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) row_words: usize,
    pub(crate) words: Vec<u64>,
}

impl BitMaskImage {
    pub fn new(width: u32, height: u32) -> Self {
        let row_words = (width as usize).div_ceil(64);
        Self {
            width,
            height,
            row_words,
            words: vec![0; row_words.saturating_mul(height as usize)],
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn row_words(&self, y: u32) -> &[u64] {
        if y >= self.height {
            return &[];
        }
        let start = y as usize * self.row_words;
        &self.words[start..start + self.row_words]
    }

    pub fn copy_row_range_from(
        &mut self,
        source: &Self,
        y_start: usize,
        y_end: usize,
    ) -> EidosResult<()> {
        if self.width != source.width
            || self.height != source.height
            || self.row_words != source.row_words
            || y_start > y_end
            || y_end > self.height as usize
        {
            return Err(EidosError::IncompatibleFrames {
                reason: "bitmask row range source does not match destination",
            });
        }
        let start = y_start.saturating_mul(self.row_words);
        let end = y_end.saturating_mul(self.row_words);
        self.words[start..end].copy_from_slice(&source.words[start..end]);
        Ok(())
    }

    pub fn reset_dimensions(&mut self, width: u32, height: u32) {
        let row_words = (width as usize).div_ceil(64);
        self.width = width;
        self.height = height;
        self.row_words = row_words;
        self.words.clear();
        self.words
            .resize(row_words.saturating_mul(height as usize), 0);
    }

    pub(crate) fn reset_dimensions_for_overwrite(&mut self, width: u32, height: u32) {
        let row_words = (width as usize).div_ceil(64);
        let len = row_words.saturating_mul(height as usize);
        self.width = width;
        self.height = height;
        self.row_words = row_words;
        if self.words.len() != len {
            self.words.resize(len, 0);
        }
    }

    pub(crate) fn row_words_mut(&mut self, y: usize) -> &mut [u64] {
        let start = y * self.row_words;
        &mut self.words[start..start + self.row_words]
    }

    pub fn rebuild_from_bitmask_row_bands<'a, I>(
        &mut self,
        width: u32,
        height: u32,
        bands: I,
    ) -> EidosResult<()>
    where
        I: IntoIterator<Item = (usize, &'a BitMaskImage)>,
    {
        self.reset_dimensions_for_overwrite(width, height);
        self.words.fill(0);
        let mut previous_row_end = 0usize;
        for (row_start, band) in bands {
            if band.width != width
                || band.row_words != self.row_words
                || row_start < previous_row_end
                || row_start.saturating_add(band.height as usize) > height as usize
            {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "bitmask row band dimensions are not compatible",
                });
            }
            for local_y in 0..band.height as usize {
                let dst_start = (row_start + local_y) * self.row_words;
                let src_start = local_y * band.row_words;
                self.words[dst_start..dst_start + self.row_words]
                    .copy_from_slice(&band.words[src_start..src_start + band.row_words]);
            }
            previous_row_end = row_start + band.height as usize;
        }
        Ok(())
    }

    pub fn clear(&mut self) {
        self.words.fill(0);
    }

    pub fn rebuild_from_mask(&mut self, mask: &MaskFrame) -> EidosResult<()> {
        let rows = mask.as_frame().visible_rows(0)?;
        let width = rows.row_bytes();
        let height = rows.len();
        self.reset_dimensions(width as u32, height as u32);
        for y in 0..height {
            let src = rows
                .row(y)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "bit mask source row is outside visible mask",
                })?
                .data();
            let dst = self.row_words_mut(y);
            pack_mask_row_bits(&src[..width], dst);
        }
        Ok(())
    }

    pub fn write_mask(&self, dst: &mut MaskFrame) -> EidosResult<()> {
        let mut rows = dst.as_frame_mut().visible_rows_mut(0)?;
        if rows.row_bytes() != self.width as usize || rows.len() != self.height as usize {
            return Err(EidosError::IncompatibleFrames {
                reason: "bit mask dimensions do not match destination mask",
            });
        }
        rows.for_each_row_mut(|y, mut row| {
            let data = &mut row.data()[..self.width as usize];
            data.fill(0);
            let words = self.row_words(y as u32);
            for (word_index, mut word) in words.iter().copied().enumerate() {
                let base = word_index * 64;
                while word != 0 {
                    let bit = word.trailing_zeros() as usize;
                    let x = base + bit;
                    if x < data.len() {
                        data[x] = 255;
                    }
                    word &= word - 1;
                }
            }
        });
        Ok(())
    }

    pub fn retained_bytes(&self) -> usize {
        self.words.capacity() * std::mem::size_of::<u64>()
    }
}

fn pack_mask_row_bits(row: &[u8], dst: &mut [u64]) {
    dst.fill(0);
    for (x, value) in row.iter().copied().enumerate() {
        if value != 0 {
            dst[x >> 6] |= 1u64 << (x & 63);
        }
    }
}
