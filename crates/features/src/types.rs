//! Keypoints, descriptors and matches in the usual CV terms (OpenCV's
//! `KeyPoint`, descriptor matrices and `DMatch`).

use alloc::vec::Vec;

use crate::EidosResult;
use eidos_core::EidosError;

/// A detected feature point, OpenCV's `KeyPoint`.
///
/// Coordinates are in pixels of the full-size image, with the origin at
/// the centre of the top-left pixel (a FAST corner on pixel `(12, 7)` is at
/// `x = 12.0, y = 7.0`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyPoint {
    pub x: f32,
    pub y: f32,
    /// Diameter of the meaningful neighbourhood, in full-size pixels.
    pub size: f32,
    /// Orientation in degrees, `[0, 360)`, clockwise in image coordinates
    /// (y down); `-1.0` when the detector does not orient its points.
    pub angle: f32,
    /// Detector strength; larger is stronger.
    pub response: f32,
    /// Pyramid level the point was detected on (0 = full size).
    pub octave: i32,
    /// Caller-defined label; the detectors leave `-1`.
    pub class_id: i32,
}

impl KeyPoint {
    /// A point with OpenCV's defaults for what a detector does not set.
    pub const fn new(x: f32, y: f32, size: f32) -> Self {
        Self {
            x,
            y,
            size,
            angle: -1.0,
            response: 0.0,
            octave: 0,
            class_id: -1,
        }
    }
}

impl Default for KeyPoint {
    fn default() -> Self {
        Self::new(0.0, 0.0, 0.0)
    }
}

/// A descriptor match, OpenCV's `DMatch` (without `imgIdx`: one train set).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DMatch {
    /// Row of the query descriptor.
    pub query_index: u32,
    /// Row of the train descriptor.
    pub train_index: u32,
    /// Hamming distance in bits, or the L2 distance for float descriptors.
    pub distance: f32,
}

/// Binary descriptors, one row per keypoint, packed in little-endian 64-bit
/// words so a Hamming distance is a few XORs and popcounts.
///
/// Byte `j` of a row is OpenCV's descriptor byte `j` (bit `k` of byte `j`
/// is test `8 j + k`); [`row_bytes`](Self::row_bytes) and
/// [`push_bytes`](Self::push_bytes) convert. A row of `n` bytes takes
/// `ceil(n / 8)` words; the padding bits of the last word stay zero.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BinaryDescriptors {
    bytes_per_row: usize,
    words_per_row: usize,
    rows: usize,
    words: Vec<u64>,
}

impl BinaryDescriptors {
    /// An empty set of `bytes_per_row`-byte descriptors (32 for ORB).
    pub fn new(bytes_per_row: usize) -> Self {
        Self::with_capacity(bytes_per_row, 0)
    }

    /// An empty set pre-allocated for `rows` descriptors of `bytes_per_row` bytes.
    pub fn with_capacity(bytes_per_row: usize, rows: usize) -> Self {
        let words_per_row = bytes_per_row.div_ceil(8);
        Self {
            bytes_per_row,
            words_per_row,
            rows: 0,
            words: Vec::with_capacity(rows.saturating_mul(words_per_row)),
        }
    }

    /// Bytes per descriptor.
    pub fn bytes_per_row(&self) -> usize {
        self.bytes_per_row
    }

    /// 64-bit words per descriptor.
    pub fn words_per_row(&self) -> usize {
        self.words_per_row
    }

    /// Number of descriptors.
    pub fn len(&self) -> usize {
        self.rows
    }

    pub fn is_empty(&self) -> bool {
        self.rows == 0
    }

    /// Drops every row and sets the row size, keeping the allocation.
    pub fn reset(&mut self, bytes_per_row: usize) {
        self.bytes_per_row = bytes_per_row;
        self.words_per_row = bytes_per_row.div_ceil(8);
        self.rows = 0;
        self.words.clear();
    }

    /// The packed words, `words_per_row` per descriptor.
    pub fn words(&self) -> &[u64] {
        &self.words
    }

    /// Descriptor `index` as packed words.
    pub fn row(&self, index: usize) -> &[u64] {
        &self.words[index * self.words_per_row..(index + 1) * self.words_per_row]
    }

    /// Descriptor `index` in OpenCV's byte layout, written to `out`
    /// (`bytes_per_row` bytes).
    pub fn row_bytes(&self, index: usize, out: &mut [u8]) {
        let row = self.row(index);
        for (j, byte) in out.iter_mut().take(self.bytes_per_row).enumerate() {
            *byte = (row[j / 8] >> (8 * (j % 8))) as u8;
        }
    }

    /// Appends one descriptor given in OpenCV's byte layout.
    pub fn push_bytes(&mut self, bytes: &[u8]) -> EidosResult<()> {
        if bytes.len() != self.bytes_per_row {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "descriptor byte count differs from the set's row size",
            });
        }
        let start = self.words.len();
        self.words.resize(start + self.words_per_row, 0);
        for (j, &byte) in bytes.iter().enumerate() {
            self.words[start + j / 8] |= u64::from(byte) << (8 * (j % 8));
        }
        self.rows += 1;
        Ok(())
    }

    /// Keeps the rows for which `keep(index)` is true, in order, in place
    /// (the allocation is kept).
    pub fn retain_rows(&mut self, mut keep: impl FnMut(usize) -> bool) {
        let w = self.words_per_row;
        let mut kept = 0;
        for r in 0..self.rows {
            if keep(r) {
                if kept != r {
                    self.words.copy_within(r * w..(r + 1) * w, kept * w);
                }
                kept += 1;
            }
        }
        self.rows = kept;
        self.words.truncate(kept * w);
    }

    /// Appends a zeroed row and returns it for the caller to fill.
    pub(crate) fn push_zeroed(&mut self) -> &mut [u64] {
        let start = self.words.len();
        self.words.resize(start + self.words_per_row, 0);
        self.rows += 1;
        &mut self.words[start..]
    }

    /// Resizes to `rows` zeroed descriptors, reusing capacity, and returns the
    /// backing words slice (`rows * words_per_row`).
    #[cfg(feature = "rayon")]
    pub(crate) fn resize_zeroed(&mut self, rows: usize) -> &mut [u64] {
        self.words.clear();
        self.words.resize(rows * self.words_per_row, 0);
        self.rows = rows;
        &mut self.words
    }
}

/// Float descriptors, one row of `dims` values per keypoint.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FloatDescriptors {
    dims: usize,
    values: Vec<f32>,
}

impl FloatDescriptors {
    pub fn new(dims: usize) -> Self {
        Self {
            dims,
            values: Vec::new(),
        }
    }

    /// Descriptors from `values`, `dims` per row.
    pub fn from_values(dims: usize, values: Vec<f32>) -> EidosResult<Self> {
        if dims == 0 || !values.len().is_multiple_of(dims) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "float descriptor values are not a whole number of rows",
            });
        }
        Ok(Self { dims, values })
    }

    pub fn dims(&self) -> usize {
        self.dims
    }

    pub fn len(&self) -> usize {
        self.values.len().checked_div(self.dims).unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    pub fn row(&self, index: usize) -> &[f32] {
        &self.values[index * self.dims..(index + 1) * self.dims]
    }

    pub fn values(&self) -> &[f32] {
        &self.values
    }

    /// Appends one row (`dims` values).
    pub fn push(&mut self, row: &[f32]) -> EidosResult<()> {
        if row.len() != self.dims {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "float descriptor row has another length than the set",
            });
        }
        self.values.extend_from_slice(row);
        Ok(())
    }

    pub fn clear(&mut self) {
        self.values.clear();
    }
}

/// Keypoints as one value (the catalog's keypoint hand-off).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyPoints {
    pub items: Vec<KeyPoint>,
}

/// Matches as one value (the catalog's match hand-off).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Matches {
    pub items: Vec<DMatch>,
}
