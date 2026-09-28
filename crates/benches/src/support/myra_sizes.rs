//! Deterministic input sizes for the multi-size Myra matrix.
//!
//! Each size is derived once from the canonical RGB image and written as a
//! PPM/PGM pair that both the Eidos and the OpenCV runner read, so every size
//! feeds byte-identical pixels to both implementations. Derivation is a
//! centered crop to the target aspect ratio followed by a triangle (bilinear)
//! resample; the canonical size is passed through unchanged. Luma is derived
//! from the resampled RGB with the same `image` conversion the runner applies
//! to any RGB input.

use std::fmt;
use std::str::FromStr;

use image::imageops::{self, FilterType};
use image::{DynamicImage, GrayImage, RgbImage};

/// One `WIDTHxHEIGHT` matrix input size. Both sides must be positive
/// multiples of four (the matrix' exact quarter-resize cells need that).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MatrixInputSize {
    pub width: u32,
    pub height: u32,
}

impl MatrixInputSize {
    /// Largest accepted side; keeps derived fixtures well inside 32-bit math.
    pub const MAX_SIDE: u32 = 16_384;
}

impl fmt::Display for MatrixInputSize {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}x{}", self.width, self.height)
    }
}

impl FromStr for MatrixInputSize {
    type Err = String;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        let (width, height) = raw
            .trim()
            .split_once('x')
            .ok_or_else(|| format!("size `{raw}` is not WIDTHxHEIGHT"))?;
        let parse = |value: &str| {
            value
                .parse::<u32>()
                .map_err(|error| format!("size `{raw}`: {error}"))
        };
        let size = Self {
            width: parse(width)?,
            height: parse(height)?,
        };
        if size.width == 0
            || size.height == 0
            || size.width > Self::MAX_SIDE
            || size.height > Self::MAX_SIDE
            || !size.width.is_multiple_of(4)
            || !size.height.is_multiple_of(4)
        {
            return Err(format!(
                "size `{raw}` must have positive sides of at most {} divisible by four",
                Self::MAX_SIDE
            ));
        }
        Ok(size)
    }
}

/// One requested size: the canonical input's own size or an exact size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatrixSizeRequest {
    Canonical,
    Exact(MatrixInputSize),
}

/// Parses a comma-separated list of `canonical` and `WIDTHxHEIGHT` entries.
pub fn parse_matrix_size_requests(raw: &str) -> Result<Vec<MatrixSizeRequest>, String> {
    let requests = raw
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(|part| match part {
            "canonical" => Ok(MatrixSizeRequest::Canonical),
            _ => part.parse().map(MatrixSizeRequest::Exact),
        })
        .collect::<Result<Vec<_>, _>>()?;
    if requests.is_empty() {
        return Err("the size list is empty".to_owned());
    }
    Ok(requests)
}

/// Resolves requests against the canonical input size, in request order, as
/// `(size, is_canonical)`. A size may appear only once, including the
/// canonical size spelled out as `WIDTHxHEIGHT`.
pub fn resolve_matrix_sizes(
    requests: &[MatrixSizeRequest],
    canonical_width: u32,
    canonical_height: u32,
) -> Result<Vec<(MatrixInputSize, bool)>, String> {
    let canonical = MatrixInputSize {
        width: canonical_width,
        height: canonical_height,
    };
    let mut resolved: Vec<(MatrixInputSize, bool)> = Vec::new();
    for request in requests {
        let size = match *request {
            MatrixSizeRequest::Canonical => canonical,
            MatrixSizeRequest::Exact(size) => size,
        };
        if resolved.iter().any(|(seen, _)| *seen == size) {
            return Err(format!("duplicate size `{size}`"));
        }
        resolved.push((size, size == canonical));
    }
    Ok(resolved)
}

/// Header of the `sizes.csv` manifest written next to derived inputs.
pub const MATRIX_SIZE_MANIFEST_HEADER: &str = "label,width,height,canonical,rgb,luma";

/// One `sizes.csv` row; file names are relative to the manifest.
pub fn matrix_size_manifest_row(size: MatrixInputSize, canonical: bool) -> String {
    format!(
        "{size},{},{},{canonical},{size}.ppm,{size}.pgm",
        size.width, size.height
    )
}

/// The largest centered crop of a `width`x`height` image with the aspect
/// ratio of `target`, as `(x, y, crop_width, crop_height)`.
pub fn centered_aspect_crop(
    width: u32,
    height: u32,
    target: MatrixInputSize,
) -> (u32, u32, u32, u32) {
    let (width64, height64) = (u64::from(width), u64::from(height));
    let (target_width, target_height) = (u64::from(target.width), u64::from(target.height));
    // Compare width/height with target_width/target_height without rounding.
    let (crop_width, crop_height) = if width64 * target_height > height64 * target_width {
        ((height64 * target_width / target_height).max(1), height64)
    } else {
        (width64, (width64 * target_height / target_width).max(1))
    };
    let crop_width = crop_width as u32;
    let crop_height = crop_height as u32;
    (
        (width - crop_width) / 2,
        (height - crop_height) / 2,
        crop_width,
        crop_height,
    )
}

/// Derives the RGB and luma inputs of one matrix size from `canonical`.
pub fn derive_matrix_input(canonical: &RgbImage, size: MatrixInputSize) -> (RgbImage, GrayImage) {
    let (width, height) = canonical.dimensions();
    let rgb = if (width, height) == (size.width, size.height) {
        canonical.clone()
    } else {
        let (x, y, crop_width, crop_height) = centered_aspect_crop(width, height, size);
        let cropped = imageops::crop_imm(canonical, x, y, crop_width, crop_height).to_image();
        imageops::resize(&cropped, size.width, size.height, FilterType::Triangle)
    };
    let luma = DynamicImage::ImageRgb8(rgb.clone()).to_luma8();
    (rgb, luma)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gradient(width: u32, height: u32) -> RgbImage {
        RgbImage::from_fn(width, height, |x, y| {
            image::Rgb([
                (x * 7 % 256) as u8,
                (y * 5 % 256) as u8,
                ((x + y) % 256) as u8,
            ])
        })
    }

    #[test]
    fn parses_sizes_and_rejects_invalid_lists() {
        let vga = MatrixInputSize {
            width: 640,
            height: 480,
        };
        assert_eq!(
            parse_matrix_size_requests("canonical, 640x480").unwrap(),
            vec![MatrixSizeRequest::Canonical, MatrixSizeRequest::Exact(vga)]
        );
        for invalid in ["", "640", "640x0", "642x480", "axb", "20000x16", "native"] {
            assert!(parse_matrix_size_requests(invalid).is_err(), "{invalid}");
        }
    }

    #[test]
    fn resolves_canonical_and_rejects_duplicates() {
        let requests = parse_matrix_size_requests("640x480,canonical").unwrap();
        let resolved = resolve_matrix_sizes(&requests, 2160, 2880).unwrap();
        assert_eq!(
            resolved,
            vec![
                (
                    MatrixInputSize {
                        width: 640,
                        height: 480
                    },
                    false
                ),
                (
                    MatrixInputSize {
                        width: 2160,
                        height: 2880
                    },
                    true
                ),
            ]
        );
        assert_eq!(
            matrix_size_manifest_row(resolved[1].0, true),
            "2160x2880,2160,2880,true,2160x2880.ppm,2160x2880.pgm"
        );
        for duplicate in ["640x480,640x480", "canonical,2160x2880"] {
            let requests = parse_matrix_size_requests(duplicate).unwrap();
            assert!(
                resolve_matrix_sizes(&requests, 2160, 2880).is_err(),
                "{duplicate}"
            );
        }
    }

    #[test]
    fn crops_to_the_target_aspect_ratio_around_the_center() {
        let wide = MatrixInputSize {
            width: 1920,
            height: 1080,
        };
        assert_eq!(centered_aspect_crop(2160, 2880, wide), (0, 832, 2160, 1215));
        let portrait = MatrixInputSize {
            width: 480,
            height: 640,
        };
        assert_eq!(
            centered_aspect_crop(1920, 1080, portrait),
            (555, 0, 810, 1080)
        );
        let same = MatrixInputSize {
            width: 2160,
            height: 2880,
        };
        assert_eq!(centered_aspect_crop(2160, 2880, same), (0, 0, 2160, 2880));
    }

    #[test]
    fn derives_exact_dimensions_deterministically() {
        let canonical = gradient(96, 128);
        for size in [
            MatrixInputSize {
                width: 64,
                height: 48,
            },
            MatrixInputSize {
                width: 200,
                height: 120,
            },
        ] {
            let (rgb, luma) = derive_matrix_input(&canonical, size);
            assert_eq!(rgb.dimensions(), (size.width, size.height));
            assert_eq!(luma.dimensions(), (size.width, size.height));
            assert_eq!(derive_matrix_input(&canonical, size), (rgb, luma));
        }
    }

    #[test]
    fn canonical_size_passes_through_unchanged() {
        let canonical = gradient(96, 128);
        let (rgb, luma) = derive_matrix_input(
            &canonical,
            MatrixInputSize {
                width: 96,
                height: 128,
            },
        );
        assert_eq!(rgb, canonical);
        assert_eq!(luma, DynamicImage::ImageRgb8(canonical).to_luma8());
    }
}
