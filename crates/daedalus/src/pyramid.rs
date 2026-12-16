//! Shared per-frame image pyramid (`PYRAMID-ONCE`, A10).
//!
//! [`FramePyramid`] pairs a frame's level 0 ([`StyxFrame`]) with its
//! half-resolution level 1, built once per frame from a fixed [`FramePool`] by
//! the planner-placed conversion node [`PYRAMID_BUILD_NODE`]
//! (`eidos:pyramid.build`).
//!
//! Because every pyramid-reading stage borrows `&FramePyramid`, Daedalus's
//! `CONVERT-ONCE` inserts one conversion node per `styx:frame` output and fans
//! the result out to every pyramid reader while plain `styx:frame` readers stay
//! wired directly to the source frame.
//!
//! An empty pool is a counted skip ([`Level1Source::PoolExhausted`],
//! [`PyramidBuildMetric::PoolMisses`]): it never allocates and never blocks.
//! Hardware-scaled half-resolution frames (such as Styx `isp_second`) can be
//! paired explicitly and off by default via [`PYRAMID_FROM_HARDWARE_NODE`]
//! (`eidos:pyramid.from_hardware`), labelled [`Level1Source::HardwareIsp`].

use daedalus::layers::types::{CopyRule, TypeExpr, TypeKey, Typed};
use daedalus::prelude::node;
use daedalus_cpu::{Ctx, Fault};
use daedalus_cpu_author::Timed;
use eidos_core::{
    AcquireError, BufferSize, EidosError, FourCc, FrameEntry, FrameLease, FramePool, Layouts,
    MediaFormat, PlaneLayout, Resolution,
};
use eidos_frame::pyramid::box_downscale_luma_into_ref;

use crate::frames::{FrameRead, StyxFrame, read_frame};
use crate::support::{frame_size, node_error};

/// The Daedalus type key of [`FramePyramid`].
pub const FRAME_PYRAMID_TYPE_KEY: &str = "eidos:frame_pyramid";

/// Stride alignment of pool-allocated level-1 buffers (bytes), matching
/// `eidos-frame`'s SIMD box downscaler and ArUco mask prep.
pub const LEVEL_STRIDE_ALIGNMENT: usize = 64;

/// Default number of fixed pool slots held by [`PyramidBuilderState`].
pub const DEFAULT_PYRAMID_POOL_SLOTS: usize = 8;

/// Reason a hardware level-1 frame is refused by [`pyramid_from_hardware`].
pub const WRONG_HARDWARE_LEVEL_SIZE: &str =
    "hardware level 1 must be half the frame's width and height";

/// How [`FramePyramid`]'s level 1 was produced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level1Source {
    /// 2x2 box downscale built once from level 0 into a fixed pool buffer.
    Box2,
    /// Hardware-scaled half-resolution frame (e.g. ISP second stream), off by
    /// default and supplied explicitly.
    HardwareIsp,
    /// The fixed pool had no free buffer when this frame arrived (counted
    /// skip; no allocation and no blocking).
    PoolExhausted,
    /// No level 1 was attached (frame smaller than 2x2, or constructed via
    /// [`FramePyramid::from_frame`]).
    None,
}

#[derive(Clone)]
enum Level1 {
    Pool(FrameLease),
    Hardware(StyxFrame),
}

/// Level 0 (`styx:frame`) plus an optional shared half-resolution level 1.
///
/// Cloning shares the underlying reference-counted handles with zero pixel
/// copies and zero heap allocations.
#[derive(Clone)]
pub struct FramePyramid {
    frame: StyxFrame,
    level1: Option<Level1>,
    source: Level1Source,
}

impl FramePyramid {
    /// Wraps `frame` with no level 1 attached.
    pub fn from_frame(frame: StyxFrame) -> Self {
        Self {
            frame,
            level1: None,
            source: Level1Source::None,
        }
    }

    /// Wraps `frame` with a pool-backed 2x2 box level 1.
    pub fn with_box_level1(frame: StyxFrame, level1: FrameLease) -> Self {
        Self {
            frame,
            level1: Some(Level1::Pool(level1)),
            source: Level1Source::Box2,
        }
    }

    /// Wraps `frame` with an explicitly supplied hardware half-resolution
    /// level 1 (e.g. Styx `isp_second`), labelled [`Level1Source::HardwareIsp`].
    pub fn with_hardware_level1(frame: StyxFrame, level1: StyxFrame) -> Self {
        Self {
            frame,
            level1: Some(Level1::Hardware(level1)),
            source: Level1Source::HardwareIsp,
        }
    }

    /// Wraps `frame` after a counted fixed-pool miss.
    pub fn pool_exhausted(frame: StyxFrame) -> Self {
        Self {
            frame,
            level1: None,
            source: Level1Source::PoolExhausted,
        }
    }

    /// Level 0: the full-resolution source frame.
    #[inline]
    pub fn frame(&self) -> &StyxFrame {
        &self.frame
    }

    /// How level 1 was produced (or why it is absent).
    #[inline]
    pub fn level1_source(&self) -> Level1Source {
        self.source
    }

    /// The pool-backed level-1 [`FrameLease`] when built by the bit-identical
    /// 2x2 box downscaler (`Level1Source::Box2`).
    #[inline]
    pub fn trusted_box_level1(&self) -> Option<&FrameLease> {
        match (&self.level1, self.source) {
            (Some(Level1::Pool(lease)), Level1Source::Box2) => Some(lease),
            _ => None,
        }
    }

    /// Opens a zero-copy [`FrameRead`] of level 1 when present (whether
    /// pool-backed 2x2 box or hardware `isp_second`).
    pub fn read_level1(&self) -> Result<Option<FrameRead<'_>>, EidosError> {
        match &self.level1 {
            Some(Level1::Pool(lease)) => Ok(Some(FrameRead::of_lease(lease))),
            Some(Level1::Hardware(styx)) => read_frame(styx).map(Some),
            None => Ok(None),
        }
    }
}

impl std::fmt::Debug for FramePyramid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FramePyramid")
            .field("frame", &self.frame)
            .field("source", &self.source)
            .finish()
    }
}

impl Typed for FramePyramid {
    const KEY: TypeKey = TypeKey::new(FRAME_PYRAMID_TYPE_KEY);
    const EXPR: TypeExpr = TypeExpr::Opaque(Self::KEY);
    // Same non-copying contract as `StyxFrame`: readers borrow `&FramePyramid`
    // so Daedalus fans out one shared conversion without copying pool leases.
    const COPY: CopyRule = CopyRule::Refused;
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct PoolGeometry {
    width: u32,
    height: u32,
    stride: usize,
    len: usize,
}

/// Fixed-pool builder state for [`pyramid_build`].
///
/// Allocates a fixed [`FramePool`] once per half-resolution geometry; steady
/// ticks acquire a pre-allocated buffer and run `box_downscale_luma_into_ref`
/// with zero heap allocations. If all pool slots are held, the tick is a
/// counted skip ([`Self::pool_misses`]).
pub struct PyramidBuilderState {
    slots: usize,
    pool: Option<FramePool<()>>,
    geometry: Option<PoolGeometry>,
    pool_misses: u64,
    frames_built: u64,
    hardware_adopted: u64,
}

impl Default for PyramidBuilderState {
    fn default() -> Self {
        Self::with_pool_slots(DEFAULT_PYRAMID_POOL_SLOTS)
    }
}

impl PyramidBuilderState {
    /// Creates a builder with `slots` fixed level-1 pool buffers (clamped to
    /// at least 1).
    pub fn with_pool_slots(slots: usize) -> Self {
        Self {
            slots: slots.max(1),
            pool: None,
            geometry: None,
            pool_misses: 0,
            frames_built: 0,
            hardware_adopted: 0,
        }
    }

    /// Number of frames skipped because the fixed level-1 pool was exhausted.
    #[inline]
    pub fn pool_misses(&self) -> u64 {
        self.pool_misses
    }

    /// Number of frames whose level 1 was built into a pool buffer.
    #[inline]
    pub fn frames_built(&self) -> u64 {
        self.frames_built
    }

    /// Number of frames whose level 1 was adopted zero-copy from a paired
    /// hardware companion (`StyxFrame::second()`, Styx `P3`).
    #[inline]
    pub fn hardware_adopted(&self) -> u64 {
        self.hardware_adopted
    }

    /// Builds a [`FramePyramid`] for `frame` using the fixed level-1 pool, or
    /// adopts a valid half-resolution hardware companion attached via
    /// [`StyxFrame::second`] (`Level1Source::HardwareIsp`, zero box2 work).
    pub fn build(&mut self, frame: &StyxFrame) -> Result<FramePyramid, EidosError> {
        let read = read_frame(frame)?;
        let src = read.frame_ref();
        let (width, height) = frame_size(&src);
        if let Some(second) = frame.second() {
            let valid_half = read_frame(&second).ok().is_some_and(|second_read| {
                let (hw, hh) = frame_size(&second_read.frame_ref());
                is_half_size(width, height, hw, hh)
            });
            if valid_half {
                self.hardware_adopted = self.hardware_adopted.saturating_add(1);
                return Ok(FramePyramid::with_hardware_level1(frame.clone(), second));
            }
        }
        let (half_w, half_h) = (width / 2, height / 2);
        let Some(res) = Resolution::new(half_w, half_h) else {
            return Ok(FramePyramid::from_frame(frame.clone()));
        };
        let stride = align_up(half_w as usize, LEVEL_STRIDE_ALIGNMENT);
        let len =
            stride
                .checked_mul(half_h as usize)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "pyramid level buffer size overflow",
                })?;
        let geom = PoolGeometry {
            width: half_w,
            height: half_h,
            stride,
            len,
        };
        if self.geometry != Some(geom) || self.pool.is_none() {
            let pool = FramePool::host(self.slots, BufferSize::new(len.max(1), 0))?;
            self.pool = Some(pool);
            self.geometry = Some(geom);
        }
        let src_entry = src.entry();
        let format = MediaFormat::new(
            FourCc::GREY,
            res,
            src_entry.format.color,
            src_entry.format.range,
        );
        let layouts = Layouts::new(&[PlaneLayout::new(0, stride, len)]).ok_or(
            EidosError::InvalidFrameDescriptor {
                reason: "pyramid level plane layout invalid",
            },
        )?;
        let entry = FrameEntry::new(src_entry.id, src_entry.timestamp_ns, format, layouts);
        let pool = self
            .pool
            .as_ref()
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "pyramid pool not initialized",
            })?;
        match pool.acquire(entry) {
            Ok(mut lease) => {
                box_downscale_luma_into_ref(src, &mut lease)?;
                self.frames_built = self.frames_built.saturating_add(1);
                Ok(FramePyramid::with_box_level1(frame.clone(), lease))
            }
            Err(AcquireError::Exhausted) => {
                self.pool_misses = self.pool_misses.saturating_add(1);
                Ok(FramePyramid::pool_exhausted(frame.clone()))
            }
            Err(other) => Err(EidosError::from(other)),
        }
    }
}

/// Planner-placed conversion from `styx:frame` to `eidos:frame_pyramid`.
///
/// Builds level 1 once per frame from a fixed [`FramePool`] using the
/// bit-identical 2x2 box downscale; all readers borrowing `&FramePyramid`
/// share this one conversion node and its state.
#[node(
    id = "eidos:pyramid.build",
    summary = "Builds a pool-backed half-resolution 2x2 box pyramid level once per frame",
    inputs("frame"),
    outputs("pyramid"),
    conversion(cost = 10),
    state(PyramidBuilderState),
    metrics(build_ns = "ns", pool_misses = "count", hardware_adopted = "count")
)]
pub fn pyramid_build(
    frame: &StyxFrame,
    state: &mut PyramidBuilderState,
    ctx: &Ctx,
) -> Result<FramePyramid, Fault> {
    let before_misses = state.pool_misses();
    let before_hw = state.hardware_adopted();
    let result = ctx
        .timed(PyramidBuildMetric::BuildNs, || state.build(frame))
        .map_err(node_error)?;
    let miss_delta = state.pool_misses().saturating_sub(before_misses);
    let hw_delta = state.hardware_adopted().saturating_sub(before_hw);
    ctx.metric(PyramidBuildMetric::PoolMisses, miss_delta);
    ctx.metric(PyramidBuildMetric::HardwareAdopted, hw_delta);
    Ok(result)
}

/// Pairs a full-resolution `frame` with a hardware half-resolution `level1`
/// (either wired explicitly on `level1`, or attached to `frame` via Styx `P3`
/// [`StyxFrame::second`], off by default).
#[node(
    id = "eidos:pyramid.from_hardware",
    summary = "Pairs a full-resolution frame with a hardware-scaled half-resolution level (off by default)",
    inputs("frame", "level1"),
    outputs("pyramid"),
    shareable
)]
pub fn pyramid_from_hardware(
    frame: &StyxFrame,
    level1: Option<&StyxFrame>,
) -> Result<FramePyramid, Fault> {
    let companion = level1.cloned().or_else(|| frame.second()).ok_or_else(|| {
        node_error(EidosError::InvalidFrameDescriptor {
            reason: WRONG_HARDWARE_LEVEL_SIZE,
        })
    })?;
    let (fw, fh) = {
        let full = read_frame(frame).map_err(node_error)?;
        frame_size(&full.frame_ref())
    };
    let (hw, hh) = {
        let half = read_frame(&companion).map_err(node_error)?;
        frame_size(&half.frame_ref())
    };
    if !is_half_size(fw, fh, hw, hh) {
        return Err(node_error(EidosError::InvalidFrameDescriptor {
            reason: WRONG_HARDWARE_LEVEL_SIZE,
        }));
    }
    Ok(FramePyramid::with_hardware_level1(frame.clone(), companion))
}

#[inline]
const fn is_half_size(full_w: u32, full_h: u32, half_w: u32, half_h: u32) -> bool {
    let ok_w = half_w == full_w / 2 || half_w == full_w.div_ceil(2);
    let ok_h = half_h == full_h / 2 || half_h == full_h.div_ceil(2);
    ok_w && ok_h
}

#[inline]
const fn align_up(value: usize, align: usize) -> usize {
    if align <= 1 {
        value
    } else {
        (value + align - 1) & !(align - 1)
    }
}
