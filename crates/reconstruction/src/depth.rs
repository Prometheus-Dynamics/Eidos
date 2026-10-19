//! The borrowed depth image integration reads, with its optional
//! per-pixel weight and grey value.

use core::fmt;

/// Why an operation rejected its input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReconstructionError {
    /// A configuration value is out of range.
    InvalidConfig(&'static str),
    /// An image's dimensions do not fit its data, or two images differ.
    InvalidImage(&'static str),
}

impl fmt::Display for ReconstructionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidConfig(reason) => write!(f, "invalid reconstruction config: {reason}"),
            Self::InvalidImage(reason) => write!(f, "invalid reconstruction image: {reason}"),
        }
    }
}

impl core::error::Error for ReconstructionError {}

pub type ReconstructionResult<T> = Result<T, ReconstructionError>;

fn check_layout(
    len: usize,
    width: usize,
    height: usize,
    stride: usize,
) -> ReconstructionResult<()> {
    if width == 0 || height == 0 || stride < width {
        return Err(ReconstructionError::InvalidImage(
            "zero size or stride below width",
        ));
    }
    let required = (height - 1)
        .checked_mul(stride)
        .and_then(|n| n.checked_add(width))
        .ok_or(ReconstructionError::InvalidImage("dimensions overflow"))?;
    if len < required {
        return Err(ReconstructionError::InvalidImage(
            "dimensions do not fit the data",
        ));
    }
    Ok(())
}

/// A borrowed depth image: `height` rows of `width` depths in metres, each
/// row `stride` values after the previous one.
///
/// A depth is the point's `z` in the camera frame (the optical axis), for
/// both lens models; zero, negative and non-finite values mark pixels with
/// no measurement. An optional weight plane (same layout) scales each
/// pixel's contribution (a confidence; zero skips the pixel), and an
/// optional 8-bit grey plane (its own stride) colours the surface.
#[derive(Clone, Copy, Debug)]
pub struct DepthImage<'a> {
    depth: &'a [f32],
    width: usize,
    height: usize,
    stride: usize,
    weight: Option<&'a [f32]>,
    grey: Option<(&'a [u8], usize)>,
}

impl<'a> DepthImage<'a> {
    pub fn new(
        depth: &'a [f32],
        width: usize,
        height: usize,
        stride: usize,
    ) -> ReconstructionResult<Self> {
        check_layout(depth.len(), width, height, stride)?;
        Ok(Self {
            depth,
            width,
            height,
            stride,
            weight: None,
            grey: None,
        })
    }

    /// A tightly packed image (`stride == width`).
    pub fn tight(depth: &'a [f32], width: usize, height: usize) -> ReconstructionResult<Self> {
        Self::new(depth, width, height, width)
    }

    /// Per-pixel weights in the depth plane's layout (`stride` values per
    /// row); a weight of zero, a negative or a non-finite one skips the pixel.
    pub fn with_weight(mut self, weight: &'a [f32]) -> ReconstructionResult<Self> {
        check_layout(weight.len(), self.width, self.height, self.stride)?;
        self.weight = Some(weight);
        Ok(self)
    }

    /// Per-pixel grey values, rows `stride` bytes apart.
    pub fn with_grey(mut self, grey: &'a [u8], stride: usize) -> ReconstructionResult<Self> {
        check_layout(grey.len(), self.width, self.height, stride)?;
        self.grey = Some((grey, stride));
        Ok(self)
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn stride(&self) -> usize {
        self.stride
    }

    pub fn has_weight(&self) -> bool {
        self.weight.is_some()
    }

    pub fn has_grey(&self) -> bool {
        self.grey.is_some()
    }

    /// The depth at `(x, y)` in metres (unchecked meaning: zero, negative
    /// or non-finite for no measurement).
    #[inline]
    pub fn depth(&self, x: usize, y: usize) -> f32 {
        self.depth[y * self.stride + x]
    }

    /// The pixel's weight: 1 without a weight plane.
    #[inline]
    pub fn weight(&self, x: usize, y: usize) -> f32 {
        match self.weight {
            Some(weight) => weight[y * self.stride + x],
            None => 1.0,
        }
    }

    /// Row `y` of the depth plane, `width` values.
    #[inline]
    pub(crate) fn depth_row(&self, y: usize) -> &'a [f32] {
        &self.depth[y * self.stride..y * self.stride + self.width]
    }

    /// Row `y` of the weight plane, when there is one.
    #[inline]
    pub(crate) fn weight_row(&self, y: usize) -> Option<&'a [f32]> {
        self.weight
            .map(|w| &w[y * self.stride..y * self.stride + self.width])
    }

    #[inline]
    pub fn grey(&self, x: usize, y: usize) -> Option<u8> {
        self.grey.map(|(grey, stride)| grey[y * stride + x])
    }
}
