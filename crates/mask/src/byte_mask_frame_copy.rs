use crate::EidosResult;
use eidos_core::FrameLeaseCompat as _;
use eidos_core::{ColorRange, ColorSpace, EidosError, FourCc, MaskFrame, MediaFormat, Resolution};

pub struct ByteMaskFrameEnsureArgs<'a> {
    pub frame: &'a mut Option<MaskFrame>,
    pub width: usize,
    pub height: usize,
}

pub type TraceByteMaskFrameEnsureArgs<'a> = ByteMaskFrameEnsureArgs<'a>;
pub type TraceByteMaskFrameEnsureCleanArgs<'a> = TraceByteMaskFrameEnsureArgs<'a>;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ByteMaskFrameEnsureConfig;

pub type TraceByteMaskFrameEnsureConfig = ByteMaskFrameEnsureConfig;
pub type TraceByteMaskFrameEnsureCleanConfig = TraceByteMaskFrameEnsureConfig;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ByteMaskFrameEnsureReport {
    pub allocated: bool,
}

pub type TraceByteMaskFrameEnsureReport = ByteMaskFrameEnsureReport;
pub type TraceByteMaskFrameEnsureCleanReport = TraceByteMaskFrameEnsureReport;

#[derive(Debug, Default)]
pub struct ByteMaskFrameEnsureScratch;

#[derive(Debug, Default)]
pub struct TraceByteMaskFrameEnsureScratch {
    ensure: ByteMaskFrameEnsureScratch,
}

#[derive(Debug, Default)]
pub struct TraceByteMaskFrameEnsureCleanScratch {
    ensure: TraceByteMaskFrameEnsureScratch,
}

pub struct ByteMaskFrameEnsurer {
    config: ByteMaskFrameEnsureConfig,
}

pub struct TraceByteMaskFrameEnsurer {
    config: TraceByteMaskFrameEnsureConfig,
}

pub struct TraceByteMaskFrameEnsureCleaner {
    config: TraceByteMaskFrameEnsureCleanConfig,
}

pub struct ByteMaskFrameCopyArgs<'a> {
    pub mask: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub dst: &'a mut MaskFrame,
}

pub struct TraceByteMaskFrameCopyArgs<'a> {
    pub mask: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub dst: &'a mut MaskFrame,
}

pub type TraceByteMaskFrameCopyCleanArgs<'a> = TraceByteMaskFrameCopyArgs<'a>;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ByteMaskFrameCopyConfig;

pub type TraceByteMaskFrameCopyConfig = ByteMaskFrameCopyConfig;
pub type TraceByteMaskFrameCopyCleanConfig = TraceByteMaskFrameCopyConfig;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ByteMaskFrameCopyReport {
    pub copied_pixels: usize,
}

pub type TraceByteMaskFrameCopyReport = ByteMaskFrameCopyReport;
pub type TraceByteMaskFrameCopyCleanReport = TraceByteMaskFrameCopyReport;

#[derive(Debug, Default)]
pub struct ByteMaskFrameCopyScratch;

#[derive(Debug, Default)]
pub struct TraceByteMaskFrameCopyScratch {
    copy: ByteMaskFrameCopyScratch,
}

#[derive(Debug, Default)]
pub struct TraceByteMaskFrameCopyCleanScratch {
    copy: TraceByteMaskFrameCopyScratch,
}

pub struct ByteMaskFrameCopier {
    config: ByteMaskFrameCopyConfig,
}

pub struct TraceByteMaskFrameCopier {
    config: TraceByteMaskFrameCopyConfig,
}

pub struct TraceByteMaskFrameCopyCleaner {
    config: TraceByteMaskFrameCopyCleanConfig,
}

pub fn byte_mask_frame(width: usize, height: usize) -> EidosResult<MaskFrame> {
    let resolution =
        Resolution::new(width as u32, height as u32).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "invalid byte mask resolution",
        })?;
    let format = MediaFormat::new(
        FourCc::R8,
        resolution,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    Ok(MaskFrame::from_frame_unchecked(
        eidos_core::allocate_host_frame(format, 0, None, None)?,
    ))
}

impl ByteMaskFrameEnsurer {
    pub fn new(config: ByteMaskFrameEnsureConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskFrameEnsureConfig {
        self.config
    }

    pub fn ensure<'a>(
        &self,
        args: ByteMaskFrameEnsureArgs<'a>,
        _scratch: &mut ByteMaskFrameEnsureScratch,
    ) -> EidosResult<(&'a mut MaskFrame, ByteMaskFrameEnsureReport)> {
        let needs_alloc = args
            .frame
            .as_ref()
            .map(|mask| {
                let descriptor = mask.as_frame().descriptor();
                descriptor.width as usize != args.width || descriptor.height as usize != args.height
            })
            .unwrap_or(true);
        if needs_alloc {
            *args.frame = Some(byte_mask_frame(args.width, args.height)?);
        }
        let frame = args.frame.as_mut().expect("byte mask frame was allocated");
        Ok((
            frame,
            ByteMaskFrameEnsureReport {
                allocated: needs_alloc,
            },
        ))
    }
}

impl Default for ByteMaskFrameEnsurer {
    fn default() -> Self {
        Self::new(ByteMaskFrameEnsureConfig)
    }
}

impl TraceByteMaskFrameEnsurer {
    pub fn new(config: TraceByteMaskFrameEnsureConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskFrameEnsureConfig {
        self.config
    }

    pub fn ensure<'a>(
        &self,
        args: TraceByteMaskFrameEnsureArgs<'a>,
        scratch: &mut TraceByteMaskFrameEnsureScratch,
    ) -> EidosResult<(&'a mut MaskFrame, TraceByteMaskFrameEnsureReport)> {
        ByteMaskFrameEnsurer::new(self.config).ensure(args, &mut scratch.ensure)
    }
}

impl Default for TraceByteMaskFrameEnsurer {
    fn default() -> Self {
        Self::new(TraceByteMaskFrameEnsureConfig::default())
    }
}

impl TraceByteMaskFrameEnsureCleaner {
    pub fn new(config: TraceByteMaskFrameEnsureCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskFrameEnsureCleanConfig {
        self.config
    }

    pub fn ensure<'a>(
        &self,
        args: TraceByteMaskFrameEnsureCleanArgs<'a>,
        scratch: &mut TraceByteMaskFrameEnsureCleanScratch,
    ) -> EidosResult<(&'a mut MaskFrame, TraceByteMaskFrameEnsureCleanReport)> {
        TraceByteMaskFrameEnsurer::new(self.config).ensure(args, &mut scratch.ensure)
    }
}

impl Default for TraceByteMaskFrameEnsureCleaner {
    fn default() -> Self {
        Self::new(TraceByteMaskFrameEnsureCleanConfig::default())
    }
}

impl ByteMaskFrameCopier {
    pub fn new(config: ByteMaskFrameCopyConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskFrameCopyConfig {
        self.config
    }

    pub fn copy(
        &self,
        args: ByteMaskFrameCopyArgs<'_>,
        _scratch: &mut ByteMaskFrameCopyScratch,
    ) -> EidosResult<ByteMaskFrameCopyReport> {
        let required =
            args.width
                .checked_mul(args.height)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "byte mask copy dimensions overflowed",
                })?;
        if args.mask.len() < required {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "byte mask source is shorter than requested dimensions",
            });
        }

        let mut rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if rows.len() != args.height || rows.row_bytes() != args.width {
            return Err(EidosError::IncompatibleFrames {
                reason: "byte mask copy dimensions do not match destination mask",
            });
        }

        rows.for_each_row_mut(|y, mut row| {
            let start = y * args.width;
            row.data()[..args.width].copy_from_slice(&args.mask[start..start + args.width]);
        });

        Ok(ByteMaskFrameCopyReport {
            copied_pixels: required,
        })
    }
}

impl Default for ByteMaskFrameCopier {
    fn default() -> Self {
        Self::new(ByteMaskFrameCopyConfig)
    }
}

impl TraceByteMaskFrameCopier {
    pub fn new(config: TraceByteMaskFrameCopyConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskFrameCopyConfig {
        self.config
    }

    pub fn copy(
        &self,
        args: TraceByteMaskFrameCopyArgs<'_>,
        scratch: &mut TraceByteMaskFrameCopyScratch,
    ) -> EidosResult<TraceByteMaskFrameCopyReport> {
        ByteMaskFrameCopier::new(self.config).copy(
            ByteMaskFrameCopyArgs {
                mask: args.mask,
                width: args.width,
                height: args.height,
                dst: args.dst,
            },
            &mut scratch.copy,
        )
    }
}

impl Default for TraceByteMaskFrameCopier {
    fn default() -> Self {
        Self::new(TraceByteMaskFrameCopyConfig::default())
    }
}

impl TraceByteMaskFrameCopyCleaner {
    pub fn new(config: TraceByteMaskFrameCopyCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskFrameCopyCleanConfig {
        self.config
    }

    pub fn copy(
        &self,
        args: TraceByteMaskFrameCopyCleanArgs<'_>,
        scratch: &mut TraceByteMaskFrameCopyCleanScratch,
    ) -> EidosResult<TraceByteMaskFrameCopyCleanReport> {
        TraceByteMaskFrameCopier::new(self.config).copy(args, &mut scratch.copy)
    }
}

impl Default for TraceByteMaskFrameCopyCleaner {
    fn default() -> Self {
        Self::new(TraceByteMaskFrameCopyCleanConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eidos_test_fixtures::{FixtureSize, FrameFixture};

    #[test]
    fn ensures_byte_mask_frame_allocation_and_reuse() {
        let mut frame = None;
        let mut scratch = ByteMaskFrameEnsureScratch;

        let (mask, report) = ByteMaskFrameEnsurer::default()
            .ensure(
                ByteMaskFrameEnsureArgs {
                    frame: &mut frame,
                    width: 4,
                    height: 3,
                },
                &mut scratch,
            )
            .expect("ensure");

        assert!(report.allocated);
        assert_eq!(mask.as_frame().descriptor().width, 4);
        assert_eq!(mask.as_frame().descriptor().height, 3);

        let (_, report) = ByteMaskFrameEnsurer::default()
            .ensure(
                ByteMaskFrameEnsureArgs {
                    frame: &mut frame,
                    width: 4,
                    height: 3,
                },
                &mut scratch,
            )
            .expect("reuse");

        assert!(!report.allocated);
    }

    #[test]
    fn copies_visible_byte_mask_rows_into_mask_frame() {
        let mut dst = FrameFixture::new(FixtureSize {
            width: 4,
            height: 3,
        })
        .stride_padding(2)
        .build_mask()
        .expect("mask");
        let src = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        let mut scratch = ByteMaskFrameCopyScratch;

        let report = ByteMaskFrameCopier::default()
            .copy(
                ByteMaskFrameCopyArgs {
                    mask: &src,
                    width: 4,
                    height: 3,
                    dst: &mut dst,
                },
                &mut scratch,
            )
            .expect("copy");

        assert_eq!(report.copied_pixels, 12);

        let plane = dst.as_frame().planes().pop().expect("plane");
        let mut visible = Vec::new();
        for y in 0..3 {
            let start = y * plane.stride();
            visible.extend_from_slice(&plane.data()[start..start + 4]);
        }
        assert_eq!(visible, src);
    }

    #[test]
    fn trace_copy_visible_byte_mask_rows_into_mask_frame() {
        let mut dst = FrameFixture::new(FixtureSize {
            width: 4,
            height: 3,
        })
        .stride_padding(2)
        .build_mask()
        .expect("mask");
        let src = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        let mut scratch = TraceByteMaskFrameCopyScratch::default();

        let report = TraceByteMaskFrameCopier::default()
            .copy(
                TraceByteMaskFrameCopyArgs {
                    mask: &src,
                    width: 4,
                    height: 3,
                    dst: &mut dst,
                },
                &mut scratch,
            )
            .expect("copy");

        assert_eq!(report.copied_pixels, 12);

        let plane = dst.as_frame().planes().pop().expect("plane");
        let mut visible = Vec::new();
        for y in 0..3 {
            let start = y * plane.stride();
            visible.extend_from_slice(&plane.data()[start..start + 4]);
        }
        assert_eq!(visible, src);
    }

    #[test]
    fn clean_trace_copy_visible_byte_mask_rows_into_mask_frame() {
        let mut dst = FrameFixture::new(FixtureSize {
            width: 4,
            height: 3,
        })
        .stride_padding(2)
        .build_mask()
        .expect("mask");
        let src = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        let mut scratch = TraceByteMaskFrameCopyCleanScratch::default();

        let report = TraceByteMaskFrameCopyCleaner::default()
            .copy(
                TraceByteMaskFrameCopyCleanArgs {
                    mask: &src,
                    width: 4,
                    height: 3,
                    dst: &mut dst,
                },
                &mut scratch,
            )
            .expect("copy");

        assert_eq!(report.copied_pixels, 12);

        let plane = dst.as_frame().planes().pop().expect("plane");
        let mut visible = Vec::new();
        for y in 0..3 {
            let start = y * plane.stride();
            visible.extend_from_slice(&plane.data()[start..start + 4]);
        }
        assert_eq!(visible, src);
    }
}
